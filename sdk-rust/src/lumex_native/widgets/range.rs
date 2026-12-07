//! `RangeSlider`: a track with two thumbs that select a `start`..`end` span.
//!
//! Props: `min` (0), `max` (1), `start` (min), `end` (max), `divisions` (optional step count),
//! `disabled`. Event `onChanged` gets the new pair as payload `value` ("start,end") when a thumb
//! moves. A tap moves whichever thumb is nearer to it. A tap that changes nothing sends nothing.

use super::*;

/// The lowest and highest values the track spans.
pub fn bounds(node: &UiNode) -> (f32, f32) {
    let min = num(node.props.get("min")).unwrap_or(0.0);
    let max = num(node.props.get("max")).unwrap_or(1.0).max(min);
    (min, max)
}

/// The selected `(start, end)`, clamped to the track and to each other.
pub fn span(node: &UiNode) -> (f32, f32) {
    let (min, max) = bounds(node);
    let start = num(node.props.get("start")).unwrap_or(min).clamp(min, max);
    let end = num(node.props.get("end")).unwrap_or(max).clamp(start, max);
    (start, end)
}

fn fraction(value: f32, min: f32, max: f32) -> f32 {
    if max > min {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn paint_range(pixmap: &mut Pixmap, p: &Placed<'_>) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let (min, max) = bounds(p.node);
    let (start, end) = span(p.node);
    let (x0, x1) = slider_span(f);
    let cy = f.y + f.h / 2.0;
    let track_y = cy - SLIDER_TRACK / 2.0;
    let full = Bounds { x: x0, y: track_y, w: (x1 - x0).max(0.0), h: SLIDER_TRACK };
    kit::fill_rounded(pixmap, full, SLIDER_TRACK / 2.0, tone(palette::SURFACE_HIGH, d), 255, clip);
    let a = x0 + (x1 - x0) * fraction(start, min, max);
    let b = x0 + (x1 - x0) * fraction(end, min, max);
    let color = tone(style.color.unwrap_or(palette::PRIMARY), d);
    if b > a {
        let active = Bounds { x: a, y: track_y, w: b - a, h: SLIDER_TRACK };
        kit::fill_rounded(pixmap, active, SLIDER_TRACK / 2.0, color, 255, clip);
    }
    for cx in [a, b] {
        let thumb = Bounds { x: cx - SLIDER_THUMB / 2.0, y: cy - SLIDER_THUMB / 2.0, w: SLIDER_THUMB, h: SLIDER_THUMB };
        kit::fill_rounded(pixmap, thumb, SLIDER_THUMB / 2.0, color, 255, clip);
    }
}

/// The pair a tap at `x` produces, or `None` when the tap changes nothing.
pub fn press(node: &UiNode, frame: Frame, x: f32) -> Option<(String, BTreeMap<String, String>)> {
    let handler = handler_of(node, "onChanged")?;
    let (min, max) = bounds(node);
    let (start, end) = span(node);
    let (x0, x1) = slider_span(frame);
    let t = if x1 > x0 { ((x - x0) / (x1 - x0)).clamp(0.0, 1.0) } else { 0.0 };
    let raw = min + t * (max - min);
    let v = snap(node, min, max, raw);
    // The nearer thumb moves; it never crosses the other one.
    let (new_start, new_end) = if (v - start).abs() <= (v - end).abs() { (v.min(end), end) } else { (start, v.max(start)) };
    if (new_start, new_end) == (start, end) {
        return None;
    }
    Some((handler, BTreeMap::from([("value".to_string(), format!("{new_start},{new_end}"))])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::layout;

    /// The x position of `value` on a 0..100 track drawn in `frame`, as the renderer lays it out.
    fn x_for(frame: Frame, value: f32) -> f32 {
        let (x0, x1) = slider_span(frame);
        x0 + (x1 - x0) * value / 100.0
    }

    fn range(start: i64, end: i64) -> UiNode {
        UiNode::new("RangeSlider")
            .prop("min", PropValue::Int(0))
            .prop("max", PropValue::Int(100))
            .prop("start", PropValue::Int(start))
            .prop("end", PropValue::Int(end))
            .event("onChanged", "setRange")
    }

    #[test]
    fn span_is_clamped_and_ordered() {
        assert_eq!(span(&range(80, 20)), (80.0, 80.0));
        assert_eq!(span(&UiNode::new("RangeSlider")), (0.0, 1.0));
    }

    #[test]
    fn nearer_thumb_moves_and_the_pair_is_reported() {
        let node = range(20, 80);
        let frame = Frame { x: 0.0, y: 0.0, w: 200.0, h: 32.0, depth: 0 };
        let (handler, payload) = press(&node, frame, x_for(frame, 10.0)).expect("start moves");
        assert_eq!(handler, "setRange");
        assert_eq!(payload["value"], "10,80");
        let (_, right) = press(&node, frame, x_for(frame, 90.0)).expect("end moves");
        assert_eq!(right["value"], "20,90");
    }

    #[test]
    fn tap_that_changes_nothing_sends_nothing() {
        let node = range(20, 80);
        let frame = Frame { x: 0.0, y: 0.0, w: 200.0, h: 32.0, depth: 0 };
        assert!(press(&node, frame, x_for(frame, 20.0)).is_none());
    }

    #[test]
    fn range_slider_is_laid_out_and_routes_taps_through_value_events() {
        let root = range(20, 80);
        let placed = layout(&root, 300.0, 200.0);
        let p = placed.iter().find(|p| p.node.kind == "RangeSlider").expect("laid out");
        let x = x_for(p.frame, 5.0);
        let y = p.frame.y + p.frame.h / 2.0;
        let (handler, payload) = crate::lumex_native::widgets::value_event(&placed, x, y).expect("value event");
        assert_eq!(handler, "setRange");
        assert_eq!(payload["value"], "5,80");
    }
}
