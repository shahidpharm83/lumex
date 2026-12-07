use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceConnectionKind {
    Usb,
    Wireless,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectedDevice {
    pub serial: String,
    pub state: String,
    pub kind: DeviceConnectionKind,
    pub model: Option<String>,
    pub raw_line: String,
}

impl ConnectedDevice {
    pub fn is_ready(&self) -> bool {
        self.state == "device"
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct DetectRequest {
    pub adb_path: String,
    pub prefer_wireless: bool,
}

impl Default for DetectRequest {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
            prefer_wireless: false,
        }
    }
}

fn classify_connection(serial: &str, details: &str) -> DeviceConnectionKind {
    let serial_lower = serial.to_lowercase();
    let details_lower = details.to_lowercase();
    if serial_lower.contains(':')
        || serial_lower.contains("_adb-tls-")
        || details_lower.contains("transport:tcp")
        || details_lower.contains("tcp:")
    {
        DeviceConnectionKind::Wireless
    } else if details_lower.contains("usb:") || !serial_lower.starts_with("emulator-") {
        DeviceConnectionKind::Usb
    } else {
        DeviceConnectionKind::Unknown
    }
}

fn extract_model(details: &str) -> Option<String> {
    details
        .split_whitespace()
        .find_map(|token| token.strip_prefix("model:"))
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

pub fn parse_adb_devices_output(stdout: &str) -> Vec<ConnectedDevice> {
    let mut devices = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("List of devices attached")
            || trimmed.starts_with('*')
        {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(serial) = parts.next() else {
            continue;
        };
        let Some(state) = parts.next() else {
            continue;
        };
        let details = parts.collect::<Vec<_>>().join(" ");
        devices.push(ConnectedDevice {
            serial: serial.to_string(),
            state: state.to_string(),
            kind: classify_connection(serial, &details),
            model: extract_model(&details),
            raw_line: trimmed.to_string(),
        });
    }
    devices
}

pub fn detect_connected_devices(adb_path: &str) -> Result<Vec<ConnectedDevice>, String> {
    let bin = if adb_path.trim().is_empty() {
        "adb"
    } else {
        adb_path.trim()
    };
    let output = Command::new(bin)
        .args(["devices", "-l"])
        .output()
        .map_err(|error| format!("Could not run adb devices ({bin}): {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("adb devices failed: {stderr}"));
    }
    Ok(parse_adb_devices_output(&String::from_utf8_lossy(
        &output.stdout,
    )))
}

pub fn select_from_devices(
    devices: Vec<ConnectedDevice>,
    prefer_wireless: bool,
) -> Result<ConnectedDevice, String> {
    let ready: Vec<ConnectedDevice> = devices
        .into_iter()
        .filter(|device| device.is_ready())
        .collect();
    if ready.is_empty() {
        return Err(
            "No ready USB or wireless device was found. Check USB or wireless debugging and authorization."
                .to_string(),
        );
    }
    if prefer_wireless {
        if let Some(device) = ready
            .iter()
            .find(|device| device.kind == DeviceConnectionKind::Wireless)
        {
            return Ok(device.clone());
        }
    } else if let Some(device) = ready
        .iter()
        .find(|device| device.kind == DeviceConnectionKind::Usb)
    {
        return Ok(device.clone());
    }
    Ok(ready[0].clone())
}

pub fn select_deployment_device(
    adb_path: &str,
    prefer_wireless: bool,
) -> Result<ConnectedDevice, String> {
    select_from_devices(detect_connected_devices(adb_path)?, prefer_wireless)
}

pub async fn detect_handler(Json(req): Json<DetectRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || {
        let devices = detect_connected_devices(&req.adb_path)?;
        let selected = select_from_devices(devices.clone(), req.prefer_wireless).ok();
        Ok::<_, String>((devices, selected))
    })
    .await;
    match result {
        Ok(Ok((devices, selected))) => Json(serde_json::json!({
            "success": true,
            "devices": devices,
            "selected": selected
        })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn select_handler(Json(req): Json<DetectRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || {
        select_deployment_device(&req.adb_path, req.prefer_wireless)
    })
    .await;
    match result {
        Ok(Ok(device)) => Json(serde_json::json!({ "success": true, "device": device })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_devices() -> Vec<ConnectedDevice> {
        parse_adb_devices_output(
            "List of devices attached\n\
emulator-5554\tdevice product:sdk_gphone model:Pixel_2 device:generic transport_id:1\n\
192.168.1.50:5555\tdevice product:pixel model:Pixel_7 device:walleye transport_id:2\n\
usb123\tdevice usb:1-2 product:sm model:Galaxy device:sm transport_id:3\n\
offline123\toffline\n\
* daemon started successfully\n",
        )
    }

    #[test]
    fn parses_and_classifies_adb_devices() {
        let devices = sample_devices();
        assert_eq!(devices.len(), 4);
        assert_eq!(devices[0].kind, DeviceConnectionKind::Unknown);
        assert_eq!(devices[1].kind, DeviceConnectionKind::Wireless);
        assert_eq!(devices[2].kind, DeviceConnectionKind::Usb);
        assert_eq!(devices[2].model.as_deref(), Some("Galaxy"));
        assert!(!devices[3].is_ready());
    }

    #[test]
    fn selects_preferred_ready_device() {
        let devices = sample_devices();
        let usb = select_from_devices(devices.clone(), false).unwrap();
        assert_eq!(usb.serial, "usb123");
        let wireless = select_from_devices(devices, true).unwrap();
        assert_eq!(wireless.serial, "192.168.1.50:5555");
    }
}
