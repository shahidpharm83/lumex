//! lumex_ir.rs — Unified typed intermediate representation for Lumex UI.
//!
//! Every front-end (indentation `.lumex` parser, compiler markup bridge) and every
//! back-end (web `lx.*()` emitter, platform code generators, `ui-renderer`) should
//! converge on these types: one tree shape, one typed prop system, one event model.
//! A widget described once must behave identically no matter which renderer consumes
//! it, which is the foundation for real per-platform native backends.
//!
//! ```text
//!   .lumex source ─┐
//!   markup output ─┼─▶  UiTree / UiNode  ─▶  Web (lx.*) / Dart / XAML / ArkTS / LVGL
//!   ui-renderer  ──┘
//! ```
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use crate::lumex_platform_renderer::WidgetNode as PlatformWidgetNode;
use crate::lumex_ui_runtime::{ColorValue, PropValue};
use crate::lumex_web_renderer::{collect_components, load_project_components, LxWidget};

mod flutter;

pub type NodeId = String;

// ── Event binding ─────────────────────────────────────────────────────────────

/// A single event subscription on a node. `handler` is the user function name
/// (e.g. `openProjectWizard`); `payload` carries any inline arguments.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventBinding {
    pub handler: String,
    #[serde(default)]
    pub payload: BTreeMap<String, PropValue>,
}

impl EventBinding {
    pub fn new(handler: impl Into<String>) -> Self {
        Self { handler: handler.into(), payload: BTreeMap::new() }
    }
}

// ── Node ──────────────────────────────────────────────────────────────────────

/// Canonical widget node. `kind` is the full catalog name (`"Column"`, `"Button"`,
/// `"CupertinoNavigationBar"`, …), not a reduced enum — so the IR never loses a
/// widget before it reaches a backend.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UiNode {
    pub kind: String,
    pub id: NodeId,
    /// Inline text/label carried by `Text "..."`, `Button "OK"`, etc.
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub props: BTreeMap<String, PropValue>,
    #[serde(default)]
    pub events: BTreeMap<String, EventBinding>,
    #[serde(default)]
    pub children: Vec<UiNode>,
    /// Named child slots (e.g. `body`, `leading`, `trailing`) referencing child indices.
    #[serde(default)]
    pub child_slots: BTreeMap<String, Vec<usize>>,
    /// Per-platform prop overrides keyed by lowercase platform name.
    #[serde(default)]
    pub platform_overrides: BTreeMap<String, BTreeMap<String, PropValue>>,
}

impl UiNode {
    pub fn new(kind: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            id: String::new(),
            label: String::new(),
            props: BTreeMap::new(),
            events: BTreeMap::new(),
            children: Vec::new(),
            child_slots: BTreeMap::new(),
            platform_overrides: BTreeMap::new(),
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn prop(mut self, key: impl Into<String>, value: PropValue) -> Self {
        self.props.insert(key.into(), value);
        self
    }

    pub fn event(mut self, name: impl Into<String>, handler: impl Into<String>) -> Self {
        self.events.insert(name.into(), EventBinding::new(handler));
        self
    }

    pub fn child(mut self, child: UiNode) -> Self {
        self.children.push(child);
        self
    }

    /// Depth-first visit of this node and all descendants.
    pub fn walk(&self, f: &mut impl FnMut(&UiNode)) {
        f(self);
        for child in &self.children {
            child.walk(f);
        }
    }

    pub fn widget_count(&self) -> usize {
        let mut n = 0;
        self.walk(&mut |_| n += 1);
        n
    }

    pub fn max_depth(&self) -> usize {
        let child_depth = self.children.iter().map(UiNode::max_depth).max().unwrap_or(0);
        1 + child_depth
    }

    pub fn has_events(&self) -> bool {
        let mut found = false;
        self.walk(&mut |n| {
            if !n.events.is_empty() {
                found = true;
            }
        });
        found
    }

    pub fn has_bindings(&self) -> bool {
        let mut found = false;
        self.walk(&mut |n| {
            for v in n.props.values() {
                if matches!(v, PropValue::Binding(_)) {
                    found = true;
                }
            }
        });
        found
    }

    // ── Convert from the indentation `.lumex` parser (web reference front-end) ──

    pub fn from_lx_widget(w: &LxWidget) -> UiNode {
        UiNode::from_lx_at(w, "0")
    }

    fn from_lx_at(w: &LxWidget, path: &str) -> UiNode {
        // Flutter-style inline widgets (`appBar: AppBar(...)`, `child: Text('x')`) become children.
        let inlined = flutter::inline_slots(w);
        let w = inlined.as_ref().unwrap_or(w);
        let mut props: BTreeMap<String, PropValue> = BTreeMap::new();
        let mut events: BTreeMap<String, EventBinding> = BTreeMap::new();
        for (key, raw) in &w.props {
            if is_event_key(key) {
                events.insert(key.clone(), EventBinding::new(raw.clone()));
            } else if matches!(key.as_str(), "bindings" | "shortcuts") && raw.trim().starts_with('{') {
                // Keyboard shortcuts: `{SingleActivator(LogicalKeyboardKey.keyS, control: true): save}`.
                if let Some(map) = flutter::shortcut_map(raw) {
                    props.insert(key.clone(), map);
                }
            } else {
                let value = match parse_prop_value(raw) {
                    PropValue::Str(s) => PropValue::Str(unescape_string_literal(&s)),
                    other => other,
                };
                props.insert(key.clone(), value);
            }
        }
        // `FilledButton.tonal`, `SizedBox.expand`: the widget the named constructor builds.
        let written = flutter::constructor_kind(&w.kind, &mut props);
        // Flutter-style values (`EdgeInsets.all(8)`, `BoxDecoration(...)`, `TextStyle(...)`, enums,
        // `Icon(Icons.x)`) become the flat props the native widgets read.
        flutter::normalize(&written, &mut props);
        // Material widgets that share a renderer with another kind: the native kind and its default variant.
        let (mut kind, alias_variant) = match material_alias(&written) {
            Some((native, variant)) => (native.to_string(), Some(variant)),
            None => (written.clone(), None),
        };
        // Text and icons Flutter passes as a child widget or a `label:`/`title:` prop become the
        // node's label and icon, which is where the native widgets draw them from.
        let mut label = w.label.clone();
        let mut lx_children = w.children.clone();
        // Slots whose Cupertino names differ from the Material scaffold's.
        let renames: &[(&str, &str)] = match written.as_str() {
            "CupertinoTabScaffold" => &[("tabBar", "bottomNavigationBar")],
            "CupertinoPageScaffold" => &[("navigationBar", "appBar"), ("child", "body")],
            _ => &[],
        };
        for child in &mut lx_children {
            if let Some(slot) = child.props.get("slot").cloned() {
                if let Some((_, to)) = renames.iter().find(|(from, _)| *from == slot) {
                    child.props.insert("slot".to_string(), to.to_string());
                }
            }
        }
        // A FAB's size: the named constructor (`.small`, `.large`, `.extended`) or `mini: true`.
        if written.starts_with("FloatingActionButton") {
            let size = match written.as_str() {
                "FloatingActionButtonSmall" => "small",
                "FloatingActionButtonLarge" => "large",
                "FloatingActionButtonExtended" => "extended",
                _ if matches!(props.get("mini"), Some(PropValue::Bool(true))) => "small",
                _ => "regular",
            };
            props.entry("fabSize".to_string()).or_insert(PropValue::Str(size.into()));
        }
        // A FAB's lone icon child is its icon, drawn in the button's foreground colour.
        if written.starts_with("FloatingActionButton") {
            if let [only] = lx_children.as_mut_slice() {
                if only.kind == "Icon" && !only.props.contains_key("slot") {
                    only.props.insert("slot".to_string(), "icon".to_string());
                }
            }
        }
        flutter::lift_label(&kind, &mut label, &mut props, &mut lx_children);
        // `FloatingActionButton.extended(isExtended: false)` shows only its icon.
        if written == "FloatingActionButtonExtended" && matches!(props.get("isExtended"), Some(PropValue::Bool(false))) {
            label.clear();
            props.insert("fabSize".to_string(), PropValue::Str("regular".into()));
        }
        // A TextField with Flutter's InputDecoration parts (label, helper or error text, icons,
        // masking, a counter) is drawn by the field that has them.
        let decorated = ["labelText", "helperText", "errorText", "prefixIcon", "suffixIcon", "obscureText", "maxLength"].iter().any(|k| props.contains_key(*k));
        let multiline = matches!(props.get("maxLines"), Some(PropValue::Int(n)) if *n != 1) || matches!(props.get("multiline"), Some(PropValue::Bool(true)));
        if kind == "TextField" && decorated && !multiline {
            kind = "TextFormField".to_string();
        }
        if let Some(variant) = alias_variant {
            props.entry("variant".to_string()).or_insert_with(|| PropValue::Str(variant.to_string()));
        }
        // A Tooltip's `message` is shown the way every node's `title` is: on hover or long press.
        if w.kind == "Tooltip" && !props.contains_key("title") {
            if let Some(message) = props.get("message").cloned() {
                props.insert("title".to_string(), message);
            }
        }
        // Material 3 BottomAppBar: 80 tall, 16/12 padding, a raised surface fill, elevation 3.
        if w.kind == "BottomAppBar" {
            if let Some(color) = props.remove("color") {
                props.entry("background".to_string()).or_insert(color);
            }
            for (key, value) in [
                ("height", PropValue::Int(80)),
                ("padding", PropValue::Str("12 16 12 16".into())),
                ("background", PropValue::Color(ColorValue { r: 46, g: 48, b: 58, a: 255 })),
                ("elevation", PropValue::Int(3)),
                ("borderRadius", PropValue::Int(0)),
                ("crossAxisAlignment", PropValue::Str("center".into())),
            ] {
                props.entry(key.to_string()).or_insert(value);
            }
        }
        // A Tooltip's own box and text props style its bubble, not the wrapped child's layout:
        // `padding`, `margin`, `height`, `decoration` (lowered to `background`/`borderRadius`) and
        // `textStyle` (lowered to `fontSize`/`fontWeight`/`color`) move under a `tooltip` prefix.
        if w.kind == "Tooltip" {
            for key in ["padding", "margin", "height", "background", "borderRadius", "fontSize", "fontWeight", "color"] {
                if let Some(value) = props.remove(key) {
                    let mut chars = key.chars();
                    let name: String = chars.next().map(|c| c.to_ascii_uppercase()).into_iter().chain(chars).collect();
                    props.insert(format!("tooltip{name}"), value);
                }
            }
        }
        let id = prop_as_string(&props, "widgetId")
            .or_else(|| prop_as_string(&props, "id"))
            .unwrap_or_else(|| format!("{}-{}", w.kind.to_ascii_lowercase(), path));
        if let Some(control) = list_tile_control(&w.kind) {
            return list_tile_row(w, props, events, id, control);
        }
        let mut children: Vec<UiNode> = lx_children
            .iter()
            .enumerate()
            .map(|(i, c)| UiNode::from_lx_at(c, &format!("{path}.{i}")))
            .collect();
        // A ListView's `itemExtent` gives every item that length along the scroll direction.
        if kind == "ListView" || written == "SliverFixedExtentList" {
            if let Some(extent) = props.get("itemExtent").filter(|v| matches!(v, PropValue::Int(_) | PropValue::Float(_))).cloned() {
                let horizontal = matches!(props.get("scrollDirection"), Some(PropValue::Str(d)) if d == "horizontal");
                let axis = if horizontal { "width" } else { "height" };
                for child in &mut children {
                    child.props.entry(axis.to_string()).or_insert_with(|| extent.clone());
                }
            }
        }
        // A SliverFillRemaining takes the rest of its scroll view.
        if written == "SliverFillRemaining" {
            props.entry("expand".to_string()).or_insert(PropValue::Bool(true));
        }
        if matches!(written.as_str(), "CupertinoListSection" | "CupertinoListSectionInsetGrouped" | "CupertinoFormSection" | "CupertinoFormSectionInsetGrouped") {
            children = list_section(&written, &id, &mut props, children);
        }
        // A Container's `transform` turns the whole box (decoration included) but not its margin, so
        // the box goes inside a `Transform` that takes over its place in the parent.
        let transformed = ["angle", "translateX", "translateY", "scaleX", "scaleY"].iter().any(|k| props.contains_key(*k));
        if transformed && matches!(written.as_str(), "Container" | "AnimatedContainer") {
            let mut outer: BTreeMap<String, PropValue> = BTreeMap::new();
            for key in ["angle", "translateX", "translateY", "scaleX", "scaleY"] {
                if let Some(v) = props.remove(key) {
                    outer.insert(key.to_string(), v);
                }
            }
            if let Some(origin) = props.remove("transformAlignment") {
                outer.insert("alignment".to_string(), origin);
            }
            for key in ["margin", "slot", "flex", "fit", "expand", "visible", "showAbove", "showBelow"] {
                if let Some(v) = props.remove(key) {
                    outer.insert(key.to_string(), v);
                }
            }
            outer.insert("variant".to_string(), PropValue::Str("default".into()));
            let inner = UiNode { kind, id: format!("{id}~box"), label, props, events, children, child_slots: BTreeMap::new(), platform_overrides: BTreeMap::new() };
            return UiNode { kind: "Transform".to_string(), id, label: String::new(), props: outer, events: BTreeMap::new(), children: vec![inner], child_slots: BTreeMap::new(), platform_overrides: BTreeMap::new() };
        }
        UiNode {
            kind,
            id,
            label,
            props,
            events,
            children,
            child_slots: BTreeMap::new(),
            platform_overrides: BTreeMap::new(),
        }
    }

    /// Project this node back to the legacy `LxWidget` view used by the web emitter.
    pub fn to_lx_widget(&self) -> LxWidget {
        let mut props: HashMap<String, String> = HashMap::new();
        for (key, value) in &self.props {
            props.insert(key.clone(), prop_value_to_source(value));
        }
        if !self.id.is_empty() && !props.contains_key("widgetId") && !props.contains_key("id") {
            props.insert("widgetId".to_string(), self.id.clone());
        }
        for (name, binding) in &self.events {
            props.insert(name.clone(), binding.handler.clone());
        }
        LxWidget {
            kind: self.kind.clone(),
            label: self.label.clone(),
            props,
            children: self.children.iter().map(UiNode::to_lx_widget).collect(),
        }
    }

    // ── Convert from/to the platform renderer IR (`WidgetNode`) ────────────────

    pub fn from_platform(node: &PlatformWidgetNode) -> UiNode {
        let mut props: BTreeMap<String, PropValue> = BTreeMap::new();
        for (key, value) in &node.props {
            props.insert(key.clone(), prop_value_from_json(value));
        }
        let label = prop_as_string(&props, "data")
            .or_else(|| prop_as_string(&props, "label"))
            .unwrap_or_default();
        let events = node
            .events
            .iter()
            .map(|(name, handler)| (name.clone(), EventBinding::new(handler.clone())))
            .collect();
        let platform_overrides = node
            .platform_overrides
            .iter()
            .map(|(platform, overrides)| {
                let mapped = overrides
                    .iter()
                    .map(|(k, v)| (k.clone(), prop_value_from_json(v)))
                    .collect();
                (platform.clone(), mapped)
            })
            .collect();
        UiNode {
            kind: node.widget_type.clone(),
            id: node.id.clone(),
            label,
            props,
            events,
            children: node.children.iter().map(UiNode::from_platform).collect(),
            child_slots: BTreeMap::new(),
            platform_overrides,
        }
    }

    pub fn to_platform(&self) -> PlatformWidgetNode {
        let mut props: HashMap<String, serde_json::Value> = HashMap::new();
        for (key, value) in &self.props {
            props.insert(key.clone(), prop_value_to_json(value));
        }
        if !self.label.is_empty() && !props.contains_key("data") && !props.contains_key("label") {
            props.insert("data".to_string(), serde_json::Value::String(self.label.clone()));
        }
        let events = self
            .events
            .iter()
            .map(|(name, binding)| (name.clone(), binding.handler.clone()))
            .collect();
        let platform_overrides = self
            .platform_overrides
            .iter()
            .map(|(platform, overrides)| {
                let mapped = overrides
                    .iter()
                    .map(|(k, v)| (k.clone(), prop_value_to_json(v)))
                    .collect();
                (platform.clone(), mapped)
            })
            .collect();
        PlatformWidgetNode {
            widget_type: self.kind.clone(),
            id: self.id.clone(),
            props,
            events,
            children: self.children.iter().map(UiNode::to_platform).collect(),
            platform_overrides,
        }
    }
}

// ── Tree ──────────────────────────────────────────────────────────────────────

/// A complete screen plus every named component referenced by it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UiTree {
    pub screen: String,
    pub root: UiNode,
    #[serde(default)]
    pub components: BTreeMap<String, UiNode>,
}

impl UiTree {
    /// Parse a single `.lumex` source string (containing `ui Name` / `pub screen Name`).
    pub fn from_source(source: &str, screen_hint: &str) -> UiTree {
        let mut comps: HashMap<String, LxWidget> = HashMap::new();
        collect_components(source, &mut comps);
        Self::from_lx_components(comps, screen_hint)
    }

    /// Load a project from disk, following `import "..."` declarations.
    pub fn from_project(project_root: &Path, entry: &str) -> UiTree {
        let mut comps: HashMap<String, LxWidget> = HashMap::new();
        let mut visited: HashSet<std::path::PathBuf> = HashSet::new();
        let toml = std::fs::read_to_string(project_root.join("lumex.toml")).unwrap_or_default();
        let ui_entry = toml
            .lines()
            .find_map(|l| l.trim().strip_prefix("ui = ").map(|v| v.trim().trim_matches('"').to_string()))
            .unwrap_or_else(|| entry.to_string());
        load_project_components(project_root, &ui_entry, &mut comps, &mut visited);
        let screen = screen_name_for_entry(project_root, &ui_entry, &comps);
        Self::from_lx_components(comps, &screen)
    }

    /// Build a tree from already-parsed components. Used by renderers that parse
    /// first (e.g. the web generator resolves its entry screen before emitting).
    pub fn from_lx_components(comps: HashMap<String, LxWidget>, screen_hint: &str) -> UiTree {
        let mut names: Vec<&String> = comps.keys().collect();
        names.sort();

        let mut components: BTreeMap<String, UiNode> = BTreeMap::new();
        for name in &names {
            components.insert((*name).clone(), UiNode::from_lx_widget(&comps[*name]));
        }

        let screen = if !screen_hint.is_empty() && components.contains_key(screen_hint) {
            screen_hint.to_string()
        } else {
            names.first().map(|n| (*n).clone()).unwrap_or_default()
        };

        let root = components
            .get(&screen)
            .cloned()
            .unwrap_or_else(|| UiNode::new("Container"));

        UiTree { screen, root, components }
    }

    pub fn widget_count(&self) -> usize {
        self.root.widget_count()
    }

    pub fn max_depth(&self) -> usize {
        self.root.max_depth()
    }

    /// Root tree with every user-component reference replaced by its body.
    /// A reference's own props override the body's root props.
    pub fn expanded_root(&self) -> UiNode {
        let mut stack = Vec::new();
        self.expand_node(&self.root, &mut stack)
    }

    fn expand_node(&self, node: &UiNode, stack: &mut Vec<String>) -> UiNode {
        if node.children.is_empty() && !stack.contains(&node.kind) {
            if let Some(body) = self.components.get(&node.kind) {
                stack.push(node.kind.clone());
                let mut expanded = self.expand_node(body, stack);
                stack.pop();
                expanded.props.extend(node.props.clone());
                expanded.events.extend(node.events.clone());
                if !node.label.is_empty() {
                    expanded.label = node.label.clone();
                }
                return expanded;
            }
        }
        let mut out = node.clone();
        out.children = node.children.iter().map(|c| self.expand_node(c, stack)).collect();
        out
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    pub fn from_json(value: &serde_json::Value) -> Result<UiTree, serde_json::Error> {
        serde_json::from_value(value.clone())
    }

    /// Structural sanity checks a backend can rely on before emitting code.
    pub fn validate(&self) -> Vec<String> {
        let mut issues = Vec::new();
        if self.screen.is_empty() {
            issues.push("tree has no entry screen".to_string());
        }
        let mut ids: HashSet<String> = HashSet::new();
        self.root.walk(&mut |node| {
            if node.kind.trim().is_empty() {
                issues.push(format!("node `{}` has an empty kind", node.id));
            }
            if !node.id.is_empty() && !ids.insert(node.id.clone()) {
                issues.push(format!("duplicate node id `{}`", node.id));
            }
            for (slot, indices) in &node.child_slots {
                for idx in indices {
                    if *idx >= node.children.len() {
                        issues.push(format!(
                            "node `{}` slot `{}` references child {} (only {})",
                            node.id,
                            slot,
                            idx,
                            node.children.len()
                        ));
                    }
                }
            }
        });
        issues
    }
}

// ── Property value parsing / serialisation ────────────────────────────────────

/// True for property keys that carry a handler rather than a value: `onTap`,
/// `onChanged`, or legacy `*Changed`.
fn screen_name_for_entry(project_root: &Path, ui_entry: &str, comps: &HashMap<String, LxWidget>) -> String {
    let src = std::fs::read_to_string(project_root.join(ui_entry)).unwrap_or_default();
    let declared = src.lines().find_map(|l| {
        l.trim().strip_prefix("pub screen ").and_then(|s| s.split_whitespace().next()).map(str::to_string)
    });
    if let Some(name) = declared.filter(|n| comps.contains_key(n)) {
        return name;
    }
    let stem = Path::new(ui_entry).file_stem().and_then(|s| s.to_str()).unwrap_or("screen");
    let normalized = stem.to_lowercase().replace('_', "");
    comps
        .keys()
        .find(|k| k.to_lowercase().replace('_', "") == normalized)
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod string_literal_tests {
    use super::*;

    #[test]
    fn quoted_props_unescape_newlines_and_quotes() {
        assert_eq!(
            parse_prop_value(r#""a\nb \"c\"""#),
            PropValue::Str("a\nb \"c\"".to_string())
        );
    }
}

pub fn is_event_key(key: &str) -> bool {
    if key.ends_with("Changed") || key.ends_with("Handler") {
        return true;
    }
    match key.strip_prefix("on") {
        Some(rest) => rest
            .chars()
            .next()
            .map(|c| c.is_ascii_uppercase())
            .unwrap_or(false),
        None => false,
    }
}

/// Parse a raw source literal into a typed [`PropValue`].
fn unescape_string_literal(inner: &str) -> String {
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

pub fn parse_prop_value(raw: &str) -> PropValue {
    let s = raw.trim();
    if s.is_empty() {
        return PropValue::Null;
    }

    let quoted = (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2);
    if quoted {
        return PropValue::Str(unescape_string_literal(&s[1..s.len() - 1]));
    }

    match s {
        "true" => return PropValue::Bool(true),
        "false" => return PropValue::Bool(false),
        "null" | "nil" | "None" => return PropValue::Null,
        _ => {}
    }

    if let Some(rest) = s.strip_prefix("AppStore.") {
        return PropValue::Binding(rest.trim().to_string());
    }
    if let Some(color) = parse_hex_color(s) {
        return PropValue::Color(color);
    }
    if let Ok(i) = s.parse::<i64>() {
        return PropValue::Int(i);
    }
    if let Ok(f) = s.parse::<f64>() {
        return PropValue::Float(f);
    }

    if s.starts_with('[') && s.ends_with(']') {
        let inner = &s[1..s.len() - 1];
        return PropValue::List(
            split_top_level(inner)
                .iter()
                .map(|part| parse_prop_value(part))
                .collect(),
        );
    }
    if s.starts_with('{') && s.ends_with('}') {
        let inner = &s[1..s.len() - 1];
        let mut map: HashMap<String, PropValue> = HashMap::new();
        for part in split_top_level(inner) {
            if let Some(colon) = part.find(':') {
                let key = part[..colon].trim().trim_matches('"').to_string();
                let value = part[colon + 1..].trim();
                if !key.is_empty() {
                    map.insert(key, parse_prop_value(value));
                }
            }
        }
        return PropValue::Map(map);
    }

    PropValue::Str(s.to_string())
}

/// Render a [`PropValue`] back to the string form the legacy web emitter expects.
pub fn prop_value_to_source(value: &PropValue) -> String {
    match value {
        PropValue::Null => String::new(),
        PropValue::Bool(b) => b.to_string(),
        PropValue::Int(i) => i.to_string(),
        PropValue::Float(f) => {
            if f.fract() == 0.0 {
                format!("{f:.1}")
            } else {
                f.to_string()
            }
        }
        PropValue::Str(s) => s.clone(),
        PropValue::Color(c) => c.to_css(),
        PropValue::EdgeInsets(e) => format!("{} {} {} {}", e.top, e.right, e.bottom, e.left),
        PropValue::Size(w, h) => format!("{w}x{h}"),
        PropValue::Offset(x, y) => format!("{x},{y}"),
        PropValue::Duration(ms) => ms.to_string(),
        PropValue::Curve(_) => String::new(),
        PropValue::TextStyle(_) => String::new(),
        PropValue::List(items) => {
            let parts: Vec<String> = items.iter().map(prop_value_to_source).collect();
            format!("[{}]", parts.join(","))
        }
        PropValue::Map(map) => {
            let mut parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{k}:{}", prop_value_to_source(v)))
                .collect();
            parts.sort();
            format!("{{{}}}", parts.join(","))
        }
        PropValue::Binding(key) => format!("AppStore.{key}"),
        PropValue::Widget(_) => String::new(),
    }
}

pub fn prop_value_to_json(value: &PropValue) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or(serde_json::Value::Null)
}

pub fn prop_value_from_json(value: &serde_json::Value) -> PropValue {
    if let Ok(prop) = serde_json::from_value::<PropValue>(value.clone()) {
        return prop;
    }
    match value {
        serde_json::Value::Null => PropValue::Null,
        serde_json::Value::Bool(b) => PropValue::Bool(*b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                PropValue::Int(i)
            } else {
                PropValue::Float(n.as_f64().unwrap_or(0.0))
            }
        }
        serde_json::Value::String(s) => PropValue::Str(s.clone()),
        other => PropValue::Str(other.to_string()),
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn prop_as_string(props: &BTreeMap<String, PropValue>, key: &str) -> Option<String> {
    match props.get(key) {
        Some(PropValue::Str(s)) if !s.is_empty() => Some(s.clone()),
        Some(PropValue::Binding(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

pub(crate) fn parse_hex_color(s: &str) -> Option<ColorValue> {
    let hex = s.strip_prefix('#')?;
    let digits: Vec<u32> = hex.chars().map(|c| c.to_digit(16)).collect::<Option<Vec<_>>>()?;
    match digits.len() {
        3 => {
            let r = digits[0] * 17;
            let g = digits[1] * 17;
            let b = digits[2] * 17;
            Some(ColorValue { r: r as u8, g: g as u8, b: b as u8, a: 255 })
        }
        6 => {
            let r = digits[0] * 16 + digits[1];
            let g = digits[2] * 16 + digits[3];
            let b = digits[4] * 16 + digits[5];
            Some(ColorValue { r: r as u8, g: g as u8, b: b as u8, a: 255 })
        }
        8 => {
            // AARRGGBB, matching PropValue::from_hex.
            let a = digits[0] * 16 + digits[1];
            let r = digits[2] * 16 + digits[3];
            let g = digits[4] * 16 + digits[5];
            let b = digits[6] * 16 + digits[7];
            Some(ColorValue {
                r: r as u8,
                g: g as u8,
                b: b as u8,
                a: a as u8,
            })
        }
        _ => None,
    }
}

/// Split on top-level commas, ignoring commas nested inside `[]`, `{}`, `()` or quotes.
fn split_top_level(input: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;

    for ch in input.chars() {
        match quote {
            Some(q) => {
                current.push(ch);
                if ch == q {
                    quote = None;
                }
            }
            None => match ch {
                '"' | '\'' => {
                    quote = Some(ch);
                    current.push(ch);
                }
                '[' | '{' | '(' => {
                    depth += 1;
                    current.push(ch);
                }
                ']' | '}' | ')' => {
                    depth -= 1;
                    current.push(ch);
                }
                ',' if depth == 0 => {
                    parts.push(current.trim().to_string());
                    current.clear();
                }
                _ => current.push(ch),
            },
        }
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

/// Material widgets drawn by an existing native renderer: `(native kind, default variant)`.
/// The variant is only a default; a `variant` prop written by the author still wins.
pub fn material_alias(kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        // A plain column whose `textDirection` its descendants inherit (see `apply_themes`).
        "Directionality" => ("Column", "directionality"),
        "ElevatedButton" => ("Button", "default"),
        // Transitions with a fixed value transform their child like `Transform` does.
        "ScaleTransition" | "RotationTransition" | "SlideTransition" => ("Transform", "default"),
        // Columns with behaviour the native renderer adds on top (see `lumex_native`): the chosen
        // child of a cross-fade, pointer and hover callbacks, keyboard shortcuts, scrollbar looks.
        "AnimatedCrossFade" => ("Column", "crossFade"),
        "Listener" => ("Column", "listener"),
        "MouseRegion" => ("Column", "mouseRegion"),
        "Shortcuts" | "CallbackShortcuts" => ("Column", "shortcuts"),
        "Scrollbar" | "CupertinoScrollbar" | "RawScrollbar" => ("Column", "scrollbar"),
        "CupertinoTabScaffold" => ("Scaffold", "default"),
        // Lumex's own input widgets: a search field is a search bar, a rich editor a multi-line field.
        "SearchField" => ("SearchBar", "default"),
        "RichEditor" => ("TextArea", "default"),
        "FilledButton" => ("Button", "filled"),
        "FilledButtonTonal" => ("Button", "tonal"),
        "OutlinedButton" => ("Button", "outlined"),
        "TextButton" => ("Button", "text"),
        "CardFilled" => ("Card", "filled"),
        "CardOutlined" => ("Card", "outlined"),
        "FloatingActionButton" | "FloatingActionButtonSmall" | "FloatingActionButtonLarge" | "FloatingActionButtonExtended" => ("Button", "fab"),
        "ActionChip" => ("Chip", "action"),
        "ChoiceChip" => ("Chip", "choice"),
        "FilterChip" => ("Chip", "filter"),
        "InputChip" => ("Chip", "input"),
        "Dialog" | "SimpleDialog" => ("AlertDialog", "default"),
        "NavigationDrawer" => ("Drawer", "default"),
        // A tooltip's message is not shown natively yet (no hover); its child is laid out as is.
        "Tooltip" => ("Column", "tooltip"),
        // Layout primitives: Padding, SizedBox and Container use the generic padding and size props.
        "Padding" | "SizedBox" | "Container" | "ConstrainedBox" => ("Column", "default"),
        "Center" => ("Center", "default"),
        "Align" => ("Align", "default"),
        // Scrolling, gesture, focus and async wrappers. They lay out their children but do not yet
        // provide their own behaviour (no gesture recogniser, notification, focus traversal, animation).
        "SingleChildScrollView" | "CustomScrollView" | "NestedScrollView" => ("ListView", "default"),
        "SliverList" | "SliverFixedExtentList" | "SliverPrototypeExtentList" | "SliverToBoxAdapter" | "SliverPadding" => ("Column", "default"),
        "SliverPersistentHeader" | "SliverFillRemaining" | "SliverFillViewport" => ("Column", "default"),
        "NotificationListener" => ("Column", "default"),
        "GestureDetector" => ("GestureDetector", "default"),
        "IgnorePointer" => ("IgnorePointer", "default"),
        "AbsorbPointer" => ("AbsorbPointer", "default"),
        "Focus" | "FocusTraversalGroup" | "FocusTraversalOrder" => ("Column", "default"),
        "Semantics" | "MergeSemantics" | "ExcludeSemantics" | "RepaintBoundary" => ("Column", "default"),
        "FutureBuilder" | "StreamBuilder" | "ValueListenableBuilder" | "ListenableBuilder" | "AnimatedBuilder" => ("Column", "default"),
        "Overlay" | "OverlayPortal" => ("Column", "default"),
        // Animated widgets show their end state at once; no tween runs yet.
        "AnimatedPadding" | "AnimatedPositioned" => ("Column", "default"),
        "AnimatedOpacity" => ("AnimatedOpacity", "default"),
        "AnimatedContainer" => ("AnimatedContainer", "default"),
        "AnimatedSize" => ("AnimatedSize", "default"),
        "AnimatedSwitcher" => ("AnimatedSwitcher", "default"),
        "TweenAnimationBuilder" => ("TweenAnimationBuilder", "default"),
        "Hero" => ("Hero", "default"),
        "AnimatedAlign" => ("AnimatedAlign", "default"),
        "Dismissible" => ("Dismissible", "default"),
        "Visibility" => ("Visibility", "default"),
        "Expanded" => ("Expanded", "default"),
        "IndexedStack" => ("IndexedStack", "default"),
        "Transform" => ("Transform", "default"),
        "FittedBox" => ("FittedBox", "default"),
        "RotatedBox" => ("RotatedBox", "default"),
        "GridView" => ("GridView", "default"),
        // A vertical Divider is as wide as its thickness and fills the cross axis, so inside a Row it is a vertical rule.
        "VerticalDivider" => ("Divider", "vertical"),
        // Approximations: each maps onto the closest native widget, with the props that widget reads.
        "BottomNavigationBar" => ("NavigationBar", "default"),
        "BottomAppBar" => ("Row", "bottomAppBar"),
        "SliverAppBar" => ("AppBar", "default"),
        "FlexibleSpaceBar" => ("Column", "default"),
        "MaterialBanner" => ("Card", "default"),
        "RefreshIndicator" | "RefreshIndicatorAdaptive" => ("Column", "refresh"),
        "InkWell" | "InkResponse" | "Ink" => ("GestureDetector", "default"),
        "Material" => ("Column", "default"),
        "DropdownButtonFormField" => ("DropdownButton", "default"),
        "PopupMenuButton" | "CupertinoContextMenu" => ("MenuAnchor", "default"),
        "PopupMenuItem" | "DropdownMenuItem" | "MenuItemButton" | "SubmenuButton" | "CheckboxMenuButton" | "CupertinoMenuItem" => ("ListTile", "default"),
        "MenuBar" => ("Row", "default"),
        "TabBarView" | "CarouselView" => ("PageView", "default"),
        "TabPageSelector" => ("Row", "default"),
        "GridTile" | "DrawerHeader" | "UserAccountsDrawerHeader" | "ExpansionPanelList" => ("Column", "default"),
        "Baseline" => ("Column", "baseline"),
        "CupertinoPicker" => ("Column", "picker"),
        "FlutterLogo" => ("Icon", "default"),
        "SelectableText" => ("Text", "default"),
        "SelectionArea" => ("Column", "default"),
        "ReorderableListView" => ("ListView", "default"),
        "PaginatedDataTable" => ("DataTable", "default"),
        // Actions are buttons.
        "CupertinoActionSheetAction" | "CupertinoContextMenuAction" | "CupertinoDialogAction" | "SnackBarAction" => ("Button", "text"),
        // Scopes, controllers and transitions with no input of their own show their children in a Column.
        "FocusScope" | "PopScope" | "WillPopScope" | "MetaData" | "PhysicalShape" | "DefaultTabController" | "DrawerController" | "HeroControllerScope" | "Localizations" | "PrimaryScrollController" | "RestorationScope" | "RootRestorationScope" | "UnmanagedRestorationScope" | "SelectionRegistrarScope" | "SharedAppData" | "FlexibleSpaceBarSettings" | "MenuAcceleratorCallbackBinding" | "DefaultSelectionStyle" => ("Column", "default"),
        "MatrixTransition" | "PositionedTransition" | "RelativePositionedTransition" | "DefaultTextStyleTransition" | "CupertinoPageTransition" | "CupertinoFullscreenDialogTransition" | "CupertinoSheetTransition" | "SliverFadeTransition" | "DecoratedBoxTransition" => ("Column", "default"),
        // Transitions drive their child from an animated value; here that value is the matching native animated widget.
        "FadeTransition" => ("AnimatedOpacity", "default"),
        "SizeTransition" => ("AnimatedSize", "default"),
        "AlignTransition" => ("AnimatedAlign", "default"),
        // Pass-through wrappers: their children show in a Column, with no behaviour of their own.
        "Preview" | "MaterialUiCompatibilityBridge" | "FlViewRenderer" | "ActionListener" | "AdaptiveTextSelectionToolbar" | "AndroidViewSurface" | "AnimatedModalBarrier" | "AnimatedPhysicalModel" | "AnimatedPositionedDirectional" | "AnimatedRotation" | "AnimatedScale" | "AnimatedSlide" | "AnnotatedRegion" | "AppKitView" | "AutofillGroup" | "AutomaticKeepAlive" | "BackButtonListener" | "BlockSemantics" | "CompositedTransformFollower" | "CompositedTransformTarget" | "ConstraintsTransformBox" | "CupertinoAdaptiveTextSelectionToolbar" | "CupertinoDesktopTextSelectionToolbar" | "CupertinoDesktopTextSelectionToolbarButton" | "CupertinoListTileChevron" | "CupertinoMagnifier" | "CupertinoNavigationBarBackButton" | "CupertinoPickerDefaultSelectionOverlay" | "CupertinoSpellCheckSuggestionsToolbar" | "CupertinoTextMagnifier" | "CupertinoTextSelectionToolbar" | "CupertinoTextSelectionToolbarButton" | "CupertinoUserInterfaceLevel" | "DecoratedSliver" | "DefaultAssetBundle" | "DefaultTextEditingShortcuts" | "DefaultTextHeightBehavior" | "DesktopTextSelectionToolbar" | "DesktopTextSelectionToolbarButton" | "DisplayFeatureSubScreen" | "DraggableScrollableActuator" | "DraggableScrollableSheet" | "DualTransitionBuilder" | "ExcludeFocus" | "ExcludeFocusTraversal" | "FocusableActionDetector" | "GlowingOverscrollIndicator" | "GridPaper" | "GridTileBar" | "HeroMode" | "IgnoreBaseline" | "IndexedSemantics" | "InputDecorator" | "KeepAlive" | "KeyboardListener" | "LayoutId" | "LicensePage" | "LookupBoundary" | "Magnifier" | "MergeableMaterial" | "ModalBarrier" | "NavigatorPopHandler" | "PageStorage" | "PerformanceOverlay" | "PhysicalModel" | "PlatformMenuBar" | "PlatformSelectableRegionContextMenu" | "PlatformViewLink" | "PlatformViewSurface" | "RawGestureDetector" | "RawKeyboardListener" | "RawMagnifier" | "RenderObjectToWidgetAdapter" | "ReorderableDelayedDragStartListener" | "ReorderableDragStartListener" | "RootWidget" | "Router" | "ScrollConfiguration" | "ScrollNotificationObserver" | "SemanticsDebugger" | "ShortcutRegistrar" | "SizeChangedLayoutNotifier" | "SliverAnimatedOpacity" | "SliverConstrainedCrossAxis" | "SliverCrossAxisExpanded" | "SliverLayoutBuilder" | "SliverOverlapAbsorber" | "SliverOverlapInjector" | "SnapshotWidget" | "SpellCheckSuggestionsToolbar" | "StretchingOverscrollIndicator" | "TableCell" | "TableRowInkWell" | "TapRegion" | "TapRegionSurface" | "TextFieldTapRegion" | "TextMagnifier" | "TextSelectionGestureDetector" | "TextSelectionToolbar" | "TextSelectionToolbarTextButton" | "TickerMode" | "TooltipVisibility" | "TwoDimensionalScrollable" | "UndoHistory" | "View" | "ViewAnchor" | "ViewCollection" | "WidgetInspector" | "WidgetToRenderBoxAdapter" | "WidgetsApp" | "TreeSliver" | "ClipRSuperellipse" | "Expansible" | "RadioGroup" | "DeviceOrientationBuilder" | "RepeatingAnimationBuilder" | "CupertinoFocusHalo" | "SensitiveContent" => ("Column", "default"),
        "AnimatedFractionallySizedBox" => ("FractionallySizedBox", "default"),
        "ErrorWidget" | "MenuAcceleratorLabel" => ("Text", "default"),
        "FractionalTranslation" => ("Transform", "default"),
        "ListWheelViewport" | "NestedScrollViewViewport" | "Scrollable" => ("ListView", "default"),
        "RawAutocomplete" => ("Autocomplete", "default"),
        "RefreshProgressIndicator" => ("CircularProgressIndicator", "default"),
        "SimpleDialogOption" => ("ListTile", "default"),
        "RawMenuAnchor" => ("MenuAnchor", "default"),
        "DropdownMenuFormField" => ("DropdownButton", "default"),
        // More approximations: framework plumbing with no visual of its own maps to a plain Column.
        "Flex" => ("Column", "default"),
        "UnconstrainedBox" | "IntrinsicWidth" | "IntrinsicHeight" | "Flow" | "CustomSingleChildLayout" | "CustomMultiChildLayout" | "LayoutBuilder" | "OrientationBuilder" => ("Column", "default"),
        "SliverSafeArea" | "MediaQuery" | "Form" | "MaterialApp" | "Navigator" | "DecoratedBox" | "ColoredBox" | "Builder" | "StatefulBuilder" | "KeyedSubtree" | "Title" | "Placeholder" => ("Column", "default"),
        "ClipRect" | "ClipRRect" | "ClipOval" | "ClipPath" | "ImageFilter" | "CustomPaint" => ("Column", "default"),
        // Paint effects: laid out as a Column, the renderer filters what the subtree paints.
        "ColorFiltered" => ("Column", "colorFilter"),
        "ImageFiltered" => ("Column", "imageFilter"),
        "BackdropFilter" => ("Column", "backdropFilter"),
        "ShaderMask" => ("Column", "shaderMask"),
        "CupertinoSliverRefreshControl" | "ListBody" | "OverflowBar" | "ButtonBar" | "Viewport" | "ShrinkWrappingViewport" => ("Column", "default"),
        "InteractiveViewer" => ("Column", "viewer"),
        "SelectableRegion" | "SelectionContainer" | "PreferredSize" | "SliverMainAxisGroup" | "SliverCrossAxisGroup" | "SliverOpacity" | "SliverOffstage" | "SliverVisibility" | "SliverIgnorePointer" => ("Column", "default"),
        "ListWheelScrollView" | "ReorderableListViewBuilder" | "ReorderableList" | "AnimatedList" | "SliverAnimatedList" | "SliverVariedExtentList" | "SliverReorderableList" => ("ListView", "default"),
        "SliverGrid" | "AnimatedGrid" | "SliverAnimatedGrid" => ("GridView", "default"),
        "PositionedDirectional" => ("Positioned", "default"),
        "IconButtonFilled" | "IconButtonFilledTonal" | "IconButtonOutlined" => ("IconButton", "default"),
        "FormField" => ("TextFormField", "default"),
        "SearchAnchor" => ("SearchBar", "default"),
        "BadgeCount" => ("Badge", "default"),
        "DialogFullscreen" | "AlertDialogAdaptive" | "AboutDialog" => ("AlertDialog", "default"),
        "CircularProgressIndicatorAdaptive" => ("CircularProgressIndicator", "default"),
        "Dropdown" | "DropdownButtonHideUnderline" => ("DropdownButton", "default"),
        "AboutListTile" | "NavigationDestination" | "NavigationDrawerDestination" | "CheckedPopupMenuItem" => ("ListTile", "default"),
        "AnimatedIcon" | "ImageIcon" | "ExpandIcon" | "CloseButtonIcon" | "BackButtonIcon" | "DrawerButtonIcon" | "EndDrawerButtonIcon" => ("Icon", "default"),
        "FadeInImage" | "RawImage" => ("Image", "default"),
        "RichText" => ("Text", "default"),
        "EditableText" => ("TextField", "default"),
        "CloseButton" | "BackButton" | "DrawerButton" | "EndDrawerButton" => ("IconButton", "default"),
        "MaterialButton" | "RawMaterialButton" => ("Button", "default"),
        "RawChip" => ("Chip", "default"),
        "CalendarDatePicker" | "YearPicker" | "DatePickerDialog" | "DateRangePickerDialog" | "InputDatePickerFormField" => ("DatePicker", "default"),
        "TimePickerDialog" => ("TimePicker", "default"),
        "RadioMenuButton" => ("Radio", "default"),
        "PopupMenuDivider" => ("Divider", "default"),
        "Tab" => ("Button", "default"),
        "NavigationToolbar" => ("AppBar", "default"),
        "NavigationIndicator" | "ScaffoldMessenger" | "TabPageSelectorIndicator" | "AutocompleteHighlightedOption" | "Banner" | "CheckedModeBanner" | "Texture" | "HtmlElementView" | "UiKitView" | "AndroidView" => ("Column", "default"),
        // SafeArea keeps its own kind: the native renderer pads it by the window insets still
        // uncovered where it is laid out.
        "SafeArea" => ("SafeArea", "default"),
        // Size limits and sizes come from the generic maxWidth/maxHeight/width/height props.
        "LimitedBox" | "OverflowBox" | "SizedOverflowBox" => ("Column", "default"),
        "FractionallySizedBox" => ("FractionallySizedBox", "default"),
        "Flexible" => ("Flexible", "default"),
        "Offstage" => ("Offstage", "default"),
        "Positioned" => ("Positioned", "default"),
        "AspectRatio" => ("AspectRatio", "default"),
        "Opacity" => ("AnimatedOpacity", "default"),
        "Draggable" => ("Draggable", "default"),
        "LongPressDraggable" => ("LongPressDraggable", "default"),
        "DragTarget" => ("DragTarget", "default"),
        // Cupertino widgets: drawn by the matching native renderer, in its Material styling for now.
        "CupertinoApp" | "CupertinoTabView" => ("Column", "default"),
        "CupertinoListSection" | "CupertinoListSectionInsetGrouped" | "CupertinoFormSection" => ("Column", "default"),
        "CupertinoPageScaffold" => ("Scaffold", "default"),
        "CupertinoNavigationBar" | "CupertinoSliverNavigationBar" => ("AppBar", "default"),
        "CupertinoTabBar" => ("NavigationBar", "default"),
        "CupertinoButton" => ("Button", "text"),
        "CupertinoButtonFilled" => ("Button", "filled"),
        "CupertinoTextField" | "CupertinoTextFormFieldRow" => ("TextFormField", "default"),
        "CupertinoSearchTextField" => ("SearchBar", "default"),
        "CupertinoSwitch" => ("Switch", "default"),
        "CupertinoSlider" => ("Slider", "default"),
        "CupertinoCheckbox" => ("Checkbox", "default"),
        "CupertinoRadio" => ("Radio", "default"),
        "CupertinoSegmentedControl" | "CupertinoSlidingSegmentedControl" => ("SegmentedButton", "default"),
        "CupertinoAlertDialog" => ("AlertDialog", "default"),
        "CupertinoActionSheet" => ("BottomSheet", "default"),
        "CupertinoDatePicker" => ("DatePicker", "default"),
        "CupertinoTimerPicker" => ("TimePicker", "default"),
        "CupertinoListTile" | "CupertinoListTileNotched" => ("ListTile", "default"),
        "CupertinoFormRow" => ("Row", "default"),
        "CupertinoActivityIndicator" => ("CircularProgressIndicator", "default"),
        "CupertinoLinearActivityIndicator" => ("LinearProgressIndicator", "default"),
        "CupertinoExpansionTile" => ("ExpansionTile", "default"),
        "CupertinoPopupSurface" => ("Card", "default"),
        "CupertinoMenuAnchor" => ("MenuAnchor", "default"),
        _ => return None,
    })
}

/// The trailing control of a list tile that carries one: `(tile kind, control kind)`.
/// A Cupertino list section: its `header` above and `footer` below a rounded group of its rows,
/// with hairline dividers between rows. The inset-grouped style is inset from the sides.
fn list_section(written: &str, id: &str, props: &mut BTreeMap<String, PropValue>, rows: Vec<UiNode>) -> Vec<UiNode> {
    let inset = written.ends_with("InsetGrouped");
    let caption = |text: String, at: &str| {
        UiNode::new("Text")
            .with_id(format!("{id}~{at}"))
            .with_label(text)
            .prop("style", PropValue::Str("bodySmall".into()))
            .prop("padding", PropValue::Str(if inset { "0 20 0 20".into() } else { "0 16 0 16".into() }))
    };
    let text_of = |props: &BTreeMap<String, PropValue>, key: &str| match props.get(key) {
        Some(PropValue::Str(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    };
    let (header, footer) = (text_of(props, "header"), text_of(props, "footer"));
    let mut group = UiNode::new("Column").with_id(format!("{id}~group")).prop("gap", PropValue::Int(0));
    let fill = props.remove("backgroundColor").or_else(|| props.remove("background"));
    // Default fill: the native palette's raised surface (`palette::SURFACE_HIGH`).
    group = group.prop("background", fill.unwrap_or(PropValue::Color(ColorValue { r: 46, g: 48, b: 58, a: 255 })));
    if inset {
        group = group.prop("borderRadius", PropValue::Int(10)).prop("margin", PropValue::Str("0 16 0 16".into())).prop("overflow", PropValue::Str("hidden".into()));
    }
    // Separators start `dividerMargin` (16) plus `additionalDividerMargin` in from the leading
    // edge, in `separatorColor` when set.
    let num = |props: &BTreeMap<String, PropValue>, key: &str| match props.get(key) {
        Some(PropValue::Int(v)) => Some(*v as f64),
        Some(PropValue::Float(v)) => Some(*v),
        _ => None,
    };
    let indent = num(props, "dividerMargin").unwrap_or(16.0) + num(props, "additionalDividerMargin").unwrap_or(0.0);
    let separator = props.remove("separatorColor");
    if let Some(top) = num(props, "topMargin") {
        props.entry("padding".to_string()).or_insert(PropValue::Str(format!("{top} 0 0 0")));
    }
    let count = rows.len();
    for (i, row) in rows.into_iter().enumerate() {
        group = group.child(row);
        if i + 1 < count {
            let mut divider = UiNode::new("Divider").with_id(format!("{id}~divider{i}")).prop("indent", PropValue::Float(indent));
            if let Some(color) = &separator {
                divider = divider.prop("color", color.clone());
            }
            group = group.child(divider);
        }
    }
    let mut out = Vec::new();
    out.extend(header.map(|h| caption(h, "header")));
    out.push(group);
    out.extend(footer.map(|f| caption(f, "footer")));
    props.entry("gap".to_string()).or_insert(PropValue::Int(6));
    out
}

fn list_tile_control(kind: &str) -> Option<&'static str> {
    match kind {
        "CheckboxListTile" => Some("Checkbox"),
        "SwitchListTile" | "SwitchTile" => Some("Switch"),
        "RadioListTile" => Some("Radio"),
        _ => None,
    }
}

/// A `CheckboxListTile`, `SwitchListTile` or `RadioListTile` as a row: the title and subtitle in a
/// column, with the control at the trailing edge. The control takes the tile's `value`, `groupValue`,
/// `disabled` and `onChanged`, so its own state and events are the tile's.
fn list_tile_row(
    w: &LxWidget,
    props: BTreeMap<String, PropValue>,
    events: BTreeMap<String, EventBinding>,
    id: String,
    control: &str,
) -> UiNode {
    let title = prop_as_string(&props, "title").unwrap_or_else(|| w.label.clone());
    let mut texts = UiNode::new("Column").child(UiNode::new("Text").with_label(title));
    if let Some(sub) = prop_as_string(&props, "subtitle") {
        texts = texts.child(UiNode::new("Text").with_label(sub));
    }
    let mut trailing = UiNode::new(control);
    for key in ["value", "groupValue", "disabled"] {
        if let Some(v) = props.get(key) {
            trailing = trailing.prop(key, v.clone());
        }
    }
    if let Some(binding) = events.get("onChanged") {
        trailing = trailing.event("onChanged", binding.handler.clone());
    }
    let mut row = UiNode::new("Row").with_id(id);
    if let Some(width) = props.get("width") {
        row = row.prop("width", width.clone());
    }
    row.child(texts).child(trailing)
}

#[cfg(test)]
mod material_alias_tests {
    use super::material_alias;

    #[test]
    fn material_buttons_and_cards_map_onto_their_native_kinds() {
        assert_eq!(material_alias("FilledButtonTonal"), Some(("Button", "tonal")));
        assert_eq!(material_alias("OutlinedButton"), Some(("Button", "outlined")));
        assert_eq!(material_alias("CardOutlined"), Some(("Card", "outlined")));
        assert_eq!(material_alias("FloatingActionButtonExtended"), Some(("Button", "fab")));
        assert_eq!(material_alias("ChoiceChip"), Some(("Chip", "choice")));
        assert_eq!(material_alias("SimpleDialog"), Some(("AlertDialog", "default")));
        assert_eq!(material_alias("NavigationDrawer"), Some(("Drawer", "default")));
        assert_eq!(material_alias("LimitedBox"), Some(("Column", "default")));
        assert_eq!(material_alias("Text"), None);
    }
}

#[cfg(test)]
mod list_tile_composition_tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn checkbox_list_tile_is_a_row_with_the_checkbox_trailing() {
        let tile = LxWidget {
            kind: "CheckboxListTile".into(),
            label: "Email".into(),
            props: HashMap::from([("onChanged".to_string(), "toggleEmail".to_string())]),
            children: vec![],
        };
        let node = UiNode::from_lx_widget(&tile);
        assert_eq!(node.kind, "Row");
        assert_eq!(node.children.len(), 2);
        assert_eq!(node.children[0].kind, "Column");
        assert_eq!(node.children[1].kind, "Checkbox");
        assert!(node.children[1].events.contains_key("onChanged"));
    }

    #[test]
    fn tooltip_keeps_its_child_as_a_plain_column() {
        let tooltip = LxWidget { kind: "Tooltip".into(), label: String::new(), props: HashMap::new(), children: vec![] };
        assert_eq!(UiNode::from_lx_widget(&tooltip).kind, "Column");
    }

    #[test]
    fn tooltip_message_becomes_the_hover_title() {
        let tooltip = LxWidget {
            kind: "Tooltip".into(),
            label: String::new(),
            props: HashMap::from([("message".to_string(), "\"Save the file\"".to_string())]),
            children: vec![],
        };
        let node = UiNode::from_lx_widget(&tooltip);
        assert_eq!(node.props.get("title"), Some(&PropValue::Str("Save the file".into())));
    }

    #[test]
    fn safe_area_reaches_the_renderer_as_itself() {
        let safe = LxWidget { kind: "SafeArea".into(), label: String::new(), props: HashMap::new(), children: vec![] };
        assert_eq!(UiNode::from_lx_widget(&safe).kind, "SafeArea");
    }
}

#[cfg(test)]
mod approximation_alias_tests {
    use super::*;

    #[test]
    fn approximated_widgets_map_to_their_closest_native_kind() {
        assert_eq!(material_alias("TabBarView").map(|a| a.0), Some("PageView"));
        assert_eq!(material_alias("PopupMenuButton").map(|a| a.0), Some("MenuAnchor"));
        assert_eq!(material_alias("ReorderableListView").map(|a| a.0), Some("ListView"));
        assert_eq!(material_alias("PopupMenuItem").map(|a| a.0), Some("ListTile"));
        assert_eq!(material_alias("InkWell").map(|a| a.0), Some("GestureDetector"));
        assert_eq!(material_alias("PaginatedDataTable").map(|a| a.0), Some("DataTable"));
    }
}

#[cfg(test)]
mod flutter_lowering_tests {
    use super::*;

    fn widget(kind: &str, label: &str, props: &[(&str, &str)], children: Vec<LxWidget>) -> LxWidget {
        LxWidget { kind: kind.into(), label: label.into(), props: props.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), children }
    }

    #[test]
    fn a_buttons_text_child_and_an_app_bars_title_become_their_labels() {
        let button = UiNode::from_lx_widget(&widget("ElevatedButton", "", &[], vec![widget("Text", "Save", &[("slot", "child")], vec![])]));
        assert_eq!(button.kind, "Button");
        assert_eq!(button.label, "Save");
        assert!(button.children.is_empty());
        let bar = UiNode::from_lx_widget(&widget("AppBar", "", &[("title", "Text('Home')")], vec![]));
        assert_eq!(bar.label, "Home");
        let chip = UiNode::from_lx_widget(&widget("ActionChip", "", &[("label", "Filter")], vec![]));
        assert_eq!(chip.label, "Filter");
        let tile = UiNode::from_lx_widget(&widget("CupertinoListTile", "", &[("title", "Text('Wi-Fi')")], vec![widget("Text", "Connected", &[], vec![])]));
        assert_eq!(tile.label, "Wi-Fi");
        assert_eq!(tile.props.get("subtitle"), Some(&PropValue::Str("Connected".into())));
        assert!(tile.children.is_empty());
        let icon = UiNode::from_lx_widget(&widget("Icon", "Icons.star_outline", &[], vec![]));
        assert_eq!((icon.label.as_str(), icon.props.get("icon")), ("", Some(&PropValue::Str("star_outline".into()))));
    }

    #[test]
    fn named_constructors_and_decorated_text_fields_resolve() {
        let tonal = UiNode::from_lx_widget(&widget("FilledButton.tonal", "Go", &[], vec![]));
        assert_eq!((tonal.kind.as_str(), tonal.props.get("variant")), ("Button", Some(&PropValue::Str("tonal".into()))));
        let field = UiNode::from_lx_widget(&widget("TextField", "", &[("decoration", "InputDecoration(labelText: 'Name')")], vec![]));
        assert_eq!(field.kind, "TextFormField");
        assert_eq!(field.props.get("labelText"), Some(&PropValue::Str("Name".into())));
        let plain = UiNode::from_lx_widget(&widget("TextField", "", &[("hintText", "Search")], vec![]));
        assert_eq!(plain.kind, "TextField");
    }

    #[test]
    fn item_extent_sizes_every_list_item() {
        let list = UiNode::from_lx_widget(&widget("ListView", "", &[("itemExtent", "48")], vec![widget("Text", "a", &[], vec![]), widget("Text", "b", &[("height", "20")], vec![])]));
        assert_eq!(list.children[0].props.get("height"), Some(&PropValue::Int(48)));
        assert_eq!(list.children[1].props.get("height"), Some(&PropValue::Int(20)));
    }

    #[test]
    fn enabled_false_disables() {
        let b = UiNode::from_lx_widget(&widget("TextButton", "Go", &[("enabled", "false")], vec![]));
        assert_eq!(b.props.get("disabled"), Some(&PropValue::Bool(true)));
    }
}

#[cfg(test)]
mod flutter_widget_lowering_tests {
    use super::*;

    fn widget(kind: &str, label: &str, props: &[(&str, &str)], children: Vec<LxWidget>) -> LxWidget {
        LxWidget { kind: kind.into(), label: label.into(), props: props.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), children }
    }

    #[test]
    fn tooltip_box_and_text_props_style_the_bubble_not_the_child() {
        let t = UiNode::from_lx_widget(&widget(
            "Tooltip",
            "",
            &[("message", "'Save'"), ("padding", "EdgeInsets.all(8)"), ("height", "32"), ("decoration", "BoxDecoration(color: Colors.black, borderRadius: BorderRadius.circular(6))"), ("textStyle", "TextStyle(fontSize: 12, color: Colors.white)")],
            vec![widget("Icon", "save", &[], vec![])],
        ));
        assert_eq!(t.props.get("variant"), Some(&PropValue::Str("tooltip".into())));
        for moved in ["padding", "height", "background", "borderRadius", "fontSize", "color"] {
            assert!(!t.props.contains_key(moved), "{moved} stays off the layout box");
        }
        for kept in ["tooltipPadding", "tooltipHeight", "tooltipBackground", "tooltipBorderRadius", "tooltipFontSize", "tooltipColor"] {
            assert!(t.props.contains_key(kept), "{kept}");
        }
    }

    #[test]
    fn bottom_app_bar_takes_material_3_defaults_and_its_color() {
        let bar = UiNode::from_lx_widget(&widget("BottomAppBar", "", &[("color", "Colors.indigo")], vec![]));
        assert_eq!((bar.kind.as_str(), bar.props.get("height")), ("Row", Some(&PropValue::Int(80))));
        assert!(matches!(bar.props.get("background"), Some(PropValue::Color(c)) if (c.r, c.g, c.b) != (46, 48, 58)));
    }

    #[test]
    fn list_section_separators_take_their_margin_and_colour() {
        let section = UiNode::from_lx_widget(&widget(
            "CupertinoListSection",
            "",
            &[("dividerMargin", "20"), ("additionalDividerMargin", "10"), ("separatorColor", "Colors.red")],
            vec![widget("CupertinoListTile", "", &[("title", "Text('a')")], vec![]), widget("CupertinoListTile", "", &[("title", "Text('b')")], vec![])],
        ));
        fn find<'a>(n: &'a UiNode, kind: &str) -> Option<&'a UiNode> {
            if n.kind == kind {
                return Some(n);
            }
            n.children.iter().find_map(|c| find(c, kind))
        }
        let divider = find(&section, "Divider").expect("divider");
        assert_eq!(divider.props.get("indent"), Some(&PropValue::Float(30.0)));
        assert!(matches!(divider.props.get("color"), Some(PropValue::Color(_))));
    }

    #[test]
    fn fab_constructors_and_mini_set_the_fab_size() {
        let size = |kind: &str, props: &[(&str, &str)]| UiNode::from_lx_widget(&widget(kind, "", props, vec![])).props.get("fabSize").cloned();
        assert_eq!(size("FloatingActionButton.small", &[]), Some(PropValue::Str("small".into())));
        assert_eq!(size("FloatingActionButton.large", &[]), Some(PropValue::Str("large".into())));
        assert_eq!(size("FloatingActionButton", &[("mini", "true")]), Some(PropValue::Str("small".into())));
        let ext = UiNode::from_lx_widget(&widget("FloatingActionButton.extended", "", &[("label", "Text('New')"), ("isExtended", "false")], vec![]));
        assert_eq!((ext.label.as_str(), ext.props.get("fabSize")), ("", Some(&PropValue::Str("regular".into()))));
    }

    #[test]
    fn inline_widget_values_become_slotted_children() {
        let node = UiNode::from_lx_widget(&widget(
            "Scaffold",
            "",
            &[("appBar", "AppBar(title: Text('Home'))"), ("body", "Center(child: Column(children: [Text('a'), Text('b')]))"), ("floatingActionButton", "FloatingActionButton(onPressed: add, child: Icon(Icons.add))")],
            vec![],
        ));
        let slot = |n: &UiNode| n.props.get("slot").cloned();
        let bar = node.children.iter().find(|c| slot(c) == Some(PropValue::Str("appBar".into()))).expect("app bar");
        assert_eq!((bar.kind.as_str(), bar.label.as_str()), ("AppBar", "Home"));
        let body = node.children.iter().find(|c| slot(c) == Some(PropValue::Str("body".into()))).expect("body");
        assert_eq!(body.children[0].children.len(), 2, "Center > Column > two texts");
        let fab = node.children.iter().find(|c| slot(c) == Some(PropValue::Str("floatingActionButton".into()))).expect("fab");
        assert_eq!(fab.props.get("icon"), Some(&PropValue::Str("add".into())));
        assert!(fab.children.is_empty());
        assert!(fab.events.contains_key("onPressed"));
    }

    #[test]
    fn paint_effects_lower_to_variants_with_flat_props() {
        let cf = UiNode::from_lx_widget(&widget("ColorFiltered", "", &[("colorFilter", "ColorFilter.mode(Colors.grey, BlendMode.saturation)")], vec![]));
        assert_eq!((cf.kind.as_str(), cf.props.get("variant")), ("Column", Some(&PropValue::Str("colorFilter".into()))));
        assert_eq!(cf.props.get("filterMode"), Some(&PropValue::Str("saturation".into())));
        assert!(matches!(cf.props.get("filterColor"), Some(PropValue::Color(_))));
        let matrix = ["0.2126, 0.7152, 0.0722, 0, 0"; 3].join(", ") + ", 0, 0, 0, 1, 0";
        let gm = UiNode::from_lx_widget(&widget("ColorFiltered", "", &[("colorFilter", &format!("ColorFilter.matrix(<double>[{matrix}])"))], vec![]));
        assert!(matches!(gm.props.get("colorMatrix"), Some(PropValue::List(l)) if l.len() == 20));
        let blur = UiNode::from_lx_widget(&widget("BackdropFilter", "", &[("filter", "ImageFilter.blur(sigmaX: 6, sigmaY: 3)")], vec![]));
        assert_eq!((blur.props.get("variant"), blur.props.get("blurX"), blur.props.get("blurY")), (Some(&PropValue::Str("backdropFilter".into())), Some(&PropValue::Float(6.0)), Some(&PropValue::Float(3.0))));
        let mask = UiNode::from_lx_widget(&widget("ShaderMask", "", &[("shaderCallback", "(bounds) => LinearGradient(colors: [Colors.white, Colors.transparent], begin: Alignment.topCenter, end: Alignment.bottomCenter).createShader(bounds)"), ("blendMode", "BlendMode.dstIn")], vec![]));
        assert!(matches!(mask.props.get("maskGradient"), Some(PropValue::List(l)) if l.len() == 2));
        assert_eq!(mask.props.get("maskBegin"), Some(&PropValue::Str("topCenter".into())));
        assert_eq!(mask.props.get("blendMode"), Some(&PropValue::Str("dstIn".into())));
    }

    #[test]
    fn a_container_transform_wraps_the_box_in_a_transform_that_keeps_its_margin() {
        let node = UiNode::from_lx_widget(&widget("Container", "", &[("transform", "Matrix4.rotationZ(0.1)"), ("margin", "8"), ("color", "Colors.red")], vec![]));
        assert_eq!(node.kind, "Transform");
        assert_eq!(node.props.get("angle"), Some(&PropValue::Float(0.1)));
        assert_eq!(node.props.get("alignment"), Some(&PropValue::Str("topLeft".into())));
        assert!(node.props.contains_key("margin"));
        let inner = &node.children[0];
        assert_eq!(inner.kind, "Column");
        assert!(inner.props.contains_key("background") && !inner.props.contains_key("margin"));
    }

    #[test]
    fn transforms_and_transitions_lower_to_transform_props() {
        let t = UiNode::from_lx_widget(&widget("Transform.translate", "", &[("offset", "Offset(4, -2)")], vec![]));
        assert_eq!((t.kind.as_str(), t.props.get("translateX"), t.props.get("translateY")), ("Transform", Some(&PropValue::Float(4.0)), Some(&PropValue::Float(-2.0))));
        let m = UiNode::from_lx_widget(&widget("Transform", "", &[("transform", "Matrix4.identity()..translate(5.0, 6.0)..scale(2.0)")], vec![]));
        assert_eq!(m.props.get("translateX"), Some(&PropValue::Float(5.0)));
        assert_eq!(m.props.get("scaleY"), Some(&PropValue::Float(2.0)));
        let r = UiNode::from_lx_widget(&widget("RotationTransition", "", &[("turns", "AlwaysStoppedAnimation(0.5)")], vec![]));
        assert_eq!((r.kind.as_str(), r.props.get("turns")), ("Transform", Some(&PropValue::Float(0.5))));
        let slide = UiNode::from_lx_widget(&widget("SlideTransition", "", &[("position", "AlwaysStoppedAnimation(Offset(1, 0))")], vec![]));
        assert_eq!(slide.props.get("translateFractionX"), Some(&PropValue::Float(1.0)));
    }

    #[test]
    fn cupertino_scaffold_slots_take_the_material_names() {
        let tabs = UiNode::from_lx_widget(&widget("CupertinoTabScaffold", "", &[], vec![widget("CupertinoTabBar", "", &[("slot", "tabBar")], vec![])]));
        assert_eq!(tabs.kind, "Scaffold");
        assert_eq!(tabs.children[0].props.get("slot"), Some(&PropValue::Str("bottomNavigationBar".into())));
        let page = UiNode::from_lx_widget(&widget("CupertinoPageScaffold", "", &[], vec![widget("CupertinoNavigationBar", "", &[("slot", "navigationBar")], vec![]), widget("Column", "", &[("slot", "child")], vec![])]));
        assert_eq!(page.children[0].props.get("slot"), Some(&PropValue::Str("appBar".into())));
        assert_eq!(page.children[1].props.get("slot"), Some(&PropValue::Str("body".into())));
    }

    #[test]
    fn a_list_section_groups_its_rows_between_header_and_footer() {
        let rows = vec![widget("CupertinoListTile", "", &[("title", "A")], vec![]), widget("CupertinoListTile", "", &[("title", "B")], vec![])];
        let section = UiNode::from_lx_widget(&widget("CupertinoListSectionInsetGrouped", "", &[("header", "Text('Settings')"), ("footer", "Footnote")], rows));
        let kinds: Vec<&str> = section.children.iter().map(|c| c.kind.as_str()).collect();
        assert_eq!(kinds, ["Text", "Column", "Text"]);
        assert_eq!(section.children[0].label, "Settings");
        let group = &section.children[1];
        assert_eq!(group.children.iter().map(|c| c.kind.as_str()).filter(|k| *k == "Divider").count(), 1);
        assert_eq!(group.props.get("borderRadius"), Some(&PropValue::Int(10)));
    }

    #[test]
    fn behaviour_widgets_keep_a_column_layout_with_their_variant() {
        for (kind, variant) in [("MouseRegion", "mouseRegion"), ("Listener", "listener"), ("CallbackShortcuts", "shortcuts"), ("Scrollbar", "scrollbar"), ("AnimatedCrossFade", "crossFade")] {
            let node = UiNode::from_lx_widget(&widget(kind, "", &[], vec![]));
            assert_eq!((node.kind.as_str(), node.props.get("variant")), ("Column", Some(&PropValue::Str(variant.into()))), "{kind}");
        }
    }

    #[test]
    fn shortcut_bindings_parse_flutter_activators_and_plain_combos() {
        let node = UiNode::from_lx_widget(&widget("CallbackShortcuts", "", &[("bindings", "{SingleActivator(LogicalKeyboardKey.keyS, control: true): save, \"Esc\": close, CharacterActivator('?'): () => help()}")], vec![]));
        let Some(PropValue::Map(map)) = node.props.get("bindings") else { panic!("bindings") };
        assert_eq!(map.get("ctrl+s"), Some(&PropValue::Str("save".into())));
        assert_eq!(map.get("escape"), Some(&PropValue::Str("close".into())));
        assert_eq!(map.get("?"), Some(&PropValue::Str("help".into())));
    }

    #[test]
    fn material_type_and_sliver_fill_remaining() {
        let circle = UiNode::from_lx_widget(&widget("Material", "", &[("type", "MaterialType.circle"), ("color", "Colors.red")], vec![]));
        assert_eq!(circle.props.get("borderRadius"), Some(&PropValue::Float(9999.0)));
        assert!(circle.props.contains_key("background"));
        let clear = UiNode::from_lx_widget(&widget("Material", "", &[("type", "MaterialType.transparency"), ("color", "Colors.red")], vec![]));
        assert!(!clear.props.contains_key("background"));
        let fill = UiNode::from_lx_widget(&widget("SliverFillRemaining", "", &[], vec![]));
        assert_eq!(fill.props.get("expand"), Some(&PropValue::Bool(true)));
        let fixed = UiNode::from_lx_widget(&widget("SliverFixedExtentList", "", &[("itemExtent", "30")], vec![widget("Text", "a", &[], vec![])]));
        assert_eq!(fixed.children[0].props.get("height"), Some(&PropValue::Int(30)));
    }
}
