//! `Autocomplete`: a text field with a list of matching suggestions under it.
//!
//! Props: `bindValueKey` (the text, as for a `TextFormField`), `options` (required, comma-separated),
//! `hintText`, `label`, `maxSuggestions` (default 5). Typed text arrives through `onChanged`, as for
//! a text field. Suggestions show while the field has focus and its text is a part of some option
//! (case-insensitive). An option equal to the text hides the list. Event `onSelected` fires when a
//! suggestion is tapped, with the option as payload `value`; the app writes it into the bound text.

use super::*;

const ROW_H: f32 = 36.0;
const LIST_GAP: f32 = 4.0;
const DEFAULT_MAX: usize = 5;
const LIST_RADIUS: f32 = 8.0;
const LIST_ELEVATION: f32 = 4.0;

fn options(node: &UiNode) -> Vec<&str> {
    text_of(node, "options").map(|s| s.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()).unwrap_or_default()
}

/// The options shown for the current text, in option order.
pub fn suggestions(node: &UiNode) -> Vec<&str> {
    let typed = text_of(node, "value").unwrap_or("").trim().to_lowercase();
    if typed.is_empty() {
        return Vec::new();
    }
    let all = options(node);
    if all.iter().any(|o| o.to_lowercase() == typed) {
        return Vec::new();
    }
    let max = num(node.props.get("maxSuggestions")).map(|n| n.max(0.0) as usize).unwrap_or(DEFAULT_MAX);
    all.into_iter().filter(|o| o.to_lowercase().contains(&typed)).take(max).collect()
}

/// The list's rectangle: directly under the field, one row per suggestion.
fn list_rect(frame: Frame, rows: usize) -> Frame {
    Frame { x: frame.x, y: frame.y + frame.h + LIST_GAP, w: frame.w, h: ROW_H * rows as f32, depth: frame.depth }
}

/// Draws the suggestion list when the field is focused and has suggestions. Drawn over the
/// content below it, like an open dropdown menu.
pub fn paint_list(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let items = suggestions(p.node);
    if items.is_empty() {
        return;
    }
    let style = style_of(p.node);
    let f = list_rect(p.frame, items.len());
    let window = Clip { x0: 0.0, y0: 0.0, x1: pixmap.width() as f32, y1: pixmap.height() as f32, rx: f32::INFINITY, ry: f32::INFINITY };
    let body = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    let window_rect = ClipRect { x0: 0.0, y0: 0.0, x1: pixmap.width() as f32, y1: pixmap.height() as f32 };
    kit::shadow(pixmap, body, LIST_RADIUS, LIST_ELEVATION, window_rect);
    kit::fill_rounded(pixmap, body, LIST_RADIUS, palette::SURFACE_HIGH, 255, window_rect);
    for (i, text) in items.iter().enumerate() {
        let cy = f.y + ROW_H * i as f32 + ROW_H / 2.0;
        label(pixmap, font, text, f.x + 12.0, cy, style.font_size, Weight::Regular, window, palette::ON_SURFACE);
    }
}

/// A tap on a suggestion. `focused_key` is the bound key of the field that had focus before the
/// press; the list belongs to that field only, so a closed or unfocused field takes no taps.
pub fn tap(placed: &[Placed<'_>], x: f32, y: f32, focused_key: Option<&str>) -> Option<(String, BTreeMap<String, String>)> {
    let focused_key = focused_key?;
    for p in placed.iter().rev() {
        if p.node.kind != "Autocomplete" || focus_for(p.node).map(|f| f.key).as_deref() != Some(focused_key) {
            continue;
        }
        let items = suggestions(p.node);
        let r = list_rect(p.frame, items.len());
        if x < r.x || x >= r.x + r.w || y < r.y || y >= r.y + r.h {
            continue;
        }
        let option = items.get(((y - r.y) / ROW_H).floor() as usize)?;
        let handler = handler_of(p.node, "onSelected")?;
        return Some((handler, BTreeMap::from([("value".to_string(), option.to_string())])));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::layout;

    fn autocomplete(text: &str) -> UiNode {
        UiNode::new("Autocomplete")
            .prop("bindValueKey", PropValue::Str("Form.city".into()))
            .prop("value", PropValue::Str(text.into()))
            .prop("options", PropValue::Str("Berlin,Bern,Boston,Paris".into()))
            .event("onChanged", "setCity")
            .event("onSelected", "pickCity")
    }

    #[test]
    fn suggestions_match_case_insensitively_and_hide_an_exact_match() {
        assert_eq!(suggestions(&autocomplete("ber")), vec!["Berlin", "Bern"]);
        assert!(suggestions(&autocomplete("")).is_empty());
        assert!(suggestions(&autocomplete("Paris")).is_empty());
    }

    #[test]
    fn tapping_a_suggestion_of_a_focused_field_reports_the_option() {
        let root = autocomplete("bo");
        let placed = layout(&root, 300.0, 300.0);
        let p = placed.iter().find(|p| p.node.kind == "Autocomplete").expect("laid out");
        let x = p.frame.x + 10.0;
        let y = p.frame.y + p.frame.h + LIST_GAP + ROW_H / 2.0;
        let (handler, payload) = tap(&placed, x, y, Some("Form.city")).expect("suggestion");
        assert_eq!(handler, "pickCity");
        assert_eq!(payload["value"], "Boston");
    }

    #[test]
    fn an_unfocused_field_takes_no_suggestion_taps() {
        let root = autocomplete("bo");
        let placed = layout(&root, 300.0, 300.0);
        let p = placed.iter().find(|p| p.node.kind == "Autocomplete").expect("laid out");
        let y = p.frame.y + p.frame.h + LIST_GAP + ROW_H / 2.0;
        assert!(tap(&placed, p.frame.x + 10.0, y, None).is_none());
        assert!(tap(&placed, p.frame.x + 10.0, y, Some("Other.key")).is_none());
    }
}
