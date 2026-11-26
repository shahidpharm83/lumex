use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::sync::Mutex;

const INDEX_VERSION: u32 = 3;
const MAX_CHUNK_CHARS: usize = 1400;

#[derive(Clone, Debug)]
pub struct Config {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub embedding_model: String,
    pub embeddings: String,
    pub timeout_ms: u64,
    pub top_k: usize,
    pub context_chars: usize,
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
struct HistoryItem {
    role: String,
    content: String,
}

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
    embedding_model: String,
    chunks: Vec<CachedEmbedding>,
}

pub struct AgentState {
    config: Config,
    root: PathBuf,
    source_hash: String,
    cache_path: PathBuf,
    chunks: Vec<Chunk>,
    df: HashMap<String, usize>,
    avgdl: f64,
}

#[derive(Debug)]
pub struct AgentError {
    status: StatusCode,
    message: String,
    code: &'static str,
}

impl AgentError {
    fn new(status: StatusCode, message: impl Into<String>, code: &'static str) -> Self {
        Self { status, message: message.into(), code }
    }
}

impl IntoResponse for AgentError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "success": false, "error": self.message, "code": self.code }))).into_response()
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
        let status = if error.is_timeout() { StatusCode::GATEWAY_TIMEOUT } else { StatusCode::BAD_GATEWAY };
        Self::new(status, format!("AI provider request failed: {}", error), "AI_PROVIDER_ERROR")
    }
}

fn sources() -> [SourceSpec; 4] {
    [
        SourceSpec { key: "spec-v11", file: "Lumex_sdk_version_2.txt", label: "Lumex v11 master specification", weight: 1.3, max_chunks: 260 },
        SourceSpec { key: "rust-profile", file: "sdk-rust/README.md", label: "Rust SDK core profile", weight: 1.25, max_chunks: 32 },
        SourceSpec { key: "v11-example", file: "main.lumex", label: "Normative v11 entry example", weight: 1.5, max_chunks: 6 },
        SourceSpec { key: "compiler-core", file: "sdk-rust/src/compiler.rs", label: "Rust compiler implementation", weight: 0.5, max_chunks: 60 },
    ]
}

fn load_dotenv(root: &Path) -> HashMap<String, String> {
    let mut values = HashMap::new();
    let path = root.join(".env");
    let text = match fs::read_to_string(path) { Ok(text) => text, Err(_) => return values };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') { continue; }
        let separator = match trimmed.find('=') { Some(index) => index, None => continue };
        let key = trimmed[..separator].trim();
        if !key.starts_with("LUMEX_AI_") { continue; }
        let mut value = trimmed[separator + 1..].trim().to_string();
        if (value.starts_with('"') && value.ends_with('"')) || (value.starts_with('\'') && value.ends_with('\'')) {
            value = value[1..value.len() - 1].to_string();
        }
        values.insert(key.to_string(), value);
    }
    values
}

fn read_var(dotenv: &HashMap<String, String>, key: &str, default: &str) -> String {
    let from_process = std::env::var(key).unwrap_or_default();
    let value = if from_process.is_empty() {
        dotenv.get(key).cloned().unwrap_or_default()
    } else {
        from_process
    };
    if value.is_empty() { default.to_string() } else { value }
}

fn clamp_usize(value: String, min: usize, max: usize) -> usize {
    value.parse::<usize>().unwrap_or(min).clamp(min, max)
}

fn clamp_u64(value: String, min: u64, max: u64) -> u64 {
    value.parse::<u64>().unwrap_or(min).clamp(min, max)
}

fn config_from(dotenv: &HashMap<String, String>) -> Config {
    Config {
        api_key: read_var(dotenv, "LUMEX_AI_API_KEY", ""),
        base_url: read_var(dotenv, "LUMEX_AI_BASE_URL", "https://api.openai.com/v1").trim_end_matches('/').to_string(),
        model: read_var(dotenv, "LUMEX_AI_MODEL", "gpt-4o-mini"),
        embedding_model: read_var(dotenv, "LUMEX_AI_EMBEDDING_MODEL", "text-embedding-3-small"),
        embeddings: read_var(dotenv, "LUMEX_AI_EMBEDDINGS", "auto").to_lowercase(),
        timeout_ms: clamp_u64(read_var(dotenv, "LUMEX_AI_TIMEOUT_MS", "30000"), 5000, 180000),
        top_k: clamp_usize(read_var(dotenv, "LUMEX_AI_TOP_K", "6"), 1, 12),
        context_chars: clamp_usize(read_var(dotenv, "LUMEX_AI_CONTEXT_CHARS", "12000"), 2000, 30000),
    }
}

fn resolve_root() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(value) = std::env::var("LUMEX_SDK_ROOT") { candidates.push(PathBuf::from(value)); }
    if let Ok(value) = std::env::current_dir() { candidates.push(value); }
    candidates.push(PathBuf::from(".."));
    candidates.push(PathBuf::from("../.."));
    for candidate in candidates {
        if candidate.join("Lumex_sdk_version_2.txt").exists() { return candidate; }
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
        "the" | "and" | "for" | "with" | "that" | "this" | "from" | "are" | "was" | "were" | "will" | "your" | "you" | "our"
            | "how" | "what" | "when" | "where" | "why" | "can" | "should" | "would" | "could" | "into" | "about" | "have" | "has"
            | "had" | "but" | "not" | "any" | "all" | "use" | "using" | "write" | "make" | "build" | "create" | "code" | "example"
            | "lumex" | "sdk" | "language" | "function" | "functions" | "type" | "types" | "please" | "give" | "need" | "want"
            | "একটি" | "কিভাবে" | "কোড" | "লুমেক্স" | "ফাংশন" | "এবং" | "এক" | "সহ"
    )
}

fn flush_token(current: &mut String, tokens: &mut Vec<String>) {
    if current.is_empty() { return; }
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
            if current.chars().count() >= 64 { flush_token(&mut current, &mut tokens); }
        } else {
            flush_token(&mut current, &mut tokens);
        }
    }
    flush_token(&mut current, &mut tokens);

    let mut result = Vec::new();
    for token in tokens {
        if token.chars().count() < 2 || is_stop_word(&token) { continue; }
        result.push(token.clone());
        if token.starts_with("lx_") && token.len() > 3 { result.push(token[3..].to_string()); }
        if result.len() >= 5000 { break; }
    }
    result
}

fn make_chunk(buffer: &[String], start: usize, end: usize, spec: &SourceSpec, index: usize) -> Option<Chunk> {
    let text = buffer.join("\n").trim().to_string();
    if text.chars().count() <= 20 { return None; }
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
            if let Some(piece) = make_chunk(&buffer, start_line, index, spec, pieces.len()) { pieces.push(piece); }
            let overlap_start = buffer.len().saturating_sub(3);
            let overlap = buffer[overlap_start..].to_vec();
            start_line = index.saturating_sub(overlap.len()) + 1;
            size = overlap.iter().map(|item| item.chars().count() + 1).sum();
            buffer = overlap;
        }
        buffer.push((*line).to_string());
        size += line_size;
    }
    if let Some(piece) = make_chunk(&buffer, start_line, lines.len(), spec, pieces.len()) { pieces.push(piece); }
    pieces.truncate(spec.max_chunks);
    pieces
}

impl AgentState {
    pub fn new() -> Result<Self, AgentError> {
        let root = resolve_root();
        let dotenv = load_dotenv(&root);
        let config = config_from(&dotenv);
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
            return Err(AgentError::new(StatusCode::INTERNAL_SERVER_ERROR, "No Lumex SDK documents were available for indexing.", "INDEX_EMPTY"));
        }

        let source_hash = sha256_hex(&fingerprints.join("|"));
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut total_terms = 0usize;
        for chunk in chunks.iter_mut() {
            let mut terms = HashMap::new();
            for token in tokenize(&format!("{} {}", chunk.label, chunk.text)) {
                *terms.entry(token).or_insert(0) += 1;
            }
            for token in terms.keys() { *df.entry(token.clone()).or_insert(0) += 1; }
            chunk.term_count = terms.values().sum();
            total_terms += chunk.term_count;
            chunk.terms = terms;
        }
        let avgdl = total_terms as f64 / chunks.len().max(1) as f64;
        let cache_path = root.join(".lumex-agent-index.json");

        let mut state = Self { config, root, source_hash, cache_path, chunks, df, avgdl };
        state.load_cache();
        Ok(state)
    }

    fn load_cache(&mut self) {
        if self.config.embeddings == "off" { return; }
        let text = match fs::read_to_string(&self.cache_path) { Ok(text) => text, Err(_) => return };
        let cache: EmbeddingCache = match serde_json::from_str(&text) { Ok(cache) => cache, Err(_) => return };
        if cache.version != INDEX_VERSION || cache.source_hash != self.source_hash || cache.embedding_model != self.config.embedding_model { return; }
        let by_id: HashMap<String, Vec<f32>> = cache.chunks.into_iter().map(|item| (item.id, item.embedding)).collect();
        for chunk in self.chunks.iter_mut() {
            if let Some(embedding) = by_id.get(&chunk.id) { chunk.embedding = Some(embedding.clone()); }
        }
    }

    fn save_cache(&self) -> Result<(), AgentError> {
        let cache = EmbeddingCache {
            version: INDEX_VERSION,
            source_hash: self.source_hash.clone(),
            embedding_model: self.config.embedding_model.clone(),
            chunks: self.chunks.iter().filter_map(|chunk| {
                chunk.embedding.as_ref().map(|embedding| CachedEmbedding { id: chunk.id.clone(), embedding: embedding.clone() })
            }).collect(),
        };
        let payload = serde_json::to_string(&cache).map_err(|error| AgentError::new(StatusCode::INTERNAL_SERVER_ERROR, error.to_string(), "CACHE_WRITE_ERROR"))?;
        let temporary = self.cache_path.with_extension("tmp");
        fs::write(&temporary, payload).map_err(|error| AgentError::new(StatusCode::INTERNAL_SERVER_ERROR, error.to_string(), "CACHE_WRITE_ERROR"))?;
        fs::rename(&temporary, &self.cache_path).map_err(|error| AgentError::new(StatusCode::INTERNAL_SERVER_ERROR, error.to_string(), "CACHE_WRITE_ERROR"))?;
        Ok(())
    }

    fn embeddings_ready(&self) -> bool {
        !self.chunks.is_empty() && self.chunks.iter().all(|chunk| chunk.embedding.is_some())
    }

    async fn ensure_embeddings(&mut self, client: &Client) -> Result<(), AgentError> {
        if self.config.embeddings == "off" || self.config.api_key.is_empty() || self.embeddings_ready() { return Ok(()); }
        let missing: Vec<usize> = self.chunks.iter().enumerate().filter_map(|(index, chunk)| {
            if chunk.embedding.is_none() { Some(index) } else { None }
        }).collect();

        for batch in missing.chunks(16) {
            let inputs: Vec<String> = batch.iter().map(|&index| self.chunks[index].text.chars().take(6000).collect()).collect();
            let vectors = request_embeddings(client, &self.config, &inputs).await?;
            for (offset, &index) in batch.iter().enumerate() {
                if let Some(vector) = vectors.get(offset) { self.chunks[index].embedding = Some(vector.clone()); }
            }
        }
        self.save_cache()?;
        Ok(())
    }

    async fn retrieve(&mut self, query: &str, client: &Client) -> Result<Vec<Passage>, AgentError> {
        let mut semantic = false;
        let mut query_embedding = None;
        if self.config.embeddings != "off" && !self.config.api_key.is_empty() {
            if self.ensure_embeddings(client).await.is_ok() && self.embeddings_ready() {
                match request_embeddings(client, &self.config, &[query.chars().take(6000).collect()]).await {
                    Ok(vectors) => {
                        semantic = true;
                        query_embedding = vectors.into_iter().next();
                    }
                    Err(_) => semantic = false,
                }
            }
        }

        let query_tokens: HashSet<String> = tokenize(query).into_iter().collect();
        let raw: Vec<f64> = self.chunks.iter().map(|chunk| lexical_score(&query_tokens, chunk, self)).collect();
        let maximum = raw.iter().copied().fold(0.0001f64, f64::max);
        let mut ranked: Vec<(usize, f64)> = self.chunks.iter().enumerate().map(|(index, chunk)| {
            let lexical = raw[index] / maximum;
            let similarity = match (&query_embedding, &chunk.embedding) {
                (Some(left), Some(right)) => cosine(left, right).max(0.0),
                _ => 0.0,
            };
            let score = if semantic { lexical * 0.45 + similarity * 0.55 + chunk.weight * 0.01 } else { lexical };
            (index, score)
        }).collect();
        ranked.sort_by(|left, right| right.1.partial_cmp(&left.1).unwrap_or(std::cmp::Ordering::Equal));
        ranked.truncate(self.config.top_k);

        Ok(ranked.into_iter().map(|(index, score)| {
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
        }).collect())
    }

    async fn chat(&self, client: &Client, messages: Vec<Value>) -> Result<String, AgentError> {
        let mut body = json!({
            "model": self.config.model,
            "messages": messages,
            "temperature": 0.2,
            "response_format": { "type": "json_object" }
        });
        let mut response = post_json(client, &format!("{}/chat/completions", self.config.base_url), &self.config.api_key, &body).await?;
        if response.status().as_u16() == StatusCode::BAD_REQUEST.as_u16() {
            if let Some(object) = body.as_object_mut() { object.remove("response_format"); }
            response = post_json(client, &format!("{}/chat/completions", self.config.base_url), &self.config.api_key, &body).await?;
        }
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(AgentError::new(StatusCode::BAD_GATEWAY, format!("AI provider returned status {status}."), "AI_PROVIDER_ERROR"));
        }
        let value: Value = serde_json::from_str(&text).map_err(|error| AgentError::new(StatusCode::BAD_GATEWAY, format!("AI provider returned invalid JSON: {error}"), "AI_PROVIDER_ERROR"))?;
        let content = value.get("choices").and_then(|choices| choices.get(0)).and_then(|choice| choice.get("message")).and_then(|message| message.get("content")).and_then(Value::as_str).unwrap_or("");
        if content.trim().is_empty() {
            return Err(AgentError::new(StatusCode::BAD_GATEWAY, "AI provider returned an empty completion.", "AI_PROVIDER_ERROR"));
        }
        Ok(content.to_string())
    }

    pub async fn ask(&mut self, payload: AgentRequest) -> Result<Value, AgentError> {
        if self.config.api_key.is_empty() {
            return Err(AgentError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "Cloud AI is not configured. Set LUMEX_AI_API_KEY in .env or the server environment.",
                "AI_NOT_CONFIGURED",
            ));
        }
        let prompt = payload.prompt.trim();
        if prompt.is_empty() {
            return Err(AgentError::new(StatusCode::BAD_REQUEST, "A prompt is required.", "PROMPT_REQUIRED"));
        }

        let client = Client::builder().timeout(Duration::from_millis(self.config.timeout_ms)).build()?;
        let passages = self.retrieve(prompt, &client).await?;
        let messages = build_messages(&payload, &passages, self.config.context_chars);
        let content = self.chat(&client, messages).await?;
        let (reply, suggested_code, symbols) = parse_response(&content);
        let retrieval = if self.embeddings_ready() { "hybrid" } else { "lexical" };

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
            "provider": self.config.base_url,
            "model": self.config.model,
            "retrieval": retrieval,
            "indexed_chunks": self.chunks.len()
        }))
    }

    pub fn status(&self) -> Value {
        json!({
            "configured": !self.config.api_key.is_empty(),
            "provider": self.config.base_url,
            "model": self.config.model,
            "embedding_model": self.config.embedding_model,
            "embeddings": self.config.embeddings,
            "retrieval": if self.embeddings_ready() { "hybrid" } else { "lexical" },
            "indexed_chunks": self.chunks.len(),
            "sources": sources().iter().filter(|source| self.root.join(source.file).exists()).map(|source| source.file).collect::<Vec<&str>>(),
            "cache": self.cache_path.file_name().and_then(|name| name.to_str()).unwrap_or(".lumex-agent-index.json")
        })
    }

}

async fn post_json(client: &Client, url: &str, api_key: &str, body: &Value) -> Result<reqwest::Response, AgentError> {
    Ok(client.post(url).bearer_auth(api_key).json(body).send().await?)
}

async fn request_embeddings(client: &Client, config: &Config, inputs: &[String]) -> Result<Vec<Vec<f32>>, AgentError> {
    let response = post_json(client, &format!("{}/embeddings", config.base_url), &config.api_key, &json!({
        "model": config.embedding_model,
        "input": inputs
    })).await?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(AgentError::new(StatusCode::BAD_GATEWAY, format!("Embedding API returned status {status}."), "EMBEDDING_ERROR"));
    }
    let value: Value = serde_json::from_str(&text).map_err(|error| AgentError::new(StatusCode::BAD_GATEWAY, format!("Embedding API returned invalid JSON: {error}"), "EMBEDDING_ERROR"))?;
    let empty_rows = Vec::new();
    let data = value.get("data").and_then(Value::as_array).unwrap_or(&empty_rows);
    let mut rows: Vec<(usize, Vec<f32>)> = data.iter().filter_map(|row| {
        let index = row.get("index").and_then(Value::as_u64)? as usize;
        let embedding = row.get("embedding")?.as_array()?.iter().filter_map(|value| value.as_f64().map(|number| number as f32)).collect();
        Some((index, embedding))
    }).collect();
    rows.sort_by_key(|row| row.0);
    if rows.len() != inputs.len() {
        return Err(AgentError::new(StatusCode::BAD_GATEWAY, "Embedding API returned an invalid payload.", "EMBEDDING_ERROR"));
    }
    Ok(rows.into_iter().map(|row| row.1).collect())
}

fn lexical_score(query_tokens: &HashSet<String>, chunk: &Chunk, state: &AgentState) -> f64 {
    let mut score = 0.0;
    for token in query_tokens {
        if let Some(&frequency) = chunk.terms.get(token) {
            let document_frequency = *state.df.get(token).unwrap_or(&0) as f64;
            let idf = ((state.chunks.len() as f64 - document_frequency + 0.5) / (document_frequency + 0.5) + 1.0).ln();
            let denominator = frequency as f64 + 1.5 * (0.25 + 0.75 * chunk.term_count as f64 / state.avgdl);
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
    if left_norm == 0.0 || right_norm == 0.0 { 0.0 } else { dot / (left_norm.sqrt() * right_norm.sqrt()) }
}

fn clip(text: &str, maximum: usize) -> String {
    let characters: Vec<char> = text.chars().collect();
    if characters.len() <= maximum { return text.to_string(); }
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
        let block = format!("[{}] {} ({}:{}-{})\n{}", passage.id, passage.label, passage.path, passage.line_start, passage.line_end, passage.text);
        if used + block.chars().count() > limit { break; }
        used += block.chars().count() + 2;
        blocks.push(block);
    }
    if blocks.is_empty() { "No SDK passages matched this request.".to_string() } else { blocks.join("\n\n") }
}

fn build_messages(payload: &AgentRequest, passages: &[Passage], context_limit: usize) -> Vec<Value> {
    let transcript = if payload.history.is_empty() {
        "None.".to_string()
    } else {
        payload.history.iter().take(8).map(|item| {
            let role = if item.role == "user" { "User" } else { "Agent" };
            format!("{}: {}", role, clip(&item.content, 1200))
        }).collect::<Vec<String>>().join("\n")
    };
    let system = format!(
        "You are the Lumex Vibe Coding Agent embedded in Lumex IDE Studio.\n\
         You are an expert on the .lumex language, its Rust SDK, the 1,200-symbol catalog, reactive 240Hz UI, and vibe-coding workflows.\n\
         Ground every claim and every symbol in RETRIEVED SDK CONTEXT. If a fact is not in the context, say it is uncertain instead of inventing it.\n\
         Normative v11 syntax uses module/use imports, struct, fn/pub fn/quantum fn, let and state bindings, return, typed generics, and brace-delimited declaration blocks.\n\
         Legacy examples may use pubx fnx, fixv/mutv, and giv. Label them as legacy when you use them.\n\
         Generate complete runnable .lumex code with explicit types, 4-space indentation, 80-column style, no semicolons, and SDK symbols taken from context.\n\
         Answer in {}.\n\
         Return only one JSON object with exactly these keys: reply (string), suggested_code (string, raw .lumex source or empty), symbols_used (array of strings).\n\
         Do not wrap the JSON in markdown fences and do not put code fences inside suggested_code.",
        language_name(&payload.language)
    );
    let user = format!(
        "QUESTION:\n{}\n\nRECENT CONVERSATION:\n{}\n\nCURRENT EDITOR CODE:\n{}\n\nLSP DIAGNOSTICS:\n{}\n\nRETRIEVED SDK CONTEXT:\n{}",
        clip(&payload.prompt, 8000),
        transcript,
        clip(&payload.code, 16000),
        if payload.diagnostics.trim().is_empty() { "(none)".to_string() } else { clip(&payload.diagnostics, 4000) },
        build_context(passages, context_limit)
    );
    vec![json!({ "role": "system", "content": system }), json!({ "role": "user", "content": user })]
}

fn strip_fences(text: &str) -> String {
    let mut value = text.trim();
    if value.starts_with("```") {
        value = &value[3..];
        if value.starts_with("json") { value = &value[4..]; }
        value = value.trim_start();
        if value.ends_with("```") { value = &value[..value.len() - 3]; }
    }
    value.trim().to_string()
}

fn extract_code_fence(text: &str) -> String {
    let mut value = text.trim();
    if let Some(index) = value.find("```") { value = &value[index + 3..]; } else { return String::new(); }
    if value.starts_with("lumex") { value = &value[5..]; }
    value = value.trim_start();
    if let Some(index) = value.find("```") { value = &value[..index]; }
    value.trim().to_string()
}

fn extract_symbols(code: &str) -> Vec<String> {
    let mut symbols = Vec::new();
    for token in tokenize(code) {
        if token.starts_with("lx_") && !symbols.contains(&token) { symbols.push(token); }
    }
    for keyword in ["pubx", "fnx", "fixv", "mutv", "giv", "pub fn", "quantum fn", "store", "screen", "ui", "struct"] {
        if code.contains(keyword) && !symbols.iter().any(|symbol| symbol == keyword) { symbols.push(keyword.to_string()); }
    }
    symbols.truncate(24);
    symbols
}

fn parse_response(content: &str) -> (String, String, Vec<String>) {
    let cleaned = strip_fences(content);
    let parsed: Value = match serde_json::from_str(&cleaned) { Ok(value) => value, Err(_) => {
        let code = extract_code_fence(content);
        let reply = if content.trim().is_empty() { "The AI provider returned an empty response.".to_string() } else { content.trim().to_string() };
        return (reply, code.clone(), extract_symbols(&code));
    }};

    let reply = parsed.get("reply").and_then(Value::as_str)
        .or_else(|| parsed.get("answer").and_then(Value::as_str))
        .unwrap_or("Done.")
        .to_string();
    let suggested = parsed.get("suggested_code").and_then(Value::as_str)
        .or_else(|| parsed.get("code").and_then(Value::as_str))
        .unwrap_or("")
        .chars().take(40000).collect::<String>();
    let empty_symbols = Vec::new();
    let mut symbols: Vec<String> = parsed.get("symbols_used").and_then(Value::as_array).unwrap_or(&empty_symbols).iter()
        .filter_map(|value| value.as_str().map(|symbol| symbol.to_string())).take(24).collect();
    if symbols.is_empty() { symbols = extract_symbols(&suggested); }
    (reply, suggested, symbols)
}

pub async fn status_handler(State(state): State<Arc<Mutex<AgentState>>>) -> Response {
    let state = state.lock().await;
    let mut result = state.status();
    if let Some(object) = result.as_object_mut() { object.insert("success".to_string(), json!(true)); }
    Json(result).into_response()
}

pub async fn reindex_handler(State(state): State<Arc<Mutex<AgentState>>>) -> Response {
    let mut guard = state.lock().await;
    match AgentState::new() {
        Ok(mut fresh) => {
            if !fresh.config.api_key.is_empty() && fresh.config.embeddings != "off" {
                let client = match Client::builder().timeout(Duration::from_millis(fresh.config.timeout_ms)).build() {
                    Ok(client) => client,
                    Err(error) => return AgentError::from(error).into_response(),
                };
                if fresh.ensure_embeddings(&client).await.is_err() { fresh.chunks.iter_mut().for_each(|chunk| chunk.embedding = None); }
            }
            *guard = fresh;
            let mut result = guard.status();
            if let Some(object) = result.as_object_mut() { object.insert("success".to_string(), json!(true)); }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}

pub async fn ask_handler(State(state): State<Arc<Mutex<AgentState>>>, Json(payload): Json<AgentRequest>) -> Response {
    let mut guard = state.lock().await;
    match guard.ask(payload).await {
        Ok(mut result) => {
            if let Some(object) = result.as_object_mut() { object.insert("success".to_string(), json!(true)); }
            Json(result).into_response()
        }
        Err(error) => error.into_response(),
    }
}
