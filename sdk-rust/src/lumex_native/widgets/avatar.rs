//! `CircleAvatar`: a filled circle showing the first letter of its `label`.
//!
//! Props: `radius` (default 20), `backgroundColor` (default surface-high), `foregroundColor` (the
//! letter's colour). It has no events; it is a display element.

use super::*;

const DEFAULT_RADIUS: f32 = 20.0;

fn radius(node: &UiNode) -> f32 {
    num(node.props.get("radius")).unwrap_or(DEFAULT_RADIUS).max(0.0)
}

pub fn measure(node: &UiNode) -> (f32, f32) {
    let d = radius(node) * 2.0;
    (d, d)
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let fill = p.node.props.get("backgroundColor").and_then(rgb_of).unwrap_or(palette::SURFACE_HIGH);
    let r = f.w.min(f.h) / 2.0;
    let circle = Bounds { x: f.x, y: f.y, w: 2.0 * r, h: 2.0 * r };
    kit::fill_rounded(pixmap, circle, r, tone(fill, d), 255, clip);
    let Some(initial) = label_of(p.node).chars().next().map(|c| c.to_uppercase().to_string()) else { return };
    let color = p.node.props.get("foregroundColor").and_then(rgb_of).unwrap_or(palette::ON_SURFACE);
    let size = r * 0.9;
    let (tw, _) = text_size(&initial, size);
    label(pixmap, font, &initial, f.x + r - tw / 2.0, f.y + r, size, Weight::Medium, p.clip, tone(color, d));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_avatar_is_a_square_of_twice_its_radius() {
        let node = UiNode::new("CircleAvatar").prop("radius", PropValue::Int(24));
        assert_eq!(measure(&node), (48.0, 48.0));
        assert_eq!(measure(&UiNode::new("CircleAvatar")), (40.0, 40.0));
    }
}
