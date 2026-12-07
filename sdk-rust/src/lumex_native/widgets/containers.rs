//! Container widgets with named slots: `Scaffold` and `AlertDialog`.
//!
//! Children pick their place with a `slot` prop:
//! - `Scaffold`: `appBar`, `body` (also the default for unslotted children), `bottomNavigationBar`,
//!   `floatingActionButton`, `drawer`, `endDrawer`. Drawers are laid out only while open
//!   (`drawerOpen` / `endDrawerOpen` is true); tapping the scrim outside an open drawer fires
//!   `onDrawerChanged` / `onEndDrawerChanged` with `value` = `"false"`.
//! - `AlertDialog`: `action` for buttons (laid out right-aligned at the bottom); unslotted or
//!   `content` children form the body under the `content` text. Place it in a `Stack` overlay so
//!   it covers the screen. A tap on the scrim fires `onDismiss` unless `barrierDismissible` is false.

use super::*;
use crate::lumex_native::measure as measure_node;

const FAB_MARGIN: f32 = 16.0;
/// Inset of the persistent footer buttons from the scaffold's edges, and the gap between them.
const FOOTER_PAD: f32 = 8.0;
const FOOTER_GAP: f32 = 8.0;
const DRAWER_MAX_W: f32 = 304.0;
const DRAWER_FRACTION: f32 = 0.85;
const SCRIM_ALPHA: u8 = 110;

const DIALOG_PAD: f32 = 24.0;
const DIALOG_MAX_W: f32 = 560.0;
const DIALOG_TITLE_SIZE: f32 = 20.0;
const DIALOG_TITLE_H: f32 = 28.0;
const DIALOG_TEXT_SIZE: f32 = 14.0;
const DIALOG_GAP: f32 = 16.0;
const DIALOG_CHILD_GAP: f32 = 8.0;
const DIALOG_RADIUS: f32 = 28.0;
const DIALOG_SCRIM_ALPHA: u8 = 140;
const DIALOG_ELEVATION: f32 = 6.0;

fn slot_of(node: &UiNode) -> Option<&str> {
    text_prop(node.props.get("slot"))
}

/// Whether the scaffold's end or start drawer is open.
fn drawer_open(node: &UiNode, at_end: bool) -> bool {
    on(node, if at_end { "endDrawerOpen" } else { "drawerOpen" })
}

/// Lays out a `Scaffold`'s slots inside its content box at `(ox, oy)` sized `content`.
///
/// As in Flutter: the app bar is on top and the bottom navigation bar at the bottom; a row of
/// `persistentFooterButtons` (right-aligned) sits above the navigation bar; the body fills the space
/// between, reaching under the app bar with `extendBodyBehindAppBar` and under the bottom bars with
/// `extendBody`; a `bottomSheet` overlays the bottom of the body; the app bar paints over the body.
pub fn place_scaffold<'a>(node: &'a UiNode, ox: f32, oy: f32, content: (f32, f32), depth: usize, clip: Clip, out: &mut Vec<Placed<'a>>) {
    let (cw, ch) = content;
    let mut app_bar = None;
    let mut bottom = None;
    let mut fab = None;
    let mut sheet = None;
    let mut footer: Vec<&'a UiNode> = Vec::new();
    let mut body: Vec<&'a UiNode> = Vec::new();
    for child in &node.children {
        match slot_of(child) {
            Some("appBar") => app_bar = Some(child),
            Some("bottomNavigationBar") => bottom = Some(child),
            Some("floatingActionButton") => fab = Some(child),
            Some("bottomSheet") => sheet = Some(child),
            Some("persistentFooterButtons") => footer.push(child),
            Some("drawer") | Some("endDrawer") => {}
            _ => body.push(child),
        }
    }
    let app_h = app_bar.map_or(0.0, |c| measure_node(c, cw).1);
    let bottom_h = bottom.map_or(0.0, |c| measure_node(c, cw).1);
    let footer_sizes: Vec<(f32, f32)> = footer.iter().map(|c| measure_node(c, cw)).collect();
    let footer_h = footer_sizes.iter().map(|s| s.1).fold(0.0, f32::max).max(0.0);
    let footer_h = if footer.is_empty() { 0.0 } else { footer_h + 2.0 * FOOTER_PAD };
    let body_top = if on(node, "extendBodyBehindAppBar") { oy } else { oy + app_h };
    let body_bottom = if on(node, "extendBody") { oy + ch } else { oy + ch - bottom_h - footer_h };
    let body_h = (body_bottom - body_top).max(0.0);
    // Several body children overlap like a Stack; wrap them in a Column to flow them.
    for child in body {
        place(child, ox, body_top, (cw, body_h), (Some(cw), Some(body_h)), depth + 1, clip, out);
    }
    if !footer.is_empty() {
        let top = oy + ch - bottom_h - footer_h;
        let mut x = ox + cw - FOOTER_PAD;
        for (child, (w, h)) in footer.iter().zip(&footer_sizes).rev() {
            x -= w;
            place(child, x, top + (footer_h - h) / 2.0, (*w, *h), (Some(*w), Some(*h)), depth + 1, clip, out);
            x -= FOOTER_GAP;
        }
    }
    if let Some(child) = sheet {
        let sheet_h = measure_node(child, cw).1.min(body_h);
        let top = oy + ch - bottom_h - footer_h - sheet_h;
        place(child, ox, top, (cw, sheet_h), (Some(cw), Some(sheet_h)), depth + 1, clip, out);
    }
    if let Some(child) = app_bar {
        place(child, ox, oy, (cw, app_h), (Some(cw), Some(app_h)), depth + 1, clip, out);
    }
    if let Some(child) = bottom {
        place(child, ox, oy + ch - bottom_h, (cw, bottom_h), (Some(cw), Some(bottom_h)), depth + 1, clip, out);
    }
    if let Some(child) = fab {
        let (fw, fh) = measure_node(child, cw);
        // The FAB floats above the bottom bars, whether or not the body reaches under them.
        let body_bottom = oy + ch - bottom_h - footer_h;
        let (x, y) = match text_of(node, "floatingActionButtonLocation").unwrap_or("endFloat") {
            "startFloat" => (ox + FAB_MARGIN, body_bottom - fh - FAB_MARGIN),
            "centerFloat" => (ox + (cw - fw) / 2.0, body_bottom - fh - FAB_MARGIN),
            "centerDocked" => (ox + (cw - fw) / 2.0, oy + ch - bottom_h - fh / 2.0),
            "startDocked" => (ox + FAB_MARGIN, oy + ch - bottom_h - fh / 2.0),
            "endDocked" => (ox + cw - fw - FAB_MARGIN, oy + ch - bottom_h - fh / 2.0),
            _ => (ox + cw - fw - FAB_MARGIN, body_bottom - fh - FAB_MARGIN),
        };
        place(child, x, y, (fw, fh), (None, None), depth + 1, clip, out);
    }
    // Open drawers sit above everything else, so they are placed last.
    for at_end in [false, true] {
        let slot = if at_end { "endDrawer" } else { "drawer" };
        let Some(child) = node.children.iter().find(|c| slot_of(c) == Some(slot)) else { continue };
        if !drawer_open(node, at_end) {
            continue;
        }
        let dw = DRAWER_MAX_W.min(cw * DRAWER_FRACTION);
        let x = if at_end { ox + cw - dw } else { ox };
        place(child, x, oy, (dw, ch), (Some(dw), Some(ch)), depth + 1, clip, out);
    }
}

/// Paints a scaffold's scrim behind an open drawer. Its children are painted after it.
pub fn paint_scaffold(pixmap: &mut Pixmap, p: &Placed<'_>) {
    if drawer_open(p.node, false) || drawer_open(p.node, true) {
        let f = p.frame;
        let bounds = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
        kit::fill_rounded(pixmap, bounds, 0.0, (0, 0, 0), SCRIM_ALPHA, clip_rect(p.clip));
    }
}

/// A tap outside an open drawer: `Some(event)` while a drawer is open, where `event` is the
/// change handler to run (if any). Taps inside the drawer return `None` and act normally.
pub fn drawer_scrim_hit(placed: &[Placed<'_>], x: f32, y: f32) -> Option<Option<(String, BTreeMap<String, String>)>> {
    for scaffold in placed.iter().rev() {
        if scaffold.thumb || scaffold.node.kind != "Scaffold" || !inside(scaffold.frame, scaffold.clip, x, y) {
            continue;
        }
        for at_end in [false, true] {
            if !drawer_open(scaffold.node, at_end) {
                continue;
            }
            let slot = if at_end { "endDrawer" } else { "drawer" };
            let event = if at_end { "onEndDrawerChanged" } else { "onDrawerChanged" };
            let Some(child) = scaffold.node.children.iter().find(|c| slot_of(c) == Some(slot)) else { continue };
            let inside_drawer = placed.iter().find(|q| std::ptr::eq(q.node, child)).is_some_and(|q| inside(q.frame, q.clip, x, y));
            if inside_drawer {
                return None;
            }
            let handler = scaffold.node.events.get(event).map(|b| b.handler.clone());
            return Some(handler.map(|h| (h, BTreeMap::from([("value".to_string(), "false".to_string())]))));
        }
    }
    None
}

/// Geometry of an `AlertDialog` card inside its full-screen frame.
pub struct DialogBox {
    pub card: Frame,
    pub body_top: f32,
    pub text_lines: Vec<String>,
    pub text_h: f32,
    pub content: Vec<usize>,
    pub actions: Vec<usize>,
    pub actions_h: f32,
}

fn dialog_parts(node: &UiNode) -> (Vec<usize>, Vec<usize>) {
    let mut content = Vec::new();
    let mut actions = Vec::new();
    for (i, child) in node.children.iter().enumerate() {
        if slot_of(child) == Some("action") {
            actions.push(i);
        } else {
            content.push(i);
        }
    }
    (content, actions)
}

/// Lays out the card: width from `width` (default up to 560px), height from its title, text,
/// body children and action row, centred in `frame`.
pub fn dialog_box(node: &UiNode, frame: Frame) -> DialogBox {
    let card_w = length(node.props.get("width")).unwrap_or((frame.w - 2.0 * DIALOG_PAD).min(DIALOG_MAX_W)).clamp(0.0, frame.w);
    let inner_w = (card_w - 2.0 * DIALOG_PAD).max(0.0);
    let has_title = text_of(node, "title").is_some();
    let title_block = if has_title { DIALOG_TITLE_H + DIALOG_GAP } else { 0.0 };
    let text = text_of(node, "content").unwrap_or("");
    let text_lines = if text.is_empty() { Vec::new() } else { wrap_lines(text, DIALOG_TEXT_SIZE, inner_w.max(10.0)) };
    let text_h = text_lines.len() as f32 * line_height(DIALOG_TEXT_SIZE);
    let (content, actions) = dialog_parts(node);
    let mut body_h = text_h;
    for &i in &content {
        let (_, h) = measure_node(&node.children[i], inner_w);
        if body_h > 0.0 {
            body_h += DIALOG_CHILD_GAP;
        }
        body_h += h;
    }
    let actions_h = actions.iter().map(|&i| measure_node(&node.children[i], inner_w).1).fold(0.0f32, f32::max);
    let actions_block = if actions.is_empty() { 0.0 } else { actions_h };
    let gap_before_actions = if body_h > 0.0 && !actions.is_empty() { DIALOG_GAP } else { 0.0 };
    let card_h = (2.0 * DIALOG_PAD + title_block + body_h + gap_before_actions + actions_block).min(frame.h);
    let card = Frame {
        x: frame.x + (frame.w - card_w) / 2.0,
        y: frame.y + (frame.h - card_h) / 2.0,
        w: card_w,
        h: card_h,
        depth: frame.depth,
    };
    DialogBox { card, body_top: card.y + DIALOG_PAD + title_block, text_lines, text_h, content, actions, actions_h }
}

/// The card rectangle of an `AlertDialog` in its full-screen frame.
pub fn dialog_card(node: &UiNode, frame: Frame) -> Frame {
    dialog_box(node, frame).card
}

/// Whether a tap on the scrim dismisses the dialog (`barrierDismissible`, default true).
pub fn dialog_barrier_dismissible(node: &UiNode) -> bool {
    !matches!(node.props.get("barrierDismissible"), Some(PropValue::Bool(false)))
}

/// Places an `AlertDialog`'s children inside its card.
pub fn place_alert_dialog<'a>(node: &'a UiNode, frame: Frame, depth: usize, clip: Clip, out: &mut Vec<Placed<'a>>) {
    let b = dialog_box(node, frame);
    let inner_w = (b.card.w - 2.0 * DIALOG_PAD).max(0.0);
    let x = b.card.x + DIALOG_PAD;
    let mut y = b.body_top + b.text_h;
    let mut has_prior = b.text_h > 0.0;
    for &i in &b.content {
        let child = &node.children[i];
        let (_, h) = measure_node(child, inner_w);
        if has_prior {
            y += DIALOG_CHILD_GAP;
        }
        place(child, x, y, (inner_w, h), (Some(inner_w), None), depth + 1, clip, out);
        y += h;
        has_prior = true;
    }
    let actions_y = b.card.y + b.card.h - DIALOG_PAD - b.actions_h;
    let sizes: Vec<(f32, f32)> = b.actions.iter().map(|&i| measure_node(&node.children[i], inner_w)).collect();
    let total: f32 = sizes.iter().map(|(w, _)| w).sum::<f32>() + DIALOG_CHILD_GAP * sizes.len().saturating_sub(1) as f32;
    let mut ax = b.card.x + b.card.w - DIALOG_PAD - total;
    for (&i, (w, h)) in b.actions.iter().zip(sizes) {
        place(&node.children[i], ax, actions_y, (w, h), (None, None), depth + 1, clip, out);
        ax += w + DIALOG_CHILD_GAP;
    }
}

/// Paints the scrim, the card, its title and its text.
pub fn paint_alert_dialog(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let clip = clip_rect(p.clip);
    let f = p.frame;
    kit::fill_rounded(pixmap, Bounds { x: f.x, y: f.y, w: f.w, h: f.h }, 0.0, (0, 0, 0), DIALOG_SCRIM_ALPHA, clip);
    let b = dialog_box(p.node, f);
    let card = Bounds { x: b.card.x, y: b.card.y, w: b.card.w, h: b.card.h };
    let fill = p.node.props.get("backgroundColor").and_then(rgb_of).unwrap_or(palette::SURFACE);
    kit::shadow(pixmap, card, DIALOG_RADIUS, DIALOG_ELEVATION, clip);
    kit::fill_rounded(pixmap, card, DIALOG_RADIUS, fill, 255, clip);
    let text_color = style.color.unwrap_or(palette::ON_SURFACE);
    if let Some(title) = text_of(p.node, "title") {
        let cy = b.card.y + DIALOG_PAD + DIALOG_TITLE_H / 2.0;
        label(pixmap, font, title, b.card.x + DIALOG_PAD, cy, DIALOG_TITLE_SIZE, Weight::Medium, p.clip, text_color);
    }
    let lh = line_height(DIALOG_TEXT_SIZE);
    for (i, line) in b.text_lines.iter().enumerate() {
        let cy = b.body_top + lh * i as f32 + lh / 2.0;
        label(pixmap, font, line, b.card.x + DIALOG_PAD, cy, DIALOG_TEXT_SIZE, Weight::Regular, p.clip, text_color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slotted(kind: &str, slot: &str) -> UiNode {
        UiNode::new(kind).prop("slot", PropValue::Str(slot.into()))
    }

    #[test]
    fn scaffold_puts_app_bar_on_top_and_bottom_bar_at_the_bottom() {
        let root = UiNode::new("Scaffold")
            .child(slotted("AppBar", "appBar"))
            .child(slotted("Column", "body"))
            .child(slotted("Row", "bottomNavigationBar"));
        let placed = layout(&root, 300.0, 400.0);
        let app_bar = placed.iter().find(|p| p.node.kind == "AppBar").expect("app bar");
        let bottom = placed.iter().find(|p| p.node.kind == "Row").expect("bottom bar");
        assert_eq!(app_bar.frame.y, 0.0);
        assert!((bottom.frame.y + bottom.frame.h - 400.0).abs() < 0.5);
        let body = placed.iter().find(|p| p.node.kind == "Column" && p.node.props.get("slot").is_some()).expect("body");
        assert!((body.frame.y - app_bar.frame.h).abs() < 0.5);
    }

    #[test]
    fn closed_drawer_is_not_laid_out_and_open_drawer_is() {
        let closed = UiNode::new("Scaffold").child(slotted("Column", "drawer"));
        assert!(layout(&closed, 300.0, 400.0).iter().all(|p| p.node.kind != "Column"));
        let open = UiNode::new("Scaffold").prop("drawerOpen", PropValue::Bool(true)).child(slotted("Column", "drawer"));
        assert!(layout(&open, 300.0, 400.0).iter().any(|p| p.node.kind == "Column"));
    }

    #[test]
    fn tap_outside_open_drawer_closes_it_and_is_not_passed_behind() {
        let root = UiNode::new("Scaffold")
            .prop("drawerOpen", PropValue::Bool(true))
            .event("onDrawerChanged", "setDrawer")
            .child(UiNode::new("Button").with_label("Behind").event("onTap", "behind"))
            .child(slotted("Column", "drawer"));
        let placed = layout(&root, 300.0, 400.0);
        let outcome = drawer_scrim_hit(&placed, 290.0, 200.0).expect("scrim hit");
        let (handler, payload) = outcome.expect("drawer handler");
        assert_eq!(handler, "setDrawer");
        assert_eq!(payload["value"], "false");
        // Inside the drawer the scrim does not react.
        assert!(drawer_scrim_hit(&placed, 5.0, 200.0).is_none());
    }

    #[test]
    fn alert_dialog_scrim_dismisses_and_card_blocks_taps_behind() {
        let root = UiNode::new("Stack")
            .child(UiNode::new("Button").with_label("Behind").event("onTap", "behind"))
            .child(
                UiNode::new("AlertDialog")
                    .prop("title", PropValue::Str("Hi".into()))
                    .event("onDismiss", "close")
                    .child(slotted("Text", "action")),
            );
        let placed = layout(&root, 400.0, 300.0);
        let dialog = placed.iter().find(|p| p.node.kind == "AlertDialog").expect("dialog").frame;
        // Behind the scrim, outside the card: dismisses the dialog, not the button.
        assert_eq!(super::super::hit_test(&placed, 2.0, dialog.y + 2.0), Some("close"));
        // Inside the card (no handler there): blocks, so nothing behind is hit.
        let card = dialog_card(placed.iter().find(|p| p.node.kind == "AlertDialog").unwrap().node, dialog);
        assert_eq!(super::super::hit_test(&placed, card.x + card.w / 2.0, card.y + card.h / 2.0), None);
    }

    #[test]
    fn non_dismissable_dialog_swallows_scrim_taps() {
        let root = UiNode::new("Stack")
            .child(UiNode::new("Button").with_label("Behind").event("onTap", "behind"))
            .child(UiNode::new("AlertDialog").prop("barrierDismissible", PropValue::Bool(false)).event("onDismiss", "close"));
        let placed = layout(&root, 400.0, 300.0);
        assert_eq!(super::super::hit_test(&placed, 2.0, 2.0), None);
    }

    #[test]
    fn footer_buttons_shrink_the_body_and_a_bottom_sheet_overlays_it() {
        let footer = || UiNode::new("Button").with_label("OK").prop("slot", PropValue::Str("persistentFooterButtons".into()));
        let root = UiNode::new("Scaffold")
            .child(slotted("Column", "body"))
            .child(footer())
            .child(UiNode::new("Column").prop("height", PropValue::Int(50)).prop("slot", PropValue::Str("bottomSheet".into())));
        let placed = layout(&root, 400.0, 600.0);
        let body = placed.iter().find(|p| p.node.props.get("slot") == Some(&PropValue::Str("body".into()))).unwrap().frame;
        let button = placed.iter().find(|p| p.node.label == "OK").unwrap().frame;
        let sheet = placed.iter().find(|p| p.node.props.get("slot") == Some(&PropValue::Str("bottomSheet".into()))).unwrap().frame;
        assert!(body.y + body.h <= button.y, "body ends above the footer");
        assert!((button.x + button.w - (400.0 - FOOTER_PAD)).abs() < 0.5, "footer is right-aligned");
        assert!((sheet.y + sheet.h - (body.y + body.h)).abs() < 0.5, "sheet sits on the body's bottom edge");
    }

    #[test]
    fn extend_body_behind_app_bar_starts_the_body_at_the_top_and_paints_the_bar_over_it() {
        let root = UiNode::new("Scaffold")
            .prop("extendBodyBehindAppBar", PropValue::Bool(true))
            .child(UiNode::new("AppBar").with_label("Home").prop("slot", PropValue::Str("appBar".into())))
            .child(slotted("Column", "body"));
        let placed = layout(&root, 400.0, 600.0);
        let body_at = placed.iter().position(|p| p.node.kind == "Column").unwrap();
        let bar_at = placed.iter().position(|p| p.node.kind == "AppBar").unwrap();
        assert_eq!(placed[body_at].frame.y, 0.0);
        assert!(bar_at > body_at, "the app bar is placed, so painted, after the body");
    }
}
