#![allow(dead_code)]

#[path = "../lumex_widget_specs.rs"]
mod lumex_widget_specs;

#[path = "../lumex_ui_library.rs"]
mod lumex_ui_library;
#[path = "../lumex_ui_renderer_bridge.rs"]
mod lumex_ui_renderer_bridge;
#[path = "../../ui-renderer/src/ui_runtime.rs"]
mod ui_runtime;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output_path = manifest_dir
        .join("ui-renderer")
        .join("src")
        .join("sdk_widget_contracts.lxc");
    let snapshot = lumex_ui_renderer_bridge::serialize_renderer_contracts()?;
    std::fs::write(&output_path, snapshot)?;
    println!("Updated SDK widget contracts at {}", output_path.display());
    Ok(())
}
