use crate::{
    android_avd::AndroidAvdState,
    hot_reload::{file_fingerprint, run_hot_reload, HotReloadRequest},
};
use axum::{
    response::{IntoResponse, Response},
    Extension, Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
use tokio::{sync::Mutex, task::JoinHandle, time::sleep};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct WatchConfig {
    pub poll_interval_ms: u64,
    pub debounce_ms: u64,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 350,
            debounce_ms: 250,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct HotReloadWatchRequest {
    #[serde(flatten)]
    pub reload: HotReloadRequest,
    #[serde(default)]
    pub watch: WatchConfig,
}

pub struct HotReloadWatcherState {
    pub running: bool,
    pub stop: Arc<AtomicBool>,
    pub handle: Option<JoinHandle<()>>,
    pub last_event: Option<Value>,
    pub last_error: Option<String>,
}

impl Default for HotReloadWatcherState {
    fn default() -> Self {
        Self {
            running: false,
            stop: Arc::new(AtomicBool::new(false)),
            handle: None,
            last_event: None,
            last_error: None,
        }
    }
}

pub fn target_watch_path(cfg: &HotReloadRequest) -> Option<String> {
    if let Some(bundle) = cfg.bundle_path.as_deref().map(str::trim) {
        if !bundle.is_empty() {
            return Some(bundle.to_string());
        }
    }
    cfg.apk_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

pub async fn stop_watcher(state: &Arc<Mutex<HotReloadWatcherState>>) {
    let (stop, handle) = {
        let mut guard = state.lock().await;
        guard.stop.store(true, Ordering::Relaxed);
        guard.running = false;
        (guard.stop.clone(), guard.handle.take())
    };
    stop.store(true, Ordering::Relaxed);
    if let Some(handle) = handle {
        handle.abort();
    }
}

pub async fn start_watcher(
    android: Arc<Mutex<AndroidAvdState>>,
    state: Arc<Mutex<HotReloadWatcherState>>,
    req: HotReloadWatchRequest,
) -> Result<(), String> {
    let watch_path = target_watch_path(&req.reload)
        .ok_or_else(|| "No bundle_path or apk_path is configured for watching.".to_string())?;
    stop_watcher(&state).await;
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state.lock().await;
        guard.running = true;
        guard.stop = Arc::clone(&stop);
        guard.last_error = None;
    }
    let event_state = Arc::clone(&state);
    let poll = Duration::from_millis(req.watch.poll_interval_ms.max(50));
    let debounce = Duration::from_millis(req.watch.debounce_ms.min(5000));
    let handle = tokio::spawn(async move {
        let mut last_seen = file_fingerprint(&watch_path);
        let mut last_applied = last_seen;
        while !stop.load(Ordering::Relaxed) {
            sleep(poll).await;
            let current = file_fingerprint(&watch_path);
            if current == last_seen {
                continue;
            }
            last_seen = current;
            sleep(debounce).await;
            let settled = file_fingerprint(&watch_path);
            if settled.is_none() || settled == last_applied {
                continue;
            }
            last_seen = settled;
            last_applied = settled;
            let event = match run_hot_reload(&android, req.reload.clone()).await {
                Ok(result) => {
                    json!({ "success": true, "watch_path": watch_path, "result": result })
                }
                Err(error) => {
                    json!({ "success": false, "watch_path": watch_path, "error": error })
                }
            };
            let mut guard = event_state.lock().await;
            guard.last_event = Some(event.clone());
            guard.last_error = if event.get("success").and_then(Value::as_bool) == Some(true) {
                None
            } else {
                event
                    .get("error")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            };
        }
    });
    let mut guard = state.lock().await;
    guard.handle = Some(handle);
    Ok(())
}

pub async fn start_handler(
    Extension(android): Extension<Arc<Mutex<AndroidAvdState>>>,
    Extension(state): Extension<Arc<Mutex<HotReloadWatcherState>>>,
    Json(req): Json<HotReloadWatchRequest>,
) -> Response {
    match start_watcher(android, state, req).await {
        Ok(_) => Json(json!({ "success": true, "running": true })).into_response(),
        Err(error) => Json(json!({ "success": false, "error": error })).into_response(),
    }
}

pub async fn stop_handler(
    Extension(state): Extension<Arc<Mutex<HotReloadWatcherState>>>,
) -> impl IntoResponse {
    stop_watcher(&state).await;
    Json(json!({ "success": true, "running": false }))
}

pub async fn status_handler(
    Extension(state): Extension<Arc<Mutex<HotReloadWatcherState>>>,
) -> impl IntoResponse {
    let guard = state.lock().await;
    Json(json!({
        "success": true,
        "running": guard.running,
        "last_event": guard.last_event,
        "error": guard.last_error
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_bundle_path_over_apk_path() {
        let mut cfg = HotReloadRequest::default();
        cfg.bundle_path = Some("build/ui.lxb".to_string());
        cfg.apk_path = Some("build/app.apk".to_string());
        assert_eq!(target_watch_path(&cfg).as_deref(), Some("build/ui.lxb"));
    }
}
