use crate::{
    error_rpc::{serialize_reload_error_notification, ReloadErrorPayload, ReloadErrorStage},
    timing_rpc::serialize_timing_notification,
};
use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::Path,
    process::Command,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct TimedCommandSpec {
    pub program: String,
    pub args: Vec<String>,
    pub working_dir: Option<String>,
}

impl Default for TimedCommandSpec {
    fn default() -> Self {
        Self {
            program: String::new(),
            args: Vec::new(),
            working_dir: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct TimedReloadConfig {
    pub adb_path: String,
    pub serial: String,
    pub package_name: String,
    pub bundle_path: String,
    pub device_bundle_path: String,
    pub reload_action: String,
    pub build_cmd: Option<TimedCommandSpec>,
}

impl Default for TimedReloadConfig {
    fn default() -> Self {
        Self {
            adb_path: "adb".to_string(),
            serial: String::new(),
            package_name: String::new(),
            bundle_path: "build/lumex_ui.lxb".to_string(),
            device_bundle_path: "/data/local/tmp/lumex_ui.lxb".to_string(),
            reload_action: "com.lumex.action.RELOAD_BUNDLE".to_string(),
            build_cmd: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StepTimingReport {
    pub build_ms: u128,
    pub push_ms: u128,
    pub broadcast_ms: u128,
    pub total_ms: u128,
    pub build_output: String,
    pub reload_detail: String,
}

pub fn report_as_value(report: &StepTimingReport) -> Value {
    json!({
        "build_ms": report.build_ms as u64,
        "push_ms": report.push_ms as u64,
        "broadcast_ms": report.broadcast_ms as u64,
        "total_ms": report.total_ms as u64,
        "build_output": report.build_output,
        "reload_detail": report.reload_detail
    })
}

fn epoch_ms_str() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

fn failure(
    stage: ReloadErrorStage,
    elapsed_ms: u128,
    message: String,
    serial: &str,
) -> ReloadErrorPayload {
    ReloadErrorPayload {
        stage,
        elapsed_ms,
        message,
        target_serial: if serial.trim().is_empty() {
            None
        } else {
            Some(serial.to_string())
        },
    }
}

fn run_timed_command(
    label: &str,
    spec: &TimedCommandSpec,
    serial: &str,
) -> Result<(u128, String), ReloadErrorPayload> {
    if spec.program.trim().is_empty() {
        return Err(failure(
            ReloadErrorStage::Build,
            0,
            format!("{label} command program is empty."),
            serial,
        ));
    }
    let start = Instant::now();
    let mut command = Command::new(spec.program.trim());
    command.args(&spec.args);
    if let Some(dir) = spec.working_dir.as_deref().map(str::trim) {
        if !dir.is_empty() {
            command.current_dir(dir);
        }
    }
    let output = command.output().map_err(|error| {
        failure(
            ReloadErrorStage::Build,
            start.elapsed().as_millis(),
            format!("Could not run {label} ({}): {error}", spec.program),
            serial,
        )
    })?;
    let elapsed_ms = start.elapsed().as_millis();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let message = if stderr.is_empty() { stdout } else { stderr };
        return Err(failure(
            ReloadErrorStage::Build,
            elapsed_ms,
            format!("{label} failed ({elapsed_ms} ms): {message}"),
            serial,
        ));
    }
    Ok((
        elapsed_ms,
        if stdout.is_empty() {
            format!("{label} completed.")
        } else {
            stdout
        },
    ))
}

pub fn run_timed_bundle_hot_reload_detailed(
    cfg: &TimedReloadConfig,
) -> Result<StepTimingReport, ReloadErrorPayload> {
    let serial = cfg.serial.trim();
    let adb = if cfg.adb_path.trim().is_empty() {
        "adb"
    } else {
        cfg.adb_path.trim()
    };
    if serial.is_empty() {
        return Err(failure(
            ReloadErrorStage::Watcher,
            0,
            "ADB serial is required.".to_string(),
            serial,
        ));
    }
    if cfg.package_name.trim().is_empty() {
        return Err(failure(
            ReloadErrorStage::Broadcast,
            0,
            "Package name is required.".to_string(),
            serial,
        ));
    }
    let total_start = Instant::now();

    let (build_ms, build_output) = match &cfg.build_cmd {
        Some(spec) => run_timed_command("Build", spec, serial)?,
        None => (0, "Build step skipped.".to_string()),
    };

    if !Path::new(&cfg.bundle_path).is_file() {
        return Err(failure(
            ReloadErrorStage::Build,
            build_ms,
            format!("Bundle file not found: {}", cfg.bundle_path),
            serial,
        ));
    }

    let push_start = Instant::now();
    let push_output = Command::new(adb)
        .args([
            "-s",
            serial,
            "push",
            cfg.bundle_path.as_str(),
            cfg.device_bundle_path.as_str(),
        ])
        .output()
        .map_err(|error| {
            failure(
                ReloadErrorStage::Push,
                push_start.elapsed().as_millis(),
                format!("Could not run adb push: {error}"),
                serial,
            )
        })?;
    let push_ms = push_start.elapsed().as_millis();
    if !push_output.status.success() {
        let stderr = String::from_utf8_lossy(&push_output.stderr)
            .trim()
            .to_string();
        let stdout = String::from_utf8_lossy(&push_output.stdout)
            .trim()
            .to_string();
        let message = if stderr.is_empty() { stdout } else { stderr };
        return Err(failure(
            ReloadErrorStage::Push,
            push_ms,
            format!("adb push failed ({push_ms} ms): {message}"),
            serial,
        ));
    }

    let broadcast_start = Instant::now();
    let timestamp = epoch_ms_str();
    let broadcast_output = Command::new(adb)
        .args([
            "-s",
            serial,
            "shell",
            "am",
            "broadcast",
            "-a",
            cfg.reload_action.as_str(),
            "-p",
            cfg.package_name.as_str(),
            "--receiver-registered-only",
            "--es",
            "bundle_path",
            cfg.device_bundle_path.as_str(),
            "--el",
            "reload_ts",
            timestamp.as_str(),
        ])
        .output()
        .map_err(|error| {
            failure(
                ReloadErrorStage::Broadcast,
                broadcast_start.elapsed().as_millis(),
                format!("Could not run am broadcast: {error}"),
                serial,
            )
        })?;
    let broadcast_ms = broadcast_start.elapsed().as_millis();
    if !broadcast_output.status.success() {
        let stderr = String::from_utf8_lossy(&broadcast_output.stderr)
            .trim()
            .to_string();
        let stdout = String::from_utf8_lossy(&broadcast_output.stdout)
            .trim()
            .to_string();
        let message = if stderr.is_empty() { stdout } else { stderr };
        return Err(failure(
            ReloadErrorStage::Broadcast,
            broadcast_ms,
            format!("am broadcast failed ({broadcast_ms} ms): {message}"),
            serial,
        ));
    }

    let total_ms = total_start.elapsed().as_millis();
    Ok(StepTimingReport {
        build_ms,
        push_ms,
        broadcast_ms,
        total_ms,
        build_output,
        reload_detail: format!(
            "build={} ms | push={} ms | broadcast={} ms | total={} ms",
            build_ms, push_ms, broadcast_ms, total_ms
        ),
    })
}

pub fn run_timed_bundle_hot_reload(cfg: &TimedReloadConfig) -> Result<StepTimingReport, String> {
    run_timed_bundle_hot_reload_detailed(cfg).map_err(|error| error.message)
}

pub async fn run_handler(Json(cfg): Json<TimedReloadConfig>) -> impl IntoResponse {
    let result =
        tokio::task::spawn_blocking(move || run_timed_bundle_hot_reload_detailed(&cfg)).await;
    match result {
        Ok(Ok(report)) => Json(json!({
            "success": true,
            "report": report_as_value(&report),
            "notification": serialize_timing_notification("lumex.hotReload.timing", &report)
        })),
        Ok(Err(error)) => {
            let notification = serialize_reload_error_notification("lumex.hotReload.error", &error);
            Json(json!({
                "success": false,
                "stage": error.stage.as_str(),
                "elapsed_ms": error.elapsed_ms as u64,
                "error": error.message,
                "notification": notification
            }))
        }
        Err(error) => Json(json!({
            "success": false,
            "stage": ReloadErrorStage::Watcher.as_str(),
            "error": error.to_string()
        })),
    }
}

pub async fn simple_run_handler(Json(cfg): Json<TimedReloadConfig>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || run_timed_bundle_hot_reload(&cfg)).await;
    match result {
        Ok(Ok(report)) => Json(json!({
            "success": true,
            "report": report_as_value(&report),
            "notification": serialize_timing_notification("lumex.hotReload.timing", &report)
        })),
        Ok(Err(error)) => Json(json!({ "success": false, "error": error })),
        Err(error) => Json(json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_lumex_bundle_paths() {
        let cfg = TimedReloadConfig::default();
        assert_eq!(cfg.adb_path, "adb");
        assert_eq!(cfg.bundle_path, "build/lumex_ui.lxb");
        assert_eq!(cfg.device_bundle_path, "/data/local/tmp/lumex_ui.lxb");
        assert_eq!(cfg.reload_action, "com.lumex.action.RELOAD_BUNDLE");
        assert!(cfg.build_cmd.is_none());
    }

    #[test]
    fn rejects_missing_serial_with_structured_error() {
        let error = run_timed_bundle_hot_reload_detailed(&TimedReloadConfig::default())
            .expect_err("serial validation should fail");
        assert_eq!(error.stage, ReloadErrorStage::Watcher);
        assert_eq!(error.elapsed_ms, 0);
    }

    #[test]
    fn report_as_value_exposes_numeric_timings() {
        let report = StepTimingReport {
            build_ms: 120,
            push_ms: 45,
            broadcast_ms: 30,
            total_ms: 195,
            build_output: "Bundle compiled".to_string(),
            reload_detail: "build=120 ms".to_string(),
        };
        let value = report_as_value(&report);
        assert_eq!(value.get("build_ms").and_then(Value::as_u64), Some(120));
        assert_eq!(value.get("total_ms").and_then(Value::as_u64), Some(195));
    }
}
