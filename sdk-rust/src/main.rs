use axum::{
    extract::Json,
    response::{IntoResponse, Response},
    routing::{get, post},
    Extension, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;

mod agent;
mod android_avd;
mod apple_target_resolver;
mod cloud_to_emulator;
mod compiler;
mod database;
mod device_detector;
mod emulator_engine;
mod error_rpc;
mod fast_hot_reload;
mod github_actions_lumex;
mod host_hotspot;
mod hot_reload;
mod hot_reload_watcher;
mod lumex_ci_bootstrap;
mod lumex_serve;
mod lumex_ci_orchestrator;
mod lumex_host;
mod lumex_device_manager;
mod lumex_fast_pipeline;
mod lumex_frame_relay;
mod lumex_reload_router;
mod lumex_sdk_setup;
mod lumex_target_resolver;
mod lumex_ui_library;
pub mod lumex_ui_renderer_bridge;
mod lumex_vnc_bridge;
mod lumex_ws_client;
mod lumex_ws_deploy_loop;
pub mod lumex_lsp;
mod lumex_color_tokens;
pub mod lumex_ir;
mod lumex_platform_renderer;
mod lumex_runtime_js;
mod lumex_web_renderer;
pub mod lumex_runtime_bridge;
pub mod lumex_runtime_hot_reload;
pub mod lumex_ui_runtime;
pub mod lumex_widget_specs;
mod lx_hot_reload;
mod timed_hot_reload;
mod timing_rpc;
#[path = "../ui-renderer/src/ui_runtime.rs"]
mod ui_runtime;
mod virtual_devices;
mod wireless_adb;

use emulator_engine::LumexEmulatorEngine;

#[derive(Serialize, Deserialize)]
struct CompileRequest {
    code: String,
    target: String,
    #[serde(default)]
    modules: HashMap<String, String>,
}

#[derive(Deserialize)]
struct AndroidBootDeviceRequest {
    #[serde(default)]
    name: String,
    #[serde(default)]
    platform: String,
    #[serde(default)]
    wait: Option<bool>,
    #[serde(default)]
    boot_timeout_secs: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct CompileResponse {
    success: bool,
    ast_nodes: usize,
    output_binary_size_bytes: usize,
    diagnostics: Vec<String>,
    generated_ir: String,
    execution_output: String,
    native_codegen_status: String,
    native_target_triple: Option<String>,
    native_artifact_format: Option<String>,
    native_artifact_base64: Option<String>,
    native_diagnostics: Vec<String>,
    native_ui_theme: serde_json::Value,
    /// Platform render output from LumexRuntime (present when execution succeeded)
    #[serde(skip_serializing_if = "Option::is_none")]
    render: Option<serde_json::Value>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let cli_args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(result) = lumex_ci_bootstrap::handle_cli_args(&cli_args).await {
        return match result {
            Ok(()) => Ok(()),
            Err(error) => Err(error.into()),
        };
    }
    android_avd::configure_local_runtime();

    let agent_state = Arc::new(Mutex::new(agent::AgentState::new()?));
    let android_state = Arc::new(Mutex::new(android_avd::AndroidAvdState::new()));
    let vdevice_state = Arc::new(Mutex::new(virtual_devices::VirtualDeviceState::new()));
    let hot_reload_watcher_state = Arc::new(Mutex::new(
        hot_reload_watcher::HotReloadWatcherState::default(),
    ));
    let lx_watcher_state = Arc::new(Mutex::new(lx_hot_reload::LxWatcherState::default()));
    let reload_router_state = Arc::new(Mutex::new(
        lumex_reload_router::LumexReloadRouterState::default(),
    ));
    let ws_deploy_loop_state = Arc::new(Mutex::new(
        lumex_ws_deploy_loop::LumexWsDeployLoopState::default(),
    ));
    let generic_ws_loop_state = Arc::new(Mutex::new(
        lumex_ws_deploy_loop::LumexGenericWsLoopState::default(),
    ));
    let frame_listener_state =
        Arc::new(Mutex::new(lumex_frame_relay::FrameListenerState::default()));
    let ci_provision_state = Arc::new(Mutex::new(
        lumex_ci_orchestrator::LumexCiProvisionState::default(),
    ));
    let lx_runtime_state = lumex_runtime_hot_reload::LumexRuntimeState::new();
    let app = Router::new()
        .route("/api/health", get(health_check))
        .route("/api/lsp", post(lumex_lsp::lsp_handler))
        .route("/api/lx-runtime/rebuild", post(lumex_runtime_hot_reload::rebuild_handler))
        .route("/api/lx-runtime/status", get(lumex_runtime_hot_reload::status_handler))
        .route("/api/lx-runtime/live", get(lumex_runtime_hot_reload::live_handler))
        .route("/api/emulator/frame", post(emulator_frame_handler))
        .route("/api/emulator/tap", post(emulator_tap_handler))
        .route("/api/android/status", get(android_avd::status_handler))
        .route("/api/android/avds", get(android_avd::avds_handler))
        .route("/api/android/start", post(android_avd::start_handler))
        .route(
            "/api/android/boot-device",
            post(android_boot_device_handler),
        )
        .route("/api/android/stop", post(android_avd::stop_handler))
        .route("/api/android/frame", post(android_avd::frame_handler))
        .route("/api/android/input", post(android_avd::input_handler))
        .route(
            "/api/android/screen-mode",
            post(android_avd::screen_mode_handler),
        )
        .route(
            "/api/android/wait-boot",
            post(android_avd::wait_boot_handler),
        )
        .route(
            "/api/android/apk/launch",
            post(android_avd::apk_launch_handler),
        )
        .route("/api/hot-reload/run", post(hot_reload::run_handler))
        .route("/api/hot-reload/fast", post(hot_reload::run_handler))
        .route(
            "/api/hot-reload/timed/run",
            post(timed_hot_reload::run_handler),
        )
        .route(
            "/api/hot-reload/timed/simple",
            post(timed_hot_reload::simple_run_handler),
        )
        .route(
            "/api/hot-reload/watcher/start",
            post(hot_reload_watcher::start_handler),
        )
        .route(
            "/api/hot-reload/watcher/stop",
            post(hot_reload_watcher::stop_handler),
        )
        .route(
            "/api/hot-reload/watcher/status",
            get(hot_reload_watcher::status_handler),
        )
        .route(
            "/api/hot-reload/lx/start",
            post(lx_hot_reload::start_handler),
        )
        .route("/api/hot-reload/lx/stop", post(lx_hot_reload::stop_handler))
        .route(
            "/api/hot-reload/lx/status",
            get(lx_hot_reload::status_handler),
        )
        .route(
            "/api/hot-reload/router/start",
            post(lumex_reload_router::start_handler),
        )
        .route(
            "/api/hot-reload/router/stop",
            post(lumex_reload_router::stop_handler),
        )
        .route(
            "/api/hot-reload/router/status",
            get(lumex_reload_router::status_handler),
        )
        .route(
            "/api/deploy/devices/detect",
            post(device_detector::detect_handler),
        )
        .route(
            "/api/deploy/devices/select",
            post(device_detector::select_handler),
        )
        .route(
            "/api/deploy/apple/plan",
            post(apple_target_resolver::plan_handler),
        )
        .route(
            "/api/deploy/github/trigger",
            post(github_actions_lumex::trigger_handler),
        )
        .route(
            "/api/deploy/github/status",
            post(github_actions_lumex::status_handler),
        )
        .route(
            "/api/auth/github/status",
            get(github_actions_lumex::token_status_handler),
        )
        .route(
            "/api/auth/github/device/start",
            post(github_actions_lumex::device_start_handler),
        )
        .route(
            "/api/auth/github/device/poll",
            post(github_actions_lumex::device_poll_handler),
        )
        .route("/api/wireless/connect", post(wireless_adb::connect_handler))
        .route(
            "/api/network/hotspot/start",
            post(host_hotspot::start_handler),
        )
        .route(
            "/api/network/hotspot/stop",
            post(host_hotspot::stop_handler),
        )
        .route(
            "/api/network/hotspot/status",
            post(host_hotspot::status_handler),
        )
        .route(
            "/api/devices/scan",
            post(lumex_device_manager::scan_handler),
        )
        .route(
            "/api/devices/connect",
            post(lumex_device_manager::connect_handler),
        )
        .route(
            "/api/devices/resolve",
            post(lumex_device_manager::resolve_handler),
        )
        .route(
            "/api/deploy/lumex",
            post(lumex_fast_pipeline::deploy_handler),
        )
        .route(
            "/api/deploy/lumex/fast",
            post(lumex_fast_pipeline::fast_handler),
        )
        .route(
            "/api/targets/android",
            post(lumex_target_resolver::android_handler),
        )
        .route(
            "/api/targets/harmony",
            post(lumex_target_resolver::harmony_handler),
        )
        .route("/api/targets/iot", post(lumex_target_resolver::iot_handler))
        .route(
            "/api/sdk/setup/install",
            post(lumex_sdk_setup::setup_handler),
        )
        .route(
            "/api/ci/vnc/start",
            post(lumex_ci_bootstrap::bootstrap_handler),
        )
        .route(
            "/api/ci/vnc/stop",
            post(lumex_ci_bootstrap::cleanup_handler),
        )
        .route(
            "/api/ci/vnc/status",
            post(lumex_ci_bootstrap::status_handler),
        )
        .route(
            "/api/ci/provision/init",
            post(lumex_ci_orchestrator::init_handler),
        )
        .route(
            "/api/ci/provision/ready",
            post(lumex_ci_orchestrator::ready_handler),
        )
        .route(
            "/api/ci/provision/status",
            get(lumex_ci_orchestrator::status_handler),
        )
        .route(
            "/api/cloud/artifact/sync",
            post(cloud_to_emulator::sync_handler),
        )
        .route(
            "/api/cloud/artifact/push",
            post(cloud_to_emulator::push_handler),
        )
        .route(
            "/api/cloud/ws/start",
            post(lumex_ws_deploy_loop::start_handler),
        )
        .route(
            "/api/cloud/ws/stop",
            post(lumex_ws_deploy_loop::stop_handler),
        )
        .route(
            "/api/cloud/ws/status",
            get(lumex_ws_deploy_loop::status_handler),
        )
        .route(
            "/api/cloud/vnc/probe",
            post(lumex_vnc_bridge::probe_handler),
        )
        .route(
            "/api/cloud/frame/send",
            post(lumex_frame_relay::send_handler),
        )
        .route(
            "/api/cloud/frame/listen/start",
            post(lumex_frame_relay::listen_start_handler),
        )
        .route(
            "/api/cloud/frame/listen/stop",
            post(lumex_frame_relay::listen_stop_handler),
        )
        .route(
            "/api/cloud/frame/listen/status",
            get(lumex_frame_relay::listen_status_handler),
        )
        .route(
            "/api/cloud/frame/listen/latest",
            get(lumex_frame_relay::latest_frame_handler),
        )
        .route(
            "/api/cloud/ws/generic/start",
            post(lumex_ws_deploy_loop::generic_start_handler),
        )
        .route(
            "/api/cloud/ws/generic/stop",
            post(lumex_ws_deploy_loop::generic_stop_handler),
        )
        .route(
            "/api/cloud/ws/generic/status",
            get(lumex_ws_deploy_loop::generic_status_handler),
        )
        .route(
            "/api/vdevices/status",
            post(virtual_devices::status_handler),
        )
        .route(
            "/api/vdevices/catalog/refresh",
            post(virtual_devices::refresh_catalog_handler),
        )
        .route(
            "/api/vdevices/images/register",
            post(virtual_devices::register_image_handler),
        )
        .route(
            "/api/vdevices/images/install",
            post(virtual_devices::install_image_handler),
        )
        .route(
            "/api/vdevices/images/remove",
            post(virtual_devices::remove_image_handler),
        )
        .route("/api/vdevices/job", post(virtual_devices::job_handler))
        .route(
            "/api/vdevices/cancel",
            post(virtual_devices::cancel_job_handler),
        )
        .route(
            "/api/vdevices/create",
            post(virtual_devices::create_device_handler),
        )
        .route(
            "/api/vdevices/delete",
            post(virtual_devices::delete_device_handler),
        )
        .route(
            "/api/vdevices/set-active",
            post(virtual_devices::set_active_handler),
        )
        .route("/api/compile", post(compile_handler))
        .route("/api/fmt", post(fmt_handler))
        .route("/api/agent", post(agent::ask_handler))
        .route("/api/agent/stream", post(agent::ask_stream_handler))
        .route("/api/agent/status", get(agent::status_handler))
        .route("/api/agent/catalog", get(agent::refresh_catalog_handler))
        .route("/api/agent/provider", post(agent::set_provider_handler))
        .route("/api/agent/model", post(agent::set_model_handler))
        .route("/api/agent/models", post(agent::set_models_handler))
        .route("/api/agent/initialize", post(agent::initialize_handler))
        .route("/api/agent/key", post(agent::set_key_handler))
        .route("/api/agent/usage", get(agent::usage_handler))
        .route("/api/agent/usage/reset", post(agent::reset_usage_handler))
        .route("/api/agent/reindex", post(agent::reindex_handler))
        .route("/api/symbols", get(symbols_handler))
        .route("/api/ui/widgets", get(lumex_ui_library::catalog_handler))
        .route(
            "/api/ui/widgets/validate",
            post(lumex_ui_library::validate_handler),
        )
        .route(
            "/api/ui/material-icons",
            get(lumex_ui_library::material_icons_handler),
        )
        .route(
            "/api/ui/material-colors",
            get(lumex_ui_library::material_colors_handler),
        )
        .layer(CorsLayer::permissive())
        .layer(Extension(android_state))
        .layer(Extension(vdevice_state))
        .layer(Extension(hot_reload_watcher_state))
        .layer(Extension(lx_watcher_state))
        .layer(Extension(reload_router_state))
        .layer(Extension(ws_deploy_loop_state))
        .layer(Extension(generic_ws_loop_state))
        .layer(Extension(frame_listener_state))
        .layer(Extension(ci_provision_state))
        .layer(Extension(lx_runtime_state))
        .with_state(agent_state);

    let port = match std::env::var("LUMEX_PORT") {
        Ok(value) => value.parse::<u16>()?,
        Err(std::env::VarError::NotPresent) => 8081,
        Err(error) => {
            return Err(Box::new(error) as Box<dyn std::error::Error>);
        }
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    tracing::info!("Lumex Rust SDK listening at http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "engine": "Lumex Rust SDK v0.1.0",
        "frame_budget_us": 4166,
        "language_profile": "core interpreter with partial LLVM object codegen; Edition 2.0 canonical profile (.lumex/.lumexb, module/import/const/let/var/fn/return/class/store/screen/ui, 4-space indentation-only blocks; target-profile extensions in Lumex_Programming_Guide/DECISIONS.md)",
        "supported_symbols": 1200
    }))
}

async fn emulator_frame_handler(
    Json(req): Json<emulator_engine::FrameRequest>,
) -> impl IntoResponse {
    let engine = LumexEmulatorEngine {
        active_panel: req.active_panel,
        tap_count: req.tap_count,
    };
    let rgba = engine.render_rgba_frame(&req.config);
    Json(emulator_engine::frame_response(&engine, &req.config, rgba))
}

async fn emulator_tap_handler(Json(req): Json<emulator_engine::TapRequest>) -> impl IntoResponse {
    let mut engine = LumexEmulatorEngine {
        active_panel: req.active_panel,
        tap_count: req.tap_count,
    };
    let rgba = engine.handle_pointer_down(&req.config, req.x, req.y);
    Json(emulator_engine::frame_response(&engine, &req.config, rgba))
}

async fn android_boot_device_handler(
    Extension(android): Extension<Arc<Mutex<android_avd::AndroidAvdState>>>,
    Extension(devices): Extension<Arc<Mutex<virtual_devices::VirtualDeviceState>>>,
    Json(req): Json<AndroidBootDeviceRequest>,
) -> Response {
    let prepared = {
        let guard = devices.lock().await;
        guard.prepare_android_avd(&req.name, &req.platform).await
    };
    match prepared {
        Ok(prepared) => {
            let avd = prepared
                .get("avd")
                .and_then(|value| value.as_str())
                .unwrap_or_default()
                .to_string();
            let avd_home = prepared
                .get("avd_home")
                .and_then(|value| value.as_str())
                .unwrap_or_default()
                .to_string();
            let current = android_avd::status(&android).await;
            let running = current
                .get("running")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let active = current
                .get("active_avd")
                .and_then(|value| value.as_str())
                .unwrap_or_default();
            let already_running = running && active == avd;
            if running && active != avd {
                let _ = android_avd::stop(&android).await;
            }
            let _ = android_avd::list_avds(&android).await;
            let start = if already_running {
                serde_json::json!({
                    "success": true,
                    "avd": avd,
                    "message": "Android AVD is already running."
                })
            } else {
                android_avd::start(
                    &android,
                    android_avd::StartRequest {
                        avd: Some(avd.clone()),
                        avd_home: Some(avd_home),
                    },
                )
                .await
            };
            let mut success = start
                .get("success")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let mut error = if success {
                serde_json::Value::Null
            } else {
                start
                    .get("error")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null)
            };
            let wait_for_boot = req.wait.unwrap_or(true);
            let mut booted = current
                .get("boot_completed")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let mut serial = current
                .get("serial")
                .and_then(|value| value.as_str())
                .unwrap_or_default()
                .to_string();
            if success && wait_for_boot && !booted {
                match android_avd::wait_for_boot(
                    &android,
                    req.boot_timeout_secs.unwrap_or(120),
                    1000,
                )
                .await
                {
                    Ok(detected) => {
                        serial = detected;
                        booted = true;
                    }
                    Err(wait_error) => {
                        success = false;
                        error = serde_json::Value::String(wait_error);
                    }
                }
            }
            Json(serde_json::json!({
                "success": success,
                "avd": avd,
                "device": prepared.get("device").cloned().unwrap_or(serde_json::Value::Null),
                "image": prepared.get("image").cloned().unwrap_or(serde_json::Value::Null),
                "error": error,
                "booted": booted,
                "serial": serial,
                "wait": wait_for_boot,
                "prepared": prepared,
                "start": start
            }))
            .into_response()
        }
        Err(error) => Json(serde_json::json!({
            "success": false,
            "error": error
        }))
        .into_response(),
    }
}

fn native_ui_theme_for_target(target: &str, code: &str) -> serde_json::Value {
    let key = target.to_ascii_lowercase();
    let (
        platform,
        family,
        layout,
        density,
        navigation_style,
        engine,
        tokens,
        safe_area,
        capabilities,
    ) = if key.starts_with("android") {
        (
            "android",
            "material3",
            "stack",
            "mobile",
            "gesture",
            "Material 3 / Android",
            serde_json::json!({
                "accent": "#a5b4fc", "accentVariant": "#6d28d9",
                "surface": "#1e1b4b", "background": "#0f0a2e",
                "text": "#e0e7ff", "muted": "#818cf8", "border": "#3730a3",
                "radius": "14px", "font": "Roboto, system-ui, sans-serif", "density": "medium"
            }),
            serde_json::json!({ "top": 28, "right": 0, "bottom": 24, "left": 0 }),
            serde_json::json!({ "status_bar": true, "window_controls": false, "touch": true, "pointer": false, "foldable": false }),
        )
    } else if key.starts_with("ios") {
        (
            "ios",
            "cupertino",
            "stack",
            "mobile",
            "swipe-back",
            "UIKit / iOS",
            serde_json::json!({
                "accent": "#38bdf8", "accentVariant": "#0ea5e9",
                "surface": "#0c1a2e", "background": "#061020",
                "text": "#f1f5f9", "muted": "#7dd3fc", "border": "#1e3a5f",
                "radius": "20px", "font": "SF Pro Text, -apple-system, BlinkMacSystemFont, sans-serif", "density": "expanded"
            }),
            serde_json::json!({ "top": 59, "right": 0, "bottom": 34, "left": 0 }),
            serde_json::json!({ "status_bar": true, "window_controls": false, "touch": true, "pointer": false, "foldable": false }),
        )
    } else if key.starts_with("harmony") {
        (
            "harmonyos",
            "arkui",
            "stack",
            "mobile",
            "gesture",
            "ArkUI / HarmonyOS",
            serde_json::json!({
                "accent": "#22d3ee", "accentVariant": "#06b6d4",
                "surface": "#0a2030", "background": "#05111a",
                "text": "#e0f7fa", "muted": "#67e8f9", "border": "#164e63",
                "radius": "18px", "font": "HarmonyOS Sans, system-ui, sans-serif", "density": "medium"
            }),
            serde_json::json!({ "top": 32, "right": 0, "bottom": 28, "left": 0 }),
            serde_json::json!({ "status_bar": true, "window_controls": false, "touch": true, "pointer": false, "foldable": true }),
        )
    } else if key.starts_with("win") {
        (
            "windows",
            "fluent",
            "split-pane",
            "desktop",
            "breadcrumb",
            "WinUI 3 / Windows",
            serde_json::json!({
                "accent": "#60a5fa", "accentVariant": "#3b82f6",
                "surface": "#0f1a2e", "background": "#080f1c",
                "text": "#dbeafe", "muted": "#93c5fd", "border": "#1e3a5f",
                "radius": "4px", "font": "Segoe UI Variable, Segoe UI, system-ui, sans-serif", "density": "compact"
            }),
            serde_json::json!({ "top": 32, "right": 0, "bottom": 0, "left": 0 }),
            serde_json::json!({ "status_bar": false, "window_controls": true, "touch": false, "pointer": true, "foldable": false }),
        )
    } else if key.starts_with("mac") {
        (
            "macos",
            "appkit",
            "split-pane",
            "desktop",
            "sidebar",
            "AppKit / macOS",
            serde_json::json!({
                "accent": "#c084fc", "accentVariant": "#9333ea",
                "surface": "#1a0a2e", "background": "#0d0518",
                "text": "#f3e8ff", "muted": "#d8b4fe", "border": "#44116a",
                "radius": "10px", "font": "SF Pro Text, -apple-system, BlinkMacSystemFont, sans-serif", "density": "compact"
            }),
            serde_json::json!({ "top": 28, "right": 0, "bottom": 0, "left": 0 }),
            serde_json::json!({ "status_bar": false, "window_controls": true, "touch": false, "pointer": true, "foldable": false }),
        )
    } else if key == "linux" {
        (
            "linux",
            "gtk",
            "split-pane",
            "desktop",
            "sidebar",
            "GTK / Linux",
            serde_json::json!({
                "accent": "#fbbf24", "accentVariant": "#f59e0b",
                "surface": "#1c1a0a", "background": "#100f04",
                "text": "#fef9c3", "muted": "#fde68a", "border": "#713f12",
                "radius": "8px", "font": "Inter, system-ui, sans-serif", "density": "compact"
            }),
            serde_json::json!({ "top": 36, "right": 0, "bottom": 0, "left": 0 }),
            serde_json::json!({ "status_bar": false, "window_controls": true, "touch": false, "pointer": true, "foldable": false }),
        )
    } else if key.starts_with("web") || key == "pwa" {
        (
            "web",
            "chromium",
            "browser",
            "web",
            "browser-chrome",
            "Chromium / Web",
            serde_json::json!({
                "accent": "#f97316", "accentVariant": "#ea580c",
                "surface": "#0f1a10", "background": "#050c06",
                "text": "#ecfdf5", "muted": "#86efac", "border": "#14532d",
                "radius": "10px", "font": "Inter, system-ui, sans-serif", "density": "fluid"
            }),
            serde_json::json!({ "top": 48, "right": 0, "bottom": 0, "left": 0 }),
            serde_json::json!({ "status_bar": false, "window_controls": false, "touch": true, "pointer": true, "foldable": false }),
        )
    } else if key.starts_with("embed") {
        (
            "embedded",
            "embedded",
            "terminal",
            "embedded",
            "none",
            "Zero-GC / Embedded",
            serde_json::json!({
                "accent": "#4ade80", "accentVariant": "#22c55e",
                "surface": "#021a06", "background": "#010d03",
                "text": "#dcfce7", "muted": "#86efac", "border": "#14532d",
                "radius": "2px", "font": "ui-monospace, SFMono-Regular, Consolas, monospace", "density": "minimal"
            }),
            serde_json::json!({ "top": 0, "right": 0, "bottom": 0, "left": 0 }),
            serde_json::json!({ "status_bar": false, "window_controls": false, "touch": false, "pointer": false, "foldable": false }),
        )
    } else {
        (
            "custom",
            "lumex",
            "stack",
            "mobile",
            "gesture",
            "Lumex Native Runtime",
            serde_json::json!({
                "accent": "#818cf8", "accentVariant": "#6366f1",
                "surface": "#0f172a", "background": "#020617",
                "text": "#e2e8f0", "muted": "#94a3b8", "border": "#334155",
                "radius": "12px", "font": "Inter, system-ui, sans-serif", "density": "medium"
            }),
            serde_json::json!({ "top": 24, "right": 0, "bottom": 16, "left": 0 }),
            serde_json::json!({ "status_bar": true, "window_controls": false, "touch": true, "pointer": false, "foldable": false }),
        )
    };
    let mut theme = serde_json::json!({
        "version": "lumex-ui-theme/1",
        "source": "lumex-rust-sdk",
        "target": target,
        "platform": platform,
        "family": family,
        "layout": layout,
        "density": density,
        "navigation": navigation_style,
        "navigationStyle": navigation_style,
        "engine": engine,
        "tokens": tokens,
        "safeArea": safe_area,
        "capabilities": capabilities
    });
    theme["declarations"] = serde_json::json!({
        "ui_screens": code.matches("lx_ui_screen").count(),
        "stores": code.matches("lx_store").count()
    });
    theme
}

async fn compile_handler(Json(payload): Json<CompileRequest>) -> impl IntoResponse {
    let result = compiler::compile_project(&payload.code, &payload.modules, &payload.target);

    // When compilation succeeded and produced execution output, render via LumexRuntime.
    let render = if result.success && !result.execution_output.is_empty() {
        let bridge_out = lumex_runtime_bridge::render_compiled_output(
            &result.execution_output,
            &payload.target,
            HashMap::new(),
        );
        let summary: lumex_runtime_bridge::RenderSummary = bridge_out.into();
        serde_json::to_value(summary).ok()
    } else {
        None
    };

    Json(CompileResponse {
        success: result.success,
        ast_nodes: result.ast_nodes,
        output_binary_size_bytes: result.output_binary_size_bytes,
        diagnostics: result.diagnostics,
        generated_ir: result.generated_ir,
        execution_output: result.execution_output,
        native_codegen_status: result.native_codegen_status,
        native_target_triple: result.native_target_triple,
        native_artifact_format: result.native_artifact_format,
        native_artifact_base64: result.native_artifact_base64,
        native_diagnostics: result.native_diagnostics,
        native_ui_theme: native_ui_theme_for_target(&payload.target, &payload.code),
        render,
    })
}

async fn symbols_handler() -> impl IntoResponse {
    Json(vec![
        serde_json::json!({ "domain": 1, "category": "Core Strings, Math, Algebra, Scientific & Collections", "range": "1–75", "sample_symbols": "str_len, str_trim, str_split, math_abs, math_sqrt, math_sin, math_cos, math_gcd, list_new, map_new, set_new" }),
        serde_json::json!({ "domain": 2, "category": "Memory Arenas, Zero-GC Lifetimes, Concurrency & Channels", "range": "76–135", "sample_symbols": "arena_new, arena_alloc, arena_reset, spawn, await, chan_new, chan_send, chan_recv, mutex_new, atomic_i64_new" }),
        serde_json::json!({ "domain": 3, "category": "Reactive State Stores, Signals, Offline Sync & Undo/Redo", "range": "136–185", "sample_symbols": "signal_new, signal_get, signal_set, computed_new, store_get, history_undo, sync_queue_push, ui_commit" }),
        serde_json::json!({ "domain": 4, "category": "Cross-Platform 240Hz UI, Platform Theming, Safe Areas & Gestures", "range": "186–285", "sample_symbols": "run_app, view_root, col, row, grid, text, btn, input, platform_name, safe_area_top, anim_spring, haptic_tap" }),
        serde_json::json!({ "domain": 5, "category": "Fullstack HTTP, WebSockets, Database, ORM, Cache & Background Jobs", "range": "286–385", "sample_symbols": "http_server, router_new, route_get, ws_upgrade, db_connect, db_tx, orm_insert, cache_new, job_q_new" }),
        serde_json::json!({ "domain": 6, "category": "AI, Tensors, Embeddings, Vector Search, RAG & Voice Coding Agent", "range": "386–455", "sample_symbols": "tensor_zeros, tensor_matmul, vec_cosine_sim, vec_index_search, embed_text, rag_query, speech_to_text" }),
        serde_json::json!({ "domain": 7, "category": "Security, Cryptography, Auth, RBAC & Input/URL Guards", "range": "456–515", "sample_symbols": "sha256, blake3, hmac_sha256, uuid_v4, password_hash, aes_gcm_encrypt, jwt_sign, role_has, url_is_safe" }),
        serde_json::json!({ "domain": 8, "category": "Embedded/IoT Hardware, Compiler/LSP Diagnostics, Profiling & Packaging", "range": "516–600", "sample_symbols": "gpio_mode, gpio_write, gpio_read, adc_read_mv, i2c_open, spi_open, ast_format, pkg_apk, pkg_win_exe, pkg_web_bundle" }),
        serde_json::json!({ "domain": 9, "category": "Extended Native UI Widgets & AGI-First Adaptive UI", "range": "601–720", "sample_symbols": "scaffold, safe_area, sliver_scroll_view, nav_rail, data_table, hero_box, agi_ui_morph, agi_intent_layout, agi_fold_hinge" }),
        serde_json::json!({ "domain": 10, "category": "Advanced Math, Calculus, Linear Algebra, Statistics, Physics & Chemistry", "range": "721–860", "sample_symbols": "calc_derivative, calc_integral, alg_mat_det, stat_mean, stat_std_dev, phys_const, phys_kinematics, phys_ohms_law, chem_molar_mass, chem_ph_strong" }),
        serde_json::json!({ "domain": 11, "category": "Static Servers, Microservices, Service Mesh & Database Engine Design", "range": "861–970", "sample_symbols": "static_server_new, circuit_breaker_new, db_engine_open, wal_open, wal_append, btree_new, btree_insert, btree_get, bloom_filter_new, shard_locate" }),
        serde_json::json!({ "domain": 12, "category": "2D/3D Game Engine, ECS, Physics World, Shaders, Quantum QPU & OS Kernel", "range": "971–1200", "sample_symbols": "ecs_world_new, ecs_spawn, phys2d_world_new, os_boot_info, os_phys_alloc_frame, os_vmm_map, os_proc_create, os_ipc_port_new, lx_qubit_alloc, lx_gate_hadamard, lx_statevector, bloch_coords, pkg_iso_bootable, std_catalog_1200_ready" }),
    ])
}

#[derive(Deserialize)]
struct FmtRequest {
    code: String,
}

#[derive(Serialize)]
struct FmtResponse {
    success: bool,
    formatted: String,
    changed: bool,
    max_columns: u32,
    ast_verified: bool,
    error: Option<String>,
}

async fn fmt_handler(Json(req): Json<FmtRequest>) -> impl IntoResponse {
    match compiler::format_lumex_source(&req.code) {
        Ok(formatted) => {
            let changed = formatted != req.code;
            Json(FmtResponse {
                success: true,
                formatted,
                changed,
                max_columns: 80,
                ast_verified: true,
                error: None,
            })
        }
        Err(e) => Json(FmtResponse {
            success: false,
            formatted: req.code,
            changed: false,
            max_columns: 80,
            ast_verified: false,
            error: Some(e),
        }),
    }
}

#[cfg(test)]
mod theme_tests {
    use super::*;

    #[test]
    fn theme_tokens_are_platform_specific() {
        let android = native_ui_theme_for_target("Android", "");
        let ios = native_ui_theme_for_target("iOS", "");
        let windows = native_ui_theme_for_target("Windows", "");
        assert_eq!(android["tokens"]["surface"], serde_json::json!("#1e1b4b"));
        assert_eq!(ios["tokens"]["surface"], serde_json::json!("#0c1a2e"));
        assert_ne!(android["tokens"]["surface"], windows["tokens"]["surface"]);
        assert_eq!(android["navigationStyle"], serde_json::json!("gesture"));
        assert_eq!(ios["navigationStyle"], serde_json::json!("swipe-back"));
        assert_eq!(
            windows["capabilities"]["window_controls"],
            serde_json::json!(true)
        );
    }

    #[test]
    fn theme_target_aliases_resolve_to_native_platforms() {
        assert_eq!(
            native_ui_theme_for_target("harmonyos", "")["platform"],
            serde_json::json!("harmonyos")
        );
        assert_eq!(
            native_ui_theme_for_target("web", "")["platform"],
            serde_json::json!("web")
        );
        assert_eq!(
            native_ui_theme_for_target("Embedded/IoT", "")["platform"],
            serde_json::json!("embedded")
        );
    }
}
