//! ir_bridge.rs — adapt the `ui-renderer` layout tree to the unified Lumex IR.
//!
//! `ui-renderer` keeps its own compact `WidgetNode` (13-variant `WidgetKind`). This
//! module lets it hand widgets to the canonical [`UiNode`] tree — and back — so the
//! same widget definition can be rendered by the web, platform and layout backends.
use std::collections::BTreeMap;

use lumex_sdk::lumex_ir::{parse_prop_value, prop_value_to_source, EventBinding, UiNode};
use lumex_sdk::lumex_ui_runtime::PropValue;

use crate::ui_runtime::{WidgetKind, WidgetNode};

fn kind_to_string(kind: WidgetKind, name: &str) -> String {
    match kind {
        WidgetKind::Custom if !name.is_empty() => name.to_string(),
        other => format!("{other:?}"),
    }
}

fn kind_from_string(kind: &str) -> WidgetKind {
    match kind {
        "Column" => WidgetKind::Column,
        "Row" => WidgetKind::Row,
        "Text" => WidgetKind::Text,
        "Button" => WidgetKind::Button,
        "Card" => WidgetKind::Card,
        "Surface" => WidgetKind::Surface,
        "Padding" => WidgetKind::Padding,
        "Center" => WidgetKind::Center,
        "Divider" => WidgetKind::Divider,
        "Spacer" => WidgetKind::Spacer,
        "Wrap" => WidgetKind::Wrap,
        "Stack" => WidgetKind::Stack,
        _ => WidgetKind::Custom,
    }
}

/// Convert a `ui-renderer` widget tree into the canonical IR.
pub fn widget_to_ir(node: &WidgetNode) -> UiNode {
    let mut props: BTreeMap<String, PropValue> = BTreeMap::new();
    for (key, value) in &node.properties {
        props.insert(key.clone(), parse_prop_value(value));
    }
    if let Some(text) = &node.text {
        if !text.is_empty() {
            props.insert("data".to_string(), PropValue::Str(text.clone()));
        }
    }
    let events = node
        .events
        .iter()
        .map(|(name, handler)| (name.clone(), EventBinding::new(handler.clone())))
        .collect();

    UiNode {
        kind: kind_to_string(node.kind, &node.name),
        id: node.name.clone(),
        label: node.text.clone().unwrap_or_default(),
        props,
        events,
        children: node.children.iter().map(widget_to_ir).collect(),
        child_slots: node.child_slots.clone(),
        platform_overrides: BTreeMap::new(),
    }
}

/// Convert the canonical IR back into a `ui-renderer` widget tree.
pub fn ir_to_widget(node: &UiNode) -> WidgetNode {
    let kind = kind_from_string(&node.kind);

    let mut properties: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in &node.props {
        if key == "data" {
            continue; // represented by WidgetNode.text
        }
        properties.insert(key.clone(), prop_value_to_source(value));
    }

    let text = if !node.label.is_empty() {
        Some(node.label.clone())
    } else {
        match node.props.get("data") {
            Some(PropValue::Str(s)) if !s.is_empty() => Some(s.clone()),
            _ => None,
        }
    };

    WidgetNode {
        kind,
        name: node.id.clone(),
        text,
        properties,
        events: node
            .events
            .iter()
            .map(|(name, binding)| (name.clone(), binding.handler.clone()))
            .collect(),
        children: node.children.iter().map(ir_to_widget).collect(),
        child_slots: node.child_slots.clone(),
    }
}
