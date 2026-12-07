use axum::{extract::Extension, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{fs, path::PathBuf, sync::Arc};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CiTargetKind {
    Linux,
    Windows,
    Macos,
    Android,
    Ios,
    Embedded,
    Web,
    #[serde(rename = "harmonyos", alias = "harmony", alias = "harmony_os")]
    HarmonyOs,
}

impl CiTargetKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            CiTargetKind::Linux => "linux",
            CiTargetKind::Windows => "windows",
            CiTargetKind::Macos => "macos",
            CiTargetKind::Android => "android",
            CiTargetKind::Ios => "ios",
            CiTargetKind::Embedded => "embedded",
            CiTargetKind::Web => "web",
            CiTargetKind::HarmonyOs => "harmonyos",
        }
    }

    pub fn target_triple(&self) -> &'static str {
        match self {
            CiTargetKind::Linux => "x86_64-unknown-linux-gnu",
            CiTargetKind::Windows => "x86_64-pc-windows-gnu",
            CiTargetKind::Macos => "aarch64-apple-darwin",
            CiTargetKind::Android => "aarch64-linux-android",
            CiTargetKind::Ios => "aarch64-apple-ios",
            CiTargetKind::Embedded => "thumbv7em-none-eabihf",
            CiTargetKind::Web => "wasm32-unknown-unknown",
            CiTargetKind::HarmonyOs => "aarch64-unknown-linux-ohos",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value
            .trim()
            .to_lowercase()
            .replace(['-', ' '], "_")
            .as_str()
        {
            "linux" => Some(CiTargetKind::Linux),
            "windows" | "win" => Some(CiTargetKind::Windows),
            "macos" | "mac_os" | "osx" => Some(CiTargetKind::Macos),
            "android" => Some(CiTargetKind::Android),
            "ios" | "iphoneos" => Some(CiTargetKind::Ios),
            "embedded" | "iot" | "embedded_iot" => Some(CiTargetKind::Embedded),
            "web" | "wasm" | "web_wasm" => Some(CiTargetKind::Web),
            "harmonyos" | "harmony_os" | "harmony" => Some(CiTargetKind::HarmonyOs),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LumexCiProvisionState {
    pub target: CiTargetKind,
    pub image_dir: PathBuf,
    pub image_activated: bool,
    pub vnc_enabled: bool,
    pub vnc_endpoint: Option<String>,
    pub ws_enabled: bool,
    pub ws_endpoint: Option<String>,
    pub session_id: String,
}

impl Default for LumexCiProvisionState {
    fn default() -> Self {
        Self::new(CiTargetKind::Linux, PathBuf::from(".lumex"), "lumex-local")
    }
}

impl LumexCiProvisionState {
    pub fn new(target: CiTargetKind, base_dir: PathBuf, session_id: impl Into<String>) -> Self {
        let session_id = session_id.into();
        let session_id = if session_id.trim().is_empty() {
            "lumex-local".to_string()
        } else {
            session_id.trim().to_string()
        };
        Self {
            target,
            image_dir: base_dir.join("images").join(target.as_str()),
            image_activated: false,
            vnc_enabled: false,
            vnc_endpoint: None,
            ws_enabled: false,
            ws_endpoint: None,
            session_id,
        }
    }

    pub fn mark_ready(
        &mut self,
        vnc_port: Option<u16>,
        ws_url: Option<String>,
    ) -> Result<(), String> {
        fs::create_dir_all(&self.image_dir)
            .map_err(|error| format!("Target image directory could not be created: {error}"))?;
        self.image_activated = true;
        self.vnc_enabled = false;
        self.vnc_endpoint = None;
        self.ws_enabled = false;
        self.ws_endpoint = None;

        if let Some(port) = vnc_port {
            if port == 0 {
                return Err("Invalid VNC port (0).".to_string());
            }
            self.vnc_enabled = true;
            self.vnc_endpoint = Some(format!("127.0.0.1:{port}"));
        }

        if let Some(url) = ws_url
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        {
            self.ws_enabled = true;
            self.ws_endpoint = Some(url);
        }

        Ok(())
    }

    pub fn status_line(&self) -> String {
        format!(
            "[session={}] target={} ({}) | image_activated={} | vnc={} ({}) | ws={} ({})",
            self.session_id,
            self.target.as_str(),
            self.target.target_triple(),
            self.image_activated,
            self.vnc_enabled,
            self.vnc_endpoint.as_deref().unwrap_or("off"),
            self.ws_enabled,
            self.ws_endpoint.as_deref().unwrap_or("off"),
        )
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LumexCiProvisionInitRequest {
    pub target: CiTargetKind,
    #[serde(default)]
    pub base_dir: Option<PathBuf>,
    #[serde(default)]
    pub session_id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LumexCiProvisionReadyRequest {
    #[serde(default)]
    pub vnc_port: Option<u16>,
    #[serde(default)]
    pub ws_url: Option<String>,
}

pub async fn init_handler(
    Extension(state): Extension<Arc<Mutex<LumexCiProvisionState>>>,
    Json(cfg): Json<LumexCiProvisionInitRequest>,
) -> impl IntoResponse {
    let base_dir = cfg.base_dir.unwrap_or_else(|| PathBuf::from(".lumex"));
    let next = LumexCiProvisionState::new(cfg.target, base_dir, cfg.session_id);
    let mut state = state.lock().await;
    *state = next;
    Json(json!({
        "success": true,
        "state": state.clone(),
        "status_line": state.status_line(),
    }))
}

pub async fn ready_handler(
    Extension(state): Extension<Arc<Mutex<LumexCiProvisionState>>>,
    Json(cfg): Json<LumexCiProvisionReadyRequest>,
) -> impl IntoResponse {
    let mut state = state.lock().await;
    match state.mark_ready(cfg.vnc_port, cfg.ws_url) {
        Ok(()) => Json(json!({
            "success": true,
            "state": state.clone(),
            "status_line": state.status_line(),
        })),
        Err(error) => Json(json!({ "success": false, "error": error })),
    }
}

pub async fn status_handler(
    Extension(state): Extension<Arc<Mutex<LumexCiProvisionState>>>,
) -> impl IntoResponse {
    let state = state.lock().await;
    Json(json!({
        "success": true,
        "state": state.clone(),
        "status_line": state.status_line(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_target_aliases() {
        assert_eq!(CiTargetKind::parse("Linux"), Some(CiTargetKind::Linux));
        assert_eq!(CiTargetKind::parse("win"), Some(CiTargetKind::Windows));
        assert_eq!(
            CiTargetKind::parse("HarmonyOS"),
            Some(CiTargetKind::HarmonyOs)
        );
        assert_eq!(CiTargetKind::parse("unknown"), None);
    }

    #[test]
    fn mark_ready_sets_endpoints() {
        let mut state = LumexCiProvisionState::new(
            CiTargetKind::HarmonyOs,
            std::env::temp_dir().join(format!("lumex-ci-{}", std::process::id())),
            "gh-42",
        );
        state
            .mark_ready(Some(5900), Some("wss://bridge.example/ws".to_string()))
            .unwrap();
        assert!(state.image_activated);
        assert_eq!(state.vnc_endpoint.as_deref(), Some("127.0.0.1:5900"));
        assert_eq!(
            state.ws_endpoint.as_deref(),
            Some("wss://bridge.example/ws")
        );
        assert!(state.status_line().contains("session=gh-42"));
    }

    #[test]
    fn mark_ready_rejects_zero_port() {
        let mut state = LumexCiProvisionState::default();
        assert!(state.mark_ready(Some(0), None).is_err());
    }
}
