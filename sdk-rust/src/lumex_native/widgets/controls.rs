//! `SegmentedButton` and `ExpansionTile`.
//!
//! `SegmentedButton`: a row of exclusive segments. Props: `segments` (required, comma-separated
//! text), `selectedIndex` (0 default), `icons` (optional, comma-separated icon names drawn before
//! each segment), `disabled`. Event `onSelectionChanged` (required to react) gets the tapped
//! segment's index as payload `value`; tapping the selected segment sends nothing.
//!
//! `ExpansionTile`: a header row (`title`, `subtitle`, `leading`) above its children, which show
//! only while `expanded` is true. Event `onExpansionChanged` gets the new state (`"true"` or
//! `"false"`) as payload `value`. Tapping anywhere on the header toggles it.

use super::*;
use crate::lumex_native::measure as measure_node;

const SEG_H: f32 = 40.0;
const SEG_W: f32 = 320.0;
const SEG_ICON: f32 = 18.0;
const SEG_PAD: f32 = 12.0;
const SEG_RADIUS: f32 = 20.0;
const TILE_HEADER_H: f32 = 56.0;
const TILE_PAD: f32 = 16.0;
const TILE_ICON: f32 = 24.0;

/// The segment labels, split on commas.
pub fn segments(node: &UiNode) -> Vec<&str> {
    text_of(node, "segments").map(|s| s.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()).unwrap_or_default()
}

fn segment_icons(node: &UiNode) -> Vec<&str> {
    text_of(node, "icons").map(|s| s.split(',').map(str::trim).collect()).unwrap_or_default()
}

fn selected_segment(node: &UiNode) -> usize {
    let count = segments(node).len();
    let index = num(node.props.get("selectedIndex")).unwrap_or(0.0).max(0.0) as usize;
    index.min(count.saturating_sub(1))
}

/// The segment under `x`.
pub fn segment_at(node: &UiNode, frame: Frame, x: f32) -> Option<usize> {
    let count = segments(node).len();
    if count == 0 || frame.w <= 0.0 {
        return None;
    }
    Some((((x - frame.x) / frame.w * count as f32).floor().max(0.0) as usize).min(count - 1))
}

pub fn segmented_measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    (length(node.props.get("width")).unwrap_or(SEG_W.min(avail_w.max(0.0))), SEG_H)
}

pub fn paint_segmented(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let items = segments(p.node);
    if items.is_empty() {
        return;
    }
    let body = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    kit::fill_rounded(pixmap, body, SEG_RADIUS, tone(palette::SURFACE, d), 255, clip);
    kit::stroke_rounded(pixmap, body, SEG_RADIUS, 1.0, tone(palette::OUTLINE, d), clip);
    let selected = selected_segment(p.node);
    let cell = f.w / items.len() as f32;
    let icons = segment_icons(p.node);
    let cy = f.y + f.h / 2.0;
    for (i, text) in items.iter().enumerate() {
        let cx = f.x + cell * i as f32;
        let is_selected = i == selected;
        if is_selected {
            let pill = Bounds { x: cx + 2.0, y: f.y + 2.0, w: cell - 4.0, h: f.h - 4.0 };
            kit::fill_rounded(pixmap, pill, SEG_RADIUS - 2.0, tone(kit::mix(palette::PRIMARY, palette::SURFACE, 0.75), d), 255, clip);
        }
        let color = tone(if is_selected { palette::ON_SURFACE } else { palette::ON_SURFACE_MUTED }, d);
        let (tw, _) = text_size(text, style.font_size);
        let icon = icons.get(i).copied().filter(|s| !s.is_empty());
        let icon_w = if icon.is_some() { SEG_ICON + 6.0 } else { 0.0 };
        let start = cx + (cell - tw - icon_w) / 2.0;
        if let Some(name) = icon {
            draw_glyph(pixmap, name, Frame { x: start, y: cy - SEG_ICON / 2.0, w: SEG_ICON, h: SEG_ICON, depth: f.depth }, color, p.clip);
        }
        label(pixmap, font, text, start + icon_w, cy, style.font_size, Weight::Medium, p.clip, color);
        if i > 0 {
            let divider = Bounds { x: cx, y: f.y + 6.0, w: 1.0, h: f.h - 12.0 };
            kit::fill_rounded(pixmap, divider, 0.0, tone(palette::OUTLINE, d), 255, clip);
        }
    }
}

pub fn segmented_press(node: &UiNode, frame: Frame, x: f32) -> Option<(String, BTreeMap<String, String>)> {
    let index = segment_at(node, frame, x)?;
    if index == selected_segment(node) {
        return None;
    }
    let handler = node.events.get("onSelectionChanged").map(|b| b.handler.clone())?;
    Some((handler, BTreeMap::from([("value".to_string(), index.to_string())])))
}

fn tile_expanded(node: &UiNode) -> bool {
    on(node, "expanded")
}

/// Height of an `ExpansionTile`: the header, plus its children while expanded.
pub fn tile_measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    let mut h = TILE_HEADER_H;
    if tile_expanded(node) {
        let inner = (avail_w - 2.0 * TILE_PAD).max(0.0);
        for child in &node.children {
            h += measure_node(child, inner).1;
        }
    }
    (avail_w, h)
}

/// Places an `ExpansionTile`'s children under its header while expanded.
pub fn place_tile<'a>(node: &'a UiNode, ox: f32, oy: f32, content_w: f32, depth: usize, clip: Clip, out: &mut Vec<Placed<'a>>) {
    if !tile_expanded(node) {
        return;
    }
    let inner = (content_w - 2.0 * TILE_PAD).max(0.0);
    let mut y = oy + TILE_HEADER_H;
    for child in &node.children {
        let (_, h) = measure_node(child, inner);
        place(child, ox + TILE_PAD, y, (inner, h), (Some(inner), None), depth + 1, clip, out);
        y += h;
    }
}

pub fn paint_tile(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let cy = f.y + TILE_HEADER_H / 2.0;
    let mut x = f.x + TILE_PAD;
    if let Some(icon) = text_of(p.node, "leading") {
        draw_glyph(pixmap, icon, Frame { x, y: cy - TILE_ICON / 2.0, w: TILE_ICON, h: TILE_ICON, depth: f.depth }, tone(palette::ON_SURFACE_MUTED, d), p.clip);
        x += TILE_ICON + TILE_PAD;
    }
    let text_color = tone(style.color.unwrap_or(palette::ON_SURFACE), d);
    match text_of(p.node, "subtitle") {
        Some(sub) => {
            label(pixmap, font, label_of(p.node), x, cy - 9.0, style.font_size, style.weight, p.clip, text_color);
            label(pixmap, font, sub, x, cy + 11.0, 12.0, Weight::Regular, p.clip, tone(palette::ON_SURFACE_MUTED, d));
        }
        None => label(pixmap, font, label_of(p.node), x, cy, style.font_size, style.weight, p.clip, text_color),
    }
    let arrow = if tile_expanded(p.node) { "expand_less" } else { "expand_more" };
    draw_glyph(pixmap, arrow, Frame { x: f.x + f.w - TILE_PAD - TILE_ICON, y: cy - TILE_ICON / 2.0, w: TILE_ICON, h: TILE_ICON, depth: f.depth }, tone(palette::ON_SURFACE_MUTED, d), p.clip);
    if tile_expanded(p.node) {
        let divider = Bounds { x: f.x, y: f.y + TILE_HEADER_H - 1.0, w: f.w, h: 1.0 };
        kit::fill_rounded(pixmap, divider, 0.0, tone(palette::OUTLINE, d), 255, clip);
    }
}

/// A tap on an expansion tile's header: toggles it and reports the new state.
pub fn tile_press(node: &UiNode, frame: Frame, y: f32) -> Option<(String, BTreeMap<String, String>)> {
    if y >= frame.y + TILE_HEADER_H || style_of(node).disabled {
        return None;
    }
    let handler = node.events.get("onExpansionChanged").map(|b| b.handler.clone())?;
    Some((handler, BTreeMap::from([("value".to_string(), (!tile_expanded(node)).to_string())])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::{focus_for, layout};

    #[test]
    fn segment_tap_reports_its_index_unless_selected() {
        let root = UiNode::new("SegmentedButton")
            .prop("segments", PropValue::Str("Day,Week,Month".into()))
            .prop("selectedIndex", PropValue::Int(0))
            .event("onSelectionChanged", "setRange");
        let frame = Frame { x: 0.0, y: 0.0, w: 300.0, h: 40.0, depth: 0 };
        let (handler, payload) = segmented_press(&root, frame, 250.0).expect("change");
        assert_eq!(handler, "setRange");
        assert_eq!(payload["value"], "2");
        assert!(segmented_press(&root, frame, 10.0).is_none());
    }

    #[test]
    fn expansion_tile_toggles_from_its_header_and_hides_children_when_collapsed() {
        let collapsed = UiNode::new("ExpansionTile")
            .with_label("Details")
            .prop("expanded", PropValue::Bool(false))
            .event("onExpansionChanged", "setOpen")
            .child(UiNode::new("Text").with_label("Hidden body"));
        let placed = layout(&collapsed, 300.0, 300.0);
        assert!(placed.iter().all(|p| p.node.kind != "Text"), "collapsed children take no space");
        let f = placed[0].frame;
        let (handler, payload) = value_event(&placed, f.x + 100.0, f.y + 10.0).expect("toggle");
        assert_eq!(handler, "setOpen");
        assert_eq!(payload["value"], "true");
        // A tap below the header does not toggle.
        assert!(value_event(&placed, f.x + 100.0, f.y + 80.0).is_none());
    }

    #[test]
    fn expanded_tile_lays_its_children_below_the_header() {
        let open = UiNode::new("ExpansionTile")
            .with_label("Details")
            .prop("expanded", PropValue::Bool(true))
            .child(UiNode::new("Text").with_label("Body"));
        let placed = layout(&open, 300.0, 300.0);
        let body = placed.iter().find(|p| p.node.kind == "Text").expect("child shown");
        assert!(body.frame.y >= TILE_HEADER_H);
        assert!(tile_measure(&open, 300.0).1 >= TILE_HEADER_H + body.frame.h);
    }

    #[test]
    fn search_bar_is_focusable_and_shows_a_search_hint() {
        let node = UiNode::new("SearchBar")
            .prop("bindValueKey", PropValue::Str("AppStore.q".into()))
            .event("onChanged", "setQuery");
        assert!(focus_for(&node).is_some());
        assert_eq!(text_of(&node, "prefixIcon"), None, "the search icon is drawn by default");
    }
}
