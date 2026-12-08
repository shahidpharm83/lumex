//! Visual system of the native renderer, shared by every Lumex app: the default palette,
//! the type scale (Material-style text styles), font weights, corner radii, elevation
//! shadows, and the anti-aliased rounded painting widgets are drawn with.

use std::sync::OnceLock;

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, Point, Rect,
    SpreadMode, Stroke, Transform,
};

pub type Rgb = (u8, u8, u8);
/// A colour with its alpha (255 is opaque).
pub type Rgba = (u8, u8, u8, u8);

/// Default colours for a dark theme. Apps can override any of them with tokens or props.
pub mod palette {
    use super::Rgb;

    /// Behind everything.
    pub const WINDOW: Rgb = (22, 22, 26);
    /// Cards, panels and menus.
    pub const SURFACE: Rgb = (31, 32, 39);
    /// Tonal buttons and other raised controls.
    pub const SURFACE_HIGH: Rgb = (46, 48, 58);
    /// Text fields.
    pub const INPUT: Rgb = (36, 38, 46);
    /// Hairlines and control borders.
    pub const OUTLINE: Rgb = (70, 72, 84);
    pub const PRIMARY: Rgb = (138, 180, 248);
    pub const ON_PRIMARY: Rgb = (12, 34, 70);
    pub const ON_SURFACE: Rgb = (231, 231, 236);
    pub const ON_SURFACE_MUTED: Rgb = (152, 154, 168);
    pub const PLACEHOLDER: Rgb = (112, 114, 128);
    /// Fill of generic leaf nodes that have no style of their own.
    pub const LEAF: Rgb = (58, 60, 70);
}

/// Mixes `color` toward `toward` by `amount` (0 keeps `color`, 1 gives `toward`).
pub fn mix(color: Rgb, toward: Rgb, amount: f32) -> Rgb {
    let t = amount.clamp(0.0, 1.0);
    let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    (lerp(color.0, toward.0), lerp(color.1, toward.1), lerp(color.2, toward.2))
}

/// Font weight classes. Medium and semibold share the Segoe UI Semibold face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Light,
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    fn face(self) -> usize {
        match self {
            Weight::Light => 0,
            Weight::Regular => 1,
            Weight::Medium | Weight::Semibold => 2,
            Weight::Bold => 3,
        }
    }
}

/// Reads a weight from a prop: "light", "regular", "medium", "semibold", "bold", or "w300"…"w900".
pub fn weight_from_str(value: &str) -> Option<Weight> {
    match value.trim().to_ascii_lowercase().as_str() {
        "light" | "w300" | "300" => Some(Weight::Light),
        "normal" | "regular" | "w400" | "400" => Some(Weight::Regular),
        "medium" | "w500" | "500" => Some(Weight::Medium),
        "semibold" | "w600" | "600" => Some(Weight::Semibold),
        "bold" | "w700" | "700" | "w800" | "800" | "w900" | "900" => Some(Weight::Bold),
        _ => None,
    }
}

/// One step of the type scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: Weight,
    /// Secondary text: drawn in the muted colour unless the node sets its own colour.
    pub muted: bool,
}

/// The Material type scale with a dense desktop body size, plus `caption` for helper text.
pub fn text_style(name: &str) -> Option<TextStyle> {
    use Weight::*;
    let (size, weight, muted) = match name.trim() {
        "displayLarge" => (57.0, Regular, false),
        "displayMedium" => (45.0, Regular, false),
        "displaySmall" => (36.0, Regular, false),
        "headlineLarge" => (32.0, Regular, false),
        "headlineMedium" => (28.0, Regular, false),
        "headlineSmall" => (24.0, Regular, false),
        "titleLarge" => (20.0, Medium, false),
        "titleMedium" => (16.0, Medium, false),
        "titleSmall" => (14.0, Medium, false),
        "bodyLarge" => (15.0, Regular, false),
        "bodyMedium" => (13.5, Regular, false),
        "bodySmall" => (12.0, Regular, true),
        "labelLarge" => (13.5, Medium, false),
        "labelMedium" => (12.0, Medium, false),
        "labelSmall" => (11.0, Medium, true),
        "caption" => (11.5, Regular, true),
        _ => return None,
    };
    Some(TextStyle { size, weight, muted })
}

const FACE_PATHS: [&[&str]; 4] = [
    // Light
    &[
        "C:/Windows/Fonts/segoeuil.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ],
    // Regular
    &[
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
        "/system/fonts/Roboto-Regular.ttf",
    ],
    // Semibold
    &[
        "C:/Windows/Fonts/seguisb.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
    ],
    // Bold
    &[
        "C:/Windows/Fonts/segoeuib.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "/system/fonts/Roboto-Bold.ttf",
    ],
];

static FACES: OnceLock<[Option<fontdue::Font>; 4]> = OnceLock::new();

/// The font for a weight. A missing face falls back to the regular one, so text always draws.
pub fn font_for(weight: Weight) -> Option<&'static fontdue::Font> {
    let faces = FACES.get_or_init(|| {
        FACE_PATHS.map(|candidates| {
            candidates.iter().find_map(|path| {
                let bytes = std::fs::read(path).ok()?;
                fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()
            })
        })
    });
    faces[weight.face()].as_ref().or(faces[1].as_ref())
}

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The area painting may reach, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipRect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

/// Rounded rectangle as a path. Corners are cubic curves, so the edges stay smooth at any size.
pub fn rounded_path(b: Bounds, radius: f32) -> Option<Path> {
    let (x, y, w, h) = (b.x, b.y, b.w.max(0.0), b.h.max(0.0));
    let r = radius.max(0.0).min(w / 2.0).min(h / 2.0);
    let k = 0.5523 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

enum Masking {
    /// Entirely outside the clip: nothing to draw.
    Skip,
    /// Entirely inside the clip: draw without a mask.
    Free,
    /// Crosses the clip edge: draw through this mask.
    Masked(Mask),
}

fn masking(pixmap: &Pixmap, clip: ClipRect, b: Bounds) -> Masking {
    let (x1, y1) = (b.x + b.w, b.y + b.h);
    if x1 <= clip.x0 || y1 <= clip.y0 || b.x >= clip.x1 || b.y >= clip.y1 {
        return Masking::Skip;
    }
    if b.x >= clip.x0 && b.y >= clip.y0 && x1 <= clip.x1 && y1 <= clip.y1 {
        return Masking::Free;
    }
    let Some(mut mask) = Mask::new(pixmap.width(), pixmap.height()) else { return Masking::Skip };
    if let Some(rect) = Rect::from_ltrb(clip.x0, clip.y0, clip.x1, clip.y1) {
        mask.fill_path(&PathBuilder::from_rect(rect), FillRule::Winding, false, Transform::identity());
    }
    Masking::Masked(mask)
}

fn solid(color: Rgb, alpha: u8) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(color.0, color.1, color.2, alpha);
    paint.anti_alias = true;
    paint
}

/// Fills a rounded rectangle with `color` at `alpha` (255 is opaque), clipped to `clip`.
pub fn fill_rounded(pixmap: &mut Pixmap, b: Bounds, radius: f32, color: Rgb, alpha: u8, clip: ClipRect) {
    let Some(path) = rounded_path(b, radius) else { return };
    let paint = solid(color, alpha);
    match masking(pixmap, clip, b) {
        Masking::Skip => {}
        Masking::Free => pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None),
        Masking::Masked(mask) => pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), Some(&mask)),
    }
}

/// Fills a rounded rectangle with a linear gradient through `colors` (evenly spaced) from `start`
/// to `end`, each a fraction `(x, y)` of the bounds (`(0, 0.5)` is the left edge's middle).
pub fn fill_gradient(pixmap: &mut Pixmap, b: Bounds, radius: f32, colors: &[Rgba], start: (f32, f32), end: (f32, f32), clip: ClipRect) {
    let Some(path) = rounded_path(b, radius) else { return };
    let last = colors.len().saturating_sub(1).max(1) as f32;
    let stops: Vec<GradientStop> = colors
        .iter()
        .enumerate()
        .map(|(i, c)| GradientStop::new(i as f32 / last, Color::from_rgba8(c.0, c.1, c.2, c.3)))
        .collect();
    let at = |(fx, fy): (f32, f32)| Point::from_xy(b.x + fx * b.w, b.y + fy * b.h);
    let Some(shader) = LinearGradient::new(at(start), at(end), stops, SpreadMode::Pad, Transform::identity()) else { return };
    let mut paint = Paint::default();
    paint.shader = shader;
    paint.anti_alias = true;
    match masking(pixmap, clip, b) {
        Masking::Skip => {}
        Masking::Free => pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None),
        Masking::Masked(mask) => pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), Some(&mask)),
    }
}

/// Strokes a rounded rectangle's outline inside its bounds, `width` px thick.
pub fn stroke_rounded(pixmap: &mut Pixmap, b: Bounds, radius: f32, width: f32, color: Rgb, clip: ClipRect) {
    let half = width / 2.0;
    let inner = Bounds { x: b.x + half, y: b.y + half, w: b.w - width, h: b.h - width };
    let Some(path) = rounded_path(inner, (radius - half).max(0.0)) else { return };
    let paint = solid(color, 255);
    let stroke = Stroke { width, ..Stroke::default() };
    match masking(pixmap, clip, b) {
        Masking::Skip => {}
        Masking::Free => pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None),
        Masking::Masked(mask) => pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), Some(&mask)),
    }
}

/// Soft drop shadow for a raised surface. Higher elevations are larger, further offset and darker.
/// Drawn as a stack of slightly larger translucent rounded rectangles, which reads as a blur.
pub fn shadow(pixmap: &mut Pixmap, b: Bounds, radius: f32, elevation: f32, clip: ClipRect) {
    shadow_tinted(pixmap, b, radius, elevation, (0, 0, 0), clip);
}

/// [`shadow`] in a given colour (Flutter's `shadowColor`).
pub fn shadow_tinted(pixmap: &mut Pixmap, b: Bounds, radius: f32, elevation: f32, color: Rgb, clip: ClipRect) {
    if elevation <= 0.0 {
        return;
    }
    let layers = (elevation * 2.0).ceil().clamp(2.0, 10.0) as usize;
    let spread = elevation * 2.5;
    let offset_y = elevation * 1.2;
    let total = (0.08 + 0.05 * elevation).min(0.42);
    let alpha = ((total / layers as f32) * 255.0).round().clamp(1.0, 255.0) as u8;
    for layer in 0..layers {
        let grow = spread * (layer as f32 + 1.0) / layers as f32;
        let expanded = Bounds {
            x: b.x - grow,
            y: b.y + offset_y - grow,
            w: b.w + 2.0 * grow,
            h: b.h + 2.0 * grow,
        };
        fill_rounded(pixmap, expanded, radius + grow, color, alpha, clip);
    }
}

/// Strokes a connected polyline (used for check marks), with round joins and caps.
pub fn stroke_polyline(pixmap: &mut Pixmap, points: &[(f32, f32)], width: f32, color: Rgb, clip: ClipRect) {
    let Some((first, rest)) = points.split_first() else { return };
    let mut pb = PathBuilder::new();
    pb.move_to(first.0, first.1);
    for point in rest {
        pb.line_to(point.0, point.1);
    }
    let Some(path) = pb.finish() else { return };
    let paint = solid(color, 255);
    let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
    let (min_x, min_y) = points.iter().fold((f32::MAX, f32::MAX), |(a, b), p| (a.min(p.0), b.min(p.1)));
    let (max_x, max_y) = points.iter().fold((f32::MIN, f32::MIN), |(a, b), p| (a.max(p.0), b.max(p.1)));
    let bounds = Bounds { x: min_x, y: min_y, w: max_x - min_x, h: max_y - min_y };
    match masking(pixmap, clip, bounds) {
        Masking::Skip => {}
        Masking::Free => pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None),
        Masking::Masked(mask) => pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), Some(&mask)),
    }
}
