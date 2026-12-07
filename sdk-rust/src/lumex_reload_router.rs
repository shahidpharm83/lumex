use crate::{
    android_avd::AndroidAvdState,
    hot_reload::{run_hot_reload, HotReloadRequest},
};
use axum::{
    response::{IntoResponse, Response},
    Extension, Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, UNIX_EPOCH},
};
use tokio::{
    sync::Mutex,
    task::JoinHandle,
    time::{sleep, timeout},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Backend,
    Frontend,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReloadAction {
    FullApk,
    FastBundle,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct RouterMarkers {
    pub backend: Vec<String>,
    pub frontend: Vec<String>,
}

impl Default for RouterMarkers {
    fn default() -> Self {
        Self {
            backend: vec![
                "backend".to_string(),
                "sdk-rust/src/agent.rs".to_string(),
                "sdk-rust/src/compiler".to_string(),
                "sdk-rust/src/main.rs".to_string(),
                "sdk-rust/Cargo.toml".to_string(),
                "server.js".to_string(),
            ],
            frontend: vec![
                "frontend".to_string(),
                "public".to_string(),
                "src/ui".to_string(),
                "assets".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LumexReloadRouterRequest {
    pub watch_path: String,
    #[serde(flatten)]
    pub reload: HotReloadRequest,
    #[serde(default)]
    pub watch: WatchConfig,
    #[serde(default)]
    pub markers: RouterMarkers,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct WatchConfig {
    pub poll_interval_ms: u64,
    pub debounce_ms: u64,
    pub build_timeout_secs: u64,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 350,
            debounce_ms: 250,
            build_timeout_secs: 180,
        }
    }
}

pub struct LumexReloadRouterState {
    pub running: bool,
    pub stop: Arc<AtomicBool>,
    pub handle: Option<JoinHandle<()>>,
    pub last_event: Option<Value>,
    pub last_error: Option<String>,
}

impl Default for LumexReloadRouterState {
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

fn matches_marker(normalized: &str, markers: &[String]) -> bool {
    markers.iter().any(|marker| {
        let marker = marker.trim().trim_start_matches('/').replace('\\', "/");
        !marker.is_empty() && normalized.contains(&marker)
    })
}

pub fn classify_change(path: &str, markers: &RouterMarkers) -> ChangeKind {
    let normalized = path.replace('\\', "/");
    if matches_marker(&normalized, &markers.backend) {
        return ChangeKind::Backend;
    }
    if matches_marker(&normalized, &markers.frontend) {
        return ChangeKind::Frontend;
    }
    if normalized.ends_with(".lumex") || normalized.contains("/public/") {
        return ChangeKind::Frontend;
    }
    ChangeKind::Unknown
}

pub fn decide_action(kind: ChangeKind, force_full_apk: bool) -> ReloadAction {
    if force_full_apk || kind != ChangeKind::Frontend {
        ReloadAction::FullApk
    } else {
        ReloadAction::FastBundle
    }
}

fn should_ignore(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| matches!(name, ".git" | "target" | "build" | "node_modules"))
        .unwrap_or(false)
}

fn stamp(path: &Path) -> Option<(PathBuf, u128, u64)> {
    let metadata = fs::metadata(path).ok()?;
    let modified_ms = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    Some((path.to_path_buf(), modified_ms, metadata.len()))
}

fn collect_files(path: &Path, out: &mut Vec<(PathBuf, u128, u64)>) {
    if path.is_file() {
        if let Some(value) = stamp(path) {
            out.push(value);
        }
        return;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let entry_path = entry.path();
        if should_ignore(&entry_path) {
            continue;
        }
        if entry_path.is_dir() {
            collect_files(&entry_path, out);
        } else if let Some(value) = stamp(&entry_path) {
            out.push(value);
        }
    }
}

pub fn snapshot(root: &Path) -> Vec<(PathBuf, u128, u64)> {
    let mut entries = Vec::new();
    collect_files(root, &mut entries);
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    entries
}

fn changed_paths(before: &[(PathBuf, u128, u64)], after: &[(PathBuf, u128, u64)]) -> Vec<String> {
    let before: std::collections::HashMap<&PathBuf, (u128, u64)> = before
        .iter()
        .map(|entry| (&entry.0, (entry.1, entry.2)))
        .collect();
    after
        .iter()
        .filter(|entry| before.get(&entry.0) != Some(&(entry.1, entry.2)))
        .map(|entry| entry.0.to_string_lossy().to_string())
        .collect()
}

pub async fn stop_watcher(state: &Arc<Mutex<LumexReloadRouterState>>) {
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
    state: Arc<Mutex<LumexReloadRouterState>>,
    req: LumexReloadRouterRequest,
) -> Result<(), String> {
    let root = PathBuf::from(&req.watch_path);
    if !root.exists() {
        return Err(format!("Watch path not found: {}", req.watch_path));
    }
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
    let build_timeout = Duration::from_secs(req.watch.build_timeout_secs.max(1));
    let handle = tokio::spawn(async move {
        let mut last_seen = snapshot(&root);
        let mut last_applied = last_seen.clone();
        while !stop.load(Ordering::Relaxed) {
            sleep(poll).await;
            let current = snapshot(&root);
            if current == last_seen {
                continue;
            }
            last_seen = current;
            sleep(debounce).await;
            let settled = snapshot(&root);
            if settled == last_applied {
                continue;
            }
            last_seen = settled.clone();
            let paths = changed_paths(&last_applied, &settled);
            if paths.is_empty() {
                continue;
            }
            let kinds: Vec<ChangeKind> = paths
                .iter()
                .map(|path| classify_change(path, &req.markers))
                .collect();
            let kind = if kinds.iter().any(|kind| *kind == ChangeKind::Backend) {
                ChangeKind::Backend
            } else if kinds.iter().any(|kind| *kind == ChangeKind::Unknown) {
                ChangeKind::Unknown
            } else {
                ChangeKind::Frontend
            };
            let action = decide_action(kind, req.reload.force_full_apk);
            last_applied = settled;
            let mut reload = req.reload.clone();
            reload.force_full_apk = action == ReloadAction::FullApk;
            let result = timeout(build_timeout, run_hot_reload(&android, reload))
                .await
                .map_err(|_| {
                    format!(
                        "Reload timed out after {} seconds",
                        req.watch.build_timeout_secs
                    )
                })
                .and_then(|result| result);
            let event = match result {
                Ok(result) => json!({
                    "success": true,
                    "kind": kind,
                    "action": action,
                    "changed_paths": paths,
                    "result": result
                }),
                Err(error) => json!({
                    "success": false,
                    "kind": kind,
                    "action": action,
                    "changed_paths": paths,
                    "error": error
                }),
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
    Extension(state): Extension<Arc<Mutex<LumexReloadRouterState>>>,
    Json(req): Json<LumexReloadRouterRequest>,
) -> Response {
    match start_watcher(android, state, req).await {
        Ok(_) => Json(json!({ "success": true, "running": true })).into_response(),
        Err(error) => Json(json!({ "success": false, "error": error })).into_response(),
    }
}

pub async fn stop_handler(
    Extension(state): Extension<Arc<Mutex<LumexReloadRouterState>>>,
) -> impl IntoResponse {
    stop_watcher(&state).await;
    Json(json!({ "success": true, "running": false }))
}

pub async fn status_handler(
    Extension(state): Extension<Arc<Mutex<LumexReloadRouterState>>>,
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
    fn classifies_backend_changes() {
        let markers = RouterMarkers::default();
        assert_eq!(
            classify_change("D:/app/sdk-rust/src/agent.rs", &markers),
            ChangeKind::Backend
        );
        assert_eq!(
            classify_change("D:/app/public/index.html", &markers),
            ChangeKind::Frontend
        );
        assert_eq!(
            classify_change("D:/app/lib/main.lumex", &markers),
            ChangeKind::Frontend
        );
        assert_eq!(
            classify_change("D:/app/README.md", &markers),
            ChangeKind::Unknown
        );
    }

    #[test]
    fn unknown_routes_to_full_apk() {
        assert_eq!(
            decide_action(ChangeKind::Unknown, false),
            ReloadAction::FullApk
        );
        assert_eq!(
            decide_action(ChangeKind::Backend, false),
            ReloadAction::FullApk
        );
        assert_eq!(
            decide_action(ChangeKind::Frontend, false),
            ReloadAction::FastBundle
        );
        assert_eq!(
            decide_action(ChangeKind::Frontend, true),
            ReloadAction::FullApk
        );
    }
}
