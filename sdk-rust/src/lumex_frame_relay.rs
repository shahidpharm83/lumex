use axum::{extract::Extension, response::IntoResponse, Json};
use base64::{engine::general_purpose::STANDARD, Engine};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;

use crate::lumex_ws_client::{connect_bridge_ws, LumexBridgeRead, LumexBridgeSink};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RelayControlMessage {
    #[serde(rename = "stream_hello")]
    StreamHello {
        session_id: String,
        role: String,
        mode: String,
        #[serde(default)]
        mime: Option<String>,
    },

    #[serde(rename = "frame_meta")]
    FrameMeta {
        session_id: String,
        seq: u64,
        width: u32,
        height: u32,
    },
}

#[derive(Debug, Deserialize)]
pub struct FrameSendRequest {
    pub ws_url: String,
    pub session_id: String,
    #[serde(default)]
    pub auth_token: Option<String>,
    #[serde(default)]
    pub mime: Option<String>,
    pub width: u32,
    pub height: u32,
    pub frame_base64: String,
}

#[derive(Default)]
pub struct FrameListenerState {
    pub handle: Option<JoinHandle<()>>,
    pub latest_frame_base64: Option<String>,
    pub frame_count: u64,
}

impl FrameListenerState {
    pub fn is_running(&self) -> bool {
        self.handle
            .as_ref()
            .map(|handle| !handle.is_finished())
            .unwrap_or(false)
    }
}

#[derive(Debug, Deserialize)]
pub struct FrameListenRequest {
    pub ws_url: String,
    pub session_id: String,
    #[serde(default = "default_frame_mode")]
    pub mode: String,
    #[serde(default)]
    pub auth_token: Option<String>,
}

fn default_frame_mode() -> String {
    "frames".to_string()
}

pub struct FrameRelayClient {
    write: LumexBridgeSink,
    _read: LumexBridgeRead,
    session_id: String,
    seq: u64,
}

impl FrameRelayClient {
    pub async fn connect(
        ws_url: &str,
        session_id: &str,
        mode: &str,
        mime: Option<&str>,
        auth_token: Option<&str>,
    ) -> Result<Self, String> {
        let stream = connect_bridge_ws(ws_url, auth_token).await?;
        let (mut write, read) = stream.split();
        let hello = RelayControlMessage::StreamHello {
            session_id: session_id.to_string(),
            role: "runner".to_string(),
            mode: mode.to_string(),
            mime: mime.map(str::to_string),
        };
        let json = serde_json::to_string(&hello)
            .map_err(|error| format!("Could not serialize StreamHello: {error}"))?;
        write
            .send(Message::Text(json))
            .await
            .map_err(|error| format!("Could not send StreamHello: {error}"))?;
        Ok(Self {
            write,
            _read: read,
            session_id: session_id.to_string(),
            seq: 0,
        })
    }

    pub async fn send_frame(
        &mut self,
        width: u32,
        height: u32,
        frame_bytes: Vec<u8>,
    ) -> Result<u64, String> {
        if frame_bytes.is_empty() {
            return Err("Frame data is empty.".to_string());
        }
        let meta = RelayControlMessage::FrameMeta {
            session_id: self.session_id.clone(),
            seq: self.seq,
            width,
            height,
        };
        let meta_json = serde_json::to_string(&meta)
            .map_err(|error| format!("Could not serialize FrameMeta: {error}"))?;
        self.write
            .send(Message::Text(meta_json))
            .await
            .map_err(|error| format!("Could not send FrameMeta: {error}"))?;
        self.write
            .send(Message::Binary(frame_bytes))
            .await
            .map_err(|error| format!("Could not send binary frame: {error}"))?;
        let seq = self.seq;
        self.seq = self.seq.wrapping_add(1);
        Ok(seq)
    }

    pub async fn close(mut self) -> Result<(), String> {
        self.write
            .close()
            .await
            .map_err(|error| format!("Could not close frame relay: {error}"))
    }
}

pub async fn send_binary_frame_over_ws(
    ws_url: &str,
    session_id: &str,
    seq: u64,
    width: u32,
    height: u32,
    mime: &str,
    frame_bytes: Vec<u8>,
    auth_token: Option<&str>,
) -> Result<(), String> {
    if frame_bytes.is_empty() {
        return Err("Frame data is empty.".to_string());
    }
    let mut client =
        FrameRelayClient::connect(ws_url, session_id, "frames", Some(mime), auth_token).await?;
    if client.seq != seq {
        client.seq = seq;
    }
    let _ = client.send_frame(width, height, frame_bytes).await?;
    client.close().await
}

pub async fn listen_binary_frames_for_ide<F, Fut>(
    ws_url: &str,
    session_id: &str,
    mode: &str,
    auth_token: Option<&str>,
    mut on_frame: F,
) -> Result<(), String>
where
    F: FnMut(Vec<u8>) -> Fut,
    Fut: std::future::Future<Output = Result<(), String>>,
{
    let stream = connect_bridge_ws(ws_url, auth_token).await?;
    let (mut write, mut read) = stream.split();
    let hello = RelayControlMessage::StreamHello {
        session_id: session_id.to_string(),
        role: "ide".to_string(),
        mode: mode.to_string(),
        mime: None,
    };
    let json = serde_json::to_string(&hello)
        .map_err(|error| format!("Could not serialize IDE StreamHello: {error}"))?;
    write
        .send(Message::Text(json))
        .await
        .map_err(|error| format!("Could not send IDE StreamHello: {error}"))?;
    while let Some(message) = read.next().await {
        match message {
            Ok(Message::Binary(bytes)) => on_frame(bytes).await?,
            Ok(Message::Ping(payload)) => {
                let _ = write.send(Message::Pong(payload)).await;
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("WebSocket read error: {error}")),
        }
    }
    Ok(())
}

pub async fn send_handler(Json(req): Json<FrameSendRequest>) -> impl IntoResponse {
    if req.ws_url.trim().is_empty() || req.session_id.trim().is_empty() {
        return Json(
            serde_json::json!({ "success": false, "error": "ws_url and session_id are required." }),
        );
    }
    let bytes = match STANDARD.decode(req.frame_base64.trim()) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Json(
                serde_json::json!({ "success": false, "error": format!("Invalid frame_base64: {error}") }),
            );
        }
    };
    let mime = req.mime.as_deref().unwrap_or("image/jpeg");
    let result = send_binary_frame_over_ws(
        req.ws_url.trim(),
        req.session_id.trim(),
        0,
        req.width,
        req.height,
        mime,
        bytes,
        req.auth_token.as_deref(),
    )
    .await;
    match result {
        Ok(()) => Json(serde_json::json!({ "success": true, "message": "Frame sent." })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error })),
    }
}

pub async fn listen_start_handler(
    Extension(state): Extension<Arc<Mutex<FrameListenerState>>>,
    Json(req): Json<FrameListenRequest>,
) -> impl IntoResponse {
    if req.ws_url.trim().is_empty() || req.session_id.trim().is_empty() {
        return Json(
            serde_json::json!({ "success": false, "error": "ws_url and session_id are required." }),
        );
    }
    let mut guard = state.lock().await;
    if guard.is_running() {
        return Json(
            serde_json::json!({ "success": false, "error": "Frame listener is already running." }),
        );
    }
    let task_state = state.clone();
    let ws_url = req.ws_url;
    let session_id = req.session_id;
    let mode = req.mode;
    let auth_token = req.auth_token;
    let handle = tokio::spawn(async move {
        let result = listen_binary_frames_for_ide(
            &ws_url,
            &session_id,
            &mode,
            auth_token.as_deref(),
            |bytes| {
                let task_state = task_state.clone();
                async move {
                    let mut guard = task_state.lock().await;
                    guard.latest_frame_base64 = Some(STANDARD.encode(bytes));
                    guard.frame_count = guard.frame_count.saturating_add(1);
                    Ok(())
                }
            },
        )
        .await;
        if let Err(error) = result {
            tracing::warn!("Frame listener stopped: {error}");
        }
    });
    guard.handle = Some(handle);
    Json(serde_json::json!({ "success": true, "message": "Frame listener started." }))
}

pub async fn listen_stop_handler(
    Extension(state): Extension<Arc<Mutex<FrameListenerState>>>,
) -> impl IntoResponse {
    let mut guard = state.lock().await;
    if let Some(handle) = guard.handle.take() {
        handle.abort();
        Json(serde_json::json!({ "success": true, "message": "Frame listener stopped." }))
    } else {
        Json(serde_json::json!({ "success": false, "error": "Frame listener is not running." }))
    }
}

pub async fn listen_status_handler(
    Extension(state): Extension<Arc<Mutex<FrameListenerState>>>,
) -> impl IntoResponse {
    let guard = state.lock().await;
    Json(serde_json::json!({
        "success": true,
        "running": guard.is_running(),
        "frame_count": guard.frame_count,
        "has_frame": guard.latest_frame_base64.is_some()
    }))
}

pub async fn latest_frame_handler(
    Extension(state): Extension<Arc<Mutex<FrameListenerState>>>,
) -> impl IntoResponse {
    let guard = state.lock().await;
    Json(serde_json::json!({
        "success": true,
        "frame_base64": guard.latest_frame_base64,
        "frame_count": guard.frame_count
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_stream_hello() {
        let message = RelayControlMessage::StreamHello {
            session_id: "lumex-s1".to_string(),
            role: "runner".to_string(),
            mode: "frames".to_string(),
            mime: Some("image/jpeg".to_string()),
        };
        let value = serde_json::to_value(message).unwrap();
        assert_eq!(
            value.get("type").and_then(|item| item.as_str()),
            Some("stream_hello")
        );
        assert_eq!(
            value.get("role").and_then(|item| item.as_str()),
            Some("runner")
        );
    }

    #[test]
    fn decodes_base64_frame_payload() {
        assert_eq!(STANDARD.decode("aGVsbG8=").unwrap(), b"hello");
    }
}
