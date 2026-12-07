use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::Path,
    process::Command,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use crate::lumex_device_manager::{
    select_from_devices, DeviceKind, LumexDevice, LumexDeviceManager, WirelessEndpoint,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LumexPipelineConfig {
    pub adb_path: String,
    pub package_name: String,
    pub bundle_path: String,
    pub device_bundle_path: String,
    pub reload_action: String,
    pub wireless_endpoint: Option<WirelessEndpoint>,
    pub preferred_serial: Option<String>,
    pub prefer_wireless: bool,
    pub backend_changed: bool,
    pub fallback_apk_path: Option<String>,
}

impl Default for LumexPipelineConfig {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
            package_name: String::new(),
            bundle_path: "build/lumex_ui.lxb".to_string(),
            device_bundle_path: "/data/local/tmp/lumex_ui.lxb".to_string(),
            reload_action: "com.lumex.action.RELOAD_BUNDLE".to_string(),
            wireless_endpoint: None,
            preferred_serial: None,
            prefer_wireless: false,
            backend_changed: false,
            fallback_apk_path: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct LumexFastPipelineConfig {
    pub adb_path: String,
    pub package_name: String,
    pub bundle_path: String,
    pub device_bundle_path: String,
    pub reload_action: String,
    pub wireless_endpoint: Option<WirelessEndpoint>,
    pub preferred_serial: Option<String>,
    pub prefer_wireless: bool,
    pub fallback_apk_path: Option<String>,
}

impl Default for LumexFastPipelineConfig {
    fn default() -> Self {
        let config = LumexPipelineConfig::default();
        Self {
            adb_path: config.adb_path,
            package_name: config.package_name,
            bundle_path: config.bundle_path,
            device_bundle_path: config.device_bundle_path,
            reload_action: config.reload_action,
            wireless_endpoint: config.wireless_endpoint,
            preferred_serial: config.preferred_serial,
            prefer_wireless: config.prefer_wireless,
            fallback_apk_path: config.fallback_apk_path,
        }
    }
}

impl From<LumexFastPipelineConfig> for LumexPipelineConfig {
    fn from(config: LumexFastPipelineConfig) -> Self {
        Self {
            adb_path: config.adb_path,
            package_name: config.package_name,
            bundle_path: config.bundle_path,
            device_bundle_path: config.device_bundle_path,
            reload_action: config.reload_action,
            wireless_endpoint: config.wireless_endpoint,
            preferred_serial: config.preferred_serial,
            prefer_wireless: config.prefer_wireless,
            backend_changed: false,
            fallback_apk_path: config.fallback_apk_path,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LumexPipelineReport {
    pub target_serial: String,
    pub target_kind: DeviceKind,
    pub resolve_ms: u128,
    pub push_ms: u128,
    pub broadcast_ms: u128,
    pub install_ms: u128,
    pub launch_ms: u128,
    pub total_ms: u128,
    pub used_fallback_apk: bool,
    pub direct_backend_trigger: bool,
    pub summary: String,
}

pub type LumexFastPipelineReport = LumexPipelineReport;

impl LumexPipelineReport {
    pub fn as_value(&self) -> Value {
        json!({
            "success": true,
            "target_serial": self.target_serial,
            "target_kind": self.target_kind,
            "resolve_ms": self.resolve_ms as u64,
            "push_ms": self.push_ms as u64,
            "broadcast_ms": self.broadcast_ms as u64,
            "install_ms": self.install_ms as u64,
            "launch_ms": self.launch_ms as u64,
            "total_ms": self.total_ms as u64,
            "used_fallback_apk": self.used_fallback_apk,
            "direct_backend_trigger": self.direct_backend_trigger,
            "summary": self.summary
        })
    }
}

fn epoch_ms_str() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

fn apk_path_or_error(path: Option<&str>, reason: &str) -> Result<String, String> {
    let trimmed = path.map(str::trim).unwrap_or_default();
    if trimmed.is_empty() || !Path::new(trimmed).is_file() {
        return Err(format!("{reason}; APK not found at '{trimmed}'."));
    }
    Ok(trimmed.to_string())
}

fn run_fallback_apk_install_and_launch(
    adb_bin: &str,
    serial: &str,
    package_name: &str,
    apk_path: &str,
    trigger_reason: &str,
) -> Result<(u128, u128), String> {
    let install_start = Instant::now();
    let install_output = Command::new(adb_bin)
        .args(["-s", serial, "install", "-r", "-t", apk_path])
        .output()
        .map_err(|error| format!("Could not run APK install ({serial}): {error}"))?;
    let install_ms = install_start.elapsed().as_millis();
    let install_stdout = String::from_utf8_lossy(&install_output.stdout)
        .trim()
        .to_string();
    let install_stderr = String::from_utf8_lossy(&install_output.stderr)
        .trim()
        .to_string();
    let install_detail = if install_stderr.is_empty() {
        install_stdout
    } else {
        install_stderr
    };
    if !install_output.status.success()
        || install_detail.to_ascii_lowercase().contains("failure")
        || install_detail.to_ascii_lowercase().contains("failed")
    {
        return Err(format!(
            "{trigger_reason}; APK install failed ({install_ms} ms): {install_detail}"
        ));
    }

    let launch_start = Instant::now();
    let launch_output = Command::new(adb_bin)
        .args([
            "-s",
            serial,
            "shell",
            "monkey",
            "-p",
            package_name,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ])
        .output()
        .map_err(|error| format!("Could not run app launch ({serial}): {error}"))?;
    let launch_ms = launch_start.elapsed().as_millis();
    let launch_stdout = String::from_utf8_lossy(&launch_output.stdout)
        .trim()
        .to_string();
    let launch_stderr = String::from_utf8_lossy(&launch_output.stderr)
        .trim()
        .to_string();
    let launch_detail = if launch_stderr.is_empty() {
        launch_stdout
    } else {
        launch_stderr
    };
    if !launch_output.status.success() || launch_detail.contains("No activities found") {
        return Err(format!(
            "APK installed ({install_ms} ms), but launch failed ({launch_ms} ms): {launch_detail}"
        ));
    }
    Ok((install_ms, launch_ms))
}

fn resolve_pipeline_target(
    manager: &LumexDeviceManager,
    cfg: &LumexPipelineConfig,
) -> Result<LumexDevice, String> {
    if let Some(endpoint) = cfg.wireless_endpoint.as_ref() {
        let device = manager.connect_wireless(endpoint)?;
        if !device.is_ready() {
            return Err(format!(
                "Wireless device '{}' is not ready (state='{}').",
                device.serial, device.state
            ));
        }
        return Ok(device);
    }
    let devices = manager.scan_devices()?;
    if let Some(serial) = cfg.preferred_serial.as_deref().map(str::trim) {
        if !serial.is_empty() {
            let device = devices
                .into_iter()
                .find(|device| device.serial == serial)
                .ok_or_else(|| format!("Preferred device '{serial}' was not found."))?;
            if !device.is_ready() {
                return Err(format!(
                    "Preferred device '{serial}' is not ready (state='{}').",
                    device.state
                ));
            }
            return Ok(device);
        }
    }
    select_from_devices(devices, cfg.prefer_wireless)
}

pub fn run_lumex_deploy_step(cfg: &LumexPipelineConfig) -> Result<LumexPipelineReport, String> {
    let package_name = cfg.package_name.trim();
    if package_name.is_empty() {
        return Err("Package name is required.".to_string());
    }
    let device_bundle_path = cfg.device_bundle_path.trim();
    let reload_action = cfg.reload_action.trim();
    let bundle_path = cfg.bundle_path.trim();
    let bundle_exists = !bundle_path.is_empty() && Path::new(bundle_path).is_file();

    if cfg.backend_changed {
        apk_path_or_error(
            cfg.fallback_apk_path.as_deref(),
            "Backend or native files changed; an APK is required",
        )?;
    } else {
        if device_bundle_path.is_empty() {
            return Err("Device bundle path is required.".to_string());
        }
        if reload_action.is_empty() {
            return Err("Reload broadcast action is required.".to_string());
        }
        if !bundle_exists {
            apk_path_or_error(
                cfg.fallback_apk_path.as_deref(),
                "Bundle file is unavailable",
            )?;
        }
    }

    let total_start = Instant::now();
    let manager = LumexDeviceManager::new(&cfg.adb_path);
    let resolve_start = Instant::now();
    let target = resolve_pipeline_target(&manager, cfg)?;
    let resolve_ms = resolve_start.elapsed().as_millis();

    if cfg.backend_changed {
        let reason = "Backend/native changes detected";
        let apk_path = apk_path_or_error(
            cfg.fallback_apk_path.as_deref(),
            "Backend or native files changed; an APK is required",
        )?;
        let (install_ms, launch_ms) = run_fallback_apk_install_and_launch(
            &manager.adb_path,
            &target.serial,
            package_name,
            &apk_path,
            reason,
        )?;
        let total_ms = total_start.elapsed().as_millis();
        return Ok(LumexPipelineReport {
            target_serial: target.serial.clone(),
            target_kind: target.kind,
            resolve_ms,
            push_ms: 0,
            broadcast_ms: 0,
            install_ms,
            launch_ms,
            total_ms,
            used_fallback_apk: true,
            direct_backend_trigger: true,
            summary: format!(
                "[{} / {:?}] Direct backend APK OK | resolve={} ms | install={} ms | launch={} ms | total={} ms",
                target.serial, target.kind, resolve_ms, install_ms, launch_ms, total_ms
            ),
        });
    }

    let mut push_ms: u128 = 0;
    let mut broadcast_ms: u128 = 0;
    let mut fast_error: Option<String> = None;

    if !bundle_exists {
        fast_error = Some(format!("Bundle file not found: {}", cfg.bundle_path));
    } else {
        let push_start = Instant::now();
        let push_output = Command::new(&manager.adb_path)
            .args([
                "-s",
                target.serial.as_str(),
                "push",
                bundle_path,
                device_bundle_path,
            ])
            .output()
            .map_err(|error| format!("Could not run adb push ({}): {error}", target.serial))?;
        push_ms = push_start.elapsed().as_millis();
        if !push_output.status.success() {
            let stderr = String::from_utf8_lossy(&push_output.stderr)
                .trim()
                .to_string();
            let stdout = String::from_utf8_lossy(&push_output.stdout)
                .trim()
                .to_string();
            let detail = if stderr.is_empty() { stdout } else { stderr };
            fast_error = Some(format!("adb push failed ({push_ms} ms): {detail}"));
        } else {
            let broadcast_start = Instant::now();
            let timestamp = epoch_ms_str();
            let broadcast_output = Command::new(&manager.adb_path)
                .args([
                    "-s",
                    target.serial.as_str(),
                    "shell",
                    "am",
                    "broadcast",
                    "-a",
                    reload_action,
                    "-p",
                    package_name,
                    "--receiver-registered-only",
                    "--es",
                    "bundle_path",
                    device_bundle_path,
                    "--el",
                    "reload_ts",
                    timestamp.as_str(),
                ])
                .output()
                .map_err(|error| {
                    format!(
                        "Could not run reload broadcast ({}): {error}",
                        target.serial
                    )
                })?;
            broadcast_ms = broadcast_start.elapsed().as_millis();
            if !broadcast_output.status.success() {
                let stderr = String::from_utf8_lossy(&broadcast_output.stderr)
                    .trim()
                    .to_string();
                let stdout = String::from_utf8_lossy(&broadcast_output.stdout)
                    .trim()
                    .to_string();
                let detail = if stderr.is_empty() { stdout } else { stderr };
                fast_error = Some(format!(
                    "Reload broadcast failed ({broadcast_ms} ms): {detail}"
                ));
            }
        }
    }

    let total_ms = total_start.elapsed().as_millis();
    if fast_error.is_none() {
        return Ok(LumexPipelineReport {
            target_serial: target.serial.clone(),
            target_kind: target.kind,
            resolve_ms,
            push_ms,
            broadcast_ms,
            install_ms: 0,
            launch_ms: 0,
            total_ms,
            used_fallback_apk: false,
            direct_backend_trigger: false,
            summary: format!(
                "[{} / {:?}] Fast UI OK | resolve={} ms | push={} ms | broadcast={} ms | total={} ms",
                target.serial, target.kind, resolve_ms, push_ms, broadcast_ms, total_ms
            ),
        });
    }

    let reason = fast_error.unwrap_or_else(|| "Fast reload failed.".to_string());
    let apk_path = apk_path_or_error(
        cfg.fallback_apk_path.as_deref(),
        &format!("{reason}; an APK is required"),
    )?;
    let (install_ms, launch_ms) = run_fallback_apk_install_and_launch(
        &manager.adb_path,
        &target.serial,
        package_name,
        &apk_path,
        &reason,
    )?;
    let total_ms = total_start.elapsed().as_millis();
    Ok(LumexPipelineReport {
        target_serial: target.serial.clone(),
        target_kind: target.kind,
        resolve_ms,
        push_ms,
        broadcast_ms,
        install_ms,
        launch_ms,
        total_ms,
        used_fallback_apk: true,
        direct_backend_trigger: false,
        summary: format!(
            "[{} / {:?}] Fallback APK OK ({reason}) | resolve={} ms | install={} ms | launch={} ms | total={} ms",
            target.serial, target.kind, resolve_ms, install_ms, launch_ms, total_ms
        ),
    })
}

pub fn run_fast_reload_with_device_manager(
    cfg: &LumexFastPipelineConfig,
) -> Result<LumexFastPipelineReport, String> {
    run_lumex_deploy_step(&cfg.clone().into())
}

pub async fn deploy_handler(Json(cfg): Json<LumexPipelineConfig>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || run_lumex_deploy_step(&cfg)).await;
    match result {
        Ok(Ok(report)) => Json(report.as_value()),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn fast_handler(Json(cfg): Json<LumexFastPipelineConfig>) -> impl IntoResponse {
    let result =
        tokio::task::spawn_blocking(move || run_fast_reload_with_device_manager(&cfg)).await;
    match result {
        Ok(Ok(report)) => Json(report.as_value()),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_lumex_bundle_path() {
        let config = LumexPipelineConfig::default();
        assert_eq!(config.bundle_path, "build/lumex_ui.lxb");
        assert_eq!(config.device_bundle_path, "/data/local/tmp/lumex_ui.lxb");
        assert!(!config.backend_changed);
    }

    #[test]
    fn fast_config_converts_to_ui_mode() {
        let config: LumexPipelineConfig = LumexFastPipelineConfig::default().into();
        assert!(!config.backend_changed);
        assert_eq!(config.bundle_path, "build/lumex_ui.lxb");
    }

    #[test]
    fn rejects_missing_package_before_any_adb_work() {
        let error = run_lumex_deploy_step(&LumexPipelineConfig::default()).unwrap_err();
        assert!(error.contains("Package name"));
    }

    #[test]
    fn backend_mode_requires_apk_before_any_adb_work() {
        let config = LumexPipelineConfig {
            package_name: "com.lumex.sample".to_string(),
            backend_changed: true,
            ..LumexPipelineConfig::default()
        };
        let error = run_lumex_deploy_step(&config).unwrap_err();
        assert!(error.contains("APK is required"));
    }

    #[test]
    fn report_as_value_exposes_timings() {
        let report = LumexPipelineReport {
            target_serial: "emulator-5554".to_string(),
            target_kind: DeviceKind::Usb,
            resolve_ms: 12,
            push_ms: 34,
            broadcast_ms: 56,
            install_ms: 0,
            launch_ms: 0,
            total_ms: 102,
            used_fallback_apk: false,
            direct_backend_trigger: false,
            summary: "ok".to_string(),
        };
        let value = report.as_value();
        assert_eq!(value.get("resolve_ms").and_then(Value::as_u64), Some(12));
        assert_eq!(value.get("total_ms").and_then(Value::as_u64), Some(102));
    }
}
