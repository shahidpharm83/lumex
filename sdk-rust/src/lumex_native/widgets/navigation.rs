//! `Tabs` and `SnackBar`.
//!
//! `Tabs`: `labels` (required, comma-separated text), `selectedIndex` (0 default), `onChanged`
//! (required to react; payload `value` = the tapped tab's index as text). Tabs are equal-width
//! cells with an underline under the selected one.
//!
//! `SnackBar`: `content` (text, required), `actionLabel` and `onAction` (the action button),
//! `backgroundColor`. Its action is tapped only inside its label; the rest of the bar does not
//! block taps. Auto-hide (`duration`) and `onVisible` need a timer and are not implemented: show
//! and hide the bar with `hidden`.

use super::*;

const TABS_H: f32 = 48.0;
const TAB_INDICATOR_H: f32 = 3.0;
const TAB_INDICATOR_INSET: f32 = 16.0;
const SNACK_H: f32 = 48.0;
const SNACK_MARGIN: f32 = 16.0;
const SNACK_PAD: f32 = 16.0;
const SNACK_SIZE: f32 = 14.0;
const SNACK_FILL: Rgb = (50, 50, 58);
const SNACK_TEXT: Rgb = (240, 240, 244);

/// The tab labels, split on commas.
pub fn tab_labels(node: &UiNode) -> Vec<&str> {
    text_of(node, "labels").map(|s| s.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()).unwrap_or_default()
}

/// The selected tab index, clamped to the labels.
pub fn selected_tab(node: &UiNode) -> usize {
    let count = if node.kind == "NavigationBar" { destinations(node).len() } else { tab_labels(node).len() };
    let index = num(node.props.get("selectedIndex")).unwrap_or(0.0).max(0.0) as usize;
    index.min(count.saturating_sub(1))
}

/// The index of the tab under `x`, if any.
pub fn tab_at(node: &UiNode, frame: Frame, x: f32) -> Option<usize> {
    tab_cells(node, frame).iter().position(|(cx, cw)| x >= *cx && x < cx + cw)
}

/// Flutter's horizontal padding either side of a tab's label.
const TAB_LABEL_PAD: f32 = 16.0;
/// Material 3's leading offset of a scrollable tab bar (`TabAlignment.startOffset`).
const TAB_START_OFFSET: f32 = 52.0;

/// The label style of the selected tab and of the others: `labelStyle` / `unselectedLabelStyle`
/// (falling back to `labelStyle`) as (size, weight, colour); `labelColor` wins over a style's colour.
fn tab_text(node: &UiNode, selected: bool) -> (f32, Weight, Rgb) {
    let base = style_of(node);
    let (size, weight, color) = slot_text(node, "label", base.font_size, Weight::Medium, None);
    if selected {
        return (size, weight, color_of(node, &["labelColor"]).or(color).unwrap_or(palette::PRIMARY));
    }
    let (size, weight, own) = slot_text(node, "unselectedLabel", size, weight, None);
    (size, weight, color_of(node, &["unselectedLabelColor"]).or(own).unwrap_or(palette::ON_SURFACE_MUTED))
}

/// Each tab's (x, width). A fixed bar splits its width evenly (`tabAlignment: fill`) or centres
/// label-sized tabs (`center`); `isScrollable: true` gives label-sized tabs from the start
/// (`start`), 52px in (`startOffset`, the default) or centred (`center`).
pub fn tab_cells(node: &UiNode, frame: Frame) -> Vec<(f32, f32)> {
    let labels = tab_labels(node);
    if labels.is_empty() || frame.w <= 0.0 {
        return Vec::new();
    }
    let scrollable = on(node, "isScrollable");
    let alignment = text_of(node, "tabAlignment").unwrap_or(if scrollable { "startOffset" } else { "fill" });
    if !scrollable && alignment != "center" {
        let cell = frame.w / labels.len() as f32;
        return (0..labels.len()).map(|i| (frame.x + cell * i as f32, cell)).collect();
    }
    let selected = selected_tab(node);
    let widths: Vec<f32> = labels
        .iter()
        .enumerate()
        .map(|(i, t)| text_size(t, tab_text(node, i == selected).0).0 + 2.0 * TAB_LABEL_PAD)
        .collect();
    let total: f32 = widths.iter().sum();
    let mut x = match alignment {
        "center" => frame.x + ((frame.w - total) / 2.0).max(0.0),
        "start" | "fill" => frame.x,
        _ => frame.x + TAB_START_OFFSET,
    };
    widths
        .into_iter()
        .map(|w| {
            let cell = (x, w);
            x += w;
            cell
        })
        .collect()
}

pub fn tabs_measure(avail_w: f32) -> (f32, f32) {
    (avail_w, TABS_H)
}

pub fn paint_tabs(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let labels = tab_labels(p.node);
    if labels.is_empty() {
        return;
    }
    let selected = selected_tab(p.node);
    let cy = f.y + f.h / 2.0;
    for (i, (text, (cx, cell))) in labels.iter().zip(tab_cells(p.node, f)).enumerate() {
        let (size, weight, color) = tab_text(p.node, i == selected);
        let (tw, _) = text_size(text, size);
        label(pixmap, font, text, cx + (cell - tw) / 2.0, cy, size, weight, p.clip, color);
        if i == selected {
            // `indicatorSize: label` makes the bar as wide as the label; `tab` (default) the whole tab.
            let by_label = text_of(p.node, "indicatorSize") == Some("label");
            let (bx, bw) = if by_label { (cx + (cell - tw) / 2.0, tw) } else { (cx + TAB_INDICATOR_INSET, cell - 2.0 * TAB_INDICATOR_INSET) };
            // `indicatorPadding` insets the bar from its tab or label.
            let pad = edges(p.node.props.get("indicatorPadding"), Edges::uniform(0.0));
            let (bx, bw) = (bx + pad.left, (bw - pad.left - pad.right).max(0.0));
            let weight = num(p.node.props.get("indicatorWeight")).filter(|w| *w > 0.0).unwrap_or(TAB_INDICATOR_H);
            let bar = Bounds { x: bx, y: f.y + f.h - weight - pad.bottom, w: bw, h: weight };
            let indicator = color_of(p.node, &["indicatorColor"]).unwrap_or(palette::PRIMARY);
            kit::fill_rounded(pixmap, bar, weight / 2.0, indicator, 255, clip);
        }
    }
    let divider_h = num(p.node.props.get("dividerHeight")).unwrap_or(1.0);
    if divider_h > 0.0 {
        let divider = Bounds { x: f.x, y: f.y + f.h - divider_h, w: f.w, h: divider_h };
        kit::fill_rounded(pixmap, divider, 0.0, color_of(p.node, &["dividerColor"]).unwrap_or(palette::OUTLINE), 255, clip);
    }
}

pub fn snack_measure(avail_w: f32) -> (f32, f32) {
    (avail_w, SNACK_H + 2.0 * SNACK_MARGIN)
}

/// The pill of a snack bar inside its frame (inset by the margin).
fn snack_pill(frame: Frame) -> Frame {
    Frame {
        x: frame.x + SNACK_MARGIN,
        y: frame.y + SNACK_MARGIN,
        w: (frame.w - 2.0 * SNACK_MARGIN).max(0.0),
        h: (frame.h - 2.0 * SNACK_MARGIN).max(0.0),
        depth: frame.depth,
    }
}

/// The rectangle of a snack bar's action label, right-aligned in its pill.
pub fn snack_action_rect(node: &UiNode, frame: Frame, font: Option<&fontdue::Font>) -> Option<Frame> {
    let action = text_of(node, "actionLabel")?;
    let width = font.map_or(action.chars().count() as f32 * SNACK_SIZE * 0.6, |font| text_width(font, action, SNACK_SIZE));
    let pill = snack_pill(frame);
    Some(Frame { x: pill.x + pill.w - SNACK_PAD - width, y: pill.y, w: width, h: pill.h, depth: frame.depth })
}

pub fn paint_snack_bar(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let pill = snack_pill(f);
    let body = Bounds { x: pill.x, y: pill.y, w: pill.w, h: pill.h };
    let fill = p.node.props.get("backgroundColor").and_then(rgb_of).unwrap_or(SNACK_FILL);
    kit::shadow(pixmap, body, 4.0, 6.0, clip);
    kit::fill_rounded(pixmap, body, 4.0, fill, 255, clip);
    let cy = pill.y + pill.h / 2.0;
    let message = text_of(p.node, "content").unwrap_or(label_of(p.node));
    label(pixmap, font, message, pill.x + SNACK_PAD, cy, SNACK_SIZE, Weight::Regular, p.clip, SNACK_TEXT);
    if let Some(action) = text_of(p.node, "actionLabel") {
        let rect = snack_action_rect(p.node, f, Some(font)).expect("action label exists");
        label(pixmap, font, action, rect.x, cy, SNACK_SIZE, Weight::Medium, p.clip, palette::PRIMARY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::{hit_test, layout};

    fn tabs(selected: i64) -> UiNode {
        UiNode::new("Tabs")
            .prop("labels", PropValue::Str("Home,Search,Profile".into()))
            .prop("selectedIndex", PropValue::Int(selected))
            .event("onChanged", "pickTab")
    }

    #[test]
    fn tapping_a_tab_reports_its_index_unless_already_selected() {
        let root = tabs(0);
        let placed = layout(&root, 300.0, 100.0);
        let frame = placed[0].frame;
        // Middle of the second cell.
        let at = |x: f32| value_event(&placed, x, frame.y + 5.0);
        assert_eq!(at(frame.x + 150.0).map(|(h, p)| (h, p["value"].clone())), Some(("pickTab".to_string(), "1".to_string())));
        // The first tab is already selected: no change event.
        assert!(at(frame.x + 10.0).is_none());
    }

    #[test]
    fn tab_labels_split_on_commas_and_index_clamps() {
        let node = tabs(9);
        assert_eq!(tab_labels(&node), vec!["Home", "Search", "Profile"]);
        assert_eq!(selected_tab(&node), 2);
    }

    #[test]
    fn snack_bar_action_fires_only_inside_its_label() {
        let root = UiNode::new("SnackBar")
            .prop("content", PropValue::Str("Deleted".into()))
            .prop("actionLabel", PropValue::Str("UNDO".into()))
            .event("onAction", "undo");
        let placed = layout(&root, 300.0, 100.0);
        let rect = snack_action_rect(&root, placed[0].frame, None).expect("action rect");
        assert_eq!(hit_test(&placed, rect.x + rect.w / 2.0, rect.y + rect.h / 2.0), Some("undo"));
        // The message area is not the action and does not block.
        assert_eq!(hit_test(&placed, placed[0].frame.x + 20.0, placed[0].frame.y + 30.0), None);
    }
}

/// `NavigationBar` destinations: `labels` and `icons`, both comma-separated.
pub fn destinations(node: &UiNode) -> Vec<(&str, &str)> {
    let labels: Vec<&str> = text_of(node, "labels").map(|s| s.split(',').map(str::trim).collect()).unwrap_or_default();
    let icons: Vec<&str> = text_of(node, "icons").map(|s| s.split(',').map(str::trim).collect()).unwrap_or_default();
    (0..labels.len().max(icons.len()))
        .map(|i| (labels.get(i).copied().unwrap_or(""), icons.get(i).copied().unwrap_or("circle")))
        .collect()
}

const NAV_H: f32 = 80.0;
const NAV_PILL_W: f32 = 64.0;
const NAV_PILL_H: f32 = 32.0;
const NAV_ICON: f32 = 24.0;
const NAV_LABEL: f32 = 12.0;

pub fn nav_measure(avail_w: f32) -> (f32, f32) {
    (avail_w, NAV_H)
}

/// Index of the destination under `x`.
pub fn destination_at(node: &UiNode, frame: Frame, x: f32) -> Option<usize> {
    let count = destinations(node).len();
    if count == 0 || frame.w <= 0.0 {
        return None;
    }
    let index = (((x - frame.x) / frame.w) * count as f32).floor();
    Some((index.max(0.0) as usize).min(count - 1))
}

pub fn paint_navigation_bar(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let fill = p.node.props.get("backgroundColor").and_then(rgb_of).unwrap_or(palette::SURFACE);
    let bar = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    kit::shadow(pixmap, bar, 0.0, 3.0, clip);
    kit::fill_rounded(pixmap, bar, 0.0, fill, 255, clip);
    let items = destinations(p.node);
    if items.is_empty() {
        return;
    }
    let selected = selected_tab(p.node).min(items.len() - 1);
    let cell = f.w / items.len() as f32;
    for (i, (text, icon)) in items.iter().enumerate() {
        let cx = f.x + cell * (i as f32 + 0.5);
        let is_selected = i == selected;
        let icon_cy = f.y + 28.0;
        if is_selected {
            let pill = Bounds { x: cx - NAV_PILL_W / 2.0, y: icon_cy - NAV_PILL_H / 2.0, w: NAV_PILL_W, h: NAV_PILL_H };
            let indicator = color_of(p.node, &["indicatorColor"]).unwrap_or_else(|| kit::mix(palette::PRIMARY, fill, 0.75));
            kit::fill_rounded(pixmap, pill, NAV_PILL_H / 2.0, indicator, 255, clip);
        }
        let color = if is_selected { palette::ON_PRIMARY } else { palette::ON_SURFACE_MUTED };
        let glyph = Frame { x: cx - NAV_ICON / 2.0, y: icon_cy - NAV_ICON / 2.0, w: NAV_ICON, h: NAV_ICON, depth: f.depth };
        draw_glyph(pixmap, icon, glyph, color, p.clip);
        let (tw, _) = text_size(text, NAV_LABEL);
        let label_color = if is_selected { palette::ON_SURFACE } else { palette::ON_SURFACE_MUTED };
        label(pixmap, font, text, cx - tw / 2.0, f.y + 58.0, NAV_LABEL, Weight::Medium, p.clip, label_color);
    }
}

#[cfg(test)]
mod navigation_bar_tests {
    use super::*;
    use crate::lumex_native::layout;

    #[test]
    fn navigation_bar_reports_the_tapped_destination_index() {
        let root = UiNode::new("NavigationBar")
            .prop("labels", PropValue::Str("Home,Search,Me".into()))
            .prop("icons", PropValue::Str("home,search,person".into()))
            .prop("selectedIndex", PropValue::Int(0))
            .event("onDestinationSelected", "pickTab");
        let placed = layout(&root, 300.0, 80.0);
        let f = placed[0].frame;
        let (handler, payload) = value_event(&placed, f.x + f.w * 0.8, f.y + 10.0).expect("change");
        assert_eq!(handler, "pickTab");
        assert_eq!(payload["value"], "2");
        assert!(value_event(&placed, f.x + 5.0, f.y + 10.0).is_none(), "already selected");
    }

    #[test]
    fn icon_only_navigation_bar_keeps_its_selection() {
        let root = UiNode::new("NavigationBar")
            .prop("icons", PropValue::Str("home,search,person".into()))
            .prop("selectedIndex", PropValue::Int(2));
        assert_eq!(selected_tab(&root), 2);
        assert_eq!(destinations(&root).len(), 3);
    }

    #[test]
    fn tab_bar_is_a_tab_strip_with_the_same_events() {
        let root = UiNode::new("TabBar")
            .prop("labels", PropValue::Str("A,B".into()))
            .event("onChanged", "pick");
        let placed = layout(&root, 200.0, 48.0);
        let f = placed[0].frame;
        let (handler, payload) = value_event(&placed, f.x + f.w * 0.9, f.y + 5.0).expect("change");
        assert_eq!(handler, "pick");
        assert_eq!(payload["value"], "1");
    }
}
