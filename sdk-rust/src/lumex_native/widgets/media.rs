//! `Image`: draws a PNG file from the project. Props: `image` (required, a path relative to the
//! project root or absolute), `width`, `height`, `fit` (`contain` default, `cover`, `fill`,
//! `fitWidth`, `fitHeight`, `none`, `scaleDown`), `opacity` (0..1).
//!
//! Only PNG is decoded (tiny-skia's PNG support). JPEG, SVG and network URLs are not loaded; their
//! frame shows a broken-image placeholder, and `errorBuilder` is not called.

use super::*;
use std::cell::RefCell;
use tiny_skia::{FilterQuality, Pattern, SpreadMode};

const DEFAULT_IMAGE_SIZE: f32 = 96.0;
const PLACEHOLDER_ICON: f32 = 24.0;

thread_local! {
    static ASSET_ROOT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static IMAGES: RefCell<HashMap<String, Option<Rc<Pixmap>>>> = RefCell::new(HashMap::new());
}

/// Sets the folder that relative `image` paths are read from. Called with the project root.
pub fn set_asset_root(root: &Path) {
    ASSET_ROOT.with(|r| *r.borrow_mut() = Some(root.to_path_buf()));
}

/// The decoded image for `name`, cached after the first read. `None` if it is missing or not a PNG.
fn load(name: &str) -> Option<Rc<Pixmap>> {
    if let Some(hit) = IMAGES.with(|c| c.borrow().get(name).cloned()) {
        return hit;
    }
    let path = {
        let candidate = Path::new(name);
        if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            ASSET_ROOT.with(|r| r.borrow().clone()).unwrap_or_default().join(candidate)
        }
    };
    let decoded = std::fs::read(&path).ok().and_then(|bytes| Pixmap::decode_png(&bytes).ok()).map(Rc::new);
    IMAGES.with(|c| c.borrow_mut().insert(name.to_string(), decoded.clone()));
    decoded
}

/// Size of an image before its `width`/`height` props apply: the file's pixel size, or a square.
pub fn measure(node: &UiNode) -> (f32, f32) {
    let natural = text_of(node, "image").and_then(load).map(|img| (img.width() as f32, img.height() as f32));
    let (nw, nh) = natural.unwrap_or((DEFAULT_IMAGE_SIZE, DEFAULT_IMAGE_SIZE));
    (length(node.props.get("width")).unwrap_or(nw), length(node.props.get("height")).unwrap_or(nh))
}

/// The scaled size and origin of the image inside `frame` for the node's `fit`.
fn fitted(fit: &str, frame: Frame, iw: f32, ih: f32) -> (f32, f32, f32, f32) {
    let (fw, fh) = (frame.w, frame.h);
    let (sx, sy) = match fit {
        "fill" => (fw / iw, fh / ih),
        "cover" => {
            let s = (fw / iw).max(fh / ih);
            (s, s)
        }
        "fitWidth" => {
            let s = fw / iw;
            (s, s)
        }
        "fitHeight" => {
            let s = fh / ih;
            (s, s)
        }
        "none" => (1.0, 1.0),
        "scaleDown" => {
            let s = (fw / iw).min(fh / ih).min(1.0);
            (s, s)
        }
        _ => {
            let s = (fw / iw).min(fh / ih);
            (s, s)
        }
    };
    let (dw, dh) = (iw * sx, ih * sy);
    (sx, sy, frame.x + (fw - dw) / 2.0, frame.y + (fh - dh) / 2.0)
}

/// Paints the image (or a placeholder) into the widget's frame, clipped to its clip box.
pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>) {
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let Some(img) = text_of(p.node, "image").and_then(load) else {
        kit::fill_rounded(pixmap, Bounds { x: f.x, y: f.y, w: f.w, h: f.h }, 4.0, palette::SURFACE_HIGH, 255, clip);
        let size = PLACEHOLDER_ICON.min(f.w).min(f.h);
        let glyph = Frame { x: f.x + (f.w - size) / 2.0, y: f.y + (f.h - size) / 2.0, w: size, h: size, depth: f.depth };
        draw_glyph(pixmap, "broken_image", glyph, palette::ON_SURFACE_MUTED, p.clip);
        return;
    };
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let fit = text_of(p.node, "fit").unwrap_or("contain");
    let (sx, sy, ox, oy) = fitted(fit, f, iw, ih);
    // Only the part inside the frame, the clip box and the picture itself is drawn.
    let x0 = f.x.max(p.clip.x0).max(ox);
    let y0 = f.y.max(p.clip.y0).max(oy);
    let x1 = (f.x + f.w).min(p.clip.x1).min(ox + iw * sx);
    let y1 = (f.y + f.h).min(p.clip.y1).min(oy + ih * sy);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let opacity = number(p.node.props.get("opacity")).unwrap_or(1.0).clamp(0.0, 1.0);
    let shader = Pattern::new(img.as_ref().as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, opacity, Transform::from_row(sx, 0.0, 0.0, sy, ox, oy));
    let paint = Paint { shader, ..Paint::default() };
    if let Some(rect) = Rect::from_ltrb(x0, y0, x1, y1) {
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }
}
