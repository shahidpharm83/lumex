use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct HotspotRequest {
    pub ssid: String,
    pub password: String,
    pub interface: String,
}

impl Default for HotspotRequest {
    fn default() -> Self {
        Self {
            ssid: String::new(),
            password: String::new(),
            interface: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct HotspotStatus {
    pub active: bool,
    pub supported: bool,
    pub ssid: String,
    pub interface: String,
    pub detail: String,
}

fn validate_request(req: &HotspotRequest) -> Result<(String, String), String> {
    let ssid = req.ssid.trim();
    let password = req.password.trim();
    if ssid.is_empty() {
        return Err("Hotspot SSID is required.".to_string());
    }
    if ssid.chars().count() > 32 {
        return Err("Hotspot SSID must be 32 characters or fewer.".to_string());
    }
    if password.chars().count() < 8 {
        return Err("Hotspot password must be at least 8 characters.".to_string());
    }
    Ok((ssid.to_string(), password.to_string()))
}

fn run_command(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("Could not run {program}: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let detail = if stderr.is_empty() {
        stdout
    } else {
        stdout + "\n" + &stderr
    };
    if !output.status.success() {
        return Err(format!("{program} failed: {}", detail.trim()));
    }
    Ok(detail)
}

fn windows_hotspot_args(ssid: &str, password: &str) -> Vec<String> {
    vec![
        "wlan".to_string(),
        "set".to_string(),
        "hostednetwork".to_string(),
        "mode=allow".to_string(),
        format!("ssid={ssid}"),
        format!("key={password}"),
    ]
}

fn linux_hotspot_args(interface: &str, ssid: &str, password: &str) -> Vec<String> {
    let mut args = vec!["dev".to_string(), "wifi".to_string(), "hotspot".to_string()];
    if !interface.trim().is_empty() {
        args.push("ifname".to_string());
        args.push(interface.trim().to_string());
    }
    args.push("ssid".to_string());
    args.push(ssid.to_string());
    args.push("password".to_string());
    args.push(password.to_string());
    args
}

fn platform_supported() -> bool {
    matches!(std::env::consts::OS, "windows" | "linux")
}

pub fn start_hotspot(req: &HotspotRequest) -> Result<HotspotStatus, String> {
    let (ssid, password) = validate_request(req)?;
    if !platform_supported() {
        return Err(format!(
            "Automatic hotspot is not supported on {}. Configure a hotspot manually and enter the device IP.",
            std::env::consts::OS
        ));
    }
    let detail = if cfg!(target_os = "windows") {
        let setup = windows_hotspot_args(&ssid, &password);
        let setup_refs: Vec<&str> = setup.iter().map(String::as_str).collect();
        run_command("netsh", &setup_refs)?;
        run_command("netsh", &["wlan", "start", "hostednetwork"])?
    } else {
        let args = linux_hotspot_args(&req.interface, &ssid, &password);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        run_command("nmcli", &refs)?
    };
    Ok(HotspotStatus {
        active: true,
        supported: true,
        ssid,
        interface: req.interface.trim().to_string(),
        detail,
    })
}

pub fn stop_hotspot() -> Result<HotspotStatus, String> {
    if !platform_supported() {
        return Err(format!(
            "Automatic hotspot is not supported on {}.",
            std::env::consts::OS
        ));
    }
    let detail = if cfg!(target_os = "windows") {
        run_command("netsh", &["wlan", "stop", "hostednetwork"])?
    } else {
        run_command("nmcli", &["con", "down", "Hotspot"])?
    };
    Ok(HotspotStatus {
        active: false,
        supported: true,
        ssid: String::new(),
        interface: String::new(),
        detail,
    })
}

pub fn hotspot_status() -> Result<HotspotStatus, String> {
    if !platform_supported() {
        return Ok(HotspotStatus {
            active: false,
            supported: false,
            ssid: String::new(),
            interface: String::new(),
            detail: format!(
                "Automatic hotspot is not supported on {}.",
                std::env::consts::OS
            ),
        });
    }
    let detail = if cfg!(target_os = "windows") {
        run_command("netsh", &["wlan", "show", "hostednetwork"])?
    } else {
        run_command(
            "nmcli",
            &["-t", "-f", "NAME,TYPE,DEVICE", "con", "show", "--active"],
        )?
    };
    let lowered = detail.to_lowercase();
    let active = if cfg!(target_os = "windows") {
        lowered.contains("started") && !lowered.contains("not started")
    } else {
        lowered.contains("wireless:") || lowered.contains("hotspot")
    };
    let ssid = detail
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            if key.trim().eq_ignore_ascii_case("ssid") {
                Some(value.trim().to_string())
            } else {
                None
            }
        })
        .unwrap_or_default();
    Ok(HotspotStatus {
        active,
        supported: true,
        ssid,
        interface: String::new(),
        detail,
    })
}

pub async fn start_handler(Json(req): Json<HotspotRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || start_hotspot(&req)).await;
    match result {
        Ok(Ok(status)) => Json(serde_json::json!({ "success": true, "status": status })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn stop_handler() -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(stop_hotspot).await;
    match result {
        Ok(Ok(status)) => Json(serde_json::json!({ "success": true, "status": status })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn status_handler() -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(hotspot_status).await;
    match result {
        Ok(Ok(status)) => Json(serde_json::json!({ "success": true, "status": status })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hotspot_credentials() {
        assert!(validate_request(&HotspotRequest {
            ssid: "Lumex-Test".to_string(),
            password: "12345678".to_string(),
            interface: String::new(),
        })
        .is_ok());
        assert!(validate_request(&HotspotRequest {
            ssid: "".to_string(),
            password: "12345678".to_string(),
            interface: String::new(),
        })
        .is_err());
        assert!(validate_request(&HotspotRequest {
            ssid: "Lumex".to_string(),
            password: "short".to_string(),
            interface: String::new(),
        })
        .is_err());
    }

    #[test]
    fn builds_platform_commands_without_shell() {
        let windows = windows_hotspot_args("Lumex-Test", "12345678");
        assert!(windows.iter().any(|arg| arg == "mode=allow"));
        assert!(windows.iter().any(|arg| arg == "ssid=Lumex-Test"));
        let linux = linux_hotspot_args("wlan0", "Lumex-Test", "12345678");
        assert_eq!(linux[3], "ifname");
        assert!(linux.iter().any(|arg| arg == "12345678"));
    }
}
