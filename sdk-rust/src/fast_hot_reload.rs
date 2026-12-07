use crate::android_avd::{adb_args_for, launch_launcher_intent, AndroidAvdState};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::Path,
    sync::Arc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct FastReloadConfig {
    pub package_name: String,
    pub bundle_path: Option<String>,
    pub device_bundle_path: String,
    pub reload_action: String,
    pub receiver_registered_only: bool,
    pub fallback_apk_path: Option<String>,
    pub serial: Option<String>,
}

impl Default for FastReloadConfig {
    fn default() -> Self {
        Self {
            package_name: String::new(),
            bundle_path: None,
            device_bundle_path: "/data/local/tmp/lumex_ui.lxb".to_string(),
            reload_action: "com.lumex.action.RELOAD_BUNDLE".to_string(),
            receiver_registered_only: true,
            fallback_apk_path: None,
            serial: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReloadStrategyUsed {
    FastBundlePush,
    FullApkInstall,
}

#[derive(Debug, Clone, Serialize)]
pub struct FastReloadMetrics {
    pub strategy: ReloadStrategyUsed,
    pub push_ms: u128,
    pub broadcast_ms: u128,
    pub total_ms: u128,
    pub used_fallback_apk: bool,
    pub detail: String,
}

impl FastReloadMetrics {
    pub fn as_value(&self) -> Value {
        json!({
            "success": true,
            "strategy": self.strategy,
            "push_ms": self.push_ms as u64,
            "broadcast_ms": self.broadcast_ms as u64,
            "total_ms": self.total_ms as u64,
            "used_fallback_apk": self.used_fallback_apk,
            "detail": self.detail
        })
    }
}

fn epoch_ms_str() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

pub async fn hot_reload_fast(
    state: &Arc<Mutex<AndroidAvdState>>,
    cfg: FastReloadConfig,
) -> Result<FastReloadMetrics, String> {
    if cfg.package_name.trim().is_empty() {
        return Err("Package name is required.".to_string());
    }
    let serial = cfg.serial.as_deref();
    let total_start = Instant::now();
    let fast_error: Option<String>;

    if let Some(bundle_path) = cfg
        .bundle_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if Path::new(bundle_path).is_file() {
            let push_start = Instant::now();
            adb_args_for(
                state,
                serial,
                &["push", bundle_path, cfg.device_bundle_path.as_str()],
                30,
            )
            .await
            .map_err(|error| format!("adb push failed: {error}"))?;
            let push_ms = push_start.elapsed().as_millis();

            let timestamp = epoch_ms_str();
            let mut broadcast_args = vec![
                "shell",
                "am",
                "broadcast",
                "-a",
                cfg.reload_action.as_str(),
                "-p",
                cfg.package_name.as_str(),
            ];
            if cfg.receiver_registered_only {
                broadcast_args.push("--receiver-registered-only");
            }
            broadcast_args.extend([
                "--es",
                "bundle_path",
                cfg.device_bundle_path.as_str(),
                "--el",
                "reload_ts",
                timestamp.as_str(),
            ]);
            let broadcast_start = Instant::now();
            match adb_args_for(state, serial, &broadcast_args, 20).await {
                Ok(_) => {
                    let broadcast_ms = broadcast_start.elapsed().as_millis();
                    let total_ms = total_start.elapsed().as_millis();
                    return Ok(FastReloadMetrics {
                        strategy: ReloadStrategyUsed::FastBundlePush,
                        push_ms,
                        broadcast_ms,
                        total_ms,
                        used_fallback_apk: false,
                        detail: format!(
                            "Fast reload completed in {} ms (push {} ms, broadcast {} ms)",
                            total_ms, push_ms, broadcast_ms
                        ),
                    });
                }
                Err(error) => {
                    fast_error = Some(format!("Reload broadcast failed: {error}"));
                }
            }
        } else {
            fast_error = Some(format!("Bundle file not found: {bundle_path}"));
        }
    } else {
        fast_error = Some("No bundle path was provided for fast reload.".to_string());
    }

    let apk_path = cfg
        .fallback_apk_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| match fast_error {
            Some(error) => format!("{error} No fallback APK is configured."),
            None => "No fallback APK is configured.".to_string(),
        })?;
    if !Path::new(apk_path).is_file() {
        return Err(format!("Fallback APK file not found: {apk_path}"));
    }

    let _ = adb_args_for(
        state,
        serial,
        &["shell", "am", "force-stop", cfg.package_name.as_str()],
        12,
    )
    .await;
    let install_output = adb_args_for(state, serial, &["install", "-r", "-t", apk_path], 180)
        .await
        .map_err(|error| format!("Fallback APK install failed: {error}"))?;
    let installed = String::from_utf8_lossy(&install_output).trim().to_string();
    let lowered = installed.to_ascii_lowercase();
    if lowered.contains("failure") || lowered.contains("failed") {
        return Err(format!("Fallback APK install failed: {installed}"));
    }
    launch_launcher_intent(state, serial, &cfg.package_name)
        .await
        .map_err(|error| format!("Fallback app launch failed: {error}"))?;

    let total_ms = total_start.elapsed().as_millis();
    Ok(FastReloadMetrics {
        strategy: ReloadStrategyUsed::FullApkInstall,
        push_ms: 0,
        broadcast_ms: 0,
        total_ms,
        used_fallback_apk: true,
        detail: format!("Fallback APK installed and launched in {} ms", total_ms),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_reload_config_matches_lumex_paths() {
        let cfg = FastReloadConfig::default();
        assert_eq!(cfg.device_bundle_path, "/data/local/tmp/lumex_ui.lxb");
        assert_eq!(cfg.reload_action, "com.lumex.action.RELOAD_BUNDLE");
        assert!(cfg.receiver_registered_only);
    }

    #[test]
    fn serialized_metrics_include_timings() {
        let metrics = FastReloadMetrics {
            strategy: ReloadStrategyUsed::FastBundlePush,
            push_ms: 12,
            broadcast_ms: 8,
            total_ms: 20,
            used_fallback_apk: false,
            detail: "ok".to_string(),
        };
        let value = metrics.as_value();
        assert_eq!(
            value.get("strategy").and_then(Value::as_str),
            Some("fast_bundle_push")
        );
        assert_eq!(value.get("push_ms").and_then(Value::as_u64), Some(12));
    }
}
