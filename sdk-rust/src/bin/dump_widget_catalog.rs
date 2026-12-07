#![allow(dead_code)]

#[path = "../lumex_widget_specs.rs"]
mod lumex_widget_specs;

#[path = "../lumex_ui_library.rs"]
mod lumex_ui_library;

fn main() {
    let catalog = lumex_ui_library::widget_catalog();
    let json = serde_json::to_string_pretty(&catalog).expect("serialize widget catalog");
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let public_dir = std::path::Path::new(manifest_dir).join("..").join("public");
    let json_path = public_dir.join("widget-catalog.json");
    let js_path = public_dir.join("widget-catalog.js");
    std::fs::write(&json_path, format!("{json}\n")).expect("write widget-catalog.json");
    let js = format!("window.LUMEX_WIDGET_CATALOG = {json};\n");
    std::fs::write(&js_path, js).expect("write widget-catalog.js");
    println!(
        "wrote {} widgets to {}",
        catalog.widget_count,
        json_path.display()
    );
}
