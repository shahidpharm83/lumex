//! Material Icons for the Lumex renderer, read from the SDK's own copy of the font.
//!
//! The Material Icons font maps each icon name to a glyph through ligatures: typing the
//! text `menu` produces the menu glyph. The SDK converts the WOFF2 font to TrueType
//! (`lumex_woff2`), reads the `GSUB` ligature subtables itself, and rasterizes glyphs
//! with `fontdue`. Icon names come from `flutter_material_icons.json`.

use std::sync::OnceLock;

use crate::lumex_woff2::woff2_to_ttf;

/// The SDK's copy of the Material Icons font (WOFF2).
const MATERIAL_ICONS_WOFF2: &[u8] = include_bytes!("../assets/MaterialIcons.woff2");

/// One ligature: the input glyph sequence and the glyph it produces.
struct Ligature {
    input: Vec<u16>,
    output: u16,
}

/// The Material Icons font with its ligature table.
pub struct IconFont {
    font: fontdue::Font,
    ligatures: Vec<Ligature>,
}

static MATERIAL_ICONS: OnceLock<Option<IconFont>> = OnceLock::new();

/// The shared icon font, or `None` if the bundled font cannot be decoded.
pub fn material_icons() -> Option<&'static IconFont> {
    MATERIAL_ICONS
        .get_or_init(|| IconFont::from_woff2(MATERIAL_ICONS_WOFF2).ok())
        .as_ref()
}

impl IconFont {
    /// Decodes a WOFF2 icon font: converts it to TrueType and reads its ligatures.
    pub fn from_woff2(woff2: &[u8]) -> Result<IconFont, String> {
        let ttf = woff2_to_ttf(woff2)?;
        let gsub = sfnt_table(&ttf, b"GSUB").ok_or("font has no GSUB table")?;
        let ligatures = parse_gsub_ligatures(gsub)?;
        let font = fontdue::Font::from_bytes(ttf, fontdue::FontSettings::default())
            .map_err(|e| format!("fontdue could not parse the font: {e}"))?;
        Ok(IconFont { font, ligatures })
    }

    /// The glyph for an icon name such as `"menu"`, found by applying the ligatures to
    /// the name's characters. `None` if the name does not produce a single icon glyph.
    pub fn glyph_for_name(&self, name: &str) -> Option<u16> {
        let mut seq: Vec<u16> = name.chars().map(|c| self.font.lookup_glyph_index(c)).collect();
        if seq.is_empty() || seq.contains(&0) {
            return None;
        }
        loop {
            if seq.len() == 1 {
                return Some(seq[0]);
            }
            let mut replaced = false;
            'search: for start in 0..seq.len() {
                for lig in &self.ligatures {
                    let end = start + lig.input.len();
                    if end <= seq.len() && seq[start..end] == lig.input[..] {
                        seq.splice(start..end, [lig.output]);
                        replaced = true;
                        break 'search;
                    }
                }
            }
            if !replaced {
                return None;
            }
        }
    }

    /// Rasterizes a Lumex icon name (`"menu"`, `"ten_k"`) at `px` pixels per em.
    /// Returns fontdue metrics and coverage bytes.
    pub fn rasterize(&self, name: &str, px: f32) -> Option<(fontdue::Metrics, Vec<u8>)> {
        let text = crate::lumex_ui_library::material_icon_text(name);
        let glyph = self.glyph_for_name(&text)?;
        Some(self.font.rasterize_indexed(glyph, px))
    }
}

/// Finds a table in a TrueType (sfnt) file by tag.
fn sfnt_table<'a>(ttf: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let num_tables = u16::from_be_bytes([*ttf.get(4)?, *ttf.get(5)?]) as usize;
    for i in 0..num_tables {
        let record = 12 + 16 * i;
        if ttf.get(record..record + 4)? == tag {
            let off = u32::from_be_bytes(ttf.get(record + 8..record + 12)?.try_into().ok()?) as usize;
            let len = u32::from_be_bytes(ttf.get(record + 12..record + 16)?.try_into().ok()?) as usize;
            return ttf.get(off..off + len);
        }
    }
    None
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?]))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

/// Coverage table: the glyphs of a substitution subtable, in coverage-index order.
fn parse_coverage(data: &[u8], at: usize) -> Option<Vec<u16>> {
    match u16_at(data, at)? {
        1 => {
            let count = u16_at(data, at + 2)? as usize;
            (0..count).map(|i| u16_at(data, at + 4 + 2 * i)).collect()
        }
        2 => {
            let ranges = u16_at(data, at + 2)? as usize;
            let mut glyphs: Vec<u16> = Vec::new();
            for r in 0..ranges {
                let rec = at + 4 + 6 * r;
                let (start, end, start_index) = (u16_at(data, rec)?, u16_at(data, rec + 2)?, u16_at(data, rec + 4)? as usize);
                for (offset, glyph) in (start..=end).enumerate() {
                    let index = start_index + offset;
                    if glyphs.len() <= index {
                        glyphs.resize(index + 1, 0);
                    }
                    glyphs[index] = glyph;
                }
            }
            Some(glyphs)
        }
        _ => None,
    }
}

/// Reads every ligature substitution (GSUB lookup type 4, directly or via type 7).
fn parse_gsub_ligatures(gsub: &[u8]) -> Result<Vec<Ligature>, String> {
    let err = || "malformed GSUB table".to_string();
    let lookup_list = u16_at(gsub, 8).ok_or_else(err)? as usize;
    let lookup_count = u16_at(gsub, lookup_list).ok_or_else(err)? as usize;
    let mut ligatures = Vec::new();
    for i in 0..lookup_count {
        let lookup = lookup_list + u16_at(gsub, lookup_list + 2 + 2 * i).ok_or_else(err)? as usize;
        let lookup_type = u16_at(gsub, lookup).ok_or_else(err)?;
        let subtable_count = u16_at(gsub, lookup + 4).ok_or_else(err)? as usize;
        for j in 0..subtable_count {
            let mut sub = lookup + u16_at(gsub, lookup + 6 + 2 * j).ok_or_else(err)? as usize;
            let mut kind = lookup_type;
            if kind == 7 {
                // Extension: the real subtable type and a 32-bit offset from this record.
                kind = u16_at(gsub, sub + 2).ok_or_else(err)?;
                sub += u32_at(gsub, sub + 4).ok_or_else(err)? as usize;
            }
            if kind != 4 {
                continue;
            }
            parse_ligature_subtable(gsub, sub, &mut ligatures).ok_or_else(err)?;
        }
    }
    Ok(ligatures)
}

fn parse_ligature_subtable(gsub: &[u8], sub: usize, out: &mut Vec<Ligature>) -> Option<()> {
    let coverage = parse_coverage(gsub, sub + u16_at(gsub, sub + 2)? as usize)?;
    let set_count = u16_at(gsub, sub + 4)? as usize;
    for index in 0..set_count.min(coverage.len()) {
        let first = coverage[index];
        let set = sub + u16_at(gsub, sub + 6 + 2 * index)? as usize;
        let lig_count = u16_at(gsub, set)? as usize;
        for k in 0..lig_count {
            let lig = set + u16_at(gsub, set + 2 + 2 * k)? as usize;
            let output = u16_at(gsub, lig)?;
            let comp_count = u16_at(gsub, lig + 2)? as usize; // includes the first glyph
            let mut input = Vec::with_capacity(comp_count);
            input.push(first);
            for c in 0..comp_count.saturating_sub(1) {
                input.push(u16_at(gsub, lig + 4 + 2 * c)?);
            }
            out.push(Ligature { input, output });
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_icon_names_resolve_to_distinct_glyphs() {
        let font = material_icons().expect("bundled Material Icons decode");
        let names = ["menu", "add", "bolt", "undo", "redo", "play_arrow", "smart_toy", "search"];
        let glyphs: Vec<u16> = names
            .iter()
            .map(|n| font.glyph_for_name(n).unwrap_or_else(|| panic!("no glyph for {n}")))
            .collect();
        let unique: std::collections::HashSet<u16> = glyphs.iter().copied().collect();
        assert_eq!(unique.len(), names.len(), "each icon name maps to its own glyph");
    }

    /// Every icon name the Lumex IDE uses must draw.
    #[test]
    fn ide_icon_names_all_resolve() {
        let font = material_icons().expect("bundled Material Icons decode");
        let names = [
            "open_in_new", "folder_open", "search", "call_split", "play_arrow", "phone_android",
            "smart_toy", "extension", "school", "settings", "view_list", "grid_view", "note_add",
            "create_new_folder", "delete_outline", "unfold_less", "unfold_more", "folder",
            "expand_more", "article", "layers", "storage", "hub", "security", "undo", "redo",
            "zoom_out", "zoom_in", "bar_chart", "key", "auto_awesome", "mic", "tablet_android",
            "desktop_windows", "language", "power_settings_new", "stop", "refresh", "bolt",
            "circle", "menu", "add", "developer_board", "cloud_upload", "usb", "check_circle",
        ];
        let missing: Vec<&str> = names
            .iter()
            .copied()
            .filter(|n| font.glyph_for_name(&crate::lumex_ui_library::material_icon_text(n)).is_none())
            .collect();
        assert!(missing.is_empty(), "icon names without a glyph: {missing:?}");
    }

    #[test]
    fn unknown_names_have_no_glyph() {
        let font = material_icons().expect("bundled Material Icons decode");
        assert_eq!(font.glyph_for_name("not_an_icon_name_xyz"), None);
    }

    /// Diagnostic: draws the sample icons to PNG for visual inspection.
    #[test]
    #[ignore]
    fn render_icon_sheet() {
        let font = material_icons().expect("bundled Material Icons decode");
        let names = [
            "menu", "add", "bolt", "undo", "redo", "play_arrow", "smart_toy", "search",
            "settings", "home", "folder", "terminal", "close", "check", "delete", "edit",
            "refresh", "visibility", "cloud_upload", "usb", "phone_android", "developer_board",
            "storage", "circle", "code", "play_circle", "ten_k", "zoom_in",
        ];
        let cell = 64usize;
        let cols = 8usize;
        let rows = names.len().div_ceil(cols);
        let mut pix = tiny_skia::Pixmap::new((cell * cols) as u32, (cell * rows) as u32).unwrap();
        pix.fill(tiny_skia::Color::WHITE);
        for (i, name) in names.iter().enumerate() {
            let Some((m, coverage)) = font.rasterize(name, 40.0) else { continue };
            let (ox, oy) = ((i % cols) * cell, (i / cols) * cell);
            for y in 0..m.height {
                for x in 0..m.width {
                    let c = coverage[y * m.width + x];
                    let px = ox as i32 + 12 + m.xmin + x as i32;
                    let py = oy as i32 + 48 - m.height as i32 - m.ymin + y as i32;
                    if px < 0 || py < 0 || px >= pix.width() as i32 || py >= pix.height() as i32 {
                        continue;
                    }
                    let idx = py as usize * pix.width() as usize + px as usize;
                    let v = 255 - c;
                    pix.pixels_mut()[idx] = tiny_skia::PremultipliedColorU8::from_rgba(v, v, v, 255).unwrap();
                }
            }
        }
        let dir = std::env::var("LUMEX_ICON_SAMPLE_DIR").unwrap_or_else(|_| ".".into());
        let path = format!("{dir}/icon_sheet.png");
        pix.save_png(&path).expect("write icon sheet");
        eprintln!("wrote {path}");
    }
}
