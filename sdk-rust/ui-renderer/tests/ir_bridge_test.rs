/// Tests for the `ui-renderer` ↔ unified IR adapter.
use std::collections::BTreeMap;

use lumex_ui_renderer::ir_bridge::{ir_to_widget, widget_to_ir};
use lumex_ui_renderer::ui_runtime::{WidgetKind, WidgetNode};

fn node(
    kind: WidgetKind,
    name: &str,
    text: Option<&str>,
    properties: &[(&str, &str)],
    events: &[(&str, &str)],
    children: Vec<WidgetNode>,
) -> WidgetNode {
    WidgetNode {
        kind,
        name: name.to_string(),
        text: text.map(str::to_string),
        properties: properties
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
        events: events
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
        children,
        child_slots: BTreeMap::new(),
    }
}

#[test]
fn widget_to_ir_carries_kind_text_props_events() {
    let text = node(
        WidgetKind::Text,
        "greeting",
        Some("Hello"),
        &[("fontSize", "20"), ("color", "#0078D4")],
        &[("onTap", "sayHi")],
        vec![],
    );
    let root = node(WidgetKind::Column, "root", None, &[("padding", "16")], &[], vec![text]);

    let ir = widget_to_ir(&root);
    assert_eq!(ir.kind, "Column");
    assert_eq!(ir.id, "root");
    assert_eq!(ir.children.len(), 1);

    let child = &ir.children[0];
    assert_eq!(child.kind, "Text");
    assert_eq!(child.label, "Hello");
    assert!(child.props.contains_key("fontSize"));
    assert_eq!(
        child.events.get("onTap").map(|e| e.handler.as_str()),
        Some("sayHi")
    );
}

#[test]
fn custom_widget_roundtrip_keeps_name() {
    let custom = node(WidgetKind::Custom, "FancyChart", None, &[("series", "[1,2,3]")], &[], vec![]);
    let ir = widget_to_ir(&custom);
    assert_eq!(ir.kind, "FancyChart");

    let back = ir_to_widget(&ir);
    assert_eq!(back.kind, WidgetKind::Custom);
    assert_eq!(back.name, "FancyChart");
}

#[test]
fn widget_ir_roundtrip_preserves_core_fields() {
    let tree = node(
        WidgetKind::Column,
        "root",
        None,
        &[("padding", "16")],
        &[],
        vec![node(
            WidgetKind::Button,
            "cta",
            Some("Tap"),
            &[("height", "40")],
            &[("onTap", "go")],
            vec![],
        )],
    );

    let back = ir_to_widget(&widget_to_ir(&tree));
    assert_eq!(back.kind, WidgetKind::Column);
    assert_eq!(back.properties.get("padding"), Some(&"16".to_string()));
    assert_eq!(back.children.len(), 1);
    assert_eq!(back.children[0].kind, WidgetKind::Button);
    assert_eq!(back.children[0].text.as_deref(), Some("Tap"));
    assert_eq!(back.children[0].events.get("onTap"), Some(&"go".to_string()));
}
