use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::{net::IpAddr, process::Command};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct WirelessAdbConfig {
    pub adb_path: String,
    pub ip: String,
    pub port: u16,
}

impl Default for WirelessAdbConfig {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
            ip: String::new(),
            port: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct WirelessAdbConnectResult {
    pub target_serial: String,
    pub connect_output: String,
    pub is_device_ready: bool,
}

pub fn validate_ip_and_port(ip: &str, port: u16) -> Result<String, String> {
    let trimmed_ip = ip.trim();
    if trimmed_ip.is_empty() {
        return Err("IP address is required.".to_string());
    }
    trimmed_ip
        .parse::<IpAddr>()
        .map_err(|_| format!("Invalid IP address: '{trimmed_ip}'"))?;
    if port == 0 {
        return Err("Port must be between 1 and 65535.".to_string());
    }
    Ok(format!("{trimmed_ip}:{port}"))
}

fn is_serial_ready_in_adb(adb_bin: &str, serial: &str) -> Result<bool, String> {
    let output = Command::new(adb_bin)
        .args(["devices"])
        .output()
        .map_err(|error| format!("Could not run adb devices ({adb_bin}): {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("adb devices failed: {stderr}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().any(|line| {
        let mut parts = line.split_whitespace();
        matches!((parts.next(), parts.next()), (Some(value), Some("device")) if value == serial)
    }))
}

pub fn connect_wireless_adb_device(
    cfg: &WirelessAdbConfig,
) -> Result<WirelessAdbConnectResult, String> {
    let adb_bin = if cfg.adb_path.trim().is_empty() {
        "adb"
    } else {
        cfg.adb_path.trim()
    };
    let target_serial = validate_ip_and_port(&cfg.ip, cfg.port)?;
    let output = Command::new(adb_bin)
        .args(["connect", target_serial.as_str()])
        .output()
        .map_err(|error| format!("Could not run adb connect ({adb_bin}): {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let message = if stderr.is_empty() { stdout } else { stderr };
        return Err(format!("adb connect failed ({target_serial}): {message}"));
    }
    let combined = if stderr.is_empty() {
        stdout
    } else if stdout.is_empty() {
        stderr
    } else {
        format!("{stdout} | {stderr}")
    };
    let lower = combined.to_lowercase();
    if lower.contains("failed to connect")
        || lower.contains("cannot connect")
        || lower.contains("refused")
        || lower.contains("timed out")
        || lower.contains("no route to host")
    {
        return Err(format!(
            "Could not connect to wireless device ({target_serial}): {combined}"
        ));
    }
    let positive_marker = lower.contains("connected to") || lower.contains("already connected to");
    let is_device_ready = is_serial_ready_in_adb(adb_bin, &target_serial)?;
    if !positive_marker && !is_device_ready {
        return Err(format!(
            "Wireless connect did not report success and '{target_serial}' is not ready: {combined}"
        ));
    }
    Ok(WirelessAdbConnectResult {
        target_serial,
        connect_output: combined,
        is_device_ready,
    })
}

pub async fn connect_handler(Json(cfg): Json<WirelessAdbConfig>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || connect_wireless_adb_device(&cfg)).await;
    match result {
        Ok(Ok(value)) => Json(serde_json::json!({ "success": true, "result": value })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ip_and_port() {
        assert_eq!(
            validate_ip_and_port("192.168.1.45", 5555).unwrap(),
            "192.168.1.45:5555"
        );
        assert!(validate_ip_and_port("", 5555).is_err());
        assert!(validate_ip_and_port("not-an-ip", 5555).is_err());
        assert!(validate_ip_and_port("192.168.1.45", 0).is_err());
    }

    #[test]
    fn default_config_has_no_endpoint() {
        let cfg = WirelessAdbConfig::default();
        assert_eq!(cfg.adb_path, "adb");
        assert!(cfg.ip.is_empty());
        assert_eq!(cfg.port, 0);
    }
}
