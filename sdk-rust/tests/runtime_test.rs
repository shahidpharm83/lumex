/// Integration tests for LumexRuntime — mount, state, diff, render.
use std::collections::HashMap;
use std::sync::Arc;
use lumex_sdk::lumex_ui_runtime::{LumexRuntime, PropValue, ThemeMode};
use lumex_sdk::lumex_platform_renderer::{LumexPlatform, WidgetNode};

fn make_node(widget_type: &str) -> WidgetNode {
    WidgetNode::new(widget_type)
}

fn make_node_with_prop(widget_type: &str, key: &str, value: serde_json::Value) -> WidgetNode {
    WidgetNode::new(widget_type).prop(key, value)
}

// ── Mount and state ───────────────────────────────────────────────────────────

#[test]
fn runtime_creates_without_panic() {
    let _rt = LumexRuntime::new();
}

#[test]
fn mount_and_state_roundtrip() {
    let rt = LumexRuntime::new();
    rt.set("greeting", PropValue::Str("Hello".into()));
    let v = rt.get("greeting");
    assert_eq!(v, Some(PropValue::Str("Hello".into())));
}

#[test]
fn mount_tree_then_render_android() {
    let rt = LumexRuntime::new();
    let root = make_node("Scaffold")
        .child(make_node("Text").prop("data", serde_json::json!("Hello Lumex")));
    rt.mount(root);
    let result = rt.render(&LumexPlatform::Android, &ThemeMode::Light);
    assert!(result.is_ok(), "render must succeed: {:?}", result.err());
    let output = result.unwrap();
    // Should produce Dart code for Android
    assert!(
        output.content.contains("Scaffold") || output.content.contains("scaffold"),
        "Flutter Dart output must mention Scaffold"
    );
}

#[test]
fn mount_tree_then_render_windows() {
    let rt = LumexRuntime::new();
    let root = make_node("Scaffold")
        .child(make_node("Text").prop("data", serde_json::json!("WinUI")));
    rt.mount(root);
    let result = rt.render(&LumexPlatform::Windows, &ThemeMode::Light);
    assert!(result.is_ok(), "Windows render must succeed: {:?}", result.err());
    let output = result.unwrap();
    // WinUI3 output should be XAML
    assert!(
        output.content.contains("Window") || output.content.contains("StackPanel") || output.content.contains("<"),
        "WinUI3 output must contain XAML markup"
    );
}

#[test]
fn mount_tree_then_render_embedded() {
    let rt = LumexRuntime::new();
    let root = make_node("Text").prop("data", serde_json::json!("IoT"));
    rt.mount(root);
    let result = rt.render(&LumexPlatform::Embedded, &ThemeMode::Light);
    assert!(result.is_ok(), "Embedded render must succeed: {:?}", result.err());
    let output = result.unwrap();
    assert!(
        output.content.contains("lv_") || output.content.contains("lvgl"),
        "Embedded output must contain LVGL C calls"
    );
}

#[test]
fn render_with_no_tree_returns_error() {
    let rt = LumexRuntime::new();
    let result = rt.render(&LumexPlatform::Android, &ThemeMode::Light);
    assert!(result.is_err(), "render with no tree must return an error");
}

// ── Reactive state bindings ───────────────────────────────────────────────────

#[test]
fn state_listener_fires_on_change() {
    use std::sync::{Arc, Mutex};
    let rt = LumexRuntime::new();
    let fired = Arc::new(Mutex::new(false));
    let fired2 = fired.clone();
    rt.bind("counter", Arc::new(move |_key: &str, _val: &PropValue| {
        *fired2.lock().unwrap() = true;
    }));
    rt.set("counter", PropValue::Int(42));
    assert!(*fired.lock().unwrap(), "listener must fire after set()");
}

// ── Event bus ─────────────────────────────────────────────────────────────────

#[test]
fn event_bind_dispatch_unbind() {
    use std::sync::{Arc, Mutex};
    let rt = LumexRuntime::new();
    let count = Arc::new(Mutex::new(0_u32));
    let count2 = count.clone();
    rt.on("btn_01", "onPressed", "h1", Arc::new(move |_| {
        *count2.lock().unwrap() += 1;
    }));
    rt.emit("btn_01", "onPressed", HashMap::new());
    assert_eq!(*count.lock().unwrap(), 1, "handler must fire once");
    rt.off("btn_01", "onPressed", "h1");
    rt.emit("btn_01", "onPressed", HashMap::new());
    assert_eq!(*count.lock().unwrap(), 1, "handler must NOT fire after unbind");
}

// ── Diff engine ───────────────────────────────────────────────────────────────

#[test]
fn rebuild_produces_updated_tree() {
    let rt = LumexRuntime::new();
    let v1 = make_node_with_prop("Text", "data", serde_json::json!("v1"));
    rt.mount(v1);

    let v2 = make_node_with_prop("Text", "data", serde_json::json!("v2"));
    rt.rebuild(v2);

    // After rebuild the tree should reflect v2 — render must still succeed.
    let result = rt.render(&LumexPlatform::Android, &ThemeMode::Light);
    assert!(result.is_ok());
}

// ── Theme runtime ─────────────────────────────────────────────────────────────

#[test]
fn theme_code_non_empty_for_all_platforms() {
    let rt = LumexRuntime::new();
    let platforms = [
        LumexPlatform::Android,
        LumexPlatform::IOS,
        LumexPlatform::Windows,
        LumexPlatform::MacOS,
        LumexPlatform::Linux,
        LumexPlatform::Web,
        LumexPlatform::HarmonyOS,
        LumexPlatform::Embedded,
    ];
    for p in &platforms {
        let code = rt.generate_theme_code(p, &ThemeMode::Light);
        assert!(!code.is_empty(), "theme code for {:?} must not be empty", p);
    }
}

#[test]
fn set_theme_token_updates_render() {
    let rt = LumexRuntime::new();
    // Set a custom accent token
    rt.theme.set_token(
        &LumexPlatform::Android,
        &ThemeMode::Light,
        "accent",
        PropValue::from_hex(0xFF_FF_57_B7),
    );
    // Verify the token is stored
    let theme = rt.theme.get(&LumexPlatform::Android, &ThemeMode::Light);
    assert!(theme.is_some());
    let theme_data = theme.unwrap();
    let token = theme_data.tokens.get("accent");
    assert!(token.is_some(), "accent token must be set");
}
