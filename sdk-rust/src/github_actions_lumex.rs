use axum::{response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::process::Command;

#[derive(Clone, Deserialize)]
pub struct GitHubWorkflowConfig {
    pub owner: String,
    pub repo: String,
    pub workflow_id: String,
    pub git_ref: String,
    pub token: String,
    #[serde(default)]
    pub inputs_json: Option<String>,
}

#[derive(Clone, Deserialize)]
#[serde(default)]
pub struct GitHubWorkflowRequest {
    pub owner: String,
    pub repo: String,
    pub workflow_id: String,
    pub git_ref: String,
    pub token: Option<String>,
    pub inputs_json: Option<String>,
}

impl Default for GitHubWorkflowRequest {
    fn default() -> Self {
        Self {
            owner: String::new(),
            repo: String::new(),
            workflow_id: String::new(),
            git_ref: "main".to_string(),
            token: None,
            inputs_json: None,
        }
    }
}

impl GitHubWorkflowRequest {
    pub fn into_config(self) -> GitHubWorkflowConfig {
        let token = self
            .token
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                std::env::var("GITHUB_TOKEN")
                    .ok()
                    .filter(|value| !value.trim().is_empty())
            })
            .unwrap_or_default();
        GitHubWorkflowConfig {
            owner: self.owner,
            repo: self.repo,
            workflow_id: self.workflow_id,
            git_ref: if self.git_ref.trim().is_empty() {
                "main".to_string()
            } else {
                self.git_ref
            },
            token,
            inputs_json: self.inputs_json,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunStatus {
    pub run_id: String,
    pub status: String,
    pub conclusion: String,
    pub html_url: String,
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

fn run_curl(method: &str, url: &str, token: &str, body: Option<&str>) -> Result<String, String> {
    let auth_header = format!("Authorization: Bearer {}", token.trim());
    let mut command = Command::new("curl");
    command.args([
        "-sS",
        "-L",
        "--max-time",
        "60",
        "-X",
        method,
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        &auth_header,
        "-H",
        "X-GitHub-Api-Version: 2022-11-28",
    ]);
    if let Some(payload) = body {
        command.args(["-H", "Content-Type: application/json", "-d", payload]);
    }
    command.args(["-w", "\n%{http_code}", url]);

    let output = command
        .output()
        .map_err(|error| format!("Could not run curl: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("GitHub API request failed: {stderr}"));
    }
    let raw = String::from_utf8_lossy(&output.stdout);
    let (response_body, status_line) = match raw.rfind('\n') {
        Some(index) => (&raw[..index], raw[index + 1..].trim()),
        None => (raw.as_ref(), ""),
    };
    let code: u16 = status_line.parse().unwrap_or(0);
    if !(200..300).contains(&code) {
        return Err(format!(
            "GitHub API returned HTTP {code}: {}",
            response_body.trim()
        ));
    }
    Ok(response_body.to_string())
}

fn form_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

fn run_curl_form(url: &str, body: &str) -> Result<String, String> {
    let output = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--max-time",
            "30",
            "-X",
            "POST",
            "-H",
            "Accept: application/json",
            "-H",
            "Content-Type: application/x-www-form-urlencoded",
            "--data",
            body,
            "-w",
            "\n%{http_code}",
            url,
        ])
        .output()
        .map_err(|error| format!("Could not run curl: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("GitHub auth request failed: {stderr}"));
    }
    let raw = String::from_utf8_lossy(&output.stdout);
    let (response_body, status_line) = match raw.rfind('\n') {
        Some(index) => (&raw[..index], raw[index + 1..].trim()),
        None => (raw.as_ref(), ""),
    };
    let code: u16 = status_line.parse().unwrap_or(0);
    if !(200..300).contains(&code) {
        return Err(format!(
            "GitHub auth returned HTTP {code}: {}",
            response_body.trim()
        ));
    }
    Ok(response_body.to_string())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct GitHubDeviceStartRequest {
    pub client_id: String,
}

impl Default for GitHubDeviceStartRequest {
    fn default() -> Self {
        Self {
            client_id: String::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct GitHubDevicePollRequest {
    pub client_id: String,
    pub device_code: String,
}

impl Default for GitHubDevicePollRequest {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            device_code: String::new(),
        }
    }
}

pub fn start_device_login(client_id: &str) -> Result<Value, String> {
    let client_id = client_id.trim();
    if client_id.is_empty() {
        return Err("GitHub OAuth App client ID is required.".to_string());
    }
    let body = format!(
        "client_id={}&scope={}",
        form_encode(client_id),
        form_encode("repo workflow")
    );
    let response = run_curl_form("https://github.com/login/device/code", &body)?;
    let value: Value = serde_json::from_str(&response)
        .map_err(|error| format!("Invalid GitHub device code response: {error}"))?;
    if value.get("error").is_some() {
        return Err(format!(
            "GitHub device login failed: {}",
            extract_json_field(&response, "error_description")
                .or_else(|| extract_json_field(&response, "error"))
                .unwrap_or_else(|| "unknown error".to_string())
        ));
    }
    Ok(serde_json::json!({
        "verification_uri": value.get("verification_uri").and_then(field_as_string).unwrap_or_else(|| "https://github.com/login/device".to_string()),
        "verification_uri_complete": value.get("verification_uri_complete").and_then(field_as_string).unwrap_or_default(),
        "user_code": value.get("user_code").and_then(field_as_string).unwrap_or_default(),
        "device_code": value.get("device_code").and_then(field_as_string).unwrap_or_default(),
        "interval": value.get("interval").and_then(field_as_string).unwrap_or_else(|| "5".to_string()),
        "expires_in": value.get("expires_in").and_then(field_as_string).unwrap_or_else(|| "900".to_string()),
    }))
}

pub fn poll_device_login(client_id: &str, device_code: &str) -> Result<Value, String> {
    let client_id = client_id.trim();
    let device_code = device_code.trim();
    if client_id.is_empty() || device_code.is_empty() {
        return Err("client_id and device_code are required.".to_string());
    }
    let body = format!(
        "client_id={}&device_code={}&grant_type={}",
        form_encode(client_id),
        form_encode(device_code),
        form_encode("urn:ietf:params:oauth:grant-type:device_code")
    );
    let response = run_curl_form("https://github.com/login/oauth/access_token", &body)?;
    let value: Value = serde_json::from_str(&response)
        .map_err(|error| format!("Invalid GitHub token response: {error}"))?;
    if let Some(token) = value.get("access_token").and_then(field_as_string) {
        return Ok(serde_json::json!({
            "success": true,
            "token": token,
            "scope": value.get("scope").and_then(field_as_string).unwrap_or_default(),
        }));
    }
    let error = value
        .get("error")
        .and_then(field_as_string)
        .unwrap_or_else(|| "authorization_pending".to_string());
    if error == "authorization_pending" || error == "slow_down" {
        return Ok(serde_json::json!({
            "success": false,
            "pending": true,
            "error": error,
        }));
    }
    Err(format!(
        "GitHub authorization failed: {}",
        value
            .get("error_description")
            .and_then(field_as_string)
            .unwrap_or(error)
    ))
}

fn masked_environment_token() -> (bool, String) {
    let token = std::env::var("GITHUB_TOKEN")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    match token {
        Some(value) => {
            let chars: Vec<char> = value.chars().collect();
            let masked = if chars.len() >= 8 {
                format!(
                    "{}...{}",
                    chars[..4].iter().collect::<String>(),
                    chars[chars.len() - 4..].iter().collect::<String>()
                )
            } else {
                "****".to_string()
            };
            (true, masked)
        }
        None => (false, String::new()),
    }
}

pub async fn token_status_handler() -> impl IntoResponse {
    let (configured, masked) = masked_environment_token();
    Json(serde_json::json!({
        "success": true,
        "configured": configured,
        "masked": masked,
        "source": if configured { "GITHUB_TOKEN" } else { "none" },
    }))
}

pub async fn device_start_handler(Json(req): Json<GitHubDeviceStartRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || start_device_login(&req.client_id)).await;
    match result {
        Ok(Ok(value)) => Json(serde_json::json!({ "success": true, "device": value })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn device_poll_handler(Json(req): Json<GitHubDevicePollRequest>) -> impl IntoResponse {
    let result =
        tokio::task::spawn_blocking(move || poll_device_login(&req.client_id, &req.device_code))
            .await;
    match result {
        Ok(Ok(value)) => Json(value),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

fn field_as_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Null => Some("none".to_string()),
        _ => None,
    }
}

#[allow(dead_code)]
pub fn extract_json_field(json: &str, key: &str) -> Option<String> {
    let value: Value = serde_json::from_str(json).ok()?;
    value.get(key).and_then(field_as_string)
}

fn extract_run_field(run: &Value, key: &str) -> String {
    run.get(key).and_then(field_as_string).unwrap_or_else(|| {
        if key == "conclusion" {
            "none"
        } else {
            "unknown"
        }
        .to_string()
    })
}

pub fn trigger_lumex_workflow(cfg: &GitHubWorkflowConfig) -> Result<String, String> {
    if cfg.owner.trim().is_empty()
        || cfg.repo.trim().is_empty()
        || cfg.workflow_id.trim().is_empty()
        || cfg.git_ref.trim().is_empty()
        || cfg.token.trim().is_empty()
    {
        return Err("owner, repo, workflow_id, git_ref and token are required.".to_string());
    }
    if let Some(inputs) = cfg.inputs_json.as_deref().map(str::trim) {
        if !inputs.is_empty() {
            match serde_json::from_str::<Value>(inputs) {
                Ok(Value::Object(_)) => {}
                _ => return Err("inputs_json must be a JSON object.".to_string()),
            }
        }
    }
    let url = format!(
        "https://api.github.com/repos/{}/{}/actions/workflows/{}/dispatches",
        cfg.owner.trim(),
        cfg.repo.trim(),
        cfg.workflow_id.trim()
    );
    let payload = match cfg.inputs_json.as_deref().map(str::trim) {
        Some(inputs) if !inputs.is_empty() => format!(
            "{{\"ref\":\"{}\",\"inputs\":{}}}",
            escape_json_str(cfg.git_ref.trim()),
            inputs
        ),
        _ => format!("{{\"ref\":\"{}\"}}", escape_json_str(cfg.git_ref.trim())),
    };
    run_curl("POST", &url, &cfg.token, Some(&payload))?;
    Ok(format!(
        "GitHub Actions workflow '{}' ({}) triggered.",
        cfg.workflow_id, cfg.git_ref
    ))
}

pub fn check_latest_workflow_status(
    cfg: &GitHubWorkflowConfig,
) -> Result<WorkflowRunStatus, String> {
    if cfg.owner.trim().is_empty()
        || cfg.repo.trim().is_empty()
        || cfg.workflow_id.trim().is_empty()
        || cfg.token.trim().is_empty()
    {
        return Err("owner, repo, workflow_id and token are required.".to_string());
    }
    let url = format!(
        "https://api.github.com/repos/{}/{}/actions/workflows/{}/runs?per_page=1",
        cfg.owner.trim(),
        cfg.repo.trim(),
        cfg.workflow_id.trim()
    );
    let body = run_curl("GET", &url, &cfg.token, None)?;
    let value: Value = serde_json::from_str(&body)
        .map_err(|error| format!("Invalid GitHub API response: {error}"))?;
    let run = value
        .get("workflow_runs")
        .and_then(Value::as_array)
        .and_then(|runs| runs.first())
        .ok_or_else(|| "Workflow run not found.".to_string())?;
    Ok(WorkflowRunStatus {
        run_id: extract_run_field(run, "id"),
        status: extract_run_field(run, "status"),
        conclusion: extract_run_field(run, "conclusion"),
        html_url: extract_run_field(run, "html_url"),
    })
}

pub async fn trigger_handler(Json(req): Json<GitHubWorkflowRequest>) -> impl IntoResponse {
    let config = req.into_config();
    let result = tokio::task::spawn_blocking(move || trigger_lumex_workflow(&config)).await;
    match result {
        Ok(Ok(message)) => Json(serde_json::json!({ "success": true, "message": message })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

pub async fn status_handler(Json(req): Json<GitHubWorkflowRequest>) -> impl IntoResponse {
    let config = req.into_config();
    let result = tokio::task::spawn_blocking(move || check_latest_workflow_status(&config)).await;
    match result {
        Ok(Ok(status)) => Json(serde_json::json!({ "success": true, "status": status })),
        Ok(Err(error)) => Json(serde_json::json!({ "success": false, "error": error })),
        Err(error) => Json(serde_json::json!({ "success": false, "error": error.to_string() })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_device_flow_form_values() {
        assert_eq!(form_encode("client id"), "client%20id");
        assert_eq!(
            form_encode("urn:ietf:params:oauth:grant-type:device_code"),
            "urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code"
        );
    }

    #[test]
    fn rejects_empty_device_login_client_id() {
        assert!(start_device_login("").is_err());
        assert!(poll_device_login("client", "").is_err());
    }

    #[test]
    fn extracts_json_fields() {
        let json = r#"{"id":123,"status":"completed","conclusion":null}"#;
        assert_eq!(extract_json_field(json, "id").as_deref(), Some("123"));
        assert_eq!(
            extract_json_field(json, "status").as_deref(),
            Some("completed")
        );
        assert_eq!(
            extract_json_field(json, "conclusion").as_deref(),
            Some("none")
        );
    }

    #[test]
    fn rejects_invalid_config_without_network() {
        let config = GitHubWorkflowConfig {
            owner: String::new(),
            repo: "lumex-app".to_string(),
            workflow_id: "build-lumex.yml".to_string(),
            git_ref: "main".to_string(),
            token: "token".to_string(),
            inputs_json: None,
        };
        assert!(trigger_lumex_workflow(&config).is_err());
        assert!(check_latest_workflow_status(&config).is_err());
    }

    #[test]
    fn rejects_non_object_inputs() {
        let config = GitHubWorkflowConfig {
            owner: "lumex-dev".to_string(),
            repo: "lumex-app".to_string(),
            workflow_id: "build-lumex.yml".to_string(),
            git_ref: "main".to_string(),
            token: "token".to_string(),
            inputs_json: Some("[1,2]".to_string()),
        };
        let error = trigger_lumex_workflow(&config).unwrap_err();
        assert!(error.contains("JSON object"));
    }

    #[test]
    fn request_uses_git_ref_default() {
        let request = GitHubWorkflowRequest::default();
        assert_eq!(request.git_ref, "main");
    }
}
