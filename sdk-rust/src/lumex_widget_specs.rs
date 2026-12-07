/// lumex_widget_specs.rs
///
/// Parses all lumex_std `.lumex` widget spec files at compile time (via include_str!) and
/// exposes a queryable registry of widget/enum definitions for use by:
///   - The compiler type-checker (is_lumex_std_widget, widget_prop_type)
///   - The LSP (completions, hover docs, diagnostics)
///   - The UI runtime (WidgetRegistry population)

use std::collections::HashMap;
use std::sync::OnceLock;

// ── Spec file contents embedded at compile time ───────────────────────────────

static SPEC_FILES: &[(&str, &str)] = &[
    ("lumex.widgets.core.layout",      include_str!("../lumex_std/widgets/core/layout.lumex")),
    ("lumex.widgets.core.text",        include_str!("../lumex_std/widgets/core/text.lumex")),
    ("lumex.widgets.core.input",       include_str!("../lumex_std/widgets/core/input.lumex")),
    ("lumex.widgets.core.buttons",     include_str!("../lumex_std/widgets/core/buttons.lumex")),
    ("lumex.widgets.core.navigation",  include_str!("../lumex_std/widgets/core/navigation.lumex")),
    ("lumex.widgets.core.overlay",     include_str!("../lumex_std/widgets/core/overlay.lumex")),
    ("lumex.widgets.core.scroll",      include_str!("../lumex_std/widgets/core/scroll.lumex")),
    ("lumex.widgets.core.sliver",      include_str!("../lumex_std/widgets/core/sliver.lumex")),
    ("lumex.widgets.core.animation",   include_str!("../lumex_std/widgets/core/animation.lumex")),
    ("lumex.widgets.core.data_display",include_str!("../lumex_std/widgets/core/data_display.lumex")),
    ("lumex.widgets.core.images",      include_str!("../lumex_std/widgets/core/images.lumex")),
    ("lumex.widgets.core.utility",     include_str!("../lumex_std/widgets/core/utility.lumex")),
    ("lumex.widgets.core.theme",       include_str!("../lumex_std/widgets/core/theme.lumex")),
    ("lumex.widgets.core.advanced",    include_str!("../lumex_std/widgets/core/advanced.lumex")),
    ("lumex.widgets.cupertino",        include_str!("../lumex_std/widgets/cupertino/all.lumex")),
    ("lumex.widgets.platform.theme_tokens", include_str!("../lumex_std/widgets/platform/theme_tokens.lumex")),
    ("lumex.widgets.platform.android", include_str!("../lumex_std/widgets/platform/android.lumex")),
    ("lumex.widgets.platform.ios",     include_str!("../lumex_std/widgets/platform/ios.lumex")),
    ("lumex.widgets.platform.windows", include_str!("../lumex_std/widgets/platform/windows.lumex")),
    ("lumex.widgets.platform.macos",   include_str!("../lumex_std/widgets/platform/macos.lumex")),
    ("lumex.widgets.platform.linux",   include_str!("../lumex_std/widgets/platform/linux.lumex")),
    ("lumex.widgets.platform.web",     include_str!("../lumex_std/widgets/platform/web.lumex")),
    ("lumex.widgets.platform.harmonyos", include_str!("../lumex_std/widgets/platform/harmonyos.lumex")),
    ("lumex.widgets.platform.embedded", include_str!("../lumex_std/widgets/platform/embedded.lumex")),
    ("lumex.widgets.platform.foldable", include_str!("../lumex_std/widgets/platform/foldable.lumex")),
];

// ── Data types ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct PropDef {
    pub name: String,
    pub prop_type: String,
    pub default_value: Option<String>,
    pub required: bool,
}

#[derive(Debug, Clone)]
pub struct EventDef {
    pub name: String,
    pub event_type: String,
    pub required: bool,
}

#[derive(Debug, Clone)]
pub struct WidgetSpec {
    pub name: String,
    pub module: String,
    pub props: Vec<PropDef>,
    pub events: Vec<EventDef>,
    pub doc_lines: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub name: String,
    pub doc: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EnumSpec {
    pub name: String,
    pub module: String,
    pub variants: Vec<EnumVariant>,
}

#[derive(Debug, Clone, Default)]
pub struct WidgetCatalog {
    pub widgets: HashMap<String, WidgetSpec>,
    pub enums: HashMap<String, EnumSpec>,
}

// ── Parser ────────────────────────────────────────────────────────────────────

fn parse_spec(module: &str, source: &str, catalog: &mut WidgetCatalog) {
    let mut lines = source.lines().peekable();
    let mut current_widget: Option<WidgetSpec> = None;
    let mut current_enum: Option<EnumSpec> = None;
    let mut pending_doc: Vec<String> = Vec::new();

    while let Some(line) = lines.next() {
        let trimmed = line.trim();

        // Skip blank lines and module declarations
        if trimmed.is_empty() || trimmed.starts_with("module ") || trimmed.starts_with("import ") {
            if trimmed.is_empty() {
                pending_doc.clear();
            }
            continue;
        }

        // Doc comments
        if trimmed.starts_with("//") {
            let doc = trimmed.trim_start_matches('/').trim().to_string();
            if !doc.is_empty() {
                pending_doc.push(doc);
            }
            continue;
        }

        // Flush any open widget/enum before starting a new top-level declaration
        if (trimmed.starts_with("widget ") || trimmed.starts_with("enum ") || trimmed.starts_with("pub fn ") || trimmed.starts_with("pub store "))
            && !trimmed.starts_with("    ")
        {
            if let Some(w) = current_widget.take() {
                catalog.widgets.insert(w.name.clone(), w);
            }
            if let Some(e) = current_enum.take() {
                catalog.enums.insert(e.name.clone(), e);
            }
        }

        // widget declaration
        if let Some(rest) = trimmed.strip_prefix("widget ") {
            let name = rest.split_whitespace().next().unwrap_or("").to_string();
            if !name.is_empty() {
                current_widget = Some(WidgetSpec {
                    name,
                    module: module.to_string(),
                    props: Vec::new(),
                    events: Vec::new(),
                    doc_lines: std::mem::take(&mut pending_doc),
                });
            }
            continue;
        }

        // enum declaration
        if let Some(rest) = trimmed.strip_prefix("enum ") {
            let name = rest.split_whitespace().next().unwrap_or("").to_string();
            if !name.is_empty() {
                current_enum = Some(EnumSpec {
                    name,
                    module: module.to_string(),
                    variants: Vec::new(),
                });
            }
            pending_doc.clear();
            continue;
        }

        // Inside a widget: prop / event lines (indented by 4+ spaces)
        if let Some(w) = current_widget.as_mut() {
            let indent = line.len() - line.trim_start().len();
            if indent >= 4 {
                parse_prop_or_event(trimmed, w);
                pending_doc.clear();
                continue;
            }
            // non-indented line after widget = end of widget
            catalog.widgets.insert(w.name.clone(), current_widget.take().unwrap());
        }

        // Inside an enum: variant lines (indented)
        if let Some(e) = current_enum.as_mut() {
            let indent = line.len() - line.trim_start().len();
            if indent >= 4 {
                let variant_name = trimmed.split_whitespace().next().unwrap_or("").to_string();
                if !variant_name.is_empty() && !variant_name.starts_with("//") {
                    e.variants.push(EnumVariant { name: variant_name, doc: None });
                }
                pending_doc.clear();
                continue;
            }
            catalog.enums.insert(e.name.clone(), current_enum.take().unwrap());
        }

        pending_doc.clear();
    }

    // Flush final widget/enum
    if let Some(w) = current_widget.take() {
        catalog.widgets.insert(w.name.clone(), w);
    }
    if let Some(e) = current_enum.take() {
        catalog.enums.insert(e.name.clone(), e);
    }
}

fn parse_prop_or_event(line: &str, widget: &mut WidgetSpec) {
    // required prop name: Type = default
    // prop name: Type = default
    // required event name: FnType
    // event name: FnType
    let (required, rest) = if let Some(r) = line.strip_prefix("required ") {
        (true, r)
    } else {
        (false, line)
    };

    if let Some(rest) = rest.strip_prefix("prop ") {
        // name: Type = default  OR  name: Type
        let (name_part, type_part) = split_once_colon(rest);
        let name = name_part.trim().to_string();
        if name.is_empty() { return; }

        let (prop_type, default_value) = if let Some(idx) = type_part.find(" = ") {
            (type_part[..idx].trim().to_string(), Some(type_part[idx + 3..].trim().to_string()))
        } else {
            (type_part.trim().to_string(), None)
        };

        widget.props.push(PropDef { name, prop_type, default_value, required });
    } else if let Some(rest) = rest.strip_prefix("event ") {
        let (name_part, type_part) = split_once_colon(rest);
        let name = name_part.trim().to_string();
        if name.is_empty() { return; }
        widget.events.push(EventDef {
            name,
            event_type: type_part.trim().to_string(),
            required,
        });
    }
    // skip other indented lines (child:, store:, etc.)
}

fn split_once_colon(s: &str) -> (&str, &str) {
    // Split on first ':' but skip '::' (path separator)
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b':' && bytes.get(i + 1).copied() != Some(b':') {
            return (&s[..i], &s[i + 1..]);
        }
        i += 1;
    }
    (s, "")
}

// ── Global catalog singleton ──────────────────────────────────────────────────

static CATALOG: OnceLock<WidgetCatalog> = OnceLock::new();

pub fn widget_catalog() -> &'static WidgetCatalog {
    CATALOG.get_or_init(|| {
        let mut catalog = WidgetCatalog::default();
        for (module, source) in SPEC_FILES {
            parse_spec(module, source, &mut catalog);
        }
        catalog
    })
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Returns true if `name` is a widget defined in any lumex_std spec file.
pub fn is_lumex_std_widget(name: &str) -> bool {
    widget_catalog().widgets.contains_key(name)
}

/// Returns the full spec for a widget, or None.
pub fn get_widget_spec(name: &str) -> Option<&'static WidgetSpec> {
    widget_catalog().widgets.get(name)
}

/// Returns the full spec for an enum, or None.
pub fn get_enum_spec(name: &str) -> Option<&'static EnumSpec> {
    widget_catalog().enums.get(name)
}

/// Returns the prop type string for a given widget+prop, or None.
pub fn widget_prop_type(widget_name: &str, prop_name: &str) -> Option<&'static str> {
    widget_catalog()
        .widgets
        .get(widget_name)
        .and_then(|w| w.props.iter().find(|p| p.name == prop_name))
        .map(|p| p.prop_type.as_str())
}

/// Returns all widget names defined in lumex_std.
pub fn all_widget_names() -> Vec<&'static str> {
    widget_catalog().widgets.keys().map(|s| s.as_str()).collect()
}

/// Returns all enum names defined in lumex_std.
pub fn all_enum_names() -> Vec<&'static str> {
    widget_catalog().enums.keys().map(|s| s.as_str()).collect()
}

/// Returns all widgets defined in a specific module (e.g. "lumex.widgets.core.layout").
pub fn widgets_in_module(module: &str) -> Vec<&'static WidgetSpec> {
    widget_catalog()
        .widgets
        .values()
        .filter(|w| w.module == module)
        .collect()
}

/// Completion candidates for a widget's props (name + type).
pub fn prop_completions(widget_name: &str) -> Vec<(&'static str, &'static str)> {
    match widget_catalog().widgets.get(widget_name) {
        Some(spec) => spec.props.iter().map(|p| (p.name.as_str(), p.prop_type.as_str())).collect(),
        None => Vec::new(),
    }
}

/// Completion candidates for a widget's events.
pub fn event_completions(widget_name: &str) -> Vec<(&'static str, &'static str)> {
    match widget_catalog().widgets.get(widget_name) {
        Some(spec) => spec.events.iter().map(|e| (e.name.as_str(), e.event_type.as_str())).collect(),
        None => Vec::new(),
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_without_panic() {
        let cat = widget_catalog();
        assert!(!cat.widgets.is_empty(), "widget catalog must not be empty");
    }

    #[test]
    fn core_layout_widgets_present() {
        assert!(is_lumex_std_widget("Container"), "Container must be in catalog");
        assert!(is_lumex_std_widget("Row"), "Row must be in catalog");
        assert!(is_lumex_std_widget("Column"), "Column must be in catalog");
        assert!(is_lumex_std_widget("Stack"), "Stack must be in catalog");
    }

    #[test]
    fn cupertino_widgets_present() {
        assert!(is_lumex_std_widget("CupertinoButton") || is_lumex_std_widget("CupertinoApp"),
            "At least one Cupertino widget must be in catalog");
    }

    #[test]
    fn widget_props_parsed() {
        // Container has a 'color' prop in layout.lumex
        let t = widget_prop_type("Container", "color");
        assert!(t.is_some(), "Container.color prop must be parsed");
    }

    #[test]
    fn all_widget_names_non_empty() {
        let names = all_widget_names();
        assert!(names.len() > 100, "expected >100 widgets, got {}", names.len());
    }

    #[test]
    fn prop_completions_returned() {
        let completions = prop_completions("Container");
        assert!(!completions.is_empty(), "Container should have prop completions");
    }
}
