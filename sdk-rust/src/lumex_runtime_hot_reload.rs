/// lumex_runtime_hot_reload.rs
///
/// Wires LumexRuntime into the hot-reload pipeline so that every time a
/// `.lumex` file is saved the widget tree is rebuilt using the diff engine —
/// only the changed nodes are patched on the connected clients.
///
/// Architecture:
///   file change detected by lx_hot_reload::start_watcher
///       └─► compile_project (compiler.rs)
///           └─► lumex_runtime_hot_reload::rebuild_runtime
///               ├─► LumexRuntime::rebuild()     (diff engine)
///               ├─► broadcast patches over tokio channel
///               └─► platform code generator for affected nodes

use axum::{
    extract::{Extension, Json},
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::lumex_platform_renderer::{LumexPlatform, WidgetNode};
use crate::lumex_runtime_bridge::{parse_widget_markup, render_compiled_output, target_to_platform};
use crate::lumex_ui_runtime::{LumexRuntime, ThemeMode, WidgetPatch};

// ── Shared state ──────────────────────────────────────────────────────────────

pub struct LumexRuntimeState {
    pub runtime: Arc<LumexRuntime>,
    /// Broadcast channel — sends patch events to all connected WebSocket clients.
    pub patch_tx: broadcast::Sender<HotReloadEvent>,
    /// Last compiled source hash — skips recompile when source hasn't changed.
    last_source_hash: std::sync::Mutex<u64>,
    /// Current target platform string
    pub current_target: std::sync::Mutex<String>,
}

impl LumexRuntimeState {
    pub fn new() -> Arc<Self> {
        let (patch_tx, _) = broadcast::channel(64);
        Arc::new(Self {
            runtime: LumexRuntime::new(),
            patch_tx,
            last_source_hash: std::sync::Mutex::new(0),
            current_target: std::sync::Mutex::new("Android".to_string()),
        })
    }
}

impl Default for LumexRuntimeState {
    fn default() -> Self {
        let (patch_tx, _) = broadcast::channel(64);
        Self {
            runtime: LumexRuntime::new(),
            patch_tx,
            last_source_hash: std::sync::Mutex::new(0),
            current_target: std::sync::Mutex::new("Android".to_string()),
        }
    }
}

// ── Hot-reload event ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum HotReloadEvent {
    /// Full tree re-mount (first load or structural change too large for diff)
    FullReload {
        platform: String,
        content: String,
        format: String,
    },
    /// Incremental patches only
    Patches {
        platform: String,
        patches: Vec<PatchSummary>,
    },
    /// Compilation error
    CompileError {
        diagnostics: Vec<String>,
    },
    /// Theme token update
    ThemeUpdate {
        platform: String,
        token: String,
        value: serde_json::Value,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchSummary {
    pub kind: String,        // "UpdateProps" | "InsertChild" | "RemoveChild" | "MoveChild" | "ChangeType"
    pub widget_id: String,
    pub detail: serde_json::Value,
}

impl PatchSummary {
    fn from_patch(patch: &WidgetPatch) -> Self {
        match patch {
            WidgetPatch::UpdateProps { id, props } => Self {
                kind: "UpdateProps".into(),
                widget_id: id.clone(),
                detail: serde_json::json!({ "props": props }),
            },
            WidgetPatch::UpdateEvent { id, event, handler_id } => Self {
                kind: "UpdateEvent".into(),
                widget_id: id.clone(),
                detail: serde_json::json!({ "event": event, "handler_id": handler_id }),
            },
            WidgetPatch::ReplaceNode { id, new_node } => Self {
                kind: "ReplaceNode".into(),
                widget_id: id.clone(),
                detail: serde_json::json!({ "new_type": new_node.widget_type }),
            },
            WidgetPatch::InsertChild { parent_id, index, child } => Self {
                kind: "InsertChild".into(),
                widget_id: parent_id.clone(),
                detail: serde_json::json!({ "index": index, "child_type": child.widget_type }),
            },
            WidgetPatch::RemoveChild { parent_id, child_id } => Self {
                kind: "RemoveChild".into(),
                widget_id: parent_id.clone(),
                detail: serde_json::json!({ "child_id": child_id }),
            },
            WidgetPatch::MoveChild { parent_id, child_id, new_index } => Self {
                kind: "MoveChild".into(),
                widget_id: parent_id.clone(),
                detail: serde_json::json!({ "child_id": child_id, "new_index": new_index }),
            },
            WidgetPatch::ChangeType { id, new_node } => Self {
                kind: "ChangeType".into(),
                widget_id: id.clone(),
                detail: serde_json::json!({ "new_type": new_node.widget_type }),
            },
            WidgetPatch::Noop => Self {
                kind: "Noop".into(),
                widget_id: String::new(),
                detail: serde_json::Value::Null,
            },
        }
    }
}

// ── Core rebuild logic ────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct RebuildRequest {
    pub source: String,
    pub target: String,
    #[serde(default)]
    pub modules: HashMap<String, String>,
    /// When true, always do a full re-render even if the diff is small.
    #[serde(default)]
    pub force_full: bool,
}

#[derive(Debug, Serialize)]
pub struct RebuildResponse {
    pub success: bool,
    pub event: Option<HotReloadEvent>,
    pub diagnostics: Vec<String>,
    pub patch_count: usize,
    pub rebuild_ms: u64,
}

pub fn rebuild_runtime(
    state: &Arc<LumexRuntimeState>,
    req: &RebuildRequest,
) -> RebuildResponse {
    let t0 = std::time::Instant::now();

    // Skip if source is unchanged (hash check)
    let source_hash = {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut h = DefaultHasher::new();
        req.source.hash(&mut h);
        h.finish()
    };
    let already_compiled = {
        let mut last = state.last_source_hash.lock().unwrap();
        if *last == source_hash && !req.force_full {
            true
        } else {
            *last = source_hash;
            false
        }
    };
    if already_compiled {
        return RebuildResponse {
            success: true,
            event: None,
            diagnostics: Vec::new(),
            patch_count: 0,
            rebuild_ms: 0,
        };
    }

    // Update current target
    *state.current_target.lock().unwrap() = req.target.clone();

    // Compile
    let result = crate::compiler::compile_project(&req.source, &req.modules, &req.target);
    if !result.success {
        let event = HotReloadEvent::CompileError {
            diagnostics: result.diagnostics.clone(),
        };
        let _ = state.patch_tx.send(event.clone());
        return RebuildResponse {
            success: false,
            event: Some(event),
            diagnostics: result.diagnostics,
            patch_count: 0,
            rebuild_ms: t0.elapsed().as_millis() as u64,
        };
    }

    // Parse new widget tree
    let new_root = parse_widget_markup(&result.execution_output);
    let platform = target_to_platform(&req.target);

    // Decide: diff rebuild or full reload
    let has_existing_tree = state.runtime.has_tree();

    let event = if has_existing_tree && !req.force_full {
        // Incremental: compute diff patches
        let patches = if let Some(old_root) = state.runtime.tree_snapshot() {
            crate::lumex_ui_runtime::DiffEngine::diff(&old_root, &new_root)
        } else {
            Vec::new()
        };
        // Apply
        state.runtime.rebuild(new_root);

        let non_noop: Vec<PatchSummary> = patches.iter()
            .filter(|p| !matches!(p, WidgetPatch::Noop))
            .map(PatchSummary::from_patch)
            .collect();

        HotReloadEvent::Patches {
            platform: format!("{:?}", platform),
            patches: non_noop,
        }
    } else {
        // Full reload (first mount or forced)
        state.runtime.mount(new_root);
        let mode = crate::lumex_runtime_bridge::target_to_theme_mode(&req.target);
        let render_result = state.runtime.render(&platform, &mode);
        match render_result {
            Ok(out) => HotReloadEvent::FullReload {
                platform: format!("{:?}", platform),
                content: out.content,
                format: format!("{:?}", out.format),
            },
            Err(e) => HotReloadEvent::CompileError {
                diagnostics: vec![format!("Render error: {:?}", e)],
            },
        }
    };

    let patch_count = match &event {
        HotReloadEvent::Patches { patches, .. } => patches.len(),
        _ => 0,
    };

    let _ = state.patch_tx.send(event.clone());

    RebuildResponse {
        success: true,
        event: Some(event),
        diagnostics: Vec::new(),
        patch_count,
        rebuild_ms: t0.elapsed().as_millis() as u64,
    }
}

// ── HTTP handlers ─────────────────────────────────────────────────────────────

/// POST /api/lx-runtime/rebuild — rebuild the runtime from new source code.
pub async fn rebuild_handler(
    Extension(state): Extension<Arc<LumexRuntimeState>>,
    Json(req): Json<RebuildRequest>,
) -> impl IntoResponse {
    let resp = rebuild_runtime(&state, &req);
    Json(resp)
}

/// GET /api/lx-runtime/status — current runtime state.
pub async fn status_handler(
    Extension(state): Extension<Arc<LumexRuntimeState>>,
) -> impl IntoResponse {
    let has_tree = state.runtime.has_tree();
    let target = state.current_target.lock().unwrap().clone();
    Json(serde_json::json!({
        "has_tree": has_tree,
        "current_target": target,
        "subscriber_count": state.patch_tx.receiver_count(),
    }))
}

/// WebSocket /api/lx-runtime/live — stream HotReloadEvent JSON to connected clients.
pub async fn live_handler(
    ws: WebSocketUpgrade,
    Extension(state): Extension<Arc<LumexRuntimeState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_live_socket(socket, state))
}

async fn handle_live_socket(mut socket: WebSocket, state: Arc<LumexRuntimeState>) {
    let mut rx = state.patch_tx.subscribe();

    // Send current full state on connect
    {
        let target = state.current_target.lock().unwrap().clone();
        let platform = target_to_platform(&target);
        let mode = crate::lumex_runtime_bridge::target_to_theme_mode(&target);
        if let Ok(render) = state.runtime.render(&platform, &mode) {
            let event = HotReloadEvent::FullReload {
                platform: format!("{:?}", platform),
                content: render.content,
                format: format!("{:?}", render.format),
            };
            if let Ok(json) = serde_json::to_string(&event) {
                let _ = socket.send(Message::Text(json.into())).await;
            }
        }
    }

    // Stream subsequent events
    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(event) => {
                        if let Ok(json) = serde_json::to_string(&event) {
                            if socket.send(Message::Text(json.into())).await.is_err() {
                                break; // client disconnected
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        // Missed some events; send a full reload to resync
                        let _ = socket.send(Message::Text(
                            serde_json::json!({ "type": "Lagged", "missed": n }).to_string().into()
                        )).await;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Text(txt))) => {
                        // Client can send { "ping": true } to keep alive
                        let _ = txt;
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Hook called by lx_hot_reload::start_watcher after a successful build.
/// Pass the compiled source here so the runtime is rebuilt in-process
/// (much faster than spawning an external compiler process).
pub async fn on_build_success(
    state: Arc<LumexRuntimeState>,
    source: String,
    target: String,
    modules: HashMap<String, String>,
) {
    let req = RebuildRequest {
        source,
        target,
        modules,
        force_full: false,
    };
    // Run in a blocking thread to avoid holding the async executor
    tokio::task::spawn_blocking(move || {
        rebuild_runtime(&state, &req);
    });
}
