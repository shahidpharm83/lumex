use crate::{
    android_avd::AndroidAvdState,
    fast_hot_reload::{hot_reload_fast, FastReloadConfig},
};
use axum::{response::IntoResponse, Extension, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, sync::Arc, time::UNIX_EPOCH};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct HotReloadRequest {
    pub package_name: String,
    pub bundle_path: Option<String>,
    pub device_bundle_path: String,
    pub reload_action: String,
    pub receiver_registered_only: bool,
    pub apk_path: Option<String>,
    pub force_full_apk: bool,
    pub serial: Option<String>,
}

impl Default for HotReloadRequest {
    fn default() -> Self {
        let fast = FastReloadConfig::default();
        Self {
            package_name: fast.package_name,
            bundle_path: fast.bundle_path,
            device_bundle_path: fast.device_bundle_path,
            reload_action: fast.reload_action,
            receiver_registered_only: fast.receiver_registered_only,
            apk_path: fast.fallback_apk_path,
            force_full_apk: false,
            serial: fast.serial,
        }
    }
}

impl HotReloadRequest {
    pub fn into_fast_config(self) -> FastReloadConfig {
        FastReloadConfig {
            package_name: self.package_name,
            bundle_path: if self.force_full_apk {
                None
            } else {
                self.bundle_path
            },
            device_bundle_path: self.device_bundle_path,
            reload_action: self.reload_action,
            receiver_registered_only: self.receiver_registered_only,
            fallback_apk_path: self.apk_path,
            serial: self.serial,
        }
    }
}

pub fn file_fingerprint(path: &str) -> Option<(u128, u64)> {
    let metadata = fs::metadata(path).ok()?;
    let modified_ms = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    Some((modified_ms, metadata.len()))
}

pub async fn run_hot_reload(
    state: &Arc<Mutex<AndroidAvdState>>,
    req: HotReloadRequest,
) -> Result<Value, String> {
    let metrics = hot_reload_fast(state, req.into_fast_config()).await?;
    Ok(metrics.as_value())
}

pub async fn run_handler(
    Extension(android): Extension<Arc<Mutex<AndroidAvdState>>>,
    Json(req): Json<HotReloadRequest>,
) -> impl IntoResponse {
    match run_hot_reload(&android, req).await {
        Ok(result) => Json(result),
        Err(error) => Json(json!({ "success": false, "error": error })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn force_full_apk_skips_bundle_path() {
        let req = HotReloadRequest {
            bundle_path: Some("build/ui.lxb".to_string()),
            apk_path: Some("build/app.apk".to_string()),
            force_full_apk: true,
            ..HotReloadRequest::default()
        };
        let fast = req.into_fast_config();
        assert!(fast.bundle_path.is_none());
        assert_eq!(fast.fallback_apk_path.as_deref(), Some("build/app.apk"));
    }

    #[test]
    fn fingerprint_missing_file_is_none() {
        assert!(file_fingerprint("__lumex_missing_bundle__").is_none());
    }
}
