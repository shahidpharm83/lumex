//! `TextFormField`: a text field with a label above, helper or error text below, optional
//! prefix and suffix icons, a character counter (`maxLength`) and password masking (`obscureText`).
//!
//! Props: `value` (bound with `bindValue`), `labelText`, `hintText`, `helperText`, `errorText`
//! (replaces the helper text and turns the outline red), `prefixIcon`, `suffixIcon` (icon names),
//! `obscureText`, `maxLength`, `disabled`.
//! Events: `onChanged` (payload `value` = the new text) and `onSubmitted` (Enter, single line).
//! Validation is the app's job: compute the text for `errorText` in a handler.

use super::*;

const LABEL_ROW: f32 = 20.0;
const HELP_ROW: f32 = 18.0;
const FIELD_BOX: f32 = 40.0;
const FIELD_W: f32 = 240.0;
const FIELD_RADIUS: f32 = 8.0;
/// Corner radius of a search bar: a full pill.
const ICON: f32 = 20.0;
const PAD: f32 = 12.0;
const TEXT_SIZE: f32 = 14.0;
const SMALL_SIZE: f32 = 12.0;
const ERROR_COLOR: Rgb = (242, 139, 130);

/// Vertical layout: the label row (0 when there is no label), the field box, and the help row.
struct Rows {
    field: Frame,
}

fn rows(node: &UiNode, f: Frame) -> Rows {
    let label_h = if text_of(node, "labelText").is_some() { LABEL_ROW } else { 0.0 };
    let help_h = if text_of(node, "helperText").is_some() || text_of(node, "errorText").is_some() || node.props.get("maxLength").is_some() { HELP_ROW } else { 0.0 };
    let field = Frame { x: f.x, y: f.y + label_h, w: f.w, h: FIELD_BOX, depth: f.depth };
    let _ = help_h;
    Rows { field }
}

/// Height of the whole field including its label and help row.
pub fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    let w = length(node.props.get("width")).unwrap_or(FIELD_W.min(avail_w.max(0.0)));
    let label_h = if text_of(node, "labelText").is_some() { LABEL_ROW } else { 0.0 };
    let help_h = if text_of(node, "helperText").is_some() || text_of(node, "errorText").is_some() || node.props.get("maxLength").is_some() { HELP_ROW } else { 0.0 };
    (w, label_h + FIELD_BOX + help_h)
}

/// The text shown in the box: the value (masked when `obscureText`), else the hint.
fn shown_text(node: &UiNode) -> (String, bool) {
    match text_of(node, "value") {
        Some(value) => {
            let text = if on(node, "obscureText") { "•".repeat(value.chars().count()) } else { value.to_string() };
            (text, false)
        }
        None => (text_of(node, "hintText").unwrap_or("").to_string(), true),
    }
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font, focused: bool) {
    let style = style_of(p.node);
    let node = p.node;
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let r = rows(node, f);
    let has_error = text_of(node, "errorText").is_some();
    let border = if has_error {
        (ERROR_COLOR, 1.5)
    } else if focused {
        (palette::PRIMARY, 2.0)
    } else {
        (palette::OUTLINE, 1.0)
    };
    let bx = r.field;
    let body = Bounds { x: bx.x, y: bx.y, w: bx.w, h: bx.h };
    let radius = if node.kind == "SearchBar" { bx.h / 2.0 } else { FIELD_RADIUS };
    kit::fill_rounded(pixmap, body, radius, tone(palette::INPUT, d), 255, clip);
    kit::stroke_rounded(pixmap, body, radius, border.1, tone(border.0, d), clip);

    if let Some(label_text) = text_of(node, "labelText") {
        let color = if has_error {
            ERROR_COLOR
        } else if focused {
            palette::PRIMARY
        } else {
            palette::ON_SURFACE_MUTED
        };
        label(pixmap, font, label_text, f.x, f.y + LABEL_ROW / 2.0, SMALL_SIZE, Weight::Medium, p.clip, tone(color, d));
    }

    let cy = bx.y + bx.h / 2.0;
    let mut x = bx.x + PAD;
    let prefix = text_of(node, "prefixIcon").or(if node.kind == "SearchBar" { Some("search") } else { None });
    if let Some(icon) = prefix {
        draw_glyph(pixmap, icon, Frame { x, y: cy - ICON / 2.0, w: ICON, h: ICON, depth: f.depth }, tone(palette::ON_SURFACE_MUTED, d), p.clip);
        x += ICON + 8.0;
    }
    let suffix_w = if text_of(node, "suffixIcon").is_some() { ICON + PAD } else { 0.0 };
    let max_text_w = (bx.x + bx.w - PAD - suffix_w - x).max(0.0);
    let (text, is_hint) = match shown_text(node) {
        (text, true) if node.kind == "SearchBar" && text.is_empty() => ("Search".to_string(), true),
        other => other,
    };
    let shown = fit_text(font, &text, TEXT_SIZE, max_text_w);
    let color = if is_hint { palette::PLACEHOLDER } else { style.color.unwrap_or(palette::ON_SURFACE) };
    label(pixmap, font, &shown, x, cy, TEXT_SIZE, style.weight, p.clip, tone(color, d));
    if let Some(icon) = text_of(node, "suffixIcon") {
        draw_glyph(pixmap, icon, Frame { x: bx.x + bx.w - PAD - ICON, y: cy - ICON / 2.0, w: ICON, h: ICON, depth: f.depth }, tone(palette::ON_SURFACE_MUTED, d), p.clip);
    }

    let help_y = bx.y + bx.h + HELP_ROW / 2.0;
    let help = text_of(node, "errorText").or(text_of(node, "helperText"));
    if let Some(text) = help {
        let color = if has_error { ERROR_COLOR } else { palette::ON_SURFACE_MUTED };
        label(pixmap, font, text, f.x + PAD / 2.0, help_y, SMALL_SIZE, Weight::Regular, p.clip, tone(color, d));
    }
    if let Some(max) = num(node.props.get("maxLength")).filter(|m| *m > 0.0) {
        let count = text_of(node, "value").map_or(0, |v| v.chars().count());
        let counter = format!("{count}/{}", max as usize);
        let (cw, _) = text_size(&counter, SMALL_SIZE);
        label(pixmap, font, &counter, bx.x + bx.w - cw - PAD / 2.0, help_y, SMALL_SIZE, Weight::Regular, p.clip, tone(palette::ON_SURFACE_MUTED, d));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::{focus_for, layout};

    fn field() -> UiNode {
        UiNode::new("TextFormField")
            .prop("bindValueKey", PropValue::Str("AppStore.name".into()))
            .prop("value", PropValue::Str("abc".into()))
            .prop("maxLength", PropValue::Int(5))
            .prop("labelText", PropValue::Str("Name".into()))
            .event("onChanged", "setName")
            .event("onSubmitted", "saveName")
    }

    #[test]
    fn text_form_field_takes_focus_with_its_submit_and_length_rules() {
        let node = field();
        let focus = focus_for(&node).expect("focusable with onChanged and a bound key");
        assert_eq!(focus.handler, "setName");
        assert_eq!(focus.submitted.as_deref(), Some("saveName"));
        assert_eq!(focus.max_len, Some(5));
        assert!(!focus.multiline);
    }

    #[test]
    fn obscured_text_is_masked_and_hint_shows_when_empty() {
        let masked = field().prop("obscureText", PropValue::Bool(true));
        assert_eq!(shown_text(&masked), ("•••".to_string(), false));
        let empty = UiNode::new("TextFormField").prop("hintText", PropValue::Str("Email".into()));
        assert_eq!(shown_text(&empty), ("Email".to_string(), true));
    }

    #[test]
    fn label_and_help_rows_add_height() {
        let plain = UiNode::new("TextFormField");
        let rich = field().prop("errorText", PropValue::Str("Required".into()));
        let (_, plain_h) = measure(&plain, 300.0);
        let (_, rich_h) = measure(&rich, 300.0);
        assert_eq!(plain_h, FIELD_BOX);
        assert_eq!(rich_h, LABEL_ROW + FIELD_BOX + HELP_ROW);
        let placed = layout(&rich, 300.0, 200.0);
        assert!(placed.iter().any(|p| p.node.kind == "TextFormField"));
    }
}
