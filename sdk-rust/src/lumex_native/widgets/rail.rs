//! `NavigationRail`: a vertical column of destinations, for wide layouts.
//!
//! Props: `labels` and `icons` (comma-separated, one per destination), `selectedIndex` (0),
//! `width` (default 80), `backgroundColor`. Event `onDestinationSelected` gets the chosen index as
//! payload `value`; tapping the selected destination sends nothing. The rail is as tall as its
//! destinations; place it in a `Row` beside the content.

use super::*;

const RAIL_W: f32 = 80.0;
const CELL_H: f32 = 56.0;
const PILL_W: f32 = 56.0;
const PILL_H: f32 = 32.0;
const ICON: f32 = 24.0;
const RAIL_LABEL: f32 = 12.0;
const RAIL_PAD: f32 = 12.0;

fn selected(node: &UiNode) -> usize {
    let count = destinations(node).len();
    let index = num(node.props.get("selectedIndex")).unwrap_or(0.0).max(0.0) as usize;
    index.min(count.saturating_sub(1))
}

pub fn measure(node: &UiNode) -> (f32, f32) {
    let count = destinations(node).len() as f32;
    (length(node.props.get("width")).unwrap_or(RAIL_W), 2.0 * RAIL_PAD + CELL_H * count)
}

/// The destination under `y`, in rows from the top of the rail.
fn destination_at_y(node: &UiNode, frame: Frame, y: f32) -> Option<usize> {
    let count = destinations(node).len();
    if count == 0 {
        return None;
    }
    let index = ((y - frame.y - RAIL_PAD) / CELL_H).floor();
    if index < 0.0 {
        return None;
    }
    Some((index as usize).min(count - 1))
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let fill = p.node.props.get("backgroundColor").and_then(rgb_of).unwrap_or(palette::SURFACE);
    kit::fill_rounded(pixmap, Bounds { x: f.x, y: f.y, w: f.w, h: f.h }, 0.0, tone(fill, d), 255, clip);
    let items = destinations(p.node);
    if items.is_empty() {
        return;
    }
    let active = selected(p.node);
    let cx = f.x + f.w / 2.0;
    for (i, (text, icon)) in items.iter().enumerate() {
        let top = f.y + RAIL_PAD + CELL_H * i as f32;
        let on = i == active;
        let icon_y = top + 8.0;
        if on {
            let pill = Bounds { x: cx - PILL_W / 2.0, y: icon_y, w: PILL_W, h: PILL_H };
            kit::fill_rounded(pixmap, pill, PILL_H / 2.0, tone(kit::mix(palette::PRIMARY, palette::SURFACE, 0.75), d), 255, clip);
        }
        let color = tone(if on { palette::ON_SURFACE } else { palette::ON_SURFACE_MUTED }, d);
        let glyph = Frame { x: cx - ICON / 2.0, y: icon_y + (PILL_H - ICON) / 2.0, w: ICON, h: ICON, depth: f.depth };
        draw_glyph(pixmap, icon, glyph, color, p.clip);
        if !text.is_empty() {
            let (tw, _) = text_size(text, RAIL_LABEL);
            label(pixmap, font, text, cx - tw / 2.0, top + 8.0 + PILL_H + 8.0, RAIL_LABEL, Weight::Medium, p.clip, color);
        }
    }
}

/// A tap on a destination: reports its index unless it is already selected.
pub fn press(node: &UiNode, frame: Frame, y: f32) -> Option<(String, BTreeMap<String, String>)> {
    let index = destination_at_y(node, frame, y)?;
    if index == selected(node) {
        return None;
    }
    let handler = handler_of(node, "onDestinationSelected")?;
    Some((handler, BTreeMap::from([("value".to_string(), index.to_string())])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::{layout, widgets::value_event};

    fn rail(selected_index: i64) -> UiNode {
        UiNode::new("NavigationRail")
            .prop("labels", PropValue::Str("Home,Search,Saved".into()))
            .prop("icons", PropValue::Str("home,search,bookmark".into()))
            .prop("selectedIndex", PropValue::Int(selected_index))
            .event("onDestinationSelected", "goTo")
    }

    #[test]
    fn tapping_another_destination_reports_its_row() {
        let node = rail(0);
        let frame = Frame { x: 0.0, y: 0.0, w: 80.0, h: 200.0, depth: 0 };
        let (handler, payload) = press(&node, frame, RAIL_PAD + CELL_H * 2.0 + 10.0).expect("third row");
        assert_eq!(handler, "goTo");
        assert_eq!(payload["value"], "2");
    }

    #[test]
    fn the_selected_destination_sends_nothing() {
        let node = rail(1);
        let frame = Frame { x: 0.0, y: 0.0, w: 80.0, h: 200.0, depth: 0 };
        assert!(press(&node, frame, RAIL_PAD + CELL_H + 10.0).is_none());
    }

    #[test]
    fn rail_is_as_tall_as_its_destinations_and_routes_through_value_events() {
        let root = rail(0);
        let (w, h) = measure(&root);
        assert_eq!(w, RAIL_W);
        assert_eq!(h, 2.0 * RAIL_PAD + CELL_H * 3.0);
        let placed = layout(&root, 200.0, 400.0);
        let p = placed.iter().find(|p| p.node.kind == "NavigationRail").expect("laid out");
        let y = p.frame.y + RAIL_PAD + CELL_H * 1.0 + 5.0;
        let (handler, payload) = value_event(&placed, p.frame.x + 10.0, y).expect("event");
        assert_eq!(handler, "goTo");
        assert_eq!(payload["value"], "1");
    }
}
