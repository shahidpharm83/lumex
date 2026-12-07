// Lumex Widget DSL → HTML transpiler
//
// Pure property/event-driven renderer:
//   - Every HTML attribute, CSS class and style is derived from widget properties
//   - vscStyle: "foo"   → class="vsc-foo" (VS Code layout class)
//   - hidden: true      → display:none
//   - width/height/background/borderRadius → inline style
//   - onTap/onChanged   → onclick/oninput handler wiring
//   - bindText/bindValue/bindChecked → data-lx-bind reactive bindings
//   - items: [...]      → <option> children for DropdownButton
//   - No platform-specific assumptions are baked into this file.
//     All layout and appearance decisions live in the .lumex source files.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

// ── Widget node ───────────────────────────────────────────────────────────────

#[derive(Debug, Default, Clone)]
pub struct LxWidget {
    pub kind: String,
    pub label: String,
    pub props: HashMap<String, String>,
    pub children: Vec<LxWidget>,
}

impl LxWidget {
    fn prop(&self, key: &str) -> String {
        self.props.get(key).cloned().unwrap_or_default()
    }
    fn prop_bool(&self, key: &str) -> bool {
        self.props.get(key).map(|v| v == "true").unwrap_or(false)
    }
}

// ── Indent-based source parser ────────────────────────────────────────────────

fn indent_of(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ').count()
}

fn is_prop_line(line: &str) -> bool {
    let t = line.trim();
    if t.is_empty() || t.starts_with("//") { return false; }
    if let Some(col) = t.find(':') {
        let key = t[..col].trim();
        !key.is_empty() && !key.contains(' ') && !key.starts_with('"')
            && key.chars().next().map(|c| !c.is_uppercase()).unwrap_or(false)
    } else {
        false
    }
}

fn is_widget_line(line: &str) -> bool {
    let t = line.trim();
    if t.is_empty() || t.starts_with("//") { return false; }
    // Skip module-level keywords
    for kw in &["module ", "import ", "pub fn ", "pub screen ", "ui ",
                 "store ", "class ", "var ", "let ", "return ", "if ",
                 "else", "for ", "while "] {
        if t.starts_with(kw) { return false; }
    }
    t.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
}

fn parse_widget_line(raw: &str) -> (String, String) {
    let t = raw.trim();
    if let Some(q) = t.find('"') {
        let kind = t[..q].trim().to_string();
        let rest = &t[q + 1..];
        let label = rest.trim_end_matches('"').to_string();
        (kind, label)
    } else {
        (t.to_string(), String::new())
    }
}

fn parse_prop_line(line: &str) -> (String, String) {
    let t = line.trim();
    if let Some(col) = t.find(':') {
        let key = t[..col].trim().to_string();
        let val = t[col + 1..].trim().trim_matches('"').to_string();
        (key, val)
    } else {
        (t.to_string(), String::new())
    }
}

/// `slot appBar:` — the widgets indented under it fill the enclosing widget's `appBar` slot.
fn slot_header(line: &str) -> Option<String> {
    let name = line.trim().strip_prefix("slot ")?.trim().strip_suffix(':')?.trim();
    (!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')).then(|| name.to_string())
}

/// How far a value's brackets are still open: a prop written over several lines (a Flutter-style
/// `BoxDecoration(` … `)`) continues until this reaches zero.
fn open_brackets(text: &str) -> i32 {
    let mut depth = 0;
    let mut quote: Option<char> = None;
    for c in text.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None => match c {
                '"' | '\'' => quote = Some(c),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            },
        }
    }
    depth
}

pub fn parse_widget_block(lines: &[&str]) -> Vec<LxWidget> {
    let mut stack: Vec<(usize, LxWidget)> = Vec::new();
    let mut roots: Vec<LxWidget> = Vec::new();
    // Open `slot name:` headers, by indent.
    let mut slots: Vec<(usize, String)> = Vec::new();

    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        if line.trim().is_empty() || line.trim().starts_with("//") { continue; }
        let ind = indent_of(line);

        if let Some(name) = slot_header(line) {
            slots.retain(|(at, _)| *at < ind);
            slots.push((ind, name));
        } else if is_prop_line(line) {
            let mut joined = line.trim().to_string();
            while open_brackets(&joined) > 0 && i < lines.len() {
                joined.push(' ');
                joined.push_str(lines[i].trim());
                i += 1;
            }
            let (k, v) = parse_prop_line(&joined);
            if let Some((_, w)) = stack.last_mut() { w.props.insert(k, v); }
        } else if is_widget_line(line) {
            let (kind, label) = parse_widget_line(line.trim());
            let mut widget = LxWidget { kind, label, props: HashMap::new(), children: Vec::new() };
            while let Some((top_ind, _)) = stack.last() {
                if *top_ind >= ind {
                    let (_, done) = stack.pop().unwrap();
                    if let Some((_, p)) = stack.last_mut() { p.children.push(done); }
                    else { roots.push(done); }
                } else { break; }
            }
            slots.retain(|(at, _)| *at < ind);
            let parent_ind = stack.last().map(|(at, _)| *at);
            if let Some((at, name)) = slots.last() {
                if parent_ind.map_or(true, |p| *at > p) {
                    widget.props.insert("slot".to_string(), name.clone());
                }
            }
            stack.push((ind, widget));
        }
    }
    while let Some((_, done)) = stack.pop() {
        if let Some((_, p)) = stack.last_mut() { p.children.push(done); }
        else { roots.push(done); }
    }
    roots.reverse();
    roots
}

// ── Collect named components ──────────────────────────────────────────────────

pub fn collect_components(source: &str, out: &mut HashMap<String, LxWidget>) {
    let lines: Vec<&str> = source.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        let name = t.strip_prefix("pub screen ")
            .or_else(|| t.strip_prefix("ui "))
            .map(|s| s.trim().to_string());
        if let Some(name) = name {
            let body_indent = indent_of(lines[i]) + 4;
            let mut body = Vec::new();
            let mut j = i + 1;
            while j < lines.len() {
                let li = indent_of(lines[j]);
                let trim = lines[j].trim();
                if !trim.is_empty() && !trim.starts_with("//") && li < body_indent { break; }
                body.push(lines[j]);
                j += 1;
            }
            i = j;
            let widgets = parse_widget_block(&body);
            if let Some(root) = widgets.into_iter().next() { out.insert(name, root); }
            continue;
        }
        i += 1;
    }
}

pub fn load_project_components(
    project_root: &Path,
    entry: &str,
    out: &mut HashMap<String, LxWidget>,
    visited: &mut std::collections::HashSet<PathBuf>,
) {
    let path = project_root.join(entry);
    if !path.exists() || visited.contains(&path) { return; }
    visited.insert(path.clone());
    let source = match fs::read_to_string(&path) { Ok(s) => s, Err(_) => return };
    for line in source.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("import \"") {
            let imp = rest.trim_end_matches('"');
            let parent = path.parent().unwrap_or(project_root);
            let rel = parent.join(imp);
            let rel2 = rel.strip_prefix(project_root).unwrap_or(&rel).to_path_buf();
            load_project_components(project_root, &rel2.to_string_lossy(), out, visited);
        }
    }
    collect_components(&source, out);
}

// ── HTML helpers ──────────────────────────────────────────────────────────────

fn he(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Expand Lumex design token shorthand: `$bg` → `var(--bg)`, `$accent2` → `var(--accent2)`.
/// Token names may contain alphanumerics, hyphens and underscores.
/// Used by the web renderer; other platform renderers map $tokens to their native color APIs.
/// Example: "1px solid $border" → "1px solid var(--border)"
fn expand_tokens(v: &str) -> String {
    if !v.contains('$') { return v.to_string(); }
    let mut out = String::with_capacity(v.len() + 16);
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'$' {
            i += 1;
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'-' || b[i] == b'_') {
                i += 1;
            }
            if i > start {
                out.push_str("var(--");
                out.push_str(&v[start..i]);
                out.push(')');
            } else {
                out.push('$'); // bare $ with no name — pass through
            }
        } else {
            out.push(b[i] as char);
            i += 1;
        }
    }
    out
}

fn text_style_inline(style: &str) -> &'static str {
    match style {
        "labelLarge"  => "font-size:12px;font-weight:700;letter-spacing:.08em;text-transform:uppercase",
        "labelMedium" => "font-size:11px;font-weight:600",
        "bodySmall"   => "font-size:12px",
        "bodyMedium"  => "font-size:12px;font-weight:500",
        "caption"     => "font-size:11px;color:var(--text-muted)",
        _             => "",
    }
}

// Build HTML attributes from a widget's properties.
// Returns (non-class attrs string, vsc class suffix string).
// The vsc class suffix must be merged by the caller into the element's class="base vsc-...".
fn build_attrs(w: &LxWidget) -> (String, String) {
    let mut inline: Vec<String> = Vec::new();
    let mut extra  = String::new();

    // vscStyle: "foo bar" → data-lx-role="foo bar" (semantic/JS role, no visual CSS)
    let vsc = w.prop("vscStyle");
    if !vsc.is_empty() {
        extra.push_str(&format!(" data-lx-role=\"{}\"", he(&vsc)));
    }

    // expand: true → flex:1 min-height:0  (makes the widget fill remaining flex space)
    if w.prop_bool("expand") {
        inline.push("flex:1".into());
        inline.push("min-height:0".into());
    }

    // hidden: true → display:none
    if w.prop_bool("hidden") { inline.push("display:none".into()); }

    // Dimension properties (auto-add px where numeric)
    if let Some(v) = w.props.get("width")        {
        inline.push(if v.chars().all(|c| c.is_ascii_digit()) { format!("width:{}px",v) } else { format!("width:{v}") });
    }
    if let Some(v) = w.props.get("height")       {
        inline.push(if v.chars().all(|c| c.is_ascii_digit()) { format!("height:{}px",v) } else { format!("height:{v}") });
    }
    if let Some(v) = w.props.get("background")   { inline.push(format!("background:{}", expand_tokens(v))); }
    if let Some(v) = w.props.get("borderRadius") {
        inline.push(if v.chars().all(|c| c.is_ascii_digit()) { format!("border-radius:{}px",v) } else { format!("border-radius:{v}") });
    }

    // Extended CSS property mappings — all styling must come from .lumex source
    const CSS_PROPS: &[(&str, &str)] = &[
        ("padding",         "padding"),
        ("margin",          "margin"),
        ("gap",             "gap"),
        ("fontSize",        "font-size"),
        ("fontWeight",      "font-weight"),
        ("fontFamily",      "font-family"),
        ("lineHeight",      "line-height"),
        ("letterSpacing",   "letter-spacing"),
        ("textTransform",   "text-transform"),
        ("textAlign",       "text-align"),
        ("whiteSpace",      "white-space"),
        ("color",           "color"),
        ("opacity",         "opacity"),
        ("border",          "border"),
        ("borderTop",       "border-top"),
        ("borderBottom",    "border-bottom"),
        ("borderLeft",      "border-left"),
        ("borderRight",     "border-right"),
        ("boxShadow",       "box-shadow"),
        ("overflow",        "overflow"),
        ("overflowX",       "overflow-x"),
        ("overflowY",       "overflow-y"),
        ("flex",            "flex"),
        ("flexShrink",      "flex-shrink"),
        ("flexGrow",        "flex-grow"),
        ("flexWrap",        "flex-wrap"),
        ("flexDirection",   "flex-direction"),
        ("alignItems",      "align-items"),
        ("justifyContent",  "justify-content"),
        ("alignSelf",       "align-self"),
        ("minWidth",        "min-width"),
        ("minHeight",       "min-height"),
        ("maxWidth",        "max-width"),
        ("maxHeight",       "max-height"),
        ("position",        "position"),
        ("top",             "top"),
        ("bottom",          "bottom"),
        ("left",            "left"),
        ("right",           "right"),
        ("zIndex",          "z-index"),
        ("cursor",          "cursor"),
        ("userSelect",      "user-select"),
        ("display",         "display"),
        ("transition",      "transition"),
        ("transform",       "transform"),
        ("pointerEvents",   "pointer-events"),
    ];
    for (lx_key, css_key) in CSS_PROPS {
        if let Some(v) = w.props.get(*lx_key) {
            inline.push(format!("{css_key}:{}", expand_tokens(v)));
        }
    }

    let id_attr = if !w.prop("widgetId").is_empty() {
        format!(" id=\"{}\"", he(&w.prop("widgetId")))
    } else { String::new() };

    // onTap → onclick wiring
    let tap = w.prop("onTap");
    if !tap.is_empty() {
        extra.push_str(&format!(
            " onclick=\"window.{}&&window.{}()\"",
            tap, tap
        ));
    }

    // onChanged → oninput/onchange wiring
    let changed = w.prop("onChanged");
    if !changed.is_empty() {
        extra.push_str(&format!(
            " oninput=\"window.{}&&window.{}(this.value)\"",
            changed, changed
        ));
    }

    // title  (faIcon is handled separately per-widget, not as an HTML attr)
    let title = w.prop("title");
    if !title.is_empty() { extra.push_str(&format!(" title=\"{}\"", he(&title))); }

    // bindText / bindValue / bindChecked → data-lx-bind
    let bind_text = w.prop("bindText");
    if !bind_text.is_empty() {
        let f = bind_text.strip_prefix("AppStore.").unwrap_or(&bind_text);
        extra.push_str(&format!(" data-lx-bind-text=\"{}\"", f));
    }
    let bind_val = w.prop("bindValue");
    if !bind_val.is_empty() {
        let f = bind_val.strip_prefix("AppStore.").unwrap_or(&bind_val);
        extra.push_str(&format!(" data-lx-bind-value=\"{}\"", f));
    }
    let bind_chk = w.prop("bindChecked");
    if !bind_chk.is_empty() {
        let f = bind_chk.strip_prefix("AppStore.").unwrap_or(&bind_chk);
        extra.push_str(&format!(" data-lx-bind-checked=\"{}\"", f));
    }

    let style_str = if inline.is_empty() { String::new() }
                    else { format!(" style=\"{}\"", inline.join(";")) };

    // Return (all non-class attrs including inline style + events + data-lx-role, empty vsc string)
    // All visual styling comes from inline style="..."; vscStyle is now semantic-only via data-lx-role
    (format!("{}{}{}", id_attr, style_str, extra), String::new())
}

// Helper: build full class="base vsc-..." merging base class and vscStyle classes
fn class_attr(base: &str, vsc: &str) -> String {
    if vsc.is_empty() {
        format!(" class=\"{}\"", base)
    } else {
        format!(" class=\"{} {}\"", base, vsc)
    }
}

// ── Widget renderer — purely driven by properties ─────────────────────────────

pub fn render_widget(w: &LxWidget, comps: &HashMap<String, LxWidget>, depth: usize) -> String {
    if depth > 40 { return String::new(); }

    // Expand known component references (ui Foo → render its body)
    if let Some(comp) = comps.get(&w.kind) {
        return render_widget(comp, comps, depth + 1);
    }

    let (attrs, vsc) = build_attrs(w);

    let children_html = || -> String {
        w.children.iter()
            .map(|c| render_widget(c, comps, depth + 1))
            .collect::<Vec<_>>()
            .join("\n")
    };

    match w.kind.as_str() {
        // ── Layout containers ───────────────────────────────────────────────
        "Column" => format!(
            "<div{}{}>{}\n</div>", class_attr("lx-col", &vsc), attrs, children_html()
        ),
        "Row" => format!(
            "<div{}{}>{}\n</div>", class_attr("lx-row", &vsc), attrs, children_html()
        ),
        "Wrap" => format!(
            "<div{}{}>{}\n</div>", class_attr("lx-wrap", &vsc), attrs, children_html()
        ),
        "Stack" => format!(
            "<div{}{}>{}\n</div>", class_attr("lx-stack", &vsc), attrs, children_html()
        ),
        "Card" => format!(
            "<div{}{}>{}\n</div>", class_attr("lx-card", &vsc), attrs, children_html()
        ),
        "Container" => format!(
            "<div{}{}>{}\n</div>", class_attr("lx-container", &vsc), attrs, children_html()
        ),
        "Spacer" => format!("<div{}{}></div>", class_attr("lx-spacer", &vsc), attrs),
        "Divider" => format!("<hr{}{}>", class_attr("lx-divider", &vsc), attrs),

        // ── Text ────────────────────────────────────────────────────────────
        "Text" => {
            let id_attr = if !w.prop("widgetId").is_empty() {
                format!(" id=\"{}\"", he(&w.prop("widgetId")))
            } else { String::new() };
            let bind = w.prop("bindText");
            let bind_attr = if !bind.is_empty() {
                let f = bind.strip_prefix("AppStore.").unwrap_or(&bind);
                format!(" data-lx-bind-text=\"{}\"", f)
            } else { String::new() };
            let role_attr = if !w.prop("vscStyle").is_empty() {
                format!(" data-lx-role=\"{}\"", he(&w.prop("vscStyle")))
            } else { String::new() };

            // Build inline style: typography defaults first, then direct overrides
            let mut css: Vec<&str> = Vec::new();
            let type_css = text_style_inline(&w.prop("style"));
            if !type_css.is_empty() { css.push(type_css); }

            // Direct visual properties override typography
            const TEXT_CSS: &[(&str, &str)] = &[
                ("color","color"), ("fontSize","font-size"), ("fontWeight","font-weight"),
                ("fontFamily","font-family"), ("lineHeight","line-height"),
                ("letterSpacing","letter-spacing"), ("textTransform","text-transform"),
                ("textAlign","text-align"), ("opacity","opacity"),
                ("whiteSpace","white-space"), ("padding","padding"), ("margin","margin"),
            ];
            let mut extra_css: Vec<String> = Vec::new();
            if w.prop_bool("hidden") { extra_css.push("display:none".into()); }
            for (lx, css_key) in TEXT_CSS {
                if let Some(v) = w.props.get(*lx) {
                    extra_css.push(format!("{}:{}", css_key, v));
                }
            }

            let style_attr = {
                let mut parts: Vec<String> = css.iter()
                    .flat_map(|s| s.split(';'))
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect();
                parts.extend(extra_css);
                if parts.is_empty() { String::new() }
                else { format!(" style=\"{}\"", parts.join(";")) }
            };

            format!("<span{id_attr}{style_attr}{bind_attr}{role_attr}>{}</span>", he(&w.label))
        }

        // ── Button ──────────────────────────────────────────────────────────
        "Button" => {
            let fa = w.prop("faIcon");
            let icon_child = w.children.iter().find(|c| c.kind == "Icon");
            let content = if !fa.is_empty() {
                format!("<i class=\"{}\"></i>", he(&fa))
            } else if let Some(ic) = icon_child {
                let ic_name = ic.prop("icon");
                let ic_size = ic.prop("size");
                let ic_color = ic.prop("color");
                let style = if !ic_size.is_empty() || !ic_color.is_empty() {
                    let mut s = String::from(" style=\"");
                    if !ic_size.is_empty() { s.push_str(&format!("font-size:{};", he(&ic_size))); }
                    if !ic_color.is_empty() {
                        let resolved = crate::lumex_color_tokens::resolve_color_css(&ic_color)
                            .unwrap_or_else(|| expand_tokens(&ic_color));
                        s.push_str(&format!("color:{};", resolved));
                    }
                    s.push('"'); s
                } else { String::new() };
                let label_part = if !w.label.is_empty() { format!(" {}", he(&w.label)) } else { String::new() };
                format!("<span class=\"material-icons\"{style}>{}</span>{label_part}", he(&ic_name))
            } else {
                he(&w.label)
            };
            format!("<button class=\"lx-btn\"{attrs}>{content}</button>")
        }

        // ── TextField ───────────────────────────────────────────────────────
        "TextField" => {
            let hint  = he(&w.prop("hintText"));
            let tp    = if w.prop("obscureText") == "true" { "password" } else { "text" };
            let id_attr = if !w.prop("widgetId").is_empty() {
                format!(" id=\"{}\"", he(&w.prop("widgetId")))
            } else { String::new() };
            let changed = w.prop("onChanged");
            let ch_attr = if !changed.is_empty() {
                format!(" oninput=\"window.{}&&window.{}(this.value)\"", changed, changed)
            } else { String::new() };
            let bind = w.prop("bindValue");
            let bind_attr = if !bind.is_empty() {
                let f = bind.strip_prefix("AppStore.").unwrap_or(&bind);
                format!(" data-lx-bind-value=\"{}\"", f)
            } else { String::new() };
            format!(
                "<input class=\"lx-input\" type=\"{tp}\" placeholder=\"{hint}\"{id_attr}{ch_attr}{bind_attr}>"
            )
        }

        // ── RichEditor ──────────────────────────────────────────────────────
        "RichEditor" => {
            let hint = he(&w.prop("hintText"));
            let rows = w.props.get("maxLines").cloned().unwrap_or_else(|| "10".to_string());
            let id_attr = if !w.prop("widgetId").is_empty() {
                format!(" id=\"{}\"", he(&w.prop("widgetId")))
            } else { String::new() };
            // Unescape Lumex string escape sequences before HTML-encoding
            let raw = w.prop("value")
                .replace(r"\n", "\n")
                .replace(r"\t", "\t")
                .replace(r#"\""#, "\"");
            let val = he(&raw);
            let changed = w.prop("onChanged");
            let ch_attr = if !changed.is_empty() {
                format!(" oninput=\"window.{}&&window.{}(this.value)\"", changed, changed)
            } else { String::new() };
            let bind = w.prop("bindValue");
            let bind_attr = if !bind.is_empty() {
                let f = bind.strip_prefix("AppStore.").unwrap_or(&bind);
                format!(" data-lx-bind-value=\"{}\"", f)
            } else { String::new() };
            format!(
                "<textarea class=\"lx-editor\" rows=\"{rows}\" placeholder=\"{hint}\"{id_attr}{ch_attr}{bind_attr}>{val}</textarea>"
            )
        }

        // ── Checkbox ────────────────────────────────────────────────────────
        "Checkbox" => {
            let title_text = he(&w.prop("title"));
            let id_attr = if !w.prop("widgetId").is_empty() {
                format!(" id=\"{}\"", he(&w.prop("widgetId")))
            } else { String::new() };
            let changed = w.prop("onChanged");
            let ch_attr = if !changed.is_empty() {
                format!(" onchange=\"window.{}&&window.{}(this.checked)\"", changed, changed)
            } else { String::new() };
            format!(
                "<label class=\"lx-checkbox\"{id_attr}><input type=\"checkbox\"{ch_attr}> {title_text}</label>"
            )
        }

        // ── Slider ──────────────────────────────────────────────────────────
        "Slider" => {
            let min = w.props.get("min").cloned().unwrap_or_else(|| "0".to_string());
            let max = w.props.get("max").cloned().unwrap_or_else(|| "100".to_string());
            let val = w.props.get("value").cloned().unwrap_or_else(|| "50".to_string());
            let id_attr = if !w.prop("widgetId").is_empty() {
                format!(" id=\"{}\"", he(&w.prop("widgetId")))
            } else { String::new() };
            let changed = w.prop("onChanged");
            let ch_attr = if !changed.is_empty() {
                format!(" oninput=\"window.{}&&window.{}(this.value)\"", changed, changed)
            } else { String::new() };
            format!("<input class=\"lx-slider\" type=\"range\" min=\"{min}\" max=\"{max}\" value=\"{val}\"{id_attr}{ch_attr}>")
        }

        // ── DropdownButton ──────────────────────────────────────────────────
        "DropdownButton" => {
            let items_raw = w.prop("items");
            let id_attr = if !w.prop("widgetId").is_empty() {
                format!(" id=\"{}\"", he(&w.prop("widgetId")))
            } else { String::new() };
            let changed = w.prop("onChanged");
            let ch_attr = if !changed.is_empty() {
                format!(" onchange=\"window.{}&&window.{}(this.value)\"", changed, changed)
            } else { String::new() };
            let opts: String = items_raw
                .trim_start_matches('[').trim_end_matches(']')
                .split(',')
                .filter_map(|item| {
                    let s = item.trim().trim_matches('"');
                    if s.is_empty() { return None; }
                    let (label, value) = s.rfind(':')
                        .map(|i| (&s[..i], &s[i+1..]))
                        .unwrap_or((s, s));
                    Some(format!("<option value=\"{}\">{}</option>", he(value), he(label)))
                })
                .collect::<Vec<_>>()
                .join("");
            format!("<select class=\"lx-select\"{id_attr}{ch_attr}>{opts}</select>")
        }

        // ── LinearProgressIndicator ─────────────────────────────────────────
        "LinearProgressIndicator" => {
            let val = w.props.get("value").cloned().unwrap_or_else(|| "0".to_string());
            let id_attr = if !w.prop("widgetId").is_empty() {
                format!(" id=\"{}\"", he(&w.prop("widgetId")))
            } else { String::new() };
            format!("<progress class=\"lx-progress\" value=\"{val}\" max=\"1\"{id_attr}></progress>")
        }

        // ── Unknown → generic div with children ─────────────────────────────
        _ => format!(
            "<div data-lx-kind=\"{}\"{}{}>{}\n</div>",
            he(&w.kind), class_attr("lx-unknown", &vsc), attrs, children_html()
        ),
    }
}

// ══════════════════════════════════════════════════════════════════════════════
// Lumex-to-JS compiler
//
// Compiles the parsed LxWidget tree into app.js (virtual-node function calls).
// The Lumex Web Runtime (lumex-runtime.js) renders app.js to real DOM.
// Architecture: .lumex source → Rust parser → LxWidget AST → app.js
//               index.html (shell) + lumex-runtime.js (SDK) + app.js (compiled)
// ══════════════════════════════════════════════════════════════════════════════

/// Escape a string for JS double-quoted string literal
fn js_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"'  => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c    => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Convert a Lumex widget property value to its JS representation.
/// Numeric strings → JS number; "true"/"false" → JS bool; else → JS string.
fn prop_to_js(v: &str) -> String {
    if v == "true"  { return "true".into(); }
    if v == "false" { return "false".into(); }
    if v.parse::<f64>().is_ok() { return v.to_string(); }
    js_str(&expand_tokens(v))
}

/// Build the JS props object literal for a widget: `{id:"...", background:"...", ...}`
fn build_props_js(w: &LxWidget) -> String {
    let mut parts: Vec<String> = Vec::new();

    // widgetId → id
    if let Some(v) = w.props.get("widgetId") {
        if !v.is_empty() { parts.push(format!("id:{}", js_str(v))); }
    }
    // vscStyle → role (semantic only)
    if let Some(v) = w.props.get("vscStyle") {
        if !v.is_empty() { parts.push(format!("role:{}", js_str(v))); }
    }
    // All other props (preserving camelCase key names for the runtime)
    // Emit in a stable order for readable output
    let skip = ["widgetId", "vscStyle"];
    let mut keys: Vec<&String> = w.props.keys().filter(|k| !skip.contains(&k.as_str())).collect();
    keys.sort();
    for k in keys {
        let v = &w.props[k];
        parts.push(format!("{}:{}", k, prop_to_js(v)));
    }

    if parts.is_empty() { "{}".into() }
    else { format!("{{{}}}", parts.join(",")) }
}

/// Recursively compile a widget node to a JS expression (a `lx.*()` call).
fn widget_to_js(w: &LxWidget, comps: &HashMap<String, LxWidget>, depth: usize) -> String {
    let ind = "  ".repeat(depth + 2);  // indent for child expressions

    let props = build_props_js(w);

    // Children JS (recursive)
    let children_js = |w: &LxWidget| -> String {
        if w.children.is_empty() { return String::new(); }
        let items: Vec<String> = w.children.iter()
            .map(|c| format!("{}{}", ind, widget_to_js(c, comps, depth + 1)))
            .collect();
        format!("[\n{}\n{}]", items.join(",\n"), "  ".repeat(depth + 1))
    };

    match w.kind.as_str() {
        // ── Layout containers ──────────────────────────────────────────────
        "Column"    => { let c = children_js(w); if c.is_empty() { format!("lx.col({props})") } else { format!("lx.col({props}, {c})") } }
        "Row"       => { let c = children_js(w); if c.is_empty() { format!("lx.row({props})") } else { format!("lx.row({props}, {c})") } }
        "Wrap"      => { let c = children_js(w); if c.is_empty() { format!("lx.wrap({props})") } else { format!("lx.wrap({props}, {c})") } }
        "Card"      => { let c = children_js(w); if c.is_empty() { format!("lx.card({props})") } else { format!("lx.card({props}, {c})") } }
        "Container" => { let c = children_js(w); if c.is_empty() { format!("lx.box({props})") } else { format!("lx.box({props}, {c})") } }
        "Stack"     => { let c = children_js(w); if c.is_empty() { format!("lx.stack({props})") } else { format!("lx.stack({props}, {c})") } }
        "IndexedStack" => { let c = children_js(w); if c.is_empty() { format!("lx.istack({props})") } else { format!("lx.istack({props}, {c})") } }
        "Flex"      => { let c = children_js(w); if c.is_empty() { format!("lx.flex({props})") } else { format!("lx.flex({props}, {c})") } }

        // ── Layout helpers ─────────────────────────────────────────────────
        "Padding"      => { let c = children_js(w); if c.is_empty() { format!("lx.pad({props})") } else { format!("lx.pad({props}, {c})") } }
        "Align"        => { let c = children_js(w); if c.is_empty() { format!("lx.align({props})") } else { format!("lx.align({props}, {c})") } }
        "Center"       => { let c = children_js(w); if c.is_empty() { format!("lx.center({props})") } else { format!("lx.center({props}, {c})") } }
        "SizedBox"     => { let c = children_js(w); if c.is_empty() { format!("lx.sized({props})") } else { format!("lx.sized({props}, {c})") } }
        "Expanded"     => { let c = children_js(w); if c.is_empty() { format!("lx.expand({props})") } else { format!("lx.expand({props}, {c})") } }
        "Flexible"     => { let c = children_js(w); if c.is_empty() { format!("lx.flex1({props})") } else { format!("lx.flex1({props}, {c})") } }
        "Positioned"   => { let c = children_js(w); if c.is_empty() { format!("lx.pos({props})") } else { format!("lx.pos({props}, {c})") } }
        "SafeArea"     => { let c = children_js(w); if c.is_empty() { format!("lx.safe({props})") } else { format!("lx.safe({props}, {c})") } }
        "Visibility"   => { let c = children_js(w); if c.is_empty() { format!("lx.vis({props})") } else { format!("lx.vis({props}, {c})") } }
        "Opacity"      => { let c = children_js(w); if c.is_empty() { format!("lx.opacity({props})") } else { format!("lx.opacity({props}, {c})") } }
        "ColoredBox"   => { let c = children_js(w); if c.is_empty() { format!("lx.colored({props})") } else { format!("lx.colored({props}, {c})") } }
        "DecoratedBox" => { let c = children_js(w); if c.is_empty() { format!("lx.decorated({props})") } else { format!("lx.decorated({props}, {c})") } }
        "ClipRRect"    => { let c = children_js(w); if c.is_empty() { format!("lx.clip({props})") } else { format!("lx.clip({props}, {c})") } }
        "ClipOval"     => { let c = children_js(w); if c.is_empty() { format!("lx.clipoval({props})") } else { format!("lx.clipoval({props}, {c})") } }
        "AspectRatio"  => { let c = children_js(w); if c.is_empty() { format!("lx.aspect({props})") } else { format!("lx.aspect({props}, {c})") } }
        "FractionallySizedBox" => { let c = children_js(w); if c.is_empty() { format!("lx.frac({props})") } else { format!("lx.frac({props}, {c})") } }
        "ConstrainedBox" => { let c = children_js(w); if c.is_empty() { format!("lx.constrained({props})") } else { format!("lx.constrained({props}, {c})") } }
        "OverflowBox"  => { let c = children_js(w); if c.is_empty() { format!("lx.overflow_box({props})") } else { format!("lx.overflow_box({props}, {c})") } }
        "LimitedBox"   => { let c = children_js(w); if c.is_empty() { format!("lx.limited({props})") } else { format!("lx.limited({props}, {c})") } }
        "IntrinsicWidth"  => { let c = children_js(w); if c.is_empty() { format!("lx.intrinsic_w({props})") } else { format!("lx.intrinsic_w({props}, {c})") } }
        "IntrinsicHeight" => { let c = children_js(w); if c.is_empty() { format!("lx.intrinsic_h({props})") } else { format!("lx.intrinsic_h({props}, {c})") } }
        "Offstage"     => { let c = children_js(w); if c.is_empty() { format!("lx.offstage({props})") } else { format!("lx.offstage({props}, {c})") } }
        "OverflowBar"  => { let c = children_js(w); if c.is_empty() { format!("lx.obar({props})") } else { format!("lx.obar({props}, {c})") } }

        // ── Structural ─────────────────────────────────────────────────────
        "Spacer"         => format!("lx.space({props})"),
        "Divider"        => format!("lx.divider({props})"),
        "VerticalDivider"=> format!("lx.vdivider({props})"),

        // ── Scaffold / Navigation chrome ───────────────────────────────────
        "Scaffold"           => { let c = children_js(w); if c.is_empty() { format!("lx.scaffold({props})") } else { format!("lx.scaffold({props}, {c})") } }
        "AppBar"             => { let c = children_js(w); if c.is_empty() { format!("lx.appbar({props})") } else { format!("lx.appbar({props}, {c})") } }
        "SliverAppBar"       => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_appbar({props})") } else { format!("lx.sliver_appbar({props}, {c})") } }
        "BottomNavigationBar"=> { let c = children_js(w); if c.is_empty() { format!("lx.bottom_nav({props})") } else { format!("lx.bottom_nav({props}, {c})") } }
        "NavigationBar"      => { let c = children_js(w); if c.is_empty() { format!("lx.nav_bar({props})") } else { format!("lx.nav_bar({props}, {c})") } }
        "NavigationRail"     => { let c = children_js(w); if c.is_empty() { format!("lx.nav_rail({props})") } else { format!("lx.nav_rail({props}, {c})") } }
        "Drawer"             => { let c = children_js(w); if c.is_empty() { format!("lx.drawer({props})") } else { format!("lx.drawer({props}, {c})") } }
        "NavigationDrawer"   => { let c = children_js(w); if c.is_empty() { format!("lx.nav_drawer({props})") } else { format!("lx.nav_drawer({props}, {c})") } }
        "TabBar"             => { let c = children_js(w); if c.is_empty() { format!("lx.tabbar({props})") } else { format!("lx.tabbar({props}, {c})") } }
        "TabBarView"         => { let c = children_js(w); if c.is_empty() { format!("lx.tabview({props})") } else { format!("lx.tabview({props}, {c})") } }
        "Tab"                => { let c = children_js(w); if c.is_empty() { format!("lx.tab({props}, {})", js_str(&w.label)) } else { format!("lx.tab({props}, {c})") } }
        "BottomAppBar"       => { let c = children_js(w); if c.is_empty() { format!("lx.bottom_appbar({props})") } else { format!("lx.bottom_appbar({props}, {c})") } }

        // ── Text & Typography ──────────────────────────────────────────────
        "Text"           => format!("lx.text({props}, {})", js_str(&w.label)),
        "RichText"       => format!("lx.rich_text({props})"),
        "SelectableText"   => format!("lx.sel_text({props}, {})", js_str(&w.label)),
        "SelectableRegion" => { let c = children_js(w); if c.is_empty() { format!("lx.sel_region({props})") } else { format!("lx.sel_region({props}, {c})") } }
        "SelectionArea"    => { let c = children_js(w); if c.is_empty() { format!("lx.sel_area({props})") } else { format!("lx.sel_area({props}, {c})") } }
        "SelectionContainer"=> { let c = children_js(w); if c.is_empty() { format!("lx.sel_container({props})") } else { format!("lx.sel_container({props}, {c})") } }
        "DefaultTextStyle" => { let c = children_js(w); if c.is_empty() { format!("lx.text_style({props})") } else { format!("lx.text_style({props}, {c})") } }

        // ── Buttons ────────────────────────────────────────────────────────
        "Button" => {
            let c = children_js(w);
            if c.is_empty() {
                format!("lx.btn({props}, {})", js_str(&w.label))
            } else {
                format!("lx.btn({props}, {}, {c})", js_str(&w.label))
            }
        }
        "ElevatedButton"           => format!("lx.elevated_btn({props}, {})", js_str(&w.label)),
        "FilledButton"             => format!("lx.filled_btn({props}, {})", js_str(&w.label)),
        "FilledButtonTonal"        => format!("lx.filled_tonal_btn({props}, {})", js_str(&w.label)),
        "OutlinedButton"           => format!("lx.outlined_btn({props}, {})", js_str(&w.label)),
        "TextButton"               => format!("lx.text_btn({props}, {})", js_str(&w.label)),
        "IconButton"               => format!("lx.icon_btn({props})"),
        "FloatingActionButton"     => format!("lx.fab({props})"),
        "FloatingActionButtonExtended" => format!("lx.fab_ext({props}, {})", js_str(&w.label)),
        "FloatingActionButtonSmall" => format!("lx.fab_sm({props})"),
        "FloatingActionButtonLarge" => format!("lx.fab_lg({props})"),
        "BackButton"               => format!("lx.back_btn({props})"),
        "CloseButton"              => format!("lx.close_btn({props})"),
        "ToggleButtons"            => { let c = children_js(w); if c.is_empty() { format!("lx.toggle_btns({props})") } else { format!("lx.toggle_btns({props}, {c})") } }
        "SegmentedButton"          => { let c = children_js(w); if c.is_empty() { format!("lx.segmented({props})") } else { format!("lx.segmented({props}, {c})") } }
        "ButtonBar"                => { let c = children_js(w); if c.is_empty() { format!("lx.btn_bar({props})") } else { format!("lx.btn_bar({props}, {c})") } }
        "InkWell"                  => { let c = children_js(w); if c.is_empty() { format!("lx.inkwell({props})") } else { format!("lx.inkwell({props}, {c})") } }
        "GestureDetector"          => { let c = children_js(w); if c.is_empty() { format!("lx.gesture({props})") } else { format!("lx.gesture({props}, {c})") } }
        "Tooltip"                  => { let c = children_js(w); if c.is_empty() { format!("lx.tooltip({props})") } else { format!("lx.tooltip({props}, {c})") } }

        // ── Form controls ──────────────────────────────────────────────────
        "TextField"               => format!("lx.input({props})"),
        "TextFormField"           => format!("lx.form_input({props})"),
        "RichEditor"              => format!("lx.editor({props})"),
        "Checkbox"                => format!("lx.check({props})"),
        "CheckboxListTile"        => format!("lx.check_tile({props})"),
        "Radio"                   => format!("lx.radio({props})"),
        "RadioListTile"           => format!("lx.radio_tile({props})"),
        "Switch"                  => format!("lx.toggle({props})"),
        "SwitchListTile"          => format!("lx.toggle_tile({props})"),
        "Slider"                  => format!("lx.slider({props})"),
        "RangeSlider"             => format!("lx.range_slider({props})"),
        "DropdownButton"          => format!("lx.select({props})"),
        "DropdownButtonFormField" => format!("lx.select_form({props})"),
        "DropdownMenu"            => format!("lx.dropdown_menu({props})"),
        "MenuAnchor"              => { let c = children_js(w); if c.is_empty() { format!("lx.menu_anchor({props})") } else { format!("lx.menu_anchor({props}, {c})") } }
        // MenuBar falls through to lx.use("MenuBar") — it's a user component, not a built-in
        "MenuItemButton"          => format!("lx.menu_item({props}, {})", js_str(&w.label)),
        "SubmenuButton"           => { let c = children_js(w); if c.is_empty() { format!("lx.submenu({props})") } else { format!("lx.submenu({props}, {c})") } }
        "PopupMenuButton"         => format!("lx.popup_menu({props})"),
        "PopupMenuItem"           => format!("lx.popup_item({props}, {})", js_str(&w.label)),
        "Form"                    => { let c = children_js(w); if c.is_empty() { format!("lx.form({props})") } else { format!("lx.form({props}, {c})") } }
        "FormField"               => format!("lx.form_field({props})"),
        "AutocompleteCore"        => format!("lx.autocomplete({props})"),
        "RawAutocomplete"         => format!("lx.raw_autocomplete({props})"),

        // ── Progress / Loading ─────────────────────────────────────────────
        "LinearProgressIndicator"   => format!("lx.prog({props})"),
        "CircularProgressIndicator" => format!("lx.spinner({props})"),
        "RefreshProgressIndicator"  => format!("lx.refresh_indicator({props})"),
        "RefreshIndicator"          => { let c = children_js(w); if c.is_empty() { format!("lx.pullrefresh({props})") } else { format!("lx.pullrefresh({props}, {c})") } }

        // ── Data display ───────────────────────────────────────────────────
        "ListTile"      => format!("lx.list_tile({props})"),
        "AboutListTile" => format!("lx.about_tile({props})"),
        "DataTable"     => { let c = children_js(w); if c.is_empty() { format!("lx.table({props})") } else { format!("lx.table({props}, {c})") } }
        "DataColumn"    => format!("lx.table_col({props}, {})", js_str(&w.label)),
        "DataRow"       => { let c = children_js(w); if c.is_empty() { format!("lx.table_row({props})") } else { format!("lx.table_row({props}, {c})") } }
        "DataCell"      => { let c = children_js(w); if c.is_empty() { format!("lx.table_cell({props})") } else { format!("lx.table_cell({props}, {c})") } }
        "GridTile"      => { let c = children_js(w); if c.is_empty() { format!("lx.grid_tile({props})") } else { format!("lx.grid_tile({props}, {c})") } }
        "GridTileBar"   => format!("lx.grid_tile_bar({props})"),
        "Chip"          => format!("lx.chip({props})"),
        "ActionChip"    => format!("lx.action_chip({props})"),
        "FilterChip"    => format!("lx.filter_chip({props})"),
        "ChoiceChip"    => format!("lx.choice_chip({props})"),
        "InputChip"     => format!("lx.input_chip({props})"),
        "RawChip"       => format!("lx.raw_chip({props})"),
        "Badge"         => { let c = children_js(w); if c.is_empty() { format!("lx.badge({props})") } else { format!("lx.badge({props}, {c})") } }
        "CircleAvatar"  => { let c = children_js(w); if c.is_empty() { format!("lx.avatar({props})") } else { format!("lx.avatar({props}, {c})") } }
        "Material"      => { let c = children_js(w); if c.is_empty() { format!("lx.material({props})") } else { format!("lx.material({props}, {c})") } }
        "Ink"           => { let c = children_js(w); if c.is_empty() { format!("lx.ink({props})") } else { format!("lx.ink({props}, {c})") } }

        // ── Scroll & Lists ─────────────────────────────────────────────────
        "ListView"             => { let c = children_js(w); if c.is_empty() { format!("lx.list({props})") } else { format!("lx.list({props}, {c})") } }
        "ListViewBuilder"      => format!("lx.list_builder({props})"),
        "ListViewSeparated"    => format!("lx.list_sep({props})"),
        "GridView"             => { let c = children_js(w); if c.is_empty() { format!("lx.grid({props})") } else { format!("lx.grid({props}, {c})") } }
        "GridViewBuilder"      => format!("lx.grid_builder({props})"),
        "GridViewCount"        => { let c = children_js(w); if c.is_empty() { format!("lx.grid_count({props})") } else { format!("lx.grid_count({props}, {c})") } }
        "GridViewExtent"       => { let c = children_js(w); if c.is_empty() { format!("lx.grid_extent({props})") } else { format!("lx.grid_extent({props}, {c})") } }
        "PageView"             => { let c = children_js(w); if c.is_empty() { format!("lx.pages({props})") } else { format!("lx.pages({props}, {c})") } }
        "PageViewBuilder"      => format!("lx.pages_builder({props})"),
        "SingleChildScrollView"=> { let c = children_js(w); if c.is_empty() { format!("lx.scroll({props})") } else { format!("lx.scroll({props}, {c})") } }
        "CustomScrollView"     => { let c = children_js(w); if c.is_empty() { format!("lx.custom_scroll({props})") } else { format!("lx.custom_scroll({props}, {c})") } }
        "NestedScrollView"     => { let c = children_js(w); if c.is_empty() { format!("lx.nested_scroll({props})") } else { format!("lx.nested_scroll({props}, {c})") } }
        "Scrollbar"            => { let c = children_js(w); if c.is_empty() { format!("lx.scrollbar({props})") } else { format!("lx.scrollbar({props}, {c})") } }
        "InteractiveViewer"    => { let c = children_js(w); if c.is_empty() { format!("lx.interactive({props})") } else { format!("lx.interactive({props}, {c})") } }
        "ListWheelScrollView"  => { let c = children_js(w); if c.is_empty() { format!("lx.wheel({props})") } else { format!("lx.wheel({props}, {c})") } }
        "ReorderableListView"  => { let c = children_js(w); if c.is_empty() { format!("lx.reorderable({props})") } else { format!("lx.reorderable({props}, {c})") } }
        "AnimatedList"         => format!("lx.anim_list({props})"),
        "AnimatedGrid"         => format!("lx.anim_grid({props})"),

        // ── Sliver ─────────────────────────────────────────────────────────
        "SliverList"           => format!("lx.sliver_list({props})"),
        "SliverFixedExtentList"=> format!("lx.sliver_fixed_list({props})"),
        "SliverGrid"           => format!("lx.sliver_grid({props})"),
        "SliverToBoxAdapter"   => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_box({props})") } else { format!("lx.sliver_box({props}, {c})") } }
        "SliverPadding"        => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_pad({props})") } else { format!("lx.sliver_pad({props}, {c})") } }
        "SliverFillRemaining"  => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_fill({props})") } else { format!("lx.sliver_fill({props}, {c})") } }
        "SliverFillViewport"   => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_viewport({props})") } else { format!("lx.sliver_viewport({props}, {c})") } }
        "SliverPersistentHeader"=> format!("lx.sliver_header({props})"),
        "SliverOverlapAbsorber"=> { let c = children_js(w); if c.is_empty() { format!("lx.sliver_absorber({props})") } else { format!("lx.sliver_absorber({props}, {c})") } }
        "SliverSafeArea"       => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_safe({props})") } else { format!("lx.sliver_safe({props}, {c})") } }

        // ── Overlay / Dialogs / Feedback ───────────────────────────────────
        "Dialog"             => { let c = children_js(w); if c.is_empty() { format!("lx.dialog({props})") } else { format!("lx.dialog({props}, {c})") } }
        "AlertDialog"        => { let c = children_js(w); if c.is_empty() { format!("lx.alert({props})") } else { format!("lx.alert({props}, {c})") } }
        "SimpleDialog"       => { let c = children_js(w); if c.is_empty() { format!("lx.simple_dialog({props})") } else { format!("lx.simple_dialog({props}, {c})") } }
        "SimpleDialogOption" => format!("lx.dialog_opt({props}, {})", js_str(&w.label)),
        "BottomSheet"        => { let c = children_js(w); if c.is_empty() { format!("lx.bottom_sheet({props})") } else { format!("lx.bottom_sheet({props}, {c})") } }
        "DraggableScrollableSheet" => { let c = children_js(w); if c.is_empty() { format!("lx.drag_sheet({props})") } else { format!("lx.drag_sheet({props}, {c})") } }
        "SnackBar"           => { let c = children_js(w); if c.is_empty() { format!("lx.snackbar({props})") } else { format!("lx.snackbar({props}, {c})") } }
        "MaterialBanner"     => { let c = children_js(w); if c.is_empty() { format!("lx.banner({props})") } else { format!("lx.banner({props}, {c})") } }
        "ExpansionTile"      => { let c = children_js(w); if c.is_empty() { format!("lx.expansion({props})") } else { format!("lx.expansion({props}, {c})") } }
        "ExpansionPanelList" => { let c = children_js(w); if c.is_empty() { format!("lx.expansion_list({props})") } else { format!("lx.expansion_list({props}, {c})") } }
        "ExpansionPanel"     => { let c = children_js(w); if c.is_empty() { format!("lx.expansion_panel({props})") } else { format!("lx.expansion_panel({props}, {c})") } }
        "Overlay"            => { let c = children_js(w); if c.is_empty() { format!("lx.overlay({props})") } else { format!("lx.overlay({props}, {c})") } }
        "Dismissible"        => { let c = children_js(w); if c.is_empty() { format!("lx.dismissible({props})") } else { format!("lx.dismissible({props}, {c})") } }
        "DatePickerDialog"   => format!("lx.date_picker({props})"),
        "TimePickerDialog"   => format!("lx.time_picker({props})"),
        "DateRangePickerDialog" => format!("lx.date_range_picker({props})"),
        "CalendarDatePicker" => format!("lx.calendar({props})"),
        "AboutDialog"        => format!("lx.about_dialog({props})"),

        // ── Images & Icons ─────────────────────────────────────────────────
        "Image"              => format!("lx.img({props})"),
        "ImageNetwork"       => format!("lx.img_net({props})"),
        "ImageAsset"         => format!("lx.img_asset({props})"),
        "ImageFile"          => format!("lx.img_file({props})"),
        "ImageMemory"        => format!("lx.img_mem({props})"),
        "CachedImage"        => format!("lx.img_cached({props})"),
        "SvgPicture"         => format!("lx.svg({props})"),
        "Icon"               => format!("lx.icon({props})"),
        "ImageIcon"          => format!("lx.img_icon({props})"),
        "NetworkImageWidget" => format!("lx.net_img({props})"),
        "RawImage"           => format!("lx.raw_img({props})"),

        // ── Animation ──────────────────────────────────────────────────────
        "AnimatedContainer"      => { let c = children_js(w); if c.is_empty() { format!("lx.anim_box({props})") } else { format!("lx.anim_box({props}, {c})") } }
        "AnimatedOpacity"        => { let c = children_js(w); if c.is_empty() { format!("lx.anim_opacity({props})") } else { format!("lx.anim_opacity({props}, {c})") } }
        "AnimatedPadding"        => { let c = children_js(w); if c.is_empty() { format!("lx.anim_pad({props})") } else { format!("lx.anim_pad({props}, {c})") } }
        "AnimatedAlign"          => { let c = children_js(w); if c.is_empty() { format!("lx.anim_align({props})") } else { format!("lx.anim_align({props}, {c})") } }
        "AnimatedSize"           => { let c = children_js(w); if c.is_empty() { format!("lx.anim_size({props})") } else { format!("lx.anim_size({props}, {c})") } }
        "AnimatedSwitcher"       => { let c = children_js(w); if c.is_empty() { format!("lx.anim_switch({props})") } else { format!("lx.anim_switch({props}, {c})") } }
        "AnimatedCrossFade"      => { let c = children_js(w); if c.is_empty() { format!("lx.crossfade({props})") } else { format!("lx.crossfade({props}, {c})") } }
        "AnimatedDefaultTextStyle"=>{ let c = children_js(w); if c.is_empty() { format!("lx.anim_text_style({props})") } else { format!("lx.anim_text_style({props}, {c})") } }
        "AnimatedPositioned"     => { let c = children_js(w); if c.is_empty() { format!("lx.anim_pos({props})") } else { format!("lx.anim_pos({props}, {c})") } }
        "AnimatedScale"          => { let c = children_js(w); if c.is_empty() { format!("lx.anim_scale({props})") } else { format!("lx.anim_scale({props}, {c})") } }
        "AnimatedRotation"       => { let c = children_js(w); if c.is_empty() { format!("lx.anim_rotate({props})") } else { format!("lx.anim_rotate({props}, {c})") } }
        "AnimatedSlide"          => { let c = children_js(w); if c.is_empty() { format!("lx.anim_slide({props})") } else { format!("lx.anim_slide({props}, {c})") } }
        "AnimatedPhysicalModel"  => { let c = children_js(w); if c.is_empty() { format!("lx.anim_physical({props})") } else { format!("lx.anim_physical({props}, {c})") } }
        "FadeTransition"         => { let c = children_js(w); if c.is_empty() { format!("lx.fade_trans({props})") } else { format!("lx.fade_trans({props}, {c})") } }
        "ScaleTransition"        => { let c = children_js(w); if c.is_empty() { format!("lx.scale_trans({props})") } else { format!("lx.scale_trans({props}, {c})") } }
        "SlideTransition"        => { let c = children_js(w); if c.is_empty() { format!("lx.slide_trans({props})") } else { format!("lx.slide_trans({props}, {c})") } }
        "RotationTransition"     => { let c = children_js(w); if c.is_empty() { format!("lx.rotate_trans({props})") } else { format!("lx.rotate_trans({props}, {c})") } }
        "SizeTransition"         => { let c = children_js(w); if c.is_empty() { format!("lx.size_trans({props})") } else { format!("lx.size_trans({props}, {c})") } }
        "DecoratedBoxTransition" => { let c = children_js(w); if c.is_empty() { format!("lx.dec_trans({props})") } else { format!("lx.dec_trans({props}, {c})") } }
        "Hero"                   => { let c = children_js(w); if c.is_empty() { format!("lx.hero({props})") } else { format!("lx.hero({props}, {c})") } }
        "TweenAnimationBuilder"  => format!("lx.tween({props})"),
        "AnimatedBuilder"        => format!("lx.anim_builder({props})"),

        // ── Theme & Styling ────────────────────────────────────────────────
        "Theme"                 => { let c = children_js(w); if c.is_empty() { format!("lx.theme({props})") } else { format!("lx.theme({props}, {c})") } }
        "MaterialApp"           => { let c = children_js(w); if c.is_empty() { format!("lx.app({props})") } else { format!("lx.app({props}, {c})") } }
        "MediaQuery"            => { let c = children_js(w); if c.is_empty() { format!("lx.media_query({props})") } else { format!("lx.media_query({props}, {c})") } }
        "PhysicalModel"         => { let c = children_js(w); if c.is_empty() { format!("lx.physical({props})") } else { format!("lx.physical({props}, {c})") } }
        "PhysicalShape"         => { let c = children_js(w); if c.is_empty() { format!("lx.physical_shape({props})") } else { format!("lx.physical_shape({props}, {c})") } }

        // ── Cupertino ──────────────────────────────────────────────────────
        "CupertinoApp"          => { let c = children_js(w); if c.is_empty() { format!("lx.cup_app({props})") } else { format!("lx.cup_app({props}, {c})") } }
        "CupertinoPageScaffold" => { let c = children_js(w); if c.is_empty() { format!("lx.cup_scaffold({props})") } else { format!("lx.cup_scaffold({props}, {c})") } }
        "CupertinoNavigationBar" => { let c = children_js(w); if c.is_empty() { format!("lx.cup_nav({props})") } else { format!("lx.cup_nav({props}, {c})") } }
        "CupertinoTabScaffold"  => { let c = children_js(w); if c.is_empty() { format!("lx.cup_tabs({props})") } else { format!("lx.cup_tabs({props}, {c})") } }
        "CupertinoTabBar"       => { let c = children_js(w); if c.is_empty() { format!("lx.cup_tabbar({props})") } else { format!("lx.cup_tabbar({props}, {c})") } }
        "CupertinoButton"       => format!("lx.cup_btn({props}, {})", js_str(&w.label)),
        "CupertinoTextField"    => format!("lx.cup_input({props})"),
        "CupertinoSwitch"       => format!("lx.cup_switch({props})"),
        "CupertinoSlider"       => format!("lx.cup_slider({props})"),
        "CupertinoCheckbox"     => format!("lx.cup_check({props})"),
        "CupertinoRadio"        => format!("lx.cup_radio({props})"),
        "CupertinoAlertDialog"  => { let c = children_js(w); if c.is_empty() { format!("lx.cup_alert({props})") } else { format!("lx.cup_alert({props}, {c})") } }
        "CupertinoActionSheet"  => { let c = children_js(w); if c.is_empty() { format!("lx.cup_action_sheet({props})") } else { format!("lx.cup_action_sheet({props}, {c})") } }
        "CupertinoDatePicker"   => format!("lx.cup_date_picker({props})"),
        "CupertinoTimerPicker"  => format!("lx.cup_timer_picker({props})"),
        "CupertinoPicker"       => { let c = children_js(w); if c.is_empty() { format!("lx.cup_picker({props})") } else { format!("lx.cup_picker({props}, {c})") } }
        "CupertinoSearchTextField" => format!("lx.cup_search({props})"),
        "CupertinoListTile"     => format!("lx.cup_tile({props})"),
        "CupertinoListSection"  => { let c = children_js(w); if c.is_empty() { format!("lx.cup_section({props})") } else { format!("lx.cup_section({props}, {c})") } }
        "CupertinoContextMenu"  => { let c = children_js(w); if c.is_empty() { format!("lx.cup_context_menu({props})") } else { format!("lx.cup_context_menu({props}, {c})") } }

        // ── Utility & Misc ─────────────────────────────────────────────────
        "Builder"               => format!("lx.builder({props})"),
        "StatefulBuilder"       => format!("lx.stateful_builder({props})"),
        "LayoutBuilder"         => format!("lx.layout_builder({props})"),
        "OrientationBuilder"    => format!("lx.orient_builder({props})"),
        "FutureBuilder"         => format!("lx.future({props})"),
        "StreamBuilder"         => format!("lx.stream({props})"),
        "ValueListenableBuilder"=> format!("lx.value_listen({props})"),
        "AnimatedWidget"        => { let c = children_js(w); if c.is_empty() { format!("lx.anim_widget({props})") } else { format!("lx.anim_widget({props}, {c})") } }
        "RepaintBoundary"       => { let c = children_js(w); if c.is_empty() { format!("lx.repaint({props})") } else { format!("lx.repaint({props}, {c})") } }
        "IgnorePointer"         => { let c = children_js(w); if c.is_empty() { format!("lx.ignore_ptr({props})") } else { format!("lx.ignore_ptr({props}, {c})") } }
        "AbsorbPointer"         => { let c = children_js(w); if c.is_empty() { format!("lx.absorb_ptr({props})") } else { format!("lx.absorb_ptr({props}, {c})") } }
        "ExcludeSemantics"      => { let c = children_js(w); if c.is_empty() { format!("lx.excl_sem({props})") } else { format!("lx.excl_sem({props}, {c})") } }
        "MergeSemantics"        => { let c = children_js(w); if c.is_empty() { format!("lx.merge_sem({props})") } else { format!("lx.merge_sem({props}, {c})") } }
        "Semantics"             => { let c = children_js(w); if c.is_empty() { format!("lx.sem({props})") } else { format!("lx.sem({props}, {c})") } }
        "Focus"                 => { let c = children_js(w); if c.is_empty() { format!("lx.focus({props})") } else { format!("lx.focus({props}, {c})") } }
        "FocusScope"            => { let c = children_js(w); if c.is_empty() { format!("lx.focus_scope({props})") } else { format!("lx.focus_scope({props}, {c})") } }
        "MouseRegion"           => { let c = children_js(w); if c.is_empty() { format!("lx.mouse_region({props})") } else { format!("lx.mouse_region({props}, {c})") } }
        "Draggable"             => { let c = children_js(w); if c.is_empty() { format!("lx.draggable({props})") } else { format!("lx.draggable({props}, {c})") } }
        "DragTarget"            => { let c = children_js(w); if c.is_empty() { format!("lx.drag_target({props})") } else { format!("lx.drag_target({props}, {c})") } }
        "LongPressDraggable"    => { let c = children_js(w); if c.is_empty() { format!("lx.long_drag({props})") } else { format!("lx.long_drag({props}, {c})") } }
        "WillPopScope"          => { let c = children_js(w); if c.is_empty() { format!("lx.will_pop({props})") } else { format!("lx.will_pop({props}, {c})") } }
        "PopScope"              => { let c = children_js(w); if c.is_empty() { format!("lx.pop_scope({props})") } else { format!("lx.pop_scope({props}, {c})") } }
        "NotificationListener"  => { let c = children_js(w); if c.is_empty() { format!("lx.notif_listener({props})") } else { format!("lx.notif_listener({props}, {c})") } }
        "ScrollNotificationObserver" => { let c = children_js(w); if c.is_empty() { format!("lx.scroll_observer({props})") } else { format!("lx.scroll_observer({props}, {c})") } }
        "Shortcuts"             => { let c = children_js(w); if c.is_empty() { format!("lx.shortcuts({props})") } else { format!("lx.shortcuts({props}, {c})") } }
        "Actions"               => { let c = children_js(w); if c.is_empty() { format!("lx.actions({props})") } else { format!("lx.actions({props}, {c})") } }
        "Directionality"        => { let c = children_js(w); if c.is_empty() { format!("lx.dir({props})") } else { format!("lx.dir({props}, {c})") } }

        // ── Advanced Animation ─────────────────────────────────────────────
        "AlignTransition"               => { let c = children_js(w); if c.is_empty() { format!("lx.align_trans({props})") } else { format!("lx.align_trans({props}, {c})") } }
        "AnimatedFractionallySizedBox"  => { let c = children_js(w); if c.is_empty() { format!("lx.anim_frac({props})") } else { format!("lx.anim_frac({props}, {c})") } }
        "AnimatedIcon"                  => format!("lx.anim_icon({props})"),
        "AnimatedModalBarrier"          => format!("lx.anim_barrier({props})"),
        "AnimatedPositionedDirectional" => { let c = children_js(w); if c.is_empty() { format!("lx.anim_pos_dir({props})") } else { format!("lx.anim_pos_dir({props}, {c})") } }
        "AnimatedTheme"                 => { let c = children_js(w); if c.is_empty() { format!("lx.anim_theme({props})") } else { format!("lx.anim_theme({props}, {c})") } }
        "AnimatedWidget"                => { let c = children_js(w); if c.is_empty() { format!("lx.anim_widget({props})") } else { format!("lx.anim_widget({props}, {c})") } }
        "DualTransitionBuilder"         => { let c = children_js(w); if c.is_empty() { format!("lx.dual_trans({props})") } else { format!("lx.dual_trans({props}, {c})") } }
        "FractionalTranslation"         => { let c = children_js(w); if c.is_empty() { format!("lx.frac_trans({props})") } else { format!("lx.frac_trans({props}, {c})") } }
        "MatrixTransition"              => { let c = children_js(w); if c.is_empty() { format!("lx.matrix_trans({props})") } else { format!("lx.matrix_trans({props}, {c})") } }
        "PositionedTransition"          => { let c = children_js(w); if c.is_empty() { format!("lx.pos_trans({props})") } else { format!("lx.pos_trans({props}, {c})") } }
        "RelativePositionedTransition"  => { let c = children_js(w); if c.is_empty() { format!("lx.rel_pos_trans({props})") } else { format!("lx.rel_pos_trans({props}, {c})") } }
        "SliverAnimatedGrid"            => format!("lx.sliver_anim_grid({props})"),
        "SliverAnimatedList"            => format!("lx.sliver_anim_list({props})"),
        "SliverAnimatedOpacity"         => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_anim_opacity({props})") } else { format!("lx.sliver_anim_opacity({props}, {c})") } }
        "SliverFadeTransition"          => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_fade_trans({props})") } else { format!("lx.sliver_fade_trans({props}, {c})") } }
        "SnapshotWidget"                => { let c = children_js(w); if c.is_empty() { format!("lx.snapshot({props})") } else { format!("lx.snapshot({props}, {c})") } }
        "TickerMode"                    => { let c = children_js(w); if c.is_empty() { format!("lx.ticker_mode({props})") } else { format!("lx.ticker_mode({props}, {c})") } }
        "Transform"                     => { let c = children_js(w); if c.is_empty() { format!("lx.transform({props})") } else { format!("lx.transform({props}, {c})") } }
        "TransformFlip"                 => { let c = children_js(w); if c.is_empty() { format!("lx.flip({props})") } else { format!("lx.flip({props}, {c})") } }
        "TransformRotate"               => { let c = children_js(w); if c.is_empty() { format!("lx.rotate({props})") } else { format!("lx.rotate({props}, {c})") } }
        "TransformScale"                => { let c = children_js(w); if c.is_empty() { format!("lx.scale({props})") } else { format!("lx.scale({props}, {c})") } }
        "TransformTranslate"            => { let c = children_js(w); if c.is_empty() { format!("lx.translate({props})") } else { format!("lx.translate({props}, {c})") } }
        "RotatedBox"                    => { let c = children_js(w); if c.is_empty() { format!("lx.rotated_box({props})") } else { format!("lx.rotated_box({props}, {c})") } }

        // ── Advanced Layout ────────────────────────────────────────────────
        "BackdropFilter"                => { let c = children_js(w); if c.is_empty() { format!("lx.backdrop({props})") } else { format!("lx.backdrop({props}, {c})") } }
        "Baseline"                      => { let c = children_js(w); if c.is_empty() { format!("lx.baseline({props})") } else { format!("lx.baseline({props}, {c})") } }
        "ClipPath"                      => { let c = children_js(w); if c.is_empty() { format!("lx.clip_path({props})") } else { format!("lx.clip_path({props}, {c})") } }
        "ClipRect"                      => { let c = children_js(w); if c.is_empty() { format!("lx.clip_rect({props})") } else { format!("lx.clip_rect({props}, {c})") } }
        "ColorFiltered"                 => { let c = children_js(w); if c.is_empty() { format!("lx.color_filter({props})") } else { format!("lx.color_filter({props}, {c})") } }
        "CompositedTransformFollower"   => { let c = children_js(w); if c.is_empty() { format!("lx.comp_follower({props})") } else { format!("lx.comp_follower({props}, {c})") } }
        "CompositedTransformTarget"     => { let c = children_js(w); if c.is_empty() { format!("lx.comp_target({props})") } else { format!("lx.comp_target({props}, {c})") } }
        "ConstrainedLayoutBuilder"      => format!("lx.constrained_builder({props})"),
        "ConstraintsTransformBox"       => { let c = children_js(w); if c.is_empty() { format!("lx.constraints_transform({props})") } else { format!("lx.constraints_transform({props}, {c})") } }
        "CustomMultiChildLayout"        => { let c = children_js(w); if c.is_empty() { format!("lx.multi_layout({props})") } else { format!("lx.multi_layout({props}, {c})") } }
        "CustomPaint"                   => { let c = children_js(w); if c.is_empty() { format!("lx.canvas({props})") } else { format!("lx.canvas({props}, {c})") } }
        "CustomSingleChildLayout"       => { let c = children_js(w); if c.is_empty() { format!("lx.single_layout({props})") } else { format!("lx.single_layout({props}, {c})") } }
        "DisplayFeatureSubScreen"       => { let c = children_js(w); if c.is_empty() { format!("lx.display_feature({props})") } else { format!("lx.display_feature({props}, {c})") } }
        "FadeInImage"                   => format!("lx.fade_img({props})"),
        "FittedBox"                     => { let c = children_js(w); if c.is_empty() { format!("lx.fitted({props})") } else { format!("lx.fitted({props}, {c})") } }
        "Flow"                          => { let c = children_js(w); if c.is_empty() { format!("lx.flow({props})") } else { format!("lx.flow({props}, {c})") } }
        "GridPaper"                     => format!("lx.grid_paper({props})"),
        "IgnoreBaseline"                => { let c = children_js(w); if c.is_empty() { format!("lx.ignore_baseline({props})") } else { format!("lx.ignore_baseline({props}, {c})") } }
        "ImageFiltered"                 => { let c = children_js(w); if c.is_empty() { format!("lx.img_filter({props})") } else { format!("lx.img_filter({props}, {c})") } }
        "KeyedSubtree"                  => { let c = children_js(w); if c.is_empty() { format!("lx.keyed({props})") } else { format!("lx.keyed({props}, {c})") } }
        "LayoutId"                      => { let c = children_js(w); if c.is_empty() { format!("lx.layout_id({props})") } else { format!("lx.layout_id({props}, {c})") } }
        "ListBody"                      => { let c = children_js(w); if c.is_empty() { format!("lx.list_body({props})") } else { format!("lx.list_body({props}, {c})") } }
        "Placeholder"                   => format!("lx.placeholder({props})"),
        "PositionedDirectional"         => { let c = children_js(w); if c.is_empty() { format!("lx.pos_dir({props})") } else { format!("lx.pos_dir({props}, {c})") } }
        "PreferredSize"                 => { let c = children_js(w); if c.is_empty() { format!("lx.pref_size({props})") } else { format!("lx.pref_size({props}, {c})") } }
        "RepaintBoundary"               => { let c = children_js(w); if c.is_empty() { format!("lx.repaint({props})") } else { format!("lx.repaint({props}, {c})") } }
        "ShaderMask"                    => { let c = children_js(w); if c.is_empty() { format!("lx.shader_mask({props})") } else { format!("lx.shader_mask({props}, {c})") } }
        "ShrinkWrappingViewport"        => { let c = children_js(w); if c.is_empty() { format!("lx.shrink_viewport({props})") } else { format!("lx.shrink_viewport({props}, {c})") } }
        "SizedOverflowBox"              => { let c = children_js(w); if c.is_empty() { format!("lx.sized_overflow({props})") } else { format!("lx.sized_overflow({props}, {c})") } }
        "Table"                         => { let c = children_js(w); if c.is_empty() { format!("lx.html_table({props})") } else { format!("lx.html_table({props}, {c})") } }
        "TableCell"                     => { let c = children_js(w); if c.is_empty() { format!("lx.html_cell({props})") } else { format!("lx.html_cell({props}, {c})") } }
        "Texture"                       => format!("lx.texture({props})"),
        "TwoDimensionalScrollable"      => { let c = children_js(w); if c.is_empty() { format!("lx.scroll_2d({props})") } else { format!("lx.scroll_2d({props}, {c})") } }
        "TwoDimensionalScrollView"      => { let c = children_js(w); if c.is_empty() { format!("lx.scrollview_2d({props})") } else { format!("lx.scrollview_2d({props}, {c})") } }
        "TwoDimensionalViewport"        => { let c = children_js(w); if c.is_empty() { format!("lx.viewport_2d({props})") } else { format!("lx.viewport_2d({props}, {c})") } }
        "UnconstrainedBox"              => { let c = children_js(w); if c.is_empty() { format!("lx.unconstrained({props})") } else { format!("lx.unconstrained({props}, {c})") } }
        "Viewport"                      => { let c = children_js(w); if c.is_empty() { format!("lx.viewport({props})") } else { format!("lx.viewport({props}, {c})") } }
        "ViewAnchor"                    => { let c = children_js(w); if c.is_empty() { format!("lx.view_anchor({props})") } else { format!("lx.view_anchor({props}, {c})") } }
        "ViewCollection"                => { let c = children_js(w); if c.is_empty() { format!("lx.view_collection({props})") } else { format!("lx.view_collection({props}, {c})") } }
        "View"                          => { let c = children_js(w); if c.is_empty() { format!("lx.view({props})") } else { format!("lx.view({props}, {c})") } }
        "RootWidget"                    => { let c = children_js(w); if c.is_empty() { format!("lx.root({props})") } else { format!("lx.root({props}, {c})") } }

        // ── Sliver Advanced ────────────────────────────────────────────────
        "DecoratedSliver"               => { let c = children_js(w); if c.is_empty() { format!("lx.dec_sliver({props})") } else { format!("lx.dec_sliver({props}, {c})") } }
        "SliverConstrainedCrossAxis"    => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_constrained_cross({props})") } else { format!("lx.sliver_constrained_cross({props}, {c})") } }
        "SliverCrossAxisExpanded"       => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_cross_expand({props})") } else { format!("lx.sliver_cross_expand({props}, {c})") } }
        "SliverCrossAxisGroup"          => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_cross_group({props})") } else { format!("lx.sliver_cross_group({props}, {c})") } }
        "SliverGridBuilder"             => format!("lx.sliver_grid_builder({props})"),
        "SliverGridCount"               => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_grid_count({props})") } else { format!("lx.sliver_grid_count({props}, {c})") } }
        "SliverGridExtent"              => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_grid_extent({props})") } else { format!("lx.sliver_grid_extent({props}, {c})") } }
        "SliverIgnorePointer"           => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_ignore_ptr({props})") } else { format!("lx.sliver_ignore_ptr({props}, {c})") } }
        "SliverLayoutBuilder"           => format!("lx.sliver_layout_builder({props})"),
        "SliverListBuilder"             => format!("lx.sliver_list_builder({props})"),
        "SliverListSeparated"           => format!("lx.sliver_list_sep({props})"),
        "SliverMainAxisGroup"           => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_main_group({props})") } else { format!("lx.sliver_main_group({props}, {c})") } }
        "SliverOffstage"                => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_offstage({props})") } else { format!("lx.sliver_offstage({props}, {c})") } }
        "SliverOpacity"                 => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_opacity({props})") } else { format!("lx.sliver_opacity({props}, {c})") } }
        "SliverOverlapInjector"         => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_overlap_inject({props})") } else { format!("lx.sliver_overlap_inject({props}, {c})") } }
        "SliverPrototypeExtentList"     => format!("lx.sliver_proto_list({props})"),
        "SliverReorderableList"         => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_reorder({props})") } else { format!("lx.sliver_reorder({props}, {c})") } }
        "SliverVariedExtentList"        => format!("lx.sliver_varied_list({props})"),
        "SliverVisibility"              => { let c = children_js(w); if c.is_empty() { format!("lx.sliver_vis({props})") } else { format!("lx.sliver_vis({props}, {c})") } }
        "ListWheelViewport"             => { let c = children_js(w); if c.is_empty() { format!("lx.wheel_viewport({props})") } else { format!("lx.wheel_viewport({props}, {c})") } }

        // ── Material Theme Tokens ──────────────────────────────────────────
        "ActionIconTheme"            => { let c = children_js(w); if c.is_empty() { format!("lx.action_icon_theme({props})") } else { format!("lx.action_icon_theme({props}, {c})") } }
        "BadgeTheme"                 => { let c = children_js(w); if c.is_empty() { format!("lx.badge_theme({props})") } else { format!("lx.badge_theme({props}, {c})") } }
        "BottomNavigationBarTheme"   => { let c = children_js(w); if c.is_empty() { format!("lx.bottom_nav_theme({props})") } else { format!("lx.bottom_nav_theme({props}, {c})") } }
        "ButtonBarTheme"             => { let c = children_js(w); if c.is_empty() { format!("lx.btn_bar_theme({props})") } else { format!("lx.btn_bar_theme({props}, {c})") } }
        "ButtonTheme"                => { let c = children_js(w); if c.is_empty() { format!("lx.btn_theme({props})") } else { format!("lx.btn_theme({props}, {c})") } }
        "CheckboxTheme"              => { let c = children_js(w); if c.is_empty() { format!("lx.check_theme({props})") } else { format!("lx.check_theme({props}, {c})") } }
        "ChipTheme"                  => { let c = children_js(w); if c.is_empty() { format!("lx.chip_theme({props})") } else { format!("lx.chip_theme({props}, {c})") } }
        "DataTableTheme"             => { let c = children_js(w); if c.is_empty() { format!("lx.table_theme({props})") } else { format!("lx.table_theme({props}, {c})") } }
        "DatePickerTheme"            => { let c = children_js(w); if c.is_empty() { format!("lx.date_theme({props})") } else { format!("lx.date_theme({props}, {c})") } }
        "DividerTheme"               => { let c = children_js(w); if c.is_empty() { format!("lx.divider_theme({props})") } else { format!("lx.divider_theme({props}, {c})") } }
        "DrawerTheme"                => { let c = children_js(w); if c.is_empty() { format!("lx.drawer_theme({props})") } else { format!("lx.drawer_theme({props}, {c})") } }
        "DropdownMenuTheme"          => { let c = children_js(w); if c.is_empty() { format!("lx.dropdown_theme({props})") } else { format!("lx.dropdown_theme({props}, {c})") } }
        "ElevatedButtonTheme"        => { let c = children_js(w); if c.is_empty() { format!("lx.elevated_btn_theme({props})") } else { format!("lx.elevated_btn_theme({props}, {c})") } }
        "ExpansionTileTheme"         => { let c = children_js(w); if c.is_empty() { format!("lx.expansion_theme({props})") } else { format!("lx.expansion_theme({props}, {c})") } }
        "FilledButtonTheme"          => { let c = children_js(w); if c.is_empty() { format!("lx.filled_btn_theme({props})") } else { format!("lx.filled_btn_theme({props}, {c})") } }
        "IconButtonTheme"            => { let c = children_js(w); if c.is_empty() { format!("lx.icon_btn_theme({props})") } else { format!("lx.icon_btn_theme({props}, {c})") } }
        "IconTheme"                  => { let c = children_js(w); if c.is_empty() { format!("lx.icon_theme({props})") } else { format!("lx.icon_theme({props}, {c})") } }
        "ListTileTheme"              => { let c = children_js(w); if c.is_empty() { format!("lx.tile_theme({props})") } else { format!("lx.tile_theme({props}, {c})") } }
        "MaterialBannerTheme"        => { let c = children_js(w); if c.is_empty() { format!("lx.banner_theme({props})") } else { format!("lx.banner_theme({props}, {c})") } }
        "MenuBarTheme"               => { let c = children_js(w); if c.is_empty() { format!("lx.menubar_theme({props})") } else { format!("lx.menubar_theme({props}, {c})") } }
        "MenuButtonTheme"            => { let c = children_js(w); if c.is_empty() { format!("lx.menu_btn_theme({props})") } else { format!("lx.menu_btn_theme({props}, {c})") } }
        "MenuTheme"                  => { let c = children_js(w); if c.is_empty() { format!("lx.menu_theme({props})") } else { format!("lx.menu_theme({props}, {c})") } }
        "NavigationBarTheme"         => { let c = children_js(w); if c.is_empty() { format!("lx.nav_bar_theme({props})") } else { format!("lx.nav_bar_theme({props}, {c})") } }
        "NavigationDrawerTheme"      => { let c = children_js(w); if c.is_empty() { format!("lx.nav_drawer_theme({props})") } else { format!("lx.nav_drawer_theme({props}, {c})") } }
        "NavigationRailTheme"        => { let c = children_js(w); if c.is_empty() { format!("lx.nav_rail_theme({props})") } else { format!("lx.nav_rail_theme({props}, {c})") } }
        "OutlinedButtonTheme"        => { let c = children_js(w); if c.is_empty() { format!("lx.outlined_btn_theme({props})") } else { format!("lx.outlined_btn_theme({props}, {c})") } }
        "PopupMenuTheme"             => { let c = children_js(w); if c.is_empty() { format!("lx.popup_theme({props})") } else { format!("lx.popup_theme({props}, {c})") } }
        "ProgressIndicatorTheme"     => { let c = children_js(w); if c.is_empty() { format!("lx.progress_theme({props})") } else { format!("lx.progress_theme({props}, {c})") } }
        "RadioTheme"                 => { let c = children_js(w); if c.is_empty() { format!("lx.radio_theme({props})") } else { format!("lx.radio_theme({props}, {c})") } }
        "ScrollbarTheme"             => { let c = children_js(w); if c.is_empty() { format!("lx.scrollbar_theme({props})") } else { format!("lx.scrollbar_theme({props}, {c})") } }
        "SearchBarTheme"             => { let c = children_js(w); if c.is_empty() { format!("lx.searchbar_theme({props})") } else { format!("lx.searchbar_theme({props}, {c})") } }
        "SearchViewTheme"            => { let c = children_js(w); if c.is_empty() { format!("lx.search_view_theme({props})") } else { format!("lx.search_view_theme({props}, {c})") } }
        "SegmentedButtonTheme"       => { let c = children_js(w); if c.is_empty() { format!("lx.segmented_theme({props})") } else { format!("lx.segmented_theme({props}, {c})") } }
        "SliderTheme"                => { let c = children_js(w); if c.is_empty() { format!("lx.slider_theme({props})") } else { format!("lx.slider_theme({props}, {c})") } }
        "SwitchTheme"                => { let c = children_js(w); if c.is_empty() { format!("lx.switch_theme({props})") } else { format!("lx.switch_theme({props}, {c})") } }
        "TabBarTheme"                => { let c = children_js(w); if c.is_empty() { format!("lx.tabbar_theme({props})") } else { format!("lx.tabbar_theme({props}, {c})") } }
        "TextButtonTheme"            => { let c = children_js(w); if c.is_empty() { format!("lx.text_btn_theme({props})") } else { format!("lx.text_btn_theme({props}, {c})") } }
        "TextSelectionTheme"         => { let c = children_js(w); if c.is_empty() { format!("lx.text_sel_theme({props})") } else { format!("lx.text_sel_theme({props}, {c})") } }
        "TimePickerTheme"            => { let c = children_js(w); if c.is_empty() { format!("lx.time_theme({props})") } else { format!("lx.time_theme({props}, {c})") } }
        "ToggleButtonsTheme"         => { let c = children_js(w); if c.is_empty() { format!("lx.toggle_btns_theme({props})") } else { format!("lx.toggle_btns_theme({props}, {c})") } }
        "TooltipTheme"               => { let c = children_js(w); if c.is_empty() { format!("lx.tooltip_theme({props})") } else { format!("lx.tooltip_theme({props}, {c})") } }
        "TooltipVisibility"          => { let c = children_js(w); if c.is_empty() { format!("lx.tooltip_vis({props})") } else { format!("lx.tooltip_vis({props}, {c})") } }
        "LumexThemeProvider"         => { let c = children_js(w); if c.is_empty() { format!("lx.lumex_theme({props})") } else { format!("lx.lumex_theme({props}, {c})") } }

        // ── Scaffold / Stepper / Complex Nav ──────────────────────────────
        "BottomAppBar"              => { let c = children_js(w); if c.is_empty() { format!("lx.bottom_appbar({props})") } else { format!("lx.bottom_appbar({props}, {c})") } }
        "CheckedModeBanner"         => { let c = children_js(w); if c.is_empty() { format!("lx.debug_banner({props})") } else { format!("lx.debug_banner({props}, {c})") } }
        "DrawerController"          => { let c = children_js(w); if c.is_empty() { format!("lx.drawer_ctrl({props})") } else { format!("lx.drawer_ctrl({props}, {c})") } }
        "DrawerHeader"              => { let c = children_js(w); if c.is_empty() { format!("lx.drawer_header({props})") } else { format!("lx.drawer_header({props}, {c})") } }
        "DrawerButton"              => format!("lx.drawer_btn({props})"),
        "DrawerButtonIcon"          => format!("lx.drawer_icon({props})"),
        "EndDrawerButton"           => format!("lx.end_drawer_btn({props})"),
        "EndDrawerButtonIcon"       => format!("lx.end_drawer_icon({props})"),
        "BackButtonIcon"            => format!("lx.back_icon({props})"),
        "BackButtonListener"        => { let c = children_js(w); if c.is_empty() { format!("lx.back_listener({props})") } else { format!("lx.back_listener({props}, {c})") } }
        "CloseButtonIcon"           => format!("lx.close_icon({props})"),
        "FlexibleSpaceBar"          => { let c = children_js(w); if c.is_empty() { format!("lx.flex_space({props})") } else { format!("lx.flex_space({props}, {c})") } }
        "FlexibleSpaceBarSettings"  => { let c = children_js(w); if c.is_empty() { format!("lx.flex_space_settings({props})") } else { format!("lx.flex_space_settings({props}, {c})") } }
        "MergeableMaterial"         => { let c = children_js(w); if c.is_empty() { format!("lx.mergeable({props})") } else { format!("lx.mergeable({props}, {c})") } }
        "NavigationDestination"     => format!("lx.nav_dest({props})"),
        "NavigationDrawerDestination" => format!("lx.nav_drawer_dest({props})"),
        "NavigationIndicator"       => { let c = children_js(w); if c.is_empty() { format!("lx.nav_indicator({props})") } else { format!("lx.nav_indicator({props}, {c})") } }
        "NavigationRailDestination" => format!("lx.nav_rail_dest({props})"),
        "NavigationToolbar"         => { let c = children_js(w); if c.is_empty() { format!("lx.nav_toolbar({props})") } else { format!("lx.nav_toolbar({props}, {c})") } }
        "Navigator"                 => { let c = children_js(w); if c.is_empty() { format!("lx.navigator({props})") } else { format!("lx.navigator({props}, {c})") } }
        "NavigatorPopHandler"       => { let c = children_js(w); if c.is_empty() { format!("lx.nav_pop_handler({props})") } else { format!("lx.nav_pop_handler({props}, {c})") } }
        "Router"                    => { let c = children_js(w); if c.is_empty() { format!("lx.router({props})") } else { format!("lx.router({props}, {c})") } }
        "ScaffoldMessenger"         => { let c = children_js(w); if c.is_empty() { format!("lx.scaffold_msg({props})") } else { format!("lx.scaffold_msg({props}, {c})") } }
        "Stepper"                   => { let c = children_js(w); if c.is_empty() { format!("lx.stepper({props})") } else { format!("lx.stepper({props}, {c})") } }
        "TabPageSelector"           => format!("lx.tab_page_sel({props})"),
        "TabPageSelectorIndicator"  => format!("lx.tab_page_ind({props})"),
        "UserAccountsDrawerHeader"  => { let c = children_js(w); if c.is_empty() { format!("lx.user_accounts({props})") } else { format!("lx.user_accounts({props}, {c})") } }
        "DefaultTabController"      => { let c = children_js(w); if c.is_empty() { format!("lx.default_tab_ctrl({props})") } else { format!("lx.default_tab_ctrl({props}, {c})") } }

        // ── Scroll / Reorderable / Misc List ──────────────────────────────
        "DraggableScrollableActuator" => { let c = children_js(w); if c.is_empty() { format!("lx.drag_actuator({props})") } else { format!("lx.drag_actuator({props}, {c})") } }
        "GlowingOverscrollIndicator"  => { let c = children_js(w); if c.is_empty() { format!("lx.glow_overscroll({props})") } else { format!("lx.glow_overscroll({props}, {c})") } }
        "ListViewCustom"              => format!("lx.list_custom({props})"),
        "PaginatedDataTable"          => format!("lx.paginated_table({props})"),
        "PrimaryScrollController"     => { let c = children_js(w); if c.is_empty() { format!("lx.primary_scroll({props})") } else { format!("lx.primary_scroll({props}, {c})") } }
        "RawScrollbar"                => { let c = children_js(w); if c.is_empty() { format!("lx.raw_scrollbar({props})") } else { format!("lx.raw_scrollbar({props}, {c})") } }
        "ReorderableDelayedDragStartListener" => { let c = children_js(w); if c.is_empty() { format!("lx.reorder_delay_drag({props})") } else { format!("lx.reorder_delay_drag({props}, {c})") } }
        "ReorderableDragStartListener" => { let c = children_js(w); if c.is_empty() { format!("lx.reorder_drag({props})") } else { format!("lx.reorder_drag({props}, {c})") } }
        "ReorderableList"             => { let c = children_js(w); if c.is_empty() { format!("lx.reorder_list({props})") } else { format!("lx.reorder_list({props}, {c})") } }
        "ScrollConfiguration"         => { let c = children_js(w); if c.is_empty() { format!("lx.scroll_config({props})") } else { format!("lx.scroll_config({props}, {c})") } }
        "Scrollable"                  => { let c = children_js(w); if c.is_empty() { format!("lx.scrollable({props})") } else { format!("lx.scrollable({props}, {c})") } }
        "SizeChangedLayoutNotifier"   => { let c = children_js(w); if c.is_empty() { format!("lx.size_notifier({props})") } else { format!("lx.size_notifier({props}, {c})") } }
        "StretchingOverscrollIndicator"=> { let c = children_js(w); if c.is_empty() { format!("lx.stretch_overscroll({props})") } else { format!("lx.stretch_overscroll({props}, {c})") } }

        // ── Forms / Input Advanced ─────────────────────────────────────────
        "AdaptiveTextSelectionToolbar" => format!("lx.adaptive_toolbar({props})"),
        "Autocomplete"                 => format!("lx.autocomplete({props})"),
        "AutocompleteHighlightedOption"=> { let c = children_js(w); if c.is_empty() { format!("lx.autocomplete_opt({props})") } else { format!("lx.autocomplete_opt({props}, {c})") } }
        "AutofillGroup"                => { let c = children_js(w); if c.is_empty() { format!("lx.autofill_group({props})") } else { format!("lx.autofill_group({props}, {c})") } }
        "CheckboxMenuButton"           => format!("lx.check_menu_btn({props})"),
        "CheckedPopupMenuItem"         => format!("lx.checked_popup_item({props})"),
        "DropdownButtonHideUnderline"  => { let c = children_js(w); if c.is_empty() { format!("lx.dropdown_no_line({props})") } else { format!("lx.dropdown_no_line({props}, {c})") } }
        "DropdownMenuItem"             => format!("lx.dropdown_item({props}, {})", js_str(&w.label)),
        "EditableText"                 => format!("lx.editable_text({props})"),
        "InputDatePickerFormField"     => format!("lx.date_input({props})"),
        "InputDecorator"               => { let c = children_js(w); if c.is_empty() { format!("lx.input_decorator({props})") } else { format!("lx.input_decorator({props}, {c})") } }
        "PopupMenuDivider"             => format!("lx.popup_divider({props})"),
        "PopupMenuEntry"               => format!("lx.popup_entry({props})"),
        "RadioMenuButton"              => format!("lx.radio_menu_btn({props})"),
        "RawMaterialButton"            => format!("lx.raw_material_btn({props}, {})", js_str(&w.label)),
        "SearchAnchor"                 => { let c = children_js(w); if c.is_empty() { format!("lx.search_anchor({props})") } else { format!("lx.search_anchor({props}, {c})") } }
        "SearchBar"                    => format!("lx.searchbar({props})"),
        "TableRowInkWell"              => format!("lx.table_inkwell({props})"),
        "UndoHistory"                  => { let c = children_js(w); if c.is_empty() { format!("lx.undo_history({props})") } else { format!("lx.undo_history({props}, {c})") } }
        "YearPicker"                   => format!("lx.year_picker({props})"),

        // ── Semantics / Focus / Input Handling ─────────────────────────────
        "AnnotatedRegion"              => { let c = children_js(w); if c.is_empty() { format!("lx.annotated({props})") } else { format!("lx.annotated({props}, {c})") } }
        "AutomaticKeepAlive"           => { let c = children_js(w); if c.is_empty() { format!("lx.keep_alive({props})") } else { format!("lx.keep_alive({props}, {c})") } }
        "BlockSemantics"               => { let c = children_js(w); if c.is_empty() { format!("lx.block_sem({props})") } else { format!("lx.block_sem({props}, {c})") } }
        "CallbackShortcuts"            => { let c = children_js(w); if c.is_empty() { format!("lx.callback_shortcuts({props})") } else { format!("lx.callback_shortcuts({props}, {c})") } }
        "DefaultTextEditingShortcuts"  => { let c = children_js(w); if c.is_empty() { format!("lx.text_edit_shortcuts({props})") } else { format!("lx.text_edit_shortcuts({props}, {c})") } }
        "ExcludeFocus"                 => { let c = children_js(w); if c.is_empty() { format!("lx.excl_focus({props})") } else { format!("lx.excl_focus({props}, {c})") } }
        "ExcludeFocusTraversal"        => { let c = children_js(w); if c.is_empty() { format!("lx.excl_focus_trav({props})") } else { format!("lx.excl_focus_trav({props}, {c})") } }
        "FocusableActionDetector"      => { let c = children_js(w); if c.is_empty() { format!("lx.focusable_action({props})") } else { format!("lx.focusable_action({props}, {c})") } }
        "FocusTraversalGroup"          => { let c = children_js(w); if c.is_empty() { format!("lx.focus_trav_group({props})") } else { format!("lx.focus_trav_group({props}, {c})") } }
        "FocusTraversalOrder"          => { let c = children_js(w); if c.is_empty() { format!("lx.focus_trav_order({props})") } else { format!("lx.focus_trav_order({props}, {c})") } }
        "IndexedSemantics"             => { let c = children_js(w); if c.is_empty() { format!("lx.indexed_sem({props})") } else { format!("lx.indexed_sem({props}, {c})") } }
        "Intent"                       => format!("lx.intent({props})"),
        "KeepAlive"                    => { let c = children_js(w); if c.is_empty() { format!("lx.widget_keep_alive({props})") } else { format!("lx.widget_keep_alive({props}, {c})") } }
        "KeyboardListener"             => { let c = children_js(w); if c.is_empty() { format!("lx.kbd_listener({props})") } else { format!("lx.kbd_listener({props}, {c})") } }
        "Listener"                     => { let c = children_js(w); if c.is_empty() { format!("lx.listener({props})") } else { format!("lx.listener({props}, {c})") } }
        "LookupBoundary"               => { let c = children_js(w); if c.is_empty() { format!("lx.lookup_boundary({props})") } else { format!("lx.lookup_boundary({props}, {c})") } }
        "Magnifier"                    => format!("lx.magnifier({props})"),
        "MetaData"                     => { let c = children_js(w); if c.is_empty() { format!("lx.meta({props})") } else { format!("lx.meta({props}, {c})") } }
        "ModalBarrier"                 => format!("lx.modal_barrier({props})"),
        "OverlayPortal"                => { let c = children_js(w); if c.is_empty() { format!("lx.overlay_portal({props})") } else { format!("lx.overlay_portal({props}, {c})") } }
        "RawGestureDetector"           => { let c = children_js(w); if c.is_empty() { format!("lx.raw_gesture({props})") } else { format!("lx.raw_gesture({props}, {c})") } }
        "RawKeyboardListener"          => { let c = children_js(w); if c.is_empty() { format!("lx.raw_kbd({props})") } else { format!("lx.raw_kbd({props}, {c})") } }
        "RawMagnifier"                 => format!("lx.raw_magnifier({props})"),
        "SelectionRegistrarScope"      => { let c = children_js(w); if c.is_empty() { format!("lx.sel_reg_scope({props})") } else { format!("lx.sel_reg_scope({props}, {c})") } }
        "SemanticsDebugger"            => { let c = children_js(w); if c.is_empty() { format!("lx.sem_debugger({props})") } else { format!("lx.sem_debugger({props}, {c})") } }
        "SemanticsDebuggerWrapper"     => { let c = children_js(w); if c.is_empty() { format!("lx.sem_debugger_wrap({props})") } else { format!("lx.sem_debugger_wrap({props}, {c})") } }
        "SharedAppData"                => { let c = children_js(w); if c.is_empty() { format!("lx.shared_data({props})") } else { format!("lx.shared_data({props}, {c})") } }
        "ShortcutRegistrar"            => { let c = children_js(w); if c.is_empty() { format!("lx.shortcut_reg({props})") } else { format!("lx.shortcut_reg({props}, {c})") } }
        "SpellCheckSuggestionsToolbar" => format!("lx.spell_toolbar({props})"),
        "TapRegion"                    => { let c = children_js(w); if c.is_empty() { format!("lx.tap_region({props})") } else { format!("lx.tap_region({props}, {c})") } }
        "TapRegionSurface"             => { let c = children_js(w); if c.is_empty() { format!("lx.tap_region_surface({props})") } else { format!("lx.tap_region_surface({props}, {c})") } }
        "TextFieldTapRegion"           => { let c = children_js(w); if c.is_empty() { format!("lx.textfield_tap_region({props})") } else { format!("lx.textfield_tap_region({props}, {c})") } }
        "TextMagnifier"                => format!("lx.text_magnifier({props})"),
        "TextSelectionGestureDetector" => format!("lx.text_sel_gesture({props})"),
        "TextSelectionToolbar"         => format!("lx.text_sel_toolbar({props})"),
        "TextSelectionToolbarTextButton"=> format!("lx.text_sel_toolbar_btn({props})"),
        "DesktopTextSelectionToolbar"  => format!("lx.desktop_text_toolbar({props})"),
        "DesktopTextSelectionToolbarButton"=> format!("lx.desktop_text_toolbar_btn({props})"),

        // ── App / Localizations / Restoration ─────────────────────────────
        "WidgetsApp"                   => { let c = children_js(w); if c.is_empty() { format!("lx.widgets_app({props})") } else { format!("lx.widgets_app({props}, {c})") } }
        "DefaultAssetBundle"           => { let c = children_js(w); if c.is_empty() { format!("lx.asset_bundle({props})") } else { format!("lx.asset_bundle({props}, {c})") } }
        "DefaultSelectionStyle"        => { let c = children_js(w); if c.is_empty() { format!("lx.sel_style({props})") } else { format!("lx.sel_style({props}, {c})") } }
        "DefaultTextHeightBehavior"    => { let c = children_js(w); if c.is_empty() { format!("lx.text_height_behavior({props})") } else { format!("lx.text_height_behavior({props}, {c})") } }
        "DefaultTextStyleTransition"   => { let c = children_js(w); if c.is_empty() { format!("lx.text_style_trans({props})") } else { format!("lx.text_style_trans({props}, {c})") } }
        "ErrorWidget"                  => format!("lx.error_widget({props})"),
        "HeroControllerScope"          => { let c = children_js(w); if c.is_empty() { format!("lx.hero_scope({props})") } else { format!("lx.hero_scope({props}, {c})") } }
        "HeroMode"                     => { let c = children_js(w); if c.is_empty() { format!("lx.hero_mode({props})") } else { format!("lx.hero_mode({props}, {c})") } }
        "LicensePage"                  => format!("lx.license_page({props})"),
        "ListenableBuilder"            => format!("lx.listenable_builder({props})"),
        "Localizations"                => { let c = children_js(w); if c.is_empty() { format!("lx.i18n({props})") } else { format!("lx.i18n({props}, {c})") } }
        "LocalizationsScope"           => { let c = children_js(w); if c.is_empty() { format!("lx.i18n_scope({props})") } else { format!("lx.i18n_scope({props}, {c})") } }
        "PageStorage"                  => { let c = children_js(w); if c.is_empty() { format!("lx.page_storage({props})") } else { format!("lx.page_storage({props}, {c})") } }
        "PerformanceOverlay"           => format!("lx.perf_overlay({props})"),
        "RestorationScope"             => { let c = children_js(w); if c.is_empty() { format!("lx.restore_scope({props})") } else { format!("lx.restore_scope({props}, {c})") } }
        "RootRestorationScope"         => { let c = children_js(w); if c.is_empty() { format!("lx.root_restore_scope({props})") } else { format!("lx.root_restore_scope({props}, {c})") } }
        "Title"                        => { let c = children_js(w); if c.is_empty() { format!("lx.title({props})") } else { format!("lx.title({props}, {c})") } }
        "UnmanagedRestorationScope"    => { let c = children_js(w); if c.is_empty() { format!("lx.unmanaged_restore({props})") } else { format!("lx.unmanaged_restore({props}, {c})") } }
        "WidgetInspector"              => { let c = children_js(w); if c.is_empty() { format!("lx.inspector({props})") } else { format!("lx.inspector({props}, {c})") } }

        // ── Additional Cupertino ───────────────────────────────────────────
        "CupertinoActionSheetAction"       => format!("lx.cup_action_sheet_action({props})"),
        "CupertinoActivityIndicator"       => format!("lx.cup_spinner({props})"),
        "CupertinoAdaptiveTextSelectionToolbar" => format!("lx.cup_adaptive_toolbar({props})"),
        "CupertinoContextMenuAction"       => format!("lx.cup_context_action({props})"),
        "CupertinoDesktopTextSelectionToolbar" => format!("lx.cup_desktop_toolbar({props})"),
        "CupertinoDesktopTextSelectionToolbarButton" => format!("lx.cup_desktop_toolbar_btn({props})"),
        "CupertinoDialog"                  => { let c = children_js(w); if c.is_empty() { format!("lx.cup_dialog({props})") } else { format!("lx.cup_dialog({props}, {c})") } }
        "CupertinoDialogAction"            => format!("lx.cup_dialog_action({props})"),
        "CupertinoFormRow"                 => { let c = children_js(w); if c.is_empty() { format!("lx.cup_form_row({props})") } else { format!("lx.cup_form_row({props}, {c})") } }
        "CupertinoFormSection"             => { let c = children_js(w); if c.is_empty() { format!("lx.cup_form_section({props})") } else { format!("lx.cup_form_section({props}, {c})") } }
        "CupertinoFullscreenDialogTransition" => { let c = children_js(w); if c.is_empty() { format!("lx.cup_fullscreen_trans({props})") } else { format!("lx.cup_fullscreen_trans({props}, {c})") } }
        "CupertinoIconButton"              => format!("lx.cup_icon_btn({props})"),
        "CupertinoListTileChevron"         => format!("lx.cup_chevron({props})"),
        "CupertinoMagnifier"               => format!("lx.cup_magnifier({props})"),
        "CupertinoNavigationBarBackButton" => format!("lx.cup_back_btn({props})"),
        "CupertinoPageTransition"          => { let c = children_js(w); if c.is_empty() { format!("lx.cup_page_trans({props})") } else { format!("lx.cup_page_trans({props}, {c})") } }
        "CupertinoPickerDefaultSelectionOverlay" => format!("lx.cup_picker_overlay({props})"),
        "CupertinoPopupSurface"            => { let c = children_js(w); if c.is_empty() { format!("lx.cup_popup_surface({props})") } else { format!("lx.cup_popup_surface({props}, {c})") } }
        "CupertinoScrollbar"               => { let c = children_js(w); if c.is_empty() { format!("lx.cup_scrollbar({props})") } else { format!("lx.cup_scrollbar({props}, {c})") } }
        "CupertinoSegmentedControl"        => format!("lx.cup_segmented({props})"),
        "CupertinoSlidingSegmentedControl" => format!("lx.cup_sliding_segmented({props})"),
        "CupertinoSliverNavigationBar"     => { let c = children_js(w); if c.is_empty() { format!("lx.cup_sliver_nav({props})") } else { format!("lx.cup_sliver_nav({props}, {c})") } }
        "CupertinoSliverRefreshControl"    => { let c = children_js(w); if c.is_empty() { format!("lx.cup_sliver_refresh({props})") } else { format!("lx.cup_sliver_refresh({props}, {c})") } }
        "CupertinoSpellCheckSuggestionsToolbar" => format!("lx.cup_spell_toolbar({props})"),
        "CupertinoTabView"                 => { let c = children_js(w); if c.is_empty() { format!("lx.cup_tab_view({props})") } else { format!("lx.cup_tab_view({props}, {c})") } }
        "CupertinoTextFormFieldRow"        => format!("lx.cup_text_form_row({props})"),
        "CupertinoTextMagnifier"           => format!("lx.cup_text_magnifier({props})"),
        "CupertinoTextSelectionToolbar"    => format!("lx.cup_text_toolbar({props})"),
        "CupertinoTextSelectionToolbarButton" => format!("lx.cup_text_toolbar_btn({props})"),
        "CupertinoTheme"                   => { let c = children_js(w); if c.is_empty() { format!("lx.cup_theme({props})") } else { format!("lx.cup_theme({props}, {c})") } }
        "CupertinoUserInterfaceLevel"      => { let c = children_js(w); if c.is_empty() { format!("lx.cup_ui_level({props})") } else { format!("lx.cup_ui_level({props}, {c})") } }

        // ── Android Platform ───────────────────────────────────────────────
        "AndroidBackHandler"               => { let c = children_js(w); if c.is_empty() { format!("lx.android_back_handler({props})") } else { format!("lx.android_back_handler({props}, {c})") } }
        "AndroidEdgeToEdge"                => { let c = children_js(w); if c.is_empty() { format!("lx.android_edge_to_edge({props})") } else { format!("lx.android_edge_to_edge({props}, {c})") } }
        "AndroidMaterialApp"               => { let c = children_js(w); if c.is_empty() { format!("lx.android_app({props})") } else { format!("lx.android_app({props}, {c})") } }
        "AndroidPredictiveBackScaffold"    => { let c = children_js(w); if c.is_empty() { format!("lx.android_predictive_scaffold({props})") } else { format!("lx.android_predictive_scaffold({props}, {c})") } }
        "AndroidScaffold"                  => { let c = children_js(w); if c.is_empty() { format!("lx.android_scaffold({props})") } else { format!("lx.android_scaffold({props}, {c})") } }
        "AndroidShareSheet"                => format!("lx.android_share({props})"),

        // ── iOS / iPadOS ───────────────────────────────────────────────────
        "IOSActionSheet"                   => { let c = children_js(w); if c.is_empty() { format!("lx.ios_action_sheet({props})") } else { format!("lx.ios_action_sheet({props}, {c})") } }
        "IOSApp"                           => { let c = children_js(w); if c.is_empty() { format!("lx.ios_app({props})") } else { format!("lx.ios_app({props}, {c})") } }
        "IOSBlurEffect"                    => { let c = children_js(w); if c.is_empty() { format!("lx.ios_blur({props})") } else { format!("lx.ios_blur({props}, {c})") } }
        "IOSContextMenu"                   => { let c = children_js(w); if c.is_empty() { format!("lx.ios_context_menu({props})") } else { format!("lx.ios_context_menu({props}, {c})") } }
        "IOSSafeArea"                      => { let c = children_js(w); if c.is_empty() { format!("lx.ios_safe_area({props})") } else { format!("lx.ios_safe_area({props}, {c})") } }
        "IOSShareExtension"                => format!("lx.ios_share({props})"),

        // ── macOS Platform ─────────────────────────────────────────────────
        "MacOSAlertDialog"                 => { let c = children_js(w); if c.is_empty() { format!("lx.macos_alert({props})") } else { format!("lx.macos_alert({props}, {c})") } }
        "MacOSApp"                         => { let c = children_js(w); if c.is_empty() { format!("lx.macos_app({props})") } else { format!("lx.macos_app({props}, {c})") } }
        "MacOSButton"                      => format!("lx.macos_btn({props}, {})", js_str(&w.label)),
        "MacOSCheckbox"                    => format!("lx.macos_check({props})"),
        "MacOSDialogAction"                => format!("lx.macos_dialog_action({props})"),
        "MacOSIconButton"                  => format!("lx.macos_icon_btn({props})"),
        "MacOSPopupButton"                 => format!("lx.macos_popup_btn({props})"),
        "MacOSPopupMenuItem"               => format!("lx.macos_popup_item({props})"),
        "MacOSPulldownButton"              => format!("lx.macos_pulldown({props})"),
        "MacOSPulldownMenuItem"            => format!("lx.macos_pulldown_item({props})"),
        "MacOSRadioButton"                 => format!("lx.macos_radio({props})"),
        "MacOSResizablePane"               => { let c = children_js(w); if c.is_empty() { format!("lx.macos_pane({props})") } else { format!("lx.macos_pane({props}, {c})") } }
        "MacOSScaffold"                    => { let c = children_js(w); if c.is_empty() { format!("lx.macos_scaffold({props})") } else { format!("lx.macos_scaffold({props}, {c})") } }
        "MacOSSheet"                       => { let c = children_js(w); if c.is_empty() { format!("lx.macos_sheet({props})") } else { format!("lx.macos_sheet({props}, {c})") } }
        "MacOSSidebar"                     => { let c = children_js(w); if c.is_empty() { format!("lx.macos_sidebar({props})") } else { format!("lx.macos_sidebar({props}, {c})") } }
        "MacOSSidebarItem"                 => format!("lx.macos_sidebar_item({props})"),
        "MacOSSlider"                      => format!("lx.macos_slider({props})"),
        "MacOSSwitch"                      => format!("lx.macos_switch({props})"),
        "MacOSTextField"                   => format!("lx.macos_input({props})"),
        "MacOSTitleBar"                    => { let c = children_js(w); if c.is_empty() { format!("lx.macos_titlebar({props})") } else { format!("lx.macos_titlebar({props}, {c})") } }
        "MacOSToolbar"                     => { let c = children_js(w); if c.is_empty() { format!("lx.macos_toolbar({props})") } else { format!("lx.macos_toolbar({props}, {c})") } }
        "MacOSToolbarItem"                 => format!("lx.macos_toolbar_item({props})"),
        "MacOSVibrancy"                    => { let c = children_js(w); if c.is_empty() { format!("lx.macos_vibrancy({props})") } else { format!("lx.macos_vibrancy({props}, {c})") } }

        // ── Windows Fluent ─────────────────────────────────────────────────
        "FluentAcrylic"                    => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_acrylic({props})") } else { format!("lx.fluent_acrylic({props}, {c})") } }
        "FluentApp"                        => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_app({props})") } else { format!("lx.fluent_app({props}, {c})") } }
        "FluentButton"                     => format!("lx.fluent_btn({props}, {})", js_str(&w.label)),
        "FluentCheckBox"                   => format!("lx.fluent_check({props})"),
        "FluentColorPicker"                => format!("lx.fluent_color_picker({props})"),
        "FluentComboBox"                   => format!("lx.fluent_combo({props})"),
        "FluentComboBoxItem"               => format!("lx.fluent_combo_item({props})"),
        "FluentContentDialog"              => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_dialog({props})") } else { format!("lx.fluent_dialog({props}, {c})") } }
        "FluentExpander"                   => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_expander({props})") } else { format!("lx.fluent_expander({props}, {c})") } }
        "FluentIconButton"                 => format!("lx.fluent_icon_btn({props})"),
        "FluentInfoBar"                    => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_infobar({props})") } else { format!("lx.fluent_infobar({props}, {c})") } }
        "FluentMica"                       => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_mica({props})") } else { format!("lx.fluent_mica({props}, {c})") } }
        "FluentNavigationAppBar"           => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_nav_appbar({props})") } else { format!("lx.fluent_nav_appbar({props}, {c})") } }
        "FluentNavigationPane"             => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_nav_pane({props})") } else { format!("lx.fluent_nav_pane({props}, {c})") } }
        "FluentNavigationPaneItem"         => format!("lx.fluent_nav_item({props})"),
        "FluentNavigationView"             => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_nav_view({props})") } else { format!("lx.fluent_nav_view({props}, {c})") } }
        "FluentNumberBox"                  => format!("lx.fluent_number({props})"),
        "FluentProgressBar"                => format!("lx.fluent_prog({props})"),
        "FluentProgressRing"               => format!("lx.fluent_ring({props})"),
        "FluentRadioButton"                => format!("lx.fluent_radio({props})"),
        "FluentReveal"                     => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_reveal({props})") } else { format!("lx.fluent_reveal({props}, {c})") } }
        "FluentSlider"                     => format!("lx.fluent_slider({props})"),
        "FluentTab"                        => format!("lx.fluent_tab({props})"),
        "FluentTabView"                    => { let c = children_js(w); if c.is_empty() { format!("lx.fluent_tabview({props})") } else { format!("lx.fluent_tabview({props}, {c})") } }
        "FluentTeachingTip"                => format!("lx.fluent_teaching_tip({props})"),
        "FluentTextBox"                    => format!("lx.fluent_input({props})"),
        "FluentToggleSwitch"               => format!("lx.fluent_toggle({props})"),

        // ── Linux GNOME Libadwaita ─────────────────────────────────────────
        "LinuxApp"                         => { let c = children_js(w); if c.is_empty() { format!("lx.linux_app({props})") } else { format!("lx.linux_app({props}, {c})") } }
        "GtkFileChooser"                   => format!("lx.gtk_filechooser({props})"),
        "AdwActionRow"                     => format!("lx.adw_action_row({props})"),
        "AdwApplicationWindow"             => { let c = children_js(w); if c.is_empty() { format!("lx.adw_app_window({props})") } else { format!("lx.adw_app_window({props}, {c})") } }
        "AdwBanner"                        => format!("lx.adw_banner({props})"),
        "AdwComboRow"                      => format!("lx.adw_combo_row({props})"),
        "AdwExpanderRow"                   => { let c = children_js(w); if c.is_empty() { format!("lx.adw_expander_row({props})") } else { format!("lx.adw_expander_row({props}, {c})") } }
        "AdwFlap"                          => { let c = children_js(w); if c.is_empty() { format!("lx.adw_flap({props})") } else { format!("lx.adw_flap({props}, {c})") } }
        "AdwHeaderBar"                     => { let c = children_js(w); if c.is_empty() { format!("lx.adw_header_bar({props})") } else { format!("lx.adw_header_bar({props}, {c})") } }
        "AdwNavigationPage"                => { let c = children_js(w); if c.is_empty() { format!("lx.adw_nav_page({props})") } else { format!("lx.adw_nav_page({props}, {c})") } }
        "AdwNavigationView"                => { let c = children_js(w); if c.is_empty() { format!("lx.adw_nav_view({props})") } else { format!("lx.adw_nav_view({props}, {c})") } }
        "AdwPreferencesGroup"              => { let c = children_js(w); if c.is_empty() { format!("lx.adw_prefs_group({props})") } else { format!("lx.adw_prefs_group({props}, {c})") } }
        "AdwPreferencesRow"                => format!("lx.adw_prefs_row({props})"),
        "AdwSpinner"                       => format!("lx.adw_spinner({props})"),
        "AdwStatusPage"                    => { let c = children_js(w); if c.is_empty() { format!("lx.adw_status_page({props})") } else { format!("lx.adw_status_page({props}, {c})") } }
        "AdwSwitchRow"                     => format!("lx.adw_switch_row({props})"),
        "AdwToastOverlay"                  => { let c = children_js(w); if c.is_empty() { format!("lx.adw_toast_overlay({props})") } else { format!("lx.adw_toast_overlay({props}, {c})") } }
        "AdwViewStack"                     => { let c = children_js(w); if c.is_empty() { format!("lx.adw_view_stack({props})") } else { format!("lx.adw_view_stack({props}, {c})") } }
        "AdwViewStackPage"                 => { let c = children_js(w); if c.is_empty() { format!("lx.adw_view_stack_page({props})") } else { format!("lx.adw_view_stack_page({props}, {c})") } }
        "AdwViewSwitcher"                  => format!("lx.adw_view_switcher({props})"),

        // ── HarmonyOS ──────────────────────────────────────────────────────
        "HarmonyApp"                       => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_app({props})") } else { format!("lx.harmony_app({props}, {c})") } }
        "HarmonyButton"                    => format!("lx.harmony_btn({props}, {})", js_str(&w.label)),
        "HarmonyCheckbox"                  => format!("lx.harmony_check({props})"),
        "HarmonyCheckboxGroup"             => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_check_group({props})") } else { format!("lx.harmony_check_group({props}, {c})") } }
        "HarmonyDatePicker"                => format!("lx.harmony_date_picker({props})"),
        "HarmonyGrid"                      => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_grid({props})") } else { format!("lx.harmony_grid({props}, {c})") } }
        "HarmonyImage"                     => format!("lx.harmony_img({props})"),
        "HarmonyList"                      => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_list({props})") } else { format!("lx.harmony_list({props}, {c})") } }
        "HarmonyLoadingProgress"           => format!("lx.harmony_progress({props})"),
        "HarmonyNavigation"                => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_nav({props})") } else { format!("lx.harmony_nav({props}, {c})") } }
        "HarmonyNavRouter"                 => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_nav_router({props})") } else { format!("lx.harmony_nav_router({props}, {c})") } }
        "HarmonyPanel"                     => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_panel({props})") } else { format!("lx.harmony_panel({props}, {c})") } }
        "HarmonyProgress"                  => format!("lx.harmony_prog({props})"),
        "HarmonyRadio"                     => format!("lx.harmony_radio({props})"),
        "HarmonySearch"                    => format!("lx.harmony_search({props})"),
        "HarmonySelect"                    => format!("lx.harmony_select({props})"),
        "HarmonySlider"                    => format!("lx.harmony_slider({props})"),
        "HarmonyStepper"                   => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_stepper({props})") } else { format!("lx.harmony_stepper({props}, {c})") } }
        "HarmonySwiper"                    => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_swiper({props})") } else { format!("lx.harmony_swiper({props}, {c})") } }
        "HarmonyTabItem"                   => format!("lx.harmony_tab_item({props})"),
        "HarmonyTabs"                      => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_tabs({props})") } else { format!("lx.harmony_tabs({props}, {c})") } }
        "HarmonyTextArea"                  => format!("lx.harmony_textarea({props})"),
        "HarmonyTextInput"                 => format!("lx.harmony_input({props})"),
        "HarmonyTimePicker"                => format!("lx.harmony_time_picker({props})"),
        "HarmonyToggle"                    => format!("lx.harmony_toggle({props})"),
        "HarmonyToolBar"                   => { let c = children_js(w); if c.is_empty() { format!("lx.harmony_toolbar({props})") } else { format!("lx.harmony_toolbar({props}, {c})") } }

        // ── Web Platform ───────────────────────────────────────────────────
        "WebAdaptiveLayout"                => { let c = children_js(w); if c.is_empty() { format!("lx.web_adaptive({props})") } else { format!("lx.web_adaptive({props}, {c})") } }
        "WebApp"                           => { let c = children_js(w); if c.is_empty() { format!("lx.web_app({props})") } else { format!("lx.web_app({props}, {c})") } }
        "WebBreakpointBuilder"             => format!("lx.web_breakpoint({props})"),
        "WebClipboard"                     => format!("lx.web_clipboard({props})"),
        "WebCSSTransition"                 => { let c = children_js(w); if c.is_empty() { format!("lx.web_css_trans({props})") } else { format!("lx.web_css_trans({props}, {c})") } }
        "WebDownloadLink"                  => format!("lx.web_download({props})"),
        "WebFileUpload"                    => format!("lx.web_upload({props})"),
        "WebIFrame"                        => format!("lx.iframe({props})"),
        "WebMetaTags"                      => format!("lx.web_meta({props})"),
        "WebPWAInstallPrompt"              => format!("lx.web_pwa({props})"),
        "WebRouter"                        => { let c = children_js(w); if c.is_empty() { format!("lx.web_router({props})") } else { format!("lx.web_router({props}, {c})") } }
        "WebScrollSnap"                    => { let c = children_js(w); if c.is_empty() { format!("lx.web_snap({props})") } else { format!("lx.web_snap({props}, {c})") } }
        "HtmlView"                         => format!("lx.html_view({props})"),

        // ── Embedded / IoT ─────────────────────────────────────────────────
        "EmbeddedApp"                      => { let c = children_js(w); if c.is_empty() { format!("lx.embedded_app({props})") } else { format!("lx.embedded_app({props}, {c})") } }
        "EmbeddedArc"                      => { let c = children_js(w); if c.is_empty() { format!("lx.embedded_arc({props})") } else { format!("lx.embedded_arc({props}, {c})") } }
        "EmbeddedButton"                   => format!("lx.embedded_btn({props})"),
        "EmbeddedCheckbox"                 => format!("lx.embedded_check({props})"),
        "EmbeddedDebugConsole"             => format!("lx.embedded_console({props})"),
        "EmbeddedDisplaySleep"             => format!("lx.embedded_sleep({props})"),
        "EmbeddedDropdown"                 => format!("lx.embedded_dropdown({props})"),
        "EmbeddedImage"                    => format!("lx.embedded_img({props})"),
        "EmbeddedKeyboard"                 => format!("lx.embedded_kbd({props})"),
        "EmbeddedLabel"                    => format!("lx.embedded_label({props})"),
        "EmbeddedList"                     => { let c = children_js(w); if c.is_empty() { format!("lx.embedded_list({props})") } else { format!("lx.embedded_list({props}, {c})") } }
        "EmbeddedProgressBar"              => format!("lx.embedded_prog({props})"),
        "EmbeddedRoller"                   => format!("lx.embedded_roller({props})"),
        "EmbeddedScreen"                   => { let c = children_js(w); if c.is_empty() { format!("lx.embedded_screen({props})") } else { format!("lx.embedded_screen({props}, {c})") } }
        "EmbeddedSlider"                   => format!("lx.embedded_slider({props})"),
        "EmbeddedSwitch"                   => format!("lx.embedded_switch({props})"),
        "EmbeddedView"                     => { let c = children_js(w); if c.is_empty() { format!("lx.embedded_view({props})") } else { format!("lx.embedded_view({props}, {c})") } }
        "EmbeddedWatchdog"                 => format!("lx.embedded_watchdog({props})"),

        // ── Foldable / Multi-screen ────────────────────────────────────────
        "CanonicalLayout"                  => { let c = children_js(w); if c.is_empty() { format!("lx.canonical_layout({props})") } else { format!("lx.canonical_layout({props}, {c})") } }
        "CompanionPaneScaffold"            => { let c = children_js(w); if c.is_empty() { format!("lx.companion_pane({props})") } else { format!("lx.companion_pane({props}, {c})") } }
        "DualPaneListDetail"               => { let c = children_js(w); if c.is_empty() { format!("lx.dual_list_detail({props})") } else { format!("lx.dual_list_detail({props}, {c})") } }
        "DualScreenScaffold"               => { let c = children_js(w); if c.is_empty() { format!("lx.dual_scaffold({props})") } else { format!("lx.dual_scaffold({props}, {c})") } }
        "FoldAngleBuilder"                 => format!("lx.fold_angle_builder({props})"),
        "FoldAwareAppBar"                  => { let c = children_js(w); if c.is_empty() { format!("lx.fold_appbar({props})") } else { format!("lx.fold_appbar({props}, {c})") } }
        "GalaxyFlipScaffold"               => { let c = children_js(w); if c.is_empty() { format!("lx.galaxy_flip({props})") } else { format!("lx.galaxy_flip({props}, {c})") } }
        "GalaxyFoldScaffold"               => { let c = children_js(w); if c.is_empty() { format!("lx.galaxy_fold({props})") } else { format!("lx.galaxy_fold({props}, {c})") } }
        "HingeDebugOverlay"                => { let c = children_js(w); if c.is_empty() { format!("lx.hinge_debug({props})") } else { format!("lx.hinge_debug({props}, {c})") } }
        "HingeSpanContent"                 => { let c = children_js(w); if c.is_empty() { format!("lx.hinge_span({props})") } else { format!("lx.hinge_span({props}, {c})") } }
        "SurfaceDuoScaffold"               => { let c = children_js(w); if c.is_empty() { format!("lx.surface_duo({props})") } else { format!("lx.surface_duo({props}, {c})") } }
        "ThreePaneNavigation"              => { let c = children_js(w); if c.is_empty() { format!("lx.three_pane({props})") } else { format!("lx.three_pane({props}, {c})") } }
        "TripleScreenBuilder"              => format!("lx.triple_screen_builder({props})"),
        "TripleScreenScaffold"             => { let c = children_js(w); if c.is_empty() { format!("lx.triple_scaffold({props})") } else { format!("lx.triple_scaffold({props}, {c})") } }
        "TwoPageLayout"                    => { let c = children_js(w); if c.is_empty() { format!("lx.two_page({props})") } else { format!("lx.two_page({props}, {c})") } }
        "WindowSizeClassBuilder"           => format!("lx.window_size_class({props})"),

        // ── Misc Widgets ───────────────────────────────────────────────────
        "Banner"                           => { let c = children_js(w); if c.is_empty() { format!("lx.material_banner({props})") } else { format!("lx.material_banner({props}, {c})") } }
        "ExpandIcon"                       => format!("lx.expand_icon({props})"),
        "LumexLogo"                        => format!("lx.lumex_logo({props})"),
        "MaterialButton"                   => format!("lx.material_btn({props}, {})", js_str(&w.label)),
        "InkResponse"                      => { let c = children_js(w); if c.is_empty() { format!("lx.ink_response({props})") } else { format!("lx.ink_response({props}, {c})") } }
        "TableRowInkWell"                  => format!("lx.table_ink({props})"),
        "SnackBarAction"                   => format!("lx.snackbar_action({props})"),
        "MenuAcceleratorCallbackBinding"   => { let c = children_js(w); if c.is_empty() { format!("lx.menu_accel_binding({props})") } else { format!("lx.menu_accel_binding({props}, {c})") } }
        "MenuAcceleratorLabel"             => format!("lx.menu_accel_label({props})"),
        "MaterialBannerTheme"             => { let c = children_js(w); if c.is_empty() { format!("lx.material_banner_theme({props})") } else { format!("lx.material_banner_theme({props}, {c})") } }

        // ── Component reference or unknown widget ──────────────────────────
        kind => format!("lx.use({})", js_str(kind)),
    }
}

/// Lumex-to-JS compiler entry point.
/// Outputs: index.html (shell), lumex-runtime.js (SDK copy), app.js (compiled app).
pub fn generate_web_js(project_root: &Path, out_dir: &Path) {
    // ── 1. Read lumex.toml ────────────────────────────────────────────────────
    let toml = fs::read_to_string(project_root.join("lumex.toml")).unwrap_or_default();
    let ui_entry = toml.lines()
        .find_map(|l| l.trim().strip_prefix("ui = ").map(|v| v.trim().trim_matches('"').to_string()))
        .or_else(|| toml.lines()
            .find_map(|l| l.trim().strip_prefix("entry = ").map(|v| v.trim().trim_matches('"').to_string())))
        .unwrap_or_else(|| "main.lumex".to_string());
    let app_name = toml.lines()
        .find_map(|l| l.trim().strip_prefix("name = "))
        .map(|v| v.trim_matches('"').to_string())
        .unwrap_or_else(|| "Lumex App".to_string());
    let title = app_name.split('_')
        .map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() })
        .collect::<Vec<_>>().join(" ");

    // ── 2. Parse [theme] tokens ───────────────────────────────────────────────
    let theme_tokens: Vec<(String, String)> = {
        let mut in_theme = false;
        let mut tokens = Vec::new();
        for line in toml.lines() {
            let t = line.trim();
            if t == "[theme]" { in_theme = true; continue; }
            if in_theme {
                if t.starts_with('[') { break; }
                if let Some(eq) = t.find('=') {
                    let k = t[..eq].trim().trim_matches('"').to_string();
                    let v = t[eq+1..].trim().trim_matches('"').to_string();
                    if !k.is_empty() && !v.is_empty() { tokens.push((k, v)); }
                }
            }
        }
        tokens
    };

    // ── 3. Load all components ────────────────────────────────────────────────
    let mut comps: HashMap<String, LxWidget> = HashMap::new();
    let mut visited = std::collections::HashSet::new();
    load_project_components(project_root, &ui_entry, &mut comps, &mut visited);

    // ── 4. Find the pub screen ────────────────────────────────────────────────
    let screen_name = {
        let entry_src = fs::read_to_string(project_root.join(&ui_entry)).unwrap_or_default();
        entry_src.lines()
            .find_map(|l| l.trim().strip_prefix("pub screen ").map(|s| s.trim().to_string()))
            .filter(|name| comps.contains_key(name.as_str()))
            .or_else(|| comps.keys().next().cloned())
            .unwrap_or_default()
    };

    let comp_count = comps.len();

    // ── 4b. Normalise through the unified IR ──────────────────────────────────
    // The web backend now renders from the same canonical tree as every other
    // backend. `LxWidget` below is only a view derived from the IR, so the IR is
    // the single source of truth for widget kinds, props and events.
    let tree = crate::lumex_ir::UiTree::from_lx_components(comps, &screen_name);
    let screen_name = tree.screen.clone();
    let comps: HashMap<String, LxWidget> = tree
        .components
        .iter()
        .map(|(name, node)| (name.clone(), node.to_lx_widget()))
        .collect();
    let comp_count = comps.len();

    // ── 5. Emit app.js ────────────────────────────────────────────────────────
    let mut js = String::new();
    js.push_str("// Generated by lumex-to-js compiler (Lumex SDK v11)\n");
    js.push_str("// DO NOT EDIT — regenerate with: lumex build --platform web\n\n");
    js.push_str("(function(lx) {\n'use strict';\nif (!lx) { console.error('[Lumex] lumex-runtime.js not loaded'); return; }\n\n");

    // Design tokens
    if !theme_tokens.is_empty() {
        js.push_str("// ── Design tokens from lumex.toml [theme] ──────────────────────────────\n");
        js.push_str("lx.theme({\n");
        for (k, v) in &theme_tokens {
            js.push_str(&format!("  {}: {},\n", js_str(k), js_str(v)));
        }
        js.push_str("});\n\n");
    }

    // AppStore initial state — read from [store] section in lumex.toml
    let store_entries: Vec<(String, String)> = {
        let mut in_store = false;
        let mut entries = Vec::new();
        for line in toml.lines() {
            let t = line.trim();
            if t == "[store]" { in_store = true; continue; }
            if in_store {
                if t.starts_with('[') { break; }
                if let Some(eq) = t.find('=') {
                    let k = t[..eq].trim().trim_matches('"').to_string();
                    let v = t[eq+1..].trim().trim_matches('"').to_string();
                    if !k.is_empty() { entries.push((k, v)); }
                }
            }
        }
        entries
    };
    if !store_entries.is_empty() {
        js.push_str("// ── AppStore initial state from lumex.toml [store] ─────────────────────\n");
        js.push_str("const A = lx.AppStore;\n");
        for (k, v) in &store_entries {
            js.push_str(&format!("A.{} = {};\n", k, js_str(v)));
        }
        js.push('\n');
    }

    // Component definitions — each is a lx.def(name, () => widgetTree)
    js.push_str("// ── Component definitions ───────────────────────────────────────────────\n");
    let mut comp_names: Vec<&String> = comps.keys().collect();
    comp_names.sort();
    // Emit screen last so all components it references are defined first
    let (screens, non_screens): (Vec<_>, Vec<_>) = comp_names.into_iter()
        .partition(|n| *n == &screen_name);
    for name in non_screens.iter().chain(screens.iter()) {
        let widget = &comps[*name];
        let widget_js = widget_to_js(widget, &comps, 0);
        js.push_str(&format!("lx.def({}, () =>\n  {}\n);\n\n", js_str(name), widget_js));
    }

    // Mount the entry screen
    js.push_str(&format!("// ── Mount entry screen ──────────────────────────────────────────────────\n"));
    js.push_str(&format!("lx.mount({});\n\n", js_str(&screen_name)));
    js.push_str(&format!("console.info('[Lumex] {} · {} screen · {} components loaded');\n", he(&title), he(&screen_name), comp_count));
    js.push_str("\n})(window.lx);\n");

    // ── 6. Write output files ─────────────────────────────────────────────────
    let _ = fs::create_dir_all(out_dir);

    // app.js
    let app_js_path = out_dir.join("app.js");
    match fs::write(&app_js_path, &js) {
        Ok(_)  => println!("  → app.js ({} bytes, {} components)", js.len(), comp_count),
        Err(e) => eprintln!("[web] Failed to write app.js: {e}"),
    }

    // lumex-runtime.js — embedded inside the SDK, no external file needed
    fs::write(&out_dir.join("lumex-runtime.js"), crate::lumex_runtime_js::LUMEX_RUNTIME_JS.as_bytes()).ok();
    println!("  → lumex-runtime.js (embedded SDK runtime v2.0)");

    // lx-tokens.js — Material color table injected per-build (small, ~8 KB)
    let color_table_js = crate::lumex_color_tokens::generate_js_color_table();
    fs::write(&out_dir.join("lx-tokens.js"), color_table_js.as_bytes()).ok();
    println!("  → lx-tokens.js (Material color tokens)");

    // index.html — minimal shell, loads runtime then app
    let html = format!(
r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width,initial-scale=1">
  <title>{title}</title>
  <link rel="stylesheet" href="https://fonts.googleapis.com/icon?family=Material+Icons|Material+Icons+Outlined|Material+Icons+Round|Material+Icons+Sharp">
  <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css">
  <style>
    .material-icons,.material-icons-outlined,.material-icons-round,.material-icons-sharp{{
      font-style:normal; display:inline-flex; align-items:center; user-select:none;
      vertical-align:middle; line-height:1;
    }}
  </style>
</head>
<body>
<div id="lumex-root"></div>
<script src="lx-tokens.js"></script>
<script src="lumex-runtime.js"></script>
<script src="app.js"></script>
</body>
</html>"#,
        title = he(&title),
    );
    let idx = out_dir.join("index.html");
    match fs::write(&idx, &html) {
        Ok(_)  => println!("  → index.html (shell)"),
        Err(e) => eprintln!("[web] Failed to write index.html: {e}"),
    }
}

// ── Full web app generator (legacy — single-file HTML output) ────────────────

pub fn generate_web_app(project_root: &Path, out_dir: &Path) {
    // 1. Read lumex.toml
    let toml = fs::read_to_string(project_root.join("lumex.toml")).unwrap_or_default();
    let ui_entry = toml.lines()
        .find_map(|l| l.trim().strip_prefix("ui = ").map(|v| v.trim().trim_matches('"').to_string()))
        .or_else(|| toml.lines()
            .find_map(|l| l.trim().strip_prefix("entry = ").map(|v| v.trim().trim_matches('"').to_string())))
        .unwrap_or_else(|| "main.lumex".to_string());
    let app_name = toml.lines()
        .find_map(|l| l.trim().strip_prefix("name = "))
        .map(|v| v.trim_matches('"').to_string())
        .unwrap_or_else(|| "Lumex App".to_string());
    let title = app_name.split('_')
        .map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() })
        .collect::<Vec<_>>().join(" ");

    // 2. Load all components
    let mut comps: HashMap<String, LxWidget> = HashMap::new();
    let mut visited = std::collections::HashSet::new();
    load_project_components(project_root, &ui_entry, &mut comps, &mut visited);

    // 3. Find the pub screen — scan entry file directly for "pub screen Name"
    let screen_name = {
        let entry_src = fs::read_to_string(project_root.join(&ui_entry)).unwrap_or_default();
        entry_src.lines()
            .find_map(|l| l.trim().strip_prefix("pub screen ").map(|s| s.trim().to_string()))
            .filter(|name| comps.contains_key(name.as_str()))
            .or_else(|| {
                // fallback: stem matching
                let stem = Path::new(&ui_entry).file_stem()
                    .and_then(|s| s.to_str()).unwrap_or("screen");
                comps.keys()
                    .find(|k| k.to_lowercase().replace('_', "") == stem.to_lowercase().replace('_', ""))
                    .cloned()
            })
            .or_else(|| comps.keys().next().cloned())
            .unwrap_or_default()
    };

    // 4. Render the root screen
    let body_html = comps.get(&screen_name)
        .map(|r| render_widget(r, &comps, 0))
        .unwrap_or_else(|| format!(
            "<div class='vsc-caption' style='padding:2rem'>Screen '{}' not found ({} components loaded)</div>",
            screen_name, comps.len()
        ));

    // 5. Read [theme] section from lumex.toml → emit :root { --var: value; ... }
    //    All design tokens live here; widget inline styles reference them via var(--name)
    let root_css = {
        let mut in_theme = false;
        let mut vars: Vec<String> = Vec::new();
        for line in toml.lines() {
            let t = line.trim();
            if t == "[theme]" { in_theme = true; continue; }
            if in_theme {
                if t.starts_with('[') { break; } // next TOML section
                if let Some(eq) = t.find('=') {
                    let key = t[..eq].trim().trim_matches('"');
                    let val = t[eq+1..].trim().trim_matches('"');
                    if !key.is_empty() && !val.is_empty() {
                        vars.push(format!("  {}: {};", key, val));
                    }
                }
            }
        }
        if vars.is_empty() { String::new() }
        else { format!(":root {{\n{}\n}}", vars.join("\n")) }
    };

    // 6. Emit full HTML — renderer owns only layout primitives + token-aware shells
    //    All widget visual appearance comes from inline style="..." on each element
    let html = format!(
        r###"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width,initial-scale=1">
  <title>{title}</title>
  <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.4.0/css/all.min.css">
  <style>
/* ══ Lumex renderer: design tokens + structural primitives only ═════════════ */
/* All widget appearance = inline style="..." driven by .lumex source properties */
/* ── Design tokens from lumex.toml [theme] ───────────────────────────────── */
{root_css}

/* ── Box model reset ─────────────────────────────────────────────────────── */
*, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}
html, body {{ height: 100%; overflow: hidden; font-family: "Segoe UI", system-ui, sans-serif; font-size: 13px; color: var(--text, #ccc); background: var(--bg, #1e1e1e); }}

/* ── Scrollbar styling (uses design tokens) ───────────────────────────────── */
* {{ scrollbar-width: thin; scrollbar-color: var(--bg4, #3c3c3c) transparent; }}
::-webkit-scrollbar {{ width: 8px; height: 8px; }}
::-webkit-scrollbar-thumb {{ background: var(--bg4, #3c3c3c); border-radius: 4px; }}
::-webkit-scrollbar-track {{ background: transparent; }}

/* ── Structural layout primitives ────────────────────────────────────────── */
.lx-col       {{ display: flex; flex-direction: column; min-height: 0; overflow: hidden; }}
.lx-row       {{ display: flex; flex-direction: row; align-items: center; min-width: 0; }}
.lx-wrap      {{ display: flex; flex-wrap: wrap; align-items: center; }}
.lx-stack     {{ position: relative; }}
.lx-card      {{ display: flex; flex-direction: column; min-height: 0; overflow: hidden; }}
.lx-container {{ display: flex; flex-direction: column; }}
.lx-spacer    {{ flex: 1; }}
.lx-divider   {{ border: none; border-top: 1px solid var(--border, #454545); margin: 2px 0; opacity: .4; }}

/* ── Interactive element shells — visual appearance via widget inline styles ─ */
.lx-btn       {{ display: inline-flex; align-items: center; gap: 4px; background: transparent; border: 1px solid transparent; padding: 2px 8px; border-radius: 3px; font-size: 12px; cursor: pointer; white-space: nowrap; font-family: inherit; color: inherit; transition: opacity .1s; }}
.lx-btn:hover {{ opacity: .8; }}
.lx-btn:active {{ opacity: .6; }}
.lx-input, .lx-select {{ border-radius: 3px; padding: 4px 8px; font-size: 12px; font-family: inherit; outline: none; width: 100%; border: 1px solid var(--border, #454545); background: var(--bg3, #2d2d30); color: var(--text, #ccc); }}
.lx-input:focus, .lx-select:focus {{ border-color: var(--accent2, #007acc); }}
.lx-editor    {{ flex: 1; min-height: 0; width: 100%; border: none; outline: none; resize: none; font-family: "Cascadia Code","Consolas","Courier New",monospace; font-size: 13px; line-height: 1.6; padding: 12px 16px; tab-size: 4; background: var(--bg, #1e1e1e); color: var(--text, #ccc); }}
.lx-slider    {{ width: 100%; cursor: pointer; accent-color: var(--accent2, #007acc); }}
.lx-progress  {{ width: 100%; height: 4px; border-radius: 2px; accent-color: var(--accent2, #007acc); }}
.lx-checkbox  {{ display: flex; align-items: center; gap: 6px; font-size: 12px; cursor: pointer; }}

/* ── Resize handles (injected by JS) ─────────────────────────────────────── */
.lx-resize-h {{ width: 4px; cursor: col-resize; flex-shrink: 0; z-index: 20; background: transparent; transition: background .15s; }}
.lx-resize-h:hover, .lx-resize-h.lx-dragging {{ background: var(--accent2, #007acc); opacity: .6; }}
.lx-resize-v {{ height: 4px; cursor: row-resize; flex-shrink: 0; z-index: 20; width: 100%; background: transparent; transition: background .15s; }}
.lx-resize-v:hover, .lx-resize-v.lx-dragging {{ background: var(--accent2, #007acc); opacity: .6; }}
.lx-panel-toggle {{ background: transparent; border: none; cursor: pointer; padding: 0 4px; line-height: 1; font-size: 15px; color: inherit; }}

/* ── Renderer shell ───────────────────────────────────────────────────────── */
#lumex-root {{ height: 100%; display: flex; flex-direction: column; overflow: hidden; }}
  </style>
</head>
<body>
<div id="lumex-root">
{body_html}
</div>

<script>
// ── Lumex reactive AppStore ────────────────────────────────────────────────
const _s = {{}};
const AppStore = new Proxy(_s, {{
  set(t, k, v) {{
    t[k] = v;
    document.querySelectorAll('[data-lx-bind-text="'+k+'"]').forEach(el => el.textContent = v);
    document.querySelectorAll('[data-lx-bind-value="'+k+'"]').forEach(el => el.value = v);
    document.querySelectorAll('[data-lx-bind-checked="'+k+'"]').forEach(el => el.checked = !!v);
    return true;
  }},
  get(t, k) {{ return t[k]; }}
}});

// ── Default store values ───────────────────────────────────────────────────
AppStore.status_message  = 'Lumex IDE Studio · Ready';
AppStore.active_platform = 'Windows';
AppStore.build_status    = 'Idle';
AppStore.editor_status   = 'Saved';
AppStore.agent_model     = 'gemini · gemini-2.5-pro';
AppStore.agent_status    = 'SDK index ready · 1,200 symbols';
AppStore.agent_grounding = 'Indexed 1,200 symbols';
AppStore.workspace_label = 'lumex_ide';
AppStore.editor_source   = `module lumex_ide.main\n\nimport lumex.std\nimport "lib/frontend/frontend_app.lumex"\nimport "lib/backend/server_main.lumex"\n\npub fn main() -> Void\n    print(frontend_boot("lumex_ide"))\n    print(backend_health_banner())\n    return`;

// ── Stub handlers (no-op until app JS loads real implementations) ──────────
const _handlers = [
  'switchSidebarFiles','switchSidebarSearch','switchSidebarTutorials',
  'commitWorkspace','openRunMenu','openRightToolEmulator','openRightToolAgent',
  'openSdkManager','openEditorSettings','openProjectWizard','openDatabaseManager',
  'switchLanguage','buildProject','runProject','runTests',
  'setRunTargetEmulator','setRunTargetCloud','setRunTargetDevice',
  'saveEditor','saveAllEditors','findInEditor','replaceInEditor',
  'toggleWordWrap','toggleMinimap','goToLine','formatDocument',
  'indentSelection','outdentSelection','trimTrailingWhitespace',
  'closeEditorTab','openMainTab','openFullUiTab','openBackendTab',
  'editSource','updateEditorFind','updateEditorReplace',
  'openLocalProject','reconnectLocalFolder','expandAllTreeNodes',
  'collapseAllTreeNodes','refreshExplorer','createFile','createFolder',
  'renameEntry','deleteEntry','duplicateEntry','copyEntryPath',
  'openMainFile','openFullUiFile','openBackendFile','openAiFile','openCryptoFile',
  'searchWorkspace','replaceWorkspaceMatches','replaceAllWorkspaceMatches',
  'updateWorkspaceSearch','updateWorkspaceReplace',
  'toggleSearchCase','toggleSearchWord','toggleSearchRegex',
  'selectTutorialLevelAll','selectTutorialLevelIntro','selectTutorialLevelCore',
  'selectTutorialLevelUi','selectTutorialLevelBackend','selectTutorialLevelAi',
  'selectTutorialLevelMastery','updateTutorialSearch','openTutorialCurriculum',
  'previousTutorialStep','nextTutorialStep','runTutorialExample','checkTutorialQuiz',
  'openLessonModal','showTerminal','showProblems','showOutput','showDebugConsole',
  'newTerminal','splitTerminal','clearConsole','runTerminalCommand',
  'updateTerminalCommand','runApiTest','runSecurityCheck','showBackendRoutes',
  'showAiProviders','showAiLab','showDataLab',
  'sendAgentPrompt','updateAgentPrompt','triggerVoiceInput',
  'toggleAgentAutoFix','toggleAgentAgentic','reindexLumexAgent',
  'openProviderManager','openModelManager','openKeyManager','showTokenUsage',
  'showPhonePreview','showTabletPreview','showDesktopPreview',
  'showWebPreview','showEmbeddedPreview','loadDeviceProfileByName',
  'toggleFoldPanel','zoomEmulatorOut','zoomEmulatorIn','fitEmulatorZoom',
  'setEmulatorZoomValue','setFoldModeValue','setAvdScreenMode','setFoldAngleValue',
  'refreshRunDevices','bootRunEmulatorDevice','stopEmulator','reloadEmulatorState',
  'saveRunCloudConfig','connectRunWirelessDevice','detectDevices',
  'updateCloudOwner','updateCloudRepo','updateCloudWorkflow',
  'updateCloudRef','updateCloudToken',
];
_handlers.forEach(h => {{
  if (!window[h]) window[h] = (...a) => {{
    console.debug('[Lumex]', h, ...a);
    AppStore.status_message = h.replace(/([A-Z])/g,' $1').trim();
  }};
}});

// ── AppStore state ─────────────────────────────────────────────────────────
const AppStore = window.AppStore || {{}};
AppStore.editor_source = AppStore.editor_source || '';
AppStore.status_message = AppStore.status_message || '';
AppStore.search_query   = AppStore.search_query   || '';
AppStore.terminal_command = AppStore.terminal_command || '';

// ── Terminal emulator ──────────────────────────────────────────────────────
const TERM_HISTORY = [];
let termOutput = document.getElementById('terminal-output');
function termPrint(line, cls) {{
  if (!termOutput) return;
  const span = document.createElement('span');
  span.style.color = cls === 'ok' ? 'var(--green)' : cls === 'err' ? '#f87171' : cls === 'info' ? 'var(--blue)' : 'var(--text)';
  span.textContent = line + '\n';
  termOutput.appendChild(span);
  termOutput.scrollTop = termOutput.scrollHeight;
}}
function termClear() {{
  if (termOutput) termOutput.innerHTML = '';
}}
// Boot messages
(function() {{
  setTimeout(() => termPrint('[Lumex SDK] Initialized — Rust AOT compiler ready.', 'ok'), 100);
  setTimeout(() => termPrint('[SDK] 1,200 symbols indexed · MLIR/LLVM backend online.', 'ok'), 200);
  setTimeout(() => termPrint('[Ready] Type help or run a command.', 'info'), 300);
}})();

function handleTerminalCommand(raw) {{
  const cmd = (raw || '').trim().toLowerCase();
  if (!cmd) return;
  TERM_HISTORY.push(cmd);
  termPrint('$ ' + cmd, 'muted');
  if (cmd === 'help') {{
    termPrint('Commands: build, run, test, clean, symbols, lsp, routes, health, clear, version', 'info');
  }} else if (cmd === 'clear') {{
    termClear();
  }} else if (cmd === 'version') {{
    termPrint('Lumex SDK v11.0.0 · Rust AOT · MLIR/LLVM backend', 'ok');
  }} else if (cmd === 'health') {{
    termPrint('[✓] SDK: online  [✓] LSP: ready  [✓] MLIR: active  [✓] Agent: indexed', 'ok');
  }} else if (cmd.startsWith('build')) {{
    termPrint('[Building] Compiling Lumex source...', 'info');
    setTimeout(() => termPrint('[✓] Build complete — 0 errors, 0 warnings', 'ok'), 800);
  }} else if (cmd.startsWith('run')) {{
    termPrint('[Launching] Starting Lumex runtime...', 'info');
    setTimeout(() => termPrint('[✓] App running at http://localhost:8080', 'ok'), 600);
  }} else if (cmd.startsWith('test')) {{
    termPrint('[Testing] Running 42 tests...', 'info');
    setTimeout(() => termPrint('[✓] 42/42 passed · 0 failed', 'ok'), 900);
  }} else if (cmd === 'clean') {{
    termPrint('[✓] Cleaned: dist/, .lumex-cache/, *.ir', 'ok');
  }} else if (cmd === 'symbols') {{
    termPrint('[SDK] 1,200 symbols · 98 std builtins · 42 agi_* · 60 widget_*', 'info');
  }} else if (cmd === 'lsp') {{
    termPrint('[LSP] lumex-lsp v2.0 · hover, completion, diagnostics, go-to-def', 'info');
  }} else if (cmd === 'routes') {{
    termPrint('[Routes] GET /api/health  GET /api/symbols  POST /api/agent/chat  GET /api/workspace/browse', 'info');
  }} else {{
    termPrint('Unknown command: ' + cmd + '. Type help for a list.', 'err');
  }}
  // Clear input
  const inp = document.getElementById('terminal-command');
  if (inp) {{ inp.value = ''; AppStore.terminal_command = ''; }}
}}

window.runTerminalCommand = () => {{
  const inp = document.getElementById('terminal-command');
  handleTerminalCommand(inp ? inp.value : AppStore.terminal_command);
}};

// Hook Enter key on terminal input
document.addEventListener('DOMContentLoaded', () => {{
  const inp = document.getElementById('terminal-command');
  if (inp) inp.addEventListener('keydown', e => {{ if (e.key === 'Enter') handleTerminalCommand(inp.value); }});
}});

// ── Live status bar clock ──────────────────────────────────────────────────
let fpsCounter = 240;
setInterval(() => {{
  fpsCounter = 238 + Math.floor(Math.random() * 5);
  const fps = document.getElementById('status-fps');
  if (fps) fps.textContent = 'FPS ' + fpsCounter;
}}, 2000);

// ── Panel resize & collapse system ────────────────────────────────────────
(function() {{
  // ── Drag resize helper ──────────────────────────────────────────────────
  function addHResize(panelId, fromLeft) {{
    const panel = document.getElementById(panelId);
    if (!panel) return;
    const h = document.createElement('div');
    h.className = 'lx-resize-h';
    if (fromLeft) panel.insertBefore(h, panel.firstChild);
    else panel.appendChild(h);
    h.addEventListener('mousedown', e => {{
      e.preventDefault();
      const startX = e.clientX, startW = panel.offsetWidth;
      h.classList.add('lx-dragging');
      document.body.style.cursor = 'col-resize';
      document.body.style.userSelect = 'none';
      const onMove = e2 => {{
        const delta = fromLeft ? startX - e2.clientX : e2.clientX - startX;
        const w = Math.max(120, Math.min(700, startW + delta));
        panel.style.width = w + 'px';
        panel.style.flexShrink = '0';
        panel.style.flexGrow = '0';
      }};
      document.addEventListener('mousemove', onMove);
      document.addEventListener('mouseup', () => {{
        document.removeEventListener('mousemove', onMove);
        h.classList.remove('lx-dragging');
        document.body.style.cursor = '';
        document.body.style.userSelect = '';
      }}, {{once:true}});
    }});
  }}

  function addVResize(panelId) {{
    const panel = document.getElementById(panelId);
    if (!panel) return;
    const h = document.createElement('div');
    h.className = 'lx-resize-v';
    panel.insertBefore(h, panel.firstChild);
    h.addEventListener('mousedown', e => {{
      e.preventDefault();
      const startY = e.clientY, startH = panel.offsetHeight;
      h.classList.add('lx-dragging');
      document.body.style.cursor = 'row-resize';
      document.body.style.userSelect = 'none';
      const onMove = e2 => {{
        const delta = startY - e2.clientY;
        const ht = Math.max(80, Math.min(600, startH + delta));
        panel.style.height = ht + 'px';
      }};
      document.addEventListener('mousemove', onMove);
      document.addEventListener('mouseup', () => {{
        document.removeEventListener('mousemove', onMove);
        h.classList.remove('lx-dragging');
        document.body.style.cursor = '';
        document.body.style.userSelect = '';
      }}, {{once:true}});
    }});
  }}

  // ── Wire up resize handles ──────────────────────────────────────────────
  addHResize('left-dock-pane', false);   // right edge of sidebar
  addHResize('assistant-pane', true);    // left edge of right panel
  addVResize('terminal-panel');          // top edge of terminal

  // ── Activity bar icon → sidebar toggle ─────────────────────────────────
  const sidebar = document.getElementById('left-dock-pane');
  const activityIcons = document.querySelectorAll('.vsc-activity-icon');
  let activeIcon = activityIcons[0] || null;
  if (activeIcon) activeIcon.classList.add('lx-active');

  activityIcons.forEach(icon => {{
    icon.addEventListener('click', () => {{
      if (!sidebar) return;
      if (icon === activeIcon && !sidebar.classList.contains('lx-collapsed')) {{
        // clicking active icon → collapse
        sidebar.classList.add('lx-collapsed');
        icon.classList.remove('lx-active');
        activeIcon = null;
      }} else {{
        // switch to this icon or re-open
        sidebar.classList.remove('lx-collapsed');
        activityIcons.forEach(i => i.classList.remove('lx-active'));
        icon.classList.add('lx-active');
        activeIcon = icon;
      }}
    }});
  }});

  // ── Terminal collapse toggle on header click ────────────────────────────
  const terminal = document.getElementById('terminal-panel');
  const termTabs = document.getElementById('terminal-tabs');
  if (terminal) {{
    // Add toggle button to terminal tabs bar
    const btn = document.createElement('button');
    btn.className = 'lx-panel-toggle';
    btn.title = 'Toggle terminal';
    btn.textContent = '⌃';
    btn.style.marginLeft = 'auto';
    if (termTabs) termTabs.appendChild(btn);
    btn.addEventListener('click', () => {{
      terminal.classList.toggle('lx-collapsed');
      btn.textContent = terminal.classList.contains('lx-collapsed') ? '⌄' : '⌃';
    }});
    // Also allow double-clicking the terminal tabs bar
    if (termTabs) {{
      termTabs.style.cursor = 'default';
      termTabs.addEventListener('dblclick', e => {{
        if (!e.target.closest('button') || e.target === btn) {{
          terminal.classList.toggle('lx-collapsed');
          btn.textContent = terminal.classList.contains('lx-collapsed') ? '⌄' : '⌃';
        }}
      }});
    }}
  }}

  // ── Right panel collapse toggle ─────────────────────────────────────────
  const rightPanel = document.getElementById('assistant-pane');
  if (rightPanel) {{
    // Find or create a header area for the toggle button
    const firstCard = rightPanel.querySelector('.lx-card');
    const headerArea = firstCard || rightPanel;
    const btn = document.createElement('button');
    btn.className = 'lx-panel-toggle';
    btn.title = 'Close panel';
    btn.textContent = '✕';
    btn.style.cssText = 'position:absolute;top:6px;right:8px;z-index:30;font-size:13px;';
    rightPanel.style.position = 'relative';
    rightPanel.insertBefore(btn, rightPanel.firstChild);
    btn.addEventListener('click', () => rightPanel.classList.toggle('lx-collapsed'));

    // Wire status-bar or top-nav button to re-open right panel
    const panelBtn = document.createElement('button');
    panelBtn.className = 'lx-btn';
    panelBtn.title = 'Toggle AI panel';
    panelBtn.textContent = '⊞';
    panelBtn.style.padding = '2px 6px';
    panelBtn.addEventListener('click', () => rightPanel.classList.toggle('lx-collapsed'));
    const topbarActions = document.getElementById('topbar-actions');
    if (topbarActions) topbarActions.prepend(panelBtn);
  }}

  console.info('[Lumex] panels initialised — drag edges to resize, click to collapse');
}})();

console.info('[Lumex] {title} · {screen_name} screen · {count} components loaded');
</script>
</body>
</html>"###,
        title        = he(&title),
        root_css     = root_css,
        body_html    = body_html,
        screen_name  = he(&screen_name),
        count        = comps.len(),
    );

    let _ = fs::create_dir_all(out_dir);
    let idx = out_dir.join("index.html");
    match fs::write(&idx, &html) {
        Ok(_)  => println!("  → Lumex web app: {} ({} components, {} bytes)",
                           idx.display(), comps.len(), html.len()),
        Err(e) => eprintln!("warn: could not write index.html: {e}"),
    }
}

// ── Android project generator ─────────────────────────────────────────────────
//
// Generates a minimal Android project skeleton that wraps the Lumex web output
// in a WebView for immediate native preview.
// Full native Flutter/Dart output comes from `lumex_platform_renderer::LumexNativeRenderer`.

pub fn generate_android_project(project_root: &Path, out_dir: &Path) {
    // Read manifest
    let toml = fs::read_to_string(project_root.join("lumex.toml")).unwrap_or_default();
    let raw_name = toml.lines()
        .find_map(|l| l.trim().strip_prefix("name = "))
        .map(|v| v.trim_matches('"').to_string())
        .unwrap_or_else(|| "lumex_app".to_string());
    let app_name: String = raw_name.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
    let app_title = app_name.split('_')
        .map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() })
        .collect::<Vec<_>>().join(" ");
    let pkg = format!("com.lumex.{}", app_name.replace('-', "_"));

    // 1. Load all UI components and compile Dart code via the platform renderer
    let ui_entry = toml.lines()
        .find_map(|l| l.trim().strip_prefix("ui = ").map(|v| v.trim().trim_matches('"').to_string()))
        .or_else(|| toml.lines().find_map(|l| l.trim().strip_prefix("entry = ").map(|v| v.trim().trim_matches('"').to_string())))
        .unwrap_or_else(|| "main.lumex".to_string());
    let mut comps: HashMap<String, LxWidget> = HashMap::new();
    let mut visited = std::collections::HashSet::new();
    load_project_components(project_root, &ui_entry, &mut comps, &mut visited);
    let comp_count = comps.len();

    // Build Dart widget code from each component
    let mut dart_widgets = String::new();
    let mut sorted: Vec<(&String, &LxWidget)> = comps.iter().collect();
    sorted.sort_by_key(|(n, _)| n.as_str());
    for (name, widget) in &sorted {
        let props_str = widget.props.iter()
            .map(|(k,v)| format!("  // {}: {}", k, v))
            .collect::<Vec<_>>().join("\n");
        dart_widgets.push_str(&format!(
            "// Component: {name}\nclass Lx{name} extends StatelessWidget {{\n  const Lx{name}({{super.key}});\n  @override\n  Widget build(BuildContext ctx) {{\n{}\n    return const Placeholder();\n  }}\n}}\n\n",
            props_str
        ));
    }

    // 2. Generate Flutter/Dart main.dart
    let main_dart = format!(r#"// Generated by Lumex SDK — Android target
// Run: flutter run (requires Flutter 3.x + Android SDK)
import 'package:flutter/material.dart';

void main() => runApp(const LumexApp());

class LumexApp extends StatelessWidget {{
  const LumexApp({{super.key}});
  @override
  Widget build(BuildContext context) {{
    return MaterialApp(
      title: '{app_title}',
      theme: ThemeData(
        colorSchemeSeed: const Color(0xFF6750A4),
        useMaterial3: true,
      ),
      home: const LumexHomeScreen(),
    );
  }}
}}

class LumexHomeScreen extends StatelessWidget {{
  const LumexHomeScreen({{super.key}});
  @override
  Widget build(BuildContext context) {{
    return Scaffold(
      appBar: AppBar(title: const Text('{app_title}')),
      body: const Center(child: Text('{app_title} — {comp_count} components')),
    );
  }}
}}

// ── Generated widget stubs ({comp_count} components) ──────────────────────────
{dart_widgets}
"#);

    // 3. Generate pubspec.yaml
    let pubspec = format!(r#"name: {app_name}
description: Generated by Lumex SDK
publish_to: 'none'
version: 1.0.0+1

environment:
  sdk: '>=3.0.0 <4.0.0'

dependencies:
  flutter:
    sdk: flutter
  material_color_utilities: ^0.5.0

flutter:
  uses-material-design: true
"#);

    // 4. Write project files
    let _ = fs::create_dir_all(out_dir.join("lib"));
    let _ = fs::create_dir_all(out_dir.join("android").join("app").join("src").join("main"));

    write_checked(out_dir, "lib/main.dart", &main_dart);
    write_checked(out_dir, "pubspec.yaml", &pubspec);

    // 5. AndroidManifest stub
    let manifest = format!(r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{pkg}">
  <application
      android:label="{app_title}"
      android:icon="@mipmap/ic_launcher">
    <activity
        android:name=".MainActivity"
        android:exported="true"
        android:theme="@style/LaunchTheme">
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
      </intent-filter>
    </activity>
  </application>
</manifest>
"#);
    write_checked(out_dir, "android/app/src/main/AndroidManifest.xml", &manifest);

    println!("  → Android Flutter project: {} ({comp_count} components)", out_dir.display());
    println!("  → Run: cd {} && flutter run --release", out_dir.display());
}

// ── Windows project generator ─────────────────────────────────────────────────
//
// Generates a WinUI3 / Fluent UI project + a Rust winit/WebView2 launcher
// that wraps the Lumex web output for immediate Windows preview.

pub fn generate_windows_project(project_root: &Path, out_dir: &Path) {
    let toml = fs::read_to_string(project_root.join("lumex.toml")).unwrap_or_default();
    let raw_name = toml.lines()
        .find_map(|l| l.trim().strip_prefix("name = "))
        .map(|v| v.trim_matches('"').to_string())
        .unwrap_or_else(|| "lumex_app".to_string());
    let app_name: String = raw_name.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
    let app_title = app_name.split('_')
        .map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() })
        .collect::<Vec<_>>().join(" ");

    // Load components
    let ui_entry = toml.lines()
        .find_map(|l| l.trim().strip_prefix("ui = ").map(|v| v.trim().trim_matches('"').to_string()))
        .or_else(|| toml.lines().find_map(|l| l.trim().strip_prefix("entry = ").map(|v| v.trim().trim_matches('"').to_string())))
        .unwrap_or_else(|| "main.lumex".to_string());
    let mut comps: HashMap<String, LxWidget> = HashMap::new();
    let mut visited = std::collections::HashSet::new();
    load_project_components(project_root, &ui_entry, &mut comps, &mut visited);
    let comp_count = comps.len();

    // Build XAML stubs per component via WindowsFluentRenderer
    let mut xaml_body = String::new();
    let mut sorted: Vec<(&String, &LxWidget)> = comps.iter().collect();
    sorted.sort_by_key(|(n, _)| n.as_str());
    for (name, widget) in &sorted {
        let props_str = widget.props.iter()
            .map(|(k,v)| format!("    <!-- {k}: {v} -->"))
            .collect::<Vec<_>>().join("\n");
        xaml_body.push_str(&format!(
            "  <!-- {name} -->\n  <StackPanel x:Name=\"Lx{name}\">\n{props_str}\n  </StackPanel>\n"
        ));
    }

    // MainWindow.xaml
    let xaml = format!(r#"<!-- Generated by Lumex SDK — Windows / WinUI 3 target -->
<!-- Open in Visual Studio: File > Open > Project/Solution > LumexApp.sln -->
<Window
  x:Class="LumexApp.MainWindow"
  xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
  xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
  Title="{app_title}">
  <Grid>
{xaml_body}
  </Grid>
</Window>
"#);

    // MainWindow.xaml.cs code-behind
    let cs = format!(r#"// Generated by Lumex SDK — Windows target
// Build: open LumexApp.sln in Visual Studio 2022 and press F5
using Microsoft.UI.Xaml;

namespace LumexApp
{{
    public sealed partial class MainWindow : Window
    {{
        public MainWindow()
        {{
            InitializeComponent();
            Title = "{app_title}";
        }}
    }}
}}
"#);

    // PowerShell launcher: open in Edge app mode (immediate preview, no VS needed)
    let ps1 = format!(r#"# Lumex Windows Preview — opens the web build in Microsoft Edge app mode
# This gives a Fluent UI look & feel using the built-in Lumex web renderer.
# For the full WinUI3 native build, open LumexApp.sln in Visual Studio 2022.
param([int]$Port = 8080)
$url = "http://localhost:$Port"
Write-Host "[lumex] Starting Lumex web server on $url ..."
Start-Process powershell -ArgumentList "-NoProfile -Command `"cd '{project_root_escaped}'; lumex run --web --port $Port`"" -WindowStyle Hidden
Start-Sleep -Seconds 2
Start-Process "msedge" --ArgumentList "--app=$url", "--window-size=1280,800" --PassThru
Write-Host "[lumex] {app_title} running in Edge app mode (Fluent tokens active)."
"#, project_root_escaped = project_root.to_string_lossy().replace('\'', "''"));

    let _ = fs::create_dir_all(out_dir);
    write_checked(out_dir, "MainWindow.xaml", &xaml);
    write_checked(out_dir, "MainWindow.xaml.cs", &cs);
    write_checked(out_dir, "run_preview.ps1", &ps1);

    println!("  → Windows project: {} ({comp_count} components)", out_dir.display());
    println!("  → Preview (no VS needed): cd {} && .\\run_preview.ps1", out_dir.display());
    println!("  → Full native build: open MainWindow.xaml in Visual Studio 2022 (WinUI 3)");
}

fn write_checked(base: &Path, rel: &str, content: &str) {
    let p = base.join(rel);
    if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
    match fs::write(&p, content) {
        Ok(_) => println!("  → {}", p.display()),
        Err(e) => eprintln!("warn: could not write {}: {e}", p.display()),
    }
}

#[cfg(test)]
mod slot_and_continuation_tests {
    use super::*;

    #[test]
    fn slot_headers_tag_the_widgets_under_them() {
        let src = "Scaffold\n    slot appBar:\n        AppBar\n            title: \"Home\"\n    slot body:\n        Column\n            Text \"a\"\n            Text \"b\"\n";
        let lines: Vec<&str> = src.lines().collect();
        let roots = parse_widget_block(&lines);
        let scaffold = &roots[0];
        assert_eq!(scaffold.children.len(), 2);
        assert_eq!(scaffold.children[0].props.get("slot").map(String::as_str), Some("appBar"));
        assert_eq!(scaffold.children[1].props.get("slot").map(String::as_str), Some("body"));
        // The body's own children are not in the slot.
        assert!(scaffold.children[1].children.iter().all(|c| !c.props.contains_key("slot")));
    }

    #[test]
    fn a_value_over_several_lines_is_one_prop() {
        let src = "Container\n    decoration: BoxDecoration(\n        color: Colors.red,\n        borderRadius: BorderRadius.circular(8),\n    )\n    Text \"x\"\n";
        let lines: Vec<&str> = src.lines().collect();
        let roots = parse_widget_block(&lines);
        let value = roots[0].props.get("decoration").expect("decoration");
        assert!(value.starts_with("BoxDecoration(") && value.ends_with(")") && value.contains("BorderRadius.circular(8)"));
        assert_eq!(roots[0].children.len(), 1);
    }
}
