//! Paint effects: `ColorFiltered`, `ImageFiltered`, `BackdropFilter` and `ShaderMask`.
//!
//! The IR lowers each to a Column with a behaviour variant (`colorFilter`, `imageFilter`,
//! `backdropFilter`, `shaderMask`) and flat props (`filterColor`/`filterMode`, `colorMatrix`,
//! `blurX`/`blurY`, `maskGradient`/`maskBegin`/`maskEnd`, `blendMode`). The subtree is painted into
//! a transparent layer, filtered pixel by pixel, and blended back, as Flutter's compositor does.

use tiny_skia::{Pixmap, PixmapPaint, Transform};

use super::{alignment_of, clip_rect, is_variant, number, paint_items, rgb, PaintState, Placed};
use crate::lumex_style::{self as kit, Bounds};
use crate::lumex_ui_runtime::PropValue;

/// A premultiplied colour, every channel in 0..=1.
type Px = [f32; 4];

/// The effect a node applies to what its subtree paints, if any.
pub(super) fn is_layer_effect(node: &crate::lumex_ir::UiNode) -> bool {
    ["colorFilter", "imageFilter", "shaderMask"].iter().any(|v| is_variant(node, v))
}

/// Paints the subtree under an effect node `p` (the node itself paints nothing of its own).
pub(super) fn paint_effect(pixmap: &mut Pixmap, p: &Placed<'_>, children: &[Placed<'_>], state: &PaintState) {
    let Some(mut layer) = Pixmap::new(pixmap.width(), pixmap.height()) else { return };
    paint_items(&mut layer, children, state);
    let node = p.node;
    let f = p.frame;
    if is_variant(node, "colorFilter") {
        let region = region_of(&layer, f.x, f.y, f.x + f.w, f.y + f.h, 0.0);
        if let Some(PropValue::List(values)) = node.props.get("colorMatrix") {
            let m: Vec<f32> = values.iter().filter_map(|v| number(Some(v))).collect();
            if m.len() == 20 {
                map_pixels(&mut layer, region, |d| color_matrix(&m, d));
            }
        } else if let Some((r, g, b)) = rgb(node.props.get("filterColor")) {
            let a = color_alpha(node.props.get("filterColor"));
            let s = [r as f32 / 255.0 * a, g as f32 / 255.0 * a, b as f32 / 255.0 * a, a];
            let mode = mode_of(node, "filterMode", "srcIn");
            // The filter tints what the subtree drew: transparent pixels stay clear and edge
            // pixels keep their coverage, so rounded corners and antialiasing survive.
            map_pixels(&mut layer, region, |d| within_coverage(d, |opaque| blend(s, opaque, mode)));
        }
    } else if is_variant(node, "imageFilter") {
        let (sx, sy) = sigmas(node);
        let reach = 3.0 * sx.max(sy);
        let region = region_of(&layer, f.x, f.y, f.x + f.w, f.y + f.h, reach);
        blur(&mut layer, region, sx, sy, false);
    } else if is_variant(node, "shaderMask") {
        mask_with_gradient(&mut layer, p);
    }
    pixmap.draw_pixmap(0, 0, layer.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}

/// `BackdropFilter`: blurs what is already painted under `p`'s frame, inside its clip. Its
/// children are painted on top as usual.
pub(super) fn filter_backdrop(pixmap: &mut Pixmap, p: &Placed<'_>) {
    let (sx, sy) = sigmas(p.node);
    let f = p.frame;
    let c = p.clip;
    let region = region_of(pixmap, f.x.max(c.x0), f.y.max(c.y0), (f.x + f.w).min(c.x1), (f.y + f.h).min(c.y1), 0.0);
    blur(pixmap, region, sx, sy, true);
}

fn sigmas(node: &crate::lumex_ir::UiNode) -> (f32, f32) {
    let x = number(node.props.get("blurX")).or(number(node.props.get("sigma"))).unwrap_or(0.0).max(0.0);
    let y = number(node.props.get("blurY")).unwrap_or(x).max(0.0);
    (x, y)
}

fn color_alpha(value: Option<&PropValue>) -> f32 {
    match value {
        Some(PropValue::Color(c)) => c.a as f32 / 255.0,
        _ => 1.0,
    }
}

fn mode_of<'a>(node: &'a crate::lumex_ir::UiNode, key: &str, default: &'a str) -> &'a str {
    match node.props.get(key).or(node.props.get("blendMode")) {
        Some(PropValue::Str(s)) => s.rsplit('.').next().unwrap_or(default),
        _ => default,
    }
}

/// Pixel rectangle `(x0, y0, x1, y1)` covering the given bounds grown by `grow`, inside the pixmap.
fn region_of(pixmap: &Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, grow: f32) -> (usize, usize, usize, usize) {
    let (w, h) = (pixmap.width() as f32, pixmap.height() as f32);
    let clamp = |v: f32, max: f32| v.clamp(0.0, max) as usize;
    (clamp((x0 - grow).floor(), w), clamp((y0 - grow).floor(), h), clamp((x1 + grow).ceil(), w), clamp((y1 + grow).ceil(), h))
}

fn map_pixels(pixmap: &mut Pixmap, (x0, y0, x1, y1): (usize, usize, usize, usize), mut f: impl FnMut(Px) -> Px) {
    let width = pixmap.width() as usize;
    let data = pixmap.data_mut();
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width + x) * 4;
            let d = [data[i] as f32 / 255.0, data[i + 1] as f32 / 255.0, data[i + 2] as f32 / 255.0, data[i + 3] as f32 / 255.0];
            let out = f(d);
            let a = out[3].clamp(0.0, 1.0);
            data[i + 3] = (a * 255.0).round() as u8;
            // Keep the premultiplied invariant: no channel above alpha.
            for c in 0..3 {
                data[i + c] = (out[c].clamp(0.0, a) * 255.0).round() as u8;
            }
        }
    }
}

/// Applies `f` to `d` made opaque, then scales the result back by `d`'s coverage.
fn within_coverage(d: Px, f: impl FnOnce(Px) -> Px) -> Px {
    let a = d[3];
    if a <= 0.0 {
        return d;
    }
    let out = f([d[0] / a, d[1] / a, d[2] / a, 1.0]);
    out.map(|c| c * a)
}

/// Flutter's `ColorFilter.matrix`: a 4x5 row-major matrix on unpremultiplied RGBA in 0..=255.
fn color_matrix(m: &[f32], d: Px) -> Px {
    if d[3] <= 0.0 {
        return d;
    }
    let u = [d[0] / d[3] * 255.0, d[1] / d[3] * 255.0, d[2] / d[3] * 255.0, d[3] * 255.0];
    let row = |r: usize| (m[r * 5] * u[0] + m[r * 5 + 1] * u[1] + m[r * 5 + 2] * u[2] + m[r * 5 + 3] * u[3] + m[r * 5 + 4]).clamp(0.0, 255.0) / 255.0;
    let a = row(3);
    [row(0) * a, row(1) * a, row(2) * a, a]
}

/// Porter-Duff and separable/non-separable blend of source `s` over destination `d`, premultiplied.
pub(super) fn blend(s: Px, d: Px, mode: &str) -> Px {
    let (sa, da) = (s[3], d[3]);
    let each = |f: &dyn Fn(f32, f32) -> f32| [f(s[0], d[0]), f(s[1], d[1]), f(s[2], d[2]), f(sa, da)];
    match mode {
        "clear" => [0.0; 4],
        "src" => s,
        "dst" => d,
        "srcOver" => each(&|s, d| s + d * (1.0 - sa)),
        "dstOver" => each(&|s, d| d + s * (1.0 - da)),
        "srcIn" => each(&|s, _| s * da),
        "dstIn" => each(&|_, d| d * sa),
        "srcOut" => each(&|s, _| s * (1.0 - da)),
        "dstOut" => each(&|_, d| d * (1.0 - sa)),
        "srcATop" => {
            let mut out = each(&|s, d| s * da + d * (1.0 - sa));
            out[3] = da;
            out
        }
        "dstATop" => {
            let mut out = each(&|s, d| d * sa + s * (1.0 - da));
            out[3] = sa;
            out
        }
        "xor" => each(&|s, d| s * (1.0 - da) + d * (1.0 - sa)),
        "plus" => each(&|s, d| (s + d).min(1.0)),
        "modulate" => each(&|s, d| s * d),
        "screen" => each(&|s, d| s + d - s * d),
        _ => {
            // Separable modes on unpremultiplied colour: (1-Sa)D + (1-Da)S + SaDa*B(Sc, Dc).
            let un = |c: Px| if c[3] > 0.0 { [c[0] / c[3], c[1] / c[3], c[2] / c[3]] } else { [0.0; 3] };
            let (sc, dc) = (un(s), un(d));
            let mixed: [f32; 3] = match mode {
                "multiply" => [sc[0] * dc[0], sc[1] * dc[1], sc[2] * dc[2]],
                "darken" => [sc[0].min(dc[0]), sc[1].min(dc[1]), sc[2].min(dc[2])],
                "lighten" => [sc[0].max(dc[0]), sc[1].max(dc[1]), sc[2].max(dc[2])],
                "difference" => [(sc[0] - dc[0]).abs(), (sc[1] - dc[1]).abs(), (sc[2] - dc[2]).abs()],
                "exclusion" => [0, 1, 2].map(|i| sc[i] + dc[i] - 2.0 * sc[i] * dc[i]),
                "overlay" => [0, 1, 2].map(|i| hard_light(dc[i], sc[i])),
                "hardLight" => [0, 1, 2].map(|i| hard_light(sc[i], dc[i])),
                "color" => set_lum(sc, lum(dc)),
                "luminosity" => set_lum(dc, lum(sc)),
                "saturation" => set_lum(set_sat(dc, sat(sc)), lum(dc)),
                "hue" => set_lum(set_sat(sc, sat(dc)), lum(dc)),
                // Unknown modes draw the source over.
                _ => return each(&|s, d| s + d * (1.0 - sa)),
            };
            let a = sa + da - sa * da;
            let rgb = [0, 1, 2].map(|i| (1.0 - sa) * d[i] + (1.0 - da) * s[i] + sa * da * mixed[i]);
            [rgb[0], rgb[1], rgb[2], a]
        }
    }
}

fn hard_light(s: f32, d: f32) -> f32 {
    if s <= 0.5 {
        2.0 * s * d
    } else {
        1.0 - 2.0 * (1.0 - s) * (1.0 - d)
    }
}

fn lum(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

fn sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let delta = l - lum(c);
    let c = c.map(|v| v + delta);
    let l = lum(c);
    let (n, x) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
    c.map(|v| {
        let mut v = v;
        if n < 0.0 {
            v = l + (v - l) * l / (l - n).max(1e-6);
        }
        if x > 1.0 {
            v = l + (v - l) * (1.0 - l) / (x - l).max(1e-6);
        }
        v
    })
}

fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    let (n, x) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
    if x - n <= 0.0 {
        return [0.0; 3];
    }
    c.map(|v| (v - n) * s / (x - n))
}

/// Gaussian blur approximated by three box blurs per axis, on premultiplied pixels in `region`.
fn blur(pixmap: &mut Pixmap, region: (usize, usize, usize, usize), sx: f32, sy: f32, clamp_edges: bool) {
    let width = pixmap.width() as usize;
    let (x0, y0, x1, y1) = region;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let data = pixmap.data_mut();
    let rx = box_radius(sx);
    let ry = box_radius(sy);
    let mut line: Vec<[f32; 4]> = Vec::new();
    for _ in 0..3 {
        if rx > 0 {
            for y in y0..y1 {
                line.clear();
                line.extend((x0..x1).map(|x| texel(data, (y * width + x) * 4)));
                let out = box_pass(&line, rx, clamp_edges);
                for (k, x) in (x0..x1).enumerate() {
                    store(data, (y * width + x) * 4, out[k]);
                }
            }
        }
        if ry > 0 {
            for x in x0..x1 {
                line.clear();
                line.extend((y0..y1).map(|y| texel(data, (y * width + x) * 4)));
                let out = box_pass(&line, ry, clamp_edges);
                for (k, y) in (y0..y1).enumerate() {
                    store(data, (y * width + x) * 4, out[k]);
                }
            }
        }
    }
}

/// The radius of each of three box passes that together approximate a Gaussian of `sigma`.
fn box_radius(sigma: f32) -> usize {
    if sigma <= 0.0 {
        return 0;
    }
    let w = (4.0 * sigma * sigma + 1.0).sqrt();
    ((w - 1.0) / 2.0).round().max(1.0) as usize
}

fn texel(data: &[u8], i: usize) -> [f32; 4] {
    [data[i] as f32, data[i + 1] as f32, data[i + 2] as f32, data[i + 3] as f32]
}

fn store(data: &mut [u8], i: usize, v: [f32; 4]) {
    let a = v[3].round().clamp(0.0, 255.0);
    data[i + 3] = a as u8;
    for c in 0..3 {
        data[i + c] = v[c].round().clamp(0.0, a) as u8;
    }
}

/// One moving-average pass of radius `r`. Samples past either end repeat the edge pixel when
/// `clamp_edges` (a backdrop, which continues past its frame) and are transparent otherwise.
fn box_pass(line: &[[f32; 4]], r: usize, clamp_edges: bool) -> Vec<[f32; 4]> {
    let n = line.len() as isize;
    let r = r as isize;
    let span = (2 * r + 1) as f32;
    let at = |i: isize| -> [f32; 4] {
        if (0..n).contains(&i) {
            line[i as usize]
        } else if clamp_edges {
            line[i.clamp(0, n - 1) as usize]
        } else {
            [0.0; 4]
        }
    };
    let mut sum = [0.0f32; 4];
    for i in -r - 1..r {
        let v = at(i);
        for c in 0..4 {
            sum[c] += v[c];
        }
    }
    let mut out = Vec::with_capacity(line.len());
    for i in 0..n {
        let (add, drop) = (at(i + r), at(i - r - 1));
        for c in 0..4 {
            sum[c] += add[c] - drop[c];
        }
        out.push(sum.map(|s| s / span));
    }
    out
}

/// `ShaderMask`: the layer blended with its gradient over the mask's frame (`blendMode`, default
/// `modulate`). Pixels outside the frame are dropped, as the shader covers only the bounds.
fn mask_with_gradient(layer: &mut Pixmap, p: &Placed<'_>) {
    let node = p.node;
    let f = p.frame;
    let Some(PropValue::List(items)) = node.props.get("maskGradient") else { return };
    let colors: Vec<kit::Rgba> = items
        .iter()
        .filter_map(|v| match v {
            PropValue::Color(c) => Some((c.r, c.g, c.b, c.a)),
            other => rgb(Some(other)).map(|(r, g, b)| (r, g, b, 255)),
        })
        .collect();
    if colors.len() < 2 {
        return;
    }
    let point = |key: &str, default: (f32, f32)| match node.props.get(key) {
        Some(PropValue::Str(name)) => alignment_of(&crate::lumex_ir::UiNode::new("Align").prop("alignment", PropValue::Str(name.clone()))),
        _ => default,
    };
    let Some(mut mask) = Pixmap::new(layer.width(), layer.height()) else { return };
    let bounds = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    kit::fill_gradient(&mut mask, bounds, 0.0, &colors, point("maskBegin", (0.0, 0.5)), point("maskEnd", (1.0, 0.5)), clip_rect(p.clip));
    let mode = mode_of(node, "blendMode", "modulate").to_string();
    let width = layer.width() as usize;
    let region = (0, 0, width, layer.height() as usize);
    let mask_data = mask.data().to_vec();
    let mut index = 0usize;
    map_pixels(layer, region, |d| {
        let i = index * 4;
        index += 1;
        let s = [mask_data[i] as f32 / 255.0, mask_data[i + 1] as f32 / 255.0, mask_data[i + 2] as f32 / 255.0, mask_data[i + 3] as f32 / 255.0];
        within_coverage(d, |opaque| blend(s, opaque, &mode))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn src_in_tints_by_destination_alpha() {
        let out = blend([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.5, 0.5], "srcIn");
        assert_eq!(out, [0.5, 0.0, 0.0, 0.5]);
    }

    #[test]
    fn saturation_with_grey_makes_grayscale() {
        let out = blend([0.5, 0.5, 0.5, 1.0], [1.0, 0.0, 0.0, 1.0], "saturation");
        assert!((out[0] - out[1]).abs() < 1e-4 && (out[1] - out[2]).abs() < 1e-4, "{out:?}");
    }

    #[test]
    fn identity_matrix_keeps_colour() {
        let m = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let out = color_matrix(&m, [0.2, 0.4, 0.6, 1.0]);
        for (a, b) in out.iter().zip([0.2, 0.4, 0.6, 1.0]) {
            assert!((a - b).abs() < 1e-4);
        }
    }

    #[test]
    fn a_clamped_blur_keeps_a_flat_backdrop_flat() {
        let line = vec![[100.0, 50.0, 25.0, 255.0]; 8];
        for v in box_pass(&line, 3, true) {
            assert!((v[3] - 255.0).abs() < 1e-3 && (v[0] - 100.0).abs() < 1e-3, "{v:?}");
        }
    }

    #[test]
    fn colour_filters_leave_transparent_pixels_clear() {
        assert_eq!(within_coverage([0.0; 4], |o| blend([0.5, 0.5, 0.5, 1.0], o, "saturation")), [0.0; 4]);
    }

    #[test]
    fn blur_spreads_a_dot() {
        let mut pm = Pixmap::new(21, 21).unwrap();
        let i = (10 * 21 + 10) * 4;
        pm.data_mut()[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
        blur(&mut pm, (0, 0, 21, 21), 2.0, 2.0, false);
        let d = pm.data();
        assert!(d[i + 3] < 255 && d[i + 3] > 0, "centre fades");
        assert!(d[((10 * 21) + 13) * 4 + 3] > 0, "neighbours pick it up");
    }
}
