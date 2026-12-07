//! `Stepper`: a horizontal row of steps showing progress through a flow.
//!
//! Props: `steps` (required, comma-separated labels), `currentStep` (0), `disabled`. Steps before
//! `currentStep` are completed and drawn with a check mark; the current step is filled; later steps
//! are outlined. Event `onStepTapped` gets the tapped step's index as payload `value`; every tap
//! is reported, and the app moves `currentStep`.

use super::*;

const STEP_H: f32 = 64.0;
const STEP_W: f32 = 360.0;
const CIRCLE_D: f32 = 24.0;
const CIRCLE_TOP: f32 = 8.0;
const CHECK_SIZE: f32 = 16.0;
const LINE_H: f32 = 2.0;

fn steps(node: &UiNode) -> Vec<&str> {
    text_of(node, "steps").map(|s| s.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()).unwrap_or_default()
}

fn current(node: &UiNode, count: usize) -> usize {
    let index = num(node.props.get("currentStep")).unwrap_or(0.0).max(0.0) as usize;
    index.min(count.saturating_sub(1))
}

/// The step under `x`, in equal columns across the frame.
fn step_at(node: &UiNode, frame: Frame, x: f32) -> Option<usize> {
    let count = steps(node).len();
    if count == 0 || frame.w <= 0.0 {
        return None;
    }
    Some((((x - frame.x) / frame.w * count as f32).floor().max(0.0) as usize).min(count - 1))
}

pub fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    (length(node.props.get("width")).unwrap_or(STEP_W.min(avail_w.max(0.0))), STEP_H)
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let items = steps(p.node);
    if items.is_empty() {
        return;
    }
    let active = current(p.node, items.len());
    let column = f.w / items.len() as f32;
    let cy = f.y + CIRCLE_TOP + CIRCLE_D / 2.0;
    let accent = tone(style.color.unwrap_or(palette::PRIMARY), d);
    let muted = tone(palette::ON_SURFACE_MUTED, d);
    for (i, text) in items.iter().enumerate() {
        let cx = f.x + column * (i as f32 + 0.5);
        // The connector to the previous step is coloured once that step is complete.
        if i > 0 {
            let line_color = if i <= active { accent } else { tone(palette::OUTLINE, d) };
            let left = f.x + column * (i as f32 - 0.5) + CIRCLE_D / 2.0 + 4.0;
            let right = f.x + column * (i as f32 + 0.5) - CIRCLE_D / 2.0 - 4.0;
            let line = Bounds { x: left, y: cy - LINE_H / 2.0, w: (right - left).max(0.0), h: LINE_H };
            kit::fill_rounded(pixmap, line, LINE_H / 2.0, line_color, 255, clip);
        }
        let circle = Bounds { x: cx - CIRCLE_D / 2.0, y: cy - CIRCLE_D / 2.0, w: CIRCLE_D, h: CIRCLE_D };
        let reached = i <= active;
        if reached {
            kit::fill_rounded(pixmap, circle, CIRCLE_D / 2.0, accent, 255, clip);
        } else {
            kit::fill_rounded(pixmap, circle, CIRCLE_D / 2.0, tone(palette::SURFACE, d), 255, clip);
            kit::stroke_rounded(pixmap, circle, CIRCLE_D / 2.0, 1.0, tone(palette::OUTLINE, d), clip);
        }
        if i < active {
            let check = Frame { x: cx - CHECK_SIZE / 2.0, y: cy - CHECK_SIZE / 2.0, w: CHECK_SIZE, h: CHECK_SIZE, depth: f.depth };
            draw_glyph(pixmap, "check", check, tone(palette::ON_PRIMARY, d), p.clip);
        } else {
            let number = (i + 1).to_string();
            let (tw, _) = text_size(&number, style.font_size);
            let color = if reached { tone(palette::ON_PRIMARY, d) } else { muted };
            label(pixmap, font, &number, cx - tw / 2.0, cy, style.font_size, Weight::Medium, p.clip, color);
        }
        let (tw, _) = text_size(text, style.font_size);
        let text_color = if i == active { tone(style.color.unwrap_or(palette::ON_SURFACE), d) } else { muted };
        label(pixmap, font, text, cx - tw / 2.0, cy + CIRCLE_D / 2.0 + 14.0, style.font_size, Weight::Regular, p.clip, text_color);
    }
}

/// A tap on a step: reports its index. Every tap is reported.
pub fn press(node: &UiNode, frame: Frame, x: f32) -> Option<(String, BTreeMap<String, String>)> {
    let index = step_at(node, frame, x)?;
    let handler = handler_of(node, "onStepTapped")?;
    Some((handler, BTreeMap::from([("value".to_string(), index.to_string())])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stepper(current: i64) -> UiNode {
        UiNode::new("Stepper")
            .prop("steps", PropValue::Str("Account,Address,Pay".into()))
            .prop("currentStep", PropValue::Int(current))
            .event("onStepTapped", "goToStep")
    }

    #[test]
    fn every_tap_reports_its_step() {
        let node = stepper(1);
        let frame = Frame { x: 0.0, y: 0.0, w: 300.0, h: 64.0, depth: 0 };
        let (handler, payload) = press(&node, frame, 280.0).expect("last step");
        assert_eq!(handler, "goToStep");
        assert_eq!(payload["value"], "2");
        assert_eq!(press(&node, frame, 10.0).expect("first step").1["value"], "0");
    }

    #[test]
    fn current_step_is_clamped_to_the_last_step() {
        assert_eq!(current(&stepper(9), 3), 2);
        assert_eq!(current(&stepper(0), 3), 0);
    }

    #[test]
    fn stepper_without_a_handler_reports_nothing() {
        let node = UiNode::new("Stepper").prop("steps", PropValue::Str("A,B".into()));
        let frame = Frame { x: 0.0, y: 0.0, w: 100.0, h: 64.0, depth: 0 };
        assert!(press(&node, frame, 10.0).is_none());
    }
}
