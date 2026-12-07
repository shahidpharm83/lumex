use crate::compiler;
use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use bytes::Bytes;
use futures_util::stream::unfold;
use reqwest::{Client, Response as HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{
    process::Command,
    sync::{mpsc, Mutex},
};

const INDEX_VERSION: u32 = 5;
const MAX_CHUNK_CHARS: usize = 1400;
const MAX_OUTPUT_TOKENS: u64 = 8192;
const PROVIDER_CATALOG_URL: &str = "https://models.dev/api.json";
const GEMINI_PRICING_URL: &str = "https://aistudio.google.com/docs/pricing";
const PROVIDER_CATALOG_FILE: &str = ".lumex-provider-catalog.json";
const CODING_BRIEF: &str = r#"Canonical Edition 2.0 Lumex profile: Lumex_Programming_Guide/DECISIONS.md and Section 10 (13_section-10-normative-lumex-syntax-profile.md) are normative; the v11 catalog is historical background. Source files use .lumex and compiled bundles use .lumexb. Write indentation-only blocks with 4 spaces per level; do not use braces for declarations, functions, control flow, stores, or UI. Braces remain only for collection/map literals, enum bodies, and current-core match arms. Canonical forms: module, import, typed const/let/var, fn or pub fn with explicit return, class with typed fields, store fields as var, and pub screen/ui/adaptive. Use print, + concatenation, and str(value); never println or interpolation. Canonical core types: Int, Float, Bool, String, Void, List<T>, Map<String, V>, and T?. Result<T,E>, Array<T,N>, Tensor<Float>, Task<T>, and Chan<T> are target-profile extensions, not current compiler-core. The Rust core verifies Int/Float/Bool/String/Void, List<T>, Map<String,V>, T?/null/??, positional constructors and calls, class as a field-only record, ordinary functions, store/screen/ui declaration overlays, if/else, while, exclusive start..end, list/map iteration, break/continue, and verified lx_* builtins. Core gaps: Result/Ok/Err/?, named/default arguments, inclusive ..=, indentation match, enum Name (core uses lx_enum with braces), tuples, field-named record literals, if/match value expressions, generics, impl/traits/class methods/self, try/finally, store runtime access, ?. safe navigation, method-style helpers, closures, Set/range(), mixed numeric arithmetic, and non-catalog networking/filesystem/database/WebSocket helpers. Use lx_list_len/lx_list_append/lx_list_concat, lx_map_len/lx_map_contains, str_* helpers, &&/||/!, and matching numeric types or explicit lx_cast_* conversions. Legacy spellings pubx/fnx/fixv/mutv/giv/pullx, use/pull, @/$, struct, state, println, and lowercase type aliases are compatibility only. Prefer symbols in RETRIEVED SDK CONTEXT and verified compiler builtins; label target-profile extensions as extensions and never invent symbols. success from /api/compile means parse, type-check, and bounded interpreter execution succeeded; native codegen covers only a partial numeric subset."#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProviderKind {
    OpenAICompatible,
    Gemini,
    Anthropic,
}

#[derive(Clone, Debug)]
struct Provider {
    id: String,
    label: String,
    kind: ProviderKind,
    base_url: String,
    model: String,
    api_key: String,
    api_keys: Vec<String>,
    embedding_model: String,
    models: Vec<String>,
    fallback_models: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct CatalogModel {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    updated: String,
    #[serde(default)]
    free: bool,
    #[serde(default)]
    use_cases: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct CatalogProvider {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    env: Vec<String>,
    #[serde(default)]
    api: String,
    #[serde(default)]
    models: Vec<CatalogModel>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct ProviderCatalogFile {
    #[serde(default)]
    source: String,
    #[serde(default)]
    fetched_at: u64,
    #[serde(default)]
    providers: Vec<CatalogProvider>,
    #[serde(default)]
    live_models: HashMap<String, Vec<String>>,
}

#[derive(Clone, Debug)]
pub struct Config {
    providers: Vec<Provider>,
    initialized_providers: Vec<String>,
    provider: String,
    embedding_provider: String,
    embeddings: String,
    timeout_ms: u64,
    top_k: usize,
    context_chars: usize,
    auto_fix: bool,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct ModelUsage {
    #[serde(default)]
    requests: u64,
    #[serde(default)]
    prompt_tokens: u64,
    #[serde(default)]
    completion_tokens: u64,
    #[serde(default)]
    total_tokens: u64,
    #[serde(default)]
    reported_requests: u64,
    #[serde(default)]
    errors: u64,
    #[serde(default)]
    last_used: Option<u64>,
}

impl ModelUsage {
    fn add(&mut self, usage: &TokenUsage, error: bool) {
        self.requests += 1;
        self.prompt_tokens += usage.prompt_tokens;
        self.completion_tokens += usage.completion_tokens;
        self.total_tokens += usage.total_tokens;
        if usage.reported {
            self.reported_requests += 1;
        }
        if error {
            self.errors += 1;
        }
        self.last_used = Some(now_secs());
    }

    fn to_json(&self) -> Value {
        json!({
            "requests": self.requests,
            "prompt_tokens": self.prompt_tokens,
            "completion_tokens": self.completion_tokens,
            "total_tokens": self.total_tokens,
            "reported_requests": self.reported_requests,
            "errors": self.errors,
            "last_used": self.last_used,
        })
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct KeyUsage {
    #[serde(default)]
    requests: u64,
    #[serde(default)]
    prompt_tokens: u64,
    #[serde(default)]
    completion_tokens: u64,
    #[serde(default)]
    total_tokens: u64,
    #[serde(default)]
    reported_requests: u64,
    #[serde(default)]
    errors: u64,
    #[serde(default)]
    last_used: Option<u64>,
    #[serde(default)]
    models: HashMap<String, ModelUsage>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct ProviderUsage {
    #[serde(default)]
    requests: u64,
    #[serde(default)]
    prompt_tokens: u64,
    #[serde(default)]
    completion_tokens: u64,
    #[serde(default)]
    total_tokens: u64,
    #[serde(default)]
    reported_requests: u64,
    #[serde(default)]
    errors: u64,
    #[serde(default)]
    last_used: Option<u64>,
    #[serde(default)]
    keys: HashMap<String, KeyUsage>,
}

#[derive(Serialize, Deserialize, Default)]
struct UsageData {
    #[serde(default)]
    providers: HashMap<String, ProviderUsage>,
}

#[derive(Clone, Copy, Default)]
struct TokenUsage {
    prompt_tokens: u64,
    completion_tokens: u64,
    total_tokens: u64,
    reported: bool,
}

struct Completion {
    text: String,
    usage: TokenUsage,
    /// The provider, model and key that actually answered (set by `chat` after fallback).
    served: Option<Provider>,
}

#[derive(Clone)]
struct SourceSpec {
    key: &'static str,
    file: &'static str,
    label: &'static str,
    weight: f64,
    max_chunks: usize,
}

#[derive(Clone, Serialize, Deserialize)]
struct Chunk {
    id: String,
    label: String,
    path: String,
    weight: f64,
    line_start: usize,
    line_end: usize,
    text: String,
    embedding: Option<Vec<f32>>,
    #[serde(skip)]
    terms: HashMap<String, usize>,
    #[serde(skip)]
    term_count: usize,
}

#[derive(Clone)]
struct Passage {
    id: String,
    label: String,
    path: String,
    line_start: usize,
    line_end: usize,
    score: f64,
    text: String,
}

#[derive(Clone, Deserialize)]
pub struct HistoryItem {
    role: String,
    content: String,
}

fn default_auto_fix() -> bool {
    true
}

fn default_agentic() -> bool {
    true
}

/// Tool rounds per request: the agent reads, edits and verifies over several rounds, like a coding agent.
const MAX_TOOL_ROUNDS: usize = 6;

const AGENTIC_BRIEF: &str = "You have local IDE tools. Use them whenever the user asks to create, edit, replace, search, move, rename or delete project files, run a command, or live-code the editor. Return one JSON object with keys reply (string), suggested_code (string), symbols_used (array of strings) and tool_calls (array). Each tool call is {tool,args}. Supported tools: list_files {path}; read_file {path}; write_file {path,content}; replace_in_file {path,find,replace}; search_files {query}; move_file {from,to}; rename_file {from,to}; delete_file {path}; run_command {command}; live_code {path,content}. Paths are relative to the workspace root, which is the Lumex SDK repository; the IDE project is lumex_projects/lumex_ide. Work like a coding agent: list_files and read_file before you change code, make small targeted edits with replace_in_file, then verify. You get the results of each round as TOOL RESULTS and may request more tools; when the task is done return tool_calls as an empty array. Prefer live_code when the result should appear immediately in the code editor. Prefer live_code when the result should appear immediately in the code editor. Use run_command only for verification commands such as cargo check, cargo test, npm run build:web, node --check or git status. Never claim a tool ran unless it appears in a later tool result.";

#[derive(Clone, Deserialize)]
pub struct AgentRequest {
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub diagnostics: String,
    #[serde(default)]
    pub history: Vec<HistoryItem>,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub target: String,
    #[serde(default = "default_auto_fix")]
    pub auto_fix: bool,
    #[serde(default = "default_agentic")]
    pub agentic: bool,
}

#[derive(Clone, Deserialize)]
struct ToolCall {
    #[serde(default)]
    tool: String,
    #[serde(default)]
    args: Value,
}

#[derive(Clone, Deserialize)]
pub struct ProviderSelectRequest {
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub embedding_provider: String,
}

#[derive(Clone, Deserialize)]
pub struct ModelConfigRequest {
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub embedding_model: String,
}

#[derive(Clone, Deserialize)]
pub struct ModelBatchRequest {
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub models: Vec<String>,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub embedding_model: String,
}

#[derive(Clone, Deserialize)]
pub struct InitializeRequest {
    #[serde(default)]
    pub providers: Vec<String>,
    #[serde(default)]
    pub models: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub base_urls: HashMap<String, String>,
    #[serde(default)]
    pub embedding_models: HashMap<String, String>,
    #[serde(default)]
    pub default_provider: String,
}

#[derive(Clone, Deserialize)]
pub struct ApiKeyRequest {
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub api_key: String,
    /// false (default) adds the key to the provider's list; true replaces the whole list.
    #[serde(default)]
    pub replace: bool,
}

#[derive(Serialize, Deserialize)]
struct CachedEmbedding {
    id: String,
    embedding: Vec<f32>,
}

#[derive(Serialize, Deserialize)]
struct EmbeddingCache {
    version: u32,
    source_hash: String,
    embedding_provider: String,
    embedding_model: String,
    chunks: Vec<CachedEmbedding>,
}

pub struct AgentState {
    config: Config,
    catalog: ProviderCatalogFile,
    catalog_error: String,
    root: PathBuf,
    source_hash: String,
    cache_path: PathBuf,
    usage_path: PathBuf,
    usage: UsageData,
    chunks: Vec<Chunk>,
    df: HashMap<String, usize>,
    avgdl: f64,
}

#[derive(Debug)]
pub struct AgentError {
    status: StatusCode,
    message: String,
    code: &'static str,
    upstream_status: Option<u16>,
}

impl AgentError {
    fn new(status: StatusCode, message: impl Into<String>, code: &'static str) -> Self {
        Self {
            status,
            message: message.into(),
            code,
            upstream_status: None,
        }
    }

    fn with_upstream_status(
        status: StatusCode,
        message: impl Into<String>,
        code: &'static str,
        upstream: u16,
    ) -> Self {
        Self {
            status,
            message: message.into(),
            code,
            upstream_status: Some(upstream),
        }
    }

    fn is_retryable(&self) -> bool {
        matches!(
            self.upstream_status,
            Some(408 | 409 | 425 | 429) | Some(500..=599)
        )
    }
}

impl IntoResponse for AgentError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "success": false, "error": self.message, "code": self.code })),
        )
            .into_response()
    }
}

impl std::fmt::Display for AgentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for AgentError {}

impl From<reqwest::Error> for AgentError {
    fn from(error: reqwest::Error) -> Self {
        let status = if error.is_timeout() {
            StatusCode::GATEWAY_TIMEOUT
        } else {
            StatusCode::BAD_GATEWAY
        };
        Self::new(
            status,
            format!("AI provider request failed: {}", error),
            "AI_PROVIDER_ERROR",
        )
    }
}

fn sources() -> [SourceSpec; 8] {
    [
        SourceSpec {
            key: "guide-decisions",
            file: "Lumex_Programming_Guide/DECISIONS.md",
            label:
                "Canonical Lumex profile, legacy mapping, and compiler-core compatibility matrix",
            weight: 1.6,
            max_chunks: 32,
        },
        SourceSpec {
            key: "guide-syntax",
            file: "Lumex_Programming_Guide/13_section-10-normative-lumex-syntax-profile.md",
            label: "Normative indentation-only 4-space Lumex syntax profile",
            weight: 1.4,
            max_chunks: 20,
        },
        SourceSpec {
            key: "spec-v11",
            file: "Lumex_sdk_version_2.txt",
            label: "Lumex v11 master specification; historical legacy background only",
            weight: 0.7,
            max_chunks: 160,
        },
        SourceSpec {
            key: "rust-profile",
            file: "sdk-rust/README.md",
            label: "Rust SDK Edition 2.0 canonical profile and verified compiler subset",
            weight: 1.25,
            max_chunks: 32,
        },
        SourceSpec {
            key: "entry-example",
            file: "main.lumex",
            label: "Canonical indentation-only entry example",
            weight: 1.5,
            max_chunks: 6,
        },
        SourceSpec {
            key: "compiler-core",
            file: "sdk-rust/src/compiler.rs",
            label: "Rust compiler implementation",
            weight: 0.65,
            max_chunks: 80,
        },
        SourceSpec {
            key: "native-codegen",
            file: "sdk-rust/src/compiler/native_codegen.rs",
            label: "Rust native codegen implementation",
            weight: 0.4,
            max_chunks: 24,
        },
        SourceSpec {
            key: "ide-integration",
            file: "server.js",
            label: "IDE server, LSP and agent integration",
            weight: 0.45,
            max_chunks: 16,
        },
    ]
}

fn load_dotenv(root: &Path) -> HashMap<String, String> {
    let mut values = HashMap::new();
    let path = root.join(".env");
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let separator = match trimmed.find('=') {
                Some(index) => index,
                None => continue,
            };
            let key = trimmed[..separator].trim();
            if !key.starts_with("LUMEX_AI_") {
                continue;
            }
            let mut value = trimmed[separator + 1..].trim().to_string();
            if (value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\''))
            {
                value = value[1..value.len() - 1].to_string();
            }
            values.insert(key.to_string(), value);
        }
    }
    for (key, value) in std::env::vars() {
        if key.starts_with("LUMEX_AI_") {
            values.insert(key, value);
        }
    }
    values
}

fn read_var(dotenv: &HashMap<String, String>, key: &str, default: &str) -> String {
    let value = dotenv.get(key).cloned().unwrap_or_default();
    if value.is_empty() {
        default.to_string()
    } else {
        value
    }
}

fn read_first_var(dotenv: &HashMap<String, String>, keys: &[&str], default: &str) -> String {
    for key in keys {
        let value = read_var(dotenv, key, "");
        if !value.trim().is_empty() {
            return value.trim().to_string();
        }
    }
    default.to_string()
}

fn provider_env_key(id: &str) -> String {
    let normalized: String = id
        .trim()
        .to_uppercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect();
    if normalized.is_empty() {
        "UNKNOWN".to_string()
    } else {
        normalized
    }
}

fn provider_env_vars(id: &str) -> (String, String, String, String) {
    let key = provider_env_key(id);
    (
        format!("LUMEX_AI_{}_API_KEY", key),
        format!("LUMEX_AI_{}_MODEL", key),
        format!("LUMEX_AI_{}_BASE_URL", key),
        format!("LUMEX_AI_{}_EMBEDDING_MODEL", key),
    )
}

fn mask_key(value: &str) -> String {
    let count = value.chars().count();
    if count == 0 {
        return String::new();
    }
    if count <= 4 {
        return "••••".to_string();
    }
    let tail: String = value.chars().skip(count - 4).collect();
    format!("••••{}", tail)
}

fn write_env_updates(root: &Path, updates: &[(String, String)]) -> Result<(), AgentError> {
    for (_, value) in updates {
        if value.contains('\n') || value.contains('\r') {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                "Configuration values cannot contain line breaks.",
                "INVALID_CONFIG_VALUE",
            ));
        }
    }
    let path = root.join(".env");
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = existing.lines().map(|line| line.to_string()).collect();
    for (key, value) in updates {
        let prefix = format!("{}=", key);
        if let Some(line) = lines
            .iter_mut()
            .find(|line| line.trim_start().starts_with(&prefix))
        {
            *line = format!("{}={}", key, value);
        } else {
            lines.push(format!("{}={}", key, value));
        }
    }
    let payload = format!("{}\n", lines.join("\n"));
    let temporary = root.join(".env.tmp");
    fs::write(&temporary, payload).map_err(|error| {
        AgentError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            error.to_string(),
            "CONFIG_WRITE_ERROR",
        )
    })?;
    fs::rename(&temporary, &path).map_err(|error| {
        AgentError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            error.to_string(),
            "CONFIG_WRITE_ERROR",
        )
    })?;
    Ok(())
}

fn load_usage(path: &Path) -> UsageData {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<UsageData>(&text).ok())
        .unwrap_or_default()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

fn estimate_text_tokens(text: &str) -> u64 {
    ((text.chars().count() + 3) / 4).max(1) as u64
}

fn estimate_messages_tokens(messages: &[Value]) -> u64 {
    messages
        .iter()
        .map(|message| estimate_text_tokens(&message_text(message)))
        .sum()
}

fn clamp_usize(value: String, min: usize, max: usize) -> usize {
    value.parse::<usize>().unwrap_or(min).clamp(min, max)
}

fn clamp_u64(value: String, min: u64, max: u64) -> u64 {
    value.parse::<u64>().unwrap_or(min).clamp(min, max)
}

fn provider_fallback_models_var(id: &str) -> String {
    format!("LUMEX_AI_{}_FALLBACK_MODELS", provider_env_key(id))
}

fn parse_model_list(value: &str) -> Vec<String> {
    value
        .split(|character| character == ',' || character == '\n')
        .map(str::trim)
        .filter(|model| !model.is_empty())
        .map(str::to_string)
        .collect()
}

fn provider_kind_for(id: &str) -> ProviderKind {
    let normalized = id.to_lowercase();
    if normalized.contains("anthropic") || normalized.contains("claude") {
        ProviderKind::Anthropic
    } else if normalized.contains("gemini")
        || normalized.contains("google")
        || normalized.contains("vertex")
    {
        ProviderKind::Gemini
    } else {
        ProviderKind::OpenAICompatible
    }
}

fn known_base_url(id: &str) -> &'static str {
    match id.to_lowercase().as_str() {
        "openai" => "https://api.openai.com/v1",
        "gemini" | "google" | "google-vertex" => "https://generativelanguage.googleapis.com/v1beta",
        "xai" | "grok" => "https://api.x.ai/v1",
        "anthropic" | "claude" => "https://api.anthropic.com/v1",
        "alibaba" | "qwen" | "dashscope" => "https://dashscope.aliyuncs.com/compatible-mode/v1",
        "deepseek" => "https://api.deepseek.com/v1",
        "mistral" => "https://api.mistral.ai/v1",
        "groq" => "https://api.groq.com/openai/v1",
        "openrouter" => "https://openrouter.ai/api/v1",
        "opencode" => "https://opencode.ai/inference/openai/v1",
        "togetherai" | "together" => "https://api.together.xyz/v1",
        "cohere" => "https://api.cohere.com/v2",
        "perplexity" => "https://api.perplexity.ai",
        "fireworks" => "https://api.fireworks.ai/inference/v1",
        "cerebras" => "https://api.cerebras.ai/v1",
        "moonshotai" | "moonshot" => "https://api.moonshot.ai/v1",
        "minimax" => "https://api.minimax.chat/v1",
        "ollama" => "http://127.0.0.1:11434/v1",
        _ => "",
    }
}

fn model_use_cases(model_id: &str, model: &Value) -> Vec<String> {
    let mut cases = HashSet::new();
    let name = model
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(model_id)
        .to_lowercase();
    let id = model_id.to_lowercase();
    let modality_values = |field: &str| -> HashSet<String> {
        model
            .get("modalities")
            .and_then(Value::as_object)
            .and_then(|modalities| modalities.get(field))
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_lowercase)
                    .collect()
            })
            .unwrap_or_default()
    };
    let input = modality_values("input");
    let output = modality_values("output");
    let has = |needle: &str| input.contains(needle) || output.contains(needle);
    if has("image") || name.contains("vision") {
        cases.insert("image".to_string());
    }
    if has("video") {
        cases.insert("video".to_string());
    }
    if has("audio") || name.contains("tts") || name.contains("transcribe") {
        cases.insert("audio".to_string());
    }
    if has("pdf") || has("file") {
        cases.insert("document".to_string());
    }
    if model
        .get("reasoning")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || name.contains("reasoning")
        || id.contains("reasoning")
    {
        cases.insert("reasoning".to_string());
    }
    if model
        .get("tool_call")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || id.contains("code")
        || id.contains("coder")
        || name.contains("code")
    {
        cases.insert("coding".to_string());
    }
    if model
        .get("structured_output")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        cases.insert("structured".to_string());
    }
    if cases.is_empty() {
        cases.insert("text".to_string());
    }
    [
        "coding",
        "reasoning",
        "image",
        "video",
        "audio",
        "document",
        "structured",
        "text",
    ]
    .iter()
    .filter(|case| cases.contains(**case))
    .map(|case| case.to_string())
    .collect()
}

fn normalize_model_id(model_id: &str) -> String {
    model_id.trim().trim_start_matches("models/").to_lowercase()
}

fn parse_gemini_free_models(text: &str) -> HashSet<String> {
    let mut result = HashSet::new();
    for section in text.split("\n## ").skip(1) {
        let heading = section.lines().next().unwrap_or("");
        let id = heading.find("id=\"").and_then(|start| {
            let rest = &heading[start + 4..];
            rest.find('"').map(|end| rest[..end].to_string())
        });
        if let Some(id) = id {
            if section.contains("Free of charge") {
                result.insert(normalize_model_id(&id));
            }
        }
    }
    result
}

async fn fetch_provider_free_models(client: &Client) -> HashMap<String, HashSet<String>> {
    let mut policies = HashMap::new();
    if let Ok(response) = client.get(GEMINI_PRICING_URL).send().await {
        if response.status().is_success() {
            if let Ok(text) = response.text().await {
                policies.insert("gemini".to_string(), parse_gemini_free_models(&text));
            }
        }
    }
    policies
}

#[allow(dead_code)]
fn parse_provider_catalog(value: &Value, source: &str) -> ProviderCatalogFile {
    parse_provider_catalog_with_policy(value, source, &HashMap::new())
}

fn parse_provider_catalog_with_policy(
    value: &Value,
    source: &str,
    policy_free: &HashMap<String, HashSet<String>>,
) -> ProviderCatalogFile {
    let mut providers = Vec::new();
    if let Some(object) = value.as_object() {
        for (id, entry) in object {
            let mut models: Vec<CatalogModel> = entry
                .get("models")
                .and_then(Value::as_object)
                .map(|map| {
                    map.iter()
                        .map(|(model_id, model)| {
                            let name = model
                                .get("name")
                                .and_then(Value::as_str)
                                .unwrap_or(model_id)
                                .to_string();
                            let named_free = model_id.to_lowercase().contains("free")
                                || name.to_lowercase().contains("free");
                            let cost = model.get("cost").and_then(Value::as_object);
                            let zero_cost = cost
                                .map(|cost| {
                                    ["input", "output", "cache_read", "cache_write", "reasoning"]
                                        .iter()
                                        .all(|field| {
                                            cost.get(*field).and_then(Value::as_f64).unwrap_or(0.0)
                                                <= 0.0
                                        })
                                })
                                .unwrap_or(false);
                            let policy_marked_free = policy_free
                                .get(id)
                                .map(|ids| ids.contains(&normalize_model_id(model_id)))
                                .unwrap_or(false);
                            CatalogModel {
                                id: model_id.clone(),
                                name,
                                updated: model
                                    .get("last_updated")
                                    .or_else(|| model.get("release_date"))
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string(),
                                free: named_free || zero_cost || policy_marked_free,
                                use_cases: model_use_cases(model_id, model),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            models.sort_by(|left, right| {
                right
                    .updated
                    .cmp(&left.updated)
                    .then_with(|| left.id.cmp(&right.id))
            });
            models.truncate(60);
            providers.push(CatalogProvider {
                id: id.clone(),
                name: entry
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(id)
                    .to_string(),
                env: entry
                    .get("env")
                    .and_then(Value::as_array)
                    .map(|values| {
                        values
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default(),
                api: entry
                    .get("api")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim_end_matches('/')
                    .to_string(),
                models,
            });
        }
    }
    providers.sort_by(|left, right| left.id.cmp(&right.id));
    ProviderCatalogFile {
        source: source.to_string(),
        fetched_at: now_secs(),
        providers,
        live_models: HashMap::new(),
    }
}

fn load_catalog(root: &Path) -> ProviderCatalogFile {
    fs::read_to_string(root.join(PROVIDER_CATALOG_FILE))
        .ok()
        .and_then(|text| serde_json::from_str::<ProviderCatalogFile>(&text).ok())
        .unwrap_or_default()
}

fn save_catalog(root: &Path, catalog: &ProviderCatalogFile) -> Result<(), AgentError> {
    let text = serde_json::to_string_pretty(catalog).map_err(|error| {
        AgentError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            error.to_string(),
            "CATALOG_WRITE_ERROR",
        )
    })?;
    fs::write(root.join(PROVIDER_CATALOG_FILE), text).map_err(|error| {
        AgentError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            error.to_string(),
            "CATALOG_WRITE_ERROR",
        )
    })
}

async fn fetch_provider_catalog() -> Result<ProviderCatalogFile, AgentError> {
    let client = Client::builder().timeout(Duration::from_secs(20)).build()?;
    let response = client.get(PROVIDER_CATALOG_URL).send().await?;
    if !response.status().is_success() {
        return Err(AgentError::new(
            StatusCode::BAD_GATEWAY,
            format!("Provider catalog request failed ({}).", response.status()),
            "CATALOG_FETCH_ERROR",
        ));
    }
    let value: Value = response.json().await?;
    let policy_free = fetch_provider_free_models(&client).await;
    Ok(parse_provider_catalog_with_policy(
        &value,
        PROVIDER_CATALOG_URL,
        &policy_free,
    ))
}

fn env_values(dotenv: &HashMap<String, String>, keys: &[&str]) -> Vec<String> {
    let mut values = Vec::new();
    for key in keys {
        let value = read_var(dotenv, key, "");
        if !value.trim().is_empty() && !values.contains(&value) {
            values.push(value);
        }
    }
    values
}

/// Every API key configured for a provider: the single-key variable, a comma-separated list in
/// LUMEX_AI_<ID>_API_KEYS, numbered LUMEX_AI_<ID>_API_KEY_2..8, and any extra catalog variables.
/// Duplicates are dropped and the order is kept, so the first key is used first.
fn api_key_values(dotenv: &HashMap<String, String>, id: &str, extra: &[&str]) -> Vec<String> {
    let key = provider_env_key(id);
    let mut names = vec![
        format!("LUMEX_AI_{}_API_KEY", key),
        format!("LUMEX_AI_{}_API_KEYS", key),
    ];
    for index in 2..=8 {
        names.push(format!("LUMEX_AI_{}_API_KEY_{}", key, index));
    }
    let mut keys: Vec<String> = Vec::new();
    for name in names.iter().map(String::as_str).chain(extra.iter().copied()) {
        for part in read_var(dotenv, name, "").split(',') {
            let value = part.trim().to_string();
            if !value.is_empty() && !keys.contains(&value) {
                keys.push(value);
            }
        }
    }
    keys
}

fn has_env_value(dotenv: &HashMap<String, String>, keys: &[&str]) -> bool {
    !env_values(dotenv, keys).is_empty()
}

fn model_use_cases_map(
    catalog: &ProviderCatalogFile,
    provider_id: &str,
) -> HashMap<String, Vec<String>> {
    catalog
        .providers
        .iter()
        .find(|entry| entry.id == provider_id)
        .map(|entry| {
            entry
                .models
                .iter()
                .map(|model| (model.id.clone(), model.use_cases.clone()))
                .collect()
        })
        .unwrap_or_default()
}

fn free_model_ids(catalog: &ProviderCatalogFile, provider_id: &str) -> Vec<String> {
    let mut result = Vec::new();
    if let Some(entry) = catalog
        .providers
        .iter()
        .find(|entry| entry.id == provider_id)
    {
        for model in entry.models.iter().filter(|model| model.free) {
            if !result.contains(&model.id) {
                result.push(model.id.clone());
            }
        }
    }
    if let Some(models) = catalog.live_models.get(provider_id) {
        for model in models.iter().filter(|model| {
            if model.to_lowercase().contains("free") {
                return true;
            }
            catalog
                .providers
                .iter()
                .find(|entry| entry.id == provider_id)
                .and_then(|entry| {
                    entry.models.iter().find(|catalog_model| {
                        normalize_model_id(&catalog_model.id) == normalize_model_id(model)
                    })
                })
                .map(|catalog_model| catalog_model.free)
                .unwrap_or(false)
        }) {
            if !result.contains(model) {
                result.push(model.clone());
            }
        }
    }
    result
}

fn preferred_model_ids(provider_id: &str) -> Vec<String> {
    preferred_models(provider_id)
        .iter()
        .map(|model| model.to_string())
        .collect()
}

fn preferred_models(provider_id: &str) -> &'static [&'static str] {
    match provider_id {
        "gemini" => &["gemini-2.5-flash-lite", "gemini-2.5-flash"],
        "openai" => &["gpt-4o-mini", "gpt-4.1-mini", "gpt-4o"],
        "xai" => &["grok-3-mini", "grok-3", "grok-2-latest"],
        "anthropic" => &["claude-3-5-haiku-20241022", "claude-3-5-sonnet-20241022"],
        "alibaba" => &["qwen-plus", "qwen-turbo", "qwen-max"],
        "deepseek" => &["deepseek-chat", "deepseek-coder"],
        "openrouter" => &[
            "openai/gpt-4o-mini",
            "google/gemini-2.5-flash",
            "deepseek/deepseek-chat",
        ],
        "opencode" => &[
            "gpt-4o-mini",
            "gemini-2.5-flash",
            "claude-sonnet-4-20250514",
        ],
        _ => &[],
    }
}

fn combine_models(live: &[String], catalog: &[String], fallback: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    for model in live.iter().chain(catalog.iter()).chain(fallback.iter()) {
        if !model.trim().is_empty() && !result.contains(model) {
            result.push(model.clone());
            if result.len() >= 120 {
                break;
            }
        }
    }
    result
}

fn choose_initial_model(
    live: &[String],
    catalog: &[String],
    fallback: &[String],
) -> Option<String> {
    for model in catalog {
        if live.is_empty() || live.contains(model) {
            return Some(model.clone());
        }
    }
    for model in live {
        return Some(model.clone());
    }
    fallback.first().map(|model| model.to_string())
}

fn explicit_model_vars(id: &str) -> Vec<String> {
    let mut vars = vec![provider_env_vars(id).1];
    if id == "openai" {
        vars.push("LUMEX_AI_MODEL".to_string());
    }
    if id == "xai" {
        vars.push("LUMEX_AI_GROK_MODEL".to_string());
    }
    if id == "anthropic" {
        vars.push("LUMEX_AI_CLAUDE_MODEL".to_string());
    }
    if id == "alibaba" {
        vars.push("LUMEX_AI_QWEN_MODEL".to_string());
    }
    vars
}

fn parse_live_models(kind: ProviderKind, text: &str) -> Vec<String> {
    let value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let entries = match kind {
        ProviderKind::Gemini => value.get("models").and_then(Value::as_array),
        _ => value.get("data").and_then(Value::as_array),
    };
    let mut models = Vec::new();
    for entry in entries.into_iter().flatten() {
        if entry
            .get("status")
            .and_then(Value::as_str)
            .map(|status| status.eq_ignore_ascii_case("DEPRECATED"))
            .unwrap_or(false)
        {
            continue;
        }
        let model = match kind {
            ProviderKind::Gemini => entry
                .get("name")
                .and_then(Value::as_str)
                .and_then(|name| name.strip_prefix("models/"))
                .unwrap_or(""),
            _ => entry.get("id").and_then(Value::as_str).unwrap_or(""),
        };
        if model.trim().is_empty() || models.iter().any(|existing| existing == model) {
            continue;
        }
        if kind == ProviderKind::Gemini {
            let methods = entry
                .get("supportedGenerationMethods")
                .and_then(Value::as_array);
            if let Some(methods) = methods {
                if !methods
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|method| method == "generateContent")
                {
                    continue;
                }
            }
        }
        models.push(model.to_string());
    }
    models.sort();
    models.truncate(60);
    models
}

async fn fetch_live_models(
    provider: &Provider,
    timeout_ms: u64,
) -> Result<Vec<String>, AgentError> {
    if provider.base_url.is_empty() || provider.api_key.is_empty() {
        return Err(AgentError::new(
            StatusCode::BAD_REQUEST,
            "Provider needs a base URL and API key to list models.",
            "MODEL_LIST_UNAVAILABLE",
        ));
    }
    let timeout = Duration::from_millis(timeout_ms.min(20000));
    let request_client = Client::builder().timeout(timeout).build()?;
    let (url, headers): (String, Vec<(&'static str, String)>) = match provider.kind {
        ProviderKind::Gemini => (
            format!("{}/models", provider.base_url.trim_end_matches('/')),
            vec![("x-goog-api-key", provider.api_key.clone())],
        ),
        ProviderKind::Anthropic => (
            format!("{}/models", provider.base_url.trim_end_matches('/')),
            vec![
                ("x-api-key", provider.api_key.clone()),
                ("anthropic-version", "2023-06-01".to_string()),
            ],
        ),
        ProviderKind::OpenAICompatible => (
            format!("{}/models", provider.base_url.trim_end_matches('/')),
            vec![("Authorization", format!("Bearer {}", provider.api_key))],
        ),
    };
    let mut request = request_client.get(url);
    for (name, value) in headers {
        request = request.header(name, value);
    }
    let response = request.send().await?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(AgentError::with_upstream_status(
            StatusCode::BAD_GATEWAY,
            format!("Model list request returned status {}.", status.as_u16()),
            "MODEL_LIST_ERROR",
            status.as_u16(),
        ));
    }
    Ok(parse_live_models(provider.kind, &text))
}

async fn refresh_live_models(
    catalog: &mut ProviderCatalogFile,
    providers: &[Provider],
    timeout_ms: u64,
) -> Vec<String> {
    let mut errors = Vec::new();
    for provider in providers
        .iter()
        .filter(|provider| !provider.api_key.is_empty() && !provider.base_url.is_empty())
    {
        match fetch_live_models(provider, timeout_ms).await {
            Ok(models) if !models.is_empty() => {
                catalog.live_models.insert(provider.id.clone(), models);
            }
            Ok(_) => errors.push(format!("{}: no models returned", provider.id)),
            Err(error) => errors.push(format!("{}: {}", provider.id, error.message)),
        }
    }
    errors
}

fn make_provider(
    dotenv: &HashMap<String, String>,
    id: &str,
    label: &str,
    kind: ProviderKind,
    key_vars: &[&str],
    base_vars: &[&str],
    default_base: &str,
    model_vars: &[&str],
    default_model: &str,
    embed_vars: &[&str],
    default_embed: &str,
) -> Provider {
    let api_keys = api_key_values(dotenv, id, key_vars);
    Provider {
        id: id.to_string(),
        label: label.to_string(),
        kind,
        api_key: api_keys.first().cloned().unwrap_or_default(),
        api_keys,
        base_url: read_first_var(dotenv, base_vars, default_base)
            .trim_end_matches('/')
            .to_string(),
        model: read_first_var(dotenv, model_vars, default_model),
        embedding_model: read_first_var(dotenv, embed_vars, default_embed),
        models: Vec::new(),
        fallback_models: parse_model_list(&read_var(dotenv, &provider_fallback_models_var(id), "")),
    }
}

fn config_from(dotenv: &HashMap<String, String>, catalog: &ProviderCatalogFile) -> Config {
    let mut providers = vec![
        make_provider(
            dotenv,
            "openai",
            "OpenAI",
            ProviderKind::OpenAICompatible,
            &["LUMEX_AI_OPENAI_API_KEY", "LUMEX_AI_API_KEY"],
            &["LUMEX_AI_OPENAI_BASE_URL", "LUMEX_AI_BASE_URL"],
            "https://api.openai.com/v1",
            &["LUMEX_AI_OPENAI_MODEL", "LUMEX_AI_MODEL"],
            "gpt-4o-mini",
            &[
                "LUMEX_AI_OPENAI_EMBEDDING_MODEL",
                "LUMEX_AI_EMBEDDING_MODEL",
            ],
            "text-embedding-3-small",
        ),
        make_provider(
            dotenv,
            "gemini",
            "Google Gemini",
            ProviderKind::Gemini,
            &["LUMEX_AI_GEMINI_API_KEY", "LUMEX_AI_GOOGLE_API_KEY"],
            &["LUMEX_AI_GEMINI_BASE_URL"],
            "https://generativelanguage.googleapis.com/v1beta",
            &["LUMEX_AI_GEMINI_MODEL"],
            "gemini-2.5-flash",
            &["LUMEX_AI_GEMINI_EMBEDDING_MODEL"],
            "text-embedding-004",
        ),
        make_provider(
            dotenv,
            "xai",
            "xAI Grok",
            ProviderKind::OpenAICompatible,
            &["LUMEX_AI_XAI_API_KEY", "LUMEX_AI_GROK_API_KEY"],
            &["LUMEX_AI_XAI_BASE_URL", "LUMEX_AI_GROK_BASE_URL"],
            "https://api.x.ai/v1",
            &["LUMEX_AI_XAI_MODEL", "LUMEX_AI_GROK_MODEL"],
            "grok-3-mini",
            &["LUMEX_AI_XAI_EMBEDDING_MODEL"],
            "",
        ),
        make_provider(
            dotenv,
            "anthropic",
            "Anthropic Claude",
            ProviderKind::Anthropic,
            &["LUMEX_AI_ANTHROPIC_API_KEY", "LUMEX_AI_CLAUDE_API_KEY"],
            &["LUMEX_AI_ANTHROPIC_BASE_URL"],
            "https://api.anthropic.com/v1",
            &["LUMEX_AI_ANTHROPIC_MODEL", "LUMEX_AI_CLAUDE_MODEL"],
            "claude-3-5-sonnet-latest",
            &[],
            "",
        ),
        make_provider(
            dotenv,
            "alibaba",
            "Alibaba Qwen",
            ProviderKind::OpenAICompatible,
            &[
                "LUMEX_AI_ALIBABA_API_KEY",
                "LUMEX_AI_DASHSCOPE_API_KEY",
                "LUMEX_AI_QWEN_API_KEY",
            ],
            &["LUMEX_AI_ALIBABA_BASE_URL", "LUMEX_AI_DASHSCOPE_BASE_URL"],
            "https://dashscope.aliyuncs.com/compatible-mode/v1",
            &["LUMEX_AI_ALIBABA_MODEL", "LUMEX_AI_QWEN_MODEL"],
            "qwen-plus",
            &["LUMEX_AI_ALIBABA_EMBEDDING_MODEL"],
            "text-embedding-v3",
        ),
        make_provider(
            dotenv,
            "deepseek",
            "DeepSeek",
            ProviderKind::OpenAICompatible,
            &["LUMEX_AI_DEEPSEEK_API_KEY"],
            &["LUMEX_AI_DEEPSEEK_BASE_URL"],
            "https://api.deepseek.com/v1",
            &["LUMEX_AI_DEEPSEEK_MODEL"],
            "deepseek-chat",
            &["LUMEX_AI_DEEPSEEK_EMBEDDING_MODEL"],
            "",
        ),
        make_provider(
            dotenv,
            "openrouter",
            "OpenRouter",
            ProviderKind::OpenAICompatible,
            &["LUMEX_AI_OPENROUTER_API_KEY"],
            &["LUMEX_AI_OPENROUTER_BASE_URL"],
            "https://openrouter.ai/api/v1",
            &["LUMEX_AI_OPENROUTER_MODEL"],
            "openai/gpt-4o-mini",
            &[],
            "",
        ),
        make_provider(
            dotenv,
            "opencode",
            "OpenCode",
            ProviderKind::OpenAICompatible,
            &["LUMEX_AI_OPENCODE_API_KEY"],
            &["LUMEX_AI_OPENCODE_BASE_URL"],
            "https://opencode.ai/inference/openai/v1",
            &["LUMEX_AI_OPENCODE_MODEL"],
            "gpt-4o-mini",
            &[],
            "",
        ),
    ];
    let mut existing: HashSet<String> = providers
        .iter()
        .map(|provider| provider.id.clone())
        .collect();
    for entry in &catalog.providers {
        if entry.id.trim().is_empty() || existing.contains(&entry.id) {
            continue;
        }
        let (key_var, model_var, base_var, embed_var) = provider_env_vars(&entry.id);
        let mut key_vars: Vec<&str> = vec![key_var.as_str()];
        key_vars.extend(entry.env.iter().map(String::as_str));
        let catalog_models: Vec<String> =
            entry.models.iter().map(|model| model.id.clone()).collect();
        let live_models = catalog
            .live_models
            .get(&entry.id)
            .cloned()
            .unwrap_or_default();
        let fallback = preferred_model_ids(&entry.id);
        let default_model =
            choose_initial_model(&live_models, &catalog_models, &fallback).unwrap_or_default();
        let default_base = if entry.api.is_empty() {
            known_base_url(&entry.id)
        } else {
            entry.api.as_str()
        };
        let api_keys = api_key_values(dotenv, &entry.id, &key_vars);
        providers.push(Provider {
            id: entry.id.clone(),
            label: entry.name.clone(),
            kind: provider_kind_for(&entry.id),
            api_key: api_keys.first().cloned().unwrap_or_default(),
            api_keys,
            base_url: read_first_var(dotenv, &[base_var.as_str()], default_base)
                .trim_end_matches('/')
                .to_string(),
            model: if has_env_value(dotenv, &[model_var.as_str()]) {
                read_var(dotenv, &model_var, &default_model)
            } else {
                default_model
            },
            embedding_model: read_var(dotenv, &embed_var, ""),
            models: combine_models(&live_models, &catalog_models, &fallback),
            fallback_models: parse_model_list(&read_var(
                dotenv,
                &provider_fallback_models_var(&entry.id),
                "",
            )),
        });
        existing.insert(entry.id.clone());
    }
    for provider in &mut providers {
        let catalog_models = catalog
            .providers
            .iter()
            .find(|entry| entry.id == provider.id)
            .map(|entry| {
                entry
                    .models
                    .iter()
                    .map(|model| model.id.clone())
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();
        let live_models = catalog
            .live_models
            .get(&provider.id)
            .cloned()
            .unwrap_or_default();
        let fallback = preferred_model_ids(&provider.id);
        provider.models = combine_models(&live_models, &catalog_models, &fallback);
        let configured_fallbacks = parse_model_list(&read_var(
            dotenv,
            &provider_fallback_models_var(&provider.id),
            "",
        ));
        if !configured_fallbacks.is_empty() {
            provider.fallback_models = configured_fallbacks;
        }
        if !has_env_value(
            dotenv,
            &explicit_model_vars(&provider.id)
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>(),
        ) {
            if let Some(model) = choose_initial_model(&live_models, &catalog_models, &fallback) {
                provider.model = model;
            }
        }
    }
    let initialized_providers =
        parse_model_list(&read_var(dotenv, "LUMEX_AI_INITIALIZED_PROVIDERS", ""))
            .into_iter()
            .filter(|id| {
                providers
                    .iter()
                    .any(|provider| provider.id == *id && !provider.api_key.is_empty())
            })
            .collect::<Vec<String>>();
    let default_provider = read_var(dotenv, "LUMEX_AI_PROVIDER", "openai")
        .trim()
        .to_lowercase();
    let provider = initialized_providers
        .iter()
        .find(|id| id.as_str() == default_provider)
        .cloned()
        .or_else(|| initialized_providers.first().cloned())
        .unwrap_or(default_provider);
    let explicit_embedding = read_var(dotenv, "LUMEX_AI_EMBEDDING_PROVIDER", "")
        .trim()
        .to_lowercase();
    let embedding_provider = if explicit_embedding.is_empty() {
        let openai_ready = providers
            .iter()
            .any(|item| item.id == "openai" && !item.api_key.is_empty());
        if openai_ready {
            "openai".to_string()
        } else {
            provider.clone()
        }
    } else {
        explicit_embedding
    };
    let auto_fix = !matches!(
        read_var(dotenv, "LUMEX_AI_AUTO_FIX", "1")
            .to_lowercase()
            .as_str(),
        "0" | "false" | "off" | "no"
    );
    Config {
        providers,
        initialized_providers,
        provider,
        embedding_provider,
        embeddings: read_var(dotenv, "LUMEX_AI_EMBEDDINGS", "auto").to_lowercase(),
        timeout_ms: clamp_u64(
            read_var(dotenv, "LUMEX_AI_TIMEOUT_MS", "30000"),
            5000,
            180000,
        ),
        top_k: clamp_usize(read_var(dotenv, "LUMEX_AI_TOP_K", "6"), 1, 12),
        context_chars: clamp_usize(
            read_var(dotenv, "LUMEX_AI_CONTEXT_CHARS", "12000"),
            2000,
            30000,
        ),
        auto_fix,
    }
}

impl Config {
    fn resolve_provider(&self, requested: &str) -> Result<Provider, AgentError> {
        let id = if requested.trim().is_empty() {
            self.provider.clone()
        } else {
            requested.trim().to_lowercase()
        };
        let provider = self
            .providers
            .iter()
            .find(|item| item.id == id)
            .cloned()
            .ok_or_else(|| {
                let known = self
                    .providers
                    .iter()
                    .map(|item| item.id.as_str())
                    .collect::<Vec<&str>>()
                    .join(", ");
                AgentError::new(
                    StatusCode::BAD_REQUEST,
                    format!("Unknown AI provider '{}'. Available: {}.", id, known),
                    "UNKNOWN_PROVIDER",
                )
            })?;
        if provider.api_key.is_empty() {
            return Err(AgentError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                format!(
                    "{} is not configured. Set an API key in .env before selecting it.",
                    provider.label
                ),
                "PROVIDER_NOT_CONFIGURED",
            ));
        }
        Ok(provider)
    }

    fn embedding_config(&self) -> Option<Provider> {
        let provider = self
            .providers
            .iter()
            .find(|item| item.id == self.embedding_provider)?
            .clone();
        if provider.api_key.is_empty()
            || provider.embedding_model.is_empty()
            || provider.kind == ProviderKind::Anthropic
        {
            return None;
        }
        Some(provider)
    }

    fn selected_label(&self) -> String {
        self.providers
            .iter()
            .find(|item| item.id == self.provider)
            .map(|item| item.label.clone())
            .unwrap_or_else(|| self.provider.clone())
    }

    fn selected_model(&self) -> String {
        self.providers
            .iter()
            .find(|item| item.id == self.provider)
            .map(|item| item.model.clone())
            .unwrap_or_default()
    }

    fn embedding_model(&self) -> String {
        self.embedding_config()
            .map(|provider| provider.embedding_model)
            .unwrap_or_default()
    }
}

fn resolve_root() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(value) = std::env::var("LUMEX_SDK_ROOT") {
        candidates.push(PathBuf::from(value));
    }
    if let Ok(value) = std::env::current_dir() {
        candidates.push(value);
    }
    candidates.push(PathBuf::from(".."));
    candidates.push(PathBuf::from("../.."));
    for candidate in candidates {
        if candidate.join("Lumex_sdk_version_2.txt").exists() {
            return candidate;
        }
    }
    PathBuf::from(".")
}

fn sha256_hex(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn is_stop_word(token: &str) -> bool {
    matches!(
        token,
        "the"
            | "and"
            | "for"
            | "with"
            | "that"
            | "this"
            | "from"
            | "are"
            | "was"
            | "were"
            | "will"
            | "your"
            | "you"
            | "our"
            | "how"
            | "what"
            | "when"
            | "where"
            | "why"
            | "can"
            | "should"
            | "would"
            | "could"
            | "into"
            | "about"
            | "have"
            | "has"
            | "had"
            | "but"
            | "not"
            | "any"
            | "all"
            | "use"
            | "using"
            | "write"
            | "make"
            | "build"
            | "create"
            | "code"
            | "example"
            | "lumex"
            | "sdk"
            | "language"
            | "function"
            | "functions"
            | "type"
            | "types"
            | "please"
            | "give"
            | "need"
            | "want"
            | "একটি"
            | "কিভাবে"
            | "কোড"
            | "লুমেক্স"
            | "ফাংশন"
            | "এবং"
            | "এক"
            | "সহ"
    )
}

fn flush_token(current: &mut String, tokens: &mut Vec<String>) {
    if current.is_empty() {
        return;
    }
    tokens.push(current.clone());
    current.clear();
}

fn tokenize(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut tokens = Vec::new();
    let mut current = String::new();
    for character in lower.chars() {
        if character.is_alphanumeric() || character == '_' {
            current.push(character);
            if current.chars().count() >= 64 {
                flush_token(&mut current, &mut tokens);
            }
        } else {
            flush_token(&mut current, &mut tokens);
        }
    }
    flush_token(&mut current, &mut tokens);

    let mut result = Vec::new();
    for token in tokens {
        if token.chars().count() < 2 || is_stop_word(&token) {
            continue;
        }
        result.push(token.clone());
        if token.starts_with("lx_") && token.len() > 3 {
            result.push(token[3..].to_string());
        }
        if result.len() >= 5000 {
            break;
        }
    }
    result
}

fn make_chunk(
    buffer: &[String],
    start: usize,
    end: usize,
    spec: &SourceSpec,
    index: usize,
) -> Option<Chunk> {
    let text = buffer.join("\n").trim().to_string();
    if text.chars().count() <= 20 {
        return None;
    }
    Some(Chunk {
        id: format!("{}:{}", spec.key, index + 1),
        label: spec.label.to_string(),
        path: spec.file.to_string(),
        weight: spec.weight,
        line_start: start,
        line_end: end,
        text,
        embedding: None,
        terms: HashMap::new(),
        term_count: 0,
    })
}

fn chunk_source(text: &str, spec: &SourceSpec) -> Vec<Chunk> {
    let normalized = text.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut pieces = Vec::new();
    let mut buffer: Vec<String> = Vec::new();
    let mut start_line = 1usize;
    let mut size = 0usize;

    for (index, line) in lines.iter().enumerate() {
        let line_size = line.chars().count() + 1;
        if !buffer.is_empty() && size + line_size > MAX_CHUNK_CHARS {
            if let Some(piece) = make_chunk(&buffer, start_line, index, spec, pieces.len()) {
                pieces.push(piece);
            }
            let overlap_start = buffer.len().saturating_sub(3);
            let overlap = buffer[overlap_start..].to_vec();
            start_line = index.saturating_sub(overlap.len()) + 1;
            size = overlap.iter().map(|item| item.chars().count() + 1).sum();
            buffer = overlap;
        }
        buffer.push((*line).to_string());
        size += line_size;
    }
    if let Some(piece) = make_chunk(&buffer, start_line, lines.len(), spec, pieces.len()) {
        pieces.push(piece);
    }
    pieces.truncate(spec.max_chunks);
    pieces
}

impl AgentState {
    pub fn new() -> Result<Self, AgentError> {
        let root = resolve_root();
        let dotenv = load_dotenv(&root);
        let catalog = load_catalog(&root);
        let config = config_from(&dotenv, &catalog);
        let mut chunks = Vec::new();
        let mut fingerprints = Vec::new();

        for spec in sources() {
            let path = root.join(spec.file);
            if let Ok(text) = fs::read_to_string(&path) {
                fingerprints.push(format!("{}:{}", spec.file, sha256_hex(&text)));
                chunks.extend(chunk_source(&text, &spec));
            }
        }
        if chunks.is_empty() {
            return Err(AgentError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "No Lumex SDK documents were available for indexing.",
                "INDEX_EMPTY",
            ));
        }

        let source_hash = sha256_hex(&fingerprints.join("|"));
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut total_terms = 0usize;
        for chunk in chunks.iter_mut() {
            let mut terms = HashMap::new();
            for token in tokenize(&format!("{} {}", chunk.label, chunk.text)) {
                *terms.entry(token).or_insert(0) += 1;
            }
            for token in terms.keys() {
                *df.entry(token.clone()).or_insert(0) += 1;
            }
            chunk.term_count = terms.values().sum();
            total_terms += chunk.term_count;
            chunk.terms = terms;
        }
        let avgdl = total_terms as f64 / chunks.len().max(1) as f64;
        let cache_path = root.join(".lumex-agent-index.json");
        let usage_path = root.join(".lumex-agent-usage.json");
        let usage = load_usage(&usage_path);

        let mut state = Self {
            config,
            catalog,
            catalog_error: String::new(),
            root,
            source_hash,
            cache_path,
            usage_path,
            usage,
            chunks,
            df,
            avgdl,
        };
        state.load_cache();
        Ok(state)
    }

    fn load_cache(&mut self) {
        if self.config.embeddings == "off" {
            return;
        }
        let text = match fs::read_to_string(&self.cache_path) {
            Ok(text) => text,
            Err(_) => return,
        };
        let cache: EmbeddingCache = match serde_json::from_str(&text) {
            Ok(cache) => cache,
            Err(_) => return,
        };
        if cache.version != INDEX_VERSION
            || cache.source_hash != self.source_hash
            || cache.embedding_provider != self.config.embedding_provider
            || cache.embedding_model != self.config.embedding_model()
        {
            return;
        }
        let by_id: HashMap<String, Vec<f32>> = cache
            .chunks
            .into_iter()
            .map(|item| (item.id, item.embedding))
            .collect();
        for chunk in self.chunks.iter_mut() {
            if let Some(embedding) = by_id.get(&chunk.id) {
                chunk.embedding = Some(embedding.clone());
            }
        }
    }

    fn save_cache(&self) -> Result<(), AgentError> {
        let cache = EmbeddingCache {
            version: INDEX_VERSION,
            source_hash: self.source_hash.clone(),
            embedding_provider: self.config.embedding_provider.clone(),
            embedding_model: self.config.embedding_model(),
            chunks: self
                .chunks
                .iter()
                .filter_map(|chunk| {
                    chunk.embedding.as_ref().map(|embedding| CachedEmbedding {
                        id: chunk.id.clone(),
                        embedding: embedding.clone(),
                    })
                })
                .collect(),
        };
        let payload = serde_json::to_string(&cache).map_err(|error| {
            AgentError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                error.to_string(),
                "CACHE_WRITE_ERROR",
            )
        })?;
        let temporary = self.cache_path.with_extension("tmp");
        fs::write(&temporary, payload).map_err(|error| {
            AgentError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                error.to_string(),
                "CACHE_WRITE_ERROR",
            )
        })?;
        fs::rename(&temporary, &self.cache_path).map_err(|error| {
            AgentError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                error.to_string(),
                "CACHE_WRITE_ERROR",
            )
        })?;
        Ok(())
    }

    fn persist_usage(&self) {
        if let Ok(payload) = serde_json::to_string(&self.usage) {
            let temporary = self.usage_path.with_extension("tmp");
            if fs::write(&temporary, payload).is_ok() {
                let _ = fs::rename(&temporary, &self.usage_path);
            }
        }
    }

    fn record_usage(&mut self, provider_id: &str, key: &str, model: &str, usage: TokenUsage) {
        let entry = self
            .usage
            .providers
            .entry(provider_id.to_string())
            .or_default();
        {
            let key_usage = entry.keys.entry(key.to_string()).or_default();
            key_usage
                .models
                .entry(model.to_string())
                .or_default()
                .add(&usage, false);
            key_usage.requests += 1;
            key_usage.prompt_tokens += usage.prompt_tokens;
            key_usage.completion_tokens += usage.completion_tokens;
            key_usage.total_tokens += usage.total_tokens;
            if usage.reported {
                key_usage.reported_requests += 1;
            }
            key_usage.last_used = Some(now_secs());
        }
        entry.requests += 1;
        entry.prompt_tokens += usage.prompt_tokens;
        entry.completion_tokens += usage.completion_tokens;
        entry.total_tokens += usage.total_tokens;
        if usage.reported {
            entry.reported_requests += 1;
        }
        entry.last_used = Some(now_secs());
        self.persist_usage();
    }

    fn record_error(&mut self, provider_id: &str, key: &str, model: &str) {
        let usage = TokenUsage::default();
        let entry = self
            .usage
            .providers
            .entry(provider_id.to_string())
            .or_default();
        {
            let key_usage = entry.keys.entry(key.to_string()).or_default();
            key_usage
                .models
                .entry(model.to_string())
                .or_default()
                .add(&usage, true);
            key_usage.requests += 1;
            key_usage.errors += 1;
            key_usage.last_used = Some(now_secs());
        }
        entry.requests += 1;
        entry.errors += 1;
        entry.last_used = Some(now_secs());
        self.persist_usage();
    }

    fn usage_status(&self) -> Value {
        let mut requests = 0u64;
        let mut prompt_tokens = 0u64;
        let mut completion_tokens = 0u64;
        let mut total_tokens = 0u64;
        let mut errors = 0u64;
        let providers = self
            .config
            .providers
            .iter()
            .filter(|provider| self.config.initialized_providers.contains(&provider.id))
            .map(|provider| {
                let usage = self
                    .usage
                    .providers
                    .get(&provider.id)
                    .cloned()
                    .unwrap_or_default();
                requests += usage.requests;
                prompt_tokens += usage.prompt_tokens;
                completion_tokens += usage.completion_tokens;
                total_tokens += usage.total_tokens;
                errors += usage.errors;
                let keys = usage
                    .keys
                    .iter()
                    .map(|(key, key_usage)| {
                        let models = key_usage
                            .models
                            .iter()
                            .map(|(model, model_usage)| {
                                let mut item = model_usage.to_json();
                                if let Some(object) = item.as_object_mut() {
                                    object.insert("name".to_string(), json!(model));
                                }
                                item
                            })
                            .collect::<Vec<Value>>();
                        json!({
                            "key": key,
                            "requests": key_usage.requests,
                            "prompt_tokens": key_usage.prompt_tokens,
                            "completion_tokens": key_usage.completion_tokens,
                            "total_tokens": key_usage.total_tokens,
                            "reported_requests": key_usage.reported_requests,
                            "errors": key_usage.errors,
                            "last_used": key_usage.last_used,
                            "models": models
                        })
                    })
                    .collect::<Vec<Value>>();
                json!({
                    "id": provider.id,
                    "label": provider.label,
                    "configured": !provider.api_key.is_empty(),
                    "requests": usage.requests,
                    "prompt_tokens": usage.prompt_tokens,
                    "completion_tokens": usage.completion_tokens,
                    "total_tokens": usage.total_tokens,
                    "reported_requests": usage.reported_requests,
                    "errors": usage.errors,
                    "last_used": usage.last_used,
                    "model": provider.model,
                    "keys": keys
                })
            })
            .collect::<Vec<Value>>();
        json!({
            "requests": requests,
            "prompt_tokens": prompt_tokens,
            "completion_tokens": completion_tokens,
            "total_tokens": total_tokens,
            "errors": errors,
            "estimated": true,
            "providers": providers
        })
    }

    fn reload_config(&mut self) -> Result<(), AgentError> {
        let fresh = AgentState::new()?;
        *self = fresh;
        Ok(())
    }

    fn select_provider(&mut self, payload: &ProviderSelectRequest) -> Result<Value, AgentError> {
        let id = payload.provider.trim().to_lowercase();
        if !self
            .config
            .providers
            .iter()
            .any(|provider| provider.id == id)
        {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                format!("Unknown AI provider '{}'.", id),
                "UNKNOWN_PROVIDER",
            ));
        }
        let mut updates = vec![("LUMEX_AI_PROVIDER".to_string(), id.clone())];
        let embedding = payload.embedding_provider.trim().to_lowercase();
        if !embedding.is_empty() {
            if !self
                .config
                .providers
                .iter()
                .any(|provider| provider.id == embedding)
            {
                return Err(AgentError::new(
                    StatusCode::BAD_REQUEST,
                    format!("Unknown embedding provider '{}'.", embedding),
                    "UNKNOWN_PROVIDER",
                ));
            }
            updates.push(("LUMEX_AI_EMBEDDING_PROVIDER".to_string(), embedding));
        }
        write_env_updates(&self.root, &updates)?;
        self.reload_config()?;
        Ok(self.status())
    }

    fn update_model_config(&mut self, payload: &ModelConfigRequest) -> Result<Value, AgentError> {
        let id = payload.provider.trim().to_lowercase();
        if !self
            .config
            .providers
            .iter()
            .any(|provider| provider.id == id)
        {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                format!("Unknown AI provider '{}'.", id),
                "UNKNOWN_PROVIDER",
            ));
        }
        let (_, model_var, base_var, embed_var) = provider_env_vars(&id);
        let model = payload.model.trim();
        if model.is_empty() {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                "Model name is required.",
                "MODEL_REQUIRED",
            ));
        }
        let updates = vec![
            (model_var, model.to_string()),
            (
                base_var,
                payload.base_url.trim().trim_end_matches('/').to_string(),
            ),
            (embed_var, payload.embedding_model.trim().to_string()),
        ];
        write_env_updates(&self.root, &updates)?;
        self.reload_config()?;
        Ok(self.status())
    }

    fn initialize(&mut self, payload: &InitializeRequest) -> Result<Value, AgentError> {
        let mut initialized = Vec::new();
        let mut updates: Vec<(String, String)> = Vec::new();
        for id in payload.providers.iter().map(|id| id.trim().to_lowercase()) {
            if initialized.contains(&id) {
                continue;
            }
            let provider = match self
                .config
                .providers
                .iter()
                .find(|provider| provider.id == id && !provider.api_key.is_empty())
            {
                Some(provider) => provider.clone(),
                None => continue,
            };
            let requested = payload.models.get(&id).cloned().unwrap_or_default();
            let mut models = requested
                .into_iter()
                .map(|model| model.trim().to_string())
                .filter(|model| !model.is_empty())
                .collect::<Vec<String>>();
            if models.is_empty() {
                models = provider.fallback_models.clone();
                if models.is_empty() && !provider.model.is_empty() {
                    models.push(provider.model.clone());
                }
            }
            if models.is_empty() {
                continue;
            }
            let (_, model_var, base_var, embed_var) = provider_env_vars(&id);
            updates.push((model_var, models[0].clone()));
            updates.push((provider_fallback_models_var(&id), models.join(",")));
            if let Some(base_url) = payload.base_urls.get(&id) {
                updates.push((base_var, base_url.trim().trim_end_matches('/').to_string()));
            }
            if let Some(embedding_model) = payload.embedding_models.get(&id) {
                updates.push((embed_var, embedding_model.trim().to_string()));
            }
            initialized.push(id);
        }
        if initialized.is_empty() {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                "Select at least one configured provider with a model.",
                "INITIALIZE_REQUIRED",
            ));
        }
        let default_provider = payload.default_provider.trim().to_lowercase();
        let selected_default = if initialized.contains(&default_provider) {
            default_provider
        } else {
            initialized[0].clone()
        };
        updates.push((
            "LUMEX_AI_INITIALIZED_PROVIDERS".to_string(),
            initialized.join(","),
        ));
        updates.push(("LUMEX_AI_PROVIDER".to_string(), selected_default));
        write_env_updates(&self.root, &updates)?;
        self.reload_config()?;
        Ok(self.status())
    }

    fn update_models_config(&mut self, payload: &ModelBatchRequest) -> Result<Value, AgentError> {
        let id = payload.provider.trim().to_lowercase();
        if !self
            .config
            .providers
            .iter()
            .any(|provider| provider.id == id)
        {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                format!("Unknown AI provider '{}'.", id),
                "UNKNOWN_PROVIDER",
            ));
        }
        let models = payload
            .models
            .iter()
            .map(|model| model.trim().to_string())
            .filter(|model| !model.is_empty())
            .collect::<Vec<String>>();
        if models.is_empty() {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                "Select at least one model.",
                "MODEL_REQUIRED",
            ));
        }
        let (_, model_var, base_var, embed_var) = provider_env_vars(&id);
        let updates = vec![
            (model_var, models[0].clone()),
            (provider_fallback_models_var(&id), models.join(",")),
            (
                base_var,
                payload.base_url.trim().trim_end_matches('/').to_string(),
            ),
            (embed_var, payload.embedding_model.trim().to_string()),
        ];
        write_env_updates(&self.root, &updates)?;
        self.reload_config()?;
        Ok(self.status())
    }

    fn update_api_key(&mut self, payload: &ApiKeyRequest) -> Result<Value, AgentError> {
        let id = payload.provider.trim().to_lowercase();
        if !self
            .config
            .providers
            .iter()
            .any(|provider| provider.id == id)
        {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                format!("Unknown AI provider '{}'.", id),
                "UNKNOWN_PROVIDER",
            ));
        }
        // Keys accumulate in LUMEX_AI_<ID>_API_KEYS (comma-separated) unless `replace` is set.
        let new_key = payload.api_key.trim().to_string();
        let dotenv = load_dotenv(&self.root);
        let mut keys = if payload.replace {
            Vec::new()
        } else {
            api_key_values(&dotenv, &id, &[])
        };
        if !new_key.is_empty() && !keys.contains(&new_key) {
            keys.push(new_key);
        }
        let key = provider_env_key(&id);
        let mut updates: Vec<(String, String)> = Vec::new();
        if payload.replace {
            // Clear the other key variables so only the new key remains.
            updates.push((format!("LUMEX_AI_{}_API_KEY", key), String::new()));
            for index in 2..=8 {
                updates.push((format!("LUMEX_AI_{}_API_KEY_{}", key, index), String::new()));
            }
        }
        updates.push((format!("LUMEX_AI_{}_API_KEYS", key), keys.join(",")));
        write_env_updates(&self.root, &updates)?;
        self.reload_config()?;
        Ok(self.status())
    }

    fn reset_usage(&mut self) {
        self.usage = UsageData::default();
        self.persist_usage();
    }

    fn embedding_model(&self) -> String {
        self.config
            .embedding_config()
            .map(|provider| provider.embedding_model)
            .unwrap_or_default()
    }

    fn embeddings_ready(&self) -> bool {
        !self.chunks.is_empty() && self.chunks.iter().all(|chunk| chunk.embedding.is_some())
    }

    async fn ensure_embeddings(
        &mut self,
        client: &Client,
        provider: &Provider,
    ) -> Result<(), AgentError> {
        if self.config.embeddings == "off" || self.embeddings_ready() {
            return Ok(());
        }
        let missing: Vec<usize> = self
            .chunks
            .iter()
            .enumerate()
            .filter_map(|(index, chunk)| {
                if chunk.embedding.is_none() {
                    Some(index)
                } else {
                    None
                }
            })
            .collect();

        for batch in missing.chunks(16) {
            let inputs: Vec<String> = batch
                .iter()
                .map(|&index| self.chunks[index].text.chars().take(6000).collect())
                .collect();
            let vectors = request_embeddings(client, provider, &inputs).await?;
            for (offset, &index) in batch.iter().enumerate() {
                if let Some(vector) = vectors.get(offset) {
                    self.chunks[index].embedding = Some(vector.clone());
                }
            }
        }
        self.save_cache()?;
        Ok(())
    }

    async fn retrieve(&mut self, query: &str, client: &Client) -> Result<Vec<Passage>, AgentError> {
        let mut semantic = false;
        let mut query_embedding = None;
        if let Some(provider) = self.config.embedding_config() {
            if self.config.embeddings != "off"
                && self.ensure_embeddings(client, &provider).await.is_ok()
                && self.embeddings_ready()
            {
                match request_embeddings(client, &provider, &[query.chars().take(6000).collect()])
                    .await
                {
                    Ok(vectors) => {
                        semantic = true;
                        query_embedding = vectors.into_iter().next();
                    }
                    Err(_) => semantic = false,
                }
            }
        }

        let query_tokens: HashSet<String> = tokenize(query).into_iter().collect();
        let raw: Vec<f64> = self
            .chunks
            .iter()
            .map(|chunk| lexical_score(&query_tokens, chunk, self))
            .collect();
        let maximum = raw.iter().copied().fold(0.0001f64, f64::max);
        let mut ranked: Vec<(usize, f64)> = self
            .chunks
            .iter()
            .enumerate()
            .map(|(index, chunk)| {
                let lexical = raw[index] / maximum;
                let similarity = match (&query_embedding, &chunk.embedding) {
                    (Some(left), Some(right)) => cosine(left, right).max(0.0),
                    _ => 0.0,
                };
                let score = if semantic {
                    lexical * 0.45 + similarity * 0.55 + chunk.weight * 0.01
                } else {
                    lexical
                };
                (index, score)
            })
            .collect();
        ranked.sort_by(|left, right| {
            right
                .1
                .partial_cmp(&left.1)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        ranked.truncate(self.config.top_k);

        Ok(ranked
            .into_iter()
            .map(|(index, score)| {
                let chunk = &self.chunks[index];
                Passage {
                    id: chunk.id.clone(),
                    label: chunk.label.clone(),
                    path: chunk.path.clone(),
                    line_start: chunk.line_start,
                    line_end: chunk.line_end,
                    score: (score * 10000.0).round() / 10000.0,
                    text: chunk.text.clone(),
                }
            })
            .collect())
    }

    async fn chat(
        &self,
        client: &Client,
        provider: &Provider,
        messages: Vec<Value>,
    ) -> Result<Completion, AgentError> {
        if !self.config.initialized_providers.contains(&provider.id) {
            return Err(AgentError::new(StatusCode::BAD_REQUEST, "No initialized AI provider is available. Open the AI provider console and click Initialize.", "PROVIDER_NOT_INITIALIZED"));
        }
        let mut providers = Vec::new();
        if self.config.initialized_providers.contains(&provider.id) {
            providers.push(provider.clone());
        }
        for candidate in &self.config.providers {
            if candidate.id != provider.id
                && self.config.initialized_providers.contains(&candidate.id)
                && !candidate.api_key.is_empty()
                && !candidate.base_url.is_empty()
            {
                providers.push(candidate.clone());
            }
            if providers.len() >= 6 {
                break;
            }
        }
        let mut last_error = None;
        let mut attempts = 0usize;
        'fallback: for primary in providers {
            let mut models = vec![primary.model.clone()];
            for model in primary.fallback_models.iter() {
                if !models.contains(model) {
                    models.push(model.clone());
                }
                if models.len() >= 8 {
                    break;
                }
            }
            let keys = if primary.api_keys.is_empty() {
                vec![primary.api_key.clone()]
            } else {
                primary.api_keys.clone()
            };
            let mut rate_limited = false;
            for model in models {
                let mut auth_failed = false;
                for key in &keys {
                    // A key that just failed with 401/403/429 is skipped until its cooldown ends.
                    let cooldown_id = format!("{}:{}", primary.id, key);
                    if key_cooling_down(&cooldown_id) {
                        continue;
                    }
                    let candidate = Provider {
                        model: model.clone(),
                        api_key: key.clone(),
                        ..primary.clone()
                    };
                    for attempt in 0..2 {
                        if attempts >= 40 {
                            break 'fallback;
                        }
                        attempts += 1;
                        let attempt_messages = messages.clone();
                        let result = match candidate.kind {
                            ProviderKind::OpenAICompatible => {
                                chat_openai_compatible(client, &candidate, attempt_messages).await
                            }
                            ProviderKind::Gemini => {
                                chat_gemini(client, &candidate, attempt_messages).await
                            }
                            ProviderKind::Anthropic => {
                                chat_anthropic(client, &candidate, attempt_messages).await
                            }
                        };
                        match result {
                            Ok(mut completion) => {
                                completion.served = Some(candidate.clone());
                                return Ok(completion);
                            }
                            Err(error) => {
                                let retryable = error.is_retryable();
                                let auth_failure = matches!(error.upstream_status, Some(401 | 403));
                                match error.upstream_status {
                                    Some(401 | 403) => start_key_cooldown(cooldown_id.clone(), 600),
                                    Some(429) => start_key_cooldown(cooldown_id.clone(), 60),
                                    _ => {}
                                }
                                if error.upstream_status == Some(429) {
                                    rate_limited = true;
                                }
                                let mut error = error;
                                error.message =
                                    format!("{} / {}: {}", primary.label, model, error.message);
                                last_error = Some(error);
                                if auth_failure {
                                    auth_failed = true;
                                }
                                if !retryable || attempt == 1 {
                                    break;
                                }
                                tokio::time::sleep(Duration::from_millis(
                                    300 * (attempt as u64 + 1),
                                ))
                                .await;
                            }
                        }
                    }
                }
                if auth_failed || rate_limited {
                    break;
                }
            }
            if rate_limited {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
        Err(last_error.unwrap_or_else(|| {
            AgentError::new(
                StatusCode::BAD_GATEWAY,
                "AI provider request failed.",
                "AI_PROVIDER_ERROR",
            )
        }))
    }

    pub async fn ask(&mut self, payload: AgentRequest) -> Result<Value, AgentError> {
        let prompt = payload.prompt.trim();
        if prompt.is_empty() {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                "A prompt is required.",
                "PROMPT_REQUIRED",
            ));
        }
        let base_provider = self.config.resolve_provider(&payload.provider)?;
        let provider = Provider {
            model: if payload.model.trim().is_empty() {
                base_provider.model.clone()
            } else {
                payload.model.trim().to_string()
            },
            ..base_provider
        };
        let target = if payload.target.trim().is_empty() {
            "test".to_string()
        } else {
            payload.target.trim().to_string()
        };

        let client = Client::builder()
            .timeout(Duration::from_millis(self.config.timeout_ms))
            .build()?;
        let passages = self.retrieve(prompt, &client).await?;
        let messages = build_messages(&payload, &passages, self.config.context_chars, &target);
        let completion = match self.chat(&client, &provider, messages).await {
            Ok(completion) => completion,
            Err(error) => {
                self.record_error(&provider.id, &mask_key(&provider.api_key), &provider.model);
                return Err(error);
            }
        };
        self.record_usage(
            &provider.id,
            &mask_key(&provider.api_key),
            &provider.model,
            completion.usage,
        );
        let (mut reply, mut suggested_code, mut symbols) = parse_response(&completion.text);
        let retrieval = if self.embeddings_ready() {
            "hybrid"
        } else {
            "lexical"
        };
        let mut validation = if suggested_code.trim().is_empty() {
            json!({ "ran": false, "success": null, "attempts": 0, "diagnostics": [], "execution_output": "" })
        } else {
            validate_code(&suggested_code, &target)
        };
        let mut attempts = 1usize;

        if payload.auto_fix
            && !suggested_code.trim().is_empty()
            && validation.get("success").and_then(Value::as_bool) != Some(true)
        {
            if let Some(local_code) = local_repair_code(&suggested_code, &target) {
                suggested_code = local_code;
                validation = validate_code(&suggested_code, &target);
                attempts = 2;
                reply = format!(
                    "{}\n\nApplied local SDK repair; Lumex compile now passes.",
                    reply
                );
            } else {
                let diagnostics = validation
                    .get("diagnostics")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|item| item.as_str())
                            .collect::<Vec<&str>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                let repair_messages = build_repair_messages(
                    &payload,
                    &passages,
                    self.config.context_chars,
                    &target,
                    &suggested_code,
                    &diagnostics,
                );
                match self.chat(&client, &provider, repair_messages).await {
                    Ok(repair_completion) => {
                        self.record_usage(
                            &provider.id,
                            &mask_key(&provider.api_key),
                            &provider.model,
                            repair_completion.usage,
                        );
                        let (repair_reply, repair_code, repair_symbols) =
                            parse_response(&repair_completion.text);
                        if !repair_code.trim().is_empty() {
                            reply = repair_reply;
                            suggested_code = repair_code;
                            symbols = repair_symbols;
                            validation = validate_code(&suggested_code, &target);
                            attempts = 2;
                        }
                    }
                    Err(error) => {
                        self.record_error(
                            &provider.id,
                            &mask_key(&provider.api_key),
                            &provider.model,
                        );
                        reply = format!("{}\n\nAutomatic repair failed: {}", reply, error);
                    }
                }
            }
        }

        if let Some(object) = validation.as_object_mut() {
            object.insert("attempts".to_string(), json!(attempts));
        }
        Ok(json!({
            "reply": reply,
            "suggested_code": suggested_code,
            "symbols_used": symbols,
            "sources": passages.iter().map(|passage| json!(format!("{}:{}-{}", passage.path, passage.line_start, passage.line_end))).collect::<Vec<Value>>(),
            "passages": passages.iter().map(|passage| json!({
                "id": passage.id,
                "label": passage.label,
                "path": passage.path,
                "line_start": passage.line_start,
                "line_end": passage.line_end,
                "score": passage.score
            })).collect::<Vec<Value>>(),
            "provider": provider.id,
            "provider_label": provider.label,
            "model": provider.model,
            "retrieval": retrieval,
            "indexed_chunks": self.chunks.len(),
            "validation": validation,
            "auto_fix": payload.auto_fix
        }))
    }

    pub async fn ask_stream(
        &mut self,
        payload: AgentRequest,
        tx: mpsc::UnboundedSender<String>,
    ) -> Result<Value, AgentError> {
        let _ = tx.send(sse_event(
            &json!({ "type": "status", "message": "Retrieving SDK context" }),
        ));
        let prompt = payload.prompt.trim();
        if prompt.is_empty() {
            return Err(AgentError::new(
                StatusCode::BAD_REQUEST,
                "A prompt is required.",
                "PROMPT_REQUIRED",
            ));
        }
        let base_provider = self.config.resolve_provider(&payload.provider)?;
        let mut provider = Provider {
            model: if payload.model.trim().is_empty() {
                base_provider.model.clone()
            } else {
                payload.model.trim().to_string()
            },
            ..base_provider
        };
        let target = if payload.target.trim().is_empty() {
            "test".to_string()
        } else {
            payload.target.trim().to_string()
        };
        let client = Client::builder()
            .timeout(Duration::from_millis(self.config.timeout_ms))
            .build()?;
        let passages = self.retrieve(prompt, &client).await?;
        let messages = build_messages(&payload, &passages, self.config.context_chars, &target);
        let mut conversation = messages.clone();

        let _ = tx.send(sse_event(
            &json!({ "type": "status", "message": format!("Generating with {}", provider.label) }),
        ));
        let requested_id = provider.id.clone();
        let requested_model = provider.model.clone();
        let completion = match self.chat(&client, &provider, messages).await {
            Ok(completion) => completion,
            Err(error) => {
                self.record_error(&provider.id, &mask_key(&provider.api_key), &provider.model);
                return Err(error);
            }
        };
        if let Some(served) = completion.served.clone() {
            provider = served;
        }
        self.record_usage(
            &provider.id,
            &mask_key(&provider.api_key),
            &provider.model,
            completion.usage,
        );
        let (mut reply, mut suggested_code, mut symbols, tool_calls) =
            parse_response_full(&completion.text);
        stream_text(&reply, &tx).await;

        let mut tool_results: Vec<Value> = Vec::new();
        let mut tool_log: Vec<String> = Vec::new();
        let mut last_text = completion.text.clone();
        let mut pending_calls = tool_calls;
        let mut rounds = 0usize;
        // Plan-act-observe loop: run the requested tools, feed the results back, repeat until
        // the model returns no more tool calls (or the round limit is reached).
        while !pending_calls.is_empty() && rounds < MAX_TOOL_ROUNDS {
            rounds += 1;
            let mut round_results: Vec<Value> = Vec::new();
            for call in pending_calls.iter().take(8) {
                let result = execute_tool(&self.root, call).await;
                let tool = call.tool.trim().to_string();
                tool_log.push(describe_tool_result(call, &result));
                let _ = tx.send(sse_event(
                    &json!({ "type": "tool", "tool": tool, "result": result }),
                ));
                round_results.push(result);
            }
            let _ = tx.send(sse_event(
                &json!({ "type": "status", "message": "Applying tool results" }),
            ));
            conversation.push(json!({ "role": "assistant", "content": last_text }));
            conversation.push(json!({
                "role": "user",
                "content": format!(
                    "TOOL RESULTS:\n{}\nContinue the task. Read a file before you edit it. If you need more tools, return them in tool_calls. When the task is complete, return tool_calls as an empty array, describe what changed in reply, and set suggested_code to the final complete .lumex file when code was created or edited.",
                    serde_json::to_string(&round_results).unwrap_or_else(|_| "[]".to_string())
                )
            }));
            tool_results.extend(round_results);
            match self.chat(&client, &provider, conversation.clone()).await {
                Ok(follow_completion) => {
                    if let Some(served) = follow_completion.served.clone() {
                        provider = served;
                    }
                    self.record_usage(
                        &provider.id,
                        &mask_key(&provider.api_key),
                        &provider.model,
                        follow_completion.usage,
                    );
                    let (follow_reply, follow_code, follow_symbols, follow_calls) =
                        parse_response_full(&follow_completion.text);
                    stream_text(&follow_reply, &tx).await;
                    reply = follow_reply;
                    if !follow_code.trim().is_empty() {
                        suggested_code = follow_code;
                    }
                    if !follow_symbols.is_empty() {
                        symbols = follow_symbols;
                    }
                    last_text = follow_completion.text;
                    pending_calls = follow_calls;
                }
                Err(error) => {
                    self.record_error(&provider.id, &mask_key(&provider.api_key), &provider.model);
                    reply = format!("{}\n\nTool follow-up failed: {}", reply, error);
                    pending_calls = Vec::new();
                }
            }
        }
        if !pending_calls.is_empty() {
            reply = format!(
                "{}\n\nStopped after {} tool round(s). Send a follow-up to continue.",
                reply, MAX_TOOL_ROUNDS
            );
        }

        let retrieval = if self.embeddings_ready() {
            "hybrid"
        } else {
            "lexical"
        };
        let mut validation = if suggested_code.trim().is_empty() {
            json!({ "ran": false, "success": null, "attempts": 0, "diagnostics": [], "execution_output": "" })
        } else {
            validate_code(&suggested_code, &target)
        };
        let mut attempts = 1usize;

        if payload.auto_fix
            && !suggested_code.trim().is_empty()
            && validation.get("success").and_then(Value::as_bool) != Some(true)
        {
            let _ = tx.send(sse_event(
                &json!({ "type": "status", "message": "SDK compile failed; repairing" }),
            ));
            if let Some(local_code) = local_repair_code(&suggested_code, &target) {
                suggested_code = local_code;
                validation = validate_code(&suggested_code, &target);
                attempts = 2;
                let notice = "Applied local SDK repair; Lumex compile now passes.";
                stream_text(notice, &tx).await;
                reply = format!("{}\n\n{}", reply, notice);
            } else {
                let diagnostics = validation
                    .get("diagnostics")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|item| item.as_str())
                            .collect::<Vec<&str>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                let repair_messages = build_repair_messages(
                    &payload,
                    &passages,
                    self.config.context_chars,
                    &target,
                    &suggested_code,
                    &diagnostics,
                );
                match self.chat(&client, &provider, repair_messages).await {
                    Ok(repair_completion) => {
                        self.record_usage(
                            &provider.id,
                            &mask_key(&provider.api_key),
                            &provider.model,
                            repair_completion.usage,
                        );
                        let (repair_reply, repair_code, repair_symbols, _) =
                            parse_response_full(&repair_completion.text);
                        if !repair_code.trim().is_empty() {
                            stream_text(&repair_reply, &tx).await;
                            reply = repair_reply;
                            suggested_code = repair_code;
                            symbols = repair_symbols;
                            validation = validate_code(&suggested_code, &target);
                            attempts = 2;
                        }
                    }
                    Err(error) => {
                        self.record_error(
                            &provider.id,
                            &mask_key(&provider.api_key),
                            &provider.model,
                        );
                        reply = format!("{}\n\nAutomatic repair failed: {}", reply, error);
                    }
                }
            }
        }

        if let Some(object) = validation.as_object_mut() {
            object.insert("attempts".to_string(), json!(attempts));
        }
        let result = json!({
            "reply": reply,
            "suggested_code": suggested_code,
            "symbols_used": symbols,
            "sources": passages.iter().map(|passage| json!(format!("{}:{}-{}", passage.path, passage.line_start, passage.line_end))).collect::<Vec<Value>>(),
            "passages": passages.iter().map(|passage| json!({
                "id": passage.id,
                "label": passage.label,
                "path": passage.path,
                "line_start": passage.line_start,
                "line_end": passage.line_end,
                "score": passage.score
            })).collect::<Vec<Value>>(),
            "provider": provider.id,
            "provider_label": provider.label,
            "model": provider.model,
            "retrieval": retrieval,
            "indexed_chunks": self.chunks.len(),
            "validation": validation,
            "auto_fix": payload.auto_fix,
            "agentic": payload.agentic,
            "tool_results": tool_results,
            "tool_log": tool_log.join("\n"),
            "requested_provider": requested_id,
            "requested_model": requested_model,
            "fallback_used": requested_id != provider.id || requested_model != provider.model,
            "streamed": true
        });
        let _ = tx.send(sse_event(&json!({ "type": "done", "payload": result })));
        Ok(result)
    }

    pub fn status(&self) -> Value {
        let providers = self.config.providers.iter().map(|provider| json!({
            "id": provider.id,
            "label": provider.label,
            "kind": match provider.kind { ProviderKind::OpenAICompatible => "openai-compatible", ProviderKind::Gemini => "gemini", ProviderKind::Anthropic => "anthropic" },
            "configured": !provider.api_key.is_empty(),
            "initialized": self.config.initialized_providers.contains(&provider.id),
            "key_masked": mask_key(&provider.api_key),
            "key_count": provider.api_keys.len(),
            "key_var": provider_env_vars(&provider.id).0,
            "base_url": provider.base_url,
            "model": provider.model,
            "model_source": if self.catalog.live_models.contains_key(&provider.id) { "live" } else { "catalog" },
            "embedding_model": provider.embedding_model,
            "models": provider.models.clone(),
            "free_models": free_model_ids(&self.catalog, &provider.id),
            "model_use_cases": model_use_cases_map(&self.catalog, &provider.id),
            "fallback_models": provider.fallback_models.clone()
        })).collect::<Vec<Value>>();
        let configured_providers = self
            .config
            .providers
            .iter()
            .filter(|provider| !provider.api_key.is_empty())
            .map(|provider| json!(provider.id))
            .collect::<Vec<Value>>();
        let selected_configured = self
            .config
            .providers
            .iter()
            .find(|provider| provider.id == self.config.provider)
            .map(|provider| !provider.api_key.is_empty())
            .unwrap_or(false);
        let catalog_models = self
            .catalog
            .providers
            .iter()
            .map(|provider| provider.models.len())
            .sum::<usize>();
        json!({
            "configured": !configured_providers.is_empty(),
            "selected_configured": selected_configured,
            "provider": self.config.provider,
            "provider_label": self.config.selected_label(),
            "model": self.config.selected_model(),
            "providers": providers,
            "configured_providers": configured_providers,
            "initialized_providers": self.config.initialized_providers.clone(),
            "embedding_provider": self.config.embedding_provider,
            "catalog": {
                "source": self.catalog.source,
                "fetched_at": self.catalog.fetched_at,
                "provider_count": self.catalog.providers.len(),
                "model_count": catalog_models,
                "error": self.catalog_error
            },
            "embedding_model": self.embedding_model(),
            "embeddings": self.config.embeddings,
            "auto_fix": self.config.auto_fix,
            "retrieval": if self.embeddings_ready() { "hybrid" } else { "lexical" },
            "indexed_chunks": self.chunks.len(),
            "sources": sources().iter().filter(|source| self.root.join(source.file).exists()).map(|source| source.file).collect::<Vec<&str>>(),
            "cache": self.cache_path.file_name().and_then(|name| name.to_str()).unwrap_or(".lumex-agent-index.json")
        })
    }
}

async fn post_with_headers(
    client: &Client,
    url: &str,
    headers: Vec<(&'static str, String)>,
    body: &Value,
) -> Result<HttpResponse, AgentError> {
    let mut request = client.post(url);
    for (name, value) in headers {
        request = request.header(name, value);
    }
    Ok(request.json(body).send().await?)
}

fn parse_provider_json(text: &str, code: &'static str) -> Result<Value, AgentError> {
    serde_json::from_str(text).map_err(|error| {
        AgentError::new(
            StatusCode::BAD_GATEWAY,
            format!("AI provider returned invalid JSON: {}", error),
            code,
        )
    })
}

/// Keys that recently failed with 401/403/429, keyed by "provider:key", with the time they may be used again.
static KEY_COOLDOWNS: std::sync::Mutex<Option<HashMap<String, Instant>>> =
    std::sync::Mutex::new(None);

fn key_cooling_down(id: &str) -> bool {
    let guard = KEY_COOLDOWNS.lock().unwrap_or_else(|error| error.into_inner());
    guard
        .as_ref()
        .and_then(|map| map.get(id))
        .map(|until| Instant::now() < *until)
        .unwrap_or(false)
}

fn start_key_cooldown(id: String, seconds: u64) {
    let mut guard = KEY_COOLDOWNS.lock().unwrap_or_else(|error| error.into_inner());
    guard
        .get_or_insert_with(HashMap::new)
        .insert(id, Instant::now() + Duration::from_secs(seconds));
}

fn provider_status_error(status: reqwest::StatusCode, code: &'static str) -> AgentError {
    AgentError::with_upstream_status(
        StatusCode::BAD_GATEWAY,
        format!("AI provider returned status {}.", status.as_u16()),
        code,
        status.as_u16(),
    )
}

fn part_text(value: &Value) -> Option<String> {
    if let Some(text) = value.as_str() {
        return Some(text.to_string());
    }
    value
        .get("text")
        .and_then(Value::as_str)
        .map(|text| text.to_string())
}

fn message_text(message: &Value) -> String {
    match message.get("content") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(part_text)
            .collect::<Vec<String>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn split_messages(messages: Vec<Value>) -> (String, Vec<(String, String)>) {
    let mut system = Vec::new();
    let mut conversation = Vec::new();
    for message in messages {
        let role = message
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("user")
            .to_string();
        let text = message_text(&message);
        if role == "system" {
            system.push(text);
        } else {
            conversation.push((role, text));
        }
    }
    (system.join("\n"), conversation)
}

fn usage_from_value(
    usage: Option<&Value>,
    prompt_tokens: u64,
    completion_tokens: u64,
) -> TokenUsage {
    if let Some(value) = usage {
        let reported_prompt = value
            .get("prompt_tokens")
            .or_else(|| value.get("promptTokenCount"))
            .or_else(|| value.get("input_tokens"))
            .and_then(Value::as_u64)
            .unwrap_or_default();
        let reported_completion = value
            .get("completion_tokens")
            .or_else(|| value.get("candidatesTokenCount"))
            .or_else(|| value.get("output_tokens"))
            .and_then(Value::as_u64)
            .unwrap_or_default();
        let total = value
            .get("total_tokens")
            .or_else(|| value.get("totalTokenCount"))
            .and_then(Value::as_u64)
            .unwrap_or(reported_prompt + reported_completion);
        if reported_prompt > 0 || reported_completion > 0 {
            return TokenUsage {
                prompt_tokens: reported_prompt,
                completion_tokens: reported_completion,
                total_tokens: total,
                reported: true,
            };
        }
    }
    TokenUsage {
        prompt_tokens: prompt_tokens.max(1),
        completion_tokens: completion_tokens.max(1),
        total_tokens: (prompt_tokens + completion_tokens).max(1),
        reported: false,
    }
}

fn extract_openai_completion(text: &str, prompt_tokens: u64) -> Result<Completion, AgentError> {
    let value = parse_provider_json(text, "AI_PROVIDER_ERROR")?;
    let content = value
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"));
    let content = match content {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(part_text)
            .collect::<Vec<String>>()
            .join("\n"),
        _ => String::new(),
    };
    if content.trim().is_empty() {
        return Err(AgentError::new(
            StatusCode::BAD_GATEWAY,
            "AI provider returned an empty completion.",
            "AI_PROVIDER_ERROR",
        ));
    }
    Ok(Completion {
        served: None,
        usage: usage_from_value(
            value.get("usage"),
            prompt_tokens,
            estimate_text_tokens(&content),
        ),
        text: content,
    })
}

async fn chat_openai_compatible(
    client: &Client,
    provider: &Provider,
    messages: Vec<Value>,
) -> Result<Completion, AgentError> {
    let prompt_tokens = estimate_messages_tokens(&messages);
    let mut body = json!({
        "model": provider.model,
        "messages": messages,
        "temperature": 0.2,
        "response_format": { "type": "json_object" }
    });
    let url = format!("{}/chat/completions", provider.base_url);
    let headers = vec![("Authorization", format!("Bearer {}", provider.api_key))];
    for attempt in 0..2 {
        let response = post_with_headers(client, &url, headers.clone(), &body).await?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        if status.is_success() {
            return extract_openai_completion(&text, prompt_tokens);
        }
        if attempt == 0 && matches!(status.as_u16(), 400 | 404 | 415 | 422) {
            if let Some(object) = body.as_object_mut() {
                object.remove("response_format");
            }
            continue;
        }
        return Err(provider_status_error(status, "AI_PROVIDER_ERROR"));
    }
    Err(AgentError::new(
        StatusCode::BAD_GATEWAY,
        "AI provider request failed.",
        "AI_PROVIDER_ERROR",
    ))
}

async fn chat_gemini(
    client: &Client,
    provider: &Provider,
    messages: Vec<Value>,
) -> Result<Completion, AgentError> {
    let prompt_tokens = estimate_messages_tokens(&messages);
    let (system, conversation) = split_messages(messages);
    let contents = conversation
        .into_iter()
        .map(|(role, text)| {
            let mapped = if role == "assistant" { "model" } else { "user" };
            json!({ "role": mapped, "parts": [{ "text": text }] })
        })
        .collect::<Vec<Value>>();
    let mut generation_config = json!({ "temperature": 0.2, "maxOutputTokens": MAX_OUTPUT_TOKENS, "responseMimeType": "application/json" });
    let mut body = json!({ "contents": contents, "generationConfig": generation_config });
    if !system.is_empty() {
        body["systemInstruction"] = json!({ "parts": [{ "text": system }] });
    }
    let url = format!(
        "{}/models/{}:generateContent",
        provider.base_url, provider.model
    );
    let headers = vec![("x-goog-api-key", provider.api_key.clone())];

    for attempt in 0..2 {
        let response = post_with_headers(client, &url, headers.clone(), &body).await?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        if status.is_success() {
            let value = parse_provider_json(&text, "AI_PROVIDER_ERROR")?;
            let parts = value
                .get("candidates")
                .and_then(Value::as_array)
                .and_then(|items| items.first())
                .and_then(|candidate| candidate.get("content"))
                .and_then(|content| content.get("parts"))
                .and_then(Value::as_array);
            let content = parts
                .map(|parts| {
                    parts
                        .iter()
                        .filter_map(part_text)
                        .collect::<Vec<String>>()
                        .join("\n")
                })
                .unwrap_or_default();
            if content.trim().is_empty() {
                return Err(AgentError::new(
                    StatusCode::BAD_GATEWAY,
                    "AI provider returned an empty completion.",
                    "AI_PROVIDER_ERROR",
                ));
            }
            return Ok(Completion {
        served: None,
                usage: usage_from_value(
                    value.get("usageMetadata"),
                    prompt_tokens,
                    estimate_text_tokens(&content),
                ),
                text: content,
            });
        }
        if attempt == 0 && matches!(status.as_u16(), 400 | 415 | 422) {
            if let Some(object) = generation_config.as_object_mut() {
                object.remove("responseMimeType");
            }
            body["generationConfig"] = generation_config.clone();
            continue;
        }
        return Err(provider_status_error(status, "AI_PROVIDER_ERROR"));
    }
    Err(AgentError::new(
        StatusCode::BAD_GATEWAY,
        "AI provider request failed.",
        "AI_PROVIDER_ERROR",
    ))
}

async fn chat_anthropic(
    client: &Client,
    provider: &Provider,
    messages: Vec<Value>,
) -> Result<Completion, AgentError> {
    let prompt_tokens = estimate_messages_tokens(&messages);
    let (system, conversation) = split_messages(messages);
    let messages = conversation
        .into_iter()
        .map(|(role, text)| {
            let mapped = if role == "assistant" {
                "assistant"
            } else {
                "user"
            };
            json!({ "role": mapped, "content": text })
        })
        .collect::<Vec<Value>>();
    let mut body = json!({
        "model": provider.model,
        "max_tokens": MAX_OUTPUT_TOKENS,
        "temperature": 0.2,
        "messages": messages
    });
    if !system.is_empty() {
        body["system"] = json!(system);
    }
    let url = format!("{}/messages", provider.base_url);
    let headers = vec![
        ("x-api-key", provider.api_key.clone()),
        ("anthropic-version", "2023-06-01".to_string()),
    ];
    let response = post_with_headers(client, &url, headers, &body).await?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(provider_status_error(status, "AI_PROVIDER_ERROR"));
    }
    let value = parse_provider_json(&text, "AI_PROVIDER_ERROR")?;
    let content = value
        .get("content")
        .and_then(Value::as_array)
        .map(|parts| {
            parts
                .iter()
                .filter_map(part_text)
                .collect::<Vec<String>>()
                .join("\n")
        })
        .unwrap_or_default();
    if content.trim().is_empty() {
        return Err(AgentError::new(
            StatusCode::BAD_GATEWAY,
            "AI provider returned an empty completion.",
            "AI_PROVIDER_ERROR",
        ));
    }
    Ok(Completion {
        served: None,
        usage: usage_from_value(
            value.get("usage"),
            prompt_tokens,
            estimate_text_tokens(&content),
        ),
        text: content,
    })
}

async fn request_embeddings(
    client: &Client,
    provider: &Provider,
    inputs: &[String],
) -> Result<Vec<Vec<f32>>, AgentError> {
    if provider.kind == ProviderKind::Gemini {
        let url = format!(
            "{}/models/{}:embedContent",
            provider.base_url, provider.embedding_model
        );
        let headers = vec![("x-goog-api-key", provider.api_key.clone())];
        let mut rows = Vec::new();
        for input in inputs {
            let body = json!({ "content": { "parts": [{ "text": input.chars().take(6000).collect::<String>() }] } });
            let response = post_with_headers(client, &url, headers.clone(), &body).await?;
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(provider_status_error(status, "EMBEDDING_ERROR"));
            }
            let value = parse_provider_json(&text, "EMBEDDING_ERROR")?;
            let values = value
                .get("embedding")
                .and_then(|item| item.get("values"))
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    AgentError::new(
                        StatusCode::BAD_GATEWAY,
                        "Embedding API returned an invalid payload.",
                        "EMBEDDING_ERROR",
                    )
                })?;
            rows.push(
                values
                    .iter()
                    .filter_map(|value| value.as_f64().map(|number| number as f32))
                    .collect::<Vec<f32>>(),
            );
        }
        return Ok(rows);
    }

    let url = format!("{}/embeddings", provider.base_url);
    let headers = vec![("Authorization", format!("Bearer {}", provider.api_key))];
    let response = post_with_headers(
        client,
        &url,
        headers,
        &json!({
            "model": provider.embedding_model,
            "input": inputs
        }),
    )
    .await?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(provider_status_error(status, "EMBEDDING_ERROR"));
    }
    let value = parse_provider_json(&text, "EMBEDDING_ERROR")?;
    let empty_rows = Vec::new();
    let data = value
        .get("data")
        .and_then(Value::as_array)
        .unwrap_or(&empty_rows);
    let mut rows: Vec<(usize, Vec<f32>)> = data
        .iter()
        .filter_map(|row| {
            let index = row.get("index").and_then(Value::as_u64)? as usize;
            let embedding = row
                .get("embedding")?
                .as_array()?
                .iter()
                .filter_map(|value| value.as_f64().map(|number| number as f32))
                .collect();
            Some((index, embedding))
        })
        .collect();
    rows.sort_by_key(|row| row.0);
    if rows.len() != inputs.len() {
        return Err(AgentError::new(
            StatusCode::BAD_GATEWAY,
            "Embedding API returned an invalid payload.",
            "EMBEDDING_ERROR",
        ));
    }
    Ok(rows.into_iter().map(|row| row.1).collect())
}

fn lexical_score(query_tokens: &HashSet<String>, chunk: &Chunk, state: &AgentState) -> f64 {
    let mut score = 0.0;
    for token in query_tokens {
        if let Some(&frequency) = chunk.terms.get(token) {
            let document_frequency = *state.df.get(token).unwrap_or(&0) as f64;
            let idf = ((state.chunks.len() as f64 - document_frequency + 0.5)
                / (document_frequency + 0.5)
                + 1.0)
                .ln();
            let denominator =
                frequency as f64 + 1.5 * (0.25 + 0.75 * chunk.term_count as f64 / state.avgdl);
            score += idf * (frequency as f64 * 2.5) / denominator;
        }
    }
    score * (0.85 + 0.15 * chunk.weight)
}

fn cosine(left: &[f32], right: &[f32]) -> f64 {
    let length = left.len().min(right.len());
    let mut dot = 0.0f64;
    let mut left_norm = 0.0f64;
    let mut right_norm = 0.0f64;
    for index in 0..length {
        let a = left[index] as f64;
        let b = right[index] as f64;
        dot += a * b;
        left_norm += a * a;
        right_norm += b * b;
    }
    if left_norm == 0.0 || right_norm == 0.0 {
        0.0
    } else {
        dot / (left_norm.sqrt() * right_norm.sqrt())
    }
}

fn clip(text: &str, maximum: usize) -> String {
    let characters: Vec<char> = text.chars().collect();
    if characters.len() <= maximum {
        return text.to_string();
    }
    let mut clipped: String = characters[..maximum].iter().collect();
    clipped.push_str("\n[truncated]");
    clipped
}

fn language_name(code: &str) -> &'static str {
    match code {
        "bn" => "Bangla",
        "es" => "Spanish",
        "ar" => "Arabic",
        "hi" => "Hindi",
        "zh" => "Chinese",
        "ja" => "Japanese",
        "ko" => "Korean",
        _ => "English",
    }
}

fn build_context(passages: &[Passage], limit: usize) -> String {
    let mut blocks = Vec::new();
    let mut used = 0usize;
    for passage in passages {
        let block = format!(
            "[{}] {} ({}:{}-{})\n{}",
            passage.id,
            passage.label,
            passage.path,
            passage.line_start,
            passage.line_end,
            passage.text
        );
        if used + block.chars().count() > limit {
            break;
        }
        used += block.chars().count() + 2;
        blocks.push(block);
    }
    if blocks.is_empty() {
        "No SDK passages matched this request.".to_string()
    } else {
        blocks.join("\n\n")
    }
}

fn build_messages(
    payload: &AgentRequest,
    passages: &[Passage],
    context_limit: usize,
    target: &str,
) -> Vec<Value> {
    let transcript = if payload.history.is_empty() {
        "None.".to_string()
    } else {
        // Keep the most recent turns: the chat grows at the end.
        payload
            .history
            .iter()
            .rev()
            .take(8)
            .collect::<Vec<&HistoryItem>>()
            .into_iter()
            .rev()
            .map(|item| {
                let role = if item.role == "user" { "User" } else { "Agent" };
                format!("{}: {}", role, clip(&item.content, 1200))
            })
            .collect::<Vec<String>>()
            .join("\n")
    };
    let tool_brief = if payload.agentic {
        AGENTIC_BRIEF
    } else {
        "Tool use is disabled for this request."
    };
    let tool_key = if payload.agentic {
        ", tool_calls (array)"
    } else {
        ""
    };
    let system = format!(
        "You are the Lumex Vibe Coding Agent embedded in Lumex IDE Studio.\n{}\n{}\nGround every claim and every symbol in RETRIEVED SDK CONTEXT and in the VERIFIED SDK PROFILE. If a fact is not in either, say it is uncertain instead of inventing it.\nGenerate complete runnable Edition 2.0 .lumex files, not fragments, unless the user asks for a fragment. Use explicit types, 4-space indentation-only blocks, 80-column style and no semicolons; reserve braces for collection/map literals, enum bodies, and current-core match arms. Include a fn main() entry point.\nWhen code is requested, first write it, then mentally validate it against the SDK compiler rules and fix obvious diagnostics before returning.\nAnswer in {}.\nReturn only one JSON object with exactly these keys: reply (string), suggested_code (string, raw .lumex source or empty), symbols_used (array of strings){}.\nDo not wrap the JSON in markdown fences and do not put code fences inside suggested_code.",
        CODING_BRIEF,
        tool_brief,
        language_name(&payload.language),
        tool_key
    );
    let user = format!(
        "QUESTION:\n{}\n\nTARGET PLATFORM:\n{}\n\nRECENT CONVERSATION:\n{}\n\nCURRENT EDITOR CODE:\n{}\n\nLSP DIAGNOSTICS:\n{}\n\nRETRIEVED SDK CONTEXT:\n{}",
        clip(&payload.prompt, 8000),
        clip(target, 80),
        transcript,
        clip(&payload.code, 16000),
        if payload.diagnostics.trim().is_empty() { "(none)".to_string() } else { clip(&payload.diagnostics, 4000) },
        build_context(passages, context_limit)
    );
    vec![
        json!({ "role": "system", "content": system }),
        json!({ "role": "user", "content": user }),
    ]
}

fn build_repair_messages(
    payload: &AgentRequest,
    passages: &[Passage],
    context_limit: usize,
    target: &str,
    code: &str,
    diagnostics: &str,
) -> Vec<Value> {
    let mut messages = build_messages(payload, passages, context_limit, target);
    messages.push(json!({
        "role": "user",
        "content": format!(
            "The previous suggested_code failed Lumex SDK compilation. Return the same JSON schema with a corrected COMPLETE .lumex file.\nPREVIOUS CODE:\n{}\nSDK DIAGNOSTICS:\n{}\nPreserve the user's requested behavior and do not explain the repair outside the JSON reply field.",
            clip(code, 20000),
            clip(diagnostics, 6000)
        )
    }));
    messages
}

fn validate_code(code: &str, target: &str) -> Value {
    let result = compiler::compile_project(code, &HashMap::new(), target);
    let diagnostics = result
        .diagnostics
        .iter()
        .map(|item| json!(clip(item, 1000)))
        .collect::<Vec<Value>>();
    json!({
        "ran": true,
        "success": result.success,
        "target": target,
        "diagnostics": diagnostics,
        "execution_output": clip(&result.execution_output, 2000),
        "ast_nodes": result.ast_nodes,
        "native_codegen_status": result.native_codegen_status,
        "attempts": 1
    })
}

fn brace_function_bodies(code: &str) -> String {
    let mut output: Vec<String> = Vec::new();
    let mut open = false;
    for raw in code.lines() {
        let trimmed = raw.trim();
        let is_declaration = trimmed.starts_with("pub fn ")
            || trimmed.starts_with("fn ")
            || trimmed.starts_with("pubx fnx ")
            || trimmed.starts_with("fnx ");
        let needs_brace = is_declaration && !trimmed.ends_with('{');
        if open && is_declaration {
            output.push("}".to_string());
            open = false;
        }
        if needs_brace {
            output.push(format!("{} {{", raw.trim_end()));
            open = true;
        } else {
            output.push(raw.to_string());
        }
    }
    if open {
        output.push("}".to_string());
    }
    output.join("\n")
}

fn local_repair_code(code: &str, target: &str) -> Option<String> {
    let cleaned = code
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.starts_with("module ") && !trimmed.starts_with("import ")
        })
        .collect::<Vec<&str>>()
        .join("\n");
    let braced = brace_function_bodies(&cleaned);
    let app_name = cleaned
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with("module ") {
                trimmed
                    .trim_start_matches("module ")
                    .split('.')
                    .last()
                    .map(|part| part.to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "Lumex".to_string())
        .replace('"', "");
    let minimal = format!(
        "fn main() -> Void {{\n  print(\"{} started on \" + lx_platform_name())\n}}\n",
        app_name
    );
    let mut candidates = vec![braced.clone()];
    candidates.push(braced.replace("    let ", "    fixv "));
    candidates.push(cleaned);
    candidates.push(minimal);
    for candidate in candidates {
        if candidate.trim().is_empty() {
            continue;
        }
        if validate_code(&candidate, target)
            .get("success")
            .and_then(Value::as_bool)
            == Some(true)
        {
            return Some(candidate);
        }
    }
    None
}

fn strip_fences(text: &str) -> String {
    let mut value = text.trim();
    if value.starts_with("```") {
        value = &value[3..];
        if value.starts_with("json") {
            value = &value[4..];
        }
        value = value.trim_start();
        if value.ends_with("```") {
            value = &value[..value.len() - 3];
        }
    }
    value.trim().to_string()
}

fn extract_code_fence(text: &str) -> String {
    let mut value = text.trim();
    if let Some(index) = value.find("```") {
        value = &value[index + 3..];
    } else {
        return String::new();
    }
    if value.starts_with("lumex") {
        value = &value[5..];
    }
    value = value.trim_start();
    if let Some(index) = value.find("```") {
        value = &value[..index];
    }
    value.trim().to_string()
}

fn extract_symbols(code: &str) -> Vec<String> {
    let mut symbols = Vec::new();
    for token in tokenize(code) {
        if token.starts_with("lx_") && !symbols.contains(&token) {
            symbols.push(token);
        }
    }
    for keyword in [
        "module",
        "import",
        "let",
        "state",
        "pub fn",
        "quantum fn",
        "struct",
        "contract",
        "store",
        "screen",
        "ui",
    ] {
        if code.contains(keyword) && !symbols.iter().any(|symbol| symbol == keyword) {
            symbols.push(keyword.to_string());
        }
    }
    symbols.truncate(24);
    symbols
}

fn sse_event(value: &Value) -> String {
    format!("data: {}\n\n", value)
}

/// One line for the chat's tool activity: "<tool> <target> (ok|failed)". Quotes and newlines are
/// replaced so the line stays safe inside the JSON the IDE parses.
fn describe_tool_result(call: &ToolCall, result: &Value) -> String {
    let target = ["path", "from", "query", "command"]
        .iter()
        .find_map(|key| call.args.get(*key).and_then(Value::as_str))
        .unwrap_or("")
        .chars()
        .take(120)
        .collect::<String>()
        .replace(['"', '\n', '\r'], " ");
    let ok = result.get("success").and_then(Value::as_bool).unwrap_or(false);
    format!(
        "{} {} ({})",
        call.tool.trim(),
        target.trim(),
        if ok { "ok" } else { "failed" }
    )
}

fn arg_string(args: &Value, key: &str) -> Result<String, AgentError> {
    args.get(key)
        .and_then(Value::as_str)
        .map(|value| value.trim().to_string())
        .ok_or_else(|| {
            AgentError::new(
                StatusCode::BAD_REQUEST,
                format!("Missing tool argument '{}'.", key),
                "TOOL_ARGUMENT_MISSING",
            )
        })
}

fn safe_workspace_path(root: &Path, raw: &str) -> Result<PathBuf, AgentError> {
    let normalized = raw.trim().replace('\\', "/");
    if normalized.is_empty() || normalized.starts_with('/') || normalized.contains(':') {
        return Err(AgentError::new(
            StatusCode::BAD_REQUEST,
            format!("Unsafe workspace path '{}'.", raw),
            "UNSAFE_PATH",
        ));
    }
    let denied = [
        ".git",
        "node_modules",
        "target",
        "dist-web",
        "dist-electron",
        "data",
    ];
    let segments: Vec<&str> = normalized.split('/').collect();
    if segments.iter().any(|segment| {
        *segment == ".."
            || denied.contains(segment)
            || segment.starts_with(".env")
            || *segment == ".lumex-agent-index.json"
            || *segment == ".lumex-agent-usage.json"
    }) {
        return Err(AgentError::new(
            StatusCode::BAD_REQUEST,
            format!("Path '{}' is outside the editable workspace.", raw),
            "UNSAFE_PATH",
        ));
    }
    let path = root.join(&normalized);
    if !path.starts_with(root) {
        return Err(AgentError::new(
            StatusCode::BAD_REQUEST,
            format!("Path '{}' is outside the editable workspace.", raw),
            "UNSAFE_PATH",
        ));
    }
    Ok(path)
}

fn ensure_writable(path: &Path) -> Result<(), AgentError> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if name == ".gitignore" {
        return Ok(());
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_lowercase();
    let allowed = [
        "lumex", "md", "rs", "js", "html", "css", "json", "txt", "toml", "yml", "yaml",
    ];
    if !allowed.contains(&extension.as_str()) {
        return Err(AgentError::new(
            StatusCode::BAD_REQUEST,
            format!("Refusing to write unsupported file type '.{}'.", extension),
            "UNSUPPORTED_FILE",
        ));
    }
    Ok(())
}

fn read_workspace_file(path: &Path) -> Result<String, AgentError> {
    let metadata = fs::metadata(path).map_err(|error| {
        AgentError::new(
            StatusCode::BAD_REQUEST,
            error.to_string(),
            "FILE_READ_ERROR",
        )
    })?;
    if metadata.len() > 512000 {
        return Err(AgentError::new(
            StatusCode::BAD_REQUEST,
            "File is too large to edit.",
            "FILE_TOO_LARGE",
        ));
    }
    fs::read_to_string(path).map_err(|error| {
        AgentError::new(
            StatusCode::BAD_REQUEST,
            error.to_string(),
            "FILE_READ_ERROR",
        )
    })
}

fn write_workspace_file(path: &Path, content: &str) -> Result<(), AgentError> {
    ensure_writable(path)?;
    if content.chars().count() > 200000 {
        return Err(AgentError::new(
            StatusCode::BAD_REQUEST,
            "Generated file is too large.",
            "FILE_TOO_LARGE",
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            AgentError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                error.to_string(),
                "FILE_WRITE_ERROR",
            )
        })?;
    }
    fs::write(path, content).map_err(|error| {
        AgentError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            error.to_string(),
            "FILE_WRITE_ERROR",
        )
    })
}

fn search_workspace_files(root: &Path, query: &str) -> Result<Vec<String>, AgentError> {
    let needle = query.to_lowercase();
    let mut stack = vec![root.to_path_buf()];
    let mut matches = Vec::new();
    let mut visited = 0usize;
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            visited += 1;
            if visited > 800 || matches.len() >= 40 {
                break;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if !name.starts_with('.')
                    && ![
                        "node_modules",
                        "target",
                        "dist-web",
                        "dist-electron",
                        "data",
                    ]
                    .contains(&name.as_str())
                {
                    stack.push(path);
                }
                continue;
            }
            if fs::metadata(&path)
                .map(|item| item.len())
                .unwrap_or(usize::MAX as u64)
                > 512000
            {
                continue;
            }
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(_) => continue,
            };
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            for (index, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&needle) {
                    matches.push(format!(
                        "{}:{}: {}",
                        relative,
                        index + 1,
                        clip(line.trim(), 240)
                    ));
                    if matches.len() >= 40 {
                        break;
                    }
                }
            }
        }
    }
    Ok(matches)
}

async fn run_verification_command(root: &Path, command: &str) -> Value {
    let parts: Vec<&str> = command.split_whitespace().collect();
    let program = parts.first().copied().unwrap_or("");
    let allowed_programs = ["cargo", "npm", "node", "git"];
    let blocked = [';', '|', '&', '>', '<', '$', '`'];
    if !allowed_programs.contains(&program)
        || parts
            .iter()
            .any(|part| part.chars().any(|character| blocked.contains(&character)))
    {
        return json!({ "success": false, "error": "Only safe verification commands are allowed: cargo, npm, node, git." });
    }
    let result = tokio::time::timeout(
        Duration::from_secs(90),
        Command::new(program)
            .args(&parts[1..])
            .current_dir(root)
            .output(),
    )
    .await;
    match result {
        Ok(Ok(output)) => json!({
            "success": output.status.success(),
            "command": command,
            "exit_code": output.status.code(),
            "stdout": clip(&String::from_utf8_lossy(&output.stdout), 8000),
            "stderr": clip(&String::from_utf8_lossy(&output.stderr), 4000)
        }),
        Ok(Err(error)) => json!({ "success": false, "error": error.to_string() }),
        Err(_) => json!({ "success": false, "error": "Command timed out after 90 seconds." }),
    }
}

async fn execute_tool(root: &Path, call: &ToolCall) -> Value {
    let tool = call.tool.trim().to_lowercase();
    let result = match tool.as_str() {
        "write_file" | "live_code" => {
            let raw_path = match arg_string(&call.args, "path") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let content = match arg_string(&call.args, "content") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let path = match safe_workspace_path(root, &raw_path) {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            match write_workspace_file(&path, &content) {
                Ok(()) => {
                    let relative = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    json!({ "tool": tool, "success": true, "path": relative, "editor_path": relative, "content": content, "message": format!("Wrote {}.", relative) })
                }
                Err(error) => {
                    json!({ "tool": tool, "success": false, "error": error.message, "path": raw_path })
                }
            }
        }
        "replace_in_file" => {
            let raw_path = match arg_string(&call.args, "path") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let find = match arg_string(&call.args, "find") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let replace = call
                .args
                .get("replace")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let path = match safe_workspace_path(root, &raw_path) {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            match read_workspace_file(&path).and_then(|text| {
                if !text.contains(&find) {
                    return Err(AgentError::new(
                        StatusCode::BAD_REQUEST,
                        "Replacement target was not found.",
                        "REPLACE_NOT_FOUND",
                    ));
                }
                let updated = text.replace(&find, &replace);
                write_workspace_file(&path, &updated).map(|_| updated)
            }) {
                Ok(content) => {
                    let relative = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    json!({ "tool": tool, "success": true, "path": relative, "editor_path": relative, "content": content, "message": format!("Replaced text in {}.", relative) })
                }
                Err(error) => {
                    json!({ "tool": tool, "success": false, "error": error.message, "path": raw_path })
                }
            }
        }
        "read_file" => {
            let raw_path = match arg_string(&call.args, "path") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            match safe_workspace_path(root, &raw_path) {
                Ok(path) => match fs::read_to_string(&path) {
                    Ok(text) => {
                        let total = text.chars().count();
                        let content: String = text.chars().take(24000).collect();
                        json!({ "tool": tool, "success": true, "path": raw_path, "content": content, "truncated": total > 24000, "message": format!("Read {} character(s).", total) })
                    }
                    Err(error) => {
                        json!({ "tool": tool, "success": false, "error": error.to_string(), "path": raw_path })
                    }
                },
                Err(error) => json!({ "tool": tool, "success": false, "error": error.message }),
            }
        }
        "list_files" => {
            let raw_path = call
                .args
                .get("path")
                .and_then(Value::as_str)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| ".".to_string());
            match safe_workspace_path(root, &raw_path) {
                Ok(path) => match fs::read_dir(&path) {
                    Ok(entries) => {
                        let mut names: Vec<String> = entries
                            .flatten()
                            .map(|entry| {
                                let name = entry.file_name().to_string_lossy().to_string();
                                if entry.path().is_dir() {
                                    format!("{name}/")
                                } else {
                                    name
                                }
                            })
                            .collect();
                        names.sort();
                        names.truncate(200);
                        json!({ "tool": tool, "success": true, "path": raw_path, "entries": names, "message": format!("{} entr(ies).", names.len()) })
                    }
                    Err(error) => {
                        json!({ "tool": tool, "success": false, "error": error.to_string(), "path": raw_path })
                    }
                },
                Err(error) => json!({ "tool": tool, "success": false, "error": error.message }),
            }
        }
        "search_files" => {
            let query = match arg_string(&call.args, "query") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            match search_workspace_files(root, &query) {
                Ok(matches) => {
                    json!({ "tool": tool, "success": true, "query": query, "matches": matches, "message": format!("{} match(es).", matches.len()) })
                }
                Err(error) => json!({ "tool": tool, "success": false, "error": error.message }),
            }
        }
        "move_file" | "rename_file" => {
            let from_raw = match arg_string(&call.args, "from") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let to_raw = match arg_string(&call.args, "to") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let from = match safe_workspace_path(root, &from_raw) {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let to = match safe_workspace_path(root, &to_raw) {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            if let Some(parent) = to.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match fs::rename(&from, &to) {
                Ok(()) => {
                    let content = fs::read_to_string(&to).unwrap_or_default();
                    json!({ "tool": tool, "success": true, "from": from_raw, "to": to_raw, "content": content, "editor_path": to_raw, "message": format!("Moved {} to {}.", from_raw, to_raw) })
                }
                Err(error) => json!({ "tool": tool, "success": false, "error": error.to_string() }),
            }
        }
        "delete_file" => {
            let raw_path = match arg_string(&call.args, "path") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let path = match safe_workspace_path(root, &raw_path) {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            match fs::remove_file(&path) {
                Ok(()) => {
                    json!({ "tool": tool, "success": true, "path": raw_path, "message": format!("Deleted {}.", raw_path) })
                }
                Err(error) => json!({ "tool": tool, "success": false, "error": error.to_string() }),
            }
        }
        "run_command" => {
            let command = match arg_string(&call.args, "command") {
                Ok(value) => value,
                Err(error) => {
                    return json!({ "tool": tool, "success": false, "error": error.message })
                }
            };
            let mut result = run_verification_command(root, &command).await;
            if let Some(object) = result.as_object_mut() {
                object.insert("tool".to_string(), json!(tool));
            }
            return result;
        }
        _ => {
            json!({ "tool": tool, "success": false, "error": format!("Unknown tool '{}'.", tool) })
        }
    };
    result
}

async fn stream_text(text: &str, tx: &mpsc::UnboundedSender<String>) {
    let chars: Vec<char> = text.chars().collect();
    for chunk in chars.chunks(72) {
        let piece: String = chunk.iter().collect();
        let _ = tx.send(sse_event(&json!({ "type": "delta", "text": piece })));
        tokio::time::sleep(Duration::from_millis(8)).await;
    }
}

fn parse_response_full(content: &str) -> (String, String, Vec<String>, Vec<ToolCall>) {
    let cleaned = strip_fences(content);
    let parsed: Value = match serde_json::from_str(&cleaned) {
        Ok(value) => value,
        Err(_) => {
            let code = extract_code_fence(content);
            let reply = if content.trim().is_empty() {
                "The AI provider returned an empty response.".to_string()
            } else {
                content.trim().to_string()
            };
            return (reply, code.clone(), extract_symbols(&code), Vec::new());
        }
    };
    let reply = parsed
        .get("reply")
        .and_then(Value::as_str)
        .or_else(|| parsed.get("answer").and_then(Value::as_str))
        .unwrap_or("Done.")
        .to_string();
    let suggested = parsed
        .get("suggested_code")
        .and_then(Value::as_str)
        .or_else(|| parsed.get("code").and_then(Value::as_str))
        .unwrap_or("")
        .chars()
        .take(40000)
        .collect::<String>();
    let empty_symbols = Vec::new();
    let mut symbols: Vec<String> = parsed
        .get("symbols_used")
        .and_then(Value::as_array)
        .unwrap_or(&empty_symbols)
        .iter()
        .filter_map(|value| value.as_str().map(|symbol| symbol.to_string()))
        .take(24)
        .collect();
    if symbols.is_empty() {
        symbols = extract_symbols(&suggested);
    }
    let empty_calls = Vec::new();
    let tool_calls = parsed
        .get("tool_calls")
        .and_then(Value::as_array)
        .unwrap_or(&empty_calls)
        .iter()
        .filter_map(|value| serde_json::from_value::<ToolCall>(value.clone()).ok())
        .filter(|call| !call.tool.trim().is_empty())
        .take(8)
        .collect::<Vec<ToolCall>>();
    (reply, suggested, symbols, tool_calls)
}

fn parse_response(content: &str) -> (String, String, Vec<String>) {
    let (reply, suggested, symbols, _) = parse_response_full(content);
    (reply, suggested, symbols)
}

pub async fn status_handler(State(state): State<Arc<Mutex<AgentState>>>) -> Response {
    let state = state.lock().await;
    let mut result = state.status();
    if let Some(object) = result.as_object_mut() {
        object.insert("success".to_string(), json!(true));
    }
    Json(result).into_response()
}

pub async fn refresh_catalog_handler(State(state): State<Arc<Mutex<AgentState>>>) -> Response {
    let fetched = fetch_provider_catalog().await;
    let (root, configured_providers, timeout_ms, mut catalog, mut errors) = {
        let guard = state.lock().await;
        let configured = guard
            .config
            .providers
            .iter()
            .filter(|provider| !provider.api_key.is_empty() && !provider.base_url.is_empty())
            .cloned()
            .collect::<Vec<Provider>>();
        match fetched {
            Ok(catalog) => (
                guard.root.clone(),
                configured,
                guard.config.timeout_ms,
                catalog,
                Vec::new(),
            ),
            Err(error) => (
                guard.root.clone(),
                configured,
                guard.config.timeout_ms,
                guard.catalog.clone(),
                vec![error.message],
            ),
        }
    };
    errors.extend(refresh_live_models(&mut catalog, &configured_providers, timeout_ms).await);
    let mut guard = state.lock().await;
    if let Err(write_error) = save_catalog(&root, &catalog) {
        errors.push(write_error.message);
    }
    guard.catalog = catalog;
    guard.catalog_error = errors.join("; ");
    let dotenv = load_dotenv(&guard.root);
    guard.config = config_from(&dotenv, &guard.catalog);
    let mut result = guard.status();
    if let Some(object) = result.as_object_mut() {
        object.insert("success".to_string(), json!(true));
    }
    Json(result).into_response()
}

pub async fn set_provider_handler(
    State(state): State<Arc<Mutex<AgentState>>>,
    Json(payload): Json<ProviderSelectRequest>,
) -> Response {
    let mut guard = state.lock().await;
    match guard.select_provider(&payload) {
        Ok(mut result) => {
            if let Some(object) = result.as_object_mut() {
                object.insert("success".to_string(), json!(true));
            }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

pub async fn set_model_handler(
    State(state): State<Arc<Mutex<AgentState>>>,
    Json(payload): Json<ModelConfigRequest>,
) -> Response {
    let mut guard = state.lock().await;
    match guard.update_model_config(&payload) {
        Ok(mut result) => {
            if let Some(object) = result.as_object_mut() {
                object.insert("success".to_string(), json!(true));
            }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

pub async fn set_models_handler(
    State(state): State<Arc<Mutex<AgentState>>>,
    Json(payload): Json<ModelBatchRequest>,
) -> Response {
    let mut guard = state.lock().await;
    match guard.update_models_config(&payload) {
        Ok(mut result) => {
            if let Some(object) = result.as_object_mut() {
                object.insert("success".to_string(), json!(true));
            }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

pub async fn initialize_handler(
    State(state): State<Arc<Mutex<AgentState>>>,
    Json(payload): Json<InitializeRequest>,
) -> Response {
    let mut guard = state.lock().await;
    match guard.initialize(&payload) {
        Ok(mut result) => {
            if let Some(object) = result.as_object_mut() {
                object.insert("success".to_string(), json!(true));
            }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

pub async fn set_key_handler(
    State(state): State<Arc<Mutex<AgentState>>>,
    Json(payload): Json<ApiKeyRequest>,
) -> Response {
    let mut guard = state.lock().await;
    match guard.update_api_key(&payload) {
        Ok(mut result) => {
            if let Some(object) = result.as_object_mut() {
                object.insert("success".to_string(), json!(true));
            }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

pub async fn usage_handler(State(state): State<Arc<Mutex<AgentState>>>) -> Response {
    let guard = state.lock().await;
    let mut result = guard.usage_status();
    if let Some(object) = result.as_object_mut() {
        object.insert("success".to_string(), json!(true));
    }
    Json(result).into_response()
}

pub async fn reset_usage_handler(State(state): State<Arc<Mutex<AgentState>>>) -> Response {
    let mut guard = state.lock().await;
    guard.reset_usage();
    let mut result = guard.usage_status();
    if let Some(object) = result.as_object_mut() {
        object.insert("success".to_string(), json!(true));
    }
    Json(result).into_response()
}

pub async fn reindex_handler(State(state): State<Arc<Mutex<AgentState>>>) -> Response {
    let mut guard = state.lock().await;
    match AgentState::new() {
        Ok(mut fresh) => {
            if let Some(provider) = fresh.config.embedding_config() {
                let client = match Client::builder()
                    .timeout(Duration::from_millis(fresh.config.timeout_ms))
                    .build()
                {
                    Ok(client) => client,
                    Err(error) => return AgentError::from(error).into_response(),
                };
                if fresh.ensure_embeddings(&client, &provider).await.is_err() {
                    fresh
                        .chunks
                        .iter_mut()
                        .for_each(|chunk| chunk.embedding = None);
                }
            }
            *guard = fresh;
            let mut result = guard.status();
            if let Some(object) = result.as_object_mut() {
                object.insert("success".to_string(), json!(true));
            }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

pub async fn ask_stream_handler(
    State(state): State<Arc<Mutex<AgentState>>>,
    Json(payload): Json<AgentRequest>,
) -> Response {
    let (tx, rx) = mpsc::unbounded_channel::<String>();
    tokio::spawn(async move {
        let mut guard = state.lock().await;
        if let Err(error) = guard.ask_stream(payload, tx.clone()).await {
            let _ = tx.send(sse_event(&json!({
                "type": "error",
                "error": error.message,
                "code": error.code
            })));
        }
    });
    let stream = unfold(rx, |mut rx| async move {
        rx.recv().await.map(|event| {
            (
                Ok::<Bytes, std::convert::Infallible>(Bytes::from(event)),
                rx,
            )
        })
    });
    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/event-stream"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    headers.insert(header::CONNECTION, HeaderValue::from_static("keep-alive"));
    headers.insert("x-accel-buffering", HeaderValue::from_static("no"));
    (headers, Body::from_stream(stream)).into_response()
}

pub async fn ask_handler(
    State(state): State<Arc<Mutex<AgentState>>>,
    Json(payload): Json<AgentRequest>,
) -> Response {
    let mut guard = state.lock().await;
    // The same tool-running path as the stream; progress events go nowhere because nobody listens.
    let (tx, _rx) = mpsc::unbounded_channel::<String>();
    match guard.ask_stream(payload, tx).await {
        Ok(mut result) => {
            if let Some(object) = result.as_object_mut() {
                object.insert("success".to_string(), json!(true));
            }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

#[cfg(test)]
mod agent_tests {
    use super::*;

    #[test]
    fn parses_provider_catalog_from_models_dev_shape() {
        let payload = json!({
            "mistral": {
                "name": "Mistral",
                "env": ["MISTRAL_API_KEY"],
                "api": "https://api.mistral.ai/v1/",
                "models": {
                    "mistral-large-latest": { "name": "Mistral Large", "last_updated": "2026-01-01" },
                    "mistral-small-latest": { "name": "Mistral Small", "release_date": "2025-12-01" }
                }
            }
        });
        let catalog = parse_provider_catalog(&payload, "test");
        assert_eq!(catalog.providers.len(), 1);
        assert_eq!(catalog.providers[0].id, "mistral");
        assert_eq!(catalog.providers[0].api, "https://api.mistral.ai/v1");
        assert_eq!(catalog.providers[0].models.len(), 2);
        assert_eq!(catalog.providers[0].models[0].id, "mistral-large-latest");
    }

    #[test]
    fn collects_comma_separated_and_numbered_api_keys() {
        let mut dotenv = HashMap::new();
        dotenv.insert("LUMEX_AI_OPENAI_API_KEY".to_string(), "k1, k2".to_string());
        dotenv.insert("LUMEX_AI_OPENAI_API_KEY_3".to_string(), "k3".to_string());
        dotenv.insert("LUMEX_AI_OPENAI_API_KEYS".to_string(), "k2,k4".to_string());
        assert_eq!(
            api_key_values(&dotenv, "openai", &[]),
            vec!["k1", "k2", "k4", "k3"]
        );
    }

    #[test]
    fn dynamic_provider_env_vars_follow_provider_id() {
        let (key, model, base, embedding) = provider_env_vars("mistral-nemo");
        assert_eq!(key, "LUMEX_AI_MISTRAL_NEMO_API_KEY");
        assert_eq!(model, "LUMEX_AI_MISTRAL_NEMO_MODEL");
        assert_eq!(base, "LUMEX_AI_MISTRAL_NEMO_BASE_URL");
        assert_eq!(embedding, "LUMEX_AI_MISTRAL_NEMO_EMBEDDING_MODEL");
    }

    #[test]
    fn config_auto_selects_configured_discovered_provider() {
        let mut dotenv = HashMap::new();
        dotenv.insert("LUMEX_AI_PROVIDER".to_string(), "openai".to_string());
        dotenv.insert(
            "LUMEX_AI_INITIALIZED_PROVIDERS".to_string(),
            "mistral".to_string(),
        );
        dotenv.insert(
            "LUMEX_AI_MISTRAL_API_KEY".to_string(),
            "test-key".to_string(),
        );
        let catalog = ProviderCatalogFile {
            source: "test".to_string(),
            fetched_at: 1,
            providers: vec![CatalogProvider {
                id: "mistral".to_string(),
                name: "Mistral".to_string(),
                env: vec!["MISTRAL_API_KEY".to_string()],
                api: "https://api.mistral.ai/v1".to_string(),
                models: vec![CatalogModel {
                    id: "mistral-large-latest".to_string(),
                    name: "Mistral Large".to_string(),
                    updated: "2026-01-01".to_string(),
                    free: false,
                    use_cases: vec!["text".to_string()],
                }],
            }],
            live_models: HashMap::new(),
        };
        let config = config_from(&dotenv, &catalog);
        assert_eq!(config.provider, "mistral");
        let provider = config
            .providers
            .iter()
            .find(|provider| provider.id == "mistral")
            .unwrap();
        assert_eq!(provider.model, "mistral-large-latest");
        assert_eq!(provider.api_key, "test-key");
    }

    #[test]
    fn parses_live_model_lists_by_provider_kind() {
        let openai = parse_live_models(
            ProviderKind::OpenAICompatible,
            r#"{"data":[{"id":"gpt-5"},{"id":"text-embedding-3-small"}]}"#,
        );
        assert_eq!(openai, vec!["gpt-5", "text-embedding-3-small"]);
        let gemini = parse_live_models(
            ProviderKind::Gemini,
            r#"{"models":[{"name":"models/gemini-3-flash","supportedGenerationMethods":["generateContent"]},{"name":"models/embedding-001","supportedGenerationMethods":["embedContent"]}]}"#,
        );
        assert_eq!(gemini, vec!["gemini-3-flash"]);
    }

    #[test]
    fn upstream_4xx_and_5xx_errors_are_retryable() {
        let rate_limit =
            provider_status_error(reqwest::StatusCode::TOO_MANY_REQUESTS, "AI_PROVIDER_ERROR");
        let server_error = provider_status_error(
            reqwest::StatusCode::INTERNAL_SERVER_ERROR,
            "AI_PROVIDER_ERROR",
        );
        let auth_error =
            provider_status_error(reqwest::StatusCode::UNAUTHORIZED, "AI_PROVIDER_ERROR");
        assert!(rate_limit.is_retryable());
        assert!(server_error.is_retryable());
        assert!(!auth_error.is_retryable());
        assert_eq!(auth_error.upstream_status, Some(401));
    }
}
