use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::{
    net::{SocketAddr, TcpStream},
    process::Command,
    time::Duration,
};

use crate::device_detector::{detect_connected_devices, DeviceConnectionKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LumexTargetPlatform {
    AndroidAdb,
    HarmonyOsHdc,
    EmbeddedIoTEmulator,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetDeviceInfo {
    pub platform: LumexTargetPlatform,
    pub identifier: String,
    pub transport: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct TargetProbeRequest {
    pub adb_path: String,
    pub hdc_path: String,
    pub host: String,
    pub port: u16,
}

impl Default for TargetProbeRequest {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
            hdc_path: "hdc".to_string(),
            host: String::new(),
            port: 0,
        }
    }
}

pub fn run_probe_command(program: &str, args: &[&str], label: &str) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("Could not run {label} ({program}): {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("{label} failed: {stderr}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn detect_android_targets(adb_path: &str) -> Result<Vec<TargetDeviceInfo>, String> {
    Ok(detect_connected_devices(adb_path)?
        .into_iter()
        .map(|device| {
            let transport = match device.kind {
                DeviceConnectionKind::Wireless => "wireless",
                DeviceConnectionKind::Usb => "usb",
                DeviceConnectionKind::Unknown => "adb",
            };
            TargetDeviceInfo {
                platform: LumexTargetPlatform::AndroidAdb,
                identifier: device.serial,
                transport: transport.to_string(),
            }
        })
        .collect())
}

pub fn parse_hdc_targets(stdout: &str) -> Vec<TargetDeviceInfo> {
    stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.to_lowercase().contains("[empty]"))
        .map(|identifier| TargetDeviceInfo {
            platform: LumexTargetPlatform::HarmonyOsHdc,
            identifier: identifier.to_string(),
            transport: if identifier.contains(':') {
                "wireless".to_string()
            } else {
                "hdc".to_string()
            },
        })
        .collect()
}

pub fn detect_harmony_targets(hdc_bin: &str) -> Result<Vec<TargetDeviceInfo>, String> {
    let binary = if hdc_bin.trim().is_empty() {
        "hdc"
    } else {
        hdc_bin.trim()
    };
    let stdout = run_probe_command(binary, &["list", "targets"], "hdc list targets")?;
    Ok(parse_hdc_targets(&stdout))
}

pub fn probe_iot_emulator_tcp(host: &str, port: u16) -> Result<TargetDeviceInfo, String> {
    if port == 0 {
        return Err("IoT emulator port must be between 1 and 65535.".to_string());
    }
    let address = format!("{}:{}", host.trim(), port);
    let address: SocketAddr = address
        .parse()
        .map_err(|_| format!("Invalid IoT emulator address: '{address}'"))?;
    TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .map_err(|error| format!("Could not connect to IoT emulator ({address}): {error}"))?;
    Ok(TargetDeviceInfo {
        platform: LumexTargetPlatform::EmbeddedIoTEmulator,
        identifier: address.to_string(),
        transport: "tcp".to_string(),
    })
}

pub async fn android_handler(Json(req): Json<TargetProbeRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || detect_android_targets(&req.adb_path)).await;
    match result {
        Ok(Ok(targets)) => Json(serde_json::json!({ "success": true, "targets": targets })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn harmony_handler(Json(req): Json<TargetProbeRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || detect_harmony_targets(&req.hdc_path)).await;
    match result {
        Ok(Ok(targets)) => Json(serde_json::json!({ "success": true, "targets": targets })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn iot_handler(Json(req): Json<TargetProbeRequest>) -> impl IntoResponse {
    let result =
        tokio::task::spawn_blocking(move || probe_iot_emulator_tcp(&req.host, req.port)).await;
    match result {
        Ok(Ok(target)) => Json(serde_json::json!({ "success": true, "target": target })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hdc_targets() {
        let stdout = "123456789ABC\n192.168.1.20:8710\n[empty]\n";
        let targets = parse_hdc_targets(stdout);
        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].transport, "hdc");
        assert_eq!(targets[1].transport, "wireless");
        assert!(targets
            .iter()
            .all(|target| target.platform == LumexTargetPlatform::HarmonyOsHdc));
    }

    #[test]
    fn rejects_zero_iot_port() {
        assert!(probe_iot_emulator_tcp("127.0.0.1", 0).is_err());
    }
}
