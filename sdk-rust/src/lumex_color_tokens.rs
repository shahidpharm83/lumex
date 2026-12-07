/// Color and icon token resolution for Lumex UI properties.
///
/// Allows `.lumex` files to use named tokens:
///   color = "red.500"      → #F44336  (web CSS) | Colors.red.shade500 (Dart)
///   background = "blue"    → #2196F3  (web CSS) | Colors.blue         (Dart)
///   icon = "home"          → Icons.home          (Dart) | material-icons ligature (web)

use crate::lumex_ui_library::{material_color_catalog, material_icon_catalog};

/// Convert `#AARRGGBB` (Material hex) to a CSS-compatible string.
pub fn hex_to_css(hex: &str) -> String {
    let h = hex.trim_start_matches('#');
    match h.len() {
        8 => {
            let a = u8::from_str_radix(&h[0..2], 16).unwrap_or(255);
            let r = u8::from_str_radix(&h[2..4], 16).unwrap_or(0);
            let g = u8::from_str_radix(&h[4..6], 16).unwrap_or(0);
            let b = u8::from_str_radix(&h[6..8], 16).unwrap_or(0);
            if a == 255 {
                format!("#{:02X}{:02X}{:02X}", r, g, b)
            } else if a == 0 {
                "transparent".to_string()
            } else {
                format!("rgba({},{},{},{:.3})", r, g, b, a as f32 / 255.0)
            }
        }
        6 => format!("#{}", h.to_uppercase()),
        _ => hex.to_string(),
    }
}

/// Resolve a Lumex color token to a CSS hex/rgba string.
///
/// Accepts: `"red"`, `"red.500"`, `"redAccent.200"`, `"black"`, `"transparent"`, etc.
/// Returns `None` if the token is not a known Material color name (pass-through for
/// raw hex `"#RRGGBB"` values — callers should handle those separately).
pub fn resolve_color_css(token: &str) -> Option<String> {
    if token.is_empty() || token.starts_with('#') || token.starts_with("rgb") {
        return None; // raw value — no resolution needed
    }
    let catalog = material_color_catalog();

    // Flat colors: "black", "white", "transparent", "black87", etc.
    if let Some(c) = catalog.colors.iter().find(|c| c.name == token) {
        return Some(hex_to_css(&c.hex));
    }

    // Swatch base: "red", "blue", "cyan"
    // Swatch shade: "red.500", "blue.700", "amberAccent.400"
    if let Some(dot) = token.find('.') {
        let swatch_name = &token[..dot];
        let shade_str = &token[dot + 1..];
        if let Ok(shade_num) = shade_str.parse::<u32>() {
            if let Some(swatch) = catalog.swatches.iter().find(|s| s.name == swatch_name) {
                if let Some(shade) = swatch.shades.iter().find(|s| s.shade == shade_num) {
                    return Some(hex_to_css(&shade.hex));
                }
            }
        }
    } else if let Some(swatch) = catalog.swatches.iter().find(|s| s.name == token) {
        return Some(hex_to_css(&swatch.base_hex));
    }

    None
}

/// Resolve a Lumex color token to a Dart `Colors.*` constant string.
///
/// `"red.500"` → `"Colors.red.shade500"`, `"blue"` → `"Colors.blue"`, etc.
pub fn resolve_color_dart(token: &str) -> Option<String> {
    if token.is_empty() || token.starts_with('#') || token.starts_with("rgb") {
        return None;
    }
    let catalog = material_color_catalog();

    if let Some(c) = catalog.colors.iter().find(|c| c.name == token) {
        return Some(c.native_constant.clone());
    }

    if let Some(dot) = token.find('.') {
        let swatch_name = &token[..dot];
        let shade_str = &token[dot + 1..];
        if let Ok(shade_num) = shade_str.parse::<u32>() {
            if let Some(swatch) = catalog.swatches.iter().find(|s| s.name == swatch_name) {
                if let Some(shade) = swatch.shades.iter().find(|s| s.shade == shade_num) {
                    return Some(shade.native_constant.clone());
                }
            }
        }
    } else if let Some(swatch) = catalog.swatches.iter().find(|s| s.name == token) {
        return Some(swatch.native_constant.clone());
    }

    None
}

/// Resolve an icon name to its Dart `Icons.*` constant string.
///
/// Accepts the snake_case name (`"home"`, `"arrow_back"`, `"settings_outlined"`, etc.)
/// as well as the full constant form (`"Icons.home"`).
pub fn resolve_icon_dart(name: &str) -> Option<String> {
    let lookup = name.trim_start_matches("Icons.");
    let catalog = material_icon_catalog();
    catalog
        .icons
        .iter()
        .find(|i| i.name == lookup)
        .map(|i| i.native_constant.clone())
}

/// Resolve an icon name to its Unicode codepoint (for web/font rendering).
pub fn resolve_icon_codepoint(name: &str) -> Option<u32> {
    let lookup = name.trim_start_matches("Icons.");
    let catalog = material_icon_catalog();
    catalog.icons.iter().find(|i| i.name == lookup).map(|i| i.codepoint)
}

/// Resolve an icon name to its `icon_name` ligature string (for Material Icons font CSS).
/// e.g. `"arrow_back"` → `"arrow_back"`, `"ten_k_outlined"` → `"10k"`
pub fn resolve_icon_ligature(name: &str) -> Option<String> {
    let lookup = name.trim_start_matches("Icons.");
    let catalog = material_icon_catalog();
    catalog
        .icons
        .iter()
        .find(|i| i.name == lookup)
        .map(|i| i.icon_name.clone())
}

/// Generate a compact JS object literal `{ "red": "#F44336", "red.500": "#F44336", ... }`
/// for all Material color tokens, to be injected into the web app bundle.
pub fn generate_js_color_table() -> String {
    let catalog = material_color_catalog();
    let mut entries: Vec<String> = Vec::with_capacity(512);

    for c in &catalog.colors {
        let css = hex_to_css(&c.hex);
        entries.push(format!("\"{}\":\"{}\"", c.name, css));
    }
    for swatch in &catalog.swatches {
        let base_css = hex_to_css(&swatch.base_hex);
        entries.push(format!("\"{}\":\"{}\"", swatch.name, base_css));
        for shade in &swatch.shades {
            let css = hex_to_css(&shade.hex);
            entries.push(format!("\"{}.{}\":\"{}\"", swatch.name, shade.shade, css));
        }
    }

    format!("window.LX_COLORS={{{}}};", entries.join(","))
}
