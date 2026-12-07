use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::sleep;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

pub type LumexBridgeStream = WebSocketStream<MaybeTlsStream<TcpStream>>;
pub type LumexBridgeSink = SplitSink<LumexBridgeStream, Message>;
pub type LumexBridgeRead = SplitStream<LumexBridgeStream>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum LumexBridgeMessage {
    #[serde(rename = "ide_register")]
    IdeRegister {
        session_id: String,
        target_mode: String,
        target_serial: Option<String>,
    },

    #[serde(rename = "github_build_ready")]
    GithubBuildReady {
        run_id: String,
        #[serde(default)]
        backend_changed: bool,
        #[serde(default)]
        artifact_name: Option<String>,
        #[serde(default)]
        bundle_path: Option<String>,
        #[serde(default)]
        fallback_apk_path: Option<String>,
        #[serde(default)]
        target_platform: Option<String>,
        #[serde(default)]
        sha: Option<String>,
    },

    #[serde(rename = "device_deploy_report")]
    DeviceDeployReport {
        run_id: String,
        target_serial: String,
        target_kind: String,
        used_fallback_apk: bool,
        total_ms: u128,
        ok: bool,
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LumexWsLoopConfig {
    pub ws_url: String,
    pub session_id: String,
    pub target_mode: String,
    pub target_serial: Option<String>,
    pub reconnect_delay_ms: u64,
    pub max_reconnect_delay_ms: u64,
    pub auth_token: Option<String>,
}

impl Default for LumexWsLoopConfig {
    fn default() -> Self {
        Self {
            ws_url: String::new(),
            session_id: "lumex-ide".to_string(),
            target_mode: "android".to_string(),
            target_serial: None,
            reconnect_delay_ms: 2000,
            max_reconnect_delay_ms: 30000,
            auth_token: None,
        }
    }
}

pub async fn connect_bridge_ws(
    ws_url: &str,
    auth_token: Option<&str>,
) -> Result<LumexBridgeStream, String> {
    let mut request = ws_url
        .into_client_request()
        .map_err(|error| format!("Invalid WebSocket URL: {error}"))?;
    if let Some(token) = auth_token.map(str::trim).filter(|token| !token.is_empty()) {
        let header = format!("Bearer {token}");
        let value = HeaderValue::from_str(&header)
            .map_err(|error| format!("Invalid WebSocket auth token: {error}"))?;
        request.headers_mut().insert("Authorization", value);
    }
    connect_async(request)
        .await
        .map(|(stream, _)| stream)
        .map_err(|error| format!("Could not connect to WebSocket bridge: {error}"))
}

fn normalize_delay(delay_ms: u64) -> u64 {
    if delay_ms == 0 {
        2000
    } else {
        delay_ms
    }
}

pub fn build_error_report(
    run_id: &str,
    cfg: &LumexWsLoopConfig,
    message: String,
) -> LumexBridgeMessage {
    LumexBridgeMessage::DeviceDeployReport {
        run_id: run_id.to_string(),
        target_serial: cfg
            .target_serial
            .clone()
            .unwrap_or_else(|| "none".to_string()),
        target_kind: cfg.target_mode.clone(),
        used_fallback_apk: false,
        total_ms: 0,
        ok: false,
        message,
    }
}

pub async fn process_incoming_text<F, Fut>(
    raw_text: &str,
    cfg: &LumexWsLoopConfig,
    mut deploy_handler: F,
) -> Option<String>
where
    F: FnMut(String, bool, Option<String>) -> Fut,
    Fut: std::future::Future<Output = Result<(String, String, bool, u128, String), String>>,
{
    let message: LumexBridgeMessage = match serde_json::from_str(raw_text) {
        Ok(message) => message,
        Err(error) => {
            tracing::warn!("Ignoring invalid Lumex bridge JSON: {error}");
            return None;
        }
    };
    match message {
        LumexBridgeMessage::GithubBuildReady {
            run_id,
            backend_changed,
            ..
        } => {
            let preferred = cfg.target_serial.clone();
            match deploy_handler(run_id.clone(), backend_changed, preferred).await {
                Ok((serial, kind, used_fallback_apk, total_ms, summary)) => {
                    let report = LumexBridgeMessage::DeviceDeployReport {
                        run_id,
                        target_serial: serial,
                        target_kind: kind,
                        used_fallback_apk,
                        total_ms,
                        ok: true,
                        message: summary,
                    };
                    serde_json::to_string(&report).ok()
                }
                Err(error) => {
                    let report = build_error_report(&run_id, cfg, error);
                    serde_json::to_string(&report).ok()
                }
            }
        }
        LumexBridgeMessage::IdeRegister { .. } | LumexBridgeMessage::DeviceDeployReport { .. } => {
            None
        }
    }
}

pub async fn run_lumex_ws_reconnect_loop<F, Fut>(cfg: LumexWsLoopConfig, mut deploy_handler: F) -> !
where
    F: FnMut(String, bool, Option<String>) -> Fut,
    Fut: std::future::Future<Output = Result<(String, String, bool, u128, String), String>>,
{
    let base_delay = normalize_delay(cfg.reconnect_delay_ms);
    let max_delay = normalize_delay(cfg.max_reconnect_delay_ms).max(base_delay);
    let mut delay = base_delay;

    loop {
        tracing::info!("Connecting to Lumex WebSocket bridge: {}", cfg.ws_url);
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
                            if let Some(reply) =
                                process_incoming_text(&text, &cfg, &mut deploy_handler).await
                            {
                                if let Err(error) = write.send(Message::Text(reply)).await {
                                    tracing::warn!("Could not send deploy report: {error}");
                                    break;
                                }
                            }
                        }
                        Ok(Message::Ping(payload)) => {
                            if write.send(Message::Pong(payload)).await.is_err() {
                                break;
                            }
                        }
                        Ok(Message::Close(frame)) => {
                            tracing::info!("Lumex bridge closed the session: {frame:?}");
                            break;
                        }
                        Ok(_) => {}
                        Err(error) => {
                            tracing::warn!("Lumex bridge read error: {error}");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_build_ready_message() {
        let raw = r#"{"type":"github_build_ready","run_id":"123","backend_changed":true,"artifact_name":"lumex-emulator-artifact","bundle_path":null,"fallback_apk_path":"dist/app.apk"}"#;
        let message: LumexBridgeMessage = serde_json::from_str(raw).unwrap();
        match message {
            LumexBridgeMessage::GithubBuildReady {
                run_id,
                backend_changed,
                fallback_apk_path,
                ..
            } => {
                assert_eq!(run_id, "123");
                assert!(backend_changed);
                assert_eq!(fallback_apk_path.as_deref(), Some("dist/app.apk"));
            }
            _ => panic!("unexpected message variant"),
        }
    }

    #[test]
    fn serializes_deploy_report() {
        let report = LumexBridgeMessage::DeviceDeployReport {
            run_id: "42".to_string(),
            target_serial: "emulator-5554".to_string(),
            target_kind: "Usb".to_string(),
            used_fallback_apk: false,
            total_ms: 1840,
            ok: true,
            message: "Fast UI reload completed".to_string(),
        };
        let value = serde_json::to_value(report).unwrap();
        assert_eq!(
            value.get("type").and_then(|item| item.as_str()),
            Some("device_deploy_report")
        );
        assert_eq!(
            value.get("total_ms").and_then(|item| item.as_u64()),
            Some(1840)
        );
        assert!(value.get("id").is_none());
    }
}
