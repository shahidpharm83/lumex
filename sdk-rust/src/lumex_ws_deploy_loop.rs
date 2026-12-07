use axum::{extract::Extension, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::{spawn_blocking, JoinHandle};
use tokio::time::{sleep, Duration};
use tokio_tungstenite::tungstenite::Message;

use crate::lumex_device_manager::WirelessEndpoint;
use crate::lumex_fast_pipeline::{run_lumex_deploy_step, LumexPipelineConfig};
use crate::lumex_ws_client::{
    connect_bridge_ws, run_lumex_ws_reconnect_loop, LumexBridgeMessage, LumexBridgeRead,
    LumexBridgeSink, LumexWsLoopConfig,
};
use futures_util::{SinkExt, StreamExt};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LumexWsDeployLoopConfig {
    pub ws_url: String,
    pub session_id: String,
    pub target_mode: String,
    pub target_serial: Option<String>,
    pub reconnect_delay_ms: u64,
    pub max_reconnect_delay_ms: u64,
    pub auth_token: Option<String>,
    pub base_pipeline: LumexPipelineConfig,
}

impl Default for LumexWsDeployLoopConfig {
    fn default() -> Self {
        Self {
            ws_url: String::new(),
            session_id: "lumex-ide".to_string(),
            target_mode: "android".to_string(),
            target_serial: None,
            reconnect_delay_ms: 2000,
            max_reconnect_delay_ms: 30000,
            auth_token: None,
            base_pipeline: LumexPipelineConfig::default(),
        }
    }
}

#[derive(Default)]
pub struct LumexWsDeployLoopState {
    pub handle: Option<JoinHandle<()>>,
}

impl LumexWsDeployLoopState {
    pub fn is_running(&self) -> bool {
        self.handle
            .as_ref()
            .map(|handle| !handle.is_finished())
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LumexGenericWsStartRequest {
    #[serde(flatten)]
    pub loop_config: LumexWsLoopConfig,
    #[serde(default)]
    pub base_pipeline: LumexPipelineConfig,
}

#[derive(Default)]
pub struct LumexGenericWsLoopState {
    pub handle: Option<JoinHandle<()>>,
}

impl LumexGenericWsLoopState {
    pub fn is_running(&self) -> bool {
        self.handle
            .as_ref()
            .map(|handle| !handle.is_finished())
            .unwrap_or(false)
    }
}

pub fn wireless_endpoint_from_serial(serial: &str) -> Option<WirelessEndpoint> {
    let (ip, port) = serial.trim().rsplit_once(':')?;
    Some(WirelessEndpoint {
        ip: ip.to_string(),
        port: port.parse::<u16>().ok()?,
    })
}

pub fn apply_target_to_pipeline(cfg: &mut LumexPipelineConfig, serial: Option<&str>) {
    let serial = serial.map(str::trim).filter(|value| !value.is_empty());
    if let Some(serial) = serial {
        cfg.preferred_serial = Some(serial.to_string());
        if let Some(endpoint) = wireless_endpoint_from_serial(serial) {
            cfg.wireless_endpoint = Some(endpoint);
            cfg.prefer_wireless = true;
        }
    }
}

fn serialize_report(report: LumexBridgeMessage) -> String {
    serde_json::to_string(&report).unwrap_or_else(|_| {
        "{\"type\":\"device_deploy_report\",\"run_id\":\"unknown\",\"target_serial\":\"none\",\"target_kind\":\"unknown\",\"used_fallback_apk\":false,\"total_ms\":0,\"ok\":false,\"message\":\"Serialization failed\"}".to_string()
    })
}

fn build_deploy_error_report(
    run_id: &str,
    cfg: &LumexWsDeployLoopConfig,
    message: String,
) -> LumexBridgeMessage {
    LumexBridgeMessage::DeviceDeployReport {
        run_id: run_id.to_string(),
        target_serial: cfg
            .target_serial
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "none".to_string()),
        target_kind: cfg.target_mode.clone(),
        used_fallback_apk: false,
        total_ms: 0,
        ok: false,
        message,
    }
}

pub async fn execute_deploy_in_blocking_task(
    run_id: String,
    backend_changed: bool,
    bundle_override: Option<String>,
    apk_override: Option<String>,
    ws_cfg: &LumexWsDeployLoopConfig,
) -> String {
    let mut cfg = ws_cfg.base_pipeline.clone();
    cfg.backend_changed = backend_changed;
    if let Some(path) = bundle_override
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        cfg.bundle_path = path;
    }
    if let Some(path) = apk_override
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        cfg.fallback_apk_path = Some(path);
    }
    apply_target_to_pipeline(&mut cfg, ws_cfg.target_serial.as_deref());

    let run_id_for_error = run_id.clone();

    let result = spawn_blocking(move || run_lumex_deploy_step(&cfg)).await;
    let report = match result {
        Ok(Ok(report)) => LumexBridgeMessage::DeviceDeployReport {
            run_id,
            target_serial: report.target_serial,
            target_kind: format!("{:?}", report.target_kind),
            used_fallback_apk: report.used_fallback_apk,
            total_ms: report.total_ms,
            ok: true,
            message: report.summary,
        },
        Ok(Err(error)) => build_deploy_error_report(&run_id_for_error, ws_cfg, error),
        Err(error) => build_deploy_error_report(
            &run_id_for_error,
            ws_cfg,
            format!("Blocking deploy task failed: {error}"),
        ),
    };
    serialize_report(report)
}

pub async fn run_lumex_ws_deploy_loop(cfg: LumexWsDeployLoopConfig) -> ! {
    let base_delay = if cfg.reconnect_delay_ms == 0 {
        2000
    } else {
        cfg.reconnect_delay_ms
    };
    let max_delay = if cfg.max_reconnect_delay_ms == 0 {
        30000
    } else {
        cfg.max_reconnect_delay_ms.max(base_delay)
    };
    let mut delay = base_delay;

    loop {
        tracing::info!("Connecting to Lumex deploy bridge: {}", cfg.ws_url);
        match connect_bridge_ws(&cfg.ws_url, cfg.auth_token.as_deref()).await {
            Ok(stream) => {
                delay = base_delay;
                let (mut write, mut read): (LumexBridgeSink, LumexBridgeRead) = stream.split();
                let register = LumexBridgeMessage::IdeRegister {
                    session_id: cfg.session_id.clone(),
                    target_mode: cfg.target_mode.clone(),
                    target_serial: cfg.target_serial.clone(),
                };
                if let Ok(json) = serde_json::to_string(&register) {
                    if let Err(error) = write.send(Message::Text(json)).await {
                        tracing::warn!("Could not send ide_register: {error}");
                        sleep(Duration::from_millis(delay)).await;
                        delay = delay.saturating_mul(2).min(max_delay);
                        continue;
                    }
                }
                while let Some(message) = read.next().await {
                    match message {
                        Ok(Message::Text(text)) => {
                            match serde_json::from_str::<LumexBridgeMessage>(&text) {
                                Ok(LumexBridgeMessage::GithubBuildReady {
                                    run_id,
                                    backend_changed,
                                    bundle_path,
                                    fallback_apk_path,
                                    ..
                                }) => {
                                    let reply = execute_deploy_in_blocking_task(
                                        run_id,
                                        backend_changed,
                                        bundle_path,
                                        fallback_apk_path,
                                        &cfg,
                                    )
                                    .await;
                                    if let Err(error) = write.send(Message::Text(reply)).await {
                                        tracing::warn!("Could not send deploy report: {error}");
                                        break;
                                    }
                                }
                                Ok(_) => {}
                                Err(error) => {
                                    tracing::warn!("Ignoring invalid bridge message: {error}");
                                }
                            }
                        }
                        Ok(Message::Ping(payload)) => {
                            if write.send(Message::Pong(payload)).await.is_err() {
                                break;
                            }
                        }
                        Ok(Message::Close(frame)) => {
                            tracing::info!("Deploy bridge closed the session: {frame:?}");
                            break;
                        }
                        Ok(_) => {}
                        Err(error) => {
                            tracing::warn!("Deploy bridge read error: {error}");
                            break;
                        }
                    }
                }
            }
            Err(error) => tracing::warn!("{error}"),
        }
        sleep(Duration::from_millis(delay)).await;
        delay = delay.saturating_mul(2).min(max_delay);
    }
}

pub async fn start_handler(
    Extension(state): Extension<Arc<Mutex<LumexWsDeployLoopState>>>,
    Json(cfg): Json<LumexWsDeployLoopConfig>,
) -> impl IntoResponse {
    if cfg.ws_url.trim().is_empty() {
        return Json(serde_json::json!({ "success": false, "error": "ws_url is required." }));
    }
    let mut guard = state.lock().await;
    if guard.is_running() {
        return Json(
            serde_json::json!({ "success": false, "error": "WebSocket deploy loop is already running." }),
        );
    }
    let handle = tokio::spawn(async move {
        run_lumex_ws_deploy_loop(cfg).await;
    });
    guard.handle = Some(handle);
    Json(serde_json::json!({ "success": true, "message": "WebSocket deploy loop started." }))
}

pub async fn stop_handler(
    Extension(state): Extension<Arc<Mutex<LumexWsDeployLoopState>>>,
) -> impl IntoResponse {
    let mut guard = state.lock().await;
    if let Some(handle) = guard.handle.take() {
        handle.abort();
        Json(serde_json::json!({ "success": true, "message": "WebSocket deploy loop stopped." }))
    } else {
        Json(
            serde_json::json!({ "success": false, "error": "WebSocket deploy loop is not running." }),
        )
    }
}

pub async fn status_handler(
    Extension(state): Extension<Arc<Mutex<LumexWsDeployLoopState>>>,
) -> impl IntoResponse {
    let guard = state.lock().await;
    Json(serde_json::json!({ "success": true, "running": guard.is_running() }))
}

pub async fn generic_start_handler(
    Extension(state): Extension<Arc<Mutex<LumexGenericWsLoopState>>>,
    Json(req): Json<LumexGenericWsStartRequest>,
) -> impl IntoResponse {
    if req.loop_config.ws_url.trim().is_empty() {
        return Json(serde_json::json!({ "success": false, "error": "ws_url is required." }));
    }
    let mut guard = state.lock().await;
    if guard.is_running() {
        return Json(
            serde_json::json!({ "success": false, "error": "Generic WebSocket loop is already running." }),
        );
    }
    let base_pipeline = req.base_pipeline;
    let handle = tokio::spawn(async move {
        run_lumex_ws_reconnect_loop(
            req.loop_config,
            move |_run_id, backend_changed, preferred_serial| {
                let mut pipeline = base_pipeline.clone();
                pipeline.backend_changed = backend_changed;
                apply_target_to_pipeline(&mut pipeline, preferred_serial.as_deref());
                async move {
                    match spawn_blocking(move || run_lumex_deploy_step(&pipeline)).await {
                        Ok(Ok(report)) => Ok((
                            report.target_serial,
                            format!("{:?}", report.target_kind),
                            report.used_fallback_apk,
                            report.total_ms,
                            report.summary,
                        )),
                        Ok(Err(error)) => Err(error),
                        Err(error) => Err(error.to_string()),
                    }
                }
            },
        )
        .await;
    });
    guard.handle = Some(handle);
    Json(serde_json::json!({ "success": true, "message": "Generic WebSocket loop started." }))
}

pub async fn generic_stop_handler(
    Extension(state): Extension<Arc<Mutex<LumexGenericWsLoopState>>>,
) -> impl IntoResponse {
    let mut guard = state.lock().await;
    if let Some(handle) = guard.handle.take() {
        handle.abort();
        Json(serde_json::json!({ "success": true, "message": "Generic WebSocket loop stopped." }))
    } else {
        Json(
            serde_json::json!({ "success": false, "error": "Generic WebSocket loop is not running." }),
        )
    }
}

pub async fn generic_status_handler(
    Extension(state): Extension<Arc<Mutex<LumexGenericWsLoopState>>>,
) -> impl IntoResponse {
    let guard = state.lock().await;
    Json(serde_json::json!({ "success": true, "running": guard.is_running() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wireless_serial_into_endpoint() {
        let endpoint = wireless_endpoint_from_serial("192.168.1.45:5555").unwrap();
        assert_eq!(endpoint.ip, "192.168.1.45");
        assert_eq!(endpoint.port, 5555);
        assert!(wireless_endpoint_from_serial("emulator-5554").is_none());
    }

    #[test]
    fn apply_target_sets_preferred_serial_and_wireless_endpoint() {
        let mut config = LumexPipelineConfig::default();
        apply_target_to_pipeline(&mut config, Some("192.168.1.45:5555"));
        assert_eq!(
            config.preferred_serial.as_deref(),
            Some("192.168.1.45:5555")
        );
        assert!(config.prefer_wireless);
        assert_eq!(
            config.wireless_endpoint.map(|endpoint| endpoint.port),
            Some(5555)
        );
    }

    #[test]
    fn default_config_uses_bounded_backoff() {
        let config = LumexWsDeployLoopConfig::default();
        assert_eq!(config.reconnect_delay_ms, 2000);
        assert_eq!(config.max_reconnect_delay_ms, 30000);
    }
}
