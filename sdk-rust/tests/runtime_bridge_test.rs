/// Integration tests for the LumexRuntime ↔ compiler bridge.
use std::collections::HashMap;
use lumex_sdk::lumex_runtime_bridge::{
    parse_widget_markup, render_compiled_output, render_all_platforms, target_to_platform,
};
use lumex_sdk::lumex_platform_renderer::LumexPlatform;

// ── Target → platform mapping ─────────────────────────────────────────────────

#[test]
fn target_mapping_android() {
    assert_eq!(target_to_platform("Android"), LumexPlatform::Android);
    assert_eq!(target_to_platform("android-arm64"), LumexPlatform::Android);
}

#[test]
fn target_mapping_ios() {
    assert_eq!(target_to_platform("iOS"), LumexPlatform::IOS);
    assert_eq!(target_to_platform("iphone"), LumexPlatform::IOS);
}

#[test]
fn target_mapping_windows() {
    assert_eq!(target_to_platform("Windows"), LumexPlatform::Windows);
    assert_eq!(target_to_platform("WinUI3"), LumexPlatform::Windows);
}

#[test]
fn target_mapping_embedded() {
    assert_eq!(target_to_platform("Embedded/IoT"), LumexPlatform::Embedded);
    assert_eq!(target_to_platform("LVGL"), LumexPlatform::Embedded);
}

// ── Widget markup parser ──────────────────────────────────────────────────────

#[test]
fn parse_self_closing_tag() {
    let node = parse_widget_markup("<Text data=\"Hello\" />");
    assert_eq!(node.widget_type, "Text");
    assert_eq!(node.props.get("data"), Some(&serde_json::json!("Hello")));
    assert!(node.children.is_empty());
}

#[test]
fn parse_nested_tags() {
    let markup = "<Column><Text data=\"A\" /><Text data=\"B\" /></Column>";
    let node = parse_widget_markup(markup);
    assert_eq!(node.widget_type, "Column");
    assert_eq!(node.children.len(), 2);
    assert_eq!(node.children[0].widget_type, "Text");
    assert_eq!(node.children[1].widget_type, "Text");
}

#[test]
fn parse_fallback_on_plain_text() {
    // Plain execution output that isn't markup
    let node = parse_widget_markup("Hello, world!");
    // Falls back to a Scaffold wrapping a Text node
    assert_eq!(node.widget_type, "Scaffold");
    assert!(!node.children.is_empty());
}

#[test]
fn parse_scaffold_with_body() {
    let markup = "<Scaffold><Text data=\"Main\" /></Scaffold>";
    let node = parse_widget_markup(markup);
    assert_eq!(node.widget_type, "Scaffold");
    assert_eq!(node.children.len(), 1);
}

// ── Full render bridge ────────────────────────────────────────────────────────

#[test]
fn render_simple_android_scaffold() {
    let markup = "<Scaffold><Text data=\"Hello\" /></Scaffold>";
    let out = render_compiled_output(markup, "Android", HashMap::new());
    assert_eq!(out.platform, "Android");
    assert!(out.render_output.is_ok(), "Android render must succeed: {:?}", out.render_output.err());
    let render = out.render_output.unwrap();
    assert!(!render.content.is_empty(), "render content must not be empty");
}

#[test]
fn render_with_initial_state() {
    let markup = "<Text data=\"Bound\" />";
    let mut state = HashMap::new();
    state.insert("title".to_string(), serde_json::json!("My App"));
    state.insert("count".to_string(), serde_json::json!(5));
    let out = render_compiled_output(markup, "iOS", state);
    assert!(out.render_output.is_ok());
}

#[test]
fn render_theme_code_non_empty() {
    let markup = "<Text data=\"Theme test\" />";
    let out = render_compiled_output(markup, "Android", HashMap::new());
    assert!(!out.theme_code.is_empty(), "theme code must be generated");
}

#[test]
fn render_all_platforms_produces_10_entries() {
    let markup = "<Text data=\"All platforms\" />";
    let results = render_all_platforms(markup);
    assert_eq!(results.len(), 10, "must render for all 10 platforms");
}

#[test]
fn render_all_platforms_no_panics() {
    let markup = "<Scaffold><Column><Text data=\"Hello\" /></Column></Scaffold>";
    let results = render_all_platforms(markup);
    // Some platforms may return Err (e.g. if unimplemented), but none should panic.
    for (platform, result) in &results {
        let _ = result; // just ensure no panic accessing it
        let _ = platform;
    }
}
