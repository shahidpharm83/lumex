//! `BottomSheet`: a panel that rises from the bottom of a `Stack` overlay over a scrim.
//!
//! Props: `height` (default: as tall as its children, up to the screen), `backgroundColor`,
//! `showDragHandle` (default true), `barrierDismissible` (default true; a tap on the scrim fires
//! `onDismiss` when it is on). Children stack vertically inside the sheet, with 16px padding.
//! Place it last in a `Stack` so it covers the content behind it. Dragging the sheet down to
//! dismiss is not implemented: close it from a handler that sets `hidden`.

use super::*;
use crate::lumex_native::measure as measure_node;

const SHEET_PAD: f32 = 16.0;
const SHEET_RADIUS: f32 = 28.0;
const HANDLE_W: f32 = 32.0;
const HANDLE_H: f32 = 4.0;
const HANDLE_TOP: f32 = 8.0;
const HANDLE_BLOCK: f32 = 24.0;
const SCRIM_ALPHA: u8 = 140;
const ELEVATION: f32 = 8.0;

fn shows_handle(node: &UiNode) -> bool {
    !matches!(node.props.get("showDragHandle"), Some(PropValue::Bool(false)))
}

/// The sheet's rectangle inside its full-screen frame: full width, bottom-aligned.
pub fn sheet_card(node: &UiNode, frame: Frame) -> Frame {
    let handle = if shows_handle(node) { HANDLE_BLOCK } else { 0.0 };
    let content: f32 = node.children.iter().map(|c| measure_node(c, frame.w - 2.0 * SHEET_PAD).1).sum();
    let natural = 2.0 * SHEET_PAD + handle + content;
    let h = length(node.props.get("height")).unwrap_or(natural).clamp(0.0, frame.h);
    Frame { x: frame.x, y: frame.y + frame.h - h, w: frame.w, h, depth: frame.depth }
}

/// The overlay card of a modal (dialog or bottom sheet), for hit testing.
pub fn overlay_card(node: &UiNode, frame: Frame) -> Frame {
    match node.kind.as_str() {
        "BottomSheet" => sheet_card(node, frame),
        _ => super::dialog_card(node, frame),
    }
}

/// Places the sheet's children stacked under its drag handle.
pub fn place_sheet<'a>(node: &'a UiNode, frame: Frame, depth: usize, clip: Clip, out: &mut Vec<Placed<'a>>) {
    let card = sheet_card(node, frame);
    let inner_w = (card.w - 2.0 * SHEET_PAD).max(0.0);
    let mut y = card.y + SHEET_PAD + if shows_handle(node) { HANDLE_BLOCK } else { 0.0 };
    for child in &node.children {
        let (_, h) = measure_node(child, inner_w);
        place(child, card.x + SHEET_PAD, y, (inner_w, h), (Some(inner_w), None), depth + 1, clip, out);
        y += h;
    }
}

pub fn paint_sheet(pixmap: &mut Pixmap, p: &Placed<'_>) {
    let style = style_of(p.node);
    let clip = clip_rect(p.clip);
    let f = p.frame;
    kit::fill_rounded(pixmap, Bounds { x: f.x, y: f.y, w: f.w, h: f.h }, 0.0, (0, 0, 0), SCRIM_ALPHA, clip);
    let card = sheet_card(p.node, f);
    let fill = style.background.unwrap_or(palette::SURFACE);
    // The sheet's bottom corners are rounded too, but they sit below the window, so the body
    // is drawn taller than the card by one radius.
    let body = Bounds { x: card.x, y: card.y, w: card.w, h: card.h + SHEET_RADIUS };
    kit::shadow(pixmap, body, SHEET_RADIUS, ELEVATION, clip);
    kit::fill_rounded(pixmap, body, SHEET_RADIUS, fill, 255, clip);
    if shows_handle(p.node) {
        let handle = Bounds { x: card.x + (card.w - HANDLE_W) / 2.0, y: card.y + HANDLE_TOP, w: HANDLE_W, h: HANDLE_H };
        kit::fill_rounded(pixmap, handle, HANDLE_H / 2.0, palette::OUTLINE, 255, clip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::{hit_test, layout};

    fn sheet_over_button() -> UiNode {
        UiNode::new("Stack")
            .child(UiNode::new("Button").with_label("Behind").event("onTap", "behind"))
            .child(
                UiNode::new("BottomSheet")
                    .prop("height", PropValue::Int(200))
                    .event("onDismiss", "close")
                    .child(UiNode::new("Text").with_label("Share")),
            )
    }

    #[test]
    fn sheet_sits_at_the_bottom_with_its_requested_height() {
        let root = sheet_over_button();
        let placed = layout(&root, 300.0, 500.0);
        let overlay = placed.iter().find(|p| p.node.kind == "BottomSheet").expect("sheet");
        let sheet = sheet_card(overlay.node, overlay.frame);
        assert_eq!(sheet.h, 200.0);
        assert_eq!(sheet.y + sheet.h, 500.0);
        let text = placed.iter().find(|p| p.node.kind == "Text").expect("child");
        assert!(text.frame.y >= sheet.y + SHEET_PAD + HANDLE_BLOCK);
    }

    #[test]
    fn scrim_dismisses_and_the_sheet_blocks_taps_behind_it() {
        let root = sheet_over_button();
        let placed = layout(&root, 300.0, 500.0);
        // The button is above the sheet's top edge, so it is behind the scrim.
        assert_eq!(hit_test(&placed, 5.0, 5.0), Some("close"));
        // Inside the sheet, below its children, nothing is hit.
        assert_eq!(hit_test(&placed, 150.0, 480.0), None);
    }
}
