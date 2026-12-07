/// Integration tests for the lumex_widget_specs catalog.
use lumex_sdk::lumex_widget_specs::{
    all_widget_names, event_completions, get_enum_spec, get_widget_spec, is_lumex_std_widget,
    prop_completions, widget_catalog, widget_prop_type, widgets_in_module,
};

#[test]
fn catalog_is_non_empty() {
    let cat = widget_catalog();
    assert!(
        cat.widgets.len() > 100,
        "expected >100 widgets, got {}",
        cat.widgets.len()
    );
}

#[test]
fn core_layout_widgets_present() {
    for name in &["Container", "Row", "Column", "Stack", "Expanded", "Padding", "SizedBox"] {
        assert!(is_lumex_std_widget(name), "widget '{}' must be in catalog", name);
    }
}

#[test]
fn core_text_widgets_present() {
    for name in &["Text", "RichText", "SelectableText"] {
        assert!(is_lumex_std_widget(name), "widget '{}' must be in catalog", name);
    }
}

#[test]
fn core_button_widgets_present() {
    for name in &["ElevatedButton", "TextButton", "OutlinedButton", "IconButton", "FloatingActionButton"] {
        assert!(is_lumex_std_widget(name), "widget '{}' must be in catalog", name);
    }
}

#[test]
fn cupertino_widgets_present() {
    for name in &["CupertinoApp", "CupertinoButton", "CupertinoNavigationBar"] {
        assert!(is_lumex_std_widget(name), "cupertino widget '{}' must be in catalog", name);
    }
}

#[test]
fn platform_windows_widgets_present() {
    // Platform widgets use the platform module
    let windows_widgets = widgets_in_module("lumex.widgets.platform.windows");
    assert!(
        !windows_widgets.is_empty(),
        "platform/windows.lumex must define at least one widget"
    );
}

#[test]
fn widget_spec_has_props() {
    let spec = get_widget_spec("Container").expect("Container must be in catalog");
    assert!(!spec.props.is_empty(), "Container must have props");
    // Container has a 'color' prop
    let color_prop = spec.props.iter().find(|p| p.name == "color");
    assert!(color_prop.is_some(), "Container must have a 'color' prop");
}

#[test]
fn widget_prop_type_lookup() {
    let t = widget_prop_type("Text", "data");
    assert!(t.is_some(), "Text.data prop must be found");
    // data is a String type
    let t = t.unwrap();
    assert!(
        t.contains("String") || t.contains("str") || t == "String",
        "Text.data must be a string type, got '{}'",
        t
    );
}

#[test]
fn prop_completions_non_empty_for_known_widget() {
    let items = prop_completions("Container");
    assert!(!items.is_empty(), "Container should have prop completions");
}

#[test]
fn event_completions_for_gesture_detector() {
    // GestureDetector has onTap etc.
    let items = event_completions("GestureDetector");
    assert!(!items.is_empty(), "GestureDetector should have event completions");
}

#[test]
fn unknown_widget_returns_none() {
    assert!(!is_lumex_std_widget("NotARealWidget9999"));
    assert!(get_widget_spec("NotARealWidget9999").is_none());
}

#[test]
fn enum_spec_accessible() {
    // ThemeMode is defined in core/theme.lumex
    let e = get_enum_spec("ThemeMode");
    assert!(e.is_some(), "ThemeMode enum must be in catalog");
    let e = e.unwrap();
    let variant_names: Vec<&str> = e.variants.iter().map(|v| v.name.as_str()).collect();
    assert!(variant_names.contains(&"Light"), "ThemeMode must have Light variant");
    assert!(variant_names.contains(&"Dark"), "ThemeMode must have Dark variant");
}

#[test]
fn all_widget_names_returns_names() {
    let names = all_widget_names();
    assert!(names.len() > 100, "expected >100 widget names");
    // All names should be PascalCase (start with uppercase)
    let non_pascal: Vec<&&str> = names.iter()
        .filter(|n| !n.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
        .collect();
    assert!(
        non_pascal.is_empty(),
        "these widget names are not PascalCase: {:?}",
        non_pascal
    );
}

#[test]
fn widgets_in_module_scoped_correctly() {
    let layout = widgets_in_module("lumex.widgets.core.layout");
    assert!(layout.len() > 10, "core/layout.lumex should have >10 widgets");

    let cupertino = widgets_in_module("lumex.widgets.cupertino");
    assert!(cupertino.len() > 10, "cupertino/all.lumex should have >10 widgets");
}
