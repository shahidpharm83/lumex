/// lumex_runtime_bridge.rs
///
/// Bridges the compiler pipeline output into the LumexRuntime:
///   1. Parses the execution_output (widget markup strings) into a WidgetNode tree
///   2. Mounts the tree in a LumexRuntime
///   3. Renders via the platform-specific renderer
///   4. Returns structured RenderOutput + theme code

use std::collections::HashMap;

use crate::lumex_ir::UiNode;
use crate::lumex_platform_renderer::{LumexPlatform, RenderError, RenderOutput, WidgetNode};
use crate::lumex_ui_runtime::{LumexRuntime, ThemeMode};

// ── Target string → platform ──────────────────────────────────────────────────

pub fn target_to_platform(target: &str) -> LumexPlatform {
    let key = target.to_ascii_lowercase();
    if key.contains("android") {
        LumexPlatform::Android
    } else if key.contains("ios") || key.contains("iphone") || key.contains("ipad") {
        LumexPlatform::IOS
    } else if key.contains("windows") || key.contains("winui") || key.contains("fluent") {
        LumexPlatform::Windows
    } else if key.contains("macos") || key.contains("mac os") {
        LumexPlatform::MacOS
    } else if key.contains("linux") || key.contains("gtk") {
        LumexPlatform::Linux
    } else if key.contains("web") || key.contains("wasm") || key.contains("browser") {
        LumexPlatform::Web
    } else if key.contains("harmony") || key.contains("arkui") || key.contains("huawei") {
        LumexPlatform::HarmonyOS
    } else if key.contains("embed") || key.contains("iot") || key.contains("lvgl") || key.contains("rtos") {
        LumexPlatform::Embedded
    } else if key.contains("fold") || key.contains("dual") {
        LumexPlatform::FoldableDual
    } else if key.contains("triple") {
        LumexPlatform::FoldableTriple
    } else {
        LumexPlatform::Android // safe default
    }
}

pub fn target_to_theme_mode(target: &str) -> ThemeMode {
    let key = target.to_ascii_lowercase();
    if key.contains("dark") {
        ThemeMode::Dark
    } else if key.contains("highcontrast") || key.contains("high_contrast") {
        ThemeMode::HighContrast
    } else {
        ThemeMode::Light
    }
}

// ── Widget markup parser ──────────────────────────────────────────────────────
//
// The compiler's execution_output contains widget markup emitted by calls like:
//   Text("Hello")        → "<Text data=\"Hello\" />"
//   Column { ... }       → "<Column><Text .../></Column>"
//
// We parse this lightweight format into a WidgetNode tree.

pub fn parse_widget_markup(markup: &str) -> WidgetNode {
    parse_markup_to_ir(markup).to_platform()
}

/// Parse compiler output into the unified IR. This is the single normalisation
/// point for the markup bridge: downstream renderers consume `UiNode`, never the
/// ad-hoc markup tree.
pub fn parse_markup_to_ir(markup: &str) -> UiNode {
    let trimmed = markup.trim();
    // Try structured parse; fall back to a root scaffold node containing a
    // flat list of extracted widgets.
    let node = parse_node(trimmed).unwrap_or_else(|| make_scaffold_from_text(trimmed));
    UiNode::from_platform(&node)
}

fn parse_node(input: &str) -> Option<WidgetNode> {
    let input = input.trim();
    if !input.starts_with('<') {
        return None;
    }
    // Self-closing: <WidgetName prop="val" ... />
    if let Some(inner) = input.strip_suffix("/>") {
        let inner = inner.trim_start_matches('<').trim();
        let (type_name, attr_str) = split_first_space(inner);
        if type_name.is_empty() { return None; }
        let props = parse_attrs(attr_str);
        return Some(WidgetNode {
            id: uuid_like(type_name),
            widget_type: type_name.to_string(),
            props,
            children: Vec::new(),
            events: HashMap::new(),
            platform_overrides: HashMap::new(),
        });
    }
    // With children: <WidgetName ...>...</WidgetName>
    if let Some(open_end) = input.find('>') {
        let open_tag = &input[1..open_end];
        let (type_name, attr_str) = split_first_space(open_tag);
        if type_name.is_empty() { return None; }
        let close_tag = format!("</{}>", type_name);
        if let Some(close_start) = input.rfind(&close_tag) {
            let children_src = &input[open_end + 1..close_start];
            let children = parse_children(children_src);
            let props = parse_attrs(attr_str);
            return Some(WidgetNode {
                id: uuid_like(type_name),
                widget_type: type_name.to_string(),
                props,
                children,
                events: HashMap::new(),
                platform_overrides: HashMap::new(),
            });
        }
    }
    None
}

fn parse_children(src: &str) -> Vec<WidgetNode> {
    let mut children = Vec::new();
    let mut pos = 0;
    let bytes = src.as_bytes();
    while pos < src.len() {
        // Skip whitespace
        while pos < src.len() && bytes[pos].is_ascii_whitespace() { pos += 1; }
        if pos >= src.len() { break; }
        if bytes[pos] != b'<' { break; }
        // Find matching close for this tag
        let slice = &src[pos..];
        let node_len = node_extent(slice);
        if node_len == 0 { break; }
        if let Some(node) = parse_node(&src[pos..pos + node_len]) {
            children.push(node);
        }
        pos += node_len;
    }
    children
}

fn node_extent(input: &str) -> usize {
    if !input.starts_with('<') { return 0; }
    // Determine the tag name before looking for a close, otherwise a nested
    // self-closing child (`<Text ... />`) would be mistaken for this node's end.
    let inner = &input[1..];
    let name_end = inner.find(|c: char| c.is_whitespace() || c == '>' || c == '/').unwrap_or(inner.len());
    let type_name = &inner[..name_end];
    if type_name.is_empty() { return 0; }
    // Self-closing: <Name ... />
    if let Some(gt) = input.find('>') {
        if input[..gt].trim_end().ends_with('/') {
            return gt + 1;
        }
    }
    let close_tag = format!("</{}>", type_name);
    input.rfind(&close_tag).map(|p| p + close_tag.len()).unwrap_or(0)
}

fn parse_attrs(attr_str: &str) -> HashMap<String, serde_json::Value> {
    let mut map = HashMap::new();
    let mut rest = attr_str.trim();
    while !rest.is_empty() {
        // key="value" or key='value'
        let eq_pos = match rest.find('=') {
            Some(p) => p,
            None => break,
        };
        let key = rest[..eq_pos].trim().to_string();
        rest = &rest[eq_pos + 1..];
        let (val, consumed) = extract_quoted(rest);
        map.insert(key, serde_json::Value::String(val));
        rest = rest[consumed..].trim_start();
    }
    map
}

fn extract_quoted(s: &str) -> (String, usize) {
    let s = s.trim_start();
    let offset = s.as_ptr() as usize - s.as_ptr() as usize; // 0 after trim
    if s.starts_with('"') {
        if let Some(end) = s[1..].find('"') {
            return (s[1..end + 1].to_string(), end + 2);
        }
    }
    if s.starts_with('\'') {
        if let Some(end) = s[1..].find('\'') {
            return (s[1..end + 1].to_string(), end + 2);
        }
    }
    // Unquoted — read until whitespace
    let end = s.find(|c: char| c.is_whitespace()).unwrap_or(s.len());
    (s[..end].to_string(), end + offset)
}

fn split_first_space(s: &str) -> (&str, &str) {
    match s.find(|c: char| c.is_whitespace()) {
        Some(pos) => (&s[..pos], &s[pos + 1..]),
        None => (s, ""),
    }
}

/// Deterministic pseudo-UUID from widget type + counter embedded in type name.
fn uuid_like(type_name: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    type_name.hash(&mut h);
    format!("w-{:016x}", h.finish())
}

/// Fallback: wrap the raw output text in a minimal Scaffold → Text tree.
fn make_scaffold_from_text(raw: &str) -> WidgetNode {
    // Extract any <WidgetType /> occurrences from the raw string
    let mut children: Vec<WidgetNode> = Vec::new();
    let mut search = raw;
    while let Some(start) = search.find('<') {
        let slice = &search[start..];
        let extent = node_extent(slice);
        if extent > 0 {
            if let Some(node) = parse_node(&slice[..extent]) {
                children.push(node);
            }
            search = &slice[extent..];
        } else {
            search = &search[start + 1..];
        }
    }
    if children.is_empty() {
        // Last resort: a Text widget with the raw output
        let mut props = HashMap::new();
        props.insert("data".to_string(), serde_json::Value::String(raw.to_string()));
        children.push(WidgetNode {
            id: "w-text-root".into(),
            widget_type: "Text".into(),
            props,
            children: Vec::new(),
            events: HashMap::new(),
            platform_overrides: HashMap::new(),
        });
    }
    WidgetNode {
        id: "w-scaffold-root".into(),
        widget_type: "Scaffold".into(),
        props: HashMap::new(),
        children,
        events: HashMap::new(),
        platform_overrides: HashMap::new(),
    }
}

// ── Main bridge entry point ───────────────────────────────────────────────────

#[derive(Debug)]
pub struct RenderBridgeOutput {
    pub platform: String,
    pub theme_mode: String,
    pub render_output: Result<RenderOutput, RenderError>,
    pub theme_code: String,
}

/// Takes the compiler's execution_output, mounts it into a LumexRuntime, and renders
/// it for the requested platform/target.  Returns the rendered output and theme code.
pub fn render_compiled_output(
    execution_output: &str,
    target: &str,
    initial_state: HashMap<String, serde_json::Value>,
) -> RenderBridgeOutput {
    let platform = target_to_platform(target);
    let mode = target_to_theme_mode(target);

    let runtime = LumexRuntime::new();

    // Seed state from any initial values passed by the client
    for (key, val) in initial_state {
        use crate::lumex_ui_runtime::PropValue;
        let pv = match &val {
            serde_json::Value::Bool(b) => PropValue::Bool(*b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() { PropValue::Int(i) }
                else { PropValue::Float(n.as_f64().unwrap_or(0.0)) }
            }
            serde_json::Value::String(s) => PropValue::Str(s.clone()),
            _ => PropValue::Null,
        };
        runtime.set(&key, pv);
    }

    // Parse markup → unified IR → platform tree → mount
    let tree = parse_markup_to_ir(execution_output);
    runtime.mount(tree.to_platform());

    // Render
    let render_output = runtime.render(&platform, &mode);

    // Also generate theme code for this platform
    let theme_code = runtime.generate_theme_code(&platform, &mode);

    RenderBridgeOutput {
        platform: format!("{:?}", platform),
        theme_mode: format!("{:?}", mode),
        render_output,
        theme_code,
    }
}

/// Renders for all 10 platforms in one call.  Used by the UI studio's
/// "preview all" mode.
pub fn render_all_platforms(
    execution_output: &str,
) -> HashMap<String, Result<RenderOutput, RenderError>> {
    use crate::lumex_platform_renderer::RendererRegistry;
    use crate::lumex_ui_runtime::ThemeMode;

    let root_ir = parse_markup_to_ir(execution_output);
    let root = root_ir.to_platform();
    let registry = RendererRegistry::new();
    let platforms = [
        LumexPlatform::Android,
        LumexPlatform::IOS,
        LumexPlatform::Windows,
        LumexPlatform::MacOS,
        LumexPlatform::Linux,
        LumexPlatform::Web,
        LumexPlatform::HarmonyOS,
        LumexPlatform::Embedded,
        LumexPlatform::FoldableDual,
        LumexPlatform::FoldableTriple,
    ];

    let mut results = HashMap::new();
    for platform in &platforms {
        use crate::lumex_platform_renderer::RenderContext;
        let ctx = RenderContext::new(platform.clone());
        let res = registry.render(platform, &root, &ctx);
        results.insert(format!("{:?}", platform), res);
    }
    results
}

// ── Serialisable summary for the HTTP response ────────────────────────────────

#[derive(serde::Serialize)]
pub struct RenderSummary {
    pub platform: String,
    pub theme_mode: String,
    pub success: bool,
    /// Generated platform source code (Dart, XAML, ArkTS, C, HTML)
    pub content: String,
    /// Format label: "LumexDart" | "WinUI3Xaml" | "ArkTS" | "LvglC" | etc.
    pub format: String,
    pub theme_code: String,
    pub error: Option<String>,
}

impl From<RenderBridgeOutput> for RenderSummary {
    fn from(b: RenderBridgeOutput) -> Self {
        match b.render_output {
            Ok(out) => RenderSummary {
                platform: b.platform,
                theme_mode: b.theme_mode,
                success: true,
                format: format!("{:?}", out.format),
                content: out.content,
                theme_code: b.theme_code,
                error: None,
            },
            Err(e) => RenderSummary {
                platform: b.platform.clone(),
                theme_mode: b.theme_mode,
                success: false,
                format: String::new(),
                content: String::new(),
                theme_code: b.theme_code,
                error: Some(format!("{:?}", e)),
            },
        }
    }
}
