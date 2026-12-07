//! `DropdownMenu`: a field showing the selected item with a menu of `items` below it.
//!
//! Props: `items` (required, comma-separated), `selected` (the current item's text), `hintText`
//! (shown when nothing is selected), `width` (default 200), `disabled`. Event `onSelected`
//! (required to react) gets the chosen item's text as payload `value`. `onChanged` is used when
//! `onSelected` is not set.
//!
//! The open state is kept by the renderer under the node's `widgetId`, so a node without one
//! opens and closes but cannot be reopened after a redraw; give every dropdown a `widgetId`.
//! The open menu is painted by its own node, so it sits above nodes painted before it.

use super::*;
use std::cell::RefCell;

const FIELD_H: f32 = 40.0;
const FIELD_W: f32 = 200.0;
const ITEM_H: f32 = 36.0;
const MENU_PAD: f32 = 12.0;
const MENU_ELEVATION: f32 = 6.0;
const MENU_RADIUS: f32 = 6.0;
const ARROW_SIZE: f32 = 20.0;

thread_local! {
    static OPEN: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The menu's `items`, split on commas.
pub fn items_of(node: &UiNode) -> Vec<&str> {
    text_of(node, "items").map(|s| s.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()).unwrap_or_default()
}

fn is_open(node: &UiNode) -> bool {
    match text_of(node, "widgetId") {
        Some(id) => OPEN.with(|o| o.borrow().as_deref() == Some(id)),
        None => false,
    }
}

fn set_open(node: &UiNode, open: bool) {
    let Some(id) = text_of(node, "widgetId") else { return };
    OPEN.with(|o| {
        let mut current = o.borrow_mut();
        if open {
            *current = Some(id.to_string());
        } else if current.as_deref() == Some(id) {
            *current = None;
        }
    });
}

pub fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    if node.kind == "MenuAnchor" {
        return anchor_measure(node);
    }
    let w = length(node.props.get("width")).unwrap_or(FIELD_W.min(avail_w.max(0.0)));
    (w, FIELD_H)
}

/// The menu's rectangle under its field, when the menu is open.
fn menu_frame(node: &UiNode, field: Frame) -> Frame {
    Frame { x: field.x, y: field.y + field.h, w: field.w, h: ITEM_H * items_of(node).len() as f32 + MENU_PAD, depth: field.depth }
}

fn item_rect(field: Frame, index: usize) -> (f32, f32, f32, f32) {
    (field.x, field.y + field.h + MENU_PAD / 2.0 + ITEM_H * index as f32, field.w, ITEM_H)
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    if p.node.kind == "MenuAnchor" {
        return paint_anchor(pixmap, p, font);
    }
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let field = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    kit::fill_rounded(pixmap, field, 6.0, tone(palette::INPUT, d), 255, clip);
    kit::stroke_rounded(pixmap, field, 6.0, 1.0, tone(palette::OUTLINE, d), clip);
    let cy = f.y + f.h / 2.0;
    let selected = text_of(p.node, "selected");
    let (shown, color) = match selected {
        Some(text) => (text, style.color.unwrap_or(palette::ON_SURFACE)),
        None => (text_of(p.node, "hintText").unwrap_or(""), palette::PLACEHOLDER),
    };
    label(pixmap, font, shown, f.x + 12.0, cy, style.font_size, style.weight, p.clip, tone(color, d));
    let arrow = if is_open(p.node) { "arrow_drop_up" } else { "arrow_drop_down" };
    let glyph = Frame { x: f.x + f.w - ARROW_SIZE - 8.0, y: cy - ARROW_SIZE / 2.0, w: ARROW_SIZE, h: ARROW_SIZE, depth: f.depth };
    draw_glyph(pixmap, arrow, glyph, tone(palette::ON_SURFACE_MUTED, d), p.clip);
    if !is_open(p.node) || d {
        return;
    }
    // The menu covers the whole window so it can extend past the node's own clip box.
    let window = ClipRect { x0: 0.0, y0: 0.0, x1: pixmap.width() as f32, y1: pixmap.height() as f32 };
    let window_clip = Clip { x0: 0.0, y0: 0.0, x1: window.x1, y1: window.y1, rx: f32::INFINITY, ry: f32::INFINITY };
    let items = items_of(p.node);
    let menu = menu_frame(p.node, f);
    let body = Bounds { x: menu.x, y: menu.y, w: menu.w, h: menu.h };
    kit::shadow(pixmap, body, MENU_RADIUS, MENU_ELEVATION, window);
    kit::fill_rounded(pixmap, body, MENU_RADIUS, palette::SURFACE_HIGH, 255, window);
    for (i, item) in items.iter().enumerate() {
        let (x, y, w, h) = item_rect(f, i);
        let is_selected = selected == Some(*item);
        if is_selected {
            let row = Bounds { x, y, w, h };
            kit::fill_rounded(pixmap, row, 0.0, kit::mix(palette::PRIMARY, palette::SURFACE_HIGH, 0.8), 255, window);
        }
        let color = if is_selected { palette::PRIMARY } else { palette::ON_SURFACE };
        label(pixmap, font, item, x + 12.0, y + h / 2.0, style.font_size, style.weight, window_clip, color);
    }
}

/// Handles a press while a dropdown is open, or opens a closed one under the pointer.
/// Returns `Some(event)` when the press was consumed (with the change to dispatch, if any).
pub fn press(placed: &[Placed<'_>], x: f32, y: f32) -> Option<Option<(String, BTreeMap<String, String>)>> {
    // An open menu takes the press first, wherever it lands.
    if let Some(open) = placed.iter().rev().find(|p| is_menu(p.node) && is_open(p.node)) {
        let node = open.node;
        let items = items_of(node);
        for (i, item) in items.iter().enumerate() {
            let (ix, iy, iw, ih) = item_rect(menu_field(node, open.frame), i);
            if x >= ix && x < ix + iw && y >= iy && y < iy + ih {
                set_open(node, false);
                let event = handler_of(node, "onSelected").or_else(|| handler_of(node, "onChanged"));
                return Some(event.map(|h| (h, BTreeMap::from([("value".to_string(), item.to_string())]))));
            }
        }
        set_open(node, false);
        return Some(None);
    }
    let field = placed.iter().rev().find(|p| !p.thumb && is_menu(p.node) && inside(p.frame, p.clip, x, y))?;
    if style_of(field.node).disabled {
        return None;
    }
    set_open(field.node, true);
    Some(None)
}

fn handler_of(node: &UiNode, event: &str) -> Option<String> {
    node.events.get(event).map(|binding| binding.handler.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::layout;

    fn dropdown() -> UiNode {
        UiNode::new("DropdownMenu")
            .prop("widgetId", PropValue::Str("size".into()))
            .prop("items", PropValue::Str("Small,Medium,Large".into()))
            .prop("selected", PropValue::Str("Small".into()))
            .event("onSelected", "pickSize")
    }

    #[test]
    fn tap_opens_then_item_tap_selects_and_closes() {
        let root = dropdown();
        let placed = layout(&root, 300.0, 300.0);
        let field = placed[0].frame;
        // Opening consumes the press and reports no change.
        assert_eq!(press(&placed, field.x + 5.0, field.y + 5.0), Some(None));
        assert!(is_open(&root));
        // The menu's second item sits below the field.
        let (ix, iy, iw, ih) = item_rect(field, 1);
        let outcome = press(&placed, ix + iw / 2.0, iy + ih / 2.0).expect("consumed");
        let (handler, payload) = outcome.expect("selection event");
        assert_eq!(handler, "pickSize");
        assert_eq!(payload["value"], "Medium");
        assert!(!is_open(&root));
    }

    #[test]
    fn tap_outside_open_menu_closes_it_without_a_change() {
        let root = dropdown();
        let placed = layout(&root, 300.0, 300.0);
        let field = placed[0].frame;
        press(&placed, field.x + 5.0, field.y + 5.0);
        assert_eq!(press(&placed, 290.0, 290.0), Some(None));
        assert!(!is_open(&root));
    }

    #[test]
    fn items_split_on_commas() {
        assert_eq!(items_of(&dropdown()), vec!["Small", "Medium", "Large"]);
    }
}

// ---- MenuAnchor: a button that opens a menu of items. Same open state and events as DropdownMenu.

const ANCHOR_H: f32 = 40.0;
const ANCHOR_PAD: f32 = 16.0;
const ANCHOR_MIN_MENU_W: f32 = 180.0;

fn is_menu(node: &UiNode) -> bool {
    matches!(node.kind.as_str(), "DropdownMenu" | "MenuAnchor")
}

/// The width a menu is drawn at: its field, or at least 180px for a menu anchor.
fn menu_field(node: &UiNode, field: Frame) -> Frame {
    if node.kind == "MenuAnchor" {
        Frame { w: field.w.max(ANCHOR_MIN_MENU_W), ..field }
    } else {
        field
    }
}

fn anchor_label(node: &UiNode) -> &str {
    text_of(node, "label").unwrap_or(label_of(node))
}

fn anchor_measure(node: &UiNode) -> (f32, f32) {
    let style = style_of(node);
    let (tw, _) = text_size(anchor_label(node), style.font_size);
    let w = length(node.props.get("width")).unwrap_or(tw + ANCHOR_PAD * 2.0 + ARROW_SIZE);
    (w, ANCHOR_H)
}

pub fn paint_anchor(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let body = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    kit::fill_rounded(pixmap, body, f.h / 2.0, tone(palette::SURFACE_HIGH, d), 255, clip);
    let text = anchor_label(p.node);
    let (tw, _) = text_size(text, style.font_size);
    let cy = f.y + f.h / 2.0;
    label(pixmap, font, text, f.x + ANCHOR_PAD, cy, style.font_size, style.weight, p.clip, tone(style.color.unwrap_or(palette::ON_SURFACE), d));
    let arrow = if is_open(p.node) { "arrow_drop_up" } else { "arrow_drop_down" };
    let glyph = Frame { x: f.x + ANCHOR_PAD + tw + 4.0, y: cy - ARROW_SIZE / 2.0, w: ARROW_SIZE, h: ARROW_SIZE, depth: f.depth };
    draw_glyph(pixmap, arrow, glyph, tone(palette::ON_SURFACE_MUTED, d), p.clip);
    if !is_open(p.node) || d {
        return;
    }
    let window = ClipRect { x0: 0.0, y0: 0.0, x1: pixmap.width() as f32, y1: pixmap.height() as f32 };
    let window_clip = Clip { x0: 0.0, y0: 0.0, x1: window.x1, y1: window.y1, rx: f32::INFINITY, ry: f32::INFINITY };
    let field = menu_field(p.node, f);
    let menu = menu_frame(p.node, field);
    let body = Bounds { x: menu.x, y: menu.y, w: menu.w, h: menu.h };
    kit::shadow(pixmap, body, MENU_RADIUS, MENU_ELEVATION, window);
    kit::fill_rounded(pixmap, body, MENU_RADIUS, palette::SURFACE_HIGH, 255, window);
    for (i, item) in items_of(p.node).iter().enumerate() {
        let (x, y, _, h) = item_rect(field, i);
        label(pixmap, font, item, x + 12.0, y + h / 2.0, style.font_size, style.weight, window_clip, palette::ON_SURFACE);
    }
}

#[cfg(test)]
mod anchor_tests {
    use super::*;
    use crate::lumex_native::layout;

    #[test]
    fn menu_anchor_opens_and_reports_the_chosen_item() {
        let root = UiNode::new("MenuAnchor")
            .prop("widgetId", PropValue::Str("actions".into()))
            .prop("label", PropValue::Str("Actions".into()))
            .prop("items", PropValue::Str("Edit,Copy,Delete".into()))
            .event("onSelected", "runAction");
        let placed = layout(&root, 300.0, 300.0);
        let trigger = placed[0].frame;
        assert_eq!(press(&placed, trigger.x + 5.0, trigger.y + 5.0), Some(None));
        assert!(is_open(&root));
        let menu = menu_field(&root, trigger);
        let (ix, iy, iw, ih) = item_rect(menu, 2);
        let (handler, payload) = press(&placed, ix + iw / 2.0, iy + ih / 2.0).expect("consumed").expect("selection");
        assert_eq!(handler, "runAction");
        assert_eq!(payload["value"], "Delete");
        assert!(!is_open(&root));
    }

    #[test]
    fn menu_anchor_is_at_least_as_wide_as_its_menu() {
        let root = UiNode::new("MenuAnchor").prop("label", PropValue::Str("Go".into()));
        let (w, h) = measure(&root, 300.0);
        assert_eq!(h, ANCHOR_H);
        assert!(w > 0.0);
        assert_eq!(menu_field(&root, Frame { x: 0.0, y: 0.0, w, h, depth: 0 }).w, ANCHOR_MIN_MENU_W.max(w));
    }
}
