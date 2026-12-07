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

#[derive(Debug, Clone, Deserialize)]
pub struct LxBuildHookConfig {
    pub source_root: String,
    pub compiler_path: String,
    #[serde(default = "default_entry_file")]
    pub entry_file: String,
    #[serde(default)]
    pub compiler_args: Vec<String>,
    #[serde(default)]
    pub working_dir: Option<String>,
    #[serde(default = "default_build_timeout_secs")]
    pub timeout_secs: u64,
}

fn default_entry_file() -> String {
    "lib/main.lumex".to_string()
}

fn default_build_timeout_secs() -> u64 {
    180
}

fn resolved_entry_path(cfg: &LxBuildHookConfig) -> PathBuf {
    let root = PathBuf::from(&cfg.source_root);
    if root.is_file() {
        root
    } else {
        root.join(&cfg.entry_file)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct LxWatchConfig {
    pub poll_interval_ms: u64,
    pub debounce_ms: u64,
}

impl Default for LxWatchConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 350,
            debounce_ms: 250,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LxHotReloadRequest {
    pub build: LxBuildHookConfig,
    #[serde(flatten)]
    pub reload: HotReloadRequest,
    #[serde(default)]
    pub watch: LxWatchConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LxPipelineStage {
    BuildStarted,
    BuildSucceeded,
    BuildFailed,
    ReloadCompleted,
}

pub struct LxWatcherState {
    pub running: bool,
    pub stop: Arc<AtomicBool>,
    pub handle: Option<JoinHandle<()>>,
    pub last_event: Option<Value>,
    pub last_error: Option<String>,
}

impl Default for LxWatcherState {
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

fn should_ignore(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| matches!(name, "target" | "build" | ".git" | "node_modules"))
        .unwrap_or(false)
}

fn is_lumex_source(path: &Path) -> bool {
    path.extension().and_then(|value| value.to_str()) == Some("lumex")
}

fn single_file_stamp(path: &Path) -> Option<(PathBuf, u128, u64)> {
    let metadata = fs::metadata(path).ok()?;
    let modified_ms = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    Some((path.to_path_buf(), modified_ms, metadata.len()))
}

fn collect_lx_files(path: &Path, out: &mut Vec<(PathBuf, u128, u64)>) {
    if path.is_file() {
        if is_lumex_source(path) {
            if let Some(stamp) = single_file_stamp(path) {
                out.push(stamp);
            }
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
            collect_lx_files(&entry_path, out);
        } else if is_lumex_source(&entry_path) {
            if let Some(stamp) = single_file_stamp(&entry_path) {
                out.push(stamp);
            }
        }
    }
}

pub fn scan_lx_sources(root: &Path) -> Vec<(PathBuf, u128, u64)> {
    let mut entries = Vec::new();
    collect_lx_files(root, &mut entries);
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    entries
}

pub async fn run_lx_build_hook(cfg: &LxBuildHookConfig) -> Result<String, String> {
    if cfg.compiler_path.trim().is_empty() {
        return Err("Compiler path is required.".to_string());
    }
    if cfg.entry_file.trim().is_empty() {
        return Err("App entry point is required.".to_string());
    }
    let entry_path = resolved_entry_path(cfg);
    if !entry_path.is_file() {
        return Err(format!(
            "App entry point not found: {}",
            entry_path.display()
        ));
    }
    let entry_arg = entry_path.to_string_lossy().to_string();
    let entry_file = cfg.entry_file.trim();
    let has_entry_arg = cfg
        .compiler_args
        .iter()
        .any(|arg| arg == &entry_arg || arg.ends_with(entry_file) || arg.ends_with("main.lumex"));
    let mut command = tokio::process::Command::new(&cfg.compiler_path);
    command.args(&cfg.compiler_args);
    if !has_entry_arg {
        command.arg(&entry_arg);
    }
    if let Some(dir) = cfg.working_dir.as_deref().map(str::trim) {
        if !dir.is_empty() {
            command.current_dir(dir);
        }
    }
    let output = timeout(
        Duration::from_secs(cfg.timeout_secs.max(1)),
        command.output(),
    )
    .await
    .map_err(|_| format!("Build hook timed out after {} seconds.", cfg.timeout_secs))?
    .map_err(|error| {
        format!(
            "Build hook failed to start ({}): {error}",
            cfg.compiler_path
        )
    })?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let message = if stderr.is_empty() { stdout } else { stderr };
        return Err(format!(".lumex build failed: {message}"));
    }
    Ok(if stdout.is_empty() {
        ".lumex build completed.".to_string()
    } else {
        stdout
    })
}

fn pipeline_event(stage: LxPipelineStage, detail: Value) -> Value {
    json!({ "stage": stage, "detail": detail, "at_ms": std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0) })
}

pub async fn stop_watcher(state: &Arc<Mutex<LxWatcherState>>) {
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
    state: Arc<Mutex<LxWatcherState>>,
    req: LxHotReloadRequest,
) -> Result<(), String> {
    let root = PathBuf::from(&req.build.source_root);
    if !root.exists() {
        return Err(format!("Source path not found: {}", req.build.source_root));
    }
    if req.build.entry_file.trim().is_empty() {
        return Err("App entry point is required.".to_string());
    }
    let entry = resolved_entry_path(&req.build);
    if !entry.is_file() {
        return Err(format!("App entry point not found: {}", entry.display()));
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
    let handle = tokio::spawn(async move {
        let mut last_seen = scan_lx_sources(&root);
        let mut last_built = last_seen.clone();
        while !stop.load(Ordering::Relaxed) {
            sleep(poll).await;
            let current = scan_lx_sources(&root);
            if current == last_seen {
                continue;
            }
            last_seen = current;
            sleep(debounce).await;
            let settled = scan_lx_sources(&root);
            if settled == last_built {
                continue;
            }
            last_seen = settled.clone();
            {
                let mut guard = event_state.lock().await;
                guard.last_event = Some(pipeline_event(
                    LxPipelineStage::BuildStarted,
                    json!({ "files": settled.len() }),
                ));
            }
            match run_lx_build_hook(&req.build).await {
                Ok(summary) => {
                    last_built = settled;
                    {
                        let mut guard = event_state.lock().await;
                        guard.last_event = Some(pipeline_event(
                            LxPipelineStage::BuildSucceeded,
                            json!({ "summary": summary }),
                        ));
                    }
                    let event = match run_hot_reload(&android, req.reload.clone()).await {
                        Ok(result) => pipeline_event(
                            LxPipelineStage::ReloadCompleted,
                            json!({ "success": true, "result": result }),
                        ),
                        Err(error) => pipeline_event(
                            LxPipelineStage::ReloadCompleted,
                            json!({ "success": false, "error": error }),
                        ),
                    };
                    let mut guard = event_state.lock().await;
                    guard.last_event = Some(event.clone());
                    guard.last_error = if event
                        .get("detail")
                        .and_then(|detail| detail.get("success"))
                        .and_then(Value::as_bool)
                        == Some(true)
                    {
                        None
                    } else {
                        event
                            .get("detail")
                            .and_then(|detail| detail.get("error"))
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    };
                }
                Err(error) => {
                    let mut guard = event_state.lock().await;
                    guard.last_event = Some(pipeline_event(
                        LxPipelineStage::BuildFailed,
                        json!({ "error": error }),
                    ));
                    guard.last_error = Some(error);
                }
            }
        }
    });
    let mut guard = state.lock().await;
    guard.handle = Some(handle);
    Ok(())
}

pub async fn start_handler(
    Extension(android): Extension<Arc<Mutex<AndroidAvdState>>>,
    Extension(state): Extension<Arc<Mutex<LxWatcherState>>>,
    Json(req): Json<LxHotReloadRequest>,
) -> Response {
    match start_watcher(android, state, req).await {
        Ok(_) => Json(json!({ "success": true, "running": true })).into_response(),
        Err(error) => Json(json!({ "success": false, "error": error })).into_response(),
    }
}

pub async fn stop_handler(
    Extension(state): Extension<Arc<Mutex<LxWatcherState>>>,
) -> impl IntoResponse {
    stop_watcher(&state).await;
    Json(json!({ "success": true, "running": false }))
}

pub async fn status_handler(
    Extension(state): Extension<Arc<Mutex<LxWatcherState>>>,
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
    fn scans_only_lumex_files() {
        let root = std::env::temp_dir().join(format!("lumex-lx-scan-{}", std::process::id()));
        let _ = fs::create_dir_all(root.join("lib"));
        let _ = fs::create_dir_all(root.join("nested"));
        let entry_path = root.join("lib/main.lumex");
        let _ = fs::write(&entry_path, "app Demo { view { text(\"hi\") } }");
        let sample = root.join("nested/helper.lumex");
        let _ = fs::write(&sample, "fn helper() : void {}");
        let ignored_lx = root.join("legacy.lx");
        let _ = fs::write(&ignored_lx, "legacy");
        let ignored_txt = root.join("notes.txt");
        let _ = fs::write(&ignored_txt, "ignore me");
        let found = scan_lx_sources(&root);
        assert!(found.iter().any(|entry| entry.0 == entry_path));
        assert!(found.iter().any(|entry| entry.0 == sample));
        assert!(!found.iter().any(|entry| entry.0 == ignored_lx));
        assert!(!found.iter().any(|entry| entry.0 == ignored_txt));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn default_entry_point_is_lib_main_lumex() {
        assert_eq!(default_entry_file(), "lib/main.lumex");
    }
}
