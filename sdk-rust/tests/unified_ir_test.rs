/// Integration tests for the unified Lumex IR.
use std::collections::BTreeMap;

use lumex_sdk::lumex_ir::{
    is_event_key, parse_prop_value, prop_value_from_json, prop_value_to_json, EventBinding, UiNode,
    UiTree,
};
use lumex_sdk::lumex_runtime_bridge::{parse_markup_to_ir, render_all_platforms};
use lumex_sdk::lumex_ui_runtime::{ColorValue, PropValue};

const SAMPLE: &str = r#"
ui Home
    Column
        padding: 16
        gap: 12
        Text "Hello Lumex"
            fontSize: 20
            color: #0078D4
            bindText: AppStore.title
        Button "Tap me"
            widgetId: "cta"
            onTap: AppStore.increment
        TextField
            bindValue: AppStore.name
            onChanged: updateName
"#;

#[test]
fn source_parses_into_typed_ir() {
    let tree = UiTree::from_source(SAMPLE, "Home");
    assert_eq!(tree.screen, "Home");
    assert_eq!(tree.root.kind, "Column");
    assert_eq!(tree.widget_count(), 4);
    assert_eq!(tree.max_depth(), 2);

    // Numeric literals become typed Int values, not strings.
    assert_eq!(tree.root.props.get("padding"), Some(&PropValue::Int(16)));
    assert_eq!(tree.root.props.get("gap"), Some(&PropValue::Int(12)));

    let text = &tree.root.children[0];
    assert_eq!(text.kind, "Text");
    assert_eq!(text.label, "Hello Lumex");
    assert_eq!(text.props.get("fontSize"), Some(&PropValue::Int(20)));
    assert_eq!(
        text.props.get("color"),
        Some(&PropValue::Color(ColorValue { r: 0, g: 0x78, b: 0xD4, a: 255 }))
    );
    // Reactive binding preserved as a Binding, not flattened to a string.
    assert_eq!(
        text.props.get("bindText"),
        Some(&PropValue::Binding("title".to_string()))
    );

    let button = &tree.root.children[1];
    assert_eq!(button.id, "cta");
    assert_eq!(
        button.events.get("onTap").map(|e| e.handler.as_str()),
        Some("AppStore.increment")
    );

    let input = &tree.root.children[2];
    assert!(input.events.contains_key("onChanged"));

    assert!(tree.root.has_events());
    assert!(tree.root.has_bindings());
    assert!(tree.validate().is_empty(), "sample tree should be valid");
}

#[test]
fn platform_node_roundtrip_preserves_structure() {
    let tree = UiTree::from_source(SAMPLE, "Home");

    let platform = tree.root.to_platform();
    let restored = UiNode::from_platform(&platform);

    assert_eq!(restored.kind, "Column");
    assert_eq!(restored.children.len(), tree.root.children.len());
    for (a, b) in restored.children.iter().zip(&tree.root.children) {
        assert_eq!(a.kind, b.kind);
        assert_eq!(a.label, b.label);
    }
    // Typed props survive JSON encoding.
    assert_eq!(restored.children[0].props.get("fontSize"), Some(&PropValue::Int(20)));
    // Events survive.
    assert_eq!(
        restored.children[1].events.get("onTap").map(|e| e.handler.as_str()),
        Some("AppStore.increment")
    );
}

#[test]
fn lx_widget_roundtrip_preserves_structure() {
    let tree = UiTree::from_source(SAMPLE, "Home");

    let lx = tree.root.to_lx_widget();
    let restored = UiNode::from_lx_widget(&lx);

    assert_eq!(restored.kind, "Column");
    assert_eq!(restored.children.len(), 3);
    assert_eq!(restored.children[0].label, "Hello Lumex");
    assert_eq!(
        restored.children[1].events.get("onTap").map(|e| e.handler.as_str()),
        Some("AppStore.increment")
    );
}

#[test]
fn tree_json_roundtrip_is_lossless() {
    let tree = UiTree::from_source(SAMPLE, "Home");
    let json = tree.to_json();
    let restored = UiTree::from_json(&json).expect("tree should deserialize");
    assert_eq!(tree, restored);
}

#[test]
fn prop_value_parser_types_literals() {
    assert_eq!(parse_prop_value("true"), PropValue::Bool(true));
    assert_eq!(parse_prop_value("false"), PropValue::Bool(false));
    assert_eq!(parse_prop_value("42"), PropValue::Int(42));
    assert_eq!(parse_prop_value("3.5"), PropValue::Float(3.5));
    assert_eq!(parse_prop_value("\"hello\""), PropValue::Str("hello".into()));
    assert_eq!(
        parse_prop_value("AppStore.count"),
        PropValue::Binding("count".into())
    );
    assert!(matches!(parse_prop_value("#ff0000"), PropValue::Color(_)));
    assert!(matches!(parse_prop_value("[1, 2, 3]"), PropValue::List(v) if v.len() == 3));
    // Quoted values stay strings even if they look numeric.
    assert_eq!(parse_prop_value("\"16\""), PropValue::Str("16".into()));
}

#[test]
fn event_key_detection() {
    assert!(is_event_key("onTap"));
    assert!(is_event_key("onChanged"));
    assert!(is_event_key("onLongPress"));
    assert!(is_event_key("valueChanged"));
    assert!(!is_event_key("only"));
    assert!(!is_event_key("fontSize"));
}

#[test]
fn prop_json_roundtrip() {
    let values = [
        PropValue::Null,
        PropValue::Bool(true),
        PropValue::Int(-7),
        PropValue::Float(1.25),
        PropValue::Str("x".into()),
        PropValue::Binding("k".into()),
        PropValue::Color(ColorValue { r: 1, g: 2, b: 3, a: 4 }),
    ];
    for value in values {
        let json = prop_value_to_json(&value);
        assert_eq!(prop_value_from_json(&json), value, "roundtrip failed for {value:?}");
    }
}

#[test]
fn markup_bridge_produces_ir() {
    let node = parse_markup_to_ir("<Scaffold><Column><Text data=\"Hello\" /></Column></Scaffold>");
    assert_eq!(node.kind, "Scaffold");
    assert_eq!(node.children[0].kind, "Column");
    assert_eq!(node.children[0].children[0].kind, "Text");
    assert_eq!(node.widget_count(), 3);
}

#[test]
fn render_all_platforms_still_covers_every_target() {
    let results = render_all_platforms("<Text data=\"All platforms\" />");
    assert_eq!(results.len(), 10);
}

#[test]
fn validate_flags_duplicate_ids() {
    let mut root = UiNode::new("Column").with_id("dup");
    root = root.child(UiNode::new("Text").with_id("dup"));
    let tree = UiTree {
        screen: "S".into(),
        root,
        components: BTreeMap::new(),
    };
    let issues = tree.validate();
    assert!(issues.iter().any(|m| m.contains("duplicate")), "issues: {issues:?}");
}

#[test]
fn event_binding_constructor() {
    let binding = EventBinding::new("doThing");
    assert_eq!(binding.handler, "doThing");
    assert!(binding.payload.is_empty());
}
