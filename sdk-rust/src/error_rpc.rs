use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReloadErrorStage {
    Build,
    Push,
    Broadcast,
    Install,
    Launch,
    Watcher,
}

impl ReloadErrorStage {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReloadErrorStage::Build => "Build",
            ReloadErrorStage::Push => "Push",
            ReloadErrorStage::Broadcast => "Broadcast",
            ReloadErrorStage::Install => "Install",
            ReloadErrorStage::Launch => "Launch",
            ReloadErrorStage::Watcher => "Watcher",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReloadErrorPayload {
    pub stage: ReloadErrorStage,
    pub elapsed_ms: u128,
    pub message: String,
    #[serde(default)]
    pub target_serial: Option<String>,
}

pub fn escape_json_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn serialize_reload_error_notification(method: &str, err: &ReloadErrorPayload) -> String {
    let method_name = if method.trim().is_empty() {
        "lumex.hotReload.error"
    } else {
        method.trim()
    };
    let serial_json = match err.target_serial.as_deref() {
        Some(serial) if !serial.trim().is_empty() => {
            format!("\"{}\"", escape_json_str(serial.trim()))
        }
        _ => "null".to_string(),
    };
    format!(
        r#"{{"jsonrpc":"2.0","method":"{}","params":{{"stage":"{}","elapsed_ms":{},"message":"{}","target_serial":{}}}}}"#,
        escape_json_str(method_name),
        err.stage.as_str(),
        err.elapsed_ms,
        escape_json_str(&err.message),
        serial_json,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_notification_without_id() {
        let payload = ReloadErrorPayload {
            stage: ReloadErrorStage::Build,
            elapsed_ms: 92,
            message: "build failed: unexpected `}`".to_string(),
            target_serial: Some("emulator-5554".to_string()),
        };
        let text = serialize_reload_error_notification("", &payload);
        assert!(text.contains("\"jsonrpc\":\"2.0\""));
        assert!(text.contains("\"method\":\"lumex.hotReload.error\""));
        assert!(text.contains("\"stage\":\"Build\""));
        assert!(text.contains("\"elapsed_ms\":92"));
        assert!(text.contains("\"target_serial\":\"emulator-5554\""));
        assert!(!text.contains("\"id\""));
    }

    #[test]
    fn serializes_null_when_no_serial_is_present() {
        let payload = ReloadErrorPayload {
            stage: ReloadErrorStage::Push,
            elapsed_ms: 410,
            message: "line one\nline two \"quoted\"".to_string(),
            target_serial: None,
        };
        let text = serialize_reload_error_notification("lumex.hotReload.error", &payload);
        assert!(text.contains("\"target_serial\":null"));
        assert!(text.contains("line one\\nline two \\\"quoted\\\""));
    }
}
