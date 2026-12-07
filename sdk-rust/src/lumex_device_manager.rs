use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};

use crate::{
    device_detector::{detect_connected_devices, DeviceConnectionKind},
    wireless_adb::{connect_wireless_adb_device, WirelessAdbConfig},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Usb,
    Wireless,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LumexDevice {
    pub serial: String,
    pub state: String,
    pub kind: DeviceKind,
    pub model: Option<String>,
}

impl LumexDevice {
    pub fn is_ready(&self) -> bool {
        self.state == "device"
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WirelessEndpoint {
    pub ip: String,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub struct LumexDeviceManager {
    pub adb_path: String,
}

impl LumexDeviceManager {
    pub fn new(adb_path: impl Into<String>) -> Self {
        let trimmed = adb_path.into().trim().to_string();
        Self {
            adb_path: if trimmed.is_empty() {
                "adb".to_string()
            } else {
                trimmed
            },
        }
    }

    fn map_kind(kind: DeviceConnectionKind) -> DeviceKind {
        match kind {
            DeviceConnectionKind::Usb => DeviceKind::Usb,
            DeviceConnectionKind::Wireless => DeviceKind::Wireless,
            DeviceConnectionKind::Unknown => DeviceKind::Unknown,
        }
    }

    pub fn scan_devices(&self) -> Result<Vec<LumexDevice>, String> {
        Ok(detect_connected_devices(&self.adb_path)?
            .into_iter()
            .map(|device| LumexDevice {
                serial: device.serial,
                state: device.state,
                kind: Self::map_kind(device.kind),
                model: device.model,
            })
            .collect())
    }

    pub fn connect_wireless(&self, endpoint: &WirelessEndpoint) -> Result<LumexDevice, String> {
        let result = connect_wireless_adb_device(&WirelessAdbConfig {
            adb_path: self.adb_path.clone(),
            ip: endpoint.ip.clone(),
            port: endpoint.port,
        })?;
        let scanned = self.scan_devices()?;
        Ok(scanned
            .into_iter()
            .find(|device| device.serial == result.target_serial)
            .unwrap_or(LumexDevice {
                serial: result.target_serial,
                state: if result.is_device_ready {
                    "device".to_string()
                } else {
                    "unauthorized".to_string()
                },
                kind: DeviceKind::Wireless,
                model: None,
            }))
    }

    pub fn resolve_target_device(
        &self,
        wireless_endpoint: Option<&WirelessEndpoint>,
        prefer_wireless: bool,
        preferred_serial: Option<&str>,
    ) -> Result<LumexDevice, String> {
        let serial = preferred_serial
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        if let Some(endpoint) = wireless_endpoint {
            let device = self.connect_wireless(endpoint)?;
            if let Some(serial) = serial.as_deref() {
                if device.serial != serial {
                    return Err(format!(
                        "Wireless device '{}' did not match requested serial '{}'.",
                        device.serial, serial
                    ));
                }
            }
            if !device.is_ready() {
                return Err(format!(
                    "Wireless device '{}' was found but its state is '{}'. Approve the ADB prompt on the device.",
                    device.serial, device.state
                ));
            }
            return Ok(device);
        }
        let devices = self.scan_devices()?;
        if let Some(serial) = serial.as_deref() {
            return select_by_serial(devices, serial);
        }
        select_from_devices(devices, prefer_wireless)
    }
}

fn select_by_serial(devices: Vec<LumexDevice>, serial: &str) -> Result<LumexDevice, String> {
    devices
        .into_iter()
        .find(|device| device.is_ready() && device.serial == serial)
        .ok_or_else(|| format!("Device '{}' was not found or is not ready.", serial))
}

pub fn select_from_devices(
    devices: Vec<LumexDevice>,
    prefer_wireless: bool,
) -> Result<LumexDevice, String> {
    let ready: Vec<LumexDevice> = devices
        .into_iter()
        .filter(|device| device.is_ready())
        .collect();
    if ready.is_empty() {
        return Err("No ready USB or wireless device was found.".to_string());
    }
    if prefer_wireless {
        if let Some(device) = ready
            .iter()
            .find(|device| device.kind == DeviceKind::Wireless)
        {
            return Ok(device.clone());
        }
    } else if let Some(device) = ready.iter().find(|device| device.kind == DeviceKind::Usb) {
        return Ok(device.clone());
    }
    Ok(ready[0].clone())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ManagerScanRequest {
    pub adb_path: String,
}

impl Default for ManagerScanRequest {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ManagerConnectRequest {
    pub adb_path: String,
    pub wireless_endpoint: WirelessEndpoint,
}

impl Default for ManagerConnectRequest {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
            wireless_endpoint: WirelessEndpoint::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ManagerResolveRequest {
    pub adb_path: String,
    pub wireless_endpoint: Option<WirelessEndpoint>,
    pub prefer_wireless: bool,
    pub preferred_serial: Option<String>,
}

impl Default for ManagerResolveRequest {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
            wireless_endpoint: None,
            prefer_wireless: false,
            preferred_serial: None,
        }
    }
}

pub async fn scan_handler(Json(req): Json<ManagerScanRequest>) -> impl IntoResponse {
    let result =
        tokio::task::spawn_blocking(move || LumexDeviceManager::new(req.adb_path).scan_devices())
            .await;
    match result {
        Ok(Ok(devices)) => Json(serde_json::json!({ "success": true, "devices": devices })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn connect_handler(Json(req): Json<ManagerConnectRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || {
        LumexDeviceManager::new(req.adb_path).connect_wireless(&req.wireless_endpoint)
    })
    .await;
    match result {
        Ok(Ok(device)) => Json(serde_json::json!({ "success": true, "device": device })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn resolve_handler(Json(req): Json<ManagerResolveRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || {
        LumexDeviceManager::new(req.adb_path).resolve_target_device(
            req.wireless_endpoint.as_ref(),
            req.prefer_wireless,
            req.preferred_serial.as_deref(),
        )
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

    fn sample_devices() -> Vec<LumexDevice> {
        vec![
            LumexDevice {
                serial: "usb123".to_string(),
                state: "device".to_string(),
                kind: DeviceKind::Usb,
                model: Some("Galaxy".to_string()),
            },
            LumexDevice {
                serial: "192.168.1.45:5555".to_string(),
                state: "device".to_string(),
                kind: DeviceKind::Wireless,
                model: None,
            },
            LumexDevice {
                serial: "offline123".to_string(),
                state: "offline".to_string(),
                kind: DeviceKind::Usb,
                model: None,
            },
        ]
    }

    #[test]
    fn selects_preferred_ready_device() {
        let usb = select_from_devices(sample_devices(), false).unwrap();
        assert_eq!(usb.serial, "usb123");
        let wireless = select_from_devices(sample_devices(), true).unwrap();
        assert_eq!(wireless.serial, "192.168.1.45:5555");
    }

    #[test]
    fn resolves_requested_ready_serial() {
        let device = select_by_serial(sample_devices(), "192.168.1.45:5555").unwrap();
        assert_eq!(device.kind, DeviceKind::Wireless);
        assert!(select_by_serial(sample_devices(), "offline123").is_err());
    }

    #[test]
    fn rejects_all_unready_devices() {
        let devices = vec![LumexDevice {
            serial: "offline123".to_string(),
            state: "unauthorized".to_string(),
            kind: DeviceKind::Usb,
            model: None,
        }];
        assert!(select_from_devices(devices, false).is_err());
    }
}
