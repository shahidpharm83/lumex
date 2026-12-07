//! `ToggleButtons`: a row of cells where each one toggles on its own, unlike `SegmentedButton`.
//!
//! Props: `labels` (required, comma-separated), `isSelected` (comma-separated `true`/`false`, one
//! per label; missing entries are off), `icons` (optional, comma-separated icon names drawn before
//! each label), `disabled`. Event `onPressed` gets the tapped cell's index as payload `value`; the
//! app flips that cell's entry in `isSelected`. Every tap sends the event, selected or not.

use super::*;

const CELL_H: f32 = 40.0;
const CELL_W: f32 = 320.0;
const CELL_ICON: f32 = 18.0;
const CELL_RADIUS: f32 = 20.0;

fn labels(node: &UiNode) -> Vec<&str> {
    text_of(node, "labels").map(|s| s.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()).unwrap_or_default()
}

fn icons(node: &UiNode) -> Vec<&str> {
    text_of(node, "icons").map(|s| s.split(',').map(str::trim).collect()).unwrap_or_default()
}

fn selected(node: &UiNode, index: usize) -> bool {
    text_of(node, "isSelected").and_then(|s| s.split(',').nth(index)).map(|v| v.trim() == "true").unwrap_or(false)
}

/// The cell under `x`.
fn cell_at(node: &UiNode, frame: Frame, x: f32) -> Option<usize> {
    let count = labels(node).len();
    if count == 0 || frame.w <= 0.0 {
        return None;
    }
    Some((((x - frame.x) / frame.w * count as f32).floor().max(0.0) as usize).min(count - 1))
}

pub fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    (length(node.props.get("width")).unwrap_or(CELL_W.min(avail_w.max(0.0))), CELL_H)
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let items = labels(p.node);
    if items.is_empty() {
        return;
    }
    let body = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    kit::fill_rounded(pixmap, body, CELL_RADIUS, tone(palette::SURFACE, d), 255, clip);
    kit::stroke_rounded(pixmap, body, CELL_RADIUS, 1.0, tone(palette::OUTLINE, d), clip);
    let cell = f.w / items.len() as f32;
    let icon_names = icons(p.node);
    let cy = f.y + f.h / 2.0;
    for (i, text) in items.iter().enumerate() {
        let cx = f.x + cell * i as f32;
        let on = selected(p.node, i);
        if on {
            let fill = Bounds { x: cx + 2.0, y: f.y + 2.0, w: cell - 4.0, h: f.h - 4.0 };
            kit::fill_rounded(pixmap, fill, CELL_RADIUS - 2.0, tone(kit::mix(palette::PRIMARY, palette::SURFACE, 0.75), d), 255, clip);
        }
        let color = tone(if on { palette::PRIMARY } else { palette::ON_SURFACE }, d);
        let (tw, _) = text_size(text, style.font_size);
        let icon = icon_names.get(i).copied().filter(|s| !s.is_empty());
        let icon_w = if icon.is_some() { CELL_ICON + 6.0 } else { 0.0 };
        let start = cx + (cell - tw - icon_w) / 2.0;
        if let Some(name) = icon {
            draw_glyph(pixmap, name, Frame { x: start, y: cy - CELL_ICON / 2.0, w: CELL_ICON, h: CELL_ICON, depth: f.depth }, color, p.clip);
        }
        label(pixmap, font, text, start + icon_w, cy, style.font_size, Weight::Medium, p.clip, color);
        if i > 0 {
            let divider = Bounds { x: cx, y: f.y + 6.0, w: 1.0, h: f.h - 12.0 };
            kit::fill_rounded(pixmap, divider, 0.0, tone(palette::OUTLINE, d), 255, clip);
        }
    }
}

/// A tap on a cell: reports its index. Every tap is reported.
pub fn press(node: &UiNode, frame: Frame, x: f32) -> Option<(String, BTreeMap<String, String>)> {
    let index = cell_at(node, frame, x)?;
    let handler = handler_of(node, "onPressed")?;
    Some((handler, BTreeMap::from([("value".to_string(), index.to_string())])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::layout;
    use crate::lumex_native::widgets::value_event;

    fn toggles(flags: &str) -> UiNode {
        UiNode::new("ToggleButtons")
            .prop("labels", PropValue::Str("Bold,Italic,Underline".into()))
            .prop("isSelected", PropValue::Str(flags.into()))
            .event("onPressed", "toggleStyle")
    }

    #[test]
    fn each_tap_reports_its_cell_even_when_selected() {
        let node = toggles("true,false,false");
        let frame = Frame { x: 0.0, y: 0.0, w: 300.0, h: 40.0, depth: 0 };
        let (handler, first) = press(&node, frame, 10.0).expect("selected cell still reports");
        assert_eq!(handler, "toggleStyle");
        assert_eq!(first["value"], "0");
        assert_eq!(press(&node, frame, 250.0).expect("third cell")
            .1["value"], "2");
    }

    #[test]
    fn selection_is_read_per_cell_and_missing_entries_are_off() {
        let node = toggles("false,true");
        assert!(!selected(&node, 0));
        assert!(selected(&node, 1));
        assert!(!selected(&node, 2));
    }

    #[test]
    fn toggle_buttons_route_taps_through_value_events() {
        let root = toggles("false,false,true");
        let placed = layout(&root, 400.0, 200.0);
        let p = placed.iter().find(|p| p.node.kind == "ToggleButtons").expect("laid out");
        let (handler, payload) = value_event(&placed, p.frame.x + p.frame.w * 0.5, p.frame.y + 5.0).expect("event");
        assert_eq!(handler, "toggleStyle");
        assert_eq!(payload["value"], "1");
    }
}
