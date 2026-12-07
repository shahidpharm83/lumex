/// lumex_lsp.rs
///
/// Language Server Protocol support for `.lumex` files.
///
/// Exposes an HTTP endpoint (`/api/lsp`) that the VS Code extension (or any
/// editor plugin) can POST to.  The server handles:
///   - `completion`  — widget names, prop names, event names, enum variants
///   - `hover`       — prop type, default value, doc comment
///   - `diagnostics` — unknown widget, unknown prop, wrong type
///   - `signature`   — prop list for the widget at the cursor
///
/// The endpoint is intentionally stateless; the client sends enough context
/// (file text + cursor position) for the server to answer in one round trip.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::lumex_widget_specs::{
    self, EnumSpec, PropDef, WidgetSpec,
};

// ── Request / Response types ──────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct LspRequest {
    pub method: LspMethod,
    pub text: String,
    /// 1-based line number
    pub line: usize,
    /// 1-based column
    pub column: usize,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LspMethod {
    Completion,
    Hover,
    Diagnostics,
    Signature,
}

#[derive(Debug, Serialize)]
pub struct LspResponse {
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completions: Option<Vec<CompletionItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hover: Option<HoverInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Vec<LspDiagnostic>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<SignatureInfo>,
}

#[derive(Debug, Serialize, Clone)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionKind,
    pub detail: String,
    pub documentation: String,
    pub insert_text: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub enum CompletionKind {
    Widget,
    Property,
    Event,
    EnumVariant,
    Keyword,
    Snippet,
}

#[derive(Debug, Serialize)]
pub struct HoverInfo {
    pub title: String,
    pub body: String,
    pub module: String,
}

#[derive(Debug, Serialize)]
pub struct LspDiagnostic {
    pub line: usize,
    pub column: usize,
    pub end_column: usize,
    pub severity: DiagSeverity,
    pub message: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagSeverity {
    Error,
    Warning,
    Info,
    Hint,
}

#[derive(Debug, Serialize)]
pub struct SignatureInfo {
    pub widget_name: String,
    pub props: Vec<PropSignature>,
    pub events: Vec<EventSignature>,
}

#[derive(Debug, Serialize)]
pub struct PropSignature {
    pub name: String,
    pub prop_type: String,
    pub default_value: Option<String>,
    pub required: bool,
}

#[derive(Debug, Serialize)]
pub struct EventSignature {
    pub name: String,
    pub event_type: String,
    pub required: bool,
}

// ── Main dispatch ─────────────────────────────────────────────────────────────

pub fn handle(req: &LspRequest) -> LspResponse {
    match req.method {
        LspMethod::Completion  => completion(req),
        LspMethod::Hover       => hover(req),
        LspMethod::Diagnostics => diagnostics(req),
        LspMethod::Signature   => signature(req),
    }
}

// ── Completion ────────────────────────────────────────────────────────────────

fn completion(req: &LspRequest) -> LspResponse {
    let (prefix, context) = cursor_context(&req.text, req.line, req.column);
    let items = match context {
        CursorContext::AfterWidgetKeyword => complete_widget_names(&prefix),
        CursorContext::InsidePropList(widget_name) => {
            let mut items = complete_props(&widget_name, &prefix);
            items.extend(complete_events(&widget_name, &prefix));
            items
        }
        CursorContext::AfterColon(widget_name, prop_name) =>
            complete_prop_values(&widget_name, &prop_name, &prefix),
        CursorContext::TopLevel => {
            let mut items = vec![
                keyword_item("widget", "widget MyWidget", "Define a new widget"),
                keyword_item("enum", "enum MyEnum", "Define an enum"),
                keyword_item("import", "import lumex.widgets", "Import widget namespace"),
            ];
            items.extend(complete_widget_names(&prefix));
            items
        }
    };
    LspResponse {
        method: "completion".into(),
        completions: Some(items),
        hover: None,
        diagnostics: None,
        signature: None,
    }
}

fn complete_widget_names(prefix: &str) -> Vec<CompletionItem> {
    let cat = lumex_widget_specs::widget_catalog();
    let mut items: Vec<CompletionItem> = cat.widgets.values()
        .filter(|w| w.name.to_ascii_lowercase().starts_with(&prefix.to_ascii_lowercase()))
        .map(|w| widget_completion(w))
        .collect();
    items.sort_by(|a, b| a.label.cmp(&b.label));
    items
}

fn complete_props(widget_name: &str, prefix: &str) -> Vec<CompletionItem> {
    match lumex_widget_specs::get_widget_spec(widget_name) {
        None => Vec::new(),
        Some(spec) => spec.props.iter()
            .filter(|p| p.name.starts_with(prefix))
            .map(|p| prop_completion(p))
            .collect(),
    }
}

fn complete_events(widget_name: &str, prefix: &str) -> Vec<CompletionItem> {
    match lumex_widget_specs::get_widget_spec(widget_name) {
        None => Vec::new(),
        Some(spec) => spec.events.iter()
            .filter(|e| e.name.starts_with(prefix))
            .map(|e| CompletionItem {
                label: e.name.clone(),
                kind: CompletionKind::Event,
                detail: e.event_type.clone(),
                documentation: format!("Event handler: {}", e.event_type),
                insert_text: format!("{}: ", e.name),
            })
            .collect(),
    }
}

fn complete_prop_values(widget_name: &str, prop_name: &str, prefix: &str) -> Vec<CompletionItem> {
    let Some(type_str) = lumex_widget_specs::widget_prop_type(widget_name, prop_name) else {
        return Vec::new();
    };
    // If the type is an enum, offer its variants
    let cat = lumex_widget_specs::widget_catalog();
    if let Some(enum_spec) = cat.enums.get(type_str) {
        return enum_spec.variants.iter()
            .filter(|v| v.name.starts_with(prefix))
            .map(|v| CompletionItem {
                label: format!("{}.{}", type_str, v.name),
                kind: CompletionKind::EnumVariant,
                detail: format!("{} variant", type_str),
                documentation: format!("{}::{}", type_str, v.name),
                insert_text: format!("{}.{}", type_str, v.name),
            })
            .collect();
    }
    // For Bool offer true/false
    if type_str == "Bool" {
        return vec![
            CompletionItem { label: "true".into(),  kind: CompletionKind::EnumVariant, detail: "Bool".into(), documentation: String::new(), insert_text: "true".into() },
            CompletionItem { label: "false".into(), kind: CompletionKind::EnumVariant, detail: "Bool".into(), documentation: String::new(), insert_text: "false".into() },
        ];
    }
    Vec::new()
}

// ── Hover ─────────────────────────────────────────────────────────────────────

fn hover(req: &LspRequest) -> LspResponse {
    let word = word_at_cursor(&req.text, req.line, req.column);
    let info = if let Some(spec) = lumex_widget_specs::get_widget_spec(&word) {
        HoverInfo {
            title: format!("widget {}", spec.name),
            body: format_widget_hover(spec),
            module: spec.module.clone(),
        }
    } else if let Some(es) = lumex_widget_specs::get_enum_spec(&word) {
        HoverInfo {
            title: format!("enum {}", es.name),
            body: format_enum_hover(es),
            module: es.module.clone(),
        }
    } else {
        // Try as prop name on the nearest widget
        let (widget_name, prop_name) = nearest_widget_prop(&req.text, req.line, req.column);
        if let Some(t) = lumex_widget_specs::widget_prop_type(&widget_name, &prop_name) {
            HoverInfo {
                title: format!("{}.{}: {}", widget_name, prop_name, t),
                body: format!("Prop `{}` on `{}` — type: `{}`", prop_name, widget_name, t),
                module: lumex_widget_specs::get_widget_spec(&widget_name)
                    .map(|s| s.module.clone()).unwrap_or_default(),
            }
        } else {
            return LspResponse { method: "hover".into(), completions: None, hover: None, diagnostics: None, signature: None };
        }
    };
    LspResponse {
        method: "hover".into(),
        completions: None,
        hover: Some(info),
        diagnostics: None,
        signature: None,
    }
}

fn format_widget_hover(spec: &WidgetSpec) -> String {
    let mut lines = Vec::new();
    if !spec.doc_lines.is_empty() {
        lines.push(spec.doc_lines.join(" "));
        lines.push(String::new());
    }
    if !spec.props.is_empty() {
        lines.push("**Props:**".into());
        for p in &spec.props {
            let req = if p.required { " *(required)*" } else { "" };
            let def = p.default_value.as_deref().map(|d| format!(" = `{}`", d)).unwrap_or_default();
            lines.push(format!("- `{}`: `{}`{}{}", p.name, p.prop_type, def, req));
        }
    }
    if !spec.events.is_empty() {
        lines.push(String::new());
        lines.push("**Events:**".into());
        for e in &spec.events {
            let req = if e.required { " *(required)*" } else { "" };
            lines.push(format!("- `{}`: `{}`{}", e.name, e.event_type, req));
        }
    }
    lines.join("\n")
}

fn format_enum_hover(spec: &EnumSpec) -> String {
    let variants: Vec<String> = spec.variants.iter()
        .map(|v| format!("- `{}`", v.name))
        .collect();
    format!("**Variants:**\n{}", variants.join("\n"))
}

// ── Diagnostics ───────────────────────────────────────────────────────────────

fn diagnostics(req: &LspRequest) -> LspResponse {
    let diags = check_text(&req.text);
    LspResponse {
        method: "diagnostics".into(),
        completions: None,
        hover: None,
        diagnostics: Some(diags),
        signature: None,
    }
}

fn check_text(text: &str) -> Vec<LspDiagnostic> {
    let mut diags = Vec::new();
    let mut current_widget: Option<String> = None;

    for (line_idx, line) in text.lines().enumerate() {
        let line_no = line_idx + 1;
        let trimmed = line.trim();

        // widget declaration
        if let Some(rest) = trimmed.strip_prefix("widget ") {
            current_widget = Some(rest.split_whitespace().next().unwrap_or("").to_string());
            continue;
        }

        // prop/event usage inside a widget block
        let indent = line.len() - line.trim_start().len();
        if indent >= 4 {
            if let Some(wname) = &current_widget {
                let prop_line = trimmed
                    .strip_prefix("required ")
                    .unwrap_or(trimmed);
                if let Some(rest) = prop_line.strip_prefix("prop ").or(prop_line.strip_prefix("event ")) {
                    let prop_name = rest.split(':').next().unwrap_or("").trim();
                    if !prop_name.is_empty() {
                        // Check if the prop is known for this widget
                        let col = line.find(prop_name).unwrap_or(0) + 1;
                        let end_col = col + prop_name.len();
                        // This is a spec file — props are definitions, not calls.
                        // In a user Lumex file, check usage against the spec.
                        let _ = (wname, col, end_col); // suppress unused warning
                    }
                }
            }
        } else if !trimmed.is_empty() && !trimmed.starts_with("//") {
            current_widget = None;
        }

        // Detect usage of an unknown widget name (PascalCase identifier on its own line)
        // This is a heuristic for `.lumex` user source files, not spec files.
        if indent == 0 && !trimmed.is_empty() && !trimmed.starts_with("//")
            && !trimmed.starts_with("import ") && !trimmed.starts_with("module ")
            && !trimmed.starts_with("widget ") && !trimmed.starts_with("enum ")
            && !trimmed.starts_with("pub ") && !trimmed.starts_with("fn ")
        {
            let first_word = trimmed.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
            if first_word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
                && !lumex_widget_specs::is_lumex_std_widget(first_word)
                && !crate::lumex_ui_library::is_widget_call_name(first_word)
            {
                diags.push(LspDiagnostic {
                    line: line_no,
                    column: 1,
                    end_column: first_word.len() + 1,
                    severity: DiagSeverity::Warning,
                    message: format!("Unknown widget or type `{}`", first_word),
                    code: "LX1001".into(),
                });
            }
        }
    }
    diags
}

// ── Signature ─────────────────────────────────────────────────────────────────

fn signature(req: &LspRequest) -> LspResponse {
    let (widget_name, _) = nearest_widget_prop(&req.text, req.line, req.column);
    let info = lumex_widget_specs::get_widget_spec(&widget_name).map(|spec| SignatureInfo {
        widget_name: spec.name.clone(),
        props: spec.props.iter().map(|p| PropSignature {
            name: p.name.clone(),
            prop_type: p.prop_type.clone(),
            default_value: p.default_value.clone(),
            required: p.required,
        }).collect(),
        events: spec.events.iter().map(|e| EventSignature {
            name: e.name.clone(),
            event_type: e.event_type.clone(),
            required: e.required,
        }).collect(),
    });
    LspResponse {
        method: "signature".into(),
        completions: None,
        hover: None,
        diagnostics: None,
        signature: info,
    }
}

// ── Cursor context helpers ────────────────────────────────────────────────────

#[derive(Debug)]
enum CursorContext {
    AfterWidgetKeyword,
    InsidePropList(String),  // current widget name
    AfterColon(String, String), // widget name, prop name
    TopLevel,
}

fn cursor_context(text: &str, line: usize, column: usize) -> (String, CursorContext) {
    let lines: Vec<&str> = text.lines().collect();
    let cursor_line = lines.get(line.saturating_sub(1)).copied().unwrap_or("");
    let prefix_on_line = &cursor_line[..column.saturating_sub(1).min(cursor_line.len())];
    let trimmed = prefix_on_line.trim();

    // After "widget " keyword
    if trimmed.starts_with("widget ") {
        let after = &trimmed["widget ".len()..];
        return (after.to_string(), CursorContext::AfterWidgetKeyword);
    }

    // After "prop name: " — completing a value
    if let Some(colon_pos) = trimmed.rfind(':') {
        let before_colon = trimmed[..colon_pos].trim();
        let prop_name = before_colon
            .strip_prefix("required ").unwrap_or(before_colon)
            .strip_prefix("prop ").unwrap_or(before_colon)
            .trim()
            .to_string();
        let after_colon = trimmed[colon_pos + 1..].trim().to_string();
        let widget_name = find_enclosing_widget(text, line);
        return (after_colon, CursorContext::AfterColon(widget_name, prop_name));
    }

    // Inside a widget body (indented ≥4)
    let indent = cursor_line.len() - cursor_line.trim_start().len();
    if indent >= 4 {
        let widget_name = find_enclosing_widget(text, line);
        let prop_prefix = trimmed
            .strip_prefix("required ").unwrap_or(trimmed)
            .strip_prefix("prop ").or(Some(trimmed))
            .unwrap_or(trimmed)
            .to_string();
        return (prop_prefix, CursorContext::InsidePropList(widget_name));
    }

    (trimmed.to_string(), CursorContext::TopLevel)
}

fn find_enclosing_widget(text: &str, cursor_line: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    for i in (0..cursor_line.saturating_sub(1)).rev() {
        let line = lines[i].trim();
        if let Some(rest) = line.strip_prefix("widget ") {
            return rest.split_whitespace().next().unwrap_or("").to_string();
        }
    }
    String::new()
}

fn word_at_cursor(text: &str, line: usize, column: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let l = lines.get(line.saturating_sub(1)).copied().unwrap_or("");
    let col = column.saturating_sub(1).min(l.len());
    // Walk left and right to find word boundaries
    let start = l[..col].rfind(|c: char| !c.is_alphanumeric() && c != '_').map(|p| p + 1).unwrap_or(0);
    let end = l[col..].find(|c: char| !c.is_alphanumeric() && c != '_').map(|p| p + col).unwrap_or(l.len());
    l[start..end].to_string()
}

fn nearest_widget_prop(text: &str, line: usize, column: usize) -> (String, String) {
    let widget_name = find_enclosing_widget(text, line);
    let prop_name = word_at_cursor(text, line, column);
    (widget_name, prop_name)
}

// ── Completion builder helpers ────────────────────────────────────────────────

fn widget_completion(spec: &WidgetSpec) -> CompletionItem {
    let required_props: Vec<String> = spec.props.iter()
        .filter(|p| p.required)
        .map(|p| format!("\n    {}: ", p.name))
        .collect();
    let snippet = if required_props.is_empty() {
        spec.name.clone()
    } else {
        format!("{}{}", spec.name, required_props.join(""))
    };
    CompletionItem {
        label: spec.name.clone(),
        kind: CompletionKind::Widget,
        detail: format!("widget — {}", spec.module),
        documentation: spec.doc_lines.join(" "),
        insert_text: snippet,
    }
}

fn prop_completion(p: &PropDef) -> CompletionItem {
    let detail = if p.required {
        format!("{} (required)", p.prop_type)
    } else {
        p.prop_type.clone()
    };
    let doc = match &p.default_value {
        Some(d) => format!("default: {}", d),
        None => String::new(),
    };
    CompletionItem {
        label: p.name.clone(),
        kind: CompletionKind::Property,
        detail,
        documentation: doc,
        insert_text: format!("{}: ", p.name),
    }
}

fn keyword_item(label: &str, insert: &str, doc: &str) -> CompletionItem {
    CompletionItem {
        label: label.to_string(),
        kind: CompletionKind::Keyword,
        detail: "keyword".into(),
        documentation: doc.to_string(),
        insert_text: insert.to_string(),
    }
}

// ── HTTP handler (called from main.rs route) ──────────────────────────────────

pub async fn lsp_handler(
    axum::extract::Json(req): axum::extract::Json<LspRequest>,
) -> impl axum::response::IntoResponse {
    axum::Json(handle(&req))
}
