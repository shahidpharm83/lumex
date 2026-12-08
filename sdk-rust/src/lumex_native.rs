//! Native window renderer: lays out a `UiNode` tree from its props and paints it
//! with tiny-skia into a softbuffer surface. No WebView, no external UI runtime.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tiny_skia::{Color, FilterQuality, Paint, Pixmap, PixmapPaint, PremultipliedColorU8, Rect, Transform};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::compiler::ProjectRuntime;
use crate::lumex_ir::{UiNode, UiTree};
use crate::lumex_style::{self as kit, palette, Bounds, ClipRect, Rgb, Weight};
use crate::lumex_ui_runtime::{ColorValue, PropValue};

mod effects;
mod picker;
mod refresh;
mod viewer;
mod widgets;

const PAD: f32 = 8.0;
const ICON_SIZE: f32 = 16.0;
const ICON_GAP: f32 = 4.0;
/// Finger movement (px) beyond which a touch counts as a drag, not a tap.
const TAP_SLOP: f32 = 12.0;
const MIN_ITEM: f32 = 24.0;
const BACKGROUND: (u8, u8, u8) = palette::WINDOW;
const LEAF_FILL: (u8, u8, u8) = palette::LEAF;
const TEXT_SIZE: f32 = 14.0;
const TEXT_COLOR: (u8, u8, u8) = palette::ON_SURFACE;
const EDITOR_BG: (u8, u8, u8) = (30, 30, 30);
const GUTTER_BG: (u8, u8, u8) = (37, 37, 38);
const EDITOR_GUTTER: f32 = 48.0;
const EDITOR_PAD: f32 = 4.0;
const EDITOR_LINE_H: f32 = 19.0;
const EDITOR_SIZE: f32 = 14.0;
const EDITOR_TEXT_COLOR: (u8, u8, u8) = (212, 212, 212);
const LINE_NUMBER_COLOR: (u8, u8, u8) = (110, 110, 120);
const BUTTON_FILL: (u8, u8, u8) = palette::SURFACE_HIGH;
const INPUT_FILL: (u8, u8, u8) = palette::INPUT;
const INPUT_BORDER: (u8, u8, u8) = palette::OUTLINE;
const PLACEHOLDER_COLOR: (u8, u8, u8) = palette::PLACEHOLDER;
const DIVIDER_COLOR: (u8, u8, u8) = palette::OUTLINE;
const CHECK_BOX: (u8, u8, u8) = palette::OUTLINE;
const CHECK_ON: (u8, u8, u8) = palette::PRIMARY;

pub type Tokens = HashMap<String, (u8, u8, u8)>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub depth: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clip {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    /// How far content may reach right and down before an overflow-hidden or scrolling
    /// ancestor cuts it off. Used only to decide how far the window pans; infinite when unlimited.
    pub rx: f32,
    pub ry: f32,
}

impl Clip {
    fn of(frame: Frame) -> Self {
        Self {
            x0: frame.x,
            y0: frame.y,
            x1: frame.x + frame.w,
            y1: frame.y + frame.h,
            rx: f32::INFINITY,
            ry: f32::INFINITY,
        }
    }

    fn intersect(self, other: Clip) -> Clip {
        Clip {
            x0: self.x0.max(other.x0),
            y0: self.y0.max(other.y0),
            x1: self.x1.min(other.x1),
            y1: self.y1.min(other.y1),
            rx: self.rx.min(other.rx),
            ry: self.ry.min(other.ry),
        }
    }

    fn is_empty(self) -> bool {
        self.x1 <= self.x0 || self.y1 <= self.y0
    }
}

#[derive(Debug)]
pub struct Placed<'a> {
    pub node: &'a UiNode,
    pub frame: Frame,
    pub clip: Clip,
    /// A scroll thumb drawn for the `overflowY` container `node`, not the node itself.
    pub thumb: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Dim {
    Px(f32),
    Pct(f32),
}

/// Per-side spacing, read from CSS-style shorthand: `8`, `"8px"`, `"0 8px"`,
/// `"4px 8px 4px"`, or `"1px 2px 3px 4px"` (top, right, bottom, left).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Edges {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}

impl Edges {
    fn uniform(v: f32) -> Self {
        Edges { top: v, right: v, bottom: v, left: v }
    }
    fn horizontal(&self) -> f32 {
        self.left + self.right
    }
    fn vertical(&self) -> f32 {
        self.top + self.bottom
    }
}

/// A length in px: a number, or a string such as `"12"` or `"12px"`.
fn length(value: Option<&PropValue>) -> Option<f32> {
    match value? {
        PropValue::Str(s) => s.trim().trim_end_matches("px").trim().parse::<f32>().ok(),
        other => number(Some(other)),
    }
}

fn edges(value: Option<&PropValue>, default: Edges) -> Edges {
    let Some(value) = value else { return default };
    if let Some(v) = length(Some(value)) {
        return Edges::uniform(v);
    }
    let PropValue::Str(s) = value else { return default };
    let parts: Option<Vec<f32>> = s.split_whitespace().map(|t| length(Some(&PropValue::Str(t.to_string())))).collect();
    match parts.as_deref() {
        Some([a]) => Edges::uniform(*a),
        Some([v, h]) => Edges { top: *v, right: *h, bottom: *v, left: *h },
        Some([t, h, b]) => Edges { top: *t, right: *h, bottom: *b, left: *h },
        Some([t, r, b, l]) => Edges { top: *t, right: *r, bottom: *b, left: *l },
        _ => default,
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Style {
    padding: Edges,
    gap: f32,
    width: Option<Dim>,
    height: Option<Dim>,
    min_width: Option<Dim>,
    max_width: Option<Dim>,
    min_height: Option<Dim>,
    max_height: Option<Dim>,
    /// Row only: children flow onto new lines instead of overflowing.
    wrap: bool,
    background: Option<(u8, u8, u8)>,
    color: Option<(u8, u8, u8)>,
    font_size: f32,
    weight: Weight,
    /// Secondary text, drawn muted unless the node sets its own colour.
    muted: bool,
    /// Corner radius of the background, outline and shadow.
    radius: f32,
    /// Shadow depth; 0 is flat.
    elevation: f32,
    /// Outline colour and width, when the node has one.
    border: Option<(Rgb, f32)>,
    /// Button look: "filled", "tonal" (default), "outlined", "text" or "icon".
    variant: String,
    /// Greys the node out and ignores hover.
    disabled: bool,
    /// Extra px after every character (`letterSpacing`) and after every space (`wordSpacing`).
    letter_spacing: f32,
    word_spacing: f32,
}

/// Applies `minWidth`/`maxWidth`-style limits. Percent limits resolve against `available`.
fn clamp_size(value: f32, min: Option<Dim>, max: Option<Dim>, available: f32) -> f32 {
    let mut v = value;
    if let Some(min) = resolve(min, available) {
        v = v.max(min);
    }
    if let Some(max) = resolve(max, available) {
        v = v.min(max);
    }
    v.max(0.0)
}

fn number(value: Option<&PropValue>) -> Option<f32> {
    match value? {
        PropValue::Int(i) => Some(*i as f32),
        PropValue::Float(f) => Some(*f as f32),
        _ => None,
    }
}

/// A width or height: a number or `"48px"`-style length (pixels), or `"50%"` of the parent.
fn dimension(value: Option<&PropValue>) -> Option<Dim> {
    let value = value?;
    if let PropValue::Str(s) = value {
        if let Some(percent) = s.trim().strip_suffix('%') {
            return percent.trim().parse::<f32>().ok().map(|p| Dim::Pct(p / 100.0));
        }
    }
    length(Some(value)).map(Dim::Px)
}

fn rgb(value: Option<&PropValue>) -> Option<(u8, u8, u8)> {
    match value? {
        PropValue::Color(c) => Some((c.r, c.g, c.b)),
        // Material palette names such as "blueGrey.400" or "white".
        PropValue::Str(name) => crate::lumex_ui_library::material_color_rgb(name),
        _ => None,
    }
}

fn style_of(node: &UiNode) -> Style {
    let prop = |key: &str| node.props.get(key);
    let kind = node.kind.as_str();
    let variant = text_prop(prop("variant")).unwrap_or(default_variant(kind)).to_string();
    let text = text_prop(prop("style")).or(text_prop(prop("textStyle"))).and_then(kit::text_style);
    let base = default_text(kind);
    Style {
        padding: edges(prop("padding"), default_padding(kind)),
        // `spacing` is Flutter's name for the gap between a Row's or Column's children. The default is
        // a Lumex choice, not Flutter's (0): existing Lumex screens rely on it.
        gap: length(prop("gap")).or_else(|| length(prop("spacing"))).unwrap_or(PAD),
        width: dimension(prop("width")),
        height: dimension(prop("height")),
        min_width: dimension(prop("minWidth")),
        max_width: dimension(prop("maxWidth")),
        min_height: dimension(prop("minHeight")),
        max_height: dimension(prop("maxHeight")),
        wrap: matches!(prop("wrap"), Some(PropValue::Bool(true))),
        background: rgb(prop("background")).or_else(|| rgb(prop("backgroundColor"))),
        color: rgb(prop("color")),
        // `textScaler: TextScaler.linear(1.2)` (or the older `textScaleFactor`) scales the text.
        font_size: number(prop("fontSize")).unwrap_or(text.map_or(base.size, |t| t.size))
            * number(prop("textScaler")).or_else(|| number(prop("textScaleFactor"))).filter(|s| *s > 0.0).unwrap_or(1.0),
        weight: weight_prop(prop("fontWeight")).unwrap_or(text.map_or(base.weight, |t| t.weight)),
        muted: text.map_or(base.muted, |t| t.muted),
        radius: length(prop("borderRadius")).unwrap_or_else(|| if variant == "fab" && is_labelled_control(kind) { fab_metrics(node).1 } else { default_radius(kind, &variant) }),
        elevation: length(prop("elevation")).unwrap_or_else(|| default_elevation(kind)),
        border: border_of(node, &variant),
        disabled: matches!(prop("disabled"), Some(PropValue::Bool(true))),
        letter_spacing: number(prop("letterSpacing")).unwrap_or(0.0),
        word_spacing: number(prop("wordSpacing")).unwrap_or(0.0),
        variant,
    }
}

/// The text style of one text slot (`title`, `subtitle`, `label`, ...): a lowered
/// `titleTextStyle` gives `titleStyle` (a type-scale name), `titleFontSize`, `titleFontWeight`
/// and `titleColor`. Unset parts keep `size`, `weight` and `color`.
pub(crate) fn slot_text(node: &UiNode, slot: &str, size: f32, weight: Weight, color: Option<Rgb>) -> (f32, Weight, Option<Rgb>) {
    let prop = |part: &str| node.props.get(&format!("{slot}{part}"));
    let scale = text_prop(prop("Style")).and_then(kit::text_style);
    let size = number(prop("FontSize")).or(scale.map(|t| t.size)).unwrap_or(size);
    let weight = weight_prop(prop("FontWeight")).or(scale.map(|t| t.weight)).unwrap_or(weight);
    (size, weight, rgb(prop("Color")).or(color))
}

fn text_prop(value: Option<&PropValue>) -> Option<&str> {
    match value? {
        PropValue::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

fn weight_prop(value: Option<&PropValue>) -> Option<Weight> {
    match value? {
        PropValue::Str(s) => kit::weight_from_str(s),
        PropValue::Int(i) => kit::weight_from_str(&i.to_string()),
        _ => None,
    }
}

/// Type scale of a node with no `style` prop: buttons are labels, everything else body text.
fn default_text(kind: &str) -> kit::TextStyle {
    let name = if is_labelled_control(kind) { "labelLarge" } else { "bodyMedium" };
    kit::text_style(name).unwrap_or(kit::TextStyle { size: TEXT_SIZE, weight: Weight::Regular, muted: false })
}

fn default_variant(kind: &str) -> &'static str {
    if is_labelled_control(kind) {
        "tonal"
    } else {
        ""
    }
}

/// Corner radius when the node sets none: controls are softly rounded, cards more so.
fn default_radius(kind: &str, variant: &str) -> f32 {
    match kind {
        "Card" => 12.0,
        "AppBar" | "ListTile" => 0.0,
        "TextField" | "TextArea" => 8.0,
        "Checkbox" => 4.0,
        "Divider" => 0.0,
        _ if is_labelled_control(kind) && variant == "icon" => 16.0,
        _ if is_labelled_control(kind) && variant == "fab" => 28.0,
        _ if is_labelled_control(kind) => 8.0,
        _ => 6.0,
    }
}

/// Shadow depth when the node sets none: cards and menus lift off the surface, controls sit flat.
fn default_elevation(kind: &str) -> f32 {
    match kind {
        "Card" => 1.0,
        "Drawer" => 8.0,
        "AppBar" => 2.0,
        _ => 0.0,
    }
}

/// The outline a node draws: its own `borderWidth`/`borderColor`, else the default for inputs and outlined buttons.
fn border_of(node: &UiNode, variant: &str) -> Option<(Rgb, f32)> {
    let prop = |key: &str| node.props.get(key);
    // `border: none` (or Flutter's `BorderSide.none` / `InputBorder.none`) removes even a default outline.
    if matches!(prop("border"), Some(PropValue::Str(s)) if s.trim().eq_ignore_ascii_case("none") || s.trim() == "0") {
        return None;
    }
    if prop("borderWidth").is_some() || prop("borderColor").is_some() {
        let width = length(prop("borderWidth")).unwrap_or(1.0);
        return Some((rgb(prop("borderColor")).unwrap_or(palette::OUTLINE), width));
    }
    match node.kind.as_str() {
        "TextField" | "TextArea" => Some((palette::OUTLINE, 1.0)),
        "Button" | "DropdownButton" if variant == "outlined" => Some((palette::OUTLINE, 1.0)),
        "Card" if variant == "outlined" => Some((palette::OUTLINE, 1.0)),
        _ => None,
    }
}

/// Children of a Row, and of a labelled control (icons before its label), lay out left to right.
fn is_row(kind: &str) -> bool {
    kind == "Row" || is_labelled_control(kind)
}

fn fixed(dim: Option<Dim>) -> Option<f32> {
    match dim? {
        Dim::Px(v) => Some(v),
        Dim::Pct(_) => None,
    }
}

fn resolve(dim: Option<Dim>, available: f32) -> Option<f32> {
    match dim? {
        Dim::Px(v) => Some(v),
        Dim::Pct(p) => Some(p * available),
    }
}

/// The visible text of a node. An unlabelled node shows nothing, not its kind name.
fn label_of(node: &UiNode) -> &str {
    node.label.as_str()
}

fn text_size(text: &str, size: f32) -> (f32, f32) {
    let width = match font() {
        Some(font) => text.chars().map(|c| font.metrics(c, size).advance_width).sum::<f32>(),
        None => text.chars().count() as f32 * size * 0.55,
    };
    (width + 2.0 * PAD, size * 1.4 + 4.0)
}

/// Whether a `Text` breaks its label into lines that fit the width it is given. As in Flutter,
/// text wraps (`softWrap`, default true; `wrapText` is the older name) unless `softWrap: false`
/// or `maxLines: 1`. Explicit newlines always start a new line.
fn is_wrapping_text(node: &UiNode) -> bool {
    if node.kind != "Text" {
        return false;
    }
    let off = |key: &str| matches!(node.props.get(key), Some(PropValue::Bool(false)));
    !off("softWrap") && !off("wrapText") && max_lines(node) != Some(1)
}

/// `maxLines`, when set to a positive number.
fn max_lines(node: &UiNode) -> Option<usize> {
    number(node.props.get("maxLines")).filter(|n| *n >= 1.0).map(|n| n as usize)
}

/// The face a node's text is drawn in, so it is measured in the same one.
fn face_for(style: &Style) -> Option<&'static fontdue::Font> {
    kit::font_for(style.weight).or_else(font)
}

/// The advance width of `text` at `size` in `face`: what a Flutter `Text` measures, with no padding.
fn advance(face: Option<&fontdue::Font>, text: &str, size: f32) -> f32 {
    match face {
        Some(face) => text_width(face, text, size),
        None => text.chars().count() as f32 * size * 0.55,
    }
}

/// The width of `text` drawn in `style`: its advance plus any letter and word spacing.
fn spaced_advance(face: Option<&fontdue::Font>, text: &str, style: &Style) -> f32 {
    advance(face, text, style.font_size) + extra_spacing(text, style)
}

/// The px that `letterSpacing` and `wordSpacing` add to `text`.
fn extra_spacing(text: &str, style: &Style) -> f32 {
    if style.letter_spacing == 0.0 && style.word_spacing == 0.0 {
        return 0.0;
    }
    let chars = text.chars().count() as f32;
    let spaces = text.chars().filter(|c| *c == ' ').count() as f32;
    style.letter_spacing * chars + style.word_spacing * spaces
}

/// A `Text` line box, as Flutter sizes one: the distance from the top of a line to its baseline,
/// and the line's height. Both come from the metrics of the face the text is drawn in (ascent,
/// descent and line gap, the gap split evenly above and below). `lineHeight` (Flutter's
/// `TextStyle.height`) makes each line `lineHeight × fontSize` tall, scaling ascent and descent
/// in proportion, as Flutter's default leading distribution does.
fn line_box(node: &UiNode, style: &Style) -> (f32, f32) {
    let size = style.font_size;
    let (ascent, natural) = match face_for(style).and_then(|f| f.horizontal_line_metrics(size)) {
        Some(m) => (m.ascent + m.line_gap.max(0.0) / 2.0, m.new_line_size),
        None => (size * 0.93, size * 1.17),
    };
    match number(node.props.get("lineHeight")).filter(|m| *m > 0.0) {
        Some(multiple) if natural > 0.0 => {
            let line = size * multiple;
            (ascent * line / natural, line)
        }
        _ => (ascent, natural),
    }
}

/// Where a `Text` laid out at `top` draws its first baseline.
fn text_baseline(top: f32, node: &UiNode) -> f32 {
    let style = style_of(node);
    top + style.padding.top + line_box(node, &style).0
}

/// A Text's lines at `inner_w`: broken at newlines, and at spaces when it wraps.
fn text_lines(node: &UiNode, style: &Style, inner_w: f32) -> Vec<String> {
    let label = label_of(node);
    if is_wrapping_text(node) {
        let face = face_for(style);
        wrap_lines_by(label, inner_w.max(1.0), |t| spaced_advance(face, t, style))
    } else {
        label.split('\n').map(str::to_string).collect()
    }
}

/// The size of a `Text` given `avail_w`: as wide as its widest line plus its padding, and as tall
/// as its lines (at most `maxLines`) plus its padding.
fn measure_text(node: &UiNode, style: &Style, avail_w: f32) -> (f32, f32) {
    let inner_w = (avail_w - style.padding.horizontal()).max(0.0);
    let mut lines = text_lines(node, style, inner_w);
    if let Some(n) = max_lines(node) {
        lines.truncate(n.max(1));
    }
    let face = face_for(style);
    let widest = lines.iter().map(|l| spaced_advance(face, l, style)).fold(0.0, f32::max);
    let h = line_box(node, style).1 * lines.len().max(1) as f32;
    (widest + style.padding.horizontal(), h + style.padding.vertical())
}

fn line_height(font_size: f32) -> f32 {
    font_size * 1.35
}

/// Splits text into lines no wider than `max_w` (measured like `text_size`). Newlines start a new line.
fn wrap_lines(text: &str, size: f32, max_w: f32) -> Vec<String> {
    wrap_lines_by(text, max_w, |t| text_size(t, size).0)
}

/// Splits text into lines whose glyphs fit `max_w` in `face`, as Flutter wraps a `Text`.
fn wrap_lines_in(face: Option<&fontdue::Font>, text: &str, size: f32, max_w: f32) -> Vec<String> {
    wrap_lines_by(text, max_w, |t| advance(face, t, size))
}

fn wrap_lines_by(text: &str, max_w: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && width(&candidate) > max_w {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        lines.push(line);
    }
    lines
}

/// Thickness of a divider line, in pixels.
const DIVIDER_THICKNESS: f32 = 1.0;

/// A `VerticalDivider` is a `Divider` with `variant` "vertical".
fn is_vertical_divider(node: &UiNode) -> bool {
    node.kind == "Divider" && text_prop(node.props.get("variant")) == Some("vertical")
}

/// A horizontal divider spans the width it is given; a vertical one spans the height its row gives it.
/// The space a Divider takes: Flutter's `height` (or `width` for a vertical one) when set, else
/// just its line (`thickness`, default 1).
fn divider_size(node: &UiNode, fill: (Option<f32>, Option<f32>), available: (f32, f32)) -> (f32, f32) {
    let thickness = divider_thickness(node);
    if is_vertical_divider(node) {
        (number(node.props.get("width")).unwrap_or(thickness).max(thickness), fill.1.unwrap_or(0.0))
    } else {
        (fill.0.unwrap_or(available.0), number(node.props.get("height")).unwrap_or(thickness).max(thickness))
    }
}

fn divider_thickness(node: &UiNode) -> f32 {
    number(node.props.get("thickness")).filter(|t| *t >= 0.0).unwrap_or(DIVIDER_THICKNESS)
}

/// The line a Divider draws in the space it takes: `thickness` thick and centred across, and
/// inset by `indent` and `endIndent` along.
fn divider_line(node: &UiNode, f: Frame) -> Frame {
    let t = divider_thickness(node);
    let indent = number(node.props.get("indent")).unwrap_or(0.0).max(0.0);
    let end = number(node.props.get("endIndent")).unwrap_or(0.0).max(0.0);
    if is_vertical_divider(node) {
        Frame { x: f.x + (f.w - t) / 2.0, y: f.y + indent, w: t, h: (f.h - indent - end).max(0.0), depth: f.depth }
    } else {
        Frame { x: f.x + indent, y: f.y + (f.h - t) / 2.0, w: (f.w - indent - end).max(0.0), h: t, depth: f.depth }
    }
}

fn is_expand(node: &UiNode) -> bool {
    flex_weight(node).is_some()
}

/// The share of a Row's or Column's leftover main-axis space a child takes, if it grows at all.
/// `Spacer` and `Expanded` take `flex` (default 1). `Flexible` grows only with `fit: "tight"`; otherwise it
/// keeps its natural size. Any node with `expand: true` takes 1.
fn flex_weight(node: &UiNode) -> Option<f32> {
    let flex = number(node.props.get("flex")).filter(|f| *f > 0.0);
    let tight = matches!(node.props.get("fit"), Some(PropValue::Str(s)) if s == "tight");
    match node.kind.as_str() {
        "Spacer" => Some(1.0),
        "Expanded" => Some(flex.unwrap_or(1.0)),
        "Flexible" if tight => Some(flex.unwrap_or(1.0)),
        "Flexible" => None,
        _ if matches!(node.props.get("expand"), Some(PropValue::Bool(true))) => Some(flex.unwrap_or(1.0)),
        _ => None,
    }
}

fn main_dim(style: &Style, row: bool) -> Option<Dim> {
    if row { style.width } else { style.height }
}

/// Flow children left to right, starting a new line when the next child would exceed `max_w`.
/// Returns child origins relative to the content box, plus the total (width, height).
fn wrap_positions(sizes: &[(f32, f32)], max_w: f32, gap: f32) -> (Vec<(f32, f32)>, f32, f32) {
    let mut positions = Vec::with_capacity(sizes.len());
    let (mut x, mut y, mut line_h, mut total_w) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for &(w, h) in sizes {
        if x > 0.0 && x + w > max_w {
            y += line_h + gap;
            x = 0.0;
            line_h = 0.0;
        }
        positions.push((x, y));
        x += w + gap;
        line_h = line_h.max(h);
        total_w = total_w.max(x - gap);
    }
    (positions, total_w.max(0.0), y + line_h)
}

/// Comfortable minimum sizes: buttons are at least a control height tall, icon buttons are square,
/// and text fields are a little taller than their text.
/// Material 3 FAB sizes: `regular` 56 (radius 16, icon 24), `small` 40 (12, 24), `large` 96
/// (28, 36), and `extended`, 56 tall with a label (16, 24).
const FAB_EXTENDED_MIN_W: f32 = 80.0;

fn fab_size(node: &UiNode) -> &str {
    text_prop(node.props.get("fabSize")).unwrap_or("regular")
}

/// (side, corner radius, icon size) of a FAB.
fn fab_metrics(node: &UiNode) -> (f32, f32, f32) {
    match fab_size(node) {
        "small" => (40.0, 12.0, 24.0),
        "large" => (96.0, 28.0, 36.0),
        _ => (FAB_H, 16.0, 24.0),
    }
}

/// The glyph size of a button's `icon`.
fn button_glyph(node: &UiNode, variant: &str) -> f32 {
    match variant {
        "icon" => 18.0,
        "fab" => fab_metrics(node).2,
        _ => ICON_SIZE,
    }
}

/// `visualDensity` as Flutter's base size adjustment in px (4 per density unit): (dx, dy).
pub(crate) fn density(node: &UiNode) -> (f32, f32) {
    let unit = |key: &str| number(node.props.get(key)).unwrap_or(0.0).clamp(-4.0, 4.0) * 4.0;
    (unit("densityX"), unit("densityY"))
}

fn control_min(node: &UiNode, style: &Style, w: f32, h: f32) -> (f32, f32) {
    match node.kind.as_str() {
        "Button" | "DropdownButton" if style.variant == "icon" => (BUTTON_H, BUTTON_H),
        "Button" | "DropdownButton" if style.variant == "fab" => {
            let (side, _, _) = fab_metrics(node);
            if fab_size(node) == "extended" {
                (w.max(FAB_EXTENDED_MIN_W), h.max(side))
            } else {
                (w.max(side), h.max(side))
            }
        }
        "Button" | "DropdownButton" => (w, (h.max(BUTTON_H) + density(node).1).max(0.0)),
        "TextField" => (w, h.max(FIELD_H)),
        _ => (w, h),
    }
}

fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    if node.kind == "Table" {
        return widgets::table_measure(node, avail_w);
    }
    if node.kind == "GridView" {
        let grid = grid_metrics(node, avail_w);
        return (avail_w, grid.rows as f32 * grid.cell_h + (grid.rows.saturating_sub(1)) as f32 * grid.main);
    }
    if node.kind == "RotatedBox" {
        // A quarter turn swaps the child's width and height.
        let (cw, ch) = node.children.first().map(|c| measure(c, avail_w)).unwrap_or((0.0, 0.0));
        return if quarter_turns(node) % 2 == 1 { (ch, cw) } else { (cw, ch) };
    }
    if node.kind == "AspectRatio" {
        return (avail_w, aspect_height(node, avail_w));
    }
    let style = style_of(node);
    let inner_w = (avail_w - style.padding.horizontal()).max(0.0);
    let (w, h) = if node.kind == "Icon" {
        let size = length(node.props.get("size")).unwrap_or(ICON_SIZE);
        (size, size)
    } else if is_editor(&node.kind) {
        (240.0, 160.0)
    } else if node.kind == "Divider" {
        // A vertical divider has no height of its own: it takes its row's height, and is empty in a Column.
        let (w, h) = divider_size(node, (Some(0.0), Some(0.0)), (0.0, 0.0));
        if is_vertical_divider(node) { (w, 0.0) } else { (divider_thickness(node), h) }
    } else if node.kind == "Spacer" {
        (0.0, 0.0)
    } else if widgets::is_widget(&node.kind) {
        widgets::measure(node, &style, avail_w)
    } else if node.kind == "Checkbox" {
        let (tw, th) = text_size(label_of(node), style.font_size);
        (tw + 22.0, th)
    } else if node.kind == "Text" {
        measure_text(node, &style, avail_w)
    } else if node.children.is_empty() && !(is_labelled_control(&node.kind) && text_prop(node.props.get("icon")).is_some()) {
        text_size(label_of(node), style.font_size)
    } else if is_labelled_control(&node.kind) && (!node.label.is_empty() || text_prop(node.props.get("icon")).is_some()) {
        // Icons sit before the label: width is the icons plus the label, height the taller of the two.
        let (text_w, text_h) = text_size(label_of(node), style.font_size);
        let icons: Vec<(f32, f32)> = node.children.iter().map(|c| measure(c, inner_w)).collect();
        let icons_w: f32 = icons.iter().map(|(w, _)| w + ICON_GAP).sum();
        let icons_h = icons.iter().map(|(_, h)| *h).fold(0.0f32, f32::max);
        // An `icon` prop draws its glyph before the label, with a gap of two icon gaps.
        let (prop_w, prop_h) = match text_prop(node.props.get("icon")) {
            Some(_) => {
                let glyph = button_glyph(node, style.variant.as_str());
                (glyph + ICON_GAP * 2.0, glyph)
            }
            None => (0.0, 0.0),
        };
        (text_w + icons_w + prop_w, text_h.max(icons_h).max(prop_h) + style.padding.vertical())
    } else if is_row(&node.kind) && style.wrap {
        // A wrapping row fills the width it is given and is as tall as its lines.
        let sizes: Vec<(f32, f32)> = node.children.iter().map(|c| measure(c, inner_w)).collect();
        let (_, _, total_h) = wrap_positions(&sizes, inner_w, style.gap);
        (avail_w, total_h + style.padding.vertical())
    } else if node.kind == "Wrap" {
        let sizes: Vec<(f32, f32)> = node.children.iter().map(|c| measure(c, inner_w)).collect();
        let (_, total_w, total_h) = wrap_positions(&sizes, inner_w, style.gap);
        (total_w + style.padding.horizontal(), total_h + style.padding.vertical())
    } else if matches!(node.kind.as_str(), "Stack" | "IndexedStack" | "AnimatedSwitcher") {
        let (mut max_w, mut max_h) = (0.0f32, 0.0f32);
        for child in &node.children {
            let (cw, ch) = measure(child, inner_w);
            max_w = max_w.max(cw);
            max_h = max_h.max(ch);
        }
        (max_w + style.padding.horizontal(), max_h + style.padding.vertical())
    } else {
        let row = is_row(&node.kind);
        let (mut total_w, mut total_h) = (0.0f32, 0.0f32);
        // A row's height is its tallest child at the width that child is given, so text in an
        // `Expanded` wraps at its share of the row, as in Flutter.
        let allotted: Vec<Option<f32>> = if row && !node.children.is_empty() {
            let naturals: Vec<f32> = node.children.iter().map(|c| measure(c, inner_w).0).collect();
            main_fills(node, &style, true, inner_w, &naturals)
        } else {
            vec![None; node.children.len()]
        };
        for (child, given) in node.children.iter().zip(allotted) {
            let (cw, _) = measure(child, inner_w);
            let ch = measure(child, given.unwrap_or(inner_w)).1;
            if row {
                total_w += cw + style.gap;
                total_h = total_h.max(ch);
            } else {
                total_w = total_w.max(cw);
                total_h += ch + style.gap;
            }
        }
        if row {
            total_w -= style.gap;
        } else {
            total_h -= style.gap;
        }
        (total_w + style.padding.horizontal(), total_h + style.padding.vertical())
    };
    let (w, h) = control_min(node, &style, w, h);
    let width = clamp_size(fixed(style.width).unwrap_or(w), style.min_width, style.max_width, avail_w);
    // Percent height limits need the parent's height, which only `place` knows.
    let height = clamp_size(fixed(style.height).unwrap_or(h), px_only(style.min_height), px_only(style.max_height), 0.0);
    (width, height)
}

fn px_only(dim: Option<Dim>) -> Option<Dim> {
    match dim? {
        Dim::Px(v) => Some(Dim::Px(v)),
        Dim::Pct(_) => None,
    }
}

// Scroll offset (and largest useful offset) of each `overflowY` container, keyed by its
// `widgetId`. Filled in by layout, changed by the wheel and by touch drags.
thread_local! {
    static SCROLL: RefCell<HashMap<String, (f32, f32)>> = RefCell::new(HashMap::new());
}

const THUMB_W: f32 = 4.0;
const THUMB_MIN: f32 = 24.0;
const THUMB_COLOR: (u8, u8, u8) = (120, 124, 136);

/// Whether a container scrolls its children vertically (`overflowY: "auto"` or `"scroll"`).
fn overflows_y(node: &UiNode) -> bool {
    // A ListView scrolls its children vertically unless it is set to scroll horizontally.
    if node.kind == "ListView" && text_prop(node.props.get("scrollDirection")) != Some("horizontal") {
        return true;
    }
    // A GridView scrolls its rows vertically.
    if node.kind == "GridView" {
        return true;
    }
    matches!(node.props.get("overflowY"), Some(PropValue::Str(mode)) if mode.as_str() == "auto" || mode.as_str() == "scroll")
}

/// Whether a container scrolls its children sideways (`overflowX: "auto"` or `"scroll"`).
fn overflows_x(node: &UiNode) -> bool {
    // A PageView scrolls sideways, one page per viewport.
    if node.kind == "PageView" {
        return true;
    }
    matches!(node.props.get("overflowX"), Some(PropValue::Str(mode)) if mode.as_str() == "auto" || mode.as_str() == "scroll")
}

/// Key under which a sideways-scrolling container keeps its offset: its `widgetId` with an `x:` prefix.
fn scroll_key_x(node: &UiNode) -> Option<String> {
    if !overflows_x(node) {
        return None;
    }
    match node.props.get("widgetId") {
        Some(PropValue::Str(id)) => Some(format!("x:{id}")),
        _ => None,
    }
}

/// Whether a container cuts off its children at its edges (`overflow: "hidden"` or a scroll mode).
fn clips_overflow(node: &UiNode) -> bool {
    matches!(node.props.get("overflow"), Some(PropValue::Str(mode)) if mode.as_str() == "hidden")
        || overflows_x(node)
        || overflows_y(node)
}

/// The `widgetId` of a scrolling container; scrolling state is kept under it.
fn scroll_id(node: &UiNode) -> Option<String> {
    if !overflows_y(node) {
        return None;
    }
    match node.props.get("widgetId") {
        Some(PropValue::Str(id)) => Some(id.clone()),
        _ => None,
    }
}

fn scroll_offset(id: &str) -> f32 {
    SCROLL.with(|s| s.borrow().get(id).map(|&(offset, max)| offset.min(max)).unwrap_or(0.0)).max(0.0)
}

/// Moves a scrolling container by `dy` px, clamped to its content. Returns false if it was already at that limit.
fn scroll_by(id: &str, dy: f32) -> bool {
    SCROLL.with(|s| {
        let mut map = s.borrow_mut();
        let Some(entry) = map.get_mut(id) else { return false };
        let current = entry.0.min(entry.1);
        let next = (current + dy).clamp(0.0, entry.1);
        entry.0 = next;
        (next - current).abs() > 0.01
    })
}

/// The innermost container under the point that scrolls on the given axis, if any.
fn scroll_target(placed: &[Placed<'_>], x: f32, y: f32, horizontal: bool) -> Option<String> {
    placed.iter().rev().filter(|p| !p.thumb).find_map(|p| {
        let f = p.frame;
        let inside = x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h;
        let visible = x >= p.clip.x0 && x < p.clip.x1 && y >= p.clip.y0 && y < p.clip.y1;
        if !(inside && visible) {
            return None;
        }
        if horizontal { scroll_key_x(p.node) } else { scroll_id(p.node) }
    })
}

/// The topmost node under a point that has a `title`, shown as a tooltip.
fn tooltip_at<'p, 'a>(placed: &'p [Placed<'a>], x: f32, y: f32) -> Option<&'p Placed<'a>> {
    placed.iter().rev().filter(|p| !p.thumb).find(|p| {
        let f = p.frame;
        let inside = x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h;
        let visible = x >= p.clip.x0 && x < p.clip.x1 && y >= p.clip.y0 && y < p.clip.y1;
        inside && visible && matches!(p.node.props.get("title"), Some(PropValue::Str(text)) if !text.is_empty())
    })
}

/// Draws the tooltip of `p`. A `Tooltip` widget's bubble is centred on the widget, `verticalOffset`
/// (24) below its centre, or above when `preferBelow: false` or there is no room, and takes its
/// `tooltipPadding`, `tooltipMargin` (from the window edges), `tooltipHeight` (minimum),
/// `tooltipBackground`, `tooltipBorderRadius`, `tooltipFontSize`, `tooltipFontWeight` and
/// `tooltipColor`. Any other node's `title` is drawn just below the pointer, as a desktop hint.
fn paint_tooltip(pixmap: &mut Pixmap, p: &Placed<'_>, at: (f32, f32), window: (f32, f32)) {
    let Some(base) = font() else { return };
    let node = p.node;
    let Some(PropValue::Str(text)) = node.props.get("title") else { return };
    let prop = |key: &str| node.props.get(key);
    let size = number(prop("tooltipFontSize")).unwrap_or(TOOLTIP_TEXT_SIZE);
    let weight = weight_prop(prop("tooltipFontWeight")).unwrap_or(Weight::Regular);
    let font = kit::font_for(weight).unwrap_or(base);
    let pad = edges(prop("tooltipPadding"), Edges { top: TOOLTIP_PAD, right: TOOLTIP_PAD, bottom: TOOLTIP_PAD, left: TOOLTIP_PAD });
    let margin = edges(prop("tooltipMargin"), Edges::uniform(0.0));
    let text_w = text_width(font, text, size);
    let w = text_w + pad.horizontal();
    let h = (size + pad.vertical()).max(number(prop("tooltipHeight")).unwrap_or(0.0));
    let (x, y) = if is_variant(node, "tooltip") {
        let f = p.frame;
        let offset = number(prop("verticalOffset")).unwrap_or(24.0);
        let centre_y = f.y + f.h / 2.0;
        let below = centre_y + offset;
        let above = centre_y - offset - h;
        let prefer_below = !matches!(prop("preferBelow"), Some(PropValue::Bool(false)));
        let fits_below = below + h <= window.1 - margin.bottom;
        let fits_above = above >= margin.top;
        let y = if (prefer_below && fits_below) || (!prefer_below && !fits_above && fits_below) { below } else { above.max(margin.top) };
        let x = (f.x + f.w / 2.0 - w / 2.0).min(window.0 - margin.right - w).max(margin.left);
        (x, y)
    } else {
        let x = at.0.min(window.0 - w).max(0.0);
        let y = if at.1 + 24.0 + h <= window.1 { at.1 + 24.0 } else { (at.1 - h - 6.0).max(0.0) };
        (x, y)
    };
    let clip = Clip { x0: 0.0, y0: 0.0, x1: window.0, y1: window.1, rx: f32::INFINITY, ry: f32::INFINITY };
    let (fill_rgb, alpha) = match prop("tooltipBackground") {
        Some(PropValue::Color(c)) => ((c.r, c.g, c.b), c.a),
        other => (rgb(other).unwrap_or(TOOLTIP_FILL), 255),
    };
    let radius = length(prop("tooltipBorderRadius")).unwrap_or(4.0);
    kit::fill_rounded(pixmap, Bounds { x, y, w, h }, radius, fill_rgb, alpha, clip_rect(clip));
    let color = rgb(prop("tooltipColor")).unwrap_or(TEXT_COLOR);
    let frame = Frame { x: x + pad.left, y: y + pad.top, w: text_w, h: h - pad.vertical(), depth: 0 };
    draw_text(pixmap, font, text, frame, clip, color, size);
}

/// Tooltips are drawn larger than body text so they stay readable on a phone screen.
const TOOLTIP_TEXT_SIZE: f32 = 18.0;
const TOOLTIP_PAD: f32 = 10.0;
const TOOLTIP_FILL: (u8, u8, u8) = (20, 20, 26);

/// Lays out a node and, if it scrolls, offsets its children and adds the scroll thumb.
fn place<'a>(
    node: &'a UiNode,
    x: f32,
    y: f32,
    available: (f32, f32),
    fill: (Option<f32>, Option<f32>),
    depth: usize,
    parent_clip: Clip,
    out: &mut Vec<Placed<'a>>,
) -> (f32, f32) {
    let start = out.len();
    let size = place_content(node, x, y, available, fill, depth, parent_clip, out);
    if let Some(id) = scroll_id(node) {
        settle_scroll(node, &id, start, out);
    }
    if let Some(key) = scroll_key_x(node) {
        settle_scroll_x(node, &key, start, out);
    }
    size
}

/// The sideways counterpart of `settle_scroll`: records the content width, clamps the
/// offset, and adds a thumb along the bottom edge when the children overflow.
fn settle_scroll_x<'a>(node: &'a UiNode, key: &str, start: usize, out: &mut Vec<Placed<'a>>) {
    let (frame, clip) = (out[start].frame, out[start].clip);
    let style = style_of(node);
    let content_left = frame.x + style.padding.left;
    let offset = scroll_offset(key);
    let right = out[start + 1..]
        .iter()
        .filter(|p| !p.thumb)
        .map(|p| p.frame.x + p.frame.w)
        .fold(content_left, f32::max);
    let visible = (frame.w - style.padding.horizontal()).max(0.0);
    let content_w = (right - content_left + offset).max(0.0);
    let max = (content_w - visible).max(0.0);
    SCROLL.with(|s| s.borrow_mut().insert(key.to_string(), (offset.min(max), max)));
    if max > 0.0 {
        let thumb_w = (visible * visible / content_w).clamp(THUMB_MIN.min(visible), visible);
        let thumb_x = content_left + (offset.min(max) / max) * (visible - thumb_w);
        let frame = Frame {
            x: thumb_x,
            y: frame.y + frame.h - thumb_thickness(node) - 2.0,
            w: thumb_w,
            h: thumb_thickness(node),
            depth: frame.depth + 1,
        };
        out.push(Placed { node, frame, clip, thumb: true });
    }
}

thread_local! {
    /// The page each `PageView` last reported, by its scroll key.
    static LAST_PAGE: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

/// Snaps the `PageView` with scroll key `key` to its nearest page. Returns the `onPageChanged`
/// event when the page differs from the last one reported.
pub fn snap_page(placed: &[Placed<'_>], key: &str) -> Option<(String, BTreeMap<String, String>)> {
    let page_node = placed.iter().find(|p| !p.thumb && p.node.kind == "PageView" && scroll_key_x(p.node).as_deref() == Some(key))?;
    let style = style_of(page_node.node);
    let page_w = (page_node.frame.w - style.padding.horizontal()).max(1.0);
    let pages = page_node.node.children.len().max(1);
    let (offset, max) = SCROLL.with(|s| s.borrow().get(key).copied().unwrap_or((0.0, 0.0)));
    let page = ((offset / page_w).round().max(0.0) as usize).min(pages - 1);
    SCROLL.with(|s| s.borrow_mut().insert(key.to_string(), ((page as f32 * page_w).min(max), max)));
    let before = LAST_PAGE.with(|l| l.borrow_mut().insert(key.to_string(), page)).unwrap_or(0);
    if before == page {
        return None;
    }
    let handler = page_node.node.events.get("onPageChanged")?.handler.clone();
    Some((handler, BTreeMap::from([("value".to_string(), page.to_string())])))
}

thread_local! {
    /// Ctrl, Alt, Shift and Meta, as last reported by the window.
    static MODIFIERS: std::cell::Cell<(bool, bool, bool, bool)> = const { std::cell::Cell::new((false, false, false, false)) };
    /// The `MouseRegion`s under the pointer, innermost first, by node id.
    static HOVERED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Whether `node` is a Column standing in for a widget with this behaviour variant.
fn is_variant(node: &UiNode, variant: &str) -> bool {
    node.kind == "Column" && text_prop(node.props.get("variant")) == Some(variant)
}

fn has_variant(node: &UiNode, variant: &str) -> bool {
    is_variant(node, variant) || node.children.iter().any(|c| has_variant(c, variant))
}

/// The pointer's position inside `p`, as the `x`/`y` payload of a pointer callback.
fn local_position(p: &Placed<'_>, x: f32, y: f32) -> BTreeMap<String, String> {
    BTreeMap::from([("x".to_string(), format!("{}", x - p.frame.x)), ("y".to_string(), format!("{}", y - p.frame.y))])
}

/// `onPointerDown`/`onPointerMove`/`onPointerUp` of every `Listener` under `(x, y)`, innermost
/// first: as in Flutter, a Listener hears the pointer whether or not something inside it handles it.
fn listener_events(placed: &[Placed<'_>], phase: &str, x: f32, y: f32) -> Vec<(String, BTreeMap<String, String>)> {
    let key = format!("onPointer{phase}");
    placed
        .iter()
        .rev()
        .filter(|p| !p.thumb && is_variant(p.node, "listener") && inside(p.frame, p.clip, x, y))
        .filter_map(|p| p.node.events.get(&key).map(|b| (b.handler.clone(), local_position(p, x, y))))
        .collect()
}

/// `MouseRegion` callbacks for the pointer now at `at` (`None` when it left the window): `onExit`
/// for regions it left, `onEnter` for regions it entered, `onHover` for the regions it is in; and
/// the `cursor` the innermost region under it asks for.
fn hover_events(placed: &[Placed<'_>], at: Option<(f32, f32)>) -> (Vec<(String, BTreeMap<String, String>)>, Option<String>) {
    let under: Vec<&Placed<'_>> = match at {
        Some((x, y)) => placed.iter().rev().filter(|p| !p.thumb && is_variant(p.node, "mouseRegion") && inside(p.frame, p.clip, x, y)).collect(),
        None => Vec::new(),
    };
    let now: Vec<String> = under.iter().map(|p| p.node.id.clone()).collect();
    let before = HOVERED.with(|h| h.replace(now.clone()));
    let (x, y) = at.unwrap_or((-1.0, -1.0));
    let mut events = Vec::new();
    for id in before.iter().filter(|id| !now.contains(id)) {
        if let Some(p) = placed.iter().find(|p| !p.thumb && &p.node.id == id) {
            if let Some(b) = p.node.events.get("onExit") {
                events.push((b.handler.clone(), local_position(p, x, y)));
            }
        }
    }
    for p in &under {
        if !before.contains(&p.node.id) {
            if let Some(b) = p.node.events.get("onEnter") {
                events.push((b.handler.clone(), local_position(p, x, y)));
            }
        }
        if let Some(b) = p.node.events.get("onHover") {
            events.push((b.handler.clone(), local_position(p, x, y)));
        }
    }
    let cursor = under.iter().find_map(|p| text_prop(p.node.props.get("cursor")).map(str::to_string));
    (events, cursor)
}

/// The window cursor for a Flutter `SystemMouseCursors` name (`click`, `text`, `forbidden`, ...).
fn cursor_icon(name: Option<&str>) -> winit::window::CursorIcon {
    use winit::window::CursorIcon as C;
    match name.map(|n| n.rsplit('.').next().unwrap_or(n)) {
        Some("click") => C::Pointer,
        Some("text") | Some("verticalText") => C::Text,
        Some("forbidden") => C::NotAllowed,
        Some("grab") => C::Grab,
        Some("grabbing") => C::Grabbing,
        Some("move") | Some("allScroll") => C::Move,
        Some("precise") => C::Crosshair,
        Some("help") => C::Help,
        Some("wait") => C::Wait,
        Some("progress") => C::Progress,
        Some("zoomIn") => C::ZoomIn,
        Some("zoomOut") => C::ZoomOut,
        Some("resizeColumn") | Some("resizeLeftRight") | Some("resizeLeft") | Some("resizeRight") => C::ColResize,
        Some("resizeRow") | Some("resizeUpDown") | Some("resizeUp") | Some("resizeDown") => C::RowResize,
        Some("none") => C::Default,
        _ => C::Default,
    }
}

/// The combos a key press may match, most specific first: with its modifiers, and for a symbol
/// typed with Shift (`?`), without Shift too.
fn key_combos(key: &Key, (ctrl, alt, shift, meta): (bool, bool, bool, bool)) -> Vec<String> {
    let name = match key {
        Key::Character(c) => c.to_lowercase(),
        Key::Named(NamedKey::Space) => "space".to_string(),
        Key::Named(named) => format!("{named:?}").to_ascii_lowercase(),
        _ => return Vec::new(),
    };
    let combo = |shift: bool| {
        let mut out = String::new();
        for (on, m) in [(ctrl, "ctrl+"), (alt, "alt+"), (shift, "shift+"), (meta, "meta+")] {
            if on {
                out.push_str(m);
            }
        }
        out + &name
    };
    let mut combos = vec![combo(shift)];
    if shift && !name.chars().all(|c| c.is_alphanumeric()) {
        combos.push(combo(false));
    }
    combos
}

/// The handler the innermost `Shortcuts`/`CallbackShortcuts` on screen binds to `combo`.
fn shortcut_handler(placed: &[Placed<'_>], combo: &str) -> Option<String> {
    placed.iter().rev().filter(|p| !p.thumb && is_variant(p.node, "shortcuts")).find_map(|p| {
        ["bindings", "shortcuts"].iter().find_map(|key| match p.node.props.get(*key) {
            Some(PropValue::Map(map)) => match map.get(combo) {
                Some(PropValue::Str(handler)) => Some(handler.clone()),
                _ => None,
            },
            _ => None,
        })
    })
}

/// How thick a scroll container's thumb is: a wrapping `Scrollbar`'s `thickness`, else the default.
fn thumb_thickness(node: &UiNode) -> f32 {
    length(node.props.get("scrollbarThickness")).filter(|t| *t > 0.0).unwrap_or(THUMB_W)
}

/// Records how far a scrolling container's children reach, clamps its offset, and adds a
/// thumb when they overflow. `start` is the index of the container itself in `out`.
fn settle_scroll<'a>(node: &'a UiNode, id: &str, start: usize, out: &mut Vec<Placed<'a>>) {
    let (frame, clip) = (out[start].frame, out[start].clip);
    let style = style_of(node);
    let content_top = frame.y + style.padding.top;
    let offset = scroll_offset(id);
    let bottom = out[start + 1..]
        .iter()
        .filter(|p| !p.thumb)
        .map(|p| p.frame.y + p.frame.h)
        .fold(content_top, f32::max);
    let visible = (frame.h - style.padding.vertical()).max(0.0);
    let content_h = (bottom - content_top + offset).max(0.0);
    let max = (content_h - visible).max(0.0);
    SCROLL.with(|s| s.borrow_mut().insert(id.to_string(), (offset.min(max), max)));
    if max > 0.0 {
        let thumb_h = (visible * visible / content_h).clamp(THUMB_MIN.min(visible), visible);
        let thumb_y = content_top + (offset.min(max) / max) * (visible - thumb_h);
        let frame = Frame {
            x: frame.x + frame.w - thumb_thickness(node) - 2.0,
            y: thumb_y,
            w: thumb_thickness(node),
            h: thumb_h,
            depth: frame.depth + 1,
        };
        out.push(Placed { node, frame, clip, thumb: true });
    }
}

fn place_content<'a>(
    node: &'a UiNode,
    x: f32,
    y: f32,
    available: (f32, f32),
    fill: (Option<f32>, Option<f32>),
    depth: usize,
    parent_clip: Clip,
    out: &mut Vec<Placed<'a>>,
) -> (f32, f32) {
    // A Dismissible sits where the pointer has dragged it.
    let x = if node.kind == "Dismissible" { x + dismiss_offset(node) } else { x };
    let style = style_of(node);
    let (measured_w, measured_h) = measure(node, available.0);
    // Center and Align take the full width they are given; their child is placed within it.
    let fills_width = matches!(node.kind.as_str(), "Center" | "Align" | "AnimatedAlign");
    let w = if node.kind == "Divider" { divider_size(node, fill, available).0 } else { fractional(node, "widthFactor", available.0).or(animated(node, "width", resolve(style.width, available.0))).or(fill.0).unwrap_or(if fills_width { available.0 } else { measured_w }) };
    let w = clamp_size(w, style.min_width, style.max_width, available.0);
    // A BottomSheet overlay always fills the screen; its `height` sizes the sheet itself.
    let h = if node.kind == "Divider" {
        divider_size(node, fill, available).1
    } else if node.kind == "BottomSheet" {
        available.1
    } else {
        fractional(node, "heightFactor", available.1).or(animated(node, "height", resolve(style.height, available.1))).or(fill.1).unwrap_or(if matches!(node.kind.as_str(), "Scaffold" | "AlertDialog") { available.1 } else { measured_h })
    };
    let h = clamp_size(h, style.min_height, style.max_height, available.1);
    // An AppBar at the top edge is taller by the top inset, which its title sits below.
    let h = if node.kind == "AppBar" { h + top_inset_at(y) } else { h };
    let frame = Frame { x, y, w, h, depth };
    let clip = parent_clip.intersect(Clip::of(frame));
    // A Divider takes its whole slot but is placed (and so painted) as its line.
    let placed_frame = if node.kind == "Divider" { divider_line(node, frame) } else { frame };
    out.push(Placed { node, frame: placed_frame, clip, thumb: false });
    // Children of a container that clips overflow cannot push the window's pan limit past its edge.
    let clip = if clips_overflow(node) {
        Clip { rx: clip.rx.min(frame.x + frame.w), ry: clip.ry.min(frame.y + frame.h), ..clip }
    } else {
        clip
    };

    let content =(w - style.padding.horizontal(), h - style.padding.vertical());
    let scroll = scroll_id(node).map(|id| scroll_offset(&id)).unwrap_or(0.0);
    // A PageView starts on its `initialPage` the first time it is laid out.
    if node.kind == "PageView" {
        if let Some(key) = scroll_key_x(node) {
            if !SCROLL.with(|s| s.borrow().contains_key(&key)) {
                let initial = number(node.props.get("initialPage")).unwrap_or(0.0).max(0.0);
                SCROLL.with(|s| s.borrow_mut().insert(key, (initial * content.0, f32::INFINITY)));
            }
        }
    }
    let scroll_x = scroll_key_x(node).map(|key| scroll_offset(&key)).unwrap_or(0.0);
    let (ox, oy) = (x + style.padding.left - scroll_x, y + style.padding.top - scroll);

    if node.kind == "Wrap" {
        let sizes: Vec<(f32, f32)> = node.children.iter().map(|c| measure(c, content.0)).collect();
        let (positions, _, _) = wrap_positions(&sizes, content.0, style.gap);
        for (child, (px, py)) in node.children.iter().zip(positions) {
            place(child, ox + px, oy + py, content, (None, None), depth + 1, clip, out);
        }
        return (w, h);
    }

    if node.kind == "IndexedStack" {
        // Only the child at `index` is shown; the others are laid out nowhere.
        let index = number(node.props.get("index")).unwrap_or(0.0).max(0.0) as usize;
        if let Some(child) = node.children.get(index) {
            place(child, ox, oy, content, (Some(content.0), Some(content.1)), depth + 1, clip, out);
        }
        return (w, h);
    }

    if node.kind == "Stack" {
        for child in &node.children {
            if child.kind == "Positioned" {
                let (px, py) = positioned_at(child, content);
                place(child, ox + px, oy + py, content, (None, None), depth + 1, clip, out);
            } else {
                place(child, ox, oy, content, (Some(content.0), Some(content.1)), depth + 1, clip, out);
            }
        }
        return (w, h);
    }

    if node.kind == "AnimatedSwitcher" {
        // The incoming child and, while it fades, the outgoing one share the space, centred, as in
        // Flutter's default layout for the switcher.
        for child in &node.children {
            let (cw, ch) = measure(child, content.0);
            let (cw, ch) = (cw.min(content.0), ch.min(content.1));
            let px = ox + (content.0 - cw) / 2.0;
            let py = oy + (content.1 - ch) / 2.0;
            place(child, px, py, (cw, ch), (Some(cw), Some(ch)), depth + 1, clip, out);
        }
        return (w, h);
    }

    if matches!(node.kind.as_str(), "Center" | "Align" | "AnimatedAlign") {
        let (ax, ay) = animated_alignment(node, alignment_of(node));
        for child in &node.children {
            let (cw, ch) = measure(child, content.0);
            let (cw, ch) = (cw.min(content.0), ch.min(content.1));
            let px = ox + (content.0 - cw) * ax;
            let py = oy + (content.1 - ch) * ay;
            place(child, px, py, (cw, ch), (Some(cw), Some(ch)), depth + 1, clip, out);
        }
        return (w, h);
    }

    if node.kind == "Scaffold" {
        widgets::place_scaffold(node, ox, oy, content, depth, clip, out);
        return (w, h);
    }

    if node.kind == "AlertDialog" {
        widgets::place_alert_dialog(node, frame, depth, clip, out);
        return (w, h);
    }

    if node.kind == "BottomSheet" {
        widgets::place_sheet(node, frame, depth, clip, out);
        return (w, h);
    }

    if node.kind == "ExpansionTile" {
        widgets::place_tile(node, ox, oy, content.0, depth, clip, out);
        return (w, h);
    }

    if node.kind == "DataTable" {
        // Each row's cells sit in the table's columns, below the heading row.
        widgets::place_data_table(node, ox, oy, content.0, depth, clip, out);
        return (w, h);
    }

    if node.kind == "SafeArea" {
        // The child is laid out inside the insets that still apply at this position. Each side can be
        // turned off (`left: false` and so on), and `minimum` sets the least padding on every side.
        let side = |key: &str| !matches!(node.props.get(key), Some(PropValue::Bool(false)));
        let least = number(node.props.get("minimum")).unwrap_or(0.0).max(0.0);
        let pick = |key: &str, inset: f32| if side(key) { inset.max(least) } else { least };
        let top = pick("top", top_inset_at(y));
        let bottom = pick("bottom", bottom_inset_at(y + h));
        let left = pick("left", left_inset_at(x));
        let right = pick("right", right_inset_at(x + w));
        let child_w = (content.0 - left - right).max(0.0);
        let child_h = (h - style.padding.vertical() - top - bottom).max(0.0);
        for child in &node.children {
            place(child, ox + left, oy + top, (child_w, child_h), (Some(child_w), Some(child_h)), depth + 1, clip, out);
        }
        return (w, h);
    }

    if node.kind == "Hero" {
        // A Hero's child is drawn at its laid-out place, or, while it flies in from the Hero with the
        // same tag on the screen it replaced, somewhere between that Hero's place and size and its own.
        match hero_flight(node, (ox, oy, content.0, content.1)) {
            Some((fx, fy, fw, fh)) => {
                for child in &node.children {
                    place(child, fx, fy, (fw, fh), (Some(fw), Some(fh)), depth + 1, clip, out);
                }
            }
            None => {
                for child in &node.children {
                    place(child, ox, oy, (content.0, content.1), (None, None), depth + 1, clip, out);
                }
            }
        }
        return (w, h);
    }

    if node.kind == "Table" {
        // Rows stack top to bottom; each row's cells share the table's column widths.
        widgets::place_table(node, ox, oy, content.0, depth, clip, out);
        return (w, h);
    }

    if node.kind == "GridView" {
        // Cells fill the rows left to right, then wrap to the next row; the grid scrolls when they overflow.
        let grid = grid_metrics(node, content.0);
        for (i, child) in node.children.iter().enumerate() {
            let (col, row) = (i % grid.cols, i / grid.cols);
            let x = ox + col as f32 * (grid.cell_w + grid.cross);
            let y = oy + row as f32 * (grid.cell_h + grid.main);
            place(child, x, y, (grid.cell_w, grid.cell_h), (Some(grid.cell_w), Some(grid.cell_h)), depth + 1, clip, out);
        }
        return (w, h);
    }

    if node.kind == "RotatedBox" {
        // The child is centred in the box; the paint step turns it about that centre.
        for child in &node.children {
            let (cw, ch) = measure(child, content.0);
            place(child, ox + (content.0 - cw) / 2.0, oy + (content.1 - ch) / 2.0, (cw, ch), (Some(cw), Some(ch)), depth + 1, parent_clip, out);
        }
        return (w, h);
    }

    if node.kind == "FittedBox" {
        // Children keep their natural size; the paint step scales the whole box to fit. They are not
        // clipped to the box in layout space, since the scale is what fits them.
        for child in &node.children {
            let (cw, ch) = measure(child, content.0);
            place(child, ox, oy, (cw, ch), (Some(cw), Some(ch)), depth + 1, parent_clip, out);
        }
        return (w, h);
    }

    if node.kind == "PageView" {
        let page_w = content.0;
        for (i, child) in node.children.iter().enumerate() {
            place(child, ox + page_w * i as f32, oy, (page_w, content.1), (Some(page_w), Some(content.1)), depth + 1, clip, out);
        }
        return (w, h);
    }

    if is_row(&node.kind) && style.wrap {
        let sizes: Vec<(f32, f32)> = node.children.iter().map(|c| measure(c, content.0)).collect();
        let (positions, _, _) = wrap_positions(&sizes, content.0, style.gap);
        for (child, (px, py)) in node.children.iter().zip(positions) {
            place(child, ox + px, oy + py, content, (None, None), depth + 1, clip, out);
        }
        return (w, h);
    }

    let row = is_row(&node.kind);
    let main_available = if row { content.0 } else { content.1 };
    let naturals: Vec<f32> = node
        .children
        .iter()
        .map(|c| {
            let (cw, ch) = measure(c, content.0);
            if row { cw } else { ch }
        })
        .collect();
    let fills = main_fills(node, &style, row, main_available, &naturals);

    let cross = if row { content.1 } else { content.0 };
    // Each child's length along the main axis: its share from `main_fills`, or its own width/height.
    let lengths: Vec<f32> = node
        .children
        .iter()
        .zip(&fills)
        .zip(&naturals)
        .map(|((child, fill), natural)| {
            fill.unwrap_or_else(|| {
                let s = style_of(child);
                let (min, max) = if row { (s.min_width, s.max_width) } else { (s.min_height, s.max_height) };
                resolve(main_dim(&s, row), main_available).map_or(*natural, |v| clamp_size(v, min, max, main_available))
            })
        })
        .collect();
    // Free space is spread by `mainAxisAlignment` (`justifyContent`) when nothing flexes to take it.
    let used: f32 = lengths.iter().sum::<f32>() + style.gap * node.children.len().saturating_sub(1) as f32;
    let free = if node.children.iter().any(is_expand) { 0.0 } else { (main_available - used).max(0.0) };
    let (lead, between) = main_spread(main_alignment(node), free, node.children.len());
    // A row's baseline, when its children line up on their first baselines.
    let row_baseline = if row {
        node.children
            .iter()
            .zip(&lengths)
            .filter(|(c, _)| cross_alignment(node, c) == CrossAlign::Baseline)
            .filter_map(|(c, len)| widgets::first_baseline(c, *len))
            .fold(None, |m: Option<f32>, b| Some(m.map_or(b, |m| m.max(b))))
    } else {
        None
    };
    // Children run right to left in an RTL row, and bottom to top with `verticalDirection: up`.
    // A `reverse: true` ListView also runs its children from the far end, as Flutter's does.
    let flipped = if row { text_prop(node.props.get("textDirection")).is_some_and(|d| d.to_ascii_lowercase().ends_with("rtl")) } else { text_prop(node.props.get("verticalDirection")).is_some_and(|d| d.to_ascii_lowercase().ends_with("up")) };
    let reversed = flipped != (node.kind == "ListView" && flag(node, "reverse", false));
    let mut along = lead;
    for (child, (main_fill, length)) in node.children.iter().zip(fills.into_iter().zip(&lengths)) {
        let (cross_at, cross_len) = cross_slot(node, child, row, cross, *length, row_baseline);
        let main_at = if reversed { main_available - along - length } else { along };
        let (x, y) = if row { (ox + main_at, oy + cross_at) } else { (ox + cross_at, oy + main_at) };
        let child_fill = if row { (main_fill, cross_len) } else { (cross_len, main_fill) };
        let placed_size = place(child, x, y, content, child_fill, depth + 1, clip, out);
        along += if row { placed_size.0 } else { placed_size.1 } + style.gap + between;
    }
    (w, h)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum CrossAlign {
    Start,
    Center,
    End,
    Stretch,
    Baseline,
}

/// A Row's or Column's cross-axis alignment for `child`: the child's `alignSelf`, else the parent's
/// `crossAxisAlignment` (Flutter) or `alignItems` (CSS). Unset, children stretch across: a Lumex
/// default kept on purpose (Flutter centres), since existing Lumex screens rely on it.
fn cross_alignment(parent: &UiNode, child: &UiNode) -> CrossAlign {
    let raw = text_prop(child.props.get("alignSelf"))
        .filter(|v| *v != "auto")
        .or_else(|| text_prop(parent.props.get("crossAxisAlignment")))
        .or_else(|| text_prop(parent.props.get("alignItems")));
    let Some(raw) = raw else {
        // A FAB is a fixed-size control: under the Lumex stretch default it keeps its size and sits
        // centred, as it would under Flutter's own default.
        let fab = child.kind == "Button" && text_prop(child.props.get("variant")) == Some("fab");
        return if fab { CrossAlign::Center } else { CrossAlign::Stretch };
    };
    match raw.rsplit('.').next().unwrap_or(raw).to_ascii_lowercase().as_str() {
        "start" | "flex-start" | "self-start" | "left" | "top" => CrossAlign::Start,
        "end" | "flex-end" | "self-end" | "right" | "bottom" => CrossAlign::End,
        "center" => CrossAlign::Center,
        "baseline" | "first baseline" => CrossAlign::Baseline,
        _ => CrossAlign::Stretch,
    }
}

/// Where a child sits across a Row (`row`) or Column `cross` long, and the length it is given
/// (`None` lets it keep its own). `length` is its main-axis length.
fn cross_slot(parent: &UiNode, child: &UiNode, row: bool, cross: f32, length: f32, row_baseline: Option<f32>) -> (f32, Option<f32>) {
    let align = cross_alignment(parent, child);
    if align == CrossAlign::Stretch {
        return (0.0, Some(cross));
    }
    let s = style_of(child);
    let own = if row { resolve(s.height, cross) } else { resolve(s.width, cross) };
    let natural = if row {
        measure(child, length).1
    } else if is_row(&child.kind) && text_prop(child.props.get("mainAxisSize")).is_none_or(|m| !m.to_ascii_lowercase().ends_with("min")) {
        // A Row fills the width it is offered unless `mainAxisSize: min`, as in Flutter.
        cross
    } else {
        measure(child, cross).0
    };
    let size = own.unwrap_or(natural).min(cross);
    let at = match align {
        CrossAlign::Center => (cross - size) / 2.0,
        CrossAlign::End => cross - size,
        CrossAlign::Baseline => match (row_baseline, widgets::first_baseline(child, length)) {
            (Some(shared), Some(mine)) => (shared - mine).max(0.0),
            _ => 0.0,
        },
        _ => 0.0,
    };
    (at.max(0.0), Some(size))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum MainAlign {
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// `mainAxisAlignment` (Flutter) or `justifyContent` (CSS); `start` when unset.
fn main_alignment(node: &UiNode) -> MainAlign {
    let raw = text_prop(node.props.get("mainAxisAlignment")).or_else(|| text_prop(node.props.get("justifyContent")));
    let Some(raw) = raw else { return MainAlign::Start };
    match raw.rsplit('.').next().unwrap_or(raw).to_ascii_lowercase().replace('-', "").as_str() {
        "end" | "flexend" | "right" | "bottom" => MainAlign::End,
        "center" => MainAlign::Center,
        "spacebetween" => MainAlign::SpaceBetween,
        "spacearound" => MainAlign::SpaceAround,
        "spaceevenly" => MainAlign::SpaceEvenly,
        _ => MainAlign::Start,
    }
}

/// The space before the first child and the extra space between children, for `free` space spread
/// over `count` children, as Flutter's MainAxisAlignment spreads it.
fn main_spread(align: MainAlign, free: f32, count: usize) -> (f32, f32) {
    let n = count as f32;
    match align {
        MainAlign::Start => (0.0, 0.0),
        MainAlign::End => (free, 0.0),
        MainAlign::Center => (free / 2.0, 0.0),
        MainAlign::SpaceBetween if count > 1 => (0.0, free / (n - 1.0)),
        MainAlign::SpaceBetween => (0.0, 0.0),
        MainAlign::SpaceAround if count > 0 => (free / n / 2.0, free / n),
        MainAlign::SpaceEvenly if count > 0 => (free / (n + 1.0), free / (n + 1.0)),
        _ => (0.0, 0.0),
    }
}

/// How long each child of a Row (`row`) or Column is along the main axis, given `main_available`
/// and the children's natural lengths: `None` for a child with its own width (height), else the
/// length it is laid out at. As in Flutter's Flex layout, children that don't flex take their natural
/// length first, and `Spacer`/`Expanded`/tight `Flexible` children share whatever is left, which may
/// be nothing.
fn main_fills(node: &UiNode, style: &Style, row: bool, main_available: f32, naturals: &[f32]) -> Vec<Option<f32>> {
    let gaps = style.gap * node.children.len().saturating_sub(1) as f32;

    let explicit_sum: f32 = node
        .children
        .iter()
        .filter_map(|c| {
            let s = style_of(c);
            let (min, max) = if row { (s.min_width, s.max_width) } else { (s.min_height, s.max_height) };
            resolve(main_dim(&s, row), main_available).map(|v| clamp_size(v, min, max, main_available))
        })
        .sum();
    let flex_available = (main_available - gaps - explicit_sum).max(0.0);
    let is_flex = |c: &UiNode| main_dim(&style_of(c), row).is_none() && !is_expand(c);
    let flex_natural: f32 = node
        .children
        .iter()
        .zip(naturals)
        .filter(|(c, _)| is_flex(c))
        .map(|(_, n)| *n)
        .sum();
    // Flutter would overflow when those children don't fit. In a Row, rather than cut content off,
    // children that may shrink (all but `flexShrink: 0`) shrink in proportion and their text ends in
    // an ellipsis. A Column's children keep their heights and overflow, as in Flutter: squeezing them
    // would overlap their content, and the window (or a scrolling ancestor) scrolls to show the rest.
    // A scrolling container keeps its children at natural size; they overflow and scroll.
    let shrinks = |c: &UiNode| row && is_flex(c) && number(c.props.get("flexShrink")).is_none_or(|f| f > 0.0);
    let rigid_natural: f32 = node.children.iter().zip(naturals).filter(|(c, _)| is_flex(c) && !shrinks(c)).map(|(_, n)| *n).sum();
    let shrink_natural = flex_natural - rigid_natural;
    let shrink_space = (flex_available - rigid_natural).max(0.0);
    let scale = if !overflows_y(node) && !overflows_x(node) && flex_natural > flex_available && shrink_natural > 0.0 {
        (shrink_space / shrink_natural).min(1.0)
    } else {
        1.0
    };
    let grow_pool = (flex_available - rigid_natural - shrink_natural * scale).max(0.0);
    let total_weight: f32 = node.children.iter().filter_map(flex_weight).sum();

    node.children
        .iter()
        .zip(naturals)
        .map(|(child, natural)| {
            if main_dim(&style_of(child), row).is_some() {
                None
            } else if is_expand(child) {
                Some(grow_pool * flex_weight(child).unwrap_or(0.0) / total_weight.max(f32::MIN_POSITIVE))
            } else if shrinks(child) {
                Some((natural * scale).max(natural.min(MIN_ITEM)))
            } else {
                Some(*natural)
            }
        })
        .collect()
}

pub fn layout(root: &UiNode, avail_w: f32, avail_h: f32) -> Vec<Placed<'_>> {
    let mut out = Vec::new();
    let viewport = Clip { x0: 0.0, y0: 0.0, x1: avail_w, y1: avail_h, rx: f32::INFINITY, ry: f32::INFINITY };
    // A container root fills the window; content larger than it overflows and can be panned.
    // A bare leaf keeps its natural size.
    let fill = if root.children.is_empty() { (None, None) } else { (Some(avail_w), Some(avail_h)) };
    place(root, 0.0, 0.0, (avail_w, avail_h), fill, 0, viewport, &mut out);
    out
}

static FONT: OnceLock<Option<fontdue::Font>> = OnceLock::new();

fn font() -> Option<&'static fontdue::Font> {
    FONT.get_or_init(|| {
        const CANDIDATES: [&str; 5] = [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "/system/fonts/Roboto-Regular.ttf",
        ];
        CANDIDATES.iter().find_map(|path| {
            let bytes = std::fs::read(path).ok()?;
            fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()
        })
    })
    .as_ref()
}

static MONO_FONT: OnceLock<Option<fontdue::Font>> = OnceLock::new();

fn mono_font() -> Option<&'static fontdue::Font> {
    MONO_FONT
        .get_or_init(|| {
            const CANDIDATES: [&str; 5] = [
                "C:/Windows/Fonts/consola.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                "/System/Library/Fonts/Menlo.ttc",
                "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
                "/system/fonts/DroidSansMono.ttf",
            ];
            CANDIDATES.iter().find_map(|path| {
                let bytes = std::fs::read(path).ok()?;
                fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()
            })
        })
        .as_ref()
}

fn is_editor(kind: &str) -> bool {
    matches!(kind, "MonacoEditor" | "CodeEditor")
}

/// Paints a `Text` the way Flutter lays one out: its lines start at its padding, aligned by
/// `textAlign` (`start`/`left`, `center`, `end`/`right`; `start` follows `textDirection`). Lines past
/// `maxLines` or past the bottom of its box are dropped. Text that doesn't fit is cut off at its box
/// (`overflow: clip`, the default; `fade` is drawn the same), ends in an ellipsis
/// (`overflow: ellipsis`), or is drawn whole (`overflow: visible`).
fn paint_text(pixmap: &mut Pixmap, font: &fontdue::Font, p: &Placed<'_>, style: &Style) {
    let f = p.frame;
    let node = p.node;
    let size = style.font_size;
    let inner_w = (f.w - style.padding.horizontal()).max(0.0);
    let mut lines = text_lines(node, style, inner_w);
    let (ascent, line_h) = line_box(node, style);
    // A little slack so a box exactly n lines tall keeps all n despite float rounding.
    let room = (((f.h - style.padding.vertical()).max(0.0) / line_h.max(1.0)) + 0.01).floor().max(1.0) as usize;
    let keep = max_lines(node).unwrap_or(usize::MAX).min(room).max(1);
    let cut = lines.len() > keep;
    let rest = if cut { lines[keep..].join(" ") } else { String::new() };
    lines.truncate(keep);
    let overflow = text_prop(node.props.get("overflow")).map(|o| o.rsplit('.').next().unwrap_or(o).to_ascii_lowercase());
    let ellipsis = overflow.as_deref() == Some("ellipsis");
    if ellipsis {
        let last = lines.len() - 1;
        for (i, line) in lines.iter_mut().enumerate() {
            let text = if i == last && cut { format!("{line} {rest}") } else { line.clone() };
            *line = fit_text(font, &text, size, inner_w);
        }
    }
    let clip = if overflow.as_deref() == Some("visible") {
        p.clip
    } else {
        Clip { x0: p.clip.x0.max(f.x), y0: p.clip.y0.max(f.y), x1: p.clip.x1.min(f.x + f.w), y1: p.clip.y1.min(f.y + f.h), ..p.clip }
    };
    let rtl = text_prop(node.props.get("textDirection")).is_some_and(|d| d.to_ascii_lowercase().ends_with("rtl"));
    let align = text_prop(node.props.get("textAlign")).map(|a| a.rsplit('.').next().unwrap_or(a).to_ascii_lowercase());
    let share = match align.as_deref() {
        Some("center") => 0.5,
        Some("right") => 1.0,
        Some("end") => if rtl { 0.0 } else { 1.0 },
        Some("left") => 0.0,
        _ => if rtl { 1.0 } else { 0.0 },
    };
    let color = text_color(style);
    // `decoration: TextDecoration.underline` (also `lineThrough`, `overline`) draws a rule along each line.
    let rule = text_prop(node.props.get("textDecoration")).map(|d| d.rsplit('.').next().unwrap_or(d).to_ascii_lowercase());
    // There is no italic face, so `fontStyle: italic` slants the upright glyphs (a synthetic oblique).
    let slant = if text_prop(node.props.get("fontStyle")).is_some_and(|s| s.to_ascii_lowercase().ends_with("italic")) { ITALIC_SLANT } else { 0.0 };
    let thickness = (size / 14.0).max(1.0);
    for (i, line) in lines.iter().enumerate() {
        let line_w = text_width(font, line, size) + extra_spacing(line, style);
        let spare = (inner_w - line_w).max(0.0);
        let x = f.x + style.padding.left + spare * share;
        let baseline = f.y + style.padding.top + ascent + line_h * i as f32;
        glyphs_spaced(pixmap, font, line, x, baseline, size, clip, color, (style.letter_spacing, style.word_spacing), slant);
        let rule_y = match rule.as_deref() {
            Some("underline") => Some(baseline + thickness * 1.5),
            Some("linethrough") => Some(baseline - size * 0.3),
            Some("overline") => Some(baseline - ascent),
            _ => None,
        };
        if let Some(y) = rule_y {
            fill(pixmap, Rect::from_xywh(x, y, line_w, thickness), color, clip);
        }
    }
}

fn draw_text(pixmap: &mut Pixmap, font: &fontdue::Font, text: &str, frame: Frame, clip: Clip, color: (u8, u8, u8), size: f32) {
    let shown = fit_text(font, text, size, frame.w - 2.0 * PAD);
    glyphs(pixmap, font, &shown, frame.x + PAD, frame.y + 2.0 + size, size, clip, color);
}

/// Shortens `text` to fit `max_w`, ending it with an ellipsis, so a narrow box shows
/// whole characters rather than cutting a glyph in half.
fn fit_text(font: &fontdue::Font, text: &str, size: f32, max_w: f32) -> String {
    if text_width(font, text, size) <= max_w {
        return text.to_string();
    }
    let ellipsis = "\u{2026}";
    let ellipsis_w = text_width(font, ellipsis, size);
    let mut out = String::new();
    let mut used = 0.0f32;
    for c in text.chars() {
        let advance = font.metrics(c, size).advance_width;
        if used + advance + ellipsis_w > max_w {
            break;
        }
        used += advance;
        out.push(c);
    }
    out.push_str(ellipsis);
    out
}

fn paint_editor(pixmap: &mut Pixmap, placed: &Placed<'_>) {
    let Some(font) = mono_font() else { return };
    let frame = placed.frame;
    let clip = placed.clip;
    let text = placed
        .node
        .props
        .get("value")
        .and_then(|v| if let PropValue::Str(s) = v { Some(s.as_str()) } else { None })
        .unwrap_or(placed.node.label.as_str());
    fill(pixmap, Rect::from_xywh(frame.x, frame.y, frame.w, frame.h), EDITOR_BG, clip);
    fill(pixmap, Rect::from_xywh(frame.x, frame.y, EDITOR_GUTTER, frame.h), GUTTER_BG, clip);
    for (i, line) in text.lines().enumerate() {
        let baseline = frame.y + EDITOR_PAD + EDITOR_LINE_H * (i as f32 + 1.0) - 4.0;
        if baseline > frame.y + frame.h {
            break;
        }
        let number = (i + 1).to_string();
        let number_w: f32 = number.chars().map(|c| font.metrics(c, EDITOR_SIZE).advance_width).sum();
        glyphs(pixmap, font, &number, frame.x + EDITOR_GUTTER - 8.0 - number_w, baseline, EDITOR_SIZE, clip, LINE_NUMBER_COLOR);
        glyphs(pixmap, font, line, frame.x + EDITOR_GUTTER + 8.0, baseline, EDITOR_SIZE, clip, EDITOR_TEXT_COLOR);
    }
}

fn fill(pixmap: &mut Pixmap, rect: Option<Rect>, color: (u8, u8, u8), clip: Clip) {
    let Some(rect) = rect else { return };
    let Some(rect) = Rect::from_ltrb(rect.left().max(clip.x0), rect.top().max(clip.y0), rect.right().min(clip.x1), rect.bottom().min(clip.y1)) else { return };
    let mut paint = Paint::default();
    paint.set_color_rgba8(color.0, color.1, color.2, 255);
    paint.anti_alias = false;
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
}

fn glyphs(pixmap: &mut Pixmap, font: &fontdue::Font, text: &str, x: f32, baseline: f32, size: f32, clip: Clip, color: (u8, u8, u8)) {
    glyphs_spaced(pixmap, font, text, x, baseline, size, clip, color, (0.0, 0.0), 0.0);
}

/// How far an oblique glyph leans: px to the right per px above the baseline.
const ITALIC_SLANT: f32 = 0.2;

/// Draws `text` with `(letter, word)` px of extra space after every character and every space,
/// each row of a glyph shifted right by `slant` px per px above the baseline.
#[allow(clippy::too_many_arguments)]
fn glyphs_spaced(pixmap: &mut Pixmap, font: &fontdue::Font, text: &str, x: f32, baseline: f32, size: f32, clip: Clip, color: (u8, u8, u8), spacing: (f32, f32), slant: f32) {
    let (pw, ph) = (pixmap.width() as i32, pixmap.height() as i32);
    let mut pen_x = x;
    for ch in text.chars() {
        let (metrics, coverage) = font.rasterize(ch, size);
        let glyph_left = pen_x + metrics.xmin as f32;
        let glyph_top = baseline - (metrics.ymin + metrics.height as i32) as f32;
        for row in 0..metrics.height {
            for col in 0..metrics.width {
                let alpha = coverage[row * metrics.width + col] as u32;
                if alpha == 0 {
                    continue;
                }
                let fy = glyph_top + row as f32;
                let fx = glyph_left + col as f32 + slant * (baseline - fy);
                let (px, py) = (fx as i32, fy as i32);
                if px < 0 || py < 0 || px >= pw || py >= ph || fx < clip.x0 || fx >= clip.x1 || fy < clip.y0 || fy >= clip.y1 {
                    continue;
                }
                let idx = py as usize * pw as usize + px as usize;
                let dst = pixmap.pixels()[idx];
                let blend = |src: u8, dst: u8| ((src as u32 * alpha + dst as u32 * (255 - alpha)) / 255) as u8;
                if let Some(out) = PremultipliedColorU8::from_rgba(
                    blend(color.0, dst.red()),
                    blend(color.1, dst.green()),
                    blend(color.2, dst.blue()),
                    255,
                ) {
                    pixmap.pixels_mut()[idx] = out;
                }
            }
        }
        pen_x += metrics.advance_width + spacing.0 + if ch == ' ' { spacing.1 } else { 0.0 };
    }
}

/// What painting needs besides the placed nodes: the pointer position and the focused field's key.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PaintState {
    pub hover: Option<(f32, f32)>,
    pub focus: Option<String>,
}

/// Horizontal inset of a button's label, in px.
const BUTTON_PAD_X: f32 = 8.0;
/// Default height of a button and minimum height of a text field. Kept below the bar heights
/// the IDE uses (28-30px) so toolbar buttons do not overflow their rows.
const BUTTON_H: f32 = 26.0;
/// Diameter of a floating action button.
const FAB_H: f32 = 56.0;
const FIELD_H: f32 = 30.0;
/// Hover tint laid over a control (white at this alpha).
const HOVER_ALPHA: u8 = 22;

fn clip_rect(clip: Clip) -> ClipRect {
    ClipRect { x0: clip.x0, y0: clip.y0, x1: clip.x1, y1: clip.y1 }
}

fn inside(frame: Frame, clip: Clip, x: f32, y: f32) -> bool {
    x >= frame.x.max(clip.x0)
        && x < (frame.x + frame.w).min(clip.x1)
        && y >= frame.y.max(clip.y0)
        && y < (frame.y + frame.h).min(clip.y1)
}

/// Paints in tree order: each node's shadow, fill, hover tint, outline and content, so a later
/// sibling (such as an overlay drawer in a `Stack`) covers earlier content.
fn paint(pixmap: &mut Pixmap, placed: &[Placed<'_>], state: &PaintState) {
    pixmap.fill(Color::from_rgba8(BACKGROUND.0, BACKGROUND.1, BACKGROUND.2, 255));
    paint_items(pixmap, placed, state);
    record_drop_targets(placed);
    paint_drag_feedback(pixmap);
}

/// Paints placed nodes in order onto `pixmap` without clearing it first.
fn paint_items(pixmap: &mut Pixmap, placed: &[Placed<'_>], state: &PaintState) {
    let font = font();
    let mut skip_until = 0;
    for (idx, p) in placed.iter().enumerate() {
        if idx < skip_until {
            continue;
        }
        if !p.thumb && matches!(p.node.kind.as_str(), "Transform" | "FittedBox" | "RotatedBox") {
            let end = subtree_end(placed, idx);
            skip_until = end;
            match transform_for(placed, idx) {
                Some(matrix) => paint_transformed(pixmap, &placed[idx + 1..end], state, matrix),
                None => paint_items(pixmap, &placed[idx + 1..end], state),
            }
            continue;
        }
        if !p.thumb && p.node.kind == "AnimatedSwitcher" {
            let end = subtree_end(placed, idx);
            skip_until = end;
            paint_switcher(pixmap, p, &placed[idx + 1..end], state);
            continue;
        }
        if !p.thumb && effects::is_layer_effect(p.node) {
            let end = subtree_end(placed, idx);
            skip_until = end;
            effects::paint_effect(pixmap, p, &placed[idx + 1..end], state);
            continue;
        }
        if !p.thumb && is_variant(p.node, "refresh") {
            let end = subtree_end(placed, idx);
            skip_until = end;
            paint_items(pixmap, &placed[idx + 1..end], state);
            refresh::paint(pixmap, p);
            continue;
        }
        if !p.thumb && is_variant(p.node, "picker") {
            picker::paint_band(pixmap, p);
        }
        if !p.thumb && is_variant(p.node, "backdropFilter") {
            effects::filter_backdrop(pixmap, p);
        }
        if !p.thumb && p.node.kind == "AnimatedOpacity" {
            let end = subtree_end(placed, idx);
            skip_until = end;
            paint_faded(pixmap, &placed[idx + 1..end], state, animated_opacity(p.node));
            continue;
        }
        if p.thumb {
            let f = p.frame;
            let color = rgb(p.node.props.get("scrollbarColor")).unwrap_or(THUMB_COLOR);
            let radius = length(p.node.props.get("scrollbarRadius")).unwrap_or(0.0);
            if radius > 0.0 {
                kit::fill_rounded(pixmap, Bounds { x: f.x, y: f.y, w: f.w, h: f.h }, radius, color, 255, clip_rect(p.clip));
            } else {
                fill(pixmap, Rect::from_xywh(f.x, f.y, f.w, f.h), color, p.clip);
            }
            continue;
        }
        let style = style_of(p.node);
        if is_editor(&p.node.kind) {
            paint_editor(pixmap, p);
            continue;
        }
        if matches!(p.node.kind.as_str(), "TextFormField" | "SearchBar" | "Autocomplete") {
            let focused = state.focus.is_some() && focus_for(p.node).map(|f| f.key).as_deref() == state.focus.as_deref();
            if let Some(font) = font {
                widgets::paint_text_form_field(pixmap, p, font, focused);
                if focused && p.node.kind == "Autocomplete" {
                    widgets::paint_autocomplete_list(pixmap, p, font);
                }
            }
            continue;
        }
        let kind = p.node.kind.as_str();
        let clip = clip_rect(p.clip);
        let bounds = Bounds { x: p.frame.x, y: p.frame.y, w: p.frame.w, h: p.frame.h };
        // Buttons keep their default look and label even when they hold an icon child.
        let is_leaf = p.node.children.is_empty() || is_labelled_control(kind);
        // A Divider's line is its fill; Flutter names it `color`.
        let own = if kind == "Divider" { style.background.or(style.color) } else { style.background };
        let fill_color = own.or_else(|| default_fill(kind, &style.variant, is_leaf));
        let hovered = !style.disabled
            && is_labelled_control(kind)
            && state.hover.is_some_and(|(x, y)| inside(p.frame, p.clip, x, y));

        if fill_color.is_some() && style.elevation > 0.0 {
            let tint = rgb(p.node.props.get("shadowColor")).unwrap_or((0, 0, 0));
            kit::shadow_tinted(pixmap, bounds, style.radius, style.elevation, tint, clip);
        }
        if let Some((colors, start, end)) = gradient_of(p.node) {
            kit::fill_gradient(pixmap, bounds, style.radius, &colors, start, end, clip);
        } else if let Some(color) = fill_color {
            let color = if style.disabled { kit::mix(color, palette::SURFACE, 0.5) } else { color };
            kit::fill_rounded(pixmap, bounds, style.radius, color, 255, clip);
        }
        if hovered {
            // `hoverColor` (with its own alpha) replaces the default white wash.
            let (tint, alpha) = match p.node.props.get("hoverColor").or(p.node.props.get("overlayColor")) {
                Some(PropValue::Color(c)) => ((c.r, c.g, c.b), c.a),
                other => rgb(other).map_or(((255, 255, 255), HOVER_ALPHA), |c| (c, HOVER_ALPHA)),
            };
            kit::fill_rounded(pixmap, bounds, style.radius, tint, alpha, clip);
        }
        if let Some((color, width)) = style.border {
            kit::stroke_rounded(pixmap, bounds, style.radius, width, color, clip);
        }
        if matches!(kind, "TextField" | "TextArea" | "TextFormField" | "SearchBar" | "Autocomplete") && state.focus.is_some() {
            let focused = focus_for(p.node).map(|f| f.key);
            if focused.as_deref() == state.focus.as_deref() {
                kit::stroke_rounded(pixmap, bounds, style.radius, 2.0, palette::PRIMARY, clip);
            }
        }
        if let (true, Some(font)) = (widgets::is_widget(kind), font) {
            // Widgets draw their own content (labels included).
            widgets::paint(pixmap, p, font);
        } else if let (true, Some(font)) = (is_leaf, font) {
            paint_leaf_content(pixmap, font, p);
        }
    }
}

/// A `gradient` fill (two or more colours, from a `BoxDecoration`'s `LinearGradient`) and where it
/// starts and ends, as fractions of the box: `gradientBegin`/`gradientEnd` are Flutter alignment
/// names such as `topLeft` (default left to right).
fn gradient_of(node: &UiNode) -> Option<(Vec<kit::Rgba>, (f32, f32), (f32, f32))> {
    let Some(PropValue::List(items)) = node.props.get("gradient") else { return None };
    let colors: Vec<kit::Rgba> = items
        .iter()
        .filter_map(|v| match v {
            PropValue::Color(c) => Some((c.r, c.g, c.b, c.a)),
            other => rgb(Some(other)).map(|(r, g, b)| (r, g, b, 255)),
        })
        .collect();
    if colors.len() < 2 {
        return None;
    }
    let point = |key: &str, default: (f32, f32)| match node.props.get(key) {
        Some(PropValue::Str(name)) => {
            let probe = UiNode::new("Align").prop("alignment", PropValue::Str(name.clone()));
            alignment_of(&probe)
        }
        _ => default,
    };
    Some((colors, point("gradientBegin", (0.0, 0.5)), point("gradientEnd", (1.0, 0.5))))
}

/// Containers add no padding unless asked; their children sit flush with their edges
/// (the parent's `gap` controls spacing). Buttons keep a horizontal inset for their label.
fn default_padding(kind: &str) -> Edges {
    if is_labelled_control(kind) {
        Edges { top: 0.0, right: BUTTON_PAD_X, bottom: 0.0, left: BUTTON_PAD_X }
    } else {
        Edges::uniform(0.0)
    }
}

fn is_labelled_control(kind: &str) -> bool {
    matches!(kind, "Button" | "DropdownButton")
}

/// Background of a node that sets none. Containers are transparent unless they are cards.
fn default_fill(kind: &str, variant: &str, is_leaf: bool) -> Option<Rgb> {
    match kind {
        "Button" | "DropdownButton" => match variant {
            "filled" | "fab" => Some(palette::PRIMARY),
            "tonal" => Some(kit::mix(palette::PRIMARY, palette::SURFACE, 0.75)),
            "outlined" | "text" | "icon" => None,
            _ => Some(BUTTON_FILL),
        },
        "TextField" | "TextArea" => Some(INPUT_FILL),
        "Divider" => Some(DIVIDER_COLOR),
        "Card" | "Drawer" => Some(palette::SURFACE),
        "Text" | "Spacer" | "Icon" | "Checkbox" => None,
        "Switch" | "Radio" | "Chip" | "Slider" | "RangeSlider" | "ToggleButtons" | "Stepper" | "NavigationRail" | "LinearProgressIndicator" | "ListTile" => None,
        "IconButton" | "CircleAvatar" | "Transform" | "FittedBox" | "RotatedBox" | "GestureDetector" | "IgnorePointer" | "AbsorbPointer" | "Dismissible" | "Draggable" | "LongPressDraggable" | "DragTarget" | "Badge" | "CircularProgressIndicator" | "AlertDialog" | "Image" | "Tabs" | "SnackBar" | "DropdownMenu" | "TextFormField" | "Autocomplete" | "DatePicker" | "TimePicker" | "SegmentedButton" | "ExpansionTile" | "SearchBar" | "BottomSheet" => None,
        "Scaffold" => Some(palette::WINDOW),
        "AppBar" => Some(palette::SURFACE),
        _ if is_leaf => Some(LEAF_FILL),
        _ => None,
    }
}

/// Text colour of a button's label for its variant.
fn button_label_color(style: &Style) -> Rgb {
    let color = match style.variant.as_str() {
        "filled" | "fab" => palette::ON_PRIMARY,
        "text" => palette::PRIMARY,
        _ => palette::ON_SURFACE,
    };
    if style.disabled {
        kit::mix(color, palette::SURFACE, 0.5)
    } else {
        color
    }
}

/// Colour of plain text: the node's own colour, else muted for secondary text, else the body colour.
fn text_color(style: &Style) -> Rgb {
    style.color.unwrap_or(if style.muted { palette::ON_SURFACE_MUTED } else { TEXT_COLOR })
}

/// Icon colour when the node sets none.
const ICON_DEFAULT_COLOR: (u8, u8, u8) = (0xE0, 0xE0, 0xE0);
/// Side of a checkbox, in px.
/// Outline and fill of a checkbox with `isError`.
const CHECK_ERROR: Rgb = (242, 139, 130);
const CHECK_SIZE: f32 = 16.0;
/// Horizontal inset of text inside a text field, in px.
const FIELD_PAD: f32 = 12.0;

/// Draws the Material icon `name`, centred in `f`.
fn draw_glyph(pixmap: &mut Pixmap, name: &str, f: Frame, color: (u8, u8, u8), clip: Clip) {
    let Some(icons) = crate::lumex_icon_font::material_icons() else { return };
    // The Material em box is larger than the drawn glyph, so rasterize a little larger.
    let Some((metrics, coverage)) = icons.rasterize(name, f.w.min(f.h) * 1.2) else { return };
    let left = f.x + (f.w - metrics.width as f32) / 2.0;
    let top = f.y + (f.h - metrics.height as f32) / 2.0;
    let (pw, ph) = (pixmap.width() as i32, pixmap.height() as i32);
    for row in 0..metrics.height {
        for col in 0..metrics.width {
            let alpha = coverage[row * metrics.width + col] as u32;
            if alpha == 0 {
                continue;
            }
            let fx = left + col as f32;
            let fy = top + row as f32;
            let (px, py) = (fx as i32, fy as i32);
            if px < 0 || py < 0 || px >= pw || py >= ph || fx < clip.x0 || fx >= clip.x1 || fy < clip.y0 || fy >= clip.y1 {
                continue;
            }
            let idx = py as usize * pw as usize + px as usize;
            let dst = pixmap.pixels()[idx];
            let blend = |src: u8, dst: u8| ((src as u32 * alpha + dst as u32 * (255 - alpha)) / 255) as u8;
            if let Some(out) = PremultipliedColorU8::from_rgba(
                blend(color.0, dst.red()),
                blend(color.1, dst.green()),
                blend(color.2, dst.blue()),
                255,
            ) {
                pixmap.pixels_mut()[idx] = out;
            }
        }
    }
}

/// Draws the icon node's `icon` prop.
fn paint_icon(pixmap: &mut Pixmap, placed: &Placed<'_>) {
    let Some(name) = text_prop(placed.node.props.get("icon")) else { return };
    let color = style_of(placed.node).color.unwrap_or(ICON_DEFAULT_COLOR);
    draw_glyph(pixmap, name, placed.frame, color, placed.clip);
}

fn paint_leaf_content(pixmap: &mut Pixmap, font: &fontdue::Font, p: &Placed<'_>) {
    let style = style_of(p.node);
    let font = kit::font_for(style.weight).unwrap_or(font);
    let f = p.frame;
    let center_y = f.y + f.h / 2.0 + style.font_size * 0.36;
    match p.node.kind.as_str() {
        "Icon" => paint_icon(pixmap, p),
        "Spacer" | "Divider" => {}
        "Button" | "DropdownButton" => {
            let text = label_of(p.node);
            let color = style.color.unwrap_or(button_label_color(&style));
            // Icons from child nodes take their own space before the label.
            let children_w: f32 = p.node.children.iter().map(|_| ICON_SIZE + ICON_GAP).sum();
            let glyph = text_prop(p.node.props.get("icon"));
            let glyph_px = button_glyph(p.node, style.variant.as_str());
            let glyph_w = if glyph.is_some() { glyph_px } else { 0.0 };
            let gap = if glyph.is_some() && !text.is_empty() { ICON_GAP * 2.0 } else { 0.0 };
            let text_w = if text.is_empty() { 0.0 } else { text_width(font, text, style.font_size) };
            let content_w = glyph_w + gap + text_w;
            let area_x = f.x + children_w;
            let area_w = (f.w - children_w).max(0.0);
            let start = area_x + (area_w - content_w).max(0.0) / 2.0;
            if let Some(name) = glyph {
                let glyph_frame = Frame { x: start, y: f.y + (f.h - glyph_px) / 2.0, w: glyph_px, h: glyph_px, depth: f.depth };
                draw_glyph(pixmap, name, glyph_frame, color, p.clip);
            }
            if !text.is_empty() {
                glyphs(pixmap, font, text, start + glyph_w + gap, center_y, style.font_size, p.clip, color);
            }
        }
        "TextField" | "TextArea" => {
            let filled = text_prop(p.node.props.get("value")).is_some_and(|v| !v.is_empty());
            let (text, color) = if filled {
                (text_prop(p.node.props.get("value")).unwrap_or(""), style.color.unwrap_or(TEXT_COLOR))
            } else {
                (text_prop(p.node.props.get("hintText")).unwrap_or(""), PLACEHOLDER_COLOR)
            };
            let shown = fit_text(font, text, style.font_size, f.w - 2.0 * FIELD_PAD);
            glyphs(pixmap, font, &shown, f.x + FIELD_PAD, center_y, style.font_size, p.clip, color);
        }
        "Text" => paint_text(pixmap, font, p, &style),
        "Checkbox" => {
            let node = p.node;
            let checked = matches!(node.props.get("checked"), Some(PropValue::Bool(true))) || matches!(node.props.get("value"), Some(PropValue::Bool(true)));
            // A `tristate` checkbox whose value is null shows a dash (indeterminate).
            let mixed = flag(node, "tristate", false) && matches!(node.props.get("value"), None | Some(PropValue::Null));
            let bx = f.x + PAD;
            let by = f.y + (f.h - CHECK_SIZE) / 2.0;
            let bounds = Bounds { x: bx, y: by, w: CHECK_SIZE, h: CHECK_SIZE };
            let clip = clip_rect(p.clip);
            let error = flag(node, "isError", false);
            let fill = if error { CHECK_ERROR } else { widgets::color_of(node, &["activeColor", "fillColor"]).unwrap_or(CHECK_ON) };
            let mark_color = widgets::color_of(node, &["checkColor"]).unwrap_or(palette::ON_PRIMARY);
            let shade = |c: Rgb| if style.disabled { kit::mix(c, palette::SURFACE, 0.5) } else { c };
            if checked || mixed {
                kit::fill_rounded(pixmap, bounds, 4.0, shade(fill), 255, clip);
                if mixed {
                    kit::stroke_polyline(pixmap, &[(bx + 4.0, by + CHECK_SIZE / 2.0), (bx + CHECK_SIZE - 4.0, by + CHECK_SIZE / 2.0)], 2.0, shade(mark_color), clip);
                } else {
                    let mark = [(bx + 3.6, by + 8.4), (bx + 6.8, by + 11.6), (bx + 12.4, by + 4.6)];
                    kit::stroke_polyline(pixmap, &mark, 2.0, shade(mark_color), clip);
                }
            } else {
                let outline = if error { CHECK_ERROR } else { style.border.map(|b| b.0).unwrap_or(CHECK_BOX) };
                let width = style.border.map_or(2.0, |b| b.1);
                kit::stroke_rounded(pixmap, bounds, 4.0, width, shade(outline), clip);
            }
            glyphs(pixmap, font, label_of(p.node), bx + CHECK_SIZE + 8.0, center_y, style.font_size, p.clip, text_color(&style));
        }
        _ => draw_text(pixmap, font, label_of(p.node), p.frame, p.clip, text_color(&style), style.font_size),
    }
}

fn text_width(font: &fontdue::Font, text: &str, size: f32) -> f32 {
    text.chars().map(|c| font.metrics(c, size).advance_width).sum()
}

fn parse_css_color(value: &str) -> Option<(u8, u8, u8)> {
    let hex = value.trim().trim_end_matches(';').trim().strip_prefix('#')?;
    if hex.len() < 6 {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&hex[range], 16).ok();
    Some((channel(0..2)?, channel(2..4)?, channel(4..6)?))
}

fn collect_css_tokens(dir: &Path, tokens: &mut Tokens) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if !name.starts_with('.') && !matches!(name.as_str(), "dist" | "build" | "node_modules") {
                collect_css_tokens(&path, tokens);
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("css") {
            let Ok(source) = std::fs::read_to_string(&path) else { continue };
            for line in source.lines() {
                let Some(declaration) = line.trim().strip_prefix("--") else { continue };
                let Some((token, value)) = declaration.split_once(':') else { continue };
                if let Some(color) = parse_css_color(value) {
                    tokens.insert(token.trim().to_string(), color);
                }
            }
        }
    }
}

/// Reads `.lumex` files that declare a `theme` block. Each `name: #hex` line inside
/// the file becomes a token, so themes live in `.lumex` rather than CSS.
fn collect_lumex_tokens(dir: &Path, tokens: &mut Tokens) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if !name.starts_with('.') && !matches!(name.as_str(), "dist" | "build" | "node_modules" | "target") {
                collect_lumex_tokens(&path, tokens);
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("lumex") {
            let Ok(source) = std::fs::read_to_string(&path) else { continue };
            if !source.lines().any(|line| line.starts_with("theme ")) {
                continue;
            }
            for line in source.lines() {
                let Some((token, value)) = line.trim().split_once(':') else { continue };
                let token = token.trim();
                if token.is_empty() || !token.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                    continue;
                }
                if let Some(color) = parse_css_color(value) {
                    tokens.insert(token.to_string(), color);
                }
            }
        }
    }
}

/// Design tokens (`$bg`, `$accent`, ...). CSS `--name: #hex;` declarations are read first,
/// then `theme` blocks in `.lumex` files, which override them.
pub fn project_tokens(project_root: &Path) -> Tokens {
    let mut tokens = Tokens::new();
    collect_css_tokens(project_root, &mut tokens);
    collect_lumex_tokens(project_root, &mut tokens);
    tokens
}

fn is_hidden(node: &UiNode) -> bool {
    matches!(node.props.get("hidden"), Some(PropValue::Bool(true)))
        || (node.kind == "Visibility" && !flag(node, "visible", true))
        || (node.kind == "Offstage" && flag(node, "offstage", false))
        || matches!(node.props.get("display"), Some(PropValue::Str(s)) if s == "none")
}

/// Removes `hidden: true` and `display: "none"` subtrees so they take no layout space.
pub fn prune_hidden(node: &mut UiNode) {
    node.children.retain(|child| !is_hidden(child));
    for child in &mut node.children {
        prune_hidden(child);
    }
}

pub fn resolve_tokens(node: &mut UiNode, tokens: &Tokens) {
    expand_border(node, tokens);
    for value in node.props.values_mut() {
        if let PropValue::Str(s) = value {
            if let Some(&(r, g, b)) = s.strip_prefix('$').and_then(|name| tokens.get(name)) {
                *value = PropValue::Color(ColorValue { r, g, b, a: 255 });
            }
        }
    }
    for child in &mut node.children {
        resolve_tokens(child, tokens);
    }
}

/// Turns a CSS-style `border` (`"1px solid #333"`, `"2px $accent"`, `"none"`) into the
/// `borderWidth` and `borderColor` the renderer draws, unless those are set already.
fn expand_border(node: &mut UiNode, tokens: &Tokens) {
    let Some(PropValue::Str(spec)) = node.props.get("border").cloned() else { return };
    let spec = spec.trim();
    if spec.is_empty() || spec.eq_ignore_ascii_case("none") || spec == "0" {
        return;
    }
    let mut width = None;
    let mut color = None;
    for part in spec.split_whitespace() {
        if let Some(&(r, g, b)) = part.strip_prefix('$').and_then(|name| tokens.get(name)) {
            color = Some(PropValue::Color(ColorValue { r, g, b, a: 255 }));
        } else if let Some(hex) = part.starts_with('#').then(|| crate::lumex_ir::parse_hex_color(part)).flatten() {
            color = Some(PropValue::Color(hex));
        } else if let Some(px) = length(Some(&PropValue::Str(part.to_string()))) {
            width = Some(px);
        }
    }
    if width == Some(0.0) {
        return;
    }
    if !node.props.contains_key("borderWidth") {
        node.props.insert("borderWidth".to_string(), PropValue::Float(width.unwrap_or(1.0) as f64));
    }
    if let (Some(color), false) = (color, node.props.contains_key("borderColor")) {
        node.props.insert("borderColor".to_string(), color);
    }
}

/// Props that describe a node's place in its parent rather than the node: a margin wrapper takes them.
const PARENT_PROPS: &[&str] = &["slot", "flex", "fit"];

/// Gives every node with a `margin` the space around it that Flutter's Container gives: the node is
/// wrapped in a transparent box padded by the margin, which takes over its place in the parent.
fn apply_margins(node: &mut UiNode) {
    for child in &mut node.children {
        apply_margins(child);
    }
    for child in &mut node.children {
        let Some(margin) = child.props.remove("margin") else { continue };
        if edges(Some(&margin), Edges::uniform(0.0)) == Edges::uniform(0.0) {
            continue;
        }
        let mut wrapper = UiNode::new("Column").with_id(format!("{}~margin", child.id)).prop("padding", margin).prop("gap", PropValue::Int(0));
        for key in PARENT_PROPS {
            if let Some(value) = child.props.remove(*key) {
                wrapper.props.insert(key.to_string(), value);
            }
        }
        let inner = std::mem::replace(child, wrapper);
        child.children.push(inner);
    }
}

struct App {
    template: UiNode,
    store: BTreeMap<String, String>,
    runtime: Option<ProjectRuntime>,
    window: Option<Rc<Window>>,
    context: Option<softbuffer::Context<Rc<Window>>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    project_root: PathBuf,
    entry: String,
    cursor: (f32, f32),
    focus: Option<Focus>,
    /// Space taken by system bars and cutouts on each side, in physical pixels. Zero on desktop.
    insets: Insets,
    /// Pan offset of content that does not fit the window, and its largest useful value.
    scroll: (f32, f32),
    max_scroll: (f32, f32),
    /// Last touch position and how far the finger has moved, to tell a tap from a drag.
    touch_last: Option<(f32, f32)>,
    touch_travel: f32,
    /// The scrolling container under the finger when a touch started, if any.
    touch_scroll: Option<String>,
    /// The sideways-scrolling container under the finger when a touch started, if any.
    touch_scroll_x: Option<String>,
    /// Mouse drag scrolling: whether the left button is held, where the drag last was, and how far it went.
    mouse_held: bool,
    mouse_last: Option<(f32, f32)>,
    mouse_travel: f32,
    mouse_scroll: Option<String>,
    mouse_scroll_x: Option<String>,
    /// Where the pointer (or a pressed finger) is, while a tooltip may be shown.
    hover: Option<(f32, f32)>,
    /// The window size the insets were last read at; they are read again when it changes.
    inset_size: (u32, u32),
}

impl App {
    fn view(&self, width: f32, height: f32, scale: f64) -> View {
        View { width, height, insets: self.insets, scroll: self.scroll, scale: scale as f32 }
    }

    /// The scrolling container under a window point on the given axis, from a fresh layout.
    /// Lays the current screen out and runs `f` on it.
    /// Notes the `RefreshIndicator` under `at`, if any, so a downward drag can pull it.
    fn grab_refresh(&mut self, at: (f32, f32)) {
        if has_variant(&self.template, "refresh") {
            self.with_layout(|placed| refresh::grab(placed, at.0, at.1));
        }
    }

    /// Grabs the `InteractiveViewer` under `at` for panning, if any.
    fn grab_viewer(&mut self, at: (f32, f32)) -> bool {
        if !has_variant(&self.template, "viewer") {
            return false;
        }
        let Some((grabbed, event)) = self.with_layout(|placed| viewer::grab(placed, at.0, at.1)) else { return false };
        if let Some((handler, payload)) = event {
            self.dispatch(&handler, &payload);
        }
        grabbed
    }

    /// Pans a grabbed viewer: true when one took the motion.
    fn drag_viewer(&mut self, dx: f32, dy: f32) -> bool {
        let Some(event) = viewer::drag(dx, dy) else { return false };
        if let Some((handler, payload)) = event {
            self.dispatch(&handler, &payload);
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
        true
    }

    fn release_viewer(&mut self) {
        if let Some((handler, payload)) = viewer::release() {
            self.dispatch(&handler, &payload);
        }
    }

    /// Feeds a vertical drag to a pulled refresh indicator: true when it took the motion.
    fn pull_refresh(&mut self, dy: f32, scroll: Option<&str>) -> bool {
        let at_top = scroll.is_none_or(|id| scroll_offset(id) <= 0.0);
        let took = refresh::drag(dy, at_top);
        if took {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
        took
    }

    fn release_refresh(&mut self) {
        if let Some((handler, payload)) = refresh::release() {
            self.dispatch(&handler, &payload);
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    /// Grabs the `CupertinoPicker` under `at`, if the screen has one there.
    fn grab_picker(&mut self, at: (f32, f32)) -> bool {
        has_variant(&self.template, "picker") && self.with_layout(|placed| picker::grab(placed, at.0, at.1)).unwrap_or(false)
    }

    fn with_layout<R>(&mut self, f: impl FnOnce(&[Placed<'_>]) -> R) -> Option<R> {
        let window = self.window.clone()?;
        let size = window.inner_size();
        let view = self.view(size.width as f32, size.height as f32, window.scale_factor());
        let bound = prepare(&self.template, &self.store, &view);
        let laid = layout_view(&bound, &view);
        Some(f(&laid.placed))
    }

    /// Runs `Listener` callbacks for a pointer `phase` (`"Down"`, `"Move"`, `"Up"`) at `at`, and on
    /// a move (or `None` when the pointer leaves the window) `MouseRegion` enter/hover/exit callbacks
    /// and its cursor. Lays the screen out only when it has such widgets.
    fn pointer(&mut self, phase: &str, at: Option<(f32, f32)>) {
        let listeners = has_variant(&self.template, "listener");
        let regions = phase == "Move" && has_variant(&self.template, "mouseRegion");
        if !listeners && !regions {
            return;
        }
        let Some((events, cursor)) = self.with_layout(|placed| {
            let mut events = Vec::new();
            if let (true, Some((x, y))) = (listeners, at) {
                events.extend(listener_events(placed, phase, x, y));
            }
            let mut cursor = None;
            if regions {
                let (hover, icon) = hover_events(placed, at);
                events.extend(hover);
                cursor = Some(icon);
            }
            (events, cursor)
        }) else {
            return;
        };
        if let (Some(icon), Some(window)) = (cursor, self.window.as_ref()) {
            window.set_cursor(cursor_icon(icon.as_deref()));
        }
        let fired = !events.is_empty();
        for (handler, payload) in events {
            self.dispatch(&handler, &payload);
        }
        if fired {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
    }

    /// Runs the handler a `Shortcuts`/`CallbackShortcuts` binds to the pressed key, if any.
    fn shortcut(&mut self, key: &Key) -> bool {
        if !has_variant(&self.template, "shortcuts") {
            return false;
        }
        let combos = key_combos(key, MODIFIERS.with(|m| m.get()));
        let Some(Some(handler)) = self.with_layout(|placed| combos.iter().find_map(|c| shortcut_handler(placed, c))) else { return false };
        self.dispatch(&handler, &BTreeMap::new());
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
        true
    }

    fn scroll_id_at(&self, at: (f32, f32), horizontal: bool) -> Option<String> {
        let window = self.window.as_ref()?;
        let size = window.inner_size();
        let view = self.view(size.width as f32, size.height as f32, window.scale_factor());
        let bound = prepare(&self.template, &self.store, &view);
        let laid = layout_view(&bound, &view);
        scroll_target(&laid.placed, at.0, at.1, horizontal)
    }

    fn pan(&mut self, dx: f32, dy: f32) {
        self.scroll = (
            (self.scroll.0 + dx).clamp(0.0, self.max_scroll.0),
            (self.scroll.1 + dy).clamp(0.0, self.max_scroll.1),
        );
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

/// Lays out the tree below the top system bar and above the bottom one, in window
/// coordinates, so painting and hit testing agree.
/// Content that is wider or taller than the window pans by `scroll`, clamped to `max_scroll`.
/// Clips are kept inside the viewport, so panned content never paints over the system bars.
struct Laid<'a> {
    placed: Vec<Placed<'a>>,
    max_scroll: (f32, f32),
}

/// Space the system takes on each side of the window (status bar, navigation bar, display
/// cutouts), in physical px.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

impl Insets {
    pub const NONE: Insets = Insets { top: 0.0, bottom: 0.0, left: 0.0, right: 0.0 };
}

/// `(top, bottom)`, with no side insets.
impl From<(f32, f32)> for Insets {
    fn from((top, bottom): (f32, f32)) -> Self {
        Insets { top, bottom, left: 0.0, right: 0.0 }
    }
}

/// The window as layout sees it: size and scale in physical px, system insets, and the pan offset.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub width: f32,
    pub height: f32,
    pub insets: Insets,
    pub scroll: (f32, f32),
    pub scale: f32,
}

/// Shows or hides nodes by window width, in logical px. `showAbove: 600` hides a node
/// when the window is narrower than 600; `showBelow: 900` hides it when it is 900 or wider.
pub fn prune_for_width(node: &mut UiNode, logical_width: f32) {
    node.children.retain(|child| breakpoint_visible(child, logical_width));
    for child in &mut node.children {
        prune_for_width(child, logical_width);
    }
}

fn breakpoint_visible(node: &UiNode, logical_width: f32) -> bool {
    if let Some(min) = length(node.props.get("showAbove")) {
        if logical_width < min {
            return false;
        }
    }
    if let Some(max) = length(node.props.get("showBelow")) {
        if logical_width >= max {
            return false;
        }
    }
    true
}

/// Copies the template with store values bound and breakpoints applied for this view.
thread_local! {
    /// Per TweenAnimationBuilder: the value it is moving from and to, and when it set off.
    static TWEEN_DRIVES: RefCell<HashMap<String, TweenDrive>> = RefCell::new(HashMap::new());
    /// Per Hero: its last laid-out position, and the flight it is on, if any.
    static HEROES: RefCell<HashMap<String, HeroState>> = RefCell::new(HashMap::new());
    /// Set while a tween is still moving. Cleared at the start of each `prepare`.
    static DRIVING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// How long a Hero flies between two places, in milliseconds.
const HERO_FLIGHT_MS: f32 = 300.0;

struct TweenDrive {
    from: f32,
    to: f32,
    start: Instant,
}

struct HeroState {
    /// The Hero node that last had this tag, and the layout pass it was seen in.
    id: String,
    pass: u64,
    /// Where that Hero's child was last laid out (x, y, width, height).
    at: (f32, f32, f32, f32),
    /// The rect the flight started from, and when.
    flight: Option<((f32, f32, f32, f32), Instant)>,
}

thread_local! {
    /// Counts layout passes, so two Heroes with one tag in the same pass are not taken for a flight.
    static LAYOUT_PASS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn next_layout_pass() {
    LAYOUT_PASS.with(|p| p.set(p.get() + 1));
}

/// The value a drive has reached at `now`, moving from `from` to `to` through `curve`.
fn drive_value_at(drive: &TweenDrive, now: Instant, duration_ms: f32, curve: &dyn Fn(f32) -> f32) -> f32 {
    let t = ((now - drive.start).as_secs_f32() * 1000.0 / duration_ms.max(1.0)).clamp(0.0, 1.0);
    drive.from + (drive.to - drive.from) * curve(t)
}

/// The value of a TweenAnimationBuilder at this frame. It starts at `begin` and glides to `end`;
/// when `end` changes it glides from wherever the value is now, as Flutter's builder does.
fn drive_value(id: &str, begin: f32, end: f32, duration_ms: f32, curve: &dyn Fn(f32) -> f32) -> f32 {
    let now = Instant::now();
    TWEEN_DRIVES.with(|drives| {
        let mut map = drives.borrow_mut();
        let drive = map.entry(id.to_string()).or_insert(TweenDrive { from: begin, to: end, start: now });
        if (drive.to - end).abs() > f32::EPSILON {
            let here = drive_value_at(drive, now, duration_ms, curve);
            *drive = TweenDrive { from: here, to: end, start: now };
        }
        let value = drive_value_at(drive, now, duration_ms, curve);
        if (now - drive.start).as_secs_f32() * 1000.0 < duration_ms {
            DRIVING.with(|d| d.set(true));
        }
        value
    })
}

/// Writes each TweenAnimationBuilder's current value into the store under its `key`, so children
/// bind to it like any other store value (`AppStore.<key>`).
fn drive_tweens(node: &UiNode, store: &mut BTreeMap<String, String>) {
    if node.kind == "TweenAnimationBuilder" {
        let begin = number(node.props.get("begin")).unwrap_or(0.0);
        let end = number(node.props.get("end")).unwrap_or(1.0);
        let curve = curve_named(text_prop(node.props.get("curve")));
        let id = format!("{}|{}", node.id, text_prop(node.props.get("key")).unwrap_or(""));
        let value = drive_value(&id, begin, end, duration_of(node), &*curve);
        if let Some(key) = text_prop(node.props.get("key")).filter(|k| !k.is_empty()) {
            store.insert(format!("AppStore.{key}"), value.to_string());
        }
    }
    for child in &node.children {
        drive_tweens(child, store);
    }
}

/// Where a Hero's child is drawn while it flies, as (x, y, width, height); `None` when it is at
/// rest at `at`, its laid-out rect. A Hero flies when the node carrying its tag changes since the last
/// layout pass (one screen's Hero replaced by the next screen's, as a route change does in Flutter):
/// it starts at the old Hero's rect and moves and resizes to its own. The same Hero moving (scroll,
/// resize, reflow) does not fly. A second Hero with the same tag in one pass is ignored.
fn hero_flight(node: &UiNode, at: (f32, f32, f32, f32)) -> Option<(f32, f32, f32, f32)> {
    if matches!(node.props.get("enabled"), Some(PropValue::Bool(false))) {
        return None;
    }
    let tag = text_prop(node.props.get("tag")).map_or_else(|| node.id.to_string(), str::to_string);
    let pass = LAYOUT_PASS.with(|p| p.get());
    let now = Instant::now();
    HEROES.with(|heroes| {
        let mut map = heroes.borrow_mut();
        let state = map.entry(tag).or_insert_with(|| HeroState { id: node.id.clone(), pass, at, flight: None });
        if state.id != node.id {
            if state.pass == pass {
                return None;
            }
            state.flight = Some((state.at, now));
            state.id = node.id.clone();
        }
        state.pass = pass;
        state.at = at;
        let (from, start) = state.flight?;
        let t = ((now - start).as_secs_f32() * 1000.0 / HERO_FLIGHT_MS).clamp(0.0, 1.0);
        if t >= 1.0 {
            state.flight = None;
            return None;
        }
        ANIMATING.with(|a| a.set(true));
        let k = curve_named(Some("fastOutSlowIn"))(t);
        let lerp = |a: f32, b: f32| a + (b - a) * k;
        Some((lerp(from.0, at.0), lerp(from.1, at.1), lerp(from.2, at.2), lerp(from.3, at.3)))
    })
}

pub fn prepare(template: &UiNode, store: &BTreeMap<String, String>, view: &View) -> UiNode {
    DRIVING.with(|d| d.set(false));
    let mut store = store.clone();
    drive_tweens(template, &mut store);
    let mut tree = bind(template, &store);
    let tokens = runtime_tokens(&store);
    resolve_tokens(&mut tree, &tokens);
    drop_hidden(&mut tree);
    apply_themes(&mut tree, &[]);
    prune_for_width(&mut tree, view.width / view.scale.max(0.01));
    apply_margins(&mut tree);
    resolve_cross_fades(&mut tree);
    picker::stage_pickers(&mut tree);
    viewer::stage_viewers(&mut tree);
    stage_baselines(&mut tree);
    apply_scrollbars(&mut tree, None);
    stage_switchers(&mut tree);
    tree
}

/// An `AnimatedCrossFade` shows the child its `crossFadeState` picks (`showFirst`, the default, or
/// `showSecond`; the children in slots `firstChild`/`secondChild`, else the first two) and fades
/// between them as an `AnimatedSwitcher` does.
fn resolve_cross_fades(node: &mut UiNode) {
    for child in &mut node.children {
        resolve_cross_fades(child);
    }
    if node.kind != "Column" || text_prop(node.props.get("variant")) != Some("crossFade") {
        return;
    }
    let second = text_prop(node.props.get("crossFadeState")).is_some_and(|s| s.to_ascii_lowercase().ends_with("second"));
    let slot = |c: &UiNode, name: &str| text_prop(c.props.get("slot")) == Some(name);
    let pick = if second {
        node.children.iter().position(|c| slot(c, "secondChild")).or((node.children.len() > 1).then_some(1))
    } else {
        node.children.iter().position(|c| slot(c, "firstChild")).or((!node.children.is_empty()).then_some(0))
    };
    let chosen: Vec<UiNode> = pick.map(|i| node.children.swap_remove(i)).into_iter().collect();
    node.children = chosen;
    node.kind = "AnimatedSwitcher".to_string();
}

/// `Baseline(baseline: 40)`: the child moves down so its first baseline sits `baseline` px below
/// the box's top (Flutter's `RenderBaseline`; a child taller than that is not moved up).
fn stage_baselines(node: &mut UiNode) {
    for child in &mut node.children {
        stage_baselines(child);
    }
    if !is_variant(node, "baseline") {
        return;
    }
    let Some(target) = number(node.props.get("baseline")) else { return };
    let Some(child) = node.children.first() else { return };
    let Some(own) = widgets::first_baseline(child, f32::MAX / 4.0) else { return };
    node.props.insert("padding".into(), PropValue::Str(format!("{} 0 0 0", (target - own).max(0.0))));
    node.props.insert("gap".into(), PropValue::Int(0));
}

/// A `Scrollbar`'s look (`thickness`, `thumbColor`, `radius`) goes to the scroll views inside it,
/// which draw the thumb.
fn apply_scrollbars(node: &mut UiNode, look: Option<&BTreeMap<String, PropValue>>) {
    let own: Option<BTreeMap<String, PropValue>> = (node.kind == "Column" && text_prop(node.props.get("variant")) == Some("scrollbar")).then(|| {
        let mut look = BTreeMap::new();
        for (from, to) in [("thickness", "scrollbarThickness"), ("thumbColor", "scrollbarColor"), ("color", "scrollbarColor"), ("radius", "scrollbarRadius")] {
            if let Some(v) = node.props.get(from) {
                look.entry(to.to_string()).or_insert_with(|| v.clone());
            }
        }
        look
    });
    let look = own.as_ref().or(look);
    if let Some(look) = look {
        if overflows_y(node) || overflows_x(node) {
            for (k, v) in look {
                node.props.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
    }
    for child in &mut node.children {
        apply_scrollbars(child, look);
    }
}

/// The props a theme node supplies, and the kind they apply to (`None` for a bare `Theme`, which
/// applies its colours to every descendant).
#[derive(Clone)]
struct ThemeDefault {
    target: Option<String>,
    props: BTreeMap<String, PropValue>,
}

/// The kind a theme-like node styles: `XxxTheme` styles `Xxx`, and the default text styles style `Text`.
fn theme_target(kind: &str) -> Option<String> {
    match kind {
        "DefaultTextStyle" | "AnimatedDefaultTextStyle" => Some("Text".to_string()),
        _ => kind.strip_suffix("Theme").filter(|k| !k.is_empty()).map(str::to_string),
    }
}

/// Colour props a bare `Theme` passes down to all descendants.
const THEME_COLOR_PROPS: &[&str] = &["color", "backgroundColor", "foregroundColor", "borderColor"];

/// Whether a descendant of `kind` is what a theme for `target` styles: the kind itself, or the native
/// kind its IR alias maps to (for example `ElevatedButtonTheme` styles `Button`). Plain containers
/// are not matched through an alias, or every column would take a tooltip's defaults.
fn theme_matches(kind: &str, target: &str) -> bool {
    kind == target || crate::lumex_ir::material_alias(target).is_some_and(|(native, _)| native == kind && native != "Column" && native != "Row")
}

/// Copies each theme's props onto the descendants it styles, where they don't set the prop
/// themselves. The nearest theme wins, as Flutter's inherited themes do.
fn apply_themes(node: &mut UiNode, inherited: &[ThemeDefault]) {
    for theme in inherited.iter().rev() {
        let applies = theme.target.as_deref().is_none_or(|t| theme_matches(&node.kind, t));
        if applies {
            for (key, value) in &theme.props {
                node.props.entry(key.clone()).or_insert_with(|| value.clone());
            }
        }
    }
    let mut below = inherited.to_vec();
    if let Some(target) = theme_target(&node.kind) {
        below.push(ThemeDefault { target: Some(target), props: node.props.clone() });
    } else if node.kind == "Theme" {
        let props = node.props.iter().filter(|(k, _)| THEME_COLOR_PROPS.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
        below.push(ThemeDefault { target: None, props });
    } else if matches!(node.props.get("variant"), Some(PropValue::Str(v)) if v == "directionality") {
        // `Directionality`: descendants that don't set `textDirection` take this one.
        if let Some(direction) = node.props.get("textDirection") {
            below.push(ThemeDefault { target: None, props: BTreeMap::from([("textDirection".to_string(), direction.clone())]) });
        }
    }
    for child in &mut node.children {
        apply_themes(child, &below);
    }
}

#[cfg(test)]
mod theme_tests {
    use super::*;

    #[test]
    fn a_button_theme_gives_its_buttons_defaults_and_keeps_their_own_props() {
        let mut root = UiNode::new("ButtonTheme")
            .prop("color", PropValue::Str("#ff0000".into()))
            .prop("radius", PropValue::Int(12))
            .child(UiNode::new("Button").with_label("a"))
            .child(UiNode::new("Button").prop("radius", PropValue::Int(4)).with_label("b"));
        apply_themes(&mut root, &[]);
        assert_eq!(root.children[0].props.get("color"), Some(&PropValue::Str("#ff0000".into())));
        assert_eq!(root.children[0].props.get("radius"), Some(&PropValue::Int(12)));
        assert_eq!(root.children[1].props.get("radius"), Some(&PropValue::Int(4)), "the button's own prop wins");
    }

    #[test]
    fn a_theme_does_not_style_other_kinds() {
        let mut root = UiNode::new("IconTheme").prop("size", PropValue::Int(30)).child(UiNode::new("Text").with_label("t"));
        apply_themes(&mut root, &[]);
        assert!(root.children[0].props.get("size").is_none());
    }

    #[test]
    fn the_nearest_theme_wins() {
        let mut root = UiNode::new("IconTheme")
            .prop("size", PropValue::Int(10))
            .child(UiNode::new("IconTheme").prop("size", PropValue::Int(20)).child(UiNode::new("Icon").with_label("i")));
        apply_themes(&mut root, &[]);
        assert_eq!(root.children[0].children[0].props.get("size"), Some(&PropValue::Int(20)));
    }

    #[test]
    fn a_bare_theme_passes_only_its_colours_down() {
        let mut root = UiNode::new("Theme").prop("color", PropValue::Str("#00ff00".into())).prop("padding", PropValue::Int(9)).child(UiNode::new("Text").with_label("t"));
        apply_themes(&mut root, &[]);
        assert_eq!(root.children[0].props.get("color"), Some(&PropValue::Str("#00ff00".into())));
        assert!(root.children[0].props.get("padding").is_none());
    }
}

/// Removes nodes whose `hidden` is true after binding (store flags, not static props).
fn drop_hidden(node: &mut UiNode) {
    node.children.retain(|child| !is_hidden(child));
    for child in &mut node.children {
        drop_hidden(child);
    }
}

/// Same as [`layout_view`] for a window of the given physical size, at scale 1.
fn layout_viewport<'a>(root: &'a UiNode, width: f32, height: f32, insets: (f32, f32), scroll: (f32, f32)) -> Laid<'a> {
    layout_view(root, &View { width, height, insets: insets.into(), scroll, scale: 1.0 })
}

thread_local! {
    /// The system insets and the window size (width, height), as the last layout saw them.
    static WINDOW: std::cell::Cell<(Insets, f32, f32)> = const { std::cell::Cell::new((Insets::NONE, 0.0, 0.0)) };
}

/// The insets and window size the last layout used.
fn window_insets() -> (Insets, f32, f32) {
    WINDOW.with(|w| w.get())
}

/// How much of an inset of `inset` px from a window edge is still uncovered by a node edge that is
/// `distance` px from that edge. A node already clear of the inset (or inside another SafeArea)
/// pads nothing, as in Flutter.
fn remaining_inset(inset: f32, distance: f32) -> f32 {
    if inset <= 0.0 {
        return 0.0;
    }
    (inset - distance).max(0.0)
}

/// The top inset still to pad a node placed at `y`.
fn top_inset_at(y: f32) -> f32 {
    remaining_inset(window_insets().0.top, y)
}

/// The bottom inset still to pad a node whose bottom edge is at `bottom_edge`.
fn bottom_inset_at(bottom_edge: f32) -> f32 {
    let (insets, _, height) = window_insets();
    remaining_inset(insets.bottom, height - bottom_edge)
}

/// The left inset still to pad a node whose left edge is at `x`.
fn left_inset_at(x: f32) -> f32 {
    remaining_inset(window_insets().0.left, x)
}

/// The right inset still to pad a node whose right edge is at `right_edge`.
fn right_inset_at(right_edge: f32) -> f32 {
    let (insets, width, _) = window_insets();
    remaining_inset(insets.right, width - right_edge)
}

fn layout_view<'a>(root: &'a UiNode, view: &View) -> Laid<'a> {
    clear_animating();
    next_layout_pass();
    let (width, height, insets, scroll) = (view.width, view.height, view.insets, view.scroll);
    // The window is laid out whole; SafeArea and AppBar pad themselves by the insets, as in Flutter.
    WINDOW.with(|w| w.set((insets, width, height)));
    let usable_h = height;
    let mut placed = layout(root, width, usable_h);
    // Content counts toward the pan limit only as far as an overflow-hidden ancestor lets it show.
    let right = placed.iter().map(|p| (p.frame.x + p.frame.w).min(p.clip.rx)).fold(width, f32::max);
    let content_bottom = placed.iter().map(|p| (p.frame.y + p.frame.h).min(p.clip.ry)).fold(usable_h, f32::max);
    let max_scroll = ((right - width).max(0.0), (content_bottom - usable_h).max(0.0));
    let scroll = (scroll.0.clamp(0.0, max_scroll.0), scroll.1.clamp(0.0, max_scroll.1));
    let (dx, dy) = (-scroll.0, -scroll.1);
    let (view_top, view_bottom) = (0.0, usable_h);
    for p in &mut placed {
        p.frame.x += dx;
        p.frame.y += dy;
        p.clip = Clip {
            x0: (p.clip.x0 + dx).max(0.0),
            y0: (p.clip.y0 + dy).max(view_top),
            x1: (p.clip.x1 + dx).min(width),
            y1: (p.clip.y1 + dy).min(view_bottom),
            rx: p.clip.rx,
            ry: p.clip.ry,
        };
    }
    Laid { placed, max_scroll }
}

/// The text field receiving key presses: the store path it is bound to,
/// the `onChange` handler that writes new text back, and whether Enter adds a line.
#[derive(Clone)]
struct Focus {
    key: String,
    handler: String,
    multiline: bool,
    /// `onSubmitted` of a single-line field: runs on Enter.
    submitted: Option<String>,
    /// `maxLength`: longer text is refused.
    max_len: Option<usize>,
}

/// Topmost visible node under the point, regardless of its events.
fn topmost_at<'b, 'a>(placed: &'b [Placed<'a>], x: f32, y: f32) -> Option<&'b Placed<'a>> {
    let blocked = pointer_blocked(placed);
    let chain = transform_chain(placed);
    placed
        .iter()
        .enumerate()
        .rev()
        .find(|(i, p)| {
            let (x, y) = local_point(&chain, *i, x, y);
            let f = p.frame;
            let inside = x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h;
            let visible = x >= p.clip.x0 && x < p.clip.x1 && y >= p.clip.y0 && y < p.clip.y1;
            !blocked[*i] && inside && visible
        })
        .map(|(_, p)| p)
}

fn focus_for(node: &UiNode) -> Option<Focus> {
    if !matches!(node.kind.as_str(), "TextField" | "TextArea" | "TextFormField" | "SearchBar" | "Autocomplete") {
        return None;
    }
    let Some(PropValue::Str(key)) = node.props.get("bindValueKey") else { return None };
    // Lumex writes `onChanged: handler`; events are stored under their full name.
    let handler = node.events.get("onChanged").or_else(|| node.events.get("onChange"))?.handler.clone();
    let submitted = node.events.get("onSubmitted").map(|binding| binding.handler.clone());
    let max_len = match node.props.get("maxLength") {
        Some(PropValue::Int(n)) if *n > 0 => Some(*n as usize),
        _ => None,
    };
    Some(Focus { key: key.clone(), handler, multiline: node.kind == "TextArea", submitted, max_len })
}

/// Replaces `bindText`/`bindValue`/... props that reference `AppStore` fields with their current values.
pub fn bind(node: &UiNode, store: &BTreeMap<String, String>) -> UiNode {
    let mut out = node.clone();
    let bindings: Vec<(String, String)> = out
        .props
        .iter()
        .filter_map(|(prop, value)| match value {
            PropValue::Binding(path) => Some((prop.clone(), format!("AppStore.{path}"))),
            _ => None,
        })
        .collect();
    for (prop, store_key) in bindings {
        let text = store.get(&store_key).cloned().unwrap_or_default();
        if prop == "bindText" {
            out.label = text;
            out.props.remove(&prop);
        } else if prop == "hidden" {
            // `hidden: AppStore.flag` shows or hides the node as the stored flag changes.
            out.props.insert(prop, PropValue::Bool(text == "true"));
        } else if prop == "bindValue" {
            // The field shows the store value; its key is kept so key presses can find it.
            out.props.remove(&prop);
            out.props.insert("value".to_string(), PropValue::Str(text));
            out.props.insert("bindValueKey".to_string(), PropValue::Str(store_key));
        } else {
            out.props.insert(prop, PropValue::Str(text));
        }
    }
    out.children = node.children.iter().map(|child| bind(child, store)).collect();
    out
}

fn load_runtime(project_root: &Path, entry: &str) -> Result<ProjectRuntime, String> {
    let source = std::fs::read_to_string(project_root.join(entry)).map_err(|e| e.to_string())?;
    let mut modules = HashMap::new();
    collect_lumex_modules(project_root, project_root, &mut modules);
    modules.remove(entry);
    ProjectRuntime::from_project(&source, &modules)
}

fn hit_test<'a>(placed: &[Placed<'a>], x: f32, y: f32) -> Option<&'a str> {
    let blocked = pointer_blocked(placed);
    let chain = transform_chain(placed);
    for (idx, p) in placed.iter().enumerate().rev() {
        if blocked[idx] {
            continue;
        }
        // Test in the widget's own layout space, undoing any transform it is drawn through.
        let (x, y) = local_point(&chain, idx, x, y);
        let f = p.frame;
        let inside = x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h;
        let visible = x >= p.clip.x0 && x < p.clip.x1 && y >= p.clip.y0 && y < p.clip.y1;
        if !(inside && visible) {
            continue;
        }
        // An AbsorbPointer stops the press here: nothing beneath it is hit.
        if absorbs(p.node) {
            return None;
        }
        if matches!(p.node.kind.as_str(), "AlertDialog" | "BottomSheet") {
            // A modal takes every tap its children do not handle: the scrim dismisses it.
            let card = widgets::overlay_card(p.node, p.frame);
            let on_card = x >= card.x && x < card.x + card.w && y >= card.y && y < card.y + card.h;
            if on_card || !widgets::dialog_barrier_dismissible(p.node) {
                return None;
            }
            return p.node.events.get("onDismiss").map(|binding| binding.handler.as_str());
        }
        // `onPressed` (Flutter's button callback) is an alias of `onTap`.
        if p.node.kind == "SnackBar" {
            // Only the action label responds; the rest of the bar does not block taps.
            let hit = widgets::snack_action_rect(p.node, p.frame, font()).is_some_and(|r| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h);
            if hit {
                if let Some(binding) = p.node.events.get("onAction") {
                    return Some(binding.handler.as_str());
                }
            }
            continue;
        }
        // A disabled control takes the press without acting on it, as a disabled Flutter button does.
        if matches!(p.node.props.get("disabled"), Some(PropValue::Bool(true))) {
            return None;
        }
        if let Some(binding) = p.node.events.get("onTap").or_else(|| p.node.events.get("onPressed")) {
            return Some(binding.handler.as_str());
        }
    }
    None
}

fn collect_lumex_modules(dir: &Path, base: &Path, out: &mut HashMap<String, String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if !name.starts_with('.') && !matches!(name.as_str(), "dist" | "build" | "node_modules" | "target") {
                collect_lumex_modules(&path, base, out);
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("lumex") {
            if let (Ok(rel), Ok(source)) = (path.strip_prefix(base), std::fs::read_to_string(&path)) {
                out.insert(rel.to_string_lossy().replace('\\', "/"), source);
            }
        }
    }
}


#[derive(Debug)]
enum UserEvent {
    Reload(Box<UiNode>),
    /// A background http request finished; its Lumex handler runs on the UI thread.
    HttpDone,
}

impl App {
    /// Runs a `.lumex` UI handler and adopts the resulting store state.
    /// A press at the cursor position: focuses the text field under it, or runs its tap handler.
    /// After a drag ends on a `PageView`, snaps it to the nearest page and runs `onPageChanged`.
    fn settle_pages(&mut self, key: Option<String>) {
        let Some(key) = key else { return };
        let Some(window) = self.window.clone() else { return };
        let size = window.inner_size();
        let view = self.view(size.width as f32, size.height as f32, window.scale_factor());
        let bound = prepare(&self.template, &self.store, &view);
        let laid = layout_view(&bound, &view);
        if let Some((handler, payload)) = snap_page(&laid.placed, &key) {
            self.dispatch(&handler, &payload);
        }
        window.request_redraw();
    }

    fn press(&mut self) {
        let Some(window) = self.window.clone() else { return };
        let size = window.inner_size();
        let view = self.view(size.width as f32, size.height as f32, window.scale_factor());
        let bound = prepare(&self.template, &self.store, &view);
        let laid = layout_view(&bound, &view);
        self.max_scroll = laid.max_scroll;
        let placed = laid.placed;
        remember_gesture(&placed, self.cursor.0, self.cursor.1);
        remember_dismissible(&placed, self.cursor.0, self.cursor.1);
        remember_drag(&placed, self.cursor.0, self.cursor.1);
        let focused_key = self.focus.as_ref().map(|f| f.key.clone());
        self.focus = topmost_at(&placed, self.cursor.0, self.cursor.1).and_then(|p| focus_for(p.node));
        // A tap on an autocomplete's suggestion list picks it, before anything behind the list.
        if let Some((handler, payload)) = widgets::autocomplete_tap(&placed, self.cursor.0, self.cursor.1, focused_key.as_deref()) {
            self.dispatch(&handler, &payload);
            window.request_redraw();
            return;
        }
        // Date and time pickers: an open popup takes the press first; taps step a time picker.
        if let Some(outcome) = widgets::date_press(&placed, self.cursor.0, self.cursor.1).or_else(|| widgets::time_press(&placed, self.cursor.0, self.cursor.1)) {
            if let Some(event) = outcome {
                self.dispatch(&event.0, &event.1);
            }
            window.request_redraw();
            return;
        }
        // An open dropdown menu takes the press; a closed one opens under the pointer.
        if let Some(outcome) = widgets::dropdown_press(&placed, self.cursor.0, self.cursor.1) {
            if let Some(event) = outcome {
                self.dispatch(&event.0, &event.1);
            }
            window.request_redraw();
            return;
        }
        // An open drawer takes taps outside it (closing it), before anything behind it.
        if let Some(outcome) = widgets::drawer_scrim_hit(&placed, self.cursor.0, self.cursor.1) {
            if let Some(event) = outcome {
                self.dispatch(&event.0, &event.1);
            }
            window.request_redraw();
            return;
        }
        // Value controls (switch, radio, chip, slider) report their new value first.
        if let Some((handler, payload)) = widgets::value_event(&placed, self.cursor.0, self.cursor.1) {
            self.dispatch(&handler, &payload);
            window.request_redraw();
            return;
        }
        let handler = hit_test(&placed, self.cursor.0, self.cursor.1).map(str::to_string);
        if let Some(handler) = handler {
            self.dispatch(&handler, &BTreeMap::new());
            window.request_redraw();
        } else if self.focus.is_some() {
            // Ask for IME input so the soft keyboard can type into the focused field.
            window.set_ime_allowed(true);
            window.request_redraw();
        }
    }

    /// Runs the handler of every finished background request, in completion order.
    fn run_http_completions(&mut self) {
        while let Some((handler, response)) = crate::compiler::take_http_completion() {
            crate::compiler::set_http_last_result(response);
            self.dispatch(&handler, &BTreeMap::new());
        }
    }

    /// A handler that fails partway keeps the store changes it made before the failure.
    fn dispatch(&mut self, handler: &str, payload: &BTreeMap<String, String>) {
        match self.runtime.as_mut() {
            Some(runtime) => {
                if let Err(error) = runtime.dispatch_ui_event(handler, payload) {
                    eprintln!("[lumex] {error}");
                }
                self.store = runtime.store_snapshot();
            }
            None => eprintln!("[lumex] no runtime loaded for handler '{handler}'"),
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Reload(template) => {
                self.template = *template;
                match load_runtime(&self.project_root, &self.entry) {
                    Ok(runtime) => {
                        self.store = runtime.store_snapshot();
                        self.runtime = Some(runtime);
                    }
                    Err(error) => eprintln!("[lumex] {error}"),
                }
            }
            UserEvent::HttpDone => self.run_http_completions(),
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Lumex")
            .with_inner_size(LogicalSize::new(800.0, 600.0));
        let window = Rc::new(event_loop.create_window(attrs).expect("create window"));
        let context = softbuffer::Context::new(window.clone()).expect("softbuffer context");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("softbuffer surface");
        window.request_redraw();
        self.window = Some(window);
        self.context = Some(context);
        self.surface = Some(surface);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::ModifiersChanged(modifiers) => {
                let m = modifiers.state();
                MODIFIERS.with(|cell| cell.set((m.control_key(), m.alt_key(), m.shift_key(), m.super_key())));
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as f32, position.y as f32);
                self.hover = Some(self.cursor);
                self.pointer("Move", Some(self.cursor));
                if self.mouse_held && picker::drag_to(self.cursor.1) {
                    if let Some(last) = self.mouse_last {
                        self.mouse_travel += (self.cursor.0 - last.0).abs() + (self.cursor.1 - last.1).abs();
                    }
                    self.mouse_last = Some(self.cursor);
                } else if self.mouse_held {
                    if let Some(last) = self.mouse_last {
                        let (dx, dy) = (self.cursor.0 - last.0, self.cursor.1 - last.1);
                        self.mouse_travel += dx.abs() + dy.abs();
                        drag_dismissible(self.cursor.0);
                        for (handler, payload) in drag_move(self.cursor) {
                            self.dispatch(&handler, &payload);
                        }
                        let scroll = self.mouse_scroll.clone();
                        if self.pull_refresh(dy, scroll.as_deref()) {
                            self.mouse_last = Some(self.cursor);
                            return;
                        }
                        if self.drag_viewer(dx, dy) {
                            self.mouse_last = Some(self.cursor);
                            return;
                        }
                        let across = self.mouse_scroll_x.clone().is_some_and(|id| scroll_by(&id, -dx));
                        let down = self.mouse_scroll.clone().is_some_and(|id| scroll_by(&id, -dy));
                        if across | down {
                            if let Some(window) = self.window.as_ref() {
                                window.request_redraw();
                            }
                        }
                    }
                    self.mouse_last = Some(self.cursor);
                }
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.hover = None;
                self.pointer("Move", None);
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                self.mouse_held = true;
                self.mouse_last = Some(self.cursor);
                self.mouse_travel = 0.0;
                self.mouse_scroll = self.scroll_id_at(self.cursor, false);
                self.mouse_scroll_x = self.scroll_id_at(self.cursor, true);
                self.pointer("Down", Some(self.cursor));
                self.grab_refresh(self.cursor);
                // A press on a picker starts a drag or tap that resolves on release.
                if !self.grab_picker(self.cursor) {
                    self.grab_viewer(self.cursor);
                    self.press();
                }
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => {
                self.mouse_held = false;
                self.pointer("Up", Some(self.cursor));
                self.mouse_last = None;
                self.release_refresh();
                self.release_viewer();
                if picker::grabbed() {
                    if let Some((handler, payload)) = picker::release(self.cursor.1, self.mouse_travel) {
                        self.dispatch(&handler, &payload);
                    }
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
                    return;
                }
                let key = self.mouse_scroll_x.take();
                for (handler, payload) in release_drag(self.cursor) {
                    self.dispatch(&handler, &payload);
                }
                if let Some((handler, payload)) = release_dismissible() {
                    self.dispatch(&handler, &payload);
                }
                if let Some((handler, payload)) = release_gesture(self.mouse_travel) {
                    self.dispatch(&handler, &payload);
                    if let Some(window) = self.window.clone() {
                        window.request_redraw();
                    }
                }
                if self.mouse_travel >= TAP_SLOP {
                    self.settle_pages(key);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    winit::event::MouseScrollDelta::LineDelta(x, y) => (-x * 40.0, -y * 40.0),
                    winit::event::MouseScrollDelta::PixelDelta(pos) => (-pos.x as f32, -pos.y as f32),
                };
                // An InteractiveViewer under the pointer pans, or zooms with Ctrl held.
                if has_variant(&self.template, "viewer") {
                    let (cursor, ctrl) = (self.cursor, MODIFIERS.with(|m| m.get().0));
                    if let Some(Some(outcome)) = self.with_layout(|placed| viewer::wheel(placed, cursor.0, cursor.1, dx, dy, ctrl)) {
                        if let Some((handler, payload)) = outcome {
                            self.dispatch(&handler, &payload);
                        }
                        if let Some(window) = self.window.as_ref() {
                            window.request_redraw();
                        }
                        return;
                    }
                }
                // A picker under the pointer steps through its items.
                if dy != 0.0 && has_variant(&self.template, "picker") {
                    let cursor = self.cursor;
                    if let Some(Some(outcome)) = self.with_layout(|placed| picker::wheel(placed, cursor.0, cursor.1, dy)) {
                        if let Some((handler, payload)) = outcome {
                            self.dispatch(&handler, &payload);
                        }
                        if let Some(window) = self.window.as_ref() {
                            window.request_redraw();
                        }
                        return;
                    }
                }
                // A scrolling container under the pointer takes the wheel; otherwise the view pans.
                // Sideways containers take sideways motion, and vertical motion too when no
                // vertical container is under the pointer (so a wheel can move a tab strip).
                let across = self.scroll_id_at(self.cursor, true);
                let down = self.scroll_id_at(self.cursor, false);
                let moved = (dx != 0.0 && across.as_deref().is_some_and(|id| scroll_by(id, dx)))
                    || (dy != 0.0 && down.as_deref().is_some_and(|id| scroll_by(id, dy)))
                    || (dy != 0.0 && down.is_none() && across.as_deref().is_some_and(|id| scroll_by(id, dy)));
                if moved {
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
                    return;
                }
                self.pan(dx, dy);
            }
            // Touch screens (Android). A finger that stays put taps on lift-off; one that
            // moves pans the content. Touch-down can arrive more than once for a single tap,
            // so taps fire on lift-off, not touch-down.
            WindowEvent::Touch(touch) => {
                let at = (touch.location.x as f32, touch.location.y as f32);
                match touch.phase {
                    TouchPhase::Started => {
                        self.pointer("Down", Some(at));
                        self.touch_last = Some(at);
                        self.touch_travel = 0.0;
                        self.touch_scroll = self.scroll_id_at(at, false);
                        self.touch_scroll_x = self.scroll_id_at(at, true);
                        if !self.grab_picker(at) {
                            self.grab_viewer(at);
                        }
                        self.grab_refresh(at);
                        // Holding a finger on a control shows its tooltip; lifting it taps.
                        self.hover = Some(at);
                        if let Some(window) = self.window.as_ref() {
                            window.request_redraw();
                        }
                    }
                    TouchPhase::Moved => {
                        self.pointer("Move", Some(at));
                        if let Some(last) = self.touch_last {
                            let (dx, dy) = (at.0 - last.0, at.1 - last.1);
                            self.touch_travel += dx.abs() + dy.abs();
                            if picker::drag_to(at.1) {
                                self.touch_last = Some(at);
                                if let Some(window) = self.window.as_ref() {
                                    window.request_redraw();
                                }
                                return;
                            }
                            let scroll = self.touch_scroll.clone();
                            if self.pull_refresh(dy, scroll.as_deref()) {
                                self.touch_last = Some(at);
                                return;
                            }
                            if self.drag_viewer(dx, dy) {
                                self.touch_last = Some(at);
                                return;
                            }
                            let across = self.touch_scroll_x.clone().is_some_and(|id| scroll_by(&id, -dx));
                            let down = self.touch_scroll.clone().is_some_and(|id| scroll_by(&id, -dy));
                            if across | down {
                                if let Some(window) = self.window.as_ref() {
                                    window.request_redraw();
                                }
                            } else {
                                self.pan(-dx, -dy);
                            }
                        }
                        self.touch_last = Some(at);
                    }
                    TouchPhase::Ended if picker::grabbed() => {
                        self.pointer("Up", Some(at));
                        if let Some((handler, payload)) = picker::release(at.1, self.touch_travel) {
                            self.dispatch(&handler, &payload);
                        }
                        self.touch_last = None;
                        self.touch_scroll = None;
                        self.touch_scroll_x = None;
                        self.hover = None;
                        if let Some(window) = self.window.as_ref() {
                            window.request_redraw();
                        }
                    }
                    TouchPhase::Ended => {
                        self.pointer("Up", Some(at));
                        self.release_refresh();
                        self.release_viewer();
                        if self.touch_travel >= TAP_SLOP {
                            let key = self.touch_scroll_x.clone();
                            self.settle_pages(key);
                        }
                        if self.touch_travel < TAP_SLOP {
                            self.cursor = at;
                            self.press();
                        }
                        self.touch_last = None;
                        self.touch_scroll = None;
                        self.touch_scroll_x = None;
                        self.hover = None;
                    }
                    TouchPhase::Cancelled => {
                        let _ = picker::release(at.1, f32::INFINITY);
                        refresh::cancel();
                        let _ = viewer::release();
                        self.touch_last = None;
                        self.touch_scroll = None;
                        self.touch_scroll_x = None;
                        self.hover = None;
                    }
                }
            }
            // Text committed by the soft keyboard (IME) goes into the focused field.
            WindowEvent::Ime(winit::event::Ime::Commit(typed)) => {
                let Some(focus) = self.focus.clone() else { return };
                if typed.is_empty() || typed.chars().any(|c| c.is_control()) {
                    return;
                }
                let current = self.store.get(&focus.key).cloned().unwrap_or_default();
                let mut payload = BTreeMap::new();
                payload.insert("value".to_string(), format!("{current}{typed}"));
                self.dispatch(&focus.handler, &payload);
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                // A bound shortcut takes the key before a focused field types it.
                if self.shortcut(&event.logical_key) {
                    return;
                }
                let Some(focus) = self.focus.clone() else { return };
                let current = self.store.get(&focus.key).cloned().unwrap_or_default();
                // Enter on a single-line field submits it.
                if matches!(&event.logical_key, Key::Named(NamedKey::Enter)) && !focus.multiline {
                    if let Some(handler) = focus.submitted.clone() {
                        let mut payload = BTreeMap::new();
                        payload.insert("value".to_string(), current.clone());
                        self.dispatch(&handler, &payload);
                        if let Some(window) = self.window.as_ref() {
                            window.request_redraw();
                        }
                    }
                    return;
                }
                let next = match &event.logical_key {
                    Key::Named(NamedKey::Backspace) => {
                        let mut text = current.clone();
                        text.pop();
                        text
                    }
                    Key::Named(NamedKey::Enter) if focus.multiline => format!("{current}\n"),
                    _ => {
                        // Some platforms (Android) report no `text`; the key's character is the fallback.
                        let typed = event
                            .text
                            .as_ref()
                            .map(|t| t.to_string())
                            .or_else(|| match &event.logical_key {
                                Key::Character(c) => Some(c.to_string()),
                                _ => None,
                            });
                        match typed {
                            Some(typed) if !typed.is_empty() && typed.chars().all(|c| !c.is_control()) => {
                                format!("{current}{typed}")
                            }
                            _ => return,
                        }
                    }
                };
                if next == current || focus.max_len.is_some_and(|max| next.chars().count() > max) {
                    return;
                }
                let mut payload = BTreeMap::new();
                payload.insert("value".to_string(), next);
                self.dispatch(&focus.handler, &payload);
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                // A new window size (rotation, split screen) can move the system bars and cutouts.
                if let Some(window) = self.window.as_ref() {
                    let size = window.inner_size();
                    if (size.width, size.height) != self.inset_size {
                        self.inset_size = (size.width, size.height);
                        if let Some(insets) = current_insets() {
                            self.insets = insets;
                        }
                    }
                }
                let (insets, scroll, hover) = (self.insets, self.scroll, self.hover);
                let (Some(window), Some(surface)) = (self.window.as_ref(), self.surface.as_mut()) else {
                    return;
                };
                let size = window.inner_size();
                let (w, h) = (size.width.max(1), size.height.max(1));
                if surface.resize(NonZeroU32::new(w).unwrap(), NonZeroU32::new(h).unwrap()).is_err() {
                    return;
                }
                let Some(mut pixmap) = Pixmap::new(w, h) else { return };
                let view = View {
                    width: w as f32,
                    height: h as f32,
                    insets,
                    scroll,
                    scale: window.scale_factor() as f32,
                };
                let bound = prepare(&self.template, &self.store, &view);
                let laid = layout_view(&bound, &view);
                self.max_scroll = laid.max_scroll;
                let placed = laid.placed;
                let state = PaintState { hover, focus: self.focus.as_ref().map(|f| f.key.clone()) };
                paint(&mut pixmap, &placed, &state);
                if animating() {
                    window.request_redraw();
                }
                if let Some(at) = hover {
                    if let Some(p) = tooltip_at(&placed, at.0, at.1) {
                        paint_tooltip(&mut pixmap, p, at, (w as f32, h as f32));
                    }
                }
                let Ok(mut buffer) = surface.buffer_mut() else { return };
                for (dst, src) in buffer.iter_mut().zip(pixmap.pixels()) {
                    *dst = ((src.red() as u32) << 16) | ((src.green() as u32) << 8) | src.blue() as u32;
                }
                let _ = buffer.present();
            }
            _ => {}
        }
    }
}

/// The project's own design tokens. Kept here so `prepare` can resolve them every frame
/// together with the theme the app stores at runtime (see `runtime_tokens`).
static BASE_TOKENS: RwLock<Option<Tokens>> = RwLock::new(None);

/// Builds the render tree for a project's entry file: component bodies inlined and
/// hidden nodes removed. Design tokens are resolved per frame in `prepare`, so a
/// theme change at runtime takes effect without rebuilding the tree.
pub fn build_root(project_root: &Path, entry: &str) -> UiNode {
    let tree = UiTree::from_project(project_root, entry);
    let mut root = tree.expanded_root();
    if let Ok(mut base) = BASE_TOKENS.write() {
        *base = Some(project_tokens(project_root));
    }
    prune_hidden(&mut root);
    root
}

/// Project tokens overlaid with the emulator's platform palette. Store fields named
/// `theme_<name>` (with `_` for `-`, e.g. `theme_text_muted`) become the tokens `$emu-<name>`,
/// so only the emulator screen follows the platform; the IDE keeps its own tokens.
fn runtime_tokens(store: &BTreeMap<String, String>) -> Tokens {
    let mut tokens = BASE_TOKENS
        .read()
        .ok()
        .and_then(|base| base.clone())
        .unwrap_or_default();
    for (key, value) in store {
        let Some(name) = key.strip_prefix("AppStore.theme_") else { continue };
        if let Some(color) = parse_css_color(value) {
            tokens.insert(format!("emu-{}", name.replace('_', "-")), color);
        }
    }
    tokens
}

fn source_snapshot(dir: &Path, out: &mut BTreeMap<PathBuf, (u128, u64)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if !name.starts_with('.') && !matches!(name.as_str(), "dist" | "build" | "node_modules" | "target") {
                source_snapshot(&path, out);
            }
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("lumex" | "css")) {
            if let Ok(meta) = entry.metadata() {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                out.insert(path, (modified, meta.len()));
            }
        }
    }
}

fn watch_and_reload(project_root: PathBuf, entry: String, proxy: EventLoopProxy<UserEvent>) {
    let mut last = BTreeMap::new();
    source_snapshot(&project_root, &mut last);
    loop {
        std::thread::sleep(Duration::from_millis(400));
        let mut current = BTreeMap::new();
        source_snapshot(&project_root, &mut current);
        if current != last {
            last = current;
            let root = build_root(&project_root, &entry);
            if proxy.send_event(UserEvent::Reload(Box::new(root))).is_err() {
                return;
            }
        }
    }
}

/// Opens the project in a native window and hot-reloads it when its sources change.
/// Renders the entry screen once, offscreen, to a PNG. Uses the same build, store
/// binding, layout and paint steps as the live window.
pub fn snapshot_png(project_root: &Path, entry: &str, out: &Path, width: u32, height: u32) -> Result<(), String> {
    widgets::set_asset_root(project_root);
    crate::compiler::set_thread_production_mode(true);
    let template = build_root(project_root, entry);
    let store = match load_runtime(project_root, entry) {
        Ok(runtime) => runtime.store_snapshot(),
        Err(error) => {
            eprintln!("[lumex] {error}");
            BTreeMap::new()
        }
    };
    let view = View { width: width as f32, height: height as f32, insets: Insets::NONE, scroll: (0.0, 0.0), scale: 1.0 };
    let bound = prepare(&template, &store, &view);
    let placed = layout_view(&bound, &view).placed;
    let mut pixmap = Pixmap::new(width, height).ok_or_else(|| format!("invalid size {width}x{height}"))?;
    paint(&mut pixmap, &placed, &PaintState::default());
    pixmap.save_png(out).map_err(|e| format!("{}: {e}", out.display()))
}

pub fn run_live(project_root: &Path, entry: &str) -> Result<(), String> {
    widgets::set_asset_root(project_root);
    run_with_builder(EventLoop::<UserEvent>::with_user_event(), project_root, entry, Insets::NONE)
}

/// Runs the live window inside an Android activity (NativeActivity). The `.lumex`
/// project is read from `project_root` on the device. The UI sits between the status
/// bar and the navigation bar, whose heights come from the system resources.
#[cfg(target_os = "android")]
pub fn run_android(app: AndroidApp, project_root: &Path, entry: &str) -> Result<(), String> {
    widgets::set_asset_root(project_root);
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let insets = system_insets(&app).unwrap_or(Insets::NONE);
    ANDROID_APP.with(|cell| *cell.borrow_mut() = Some(app.clone()));
    let mut builder = EventLoop::<UserEvent>::with_user_event();
    builder.with_android_app(app);
    run_with_builder(builder, project_root, entry, insets)
}

#[cfg(target_os = "android")]
thread_local! {
    /// The activity, kept so the insets can be read again when the window changes size (rotation).
    static ANDROID_APP: std::cell::RefCell<Option<AndroidApp>> = const { std::cell::RefCell::new(None) };
}

/// The window's current insets, read from the activity; `None` off Android or when unknown.
fn current_insets() -> Option<Insets> {
    #[cfg(target_os = "android")]
    {
        ANDROID_APP.with(|cell| cell.borrow().as_ref().and_then(system_insets))
    }
    #[cfg(not(target_os = "android"))]
    {
        None
    }
}

/// The insets on every side: the decor view's root window insets (system bars, widened by any
/// display cutout) once the view is attached, else the status and navigation bar heights.
#[cfg(target_os = "android")]
fn system_insets(app: &AndroidApp) -> Option<Insets> {
    window_insets_of(app).or_else(|| system_bar_insets(app).map(Insets::from))
}

/// `getWindow().getDecorView().getRootWindowInsets()`, as four sides. `None` before the view is
/// attached or below API 23.
#[cfg(target_os = "android")]
fn window_insets_of(app: &AndroidApp) -> Option<Insets> {
    use jni::objects::JObject;
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let activity_ptr = app.activity_as_ptr() as jni::sys::jobject;
    let result = vm.attach_current_thread(|env| -> jni::errors::Result<Option<Insets>> {
        let activity = unsafe { JObject::from_raw(env, activity_ptr) };
        let window = env.call_method(&activity, jni::jni_str!("getWindow"), jni::jni_sig!("()Landroid/view/Window;"), &[])?.l()?;
        if window.is_null() {
            return Ok(None);
        }
        let decor = env.call_method(&window, jni::jni_str!("getDecorView"), jni::jni_sig!("()Landroid/view/View;"), &[])?.l()?;
        if decor.is_null() {
            return Ok(None);
        }
        let root = env
            .call_method(&decor, jni::jni_str!("getRootWindowInsets"), jni::jni_sig!("()Landroid/view/WindowInsets;"), &[])?
            .l()?;
        if root.is_null() {
            return Ok(None);
        }
        let mut side = |name: &'static jni::strings::JNIStr| -> jni::errors::Result<f32> {
            Ok(env.call_method(&root, name, jni::jni_sig!("()I"), &[])?.i()? as f32)
        };
        let mut insets = Insets {
            top: side(jni::jni_str!("getSystemWindowInsetTop"))?,
            bottom: side(jni::jni_str!("getSystemWindowInsetBottom"))?,
            left: side(jni::jni_str!("getSystemWindowInsetLeft"))?,
            right: side(jni::jni_str!("getSystemWindowInsetRight"))?,
        };
        // Display cutouts (API 28+): a notch on a side in landscape widens that side.
        let cutout = env.call_method(&root, jni::jni_str!("getDisplayCutout"), jni::jni_sig!("()Landroid/view/DisplayCutout;"), &[]);
        match cutout.and_then(|c| c.l()) {
            Ok(cutout) if !cutout.is_null() => {
                let mut safe = |name: &'static jni::strings::JNIStr| -> f32 {
                    env.call_method(&cutout, name, jni::jni_sig!("()I"), &[]).and_then(|v| v.i()).map_or(0.0, |v| v as f32)
                };
                insets.top = insets.top.max(safe(jni::jni_str!("getSafeInsetTop")));
                insets.bottom = insets.bottom.max(safe(jni::jni_str!("getSafeInsetBottom")));
                insets.left = insets.left.max(safe(jni::jni_str!("getSafeInsetLeft")));
                insets.right = insets.right.max(safe(jni::jni_str!("getSafeInsetRight")));
            }
            Ok(_) => {}
            Err(_) => env.exception_clear(),
        }
        Ok(Some(insets))
    });
    match result {
        Ok(insets) => insets,
        Err(_) => {
            let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
                env.exception_clear();
                Ok(())
            });
            None
        }
    }
}

/// Reads `status_bar_height` and `navigation_bar_height` from the activity's resources.
#[cfg(target_os = "android")]
fn system_bar_insets(app: &AndroidApp) -> Option<(f32, f32)> {
    use jni::objects::{JObject, JValue};
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let activity_ptr = app.activity_as_ptr() as jni::sys::jobject;
    vm.attach_current_thread(|env| -> jni::errors::Result<(f32, f32)> {
        let activity = unsafe { JObject::from_raw(env, activity_ptr) };
        let resources = env
            .call_method(
                &activity,
                jni::jni_str!("getResources"),
                jni::jni_sig!("()Landroid/content/res/Resources;"),
                &[],
            )?
            .l()?;
        let mut dimen = |name: &str| -> jni::errors::Result<f32> {
            let name = env.new_string(name)?;
            let kind = env.new_string("dimen")?;
            let package = env.new_string("android")?;
            let id = env
                .call_method(
                    &resources,
                    jni::jni_str!("getIdentifier"),
                    jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I"),
                    &[JValue::Object(&name), JValue::Object(&kind), JValue::Object(&package)],
                )?
                .i()?;
            if id == 0 {
                return Ok(0.0);
            }
            let px = env.call_method(
                &resources,
                jni::jni_str!("getDimensionPixelSize"),
                jni::jni_sig!("(I)I"),
                &[JValue::Int(id)],
            )?;
            Ok(px.i()? as f32)
        };
        Ok((dimen("status_bar_height")?, dimen("navigation_bar_height")?))
    })
    .ok()
}

#[cfg(target_os = "android")]
pub use winit::platform::android::activity::AndroidApp;

fn run_with_builder(
    mut builder: winit::event_loop::EventLoopBuilder<UserEvent>,
    project_root: &Path,
    entry: &str,
    insets: Insets,
) -> Result<(), String> {
    // The native app is a real program: fs_* and IDE calls must hit the actual system,
    // not the simulated builtins used for compile-time checks.
    crate::compiler::set_thread_production_mode(true);
    let event_loop = builder.build().map_err(|e| e.to_string())?;
    let proxy = event_loop.create_proxy();
    let wake_proxy = proxy.clone();
    crate::compiler::set_http_wake(Box::new(move || {
        let _ = wake_proxy.send_event(UserEvent::HttpDone);
    }));
    let root = build_root(project_root, entry);
    let watch_root = project_root.to_path_buf();
    let watch_entry = entry.to_string();
    std::thread::spawn(move || watch_and_reload(watch_root, watch_entry, proxy));
    let runtime = load_runtime(project_root, entry).ok();
    let store = runtime.as_ref().map(|r| r.store_snapshot()).unwrap_or_default();
    let mut app = App {
        template: root,
        store,
        runtime,
        window: None,
        context: None,
        surface: None,
        project_root: project_root.to_path_buf(),
        entry: entry.to_string(),
        cursor: (0.0, 0.0),
        focus: None,
        insets,
        scroll: (0.0, 0.0),
        max_scroll: (0.0, 0.0),
        touch_last: None,
        touch_travel: 0.0,
        touch_scroll: None,
        touch_scroll_x: None,
        mouse_held: false,
        mouse_last: None,
        mouse_travel: 0.0,
        mouse_scroll: None,
        mouse_scroll_x: None,
        hover: None,
        inset_size: (0, 0),
    };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_stacks_children_vertically() {
        let root = UiNode::new("Column")
            .child(UiNode::new("Text"))
            .child(UiNode::new("Button"));
        let placed = layout(&root, 800.0, 600.0);
        assert_eq!(placed.len(), 3);
        assert!(placed[1].frame.y < placed[2].frame.y);
        assert_eq!(placed[1].frame.x, placed[2].frame.x);
    }

    #[test]
    fn row_places_children_horizontally() {
        let root = UiNode::new("Row")
            .child(UiNode::new("Button"))
            .child(UiNode::new("Button"));
        let placed = layout(&root, 800.0, 600.0);
        assert!(placed[1].frame.x < placed[2].frame.x);
        assert_eq!(placed[1].frame.y, placed[2].frame.y);
    }

    #[test]
    fn gap_prop_sets_spacing_between_children() {
        let root = UiNode::new("Column")
            .prop("gap", PropValue::Int(20))
            .child(UiNode::new("Text"))
            .child(UiNode::new("Button"));
        let placed = layout(&root, 800.0, 600.0);
        assert_eq!(placed[2].frame.y - placed[1].frame.y, placed[1].frame.h + 20.0);
    }

    #[test]
    fn width_and_height_props_override_measured_size() {
        let root = UiNode::new("Button")
            .prop("width", PropValue::Int(300))
            .prop("height", PropValue::Float(64.0));
        let placed = layout(&root, 800.0, 600.0);
        assert_eq!(placed[0].frame.w, 300.0);
        assert_eq!(placed[0].frame.h, 64.0);
    }

    #[test]
    fn percent_height_resolves_against_parent_content() {
        let root = UiNode::new("Column")
            .prop("height", PropValue::Str("100%".into()))
            .prop("padding", PropValue::Int(PAD as i64))
            .child(UiNode::new("Row").prop("height", PropValue::Str("50%".into())));
        let placed = layout(&root, 400.0, 300.0);
        let expected = 0.5 * (300.0 - 2.0 * PAD);
        assert!((placed[1].frame.h - expected).abs() < 0.01);
    }

    #[test]
    fn expand_child_takes_remaining_main_axis_space() {
        let root = UiNode::new("Row")
            .prop("width", PropValue::Str("100%".into()))
            .prop("padding", PropValue::Int(PAD as i64))
            .child(UiNode::new("Text").with_label("Side"))
            .child(UiNode::new("Column").prop("expand", PropValue::Bool(true)));
        let placed = layout(&root, 500.0, 300.0);
        let side = placed[1].frame.w;
        let main = placed[2].frame.w;
        assert!((side + main + PAD - 500.0 + 2.0 * PAD).abs() < 0.01);
    }

    #[test]
    fn overflowing_row_children_shrink_to_fit_parent() {
        let root = UiNode::new("Row")
            .prop("width", PropValue::Int(200))
            .child(UiNode::new("Text").with_label("a long label that is wide"))
            .child(UiNode::new("Text").with_label("another long label that is wide"));
        let placed = layout(&root, 800.0, 600.0);
        let right_edge = placed[2].frame.x + placed[2].frame.w;
        assert!(right_edge <= 200.0 + 0.01);
    }

    #[test]
    fn children_are_clipped_to_their_parent() {
        let root = UiNode::new("Column")
            .prop("width", PropValue::Int(50))
            .child(UiNode::new("Text").with_label("much wider than the panel"));
        let placed = layout(&root, 800.0, 600.0);
        assert!(placed[1].clip.x1 <= placed[0].frame.x + placed[0].frame.w + 0.01);
    }

    #[test]
    fn wrap_flows_children_onto_new_lines_when_narrow() {
        let root = UiNode::new("Wrap")
            .prop("width", PropValue::Int(120))
            .child(UiNode::new("Button").with_label("first item"))
            .child(UiNode::new("Button").with_label("second item"))
            .child(UiNode::new("Button").with_label("third item"));
        let placed = layout(&root, 800.0, 600.0);
        assert!(placed[2].frame.y > placed[1].frame.y || placed[3].frame.y > placed[1].frame.y);
    }

    #[test]
    fn stack_overlays_children_at_the_same_origin() {
        let root = UiNode::new("Stack")
            .child(UiNode::new("Text").with_label("back"))
            .child(UiNode::new("Text").with_label("front"));
        let placed = layout(&root, 800.0, 600.0);
        assert_eq!(placed[1].frame.x, placed[2].frame.x);
        assert_eq!(placed[1].frame.y, placed[2].frame.y);
    }

    #[test]
    fn hidden_children_take_no_space() {
        let mut root = UiNode::new("Column")
            .child(UiNode::new("Text").with_label("shown"))
            .child(UiNode::new("Text").with_label("hidden").prop("hidden", PropValue::Bool(true)));
        prune_hidden(&mut root);
        assert_eq!(root.children.len(), 1);
        let placed = layout(&root, 800.0, 600.0);
        assert_eq!(placed.len(), 2);
    }

    #[test]
    fn text_leaf_width_grows_with_label() {
        let short_node = UiNode::new("Text").with_label("a");
        let long_node = UiNode::new("Text").with_label("a much longer label");
        let short = layout(&short_node, 800.0, 600.0);
        let long = layout(&long_node, 800.0, 600.0);
        assert!(long[0].frame.w > short[0].frame.w);
    }

    #[test]
    fn color_props_are_read_from_hex_values() {
        let node = UiNode::new("Text").prop(
            "background",
            crate::lumex_ir::parse_prop_value("#336699"),
        );
        assert_eq!(style_of(&node).background, Some((0x33, 0x66, 0x99)));
    }

    #[test]
    fn token_props_resolve_to_declared_colors() {
        let mut tokens = Tokens::new();
        tokens.insert("bg".to_string(), (1, 2, 3));
        let mut node = UiNode::new("Text").prop("background", PropValue::Str("$bg".into()));
        resolve_tokens(&mut node, &tokens);
        assert_eq!(style_of(&node).background, Some((1, 2, 3)));
    }

    #[test]
    fn click_hits_the_topmost_node_with_a_tap_handler() {
        let root = UiNode::new("Column")
            .child(UiNode::new("Button").with_label("Open").event("onTap", "openFile"))
            .child(UiNode::new("Text").with_label("plain"));
        let placed = layout(&root, 800.0, 600.0);
        let button = placed[1].frame;
        let inside = (button.x + 2.0, button.y + 2.0);
        assert_eq!(hit_test(&placed, inside.0, inside.1), Some("openFile"));
        let text = placed[2].frame;
        assert_eq!(hit_test(&placed, text.x + 2.0, text.y + 2.0), None);
        assert_eq!(hit_test(&placed, 790.0, 590.0), None);
    }

    #[test]
    fn store_bindings_resolve_to_current_values() {
        let mut store = BTreeMap::new();
        store.insert("AppStore.label".to_string(), "Count: 3".to_string());
        let node = UiNode::new("Text").prop(
            "bindText",
            crate::lumex_ir::parse_prop_value("AppStore.label"),
        );
        assert_eq!(bind(&node, &store).label, "Count: 3");
    }

    #[test]
    fn widget_kinds_have_their_own_default_fill() {
        assert_eq!(default_fill("Text", "", false), None);
        assert_eq!(default_fill("Spacer", "", false), None);
        assert_eq!(default_fill("Button", "default", false), Some(BUTTON_FILL));
        assert_eq!(default_fill("TextField", "", false), Some(INPUT_FILL));
    }

    #[test]
    fn spacer_takes_leftover_space_like_expand() {
        let root = UiNode::new("Row")
            .prop("width", PropValue::Int(300))
            .prop("padding", PropValue::Int(PAD as i64))
            .child(UiNode::new("Text").with_label("left"))
            .child(UiNode::new("Spacer"))
            .child(UiNode::new("Text").with_label("right"));
        let placed = layout(&root, 800.0, 600.0);
        let right_edge = placed[3].frame.x + placed[3].frame.w;
        assert!((right_edge - (300.0 - PAD)).abs() < 0.01);
    }

    #[test]
    fn css_color_parser_reads_hex_declarations() {
        assert_eq!(parse_css_color(" #1e1e1e;"), Some((0x1e, 0x1e, 0x1e)));
        assert_eq!(parse_css_color("#4ec9b018"), Some((0x4e, 0xc9, 0xb0)));
        assert_eq!(parse_css_color("red"), None);
    }

    #[test]
    fn one_tap_runs_handler_once_and_updates_store() {
        let source = "module app\n\nstore AppStore\n    var count: lx_i32 = 0\n    var label: lx_str = \"Count: 0\"\n\npub fn increment() -> void\n    AppStore.count = AppStore.count + 1\n    AppStore.label = \"Count: \" + int_to_str(AppStore.count)\n";
        let mut runtime = ProjectRuntime::from_project(source, &HashMap::new()).expect("compile");
        let before = runtime.store_snapshot();
        assert_eq!(before.get("AppStore.count").map(String::as_str), Some("0"));
        let after = runtime.dispatch_ui_event("increment", &BTreeMap::new()).expect("dispatch");
        assert_eq!(after.get("AppStore.count").map(String::as_str), Some("1"));
        assert_eq!(after.get("AppStore.label").map(String::as_str), Some("Count: 1"));
    }

    #[test]
    fn labelled_button_with_icon_is_wide_enough_for_its_label() {
        let button = UiNode::new("Button")
            .with_label("New Project")
            .child(UiNode::new("Icon"));
        let placed = layout(&button, 800.0, 600.0);
        let text_w = text_size("New Project", TEXT_SIZE).0;
        assert!(placed[0].frame.w >= text_w + ICON_SIZE);
    }

    #[test]
    fn unlabelled_nodes_show_no_text() {
        assert_eq!(label_of(&UiNode::new("Button")), "");
        assert_eq!(label_of(&UiNode::new("Text").with_label("Hi")), "Hi");
    }

    #[test]
    fn overflowing_content_pans_within_its_limits() {
        // Three 100px-wide boxes in a 200px window: 300px of content, so 100px of pan.
        let mut root = UiNode::new("Row").prop("width", PropValue::Int(300)).prop("padding", PropValue::Int(0));
        for _ in 0..3 {
            root = root.child(UiNode::new("Column").prop("width", PropValue::Int(100)).prop("height", PropValue::Int(20)));
        }
        let fits = layout_viewport(&root, 200.0, 100.0, (0.0, 0.0), (0.0, 0.0));
        assert!(fits.max_scroll.0 >= 100.0 - 0.01);
        // Panning moves content left; the first box starts at -scroll.
        let panned = layout_viewport(&root, 200.0, 100.0, (0.0, 0.0), (50.0, 0.0));
        assert!((panned.placed[1].frame.x - (-50.0)).abs() < 0.01);
        let clamped = layout_viewport(&root, 200.0, 100.0, (0.0, 0.0), (9999.0, 0.0));
        assert!((clamped.placed[1].frame.x - (-fits.max_scroll.0)).abs() < 0.01);
        // Boxes sit 8px apart (default gap): 100+8+100+8+100 = 316px, so 316 - 200 = 116px of pan.
        assert!((fits.max_scroll.0 - 116.0).abs() < 0.01, "max_scroll was {:?}", fits.max_scroll);
    }

    #[test]
    fn min_and_max_size_limits_clamp_children() {
        let root = UiNode::new("Row")
            .prop("width", PropValue::Int(300))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("Column").prop("width", PropValue::Int(500)).prop("maxWidth", PropValue::Int(100)))
            .child(UiNode::new("Column").prop("width", PropValue::Int(10)).prop("minWidth", PropValue::Int(40)));
        let placed = layout(&root, 300.0, 100.0);
        assert!((placed[1].frame.w - 100.0).abs() < 0.01);
        assert!((placed[2].frame.w - 40.0).abs() < 0.01);
    }

    #[test]
    fn hidden_store_flag_shows_and_hides_nodes() {
        let mut store = BTreeMap::new();
        store.insert("AppStore.menu_hidden".to_string(), "true".to_string());
        let root = UiNode::new("Column")
            .child(UiNode::new("Text").with_label("drawer").prop("hidden", PropValue::Binding("menu_hidden".into())))
            .child(UiNode::new("Text").with_label("always"));
        let view = View { width: 400.0, height: 600.0, insets: Insets::NONE, scroll: (0.0, 0.0), scale: 1.0 };
        let closed = prepare(&root, &store, &view);
        assert_eq!(closed.children.len(), 1);
        assert_eq!(closed.children[0].label, "always");
        store.insert("AppStore.menu_hidden".to_string(), "false".to_string());
        let open = prepare(&root, &store, &view);
        assert_eq!(open.children.len(), 2);
    }

    #[test]
    fn breakpoints_hide_nodes_by_logical_width() {
        let mut root = UiNode::new("Column")
            .child(UiNode::new("Text").with_label("wide only").prop("showAbove", PropValue::Int(600)))
            .child(UiNode::new("Text").with_label("narrow only").prop("showBelow", PropValue::Int(600)));
        // 400px window at scale 1 is narrow: only the second text is shown.
        prune_for_width(&mut root, 400.0);
        assert_eq!(root.children.len(), 1);
        assert_eq!(root.children[0].label, "narrow only");
        // 800 physical px at scale 2 is 400 logical px: the same narrow result.
        let mut scaled = UiNode::new("Column")
            .child(UiNode::new("Text").with_label("wide only").prop("showAbove", PropValue::Int(600)));
        let view = View { width: 800.0, height: 600.0, insets: Insets::NONE, scroll: (0.0, 0.0), scale: 2.0 };
        prune_for_width(&mut scaled, view.width / view.scale);
        assert!(scaled.children.is_empty());
    }

    #[test]
    fn wrapping_row_flows_children_onto_new_lines() {
        let mut row = UiNode::new("Row").prop("wrap", PropValue::Bool(true)).prop("padding", PropValue::Int(0));
        for _ in 0..3 {
            row = row.child(UiNode::new("Column").prop("width", PropValue::Int(100)).prop("height", PropValue::Int(20)));
        }
        let placed = layout(&row, 220.0, 300.0);
        // Two 100px boxes and an 8px gap fit in 220px; the third starts a second line.
        assert!(placed[3].frame.y > placed[1].frame.y);
        assert!(placed[3].frame.x < 1.0);
        assert!(placed[0].frame.h >= 40.0);
    }

    #[test]
    fn long_text_ends_with_an_ellipsis_inside_its_box() {
        let Some(font) = font() else { return };
        let text = "A very long label that cannot fit in a narrow window";
        let shown = fit_text(font, text, TEXT_SIZE, 120.0);
        assert!(shown.ends_with('\u{2026}'));
        assert!(text_width(font, &shown, TEXT_SIZE) <= 120.0 + 0.01);
        assert_eq!(fit_text(font, "short", TEXT_SIZE, 300.0), "short");
    }

    #[test]
    fn content_that_fits_does_not_pan() {
        let root = UiNode::new("Column").child(UiNode::new("Text").with_label("hi"));
        let laid = layout_viewport(&root, 400.0, 300.0, (0.0, 0.0), (80.0, 80.0));
        assert_eq!(laid.max_scroll, (0.0, 0.0));
        assert_eq!(laid.placed[0].frame.x, 0.0);
    }

    #[test]
    fn overflow_inside_hidden_container_does_not_pan_the_window() {
        let clipped = UiNode::new("Column")
            .prop("width", PropValue::Int(100))
            .prop("overflow", PropValue::Str("hidden".to_string()))
            .child(UiNode::new("Column").prop("width", PropValue::Int(300)).prop("height", PropValue::Int(20)));
        let root = UiNode::new("Column").child(clipped);
        let laid = layout_viewport(&root, 200.0, 100.0, (0.0, 0.0), (0.0, 0.0));
        assert_eq!(laid.max_scroll.0, 0.0);

        // The same wide child outside a hidden container still pans the window.
        let open = UiNode::new("Column")
            .child(UiNode::new("Column").prop("width", PropValue::Int(100)).child(UiNode::new("Column").prop("width", PropValue::Int(300)).prop("height", PropValue::Int(20))));
        let laid = layout_viewport(&open, 200.0, 100.0, (0.0, 0.0), (0.0, 0.0));
        assert!((laid.max_scroll.0 - 100.0).abs() < 0.01, "max_scroll was {:?}", laid.max_scroll);
    }

    #[test]
    fn edges_accept_css_shorthand_and_px_strings() {
        let s = |v: &str| PropValue::Str(v.to_string());
        let d = Edges::uniform(8.0);
        assert_eq!(edges(Some(&PropValue::Int(6)), d), Edges::uniform(6.0));
        assert_eq!(edges(Some(&s("4px")), d), Edges::uniform(4.0));
        assert_eq!(edges(Some(&s("0 8px")), d), Edges { top: 0.0, right: 8.0, bottom: 0.0, left: 8.0 });
        assert_eq!(edges(Some(&s("1 2 3")), d), Edges { top: 1.0, right: 2.0, bottom: 3.0, left: 2.0 });
        assert_eq!(edges(Some(&s("1 2 3 4")), d), Edges { top: 1.0, right: 2.0, bottom: 3.0, left: 4.0 });
        assert_eq!(edges(Some(&s("bogus")), d), d);
        assert_eq!(edges(None, d), d);
        assert_eq!(length(Some(&s("4px"))), Some(4.0));
    }

    #[test]
    fn theme_tokens_load_from_lumex_and_override_css() {
        let dir = std::env::temp_dir().join(format!("lumex_theme_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("lib/styles")).unwrap();
        std::fs::write(dir.join("lib/styles/site.css"), ":root {\n  --bg: #111111;\n  --accent: #222222;\n}\n").unwrap();
        std::fs::write(
            dir.join("lib/styles/theme.lumex"),
            "// comment: not a token\ntheme dark\n    bg: #1e1e1e\n    green-bg: #4ec9b018\n",
        )
        .unwrap();
        let tokens = project_tokens(&dir);
        assert_eq!(tokens.get("bg"), Some(&(0x1e, 0x1e, 0x1e)));
        assert_eq!(tokens.get("accent"), Some(&(0x22, 0x22, 0x22)));
        assert_eq!(tokens.get("green-bg"), Some(&(0x4e, 0xc9, 0xb0)));
        assert!(!tokens.contains_key("comment"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ide_theme_file_is_read_and_project_loads() {
        let ide = Path::new(env!("CARGO_MANIFEST_DIR")).join("../lumex_projects/lumex_ide");
        if !ide.join("lumex.toml").exists() {
            return;
        }
        let tokens = project_tokens(&ide);
        assert_eq!(tokens.get("bg"), Some(&(0x1e, 0x1e, 0x1e)));
        assert_eq!(tokens.get("accent"), Some(&(0x00, 0x78, 0xd4)));
        load_runtime(&ide, "main.lumex").expect("IDE project loads with theme.lumex present");
    }

    #[test]
    fn catalog_builtins_work_in_production_mode() {
        crate::compiler::set_thread_production_mode(true);
        let source = "module app\n\nstore AppStore\n    var count: lx_i32 = 0\n    var label: lx_str = \"Count: 0\"\n\npub fn increment() -> void\n    AppStore.count = AppStore.count + 1\n    AppStore.label = \"Count: \" + int_to_str(AppStore.count)\n";
        let mut runtime = ProjectRuntime::from_project(source, &HashMap::new()).expect("compile");
        let store = runtime.dispatch_ui_event("increment", &BTreeMap::new());
        crate::compiler::set_thread_production_mode(false);
        let store = store.expect("dispatch in production mode");
        assert_eq!(store.get("AppStore.label").map(String::as_str), Some("Count: 1"));
    }

    #[test]
    fn fs_builtins_use_real_files_in_production_mode() {
        crate::compiler::set_thread_production_mode(true);
        let path = std::env::temp_dir().join(format!("lumex_fs_probe_{}.txt", std::process::id()));
        let path_text = path.to_string_lossy().replace('\\', "/");
        let _ = std::fs::remove_file(&path);
        let source = "module app\n\nstore AppStore\n    var content: lx_str = \"\"\n\npub fn roundTrip(path: String) -> Void\n    fs_write_str(path, \"hello lumex\")\n    AppStore.content = fs_read_str(path)\n";
        let mut runtime = ProjectRuntime::from_project(source, &HashMap::new()).expect("compile");
        let mut payload = BTreeMap::new();
        payload.insert("value".to_string(), path_text);
        let store = runtime.dispatch_ui_event("roundTrip", &payload);
        crate::compiler::set_thread_production_mode(false);
        let store = store.expect("dispatch");
        assert_eq!(store.get("AppStore.content").map(String::as_str), Some("hello lumex"));
        assert_eq!(std::fs::read_to_string(&path).expect("file on disk"), "hello lumex");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn text_field_value_round_trips_through_store_handler() {
        let source = "module app\n\nstore AppStore\n    var name: lx_str = \"\"\n\npub fn setName(value: lx_str) -> void\n    AppStore.name = value\n";
        let mut runtime = ProjectRuntime::from_project(source, &HashMap::new()).expect("compile");
        let mut payload = BTreeMap::new();
        payload.insert("value".to_string(), "Lumex".to_string());
        let store = runtime.dispatch_ui_event("setName", &payload).expect("dispatch");
        assert_eq!(store.get("AppStore.name").map(String::as_str), Some("Lumex"));

        let mut node = UiNode::new("TextField");
        node.props.insert("bindValue".to_string(), PropValue::Binding("name".to_string()));
        let bound = bind(&node, &store);
        assert_eq!(bound.props.get("value"), Some(&PropValue::Str("Lumex".to_string())));
        assert_eq!(bound.props.get("bindValueKey"), Some(&PropValue::Str("AppStore.name".to_string())));
        assert!(!bound.props.contains_key("bindValue"));
    }
}

/// Runs a Lumex backend project: `entry` is the program whose `main` calls `http_serve`.
pub fn run_backend_server(project_root: &Path, entry: &str) -> Result<(), String> {
    let source = std::fs::read_to_string(project_root.join(entry)).map_err(|e| e.to_string())?;
    let mut modules = HashMap::new();
    collect_lumex_modules(project_root, project_root, &mut modules);
    modules.remove(entry);
    crate::compiler::run_backend(&source, &modules)
}


#[cfg(test)]
mod page_view_tests {
    use super::*;

    fn pages(initial: i64) -> UiNode {
        let mut root = UiNode::new("PageView")
            .prop("widgetId", PropValue::Str("pager".into()))
            .prop("initialPage", PropValue::Int(initial))
            .event("onPageChanged", "pageChanged");
        for label in ["one", "two", "three"] {
            root = root.child(UiNode::new("Text").with_label(label));
        }
        root
    }

    #[test]
    fn pages_sit_one_viewport_apart() {
        let root = pages(0);
        let placed = layout(&root, 300.0, 100.0);
        let xs: Vec<f32> = placed.iter().filter(|p| p.node.kind == "Text").map(|p| p.frame.x).collect();
        assert_eq!(xs, vec![0.0, 300.0, 600.0]);
    }

    #[test]
    fn drag_past_halfway_snaps_to_the_next_page_and_reports_it() {
        let root = pages(0);
        let placed = layout(&root, 300.0, 100.0);
        // A drag left of 170px is more than half a page: the next page.
        SCROLL.with(|s| s.borrow_mut().insert("x:pager".into(), (170.0, 600.0)));
        let event = snap_page(&placed, "x:pager").expect("page changed");
        assert_eq!(event.0, "pageChanged");
        assert_eq!(event.1["value"], "1");
        assert_eq!(scroll_offset("x:pager"), 300.0);
        // Snapping to the same page again reports nothing.
        SCROLL.with(|s| s.borrow_mut().insert("x:pager".into(), (290.0, 600.0)));
        assert!(snap_page(&placed, "x:pager").is_none());
    }

    #[test]
    fn initial_page_sets_the_starting_offset() {
        SCROLL.with(|s| s.borrow_mut().remove("x:pager"));
        let _ = layout(&pages(2), 300.0, 100.0);
    }
}

/// Where a `Center` or `Align` puts its child, as fractions of the free space: `alignment` reads
/// `topLeft`, `topCenter`, `center` (the default), `bottomRight` and so on.
fn alignment_of(node: &UiNode) -> (f32, f32) {
    let text = match node.props.get("alignment") {
        Some(PropValue::Str(s)) => s.to_ascii_lowercase(),
        _ => return (0.5, 0.5),
    };
    let x = if text.contains("left") || text.contains("start") {
        0.0
    } else if text.contains("right") || text.contains("end") {
        1.0
    } else {
        0.5
    };
    let y = if text.contains("top") {
        0.0
    } else if text.contains("bottom") {
        1.0
    } else {
        0.5
    };
    (x, y)
}

#[cfg(test)]
mod alignment_tests {
    use super::*;

    #[test]
    fn center_puts_its_child_in_the_middle_and_align_honours_the_corner() {
        let child = || UiNode::new("Button").with_label("OK");
        let centered = UiNode::new("Center").child(child());
        let placed = layout(&centered, 200.0, 100.0);
        let c = placed.iter().find(|p| p.node.kind == "Button").expect("child");
        assert!((c.frame.x + c.frame.w / 2.0 - 100.0).abs() < 0.5);

        let corner = UiNode::new("Align").prop("alignment", PropValue::Str("bottomRight".into())).child(child());
        let placed = layout(&corner, 200.0, 100.0);
        let c = placed.iter().find(|p| p.node.kind == "Button").expect("child");
        assert!((c.frame.x + c.frame.w - 200.0).abs() < 0.5);
    }
}

// ---- Animation clock. A value that changes between frames glides to its new target.

thread_local! {
    static TWEENS: RefCell<HashMap<String, Tween>> = RefCell::new(HashMap::new());
    static ANIMATING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

const DEFAULT_DURATION_MS: f32 = 300.0;

#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    to: f32,
    start: Instant,
    duration_ms: f32,
}

impl Tween {
    /// The eased value at `now`, and whether it is still moving.
    fn value_at(&self, now: Instant) -> (f32, bool) {
        let elapsed_ms = now.duration_since(self.start).as_secs_f32() * 1000.0;
        if self.duration_ms <= 0.0 || elapsed_ms >= self.duration_ms {
            return (self.to, false);
        }
        let t = elapsed_ms / self.duration_ms;
        let eased = 1.0 - (1.0 - t).powi(3);
        (self.from + (self.to - self.from) * eased, true)
    }
}

/// The value of `key` this frame. A new `target` makes it glide from where it was over `duration_ms`
/// with an ease-out curve; the first value for a key is the target itself.
pub fn tween_value(key: &str, target: f32, duration_ms: f32) -> f32 {
    let now = Instant::now();
    let (value, moving) = TWEENS.with(|tweens| {
        let mut map = tweens.borrow_mut();
        let entry = map.entry(key.to_string()).or_insert(Tween { from: target, to: target, start: now, duration_ms: 0.0 });
        if entry.to != target {
            let (current, _) = entry.value_at(now);
            *entry = Tween { from: current, to: target, start: now, duration_ms };
        }
        entry.value_at(now)
    });
    if moving {
        ANIMATING.with(|a| a.set(true));
    }
    value
}

/// Whether any value is still gliding. The window keeps redrawing while this holds.
pub fn animating() -> bool {
    ANIMATING.with(|a| a.get()) || DRIVING.with(|d| d.get())
}

fn clear_animating() {
    ANIMATING.with(|a| a.set(false));
}

fn duration_of(node: &UiNode) -> f32 {
    number(node.props.get("duration")).unwrap_or(DEFAULT_DURATION_MS).max(0.0)
}

/// A size that an `AnimatedContainer` or `AnimatedSize` glides towards; other nodes take the target as it is.
fn animated(node: &UiNode, axis: &str, target: Option<f32>) -> Option<f32> {
    match target {
        Some(t) if matches!(node.kind.as_str(), "AnimatedContainer" | "AnimatedSize") => {
            Some(tween_value(&format!("{}:{axis}", node.id), t, duration_of(node)))
        }
        other => other,
    }
}

/// An `AnimatedAlign` glides its child's alignment; other nodes keep the alignment they were given.
fn animated_alignment(node: &UiNode, (ax, ay): (f32, f32)) -> (f32, f32) {
    if node.kind != "AnimatedAlign" {
        return (ax, ay);
    }
    let d = duration_of(node);
    (tween_value(&format!("{}:ax", node.id), ax, d), tween_value(&format!("{}:ay", node.id), ay, d))
}

#[cfg(test)]
mod animation_tests {
    use super::*;

    #[test]
    fn a_new_target_glides_from_the_old_value_and_the_window_keeps_drawing() {
        assert_eq!(tween_value("anim-a:width", 100.0, 1000.0), 100.0);
        assert!(!animating());
        let v = tween_value("anim-a:width", 200.0, 1000.0);
        assert!((100.0..200.0).contains(&v), "starts near the old value, got {v}");
        assert!(animating());
    }

    #[test]
    fn zero_duration_jumps_straight_to_the_target() {
        tween_value("anim-b:width", 10.0, 0.0);
        assert_eq!(tween_value("anim-b:width", 50.0, 0.0), 50.0);
    }

    #[test]
    fn animated_container_takes_its_first_width_then_glides() {
        let root = UiNode::new("AnimatedContainer").with_id("anim-c").prop("width", PropValue::Int(120));
        let placed = layout(&root, 300.0, 200.0);
        assert_eq!(placed[0].frame.w, 120.0);
    }
}

/// The end (exclusive) of the subtree rooted at `placed[idx]`: placement lists a node before its
/// children, and the next node at the same or a shallower depth starts a sibling.
fn subtree_end(placed: &[Placed<'_>], idx: usize) -> usize {
    let depth = placed[idx].frame.depth;
    placed[idx + 1..].iter().position(|p| !p.thumb && p.frame.depth <= depth).map_or(placed.len(), |i| idx + 1 + i)
}

/// The opacity an `AnimatedOpacity` glides to, in 0..=1.
fn animated_opacity(node: &UiNode) -> f32 {
    let target = number(node.props.get("opacity")).unwrap_or(1.0).clamp(0.0, 1.0);
    tween_value(&format!("{}:opacity", node.id), target, duration_of(node))
}

/// Paints a subtree at `alpha`. Below full opacity it is drawn into a transparent layer which is then
/// blended, so the whole subtree fades together rather than each part separately.
fn paint_faded(pixmap: &mut Pixmap, placed: &[Placed<'_>], state: &PaintState, alpha: f32) {
    if alpha >= 1.0 {
        paint_items(pixmap, placed, state);
        return;
    }
    if alpha <= 0.0 {
        return;
    }
    let Some(mut layer) = Pixmap::new(pixmap.width(), pixmap.height()) else { return };
    paint_items(&mut layer, placed, state);
    let paint = PixmapPaint { opacity: alpha, ..PixmapPaint::default() };
    pixmap.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), None);
}

thread_local! {
    /// Per AnimatedSwitcher (by node id): the child it shows, and the one fading out, if any.
    static SWITCHERS: RefCell<HashMap<String, SwitchState>> = RefCell::new(HashMap::new());
}

struct SwitchState {
    /// The identity of the child shown, and that child as it was last prepared.
    shown: String,
    last: Option<UiNode>,
    /// The child being replaced, kept in the tree and drawn live while it fades out.
    outgoing: Option<UiNode>,
    started: Option<Instant>,
}

/// Marks the wrapper that holds a switcher's outgoing child.
const OUTGOING_PROP: &str = "__switcherOutgoing";

/// Gives every node in a subtree a distinct id, so the outgoing copy of a child does not share
/// ids (focus, scroll, hit targets) with the child that replaced it.
fn retag_outgoing(node: &mut UiNode) {
    node.id = format!("{}~out", node.id);
    for child in &mut node.children {
        retag_outgoing(child);
    }
}

/// How long a switch takes: the longer of `duration` and `reverseDuration`, in ms.
fn switch_spans(node: &UiNode) -> (f32, f32) {
    let in_ms = duration_of(node).max(1.0);
    let out_ms = number(node.props.get("reverseDuration")).map_or(in_ms, |ms| ms.max(1.0));
    (in_ms, out_ms)
}

/// For each AnimatedSwitcher whose child changed, keeps the previous child in the tree behind the
/// new one (inside an `IgnorePointer`, so it takes no taps) until it has faded out. The outgoing child
/// is laid out and painted every frame like any other node, so anything animating inside it keeps
/// moving, and it follows the switcher if that moves or resizes.
fn stage_switchers(node: &mut UiNode) {
    if node.kind == "AnimatedSwitcher" {
        let current = node.children.first().map(child_identity).unwrap_or_default();
        let first = node.children.first().cloned();
        let (in_ms, out_ms) = switch_spans(node);
        let now = Instant::now();
        let outgoing = SWITCHERS.with(|s| {
            let mut map = s.borrow_mut();
            let entry = map.entry(node.id.clone()).or_insert_with(|| SwitchState { shown: current.clone(), last: first.clone(), outgoing: None, started: None });
            if entry.shown != current {
                entry.outgoing = entry.last.take();
                entry.shown = current;
                entry.started = Some(now);
            }
            entry.last = first;
            let done = entry.started.is_none_or(|start| (now - start).as_secs_f32() * 1000.0 >= in_ms.max(out_ms));
            if done {
                entry.outgoing = None;
                entry.started = None;
            }
            entry.outgoing.clone()
        });
        for child in &mut node.children {
            stage_switchers(child);
        }
        if let Some(mut old) = outgoing {
            retag_outgoing(&mut old);
            let wrapper = UiNode::new("IgnorePointer")
                .with_id(&format!("{}~outgoing", node.id))
                .prop(OUTGOING_PROP, PropValue::Bool(true))
                .prop("padding", PropValue::Int(0))
                .child(old);
            node.children.push(wrapper);
        }
        return;
    }
    for child in &mut node.children {
        stage_switchers(child);
    }
}

/// The identity an AnimatedSwitcher compares children by: their `key`, else their node id.
fn child_identity(node: &UiNode) -> String {
    text_prop(node.props.get("key")).map(str::to_string).unwrap_or_else(|| node.id.to_string())
}

/// A named Flutter curve, as the switcher props write it (`Curves.easeIn` or `easeIn`).
/// Unknown or missing names are linear, which is Flutter's default for AnimatedSwitcher.
fn curve_named(name: Option<&str>) -> Box<dyn Fn(f32) -> f32> {
    let name = name.unwrap_or("linear").trim().trim_start_matches("Curves.").to_string();
    match name.as_str() {
        "easeIn" => Box::new(|t| t * t),
        "easeOut" => Box::new(|t| 1.0 - (1.0 - t) * (1.0 - t)),
        "easeInOut" => Box::new(|t| if t < 0.5 { 2.0 * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(2) / 2.0 }),
        "fastOutSlowIn" => Box::new(|t| cubic_bezier(0.4, 0.0, 0.2, 1.0, t)),
        _ => Box::new(|t| t),
    }
}

/// The y of a CSS-style cubic Bézier at input `x`, found by bisection on its parameter.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let at = |p: f32, a: f32, b: f32| 3.0 * (1.0 - p) * (1.0 - p) * p * a + 3.0 * (1.0 - p) * p * p * b + p * p * p;
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if at(mid, x1, x2) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at((lo + hi) / 2.0, y1, y2)
}

/// Paints an AnimatedSwitcher: the outgoing child (see [`stage_switchers`]) fades out over
/// `reverseDuration` (default `duration`) through `switchOutCurve`, underneath the new child, which
/// fades in over `duration` through `switchInCurve`. Both curves default to linear, as in Flutter.
fn paint_switcher(pixmap: &mut Pixmap, p: &Placed<'_>, child: &[Placed<'_>], state: &PaintState) {
    let (in_ms, out_ms) = switch_spans(p.node);
    let started = SWITCHERS.with(|s| s.borrow().get(&p.node.id).and_then(|e| e.started));
    let elapsed_ms = started.map_or(f32::MAX, |start| start.elapsed().as_secs_f32() * 1000.0);
    let t_in = (elapsed_ms / in_ms).clamp(0.0, 1.0);
    let t_out = (elapsed_ms / out_ms).clamp(0.0, 1.0);
    let alpha_in = curve_named(text_prop(p.node.props.get("switchInCurve")))(t_in).clamp(0.0, 1.0);
    let alpha_out = (1.0 - curve_named(text_prop(p.node.props.get("switchOutCurve")))(t_out)).clamp(0.0, 1.0);
    if t_in < 1.0 || t_out < 1.0 {
        ANIMATING.with(|a| a.set(true));
    }
    // Split the placed children into one run per child subtree.
    let mut runs: Vec<&[Placed<'_>]> = Vec::new();
    let mut i = 0;
    while i < child.len() {
        let end = subtree_end(child, i);
        runs.push(&child[i..end]);
        i = end;
    }
    let is_outgoing = |run: &&[Placed<'_>]| run.first().is_some_and(|r| matches!(r.node.props.get(OUTGOING_PROP), Some(PropValue::Bool(true))));
    for run in runs.iter().filter(|r| is_outgoing(r)) {
        paint_faded(pixmap, run, state, alpha_out);
    }
    for run in runs.iter().filter(|r| !is_outgoing(r)) {
        paint_faded(pixmap, run, state, alpha_in);
    }
}

#[cfg(test)]
mod curve_tests {
    use super::*;

    #[test]
    fn named_curves_hit_their_known_points() {
        assert!((curve_named(Some("Curves.easeIn"))(0.5) - 0.25).abs() < 1e-4);
        assert!((curve_named(Some("easeOut"))(0.5) - 0.75).abs() < 1e-4);
        assert!((curve_named(None)(0.3) - 0.3).abs() < 1e-6, "linear by default");
        let fast = curve_named(Some("fastOutSlowIn"));
        assert!(fast(0.0).abs() < 1e-3 && (fast(1.0) - 1.0).abs() < 1e-3);
        assert!(fast(0.5) > 0.5, "fast out, slow in: ahead of linear at the midpoint");
    }
}

#[cfg(test)]
mod decoration_tests {
    use super::*;

    fn view() -> View {
        View { width: 300.0, height: 300.0, insets: Insets::NONE, scroll: (0.0, 0.0), scale: 1.0 }
    }

    #[test]
    fn border_shorthand_becomes_width_and_color() {
        let mut node = UiNode::new("Column").prop("border", PropValue::Str("2px solid $line".into()));
        let tokens: Tokens = HashMap::from([("line".to_string(), (10, 20, 30))]);
        resolve_tokens(&mut node, &tokens);
        assert_eq!(border_of(&node, "default"), Some(((10, 20, 30), 2.0)));
        let mut none = UiNode::new("Column").prop("border", PropValue::Str("none".into()));
        resolve_tokens(&mut none, &tokens);
        assert_eq!(border_of(&none, "default"), None);
        let mut hex = UiNode::new("Column").prop("border", PropValue::Str("1px solid #ff0000".into()));
        resolve_tokens(&mut hex, &tokens);
        assert_eq!(border_of(&hex, "default"), Some(((255, 0, 0), 1.0)));
    }

    #[test]
    fn margin_puts_space_around_the_node() {
        let boxed = UiNode::new("Column").with_id("boxed").prop("margin", PropValue::Str("10px 0 0 20px".into())).prop("height", PropValue::Int(40)).prop("padding", PropValue::Int(0));
        let root = UiNode::new("Column").prop("padding", PropValue::Int(0)).child(boxed).child(UiNode::new("Text").with_label("after"));
        let bound = prepare(&root, &BTreeMap::new(), &view());
        let placed = layout(&bound, 300.0, 300.0);
        let b = placed.iter().find(|p| p.node.id == "boxed").expect("boxed");
        assert_eq!((b.frame.x, b.frame.y), (20.0, 10.0));
        let after = placed.iter().find(|p| p.node.label == "after").expect("after");
        assert!(after.frame.y >= 50.0, "the next sibling starts below the margin box, y = {}", after.frame.y);
    }

    #[test]
    fn a_margin_wrapper_takes_the_nodes_slot() {
        let mut root = UiNode::new("Scaffold").child(UiNode::new("Column").prop("slot", PropValue::Str("body".into())).prop("margin", PropValue::Int(8)));
        apply_margins(&mut root);
        let wrapper = &root.children[0];
        assert_eq!(wrapper.props.get("slot"), Some(&PropValue::Str("body".into())));
        assert!(wrapper.children[0].props.get("slot").is_none());
    }
}

#[cfg(test)]
mod switcher_tests {
    use super::*;

    fn switcher(id: &str, child: &str, ms: i64) -> UiNode {
        UiNode::new("AnimatedSwitcher")
            .with_id(id)
            .prop("duration", PropValue::Int(ms))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("Text").with_id(&format!("{id}.0")).prop("key", PropValue::Str(child.into())).with_label(child))
    }

    fn view() -> View {
        View { width: 300.0, height: 300.0, insets: Insets::NONE, scroll: (0.0, 0.0), scale: 1.0 }
    }

    /// Prepares, lays out and paints a frame; returns the labels of the Text nodes laid out.
    fn frame(root: &UiNode) -> Vec<String> {
        let bound = prepare(root, &BTreeMap::new(), &view());
        let placed = layout(&bound, 300.0, 300.0);
        let mut pixmap = Pixmap::new(300, 300).expect("pixmap");
        paint(&mut pixmap, &placed, &PaintState::default());
        placed.iter().filter(|p| p.node.kind == "Text").map(|p| p.node.label.clone()).collect()
    }

    #[test]
    fn the_outgoing_child_stays_in_the_tree_while_it_fades() {
        frame(&switcher("sw-live", "first", 10_000));
        let texts = frame(&switcher("sw-live", "second", 10_000));
        assert_eq!(texts, vec!["second".to_string(), "first".to_string()], "both laid out, live");
        assert!(animating(), "the switch asks for frames until it settles");
        let bound = prepare(&switcher("sw-live", "second", 10_000), &BTreeMap::new(), &view());
        let wrapper = &bound.children[1];
        assert_eq!(wrapper.kind, "IgnorePointer", "the outgoing child takes no taps");
        assert_ne!(wrapper.children[0].id, bound.children[0].id, "outgoing ids are distinct");
    }

    #[test]
    fn the_outgoing_child_is_dropped_once_the_switch_settles() {
        frame(&switcher("sw-done", "first", 1));
        frame(&switcher("sw-done", "second", 1));
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(frame(&switcher("sw-done", "second", 1)), vec!["second".to_string()]);
    }

    #[test]
    fn the_outgoing_child_follows_the_switcher_when_it_moves() {
        let at = |top: i64, label: &str| {
            UiNode::new("Column")
                .prop("padding", PropValue::Int(0))
                .child(UiNode::new("Container").prop("height", PropValue::Int(top)).prop("padding", PropValue::Int(0)))
                .child(switcher("sw-move", label, 10_000))
        };
        frame(&at(0, "first"));
        frame(&at(0, "second"));
        let bound = prepare(&at(80, "second"), &BTreeMap::new(), &view());
        let placed = layout(&bound, 300.0, 300.0);
        let old = placed.iter().find(|p| p.node.label == "first").expect("outgoing");
        assert!(old.frame.y >= 80.0, "laid out at the switcher's new place, y = {}", old.frame.y);
    }
}

#[cfg(test)]
mod opacity_tests {
    use super::*;

    fn centre_pixel(root: &UiNode) -> (u8, u8, u8) {
        let placed = layout(root, 100.0, 100.0);
        let mut pixmap = Pixmap::new(100, 100).expect("pixmap");
        paint(&mut pixmap, &placed, &PaintState { hover: None, focus: None });
        let px = pixmap.pixel(50, 50).expect("pixel");
        (px.red(), px.green(), px.blue())
    }

    fn card() -> UiNode {
        UiNode::new("Card").prop("width", PropValue::Int(100)).prop("height", PropValue::Int(100))
    }

    #[test]
    fn a_fully_transparent_subtree_leaves_the_background() {
        let hidden = UiNode::new("AnimatedOpacity").with_id("op-test-0").prop("opacity", PropValue::Int(0)).child(card());
        assert_eq!(centre_pixel(&hidden), BACKGROUND);
    }

    #[test]
    fn an_opaque_subtree_paints_its_fill() {
        let shown = UiNode::new("AnimatedOpacity").with_id("op-test-1").prop("opacity", PropValue::Int(1)).child(card());
        assert_eq!(centre_pixel(&shown), palette::SURFACE);
    }
}

// ---- Pointer blocking and gestures.

const LONG_PRESS_MS: f32 = 500.0;
const DOUBLE_TAP_MS: f32 = 300.0;

#[derive(Clone)]
struct GesturePress {
    id: String,
    on_long: Option<String>,
    on_double: Option<String>,
    at: Instant,
}

thread_local! {
    static GESTURE_DOWN: RefCell<Option<GesturePress>> = const { RefCell::new(None) };
    static LAST_TAP: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) };
}

fn flag(node: &UiNode, key: &str, default: bool) -> bool {
    match node.props.get(key) {
        Some(PropValue::Bool(b)) => *b,
        _ => default,
    }
}

/// Whether an `AbsorbPointer` (with `absorbing` on) stops presses that reach it.
fn absorbs(node: &UiNode) -> bool {
    node.kind == "AbsorbPointer" && flag(node, "absorbing", true)
}

/// Placed entries that take no pointer events: an active `IgnorePointer` and everything inside it,
/// and everything inside an active `AbsorbPointer`.
fn pointer_blocked(placed: &[Placed<'_>]) -> Vec<bool> {
    let mut blocked = vec![false; placed.len()];
    for (i, p) in placed.iter().enumerate() {
        if p.thumb {
            continue;
        }
        let ignores = p.node.kind == "IgnorePointer" && flag(p.node, "ignoring", true);
        if !(ignores || absorbs(p.node)) {
            continue;
        }
        let end = subtree_end(placed, i);
        for slot in blocked.iter_mut().take(end).skip(i + 1) {
            *slot = true;
        }
        if ignores {
            blocked[i] = true;
        }
    }
    blocked
}

fn handler_named(node: &UiNode, event: &str) -> Option<String> {
    node.events.get(event).map(|b| b.handler.clone())
}

/// Called on press: notes the `GestureDetector` under the pointer, if it has a long-press or
/// double-tap handler, and when the press started.
pub fn remember_gesture(placed: &[Placed<'_>], x: f32, y: f32) {
    let blocked = pointer_blocked(placed);
    let chain = transform_chain(placed);
    let target = placed.iter().enumerate().rev().find(|(i, p)| {
        let (x, y) = local_point(&chain, *i, x, y);
        let f = p.frame;
        let inside = x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h;
        let visible = x >= p.clip.x0 && x < p.clip.x1 && y >= p.clip.y0 && y < p.clip.y1;
        !blocked[*i] && !p.thumb && p.node.kind == "GestureDetector" && inside && visible
    });
    let press = target.map(|(_, p)| GesturePress {
        id: p.node.id.clone(),
        on_long: handler_named(p.node, "onLongPress"),
        on_double: handler_named(p.node, "onDoubleTap"),
        at: Instant::now(),
    });
    GESTURE_DOWN.with(|g| *g.borrow_mut() = press);
}

/// Called on release. A press held past the long-press time fires `onLongPress`; a tap that follows
/// another tap on the same gesture within the double-tap time fires `onDoubleTap`. A press that
/// moved past the tap slop is no tap. `onTap` itself fires on press, as before.
pub fn release_gesture(travel: f32) -> Option<(String, BTreeMap<String, String>)> {
    let down = GESTURE_DOWN.with(|g| g.borrow_mut().take())?;
    if travel >= TAP_SLOP {
        return None;
    }
    let now = Instant::now();
    let since = |at: Instant| now.duration_since(at).as_secs_f32() * 1000.0;
    if since(down.at) >= LONG_PRESS_MS {
        LAST_TAP.with(|t| *t.borrow_mut() = None);
        return down.on_long.map(|h| (h, BTreeMap::new()));
    }
    let previous = LAST_TAP.with(|t| t.borrow_mut().take());
    let is_double = previous.is_some_and(|(id, at)| id == down.id && since(at) <= DOUBLE_TAP_MS);
    if is_double {
        return down.on_double.map(|h| (h, BTreeMap::new()));
    }
    LAST_TAP.with(|t| *t.borrow_mut() = Some((down.id, now)));
    None
}

#[cfg(test)]
mod gesture_tests {
    use super::*;

    fn tappable(handler: &str) -> UiNode {
        UiNode::new("Button").prop("width", PropValue::Int(100)).prop("height", PropValue::Int(100)).event("onTap", handler)
    }

    #[test]
    fn an_ignore_pointer_passes_no_taps_to_its_subtree() {
        let root = UiNode::new("Column").child(UiNode::new("IgnorePointer").child(tappable("under")));
        let placed = layout(&root, 200.0, 200.0);
        assert_eq!(hit_test(&placed, 50.0, 50.0), None);
    }

    #[test]
    fn an_absorb_pointer_stops_taps_from_reaching_what_is_beneath_it() {
        let beneath = || tappable("under");
        let open = UiNode::new("Stack").child(beneath());
        let placed = layout(&open, 200.0, 200.0);
        assert_eq!(hit_test(&placed, 50.0, 50.0), Some("under"));

        let absorbed = UiNode::new("Stack").child(beneath()).child(UiNode::new("AbsorbPointer").prop("width", PropValue::Int(100)).prop("height", PropValue::Int(100)));
        let placed = layout(&absorbed, 200.0, 200.0);
        assert_eq!(hit_test(&placed, 50.0, 50.0), None);
    }

    fn set_down(id: &str, age_ms: u64) {
        let press = GesturePress {
            id: id.to_string(),
            on_long: Some("long".into()),
            on_double: Some("double".into()),
            at: Instant::now() - Duration::from_millis(age_ms),
        };
        GESTURE_DOWN.with(|g| *g.borrow_mut() = Some(press));
    }

    #[test]
    fn a_press_held_past_the_long_press_time_fires_long_press() {
        set_down("g-long", 600);
        assert_eq!(release_gesture(0.0).map(|(h, _)| h), Some("long".to_string()));
    }

    #[test]
    fn two_quick_taps_on_the_same_gesture_fire_double_tap() {
        set_down("g-double", 0);
        assert!(release_gesture(0.0).is_none(), "first tap alone is not a double tap");
        set_down("g-double", 0);
        assert_eq!(release_gesture(0.0).map(|(h, _)| h), Some("double".to_string()));
    }

    #[test]
    fn a_drag_past_the_slop_is_no_tap() {
        set_down("g-drag", 0);
        assert!(release_gesture(TAP_SLOP + 5.0).is_none());
    }
}

// ---- Dismissible: a swipe that moves the widget with the pointer and dismisses it past a threshold.

/// The fraction of its width a swipe must cover to dismiss a `Dismissible`.
const DISMISS_FRACTION: f32 = 0.4;

#[derive(Clone, Copy, PartialEq)]
enum SwipeAllow {
    Both,
    Forward,
    Backward,
}

#[derive(Clone)]
struct Swipe {
    id: String,
    start_x: f32,
    width: f32,
    offset: f32,
    allow: SwipeAllow,
    on_dismiss: Option<String>,
    moved: bool,
}

thread_local! {
    static SWIPE: RefCell<Option<Swipe>> = const { RefCell::new(None) };
}

fn swipe_direction(node: &UiNode) -> SwipeAllow {
    match node.props.get("direction") {
        Some(PropValue::Str(s)) if s == "startToEnd" => SwipeAllow::Forward,
        Some(PropValue::Str(s)) if s == "endToStart" => SwipeAllow::Backward,
        _ => SwipeAllow::Both,
    }
}

/// Called on press: notes the `Dismissible` under the pointer, if any.
pub fn remember_dismissible(placed: &[Placed<'_>], x: f32, y: f32) {
    let blocked = pointer_blocked(placed);
    let chain = transform_chain(placed);
    let target = placed.iter().enumerate().rev().find(|(i, p)| {
        let (x, y) = local_point(&chain, *i, x, y);
        let f = p.frame;
        let inside = x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h;
        let visible = x >= p.clip.x0 && x < p.clip.x1 && y >= p.clip.y0 && y < p.clip.y1;
        !blocked[*i] && !p.thumb && p.node.kind == "Dismissible" && inside && visible
    });
    let swipe = target.map(|(_, p)| Swipe {
        id: p.node.id.clone(),
        start_x: x,
        width: p.frame.w,
        offset: 0.0,
        allow: swipe_direction(p.node),
        on_dismiss: handler_named(p.node, "onDismissed"),
        moved: false,
    });
    SWIPE.with(|s| *s.borrow_mut() = swipe);
}

/// Follows the pointer while a `Dismissible` is being dragged, within its allowed directions.
pub fn drag_dismissible(x: f32) {
    SWIPE.with(|s| {
        let mut swipe = s.borrow_mut();
        let Some(swipe) = swipe.as_mut() else { return };
        let raw = x - swipe.start_x;
        swipe.offset = match swipe.allow {
            SwipeAllow::Both => raw,
            SwipeAllow::Forward => raw.max(0.0),
            SwipeAllow::Backward => raw.min(0.0),
        };
        if raw.abs() >= TAP_SLOP {
            swipe.moved = true;
        }
    });
}

/// How far the `Dismissible` with this node's id is dragged right now.
fn dismiss_offset(node: &UiNode) -> f32 {
    SWIPE.with(|s| s.borrow().as_ref().filter(|sw| sw.id == node.id).map_or(0.0, |sw| sw.offset))
}

/// Called on release: ends the swipe (the widget springs back) and reports `onDismissed` with the
/// direction if the swipe covered the threshold. The app removes the item in its handler.
pub fn release_dismissible() -> Option<(String, BTreeMap<String, String>)> {
    let swipe = SWIPE.with(|s| s.borrow_mut().take())?;
    if !swipe.moved || swipe.width <= 0.0 || swipe.offset.abs() < DISMISS_FRACTION * swipe.width {
        return None;
    }
    let direction = if swipe.offset > 0.0 { "startToEnd" } else { "endToStart" };
    swipe.on_dismiss.map(|h| (h, BTreeMap::from([("value".to_string(), direction.to_string())])))
}

#[cfg(test)]
mod dismissible_tests {
    use super::*;

    fn set_swipe(id: &str, allow: SwipeAllow) {
        let swipe = Swipe { id: id.into(), start_x: 0.0, width: 100.0, offset: 0.0, allow, on_dismiss: Some("gone".into()), moved: false };
        SWIPE.with(|s| *s.borrow_mut() = Some(swipe));
    }

    #[test]
    fn a_swipe_past_the_threshold_dismisses_with_its_direction() {
        set_swipe("sw-1", SwipeAllow::Both);
        drag_dismissible(60.0);
        let (handler, payload) = release_dismissible().expect("dismissed");
        assert_eq!(handler, "gone");
        assert_eq!(payload["value"], "startToEnd");
    }

    #[test]
    fn a_short_swipe_springs_back_without_dismissing() {
        set_swipe("sw-2", SwipeAllow::Both);
        drag_dismissible(20.0);
        assert!(release_dismissible().is_none());
    }

    #[test]
    fn a_direction_limit_refuses_the_other_way() {
        set_swipe("sw-3", SwipeAllow::Forward);
        drag_dismissible(-80.0);
        assert!(release_dismissible().is_none());
    }

    #[test]
    fn a_dragged_dismissible_is_laid_out_at_its_offset() {
        set_swipe("sw-4", SwipeAllow::Both);
        drag_dismissible(30.0);
        let root = UiNode::new("Column").child(UiNode::new("Dismissible").with_id("sw-4").child(UiNode::new("Text").with_label("Item")));
        let placed = layout(&root, 200.0, 200.0);
        let item = placed.iter().find(|p| p.node.kind == "Dismissible").expect("laid out");
        assert_eq!(item.frame.x, 30.0);
        let _ = release_dismissible();
    }
}

// ---- Drag and drop. `Draggable` (and `LongPressDraggable`, which waits for a 500 ms hold) carries its
// `data` to the `DragTarget` it is released over. A target may list the data it takes in `accepts`
// (comma-separated; absent means it takes anything). Its `onAccept` receives an accepted drop, and its
// `onWillAccept` fires when a drag enters (`value` "true" or "false") and when it leaves ("false").

const LONG_DRAG_MS: f32 = 500.0;

#[derive(Clone)]
struct DragSource {
    id: String,
    data: String,
    label: String,
    long: bool,
    at: Instant,
    origin: (f32, f32),
    pos: (f32, f32),
    active: bool,
    hover: Option<String>,
    on_started: Option<String>,
    on_end: Option<String>,
}

#[derive(Clone)]
struct DropTarget {
    id: String,
    frame: Frame,
    clip: Clip,
    transforms: Vec<Transform>,
    accepts: Option<Vec<String>>,
    on_accept: Option<String>,
    on_will: Option<String>,
}

impl DropTarget {
    fn takes(&self, data: &str) -> bool {
        self.accepts.as_ref().is_none_or(|list| list.iter().any(|item| item == data))
    }
}

thread_local! {
    static DRAG: RefCell<Option<DragSource>> = const { RefCell::new(None) };
    static DROP_TARGETS: RefCell<Vec<DropTarget>> = const { RefCell::new(Vec::new()) };
}

fn elapsed_ms(at: Instant) -> f32 {
    Instant::now().duration_since(at).as_secs_f32() * 1000.0
}

fn payload_of(value: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("value".to_string(), value.to_string())])
}

/// The topmost drop target under `pos`, as recorded at the last paint.
fn target_under(pos: (f32, f32)) -> Option<DropTarget> {
    DROP_TARGETS.with(|t| {
        t.borrow().iter().rev().find(|t| {
            let (x, y) = to_local(&t.transforms, pos.0, pos.1);
            inside(t.frame, t.clip, x, y)
        }).cloned()
    })
}

/// Called on press: notes the draggable under the pointer, if any, with the data it carries.
pub fn remember_drag(placed: &[Placed<'_>], x: f32, y: f32) {
    let blocked = pointer_blocked(placed);
    let chain = transform_chain(placed);
    let target = placed.iter().enumerate().rev().find(|(i, p)| {
        let (x, y) = local_point(&chain, *i, x, y);
        let visible = x >= p.clip.x0 && x < p.clip.x1 && y >= p.clip.y0 && y < p.clip.y1;
        !blocked[*i] && !p.thumb && matches!(p.node.kind.as_str(), "Draggable" | "LongPressDraggable") && inside(p.frame, p.clip, x, y) && visible
    });
    let source = target.map(|(_, p)| {
        let data = p.node.props.get("data").map(crate::lumex_ir::prop_value_to_source).unwrap_or_else(|| label_of(p.node).to_string());
        let label = match p.node.props.get("feedback") {
            Some(PropValue::Str(text)) => text.clone(),
            _ => label_of(p.node).to_string(),
        };
        DragSource {
            id: p.node.id.clone(),
            data,
            label,
            long: p.node.kind == "LongPressDraggable",
            at: Instant::now(),
            origin: (x, y),
            pos: (x, y),
            active: false,
            hover: None,
            on_started: handler_named(p.node, "onDragStarted"),
            on_end: handler_named(p.node, "onDragEnd"),
        }
    });
    DRAG.with(|d| *d.borrow_mut() = source);
}

/// Called on each pointer move. A drag starts once the pointer has moved past the tap slop (and,
/// for a long-press draggable, after the hold); its `onDragStarted` fires then. While dragging,
/// entering or leaving a target fires that target's `onWillAccept`.
pub fn drag_move(pos: (f32, f32)) -> Vec<(String, BTreeMap<String, String>)> {
    let Some(mut src) = DRAG.with(|d| d.borrow().clone()) else { return Vec::new() };
    src.pos = pos;
    let mut events = Vec::new();
    let moved = (pos.0 - src.origin.0).abs() + (pos.1 - src.origin.1).abs() >= TAP_SLOP;
    let ready = !src.long || elapsed_ms(src.at) >= LONG_DRAG_MS;
    if !src.active && moved && ready {
        src.active = true;
        events.extend(src.on_started.clone().map(|h| (h, BTreeMap::new())));
    }
    if src.active {
        let now = target_under(pos);
        let now_id = now.as_ref().map(|t| t.id.clone());
        if now_id != src.hover {
            if let Some(left) = src.hover.as_ref().and_then(|id| DROP_TARGETS.with(|t| t.borrow().iter().find(|t| &t.id == id).cloned())) {
                if let Some(handler) = left.on_will {
                    events.push((handler, payload_of("false")));
                }
            }
            if let Some(entered) = &now {
                if let Some(handler) = &entered.on_will {
                    events.push((handler.clone(), payload_of(if entered.takes(&src.data) { "true" } else { "false" })));
                }
            }
            src.hover = now_id;
        }
    }
    DRAG.with(|d| *d.borrow_mut() = Some(src));
    events
}

/// Called on release: a drag released over a `DragTarget` (other than its source) that takes its data
/// delivers the data to that target's `onAccept`. The source's `onDragEnd` reports `accepted` or `rejected`.
pub fn release_drag(pos: (f32, f32)) -> Vec<(String, BTreeMap<String, String>)> {
    let Some(src) = DRAG.with(|d| d.borrow_mut().take()) else { return Vec::new() };
    if !src.active {
        return Vec::new();
    }
    let mut events = Vec::new();
    let accepted = match target_under(pos).filter(|t| t.id != src.id && t.takes(&src.data)) {
        Some(target) => match target.on_accept {
            Some(handler) => {
                events.push((handler, payload_of(&src.data)));
                true
            }
            None => false,
        },
        None => false,
    };
    if let Some(handler) = src.on_end {
        events.push((handler, payload_of(if accepted { "accepted" } else { "rejected" })));
    }
    events
}

/// Records the `DragTarget`s of the frame just painted, so a release can find them.
fn record_drop_targets(placed: &[Placed<'_>]) {
    let chain = transform_chain(placed);
    let targets = placed
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.thumb && p.node.kind == "DragTarget")
        .map(|(i, p)| DropTarget {
            id: p.node.id.clone(),
            frame: p.frame,
            clip: p.clip,
            transforms: transforms_at(&chain, i),
            accepts: text_list(p.node, "accepts"),
            on_accept: handler_named(p.node, "onAccept"),
            on_will: handler_named(p.node, "onWillAccept"),
        })
        .collect();
    DROP_TARGETS.with(|t| *t.borrow_mut() = targets);
}

/// The comma-separated text of a prop, or `None` when it is absent.
fn text_list(node: &UiNode, key: &str) -> Option<Vec<String>> {
    match node.props.get(key) {
        Some(PropValue::Str(s)) => Some(s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()),
        _ => None,
    }
}

/// Draws the dragged item following the pointer, and outlines the target it is over when it takes the data.
fn paint_drag_feedback(pixmap: &mut Pixmap) {
    let Some((pos, label_text, active, data)) = DRAG.with(|d| d.borrow().as_ref().map(|s| (s.pos, s.label.clone(), s.active, s.data.clone()))) else { return };
    if !active {
        return;
    }
    let (w, h) = (pixmap.width() as f32, pixmap.height() as f32);
    let window = Clip { x0: 0.0, y0: 0.0, x1: w, y1: h, rx: f32::INFINITY, ry: f32::INFINITY };
    let window_rect = ClipRect { x0: 0.0, y0: 0.0, x1: w, y1: h };
    if let Some(target) = target_under(pos).filter(|t| t.takes(&data)) {
        let f = target.frame;
        kit::stroke_rounded(pixmap, Bounds { x: f.x, y: f.y, w: f.w, h: f.h }, 8.0, 2.0, palette::PRIMARY, window_rect);
    }
    let Some(font) = font() else { return };
    let text_w = text_width(font, &label_text, 14.0);
    let ghost = Bounds { x: pos.0 + 8.0, y: pos.1 + 8.0, w: text_w + 24.0, h: 32.0 };
    kit::shadow(pixmap, ghost, 16.0, 6.0, window_rect);
    kit::fill_rounded(pixmap, ghost, 16.0, palette::SURFACE_HIGH, 235, window_rect);
    glyphs(pixmap, font, &label_text, ghost.x + 12.0, ghost.y + 21.0, 14.0, window, palette::ON_SURFACE);
}

#[cfg(test)]
mod drag_tests {
    use super::*;

    fn source(long: bool, age_ms: u64) -> DragSource {
        DragSource {
            id: "src-1".into(),
            data: "apple".into(),
            label: "Apple".into(),
            long,
            at: Instant::now() - Duration::from_millis(age_ms),
            origin: (0.0, 0.0),
            pos: (0.0, 0.0),
            active: false,
            hover: None,
            on_started: Some("started".into()),
            on_end: Some("ended".into()),
        }
    }

    fn target_at(x: f32, accepts: Option<Vec<String>>) -> DropTarget {
        let frame = Frame { x, y: 0.0, w: 100.0, h: 100.0, depth: 0 };
        DropTarget { id: format!("bin-{x}"), frame, clip: Clip::of(frame), transforms: Vec::new(), accepts, on_accept: Some("accept".into()), on_will: Some("will".into()) }
    }

    #[test]
    fn a_draggable_moved_past_the_slop_starts_and_drops_its_data_on_a_target() {
        DRAG.with(|d| *d.borrow_mut() = Some(source(false, 0)));
        DROP_TARGETS.with(|t| *t.borrow_mut() = vec![target_at(200.0, None)]);
        let started = drag_move((50.0, 5.0));
        assert_eq!(started.first().map(|(h, _)| h.as_str()), Some("started"));
        let events = release_drag((250.0, 50.0));
        assert_eq!(events[0].0, "accept");
        assert_eq!(events[0].1["value"], "apple");
        assert_eq!(events[1].1["value"], "accepted");
    }

    #[test]
    fn releasing_away_from_a_target_is_rejected_and_sends_no_data() {
        DRAG.with(|d| *d.borrow_mut() = Some(source(false, 0)));
        DROP_TARGETS.with(|t| *t.borrow_mut() = vec![target_at(200.0, None)]);
        drag_move((50.0, 5.0));
        let events = release_drag((10.0, 90.0));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].1["value"], "rejected");
    }

    #[test]
    fn a_target_that_does_not_accept_the_data_reports_it_and_rejects_the_drop() {
        DRAG.with(|d| *d.borrow_mut() = Some(source(false, 0)));
        DROP_TARGETS.with(|t| *t.borrow_mut() = vec![target_at(200.0, Some(vec!["banana".into()]))]);
        drag_move((50.0, 5.0));
        let entered = drag_move((250.0, 50.0));
        assert_eq!(entered.iter().find(|(h, _)| h == "will").map(|(_, p)| p["value"].clone()), Some("false".to_string()));
        let events = release_drag((250.0, 50.0));
        assert_eq!(events.last().map(|(_, p)| p["value"].clone()), Some("rejected".to_string()));
    }

    #[test]
    fn entering_and_leaving_an_accepting_target_reports_true_then_false() {
        DRAG.with(|d| *d.borrow_mut() = Some(source(false, 0)));
        DROP_TARGETS.with(|t| *t.borrow_mut() = vec![target_at(200.0, None)]);
        drag_move((50.0, 5.0));
        let enter = drag_move((250.0, 50.0));
        assert_eq!(enter.iter().find(|(h, _)| h == "will").map(|(_, p)| p["value"].clone()), Some("true".to_string()));
        let leave = drag_move((10.0, 90.0));
        assert_eq!(leave.iter().find(|(h, _)| h == "will").map(|(_, p)| p["value"].clone()), Some("false".to_string()));
        let _ = release_drag((10.0, 90.0));
    }

    #[test]
    fn a_long_press_draggable_waits_for_its_hold() {
        DRAG.with(|d| *d.borrow_mut() = Some(source(true, 0)));
        assert!(drag_move((50.0, 0.0)).is_empty());
        assert!(!DRAG.with(|d| d.borrow().as_ref().is_some_and(|s| s.active)));
        DRAG.with(|d| *d.borrow_mut() = Some(source(true, 600)));
        drag_move((50.0, 0.0));
        assert!(DRAG.with(|d| d.borrow().as_ref().is_some_and(|s| s.active)));
        let _ = release_drag((0.0, 0.0));
    }
}

// ---- Layout helpers: Positioned (inside a Stack), AspectRatio.

/// Where a `Positioned` child sits inside a Stack's content box: from `left`/`top`, or from
/// `right`/`bottom` when those are given instead. Unpositioned, it sits at the origin.
fn positioned_at(child: &UiNode, content: (f32, f32)) -> (f32, f32) {
    let (w, h) = measure(child, content.0);
    let left = number(child.props.get("left"));
    let right = number(child.props.get("right"));
    let top = number(child.props.get("top"));
    let bottom = number(child.props.get("bottom"));
    let x = match (left, right) {
        (Some(l), _) => l,
        (None, Some(r)) => content.0 - r - w,
        _ => 0.0,
    };
    let y = match (top, bottom) {
        (Some(t), _) => t,
        (None, Some(b)) => content.1 - b - h,
        _ => 0.0,
    };
    (x, y)
}

/// The height of an `AspectRatio`: its width divided by `ratio` (width over height; default 1).
fn aspect_height(node: &UiNode, width: f32) -> f32 {
    let ratio = number(node.props.get("ratio")).filter(|r| *r > 0.0).unwrap_or(1.0);
    width / ratio
}

#[cfg(test)]
mod layout_helper_tests {
    use super::*;

    #[test]
    fn positioned_children_sit_at_their_offsets_in_a_stack() {
        let root = UiNode::new("Stack").child(
            UiNode::new("Positioned")
                .prop("left", PropValue::Int(10))
                .prop("top", PropValue::Int(5))
                .child(UiNode::new("Button").with_label("Go")),
        );
        let placed = layout(&root, 200.0, 200.0);
        let child = placed.iter().find(|p| p.node.kind == "Button").expect("laid out");
        assert_eq!((child.frame.x, child.frame.y), (10.0, 5.0));
    }

    #[test]
    fn aspect_ratio_takes_its_height_from_its_width() {
        let root = UiNode::new("AspectRatio").prop("ratio", PropValue::Int(2));
        let placed = layout(&root, 300.0, 300.0);
        assert_eq!(placed[0].frame.h, 150.0);
    }

    #[test]
    fn visibility_and_offstage_remove_their_subtree_when_hidden() {
        let mut root = UiNode::new("Column")
            .child(UiNode::new("Visibility").prop("visible", PropValue::Bool(false)).child(UiNode::new("Text").with_label("gone")))
            .child(UiNode::new("Offstage").prop("offstage", PropValue::Bool(true)).child(UiNode::new("Text").with_label("off")))
            .child(UiNode::new("Visibility").child(UiNode::new("Text").with_label("shown")));
        prune_hidden(&mut root);
        assert_eq!(root.children.len(), 1);
        assert_eq!(root.children[0].kind, "Visibility");
    }
}

#[cfg(test)]
mod flex_tests {
    use super::*;

    #[test]
    fn expanded_children_share_the_row_in_proportion_to_their_flex() {
        let root = UiNode::new("Row")
            .child(UiNode::new("Expanded").child(UiNode::new("Text").with_label("a")))
            .child(UiNode::new("Expanded").prop("flex", PropValue::Int(2)).child(UiNode::new("Text").with_label("b")));
        let placed = layout(&root, 300.0, 100.0);
        let widths: Vec<f32> = placed.iter().filter(|p| p.node.kind == "Expanded").map(|p| p.frame.w).collect();
        assert_eq!(widths.len(), 2);
        // The row keeps its default gap between the two children; the rest is shared 1 : 2.
        let gap = style_of(&root).gap;
        assert!((widths[0] * 2.0 - widths[1]).abs() < 0.5, "flex 2 takes twice flex 1: {widths:?}");
        assert!((widths[0] + widths[1] + gap - 300.0).abs() < 0.5, "the row is filled: {widths:?}");
    }

    #[test]
    fn a_loose_flexible_keeps_its_natural_width() {
        let root = UiNode::new("Row")
            .child(UiNode::new("Flexible").child(UiNode::new("Text").with_label("hi")))
            .child(UiNode::new("Expanded").child(UiNode::new("Text").with_label("rest")));
        let placed = layout(&root, 300.0, 100.0);
        let flexible = placed.iter().find(|p| p.node.kind == "Flexible").expect("laid out");
        assert!(flexible.frame.w < 100.0, "loose flexible is not stretched, got {}", flexible.frame.w);
    }
}

/// A size taken as a fraction of the space offered, for a `FractionallySizedBox` (`widthFactor` or
/// `heightFactor`). Other nodes, and factors that are not set, take their usual size.
fn fractional(node: &UiNode, prop: &str, available: f32) -> Option<f32> {
    if node.kind != "FractionallySizedBox" {
        return None;
    }
    number(node.props.get(prop)).filter(|f| *f >= 0.0).map(|f| available * f)
}

#[cfg(test)]
mod indexed_and_fractional_tests {
    use super::*;

    #[test]
    fn indexed_stack_shows_only_the_child_at_its_index() {
        let root = UiNode::new("IndexedStack")
            .prop("index", PropValue::Int(1))
            .child(UiNode::new("Text").with_label("first"))
            .child(UiNode::new("Text").with_label("second"));
        let placed = layout(&root, 200.0, 100.0);
        let shown: Vec<&str> = placed.iter().filter(|p| p.node.kind == "Text").map(|p| p.node.label.as_str()).collect();
        assert_eq!(shown, vec!["second"]);
    }

    #[test]
    fn fractionally_sized_box_takes_its_width_factor_of_the_space() {
        let root = UiNode::new("Column").child(UiNode::new("FractionallySizedBox").prop("widthFactor", PropValue::Float(0.5)).child(UiNode::new("Text").with_label("x")));
        let placed = layout(&root, 200.0, 200.0);
        let boxed = placed.iter().find(|p| p.node.kind == "FractionallySizedBox").expect("laid out");
        assert_eq!(boxed.frame.w, 100.0);
    }
}

// ---- Transforms. A `Transform` (rotate in degrees, scale about its centre) and a `FittedBox` (scale its
// child to fit the box) paint their subtree into a layer, then blend that layer through the matrix.
// Hit testing is not transformed yet: taps land where the widget was laid out, not where it is drawn.

/// The matrix a transform node applies to its subtree, or `None` when the node is not a transform.
fn transform_for(placed: &[Placed<'_>], idx: usize) -> Option<Transform> {
    let node = &placed[idx];
    let f = node.frame;
    match node.node.kind.as_str() {
        "Transform" => Some(transform_matrix(node.node, f)),
        "RotatedBox" => {
            let turns = quarter_turns(node.node);
            if turns == 0 {
                return None;
            }
            let (cx, cy) = (f.x + f.w / 2.0, f.y + f.h / 2.0);
            Some(Transform::from_translate(cx, cy).pre_concat(Transform::from_rotate(90.0 * turns as f32)).pre_concat(Transform::from_translate(-cx, -cy)))
        }
        "FittedBox" => {
            let child = placed.get(idx + 1).filter(|c| !c.thumb && c.frame.depth == f.depth + 1)?;
            let (cw, ch) = (child.frame.w, child.frame.h);
            if cw <= 0.0 || ch <= 0.0 || f.w <= 0.0 || f.h <= 0.0 {
                return None;
            }
            // BoxFit.contain: the largest scale that keeps the whole child inside the box, centred.
            let scale = (f.w / cw).min(f.h / ch);
            let (c0x, c0y) = (child.frame.x, child.frame.y);
            let dest_x = f.x + (f.w - cw * scale) / 2.0;
            let dest_y = f.y + (f.h - ch * scale) / 2.0;
            Some(
                Transform::from_translate(dest_x - c0x, dest_y - c0y)
                    .pre_concat(Transform::from_translate(c0x, c0y))
                    .pre_concat(Transform::from_scale(scale, scale))
                    .pre_concat(Transform::from_translate(-c0x, -c0y)),
            )
        }
        _ => None,
    }
}

/// A `Transform` node's matrix for its frame, as Flutter composes one: about the origin its
/// `alignment` names (centre by default), translate, then rotate, then scale.
/// - rotation: `rotate` (degrees), `angle` (radians, `Transform.rotate`) and `turns`
///   (`RotationTransition`) add up;
/// - scale: `scale`, or `scaleX`/`scaleY`; `flipX`/`flipY` mirror;
/// - translation: `translateX`/`translateY` in px, `translateFractionX`/`translateFractionY` as
///   fractions of the box (`SlideTransition`, `FractionalTranslation`).
fn transform_matrix(node: &UiNode, f: Frame) -> Transform {
    let get = |key: &str| length(node.props.get(key));
    let degrees = get("rotate").unwrap_or(0.0) + get("angle").unwrap_or(0.0).to_degrees() + get("turns").unwrap_or(0.0) * 360.0;
    let scale = get("scale").unwrap_or(1.0);
    let flip = |key: &str| if flag(node, key, false) { -1.0 } else { 1.0 };
    let sx = get("scaleX").unwrap_or(scale) * flip("flipX");
    let sy = get("scaleY").unwrap_or(scale) * flip("flipY");
    let tx = get("translateX").unwrap_or(0.0) + get("translateFractionX").unwrap_or(0.0) * f.w;
    let ty = get("translateY").unwrap_or(0.0) + get("translateFractionY").unwrap_or(0.0) * f.h;
    let (ax, ay) = alignment_of(node);
    let (ox, oy) = (f.x + ax * f.w, f.y + ay * f.h);
    Transform::from_translate(ox + tx, oy + ty)
        .pre_concat(Transform::from_rotate(degrees))
        .pre_concat(Transform::from_scale(sx, sy))
        .pre_concat(Transform::from_translate(-ox, -oy))
}

/// Paints a subtree into a transparent layer and blends the layer through `matrix`.
fn paint_transformed(pixmap: &mut Pixmap, placed: &[Placed<'_>], state: &PaintState, matrix: Transform) {
    let Some(mut layer) = Pixmap::new(pixmap.width(), pixmap.height()) else { return };
    paint_items(&mut layer, placed, state);
    let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() };
    pixmap.draw_pixmap(0, 0, layer.as_ref(), &paint, matrix, None);
}

#[cfg(test)]
mod transform_tests {
    use super::*;

    #[test]
    fn a_rotation_keeps_its_centre_fixed() {
        let root = UiNode::new("Transform").prop("rotate", PropValue::Int(90)).with_id("tf-1").child(UiNode::new("Text").with_label("x"));
        let placed = layout(&root, 100.0, 100.0);
        let m = transform_for(&placed, 0).expect("transform");
        let f = placed[0].frame;
        let (cx, cy) = (f.x + f.w / 2.0, f.y + f.h / 2.0);
        // Map the centre through the matrix: it stays put.
        let mx = m.sx * cx + m.kx * cy + m.tx;
        let my = m.ky * cx + m.sy * cy + m.ty;
        assert!((mx - cx).abs() < 0.01 && (my - cy).abs() < 0.01, "centre moved to {mx},{my}");
        assert!(m.sx.abs() < 0.01, "a 90 degree turn has no x scale");
    }

    #[test]
    fn fitted_box_scales_a_wide_child_down_to_fit() {
        let root = UiNode::new("FittedBox")
            .prop("width", PropValue::Int(100))
            .prop("height", PropValue::Int(100))
            .child(UiNode::new("Button").prop("width", PropValue::Int(200)).prop("height", PropValue::Int(50)).with_label("wide"));
        let placed = layout(&root, 300.0, 300.0);
        let m = transform_for(&placed, 0).expect("fitted");
        assert!((m.sx - 0.5).abs() < 0.001, "200 wide into 100 scales by one half, got {}", m.sx);
    }
}

/// The transforms in `placed` as (first index, end index, matrix), outermost first. A transform's
/// matrix maps its subtree's layout space to the screen.
fn transform_chain(placed: &[Placed<'_>]) -> Vec<(usize, usize, Transform)> {
    placed
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.thumb && matches!(p.node.kind.as_str(), "Transform" | "FittedBox" | "RotatedBox"))
        .filter_map(|(i, _)| transform_for(placed, i).map(|m| (i + 1, subtree_end(placed, i), m)))
        .collect()
}

/// The matrices that draw `placed[idx]`, outermost first.
fn transforms_at(chain: &[(usize, usize, Transform)], idx: usize) -> Vec<Transform> {
    chain.iter().filter(|(start, end, _)| idx >= *start && idx < *end).map(|(_, _, m)| *m).collect()
}

/// A screen point taken into layout space by undoing each matrix, outermost first.
fn to_local(matrices: &[Transform], x: f32, y: f32) -> (f32, f32) {
    matrices.iter().fold((x, y), |(x, y), matrix| match matrix.invert() {
        Some(inv) => (inv.sx * x + inv.kx * y + inv.tx, inv.ky * x + inv.sy * y + inv.ty),
        None => (x, y),
    })
}

/// A screen point taken into the layout space of `placed[idx]`.
fn local_point(chain: &[(usize, usize, Transform)], idx: usize, x: f32, y: f32) -> (f32, f32) {
    to_local(&transforms_at(chain, idx), x, y)
}

#[cfg(test)]
mod transform_hit_tests {
    use super::*;

    #[test]
    fn a_button_inside_a_fitted_box_is_hit_where_it_is_drawn() {
        let root = UiNode::new("FittedBox")
            .prop("width", PropValue::Int(100))
            .prop("height", PropValue::Int(100))
            .child(UiNode::new("Button").prop("width", PropValue::Int(200)).prop("height", PropValue::Int(50)).with_label("wide").event("onTap", "tap"));
        let placed = layout(&root, 300.0, 300.0);
        // Drawn at x 0..100 and y 37.5..62.5 after the half scale; the layout box is 200 wide.
        assert_eq!(hit_test(&placed, 50.0, 50.0), Some("tap"));
        assert_eq!(hit_test(&placed, 150.0, 50.0), None, "the layout area beyond the drawn button is empty");
    }
}

#[cfg(test)]
mod transformed_gesture_tests {
    use super::*;

    #[test]
    fn a_gesture_inside_a_fitted_box_is_recognised_where_it_is_drawn() {
        let root = UiNode::new("FittedBox")
            .prop("width", PropValue::Int(100))
            .prop("height", PropValue::Int(100))
            .child(UiNode::new("GestureDetector").prop("width", PropValue::Int(200)).prop("height", PropValue::Int(50)).with_id("gd-fit").event("onLongPress", "hold"));
        let placed = layout(&root, 300.0, 300.0);
        remember_gesture(&placed, 50.0, 50.0);
        let id = GESTURE_DOWN.with(|g| g.borrow().as_ref().map(|s| s.id.clone()));
        assert_eq!(id.as_deref(), Some("gd-fit"));
        GESTURE_DOWN.with(|g| *g.borrow_mut() = None);
        remember_gesture(&placed, 150.0, 50.0);
        assert!(GESTURE_DOWN.with(|g| g.borrow().is_none()), "beyond the drawn gesture area nothing is pressed");
    }
}

/// Quarter turns clockwise for a `RotatedBox`, reduced to 0..=3.
fn quarter_turns(node: &UiNode) -> i64 {
    (number(node.props.get("quarterTurns")).unwrap_or(0.0) as i64).rem_euclid(4)
}

#[cfg(test)]
mod rotated_box_tests {
    use super::*;

    #[test]
    fn a_quarter_turn_swaps_the_box_dimensions_and_turns_the_child() {
        let root = UiNode::new("RotatedBox")
            .prop("quarterTurns", PropValue::Int(1))
            .with_id("rb-1")
            .child(UiNode::new("Button").prop("width", PropValue::Int(120)).prop("height", PropValue::Int(40)).with_label("wide"));
        let placed = layout(&root, 300.0, 300.0);
        assert_eq!(measure(&root, 300.0), (40.0, 120.0), "a parent sees the turned size");
        let m = transform_for(&placed, 0).expect("turned");
        assert!(m.sx.abs() < 0.01, "a quarter turn has no x scale, got {}", m.sx);
    }

    #[test]
    fn no_turns_is_not_a_transform() {
        let root = UiNode::new("RotatedBox").child(UiNode::new("Button").with_label("x"));
        let placed = layout(&root, 300.0, 300.0);
        assert!(transform_for(&placed, 0).is_none());
    }
}

// ---- GridView: cells in rows of `crossAxisCount`, each `childAspectRatio` wide to tall, spaced by `gap`.

struct GridMetrics {
    cols: usize,
    rows: usize,
    cell_w: f32,
    cell_h: f32,
    /// Space between columns.
    cross: f32,
    /// Space between rows.
    main: f32,
}

fn grid_metrics(node: &UiNode, width: f32) -> GridMetrics {
    let aspect = number(node.props.get("childAspectRatio")).filter(|a| *a > 0.0).unwrap_or(1.0);
    let gap = style_of(node).gap;
    // `crossAxisSpacing` and `mainAxisSpacing` override the shared `gap` for columns and rows.
    let cross = number(node.props.get("crossAxisSpacing")).unwrap_or(gap).max(0.0);
    let main = number(node.props.get("mainAxisSpacing")).unwrap_or(gap).max(0.0);
    // `maxCrossAxisExtent` (GridView.extent) fits as many columns as keep each at most that wide.
    let cols = match number(node.props.get("maxCrossAxisExtent")).filter(|e| *e > 0.0) {
        Some(extent) => ((width + cross) / (extent + cross)).ceil().max(1.0) as usize,
        None => number(node.props.get("crossAxisCount")).unwrap_or(2.0).max(1.0) as usize,
    };
    let usable = (width - cross * (cols - 1) as f32).max(0.0);
    let cell_w = usable / cols as f32;
    let rows = node.children.len().div_ceil(cols);
    // `mainAxisExtent` fixes each row's height instead of deriving it from the aspect ratio.
    let cell_h = number(node.props.get("mainAxisExtent")).filter(|e| *e > 0.0).unwrap_or(cell_w / aspect);
    GridMetrics { cols, rows, cell_w, cell_h, cross, main }
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    fn grid(count: usize) -> UiNode {
        let mut node = UiNode::new("GridView").prop("crossAxisCount", PropValue::Int(3)).prop("gap", PropValue::Int(0));
        for i in 0..count {
            node = node.child(UiNode::new("Button").with_label(format!("c{i}")));
        }
        node
    }

    #[test]
    fn cells_wrap_into_rows_of_the_cross_axis_count() {
        let root = grid(5);
        let placed = layout(&root, 300.0, 300.0);
        let cells: Vec<(f32, f32)> = placed.iter().filter(|p| p.node.kind == "Button").map(|p| (p.frame.x, p.frame.y)).collect();
        assert_eq!(cells.len(), 5);
        assert_eq!(cells[0].1, cells[2].1, "the first three share a row");
        assert!(cells[3].1 > cells[0].1, "the fourth starts the next row");
        assert_eq!(cells[3].0, cells[0].0, "and sits under the first");
    }

    #[test]
    fn grid_height_follows_its_rows_so_it_can_scroll() {
        let root = grid(7);
        let (_, h) = measure(&root, 300.0);
        let metrics = grid_metrics(&root, 300.0);
        assert_eq!(metrics.rows, 3);
        assert!((h - 3.0 * metrics.cell_h).abs() < 0.01);
        assert!(overflows_y(&root));
    }
}

#[cfg(test)]
mod vertical_divider_tests {
    use super::*;

    fn divider(vertical: bool) -> UiNode {
        let node = UiNode::new("Divider");
        if vertical { node.prop("variant", PropValue::Str("vertical".into())) } else { node }
    }

    #[test]
    fn vertical_divider_takes_its_row_height_and_is_one_pixel_wide() {
        let root = UiNode::new("Row").prop("padding", PropValue::Int(0)).child(UiNode::new("Text").with_label("a")).child(divider(true)).child(UiNode::new("Text").with_label("b"));
        let placed = layout(&root, 300.0, 100.0);
        let row = placed.iter().find(|p| p.node.kind == "Row").expect("row");
        let d = placed.iter().find(|p| p.node.kind == "Divider").expect("divider");
        assert_eq!(d.frame.w, DIVIDER_THICKNESS);
        assert_eq!(d.frame.h, row.frame.h);
        assert!(d.frame.h > 50.0);
    }

    #[test]
    fn vertical_divider_is_empty_in_a_column() {
        let root = UiNode::new("Column").prop("padding", PropValue::Int(0)).child(divider(true));
        let placed = layout(&root, 300.0, 300.0);
        let d = placed.iter().find(|p| p.node.kind == "Divider").expect("divider");
        assert_eq!(d.frame.h, 0.0);
    }

    #[test]
    fn horizontal_divider_spans_the_column_width() {
        let root = UiNode::new("Column").prop("padding", PropValue::Int(0)).child(divider(false));
        let placed = layout(&root, 300.0, 300.0);
        let d = placed.iter().find(|p| p.node.kind == "Divider").expect("divider");
        assert_eq!(d.frame.h, DIVIDER_THICKNESS);
        assert_eq!(d.frame.w, 300.0);
    }
}

#[cfg(test)]
mod grid_spacing_tests {
    use super::*;

    #[test]
    fn main_and_cross_spacing_apply_to_rows_and_columns_separately() {
        let root = UiNode::new("GridView")
            .prop("crossAxisCount", PropValue::Int(2))
            .prop("crossAxisSpacing", PropValue::Int(10))
            .prop("mainAxisSpacing", PropValue::Int(30))
            .prop("padding", PropValue::Int(0))
            .child(UiNode::new("Text").with_label("a"))
            .child(UiNode::new("Text").with_label("b"))
            .child(UiNode::new("Text").with_label("c"))
            .child(UiNode::new("Text").with_label("d"));
        let placed = layout(&root, 210.0, 900.0);
        let cells: Vec<&Placed> = placed.iter().filter(|p| p.node.kind == "Text").collect();
        let metrics = grid_metrics(&root, 210.0);
        assert_eq!(metrics.cell_w, 100.0);
        assert_eq!(cells[1].frame.x - cells[0].frame.x, 110.0, "column step includes crossAxisSpacing");
        assert_eq!(cells[2].frame.y - cells[0].frame.y, metrics.cell_h + 30.0, "row step includes mainAxisSpacing");
    }
}


#[cfg(test)]
mod safe_area_tests {
    use super::*;

    fn view(insets: impl Into<Insets>) -> View {
        View { width: 300.0, height: 400.0, insets: insets.into(), scroll: (0.0, 0.0), scale: 1.0 }
    }

    fn sides(left: f32, right: f32) -> Insets {
        Insets { left, right, ..Insets::NONE }
    }

    #[test]
    fn safe_area_pads_its_child_by_the_side_insets() {
        let root = UiNode::new("SafeArea").prop("padding", PropValue::Int(0)).child(UiNode::new("Container").prop("padding", PropValue::Int(0)));
        let placed = layout_view(&root, &view(sides(30.0, 20.0))).placed;
        let child = placed.iter().find(|p| p.node.kind == "Container").expect("child");
        assert_eq!(child.frame.x, 30.0);
        assert_eq!(child.frame.w, 300.0 - 30.0 - 20.0);
    }

    #[test]
    fn safe_area_sides_can_be_turned_off_and_have_a_minimum() {
        let root = UiNode::new("SafeArea")
            .prop("padding", PropValue::Int(0))
            .prop("left", PropValue::Bool(false))
            .prop("minimum", PropValue::Int(8))
            .child(UiNode::new("Container").prop("padding", PropValue::Int(0)));
        let placed = layout_view(&root, &view(sides(30.0, 20.0))).placed;
        let child = placed.iter().find(|p| p.node.kind == "Container").expect("child");
        assert_eq!(child.frame.x, 8.0, "left inset off, so only the minimum");
        assert_eq!(child.frame.y, 8.0, "no top inset, so the minimum");
        assert_eq!(child.frame.w, 300.0 - 8.0 - 20.0);
    }

    #[test]
    fn safe_area_at_the_top_pads_its_child_by_the_top_inset() {
        let root = UiNode::new("SafeArea").prop("padding", PropValue::Int(0)).child(UiNode::new("Text").with_label("hi"));
        let placed = layout_view(&root, &view((24.0, 0.0))).placed;
        let text = placed.iter().find(|p| p.node.kind == "Text").expect("text");
        assert_eq!(text.frame.y, 24.0);
    }

    #[test]
    fn nested_safe_area_below_the_inset_pads_nothing() {
        let inner = UiNode::new("SafeArea").prop("padding", PropValue::Int(0)).child(UiNode::new("Text").with_label("hi"));
        let root = UiNode::new("Column").prop("padding", PropValue::Int(0)).child(UiNode::new("Text").with_label("above")).child(inner);
        let placed = layout_view(&root, &view((24.0, 0.0))).placed;
        let text = placed.iter().filter(|p| p.node.kind == "Text").nth(1).expect("inner text");
        assert!(text.frame.y >= 24.0);
        let safe = placed.iter().find(|p| p.node.kind == "SafeArea").expect("safe area");
        assert_eq!(text.frame.y, safe.frame.y, "no extra top inset inside the first SafeArea");
    }

    #[test]
    fn app_bar_at_the_top_is_taller_by_the_inset_and_pushes_the_body_down() {
        let root = UiNode::new("Scaffold")
            .child(UiNode::new("AppBar").with_label("Home").prop("slot", PropValue::Str("appBar".into())))
            .child(UiNode::new("Column").prop("slot", PropValue::Str("body".into())));
        let placed = layout_view(&root, &view((24.0, 0.0))).placed;
        let bar = placed.iter().find(|p| p.node.kind == "AppBar").expect("app bar");
        assert_eq!(bar.frame.y, 0.0);
        let (_, base) = measure(&UiNode::new("AppBar"), 300.0);
        assert_eq!(bar.frame.h, base + 24.0);
    }
}

#[cfg(test)]
mod default_text_style_tests {
    use super::*;

    #[test]
    fn default_text_style_gives_descendant_text_its_props() {
        let mut root = UiNode::new("DefaultTextStyle").prop("size", PropValue::Int(22)).child(UiNode::new("Text").with_label("t"));
        apply_themes(&mut root, &[]);
        assert_eq!(root.children[0].props.get("size"), Some(&PropValue::Int(22)));
    }
}

#[cfg(test)]
mod tween_and_hero_tests {
    use super::*;

    fn tween(end: i64, ms: i64) -> UiNode {
        UiNode::new("TweenAnimationBuilder")
            .with_id("tween-test")
            .prop("begin", PropValue::Int(0))
            .prop("end", PropValue::Int(end))
            .prop("duration", PropValue::Int(ms))
            .prop("key", PropValue::Str("fade.amount".into()))
    }

    #[test]
    fn tween_writes_its_value_under_its_key_and_starts_at_begin() {
        let mut store = BTreeMap::new();
        drive_tweens(&tween(10, 1000), &mut store);
        let value: f32 = store["AppStore.fade.amount"].parse().expect("number");
        assert!(value < 1.0, "starts near begin, got {value}");
    }

    #[test]
    fn tween_settles_on_its_end_value() {
        let mut store = BTreeMap::new();
        drive_tweens(&tween(10, 1), &mut store);
        std::thread::sleep(Duration::from_millis(20));
        drive_tweens(&tween(10, 1), &mut store);
        let value: f32 = store["AppStore.fade.amount"].parse().expect("number");
        assert!((value - 10.0).abs() < 0.01, "settled at end, got {value}");
    }

    fn hero(id: &str, tag: &str) -> UiNode {
        UiNode::new("Hero").with_id(id).prop("tag", PropValue::Str(tag.into()))
    }

    #[test]
    fn hero_flies_and_resizes_from_the_replaced_hero_then_lands() {
        let (list, detail) = (hero("list-photo", "photo-a"), hero("detail-photo", "photo-a"));
        next_layout_pass();
        assert_eq!(hero_flight(&list, (0.0, 0.0, 10.0, 10.0)), None, "first sight does not fly");
        next_layout_pass();
        let start = hero_flight(&detail, (100.0, 50.0, 200.0, 100.0)).expect("flies");
        assert!(start.0 < 10.0 && start.2 < 30.0, "starts near the old rect: {start:?}");
        std::thread::sleep(Duration::from_millis(150));
        next_layout_pass();
        let mid = hero_flight(&detail, (100.0, 50.0, 200.0, 100.0)).expect("still flying");
        assert!(mid.2 > start.2 && mid.2 < 200.0, "size grows on the way: {mid:?}");
        std::thread::sleep(Duration::from_millis(200));
        next_layout_pass();
        assert_eq!(hero_flight(&detail, (100.0, 50.0, 200.0, 100.0)), None, "landed");
    }

    #[test]
    fn the_same_hero_moving_does_not_fly() {
        let h = hero("scrolled", "photo-b");
        next_layout_pass();
        hero_flight(&h, (0.0, 0.0, 10.0, 10.0));
        next_layout_pass();
        assert_eq!(hero_flight(&h, (0.0, -300.0, 10.0, 10.0)), None, "scrolling is not a flight");
    }

    #[test]
    fn two_heroes_with_one_tag_in_a_pass_do_not_fly() {
        next_layout_pass();
        hero_flight(&hero("first", "photo-c"), (0.0, 0.0, 10.0, 10.0));
        assert_eq!(hero_flight(&hero("second", "photo-c"), (90.0, 0.0, 10.0, 10.0)), None);
        next_layout_pass();
        assert_eq!(hero_flight(&hero("first", "photo-c"), (0.0, 0.0, 10.0, 10.0)), None, "the first keeps the tag");
    }
}

#[cfg(test)]
mod flutter_text_and_flex_tests {
    use super::*;

    fn text(label: &str) -> UiNode {
        UiNode::new("Text").with_label(label)
    }

    fn row(children: Vec<UiNode>) -> UiNode {
        children.into_iter().fold(UiNode::new("Row").prop("padding", PropValue::Int(0)).prop("gap", PropValue::Int(0)), |r, c| r.child(c))
    }

    fn frame_of<'a>(placed: &'a [Placed<'_>], label: &str) -> Frame {
        placed.iter().find(|p| p.node.label == label).expect(label).frame
    }

    #[test]
    fn text_is_as_wide_as_its_glyphs_plus_its_own_padding() {
        let plain = text("Hello");
        let style = style_of(&plain);
        let glyphs = advance(face_for(&style), "Hello", style.font_size);
        assert!((measure(&plain, 1000.0).0 - glyphs).abs() < 0.01, "no hidden padding");
        let padded = text("Hello").prop("padding", PropValue::Str("0 6px".into()));
        assert!((measure(&padded, 1000.0).0 - (glyphs + 12.0)).abs() < 0.01);
    }

    #[test]
    fn a_spacer_takes_only_what_the_other_children_leave() {
        let root = row(vec![text("main.lumex"), UiNode::new("Spacer"), text("LUMEX")]);
        let placed = layout(&root, 240.0, 40.0);
        let name = frame_of(&placed, "main.lumex");
        assert!((name.w - measure(&text("main.lumex"), 240.0).0).abs() < 0.01, "full natural width");
        let badge = frame_of(&placed, "LUMEX");
        assert!((badge.x + badge.w - 240.0).abs() < 0.01, "pushed to the far end");
    }

    #[test]
    fn long_text_wraps_by_default_and_respects_soft_wrap_and_max_lines() {
        let long = "one two three four five six seven eight nine ten eleven twelve";
        let one_line = measure(&text("x").prop("softWrap", PropValue::Bool(false)), 100.0).1;
        let line_h = line_box(&text("x"), &style_of(&text("x"))).1;
        let wrapped = measure(&text(long), 100.0);
        assert!(wrapped.0 <= 100.0 && wrapped.1 > one_line * 2.0, "wraps at the width it is given: {wrapped:?}");
        let single = measure(&text(long).prop("softWrap", PropValue::Bool(false)), 100.0);
        assert!(single.0 > 100.0 && (single.1 - one_line).abs() < 0.01, "one line when softWrap is false");
        let capped = measure(&text(long).prop("maxLines", PropValue::Int(2)), 100.0).1;
        assert!((capped - (one_line + line_h)).abs() < 0.01, "two lines at most");
    }

    #[test]
    fn a_wrapped_text_draws_every_line_its_box_holds() {
        let long = "one two three four five six seven eight nine ten eleven twelve";
        let root = UiNode::new("Column").prop("padding", PropValue::Int(0)).prop("width", PropValue::Int(120)).child(text(long));
        let placed = layout(&root, 400.0, 400.0);
        let mut pixmap = Pixmap::new(400, 400).expect("pixmap");
        paint(&mut pixmap, &placed, &PaintState::default());
        let t = frame_of(&placed, long);
        let lines = text_lines(&text(long), &style_of(&text(long)), t.w).len();
        assert!(lines >= 3);
        // The last line's band has ink in it.
        let size = style_of(&text(long)).font_size;
        let base = text_baseline(t.y, &text(long)) + line_box(&text(long), &style_of(&text(long))).1 * (lines - 1) as f32;
        let inked = (t.x as u32..(t.x + t.w) as u32).any(|x| (base as u32 - size as u32..base as u32).any(|y| pixmap.pixel(x, y).is_some_and(|px| px.alpha() > 0)));
        assert!(inked, "last of {lines} lines is drawn");
    }

    #[test]
    fn text_height_comes_from_the_fonts_line_metrics() {
        let t = text("Hello").prop("fontSize", PropValue::Int(20));
        let style = style_of(&t);
        let expected = match face_for(&style).and_then(|f| f.horizontal_line_metrics(20.0)) {
            Some(m) => m.new_line_size,
            None => 20.0 * 1.17,
        };
        assert!((measure(&t, 500.0).1 - expected).abs() < 0.01, "one line is the font's line height");
        let tall = text("Hello").prop("fontSize", PropValue::Int(20)).prop("lineHeight", PropValue::Float(1.5));
        assert!((measure(&tall, 500.0).1 - 30.0).abs() < 0.01, "lineHeight 1.5 at 20px is 30px");
        let (ascent, line) = line_box(&tall, &style_of(&tall));
        assert!(ascent > 0.0 && ascent < line, "baseline inside the line");
    }

    #[test]
    fn explicit_newlines_always_break() {
        let h1 = measure(&text("a").prop("softWrap", PropValue::Bool(false)), 500.0).1;
        let h2 = measure(&text("a
b").prop("softWrap", PropValue::Bool(false)), 500.0).1;
        assert!(h2 > h1);
    }

    #[test]
    fn a_row_is_as_tall_as_its_expanded_text_wrapped_at_its_share() {
        let long = "one two three four five six seven eight nine ten eleven twelve thirteen";
        let root = row(vec![
            UiNode::new("Container").prop("width", PropValue::Int(150)).prop("padding", PropValue::Int(0)),
            UiNode::new("Expanded").child(text(long)),
        ]);
        let (_, row_h) = measure(&root, 300.0);
        let (_, text_h) = measure(&text(long), 150.0);
        assert!((row_h - text_h).abs() < 0.01, "row {row_h} vs text wrapped at 150: {text_h}");
    }
}

#[cfg(test)]
mod flex_alignment_tests {
    use super::*;

    fn text(label: &str) -> UiNode {
        UiNode::new("Text").with_label(label)
    }

    fn flex(kind: &str) -> UiNode {
        UiNode::new(kind).prop("padding", PropValue::Int(0)).prop("gap", PropValue::Int(0))
    }

    fn frame_of(placed: &[Placed<'_>], label: &str) -> Frame {
        placed.iter().find(|p| p.node.label == label).expect(label).frame
    }

    fn str(v: &str) -> PropValue {
        PropValue::Str(v.into())
    }

    #[test]
    fn align_items_center_keeps_a_child_its_own_height_in_the_middle() {
        let root = flex("Row").prop("height", PropValue::Int(60)).prop("alignItems", str("center")).child(text("APP"));
        let placed = layout(&root, 200.0, 60.0);
        let badge = frame_of(&placed, "APP");
        let natural = measure(&text("APP"), 200.0).1;
        assert!((badge.h - natural).abs() < 0.01, "not stretched");
        assert!((badge.y - (60.0 - natural) / 2.0).abs() < 0.01);
    }

    #[test]
    fn a_fab_keeps_its_size_under_the_stretch_default() {
        let fab = UiNode::new("Button").prop("variant", str("fab")).prop("icon", str("add")).with_label("");
        let root = flex("Row").prop("height", PropValue::Int(120)).child(fab);
        let placed = layout(&root, 300.0, 120.0);
        let f = placed.iter().find(|p| p.node.kind == "Button").expect("fab").frame;
        assert!((f.h - FAB_H).abs() < 0.01 && (f.y - (120.0 - FAB_H) / 2.0).abs() < 0.01, "{f:?}");
    }

    #[test]
    fn unset_cross_alignment_still_stretches() {
        let root = flex("Row").prop("height", PropValue::Int(60)).child(text("a"));
        assert_eq!(frame_of(&layout(&root, 200.0, 60.0), "a").h, 60.0);
    }

    #[test]
    fn flutter_cross_axis_end_and_align_self() {
        let root = flex("Column")
            .prop("width", PropValue::Int(200))
            .prop("crossAxisAlignment", str("CrossAxisAlignment.end"))
            .child(text("right"))
            .child(text("left").prop("alignSelf", str("flex-start")));
        let placed = layout(&root, 200.0, 200.0);
        let r = frame_of(&placed, "right");
        assert!((r.x + r.w - 200.0).abs() < 0.01);
        assert_eq!(frame_of(&placed, "left").x, 0.0);
    }

    #[test]
    fn main_axis_alignment_spreads_free_space() {
        let row = |align: &str| flex("Row").prop("width", PropValue::Int(300)).prop("mainAxisAlignment", str(align)).child(text("a")).child(text("b"));
        let w = |l: &str| measure(&text(l), 300.0).0;
        let r = row("spaceBetween");
        let p = layout(&r, 300.0, 50.0);
        assert_eq!(frame_of(&p, "a").x, 0.0);
        assert!((frame_of(&p, "b").x + w("b") - 300.0).abs() < 0.01);
        let r = row("center");
        let p = layout(&r, 300.0, 50.0);
        assert!((frame_of(&p, "a").x - (300.0 - w("a") - w("b")) / 2.0).abs() < 0.01);
        let r = row("end");
        let p = layout(&r, 300.0, 50.0);
        assert!((frame_of(&p, "b").x + w("b") - 300.0).abs() < 0.01);
        let css = flex("Row").prop("width", PropValue::Int(300)).prop("justifyContent", str("space-evenly")).child(text("a"));
        let p = layout(&css, 300.0, 50.0);
        assert!((frame_of(&p, "a").x - (300.0 - w("a")) / 2.0).abs() < 0.01);
    }

    #[test]
    fn an_rtl_row_runs_right_to_left() {
        let root = flex("Row").prop("width", PropValue::Int(300)).prop("textDirection", str("rtl")).child(text("first")).child(text("second"));
        let p = layout(&root, 300.0, 50.0);
        let first = frame_of(&p, "first");
        assert!((first.x + first.w - 300.0).abs() < 0.01, "first child at the right edge");
        assert!(frame_of(&p, "second").x < first.x);
    }

    #[test]
    fn a_centred_column_lets_a_row_fill_its_width() {
        let root = flex("Column")
            .prop("width", PropValue::Int(300))
            .prop("crossAxisAlignment", str("center"))
            .child(flex("Row").with_id("full").child(text("x")))
            .child(flex("Row").with_id("min").prop("mainAxisSize", str("MainAxisSize.min")).child(text("y")));
        let p = layout(&root, 300.0, 300.0);
        let full = p.iter().find(|q| q.node.id == "full").expect("full").frame;
        assert_eq!((full.x, full.w), (0.0, 300.0));
        let min = p.iter().find(|q| q.node.id == "min").expect("min").frame;
        assert!(min.w < 300.0 && (min.x - (300.0 - min.w) / 2.0).abs() < 0.01);
    }

    #[test]
    fn baseline_rows_line_up_their_text() {
        let root = flex("Row").prop("alignItems", str("baseline")).child(text("Big").prop("fontSize", PropValue::Int(32))).child(text("small"));
        let p = layout(&root, 300.0, 100.0);
        let (big, small) = (frame_of(&p, "Big"), frame_of(&p, "small"));
        let big_node = text("Big").prop("fontSize", PropValue::Int(32));
        assert!((text_baseline(big.y, &big_node) - text_baseline(small.y, &text("small"))).abs() < 0.01);
    }

    #[test]
    fn an_overfull_column_keeps_its_childrens_heights() {
        let tall = |id: &str| UiNode::new("Container").with_id(id).prop("height", PropValue::Int(80)).prop("padding", PropValue::Int(0));
        let wrapped = UiNode::new("Wrap").with_id("wrap").prop("padding", PropValue::Int(0))
            .child(text("one one one one one")).child(text("two two two two two")).child(text("three three three"));
        let root = flex("Column").prop("height", PropValue::Int(100)).child(tall("a")).child(wrapped).child(tall("b"));
        let placed = layout(&root, 120.0, 100.0);
        let wrap = placed.iter().find(|p| p.node.id == "wrap").expect("wrap").frame;
        assert!((wrap.h - measure(placed.iter().find(|p| p.node.id == "wrap").unwrap().node, 120.0).1).abs() < 0.01, "not squeezed");
        let b = placed.iter().find(|p| p.node.id == "b").expect("b").frame;
        assert!(b.y >= wrap.y + wrap.h - 0.01, "the next child starts below it");
    }

    #[test]
    fn spacing_is_the_gap() {
        let root = UiNode::new("Row").prop("padding", PropValue::Int(0)).prop("spacing", PropValue::Int(20)).child(text("a")).child(text("b"));
        let p = layout(&root, 300.0, 50.0);
        let a = frame_of(&p, "a");
        assert!((frame_of(&p, "b").x - (a.x + a.w + 20.0)).abs() < 0.01);
    }
}

#[cfg(test)]
mod dimension_tests {
    use super::*;

    #[test]
    fn widths_and_heights_accept_px_strings_numbers_and_percentages() {
        assert_eq!(dimension(Some(&PropValue::Str("48px".into()))), Some(Dim::Px(48.0)));
        assert_eq!(dimension(Some(&PropValue::Str("44".into()))), Some(Dim::Px(44.0)));
        assert_eq!(dimension(Some(&PropValue::Int(12))), Some(Dim::Px(12.0)));
        assert_eq!(dimension(Some(&PropValue::Str("50%".into()))), Some(Dim::Pct(0.5)));
        let node = UiNode::new("Stack").prop("width", PropValue::Str("48px".into())).prop("height", PropValue::Str("44px".into()));
        assert_eq!(measure(&node, 300.0), (48.0, 44.0));
    }
}

#[cfg(test)]
mod flutter_gap_tests {
    use super::*;

    #[test]
    fn letter_and_word_spacing_widen_the_measured_text() {
        let plain = UiNode::new("Text").with_label("ab cd");
        let spaced = UiNode::new("Text").with_label("ab cd").prop("letterSpacing", PropValue::Float(2.0)).prop("wordSpacing", PropValue::Float(3.0));
        let w0 = measure(&plain, 800.0).0;
        let w1 = measure(&spaced, 800.0).0;
        // Five characters gain 2 px each, the one space 3 px more.
        assert!((w1 - w0 - 13.0).abs() < 0.01, "{w0} -> {w1}");
    }

    #[test]
    fn a_text_scaler_scales_the_font() {
        let node = UiNode::new("Text").with_label("x").prop("fontSize", PropValue::Int(10)).prop("textScaler", PropValue::Float(1.5));
        assert_eq!(style_of(&node).font_size, 15.0);
    }

    #[test]
    fn border_none_drops_a_default_outline() {
        let field = UiNode::new("TextField");
        assert!(style_of(&field).border.is_some());
        let bare = UiNode::new("TextField").prop("border", PropValue::Str("none".into()));
        assert!(style_of(&bare).border.is_none());
    }

    #[test]
    fn a_gradient_fill_reads_its_colours_and_ends() {
        let c = |r| PropValue::Color(ColorValue { r, g: 0, b: 0, a: 255 });
        let node = UiNode::new("Column")
            .prop("gradient", PropValue::List(vec![c(10), c(200)]))
            .prop("gradientBegin", PropValue::Str("topCenter".into()))
            .prop("gradientEnd", PropValue::Str("bottomCenter".into()));
        let (colors, start, end) = gradient_of(&node).expect("gradient");
        assert_eq!(colors, vec![(10, 0, 0, 255), (200, 0, 0, 255)]);
        assert_eq!((start, end), ((0.5, 0.0), (0.5, 1.0)));
        // It paints: the top row is the first colour, the bottom row the last.
        let root = node.prop("width", PropValue::Int(20)).prop("height", PropValue::Int(40));
        let placed = layout(&root, 20.0, 40.0);
        let mut pixmap = Pixmap::new(20, 40).unwrap();
        paint(&mut pixmap, &placed, &PaintState::default());
        let red = |y: u32| pixmap.pixel(10, y).unwrap().red();
        assert!(red(1) < 30 && red(38) > 180, "{} {}", red(1), red(38));
    }

    #[test]
    fn a_disabled_control_takes_the_tap_without_firing() {
        let root = UiNode::new("Column").child(UiNode::new("Button").with_label("Go").event("onPressed", "go").prop("disabled", PropValue::Bool(true)));
        let placed = layout(&root, 400.0, 200.0);
        let f = placed[1].frame;
        assert_eq!(hit_test(&placed, f.x + 2.0, f.y + 2.0), None);
    }

    #[test]
    fn a_reversed_list_view_runs_from_the_far_end() {
        let list = |reverse: bool| {
            UiNode::new("ListView")
                .prop("reverse", PropValue::Bool(reverse))
                .prop("height", PropValue::Int(300))
                .child(UiNode::new("Text").with_label("first"))
                .child(UiNode::new("Text").with_label("second"))
        };
        let (f, b) = (list(false), list(true));
        let forward = layout(&f, 200.0, 300.0);
        let backward = layout(&b, 200.0, 300.0);
        let y = |placed: &[Placed<'_>], label: &str| placed.iter().find(|p| p.node.label == label).unwrap().frame.y;
        assert!(y(&forward, "first") < y(&forward, "second"));
        assert!(y(&backward, "first") > y(&backward, "second"));
    }

    #[test]
    fn a_grid_with_a_max_cross_axis_extent_fits_its_columns_to_the_width() {
        let mut grid = UiNode::new("GridView").prop("maxCrossAxisExtent", PropValue::Int(100)).prop("gap", PropValue::Int(0)).prop("mainAxisExtent", PropValue::Int(40));
        for i in 0..6 {
            grid = grid.child(UiNode::new("Button").with_label(format!("c{i}")));
        }
        let m = grid_metrics(&grid, 350.0);
        assert_eq!(m.cols, 4);
        assert_eq!(m.cell_h, 40.0);
        assert!((m.cell_w - 87.5).abs() < 0.01);
    }
}

#[cfg(test)]
mod interaction_and_transform_tests {
    use super::*;

    fn variant(kind_variant: &str) -> UiNode {
        UiNode::new("Column").prop("variant", PropValue::Str(kind_variant.into()))
    }

    fn picker(id: &str, selected: Option<i64>) -> UiNode {
        picker::reset(id);
        let mut node = variant("picker").with_id(id).prop("itemExtent", PropValue::Int(32)).event("onSelectedItemChanged", "pick");
        node = match selected {
            Some(i) => node.prop("selectedIndex", PropValue::Int(i)),
            None => node.prop("scrollController", PropValue::Str("FixedExtentScrollController(initialItem: 2)".into())),
        };
        for name in ["a", "b", "c", "d", "e"] {
            node = node.child(UiNode::new("Text").with_label(name));
        }
        node
    }

    fn staged(node: &UiNode) -> UiNode {
        let mut node = node.clone();
        picker::stage_pickers(&mut node);
        node
    }

    #[test]
    fn a_picker_centres_its_selected_item_and_fades_the_rest() {
        let root = staged(&picker("pk1", Some(2)));
        let placed = layout(&root, 300.0, 400.0);
        let pk = placed.iter().find(|p| p.node.id == "pk1").expect("picker").frame;
        assert_eq!(pk.h, picker::PICKER_H);
        let item = |i: usize| placed.iter().position(|p| p.node.id == format!("pk1~item{i}")).expect("item");
        let m = transforms_at(&transform_chain(&placed), item(2));
        let f = placed[item(2)].frame;
        let centre = m.iter().fold(f.y + f.h / 2.0, |y, t| t.sy * y + t.ty);
        assert!((centre - (pk.y + pk.h / 2.0)).abs() < 0.5, "selected item centred, got {centre}");
        assert_eq!(placed[item(2)].node.props.get("opacity"), Some(&PropValue::Float(1.0)));
        assert!(matches!(placed[item(0)].node.props.get("opacity"), Some(PropValue::Float(o)) if *o < 0.5));
    }

    #[test]
    fn a_tap_above_the_band_picks_the_item_there() {
        let root = staged(&picker("pk2", None));
        let placed = layout(&root, 300.0, 400.0);
        let pk = placed.iter().find(|p| p.node.id == "pk2").expect("picker").frame;
        let y = pk.y + pk.h / 2.0 - 32.0;
        assert!(picker::grab(&placed, pk.x + 50.0, y));
        let (handler, payload) = picker::release(y, 0.0).expect("pick");
        assert_eq!((handler.as_str(), payload["value"].as_str()), ("pick", "1"));
        // The picker keeps its own position: it now shows item 1 without any binding.
        assert_eq!(picker::selected(&root, 5), 1);
    }

    #[test]
    fn a_drag_settles_on_the_nearest_item_and_a_wheel_notch_steps_one() {
        let source = picker("pk3", None);
        let root = staged(&source);
        let placed = layout(&root, 300.0, 400.0);
        let pk = placed.iter().find(|p| p.node.id == "pk3").expect("picker").frame;
        let y = pk.y + pk.h / 2.0;
        assert!(picker::grab(&placed, pk.x + 50.0, y));
        // Dragging up by two items (and a bit) moves the wheel to item 4.
        assert!(picker::drag_to(y - 70.0));
        let (_, payload) = picker::release(y - 70.0, 70.0).expect("moved");
        assert_eq!(payload["value"], "4");
        let root = staged(&source);
        let placed = layout(&root, 300.0, 400.0);
        let outcome = picker::wheel(&placed, pk.x + 50.0, y, -40.0).expect("over the picker");
        assert_eq!(outcome.map(|(_, p)| p["value"].clone()), Some("3".to_string()));
        assert_eq!(picker::wheel(&placed, pk.x + 50.0, pk.y + pk.h + 50.0, 40.0), None, "not over the picker");
    }

    #[test]
    fn pulling_past_a_quarter_of_the_height_at_the_top_refreshes() {
        refresh::reset();
        let root = variant("refresh").with_id("rf").prop("height", PropValue::Int(400)).event("onRefresh", "reload").child(UiNode::new("Text").with_label("row"));
        let placed = layout(&root, 300.0, 400.0);
        refresh::grab(&placed, 100.0, 50.0);
        assert!(!refresh::drag(-30.0, true), "an upward drag at rest is the content's");
        assert!(refresh::drag(150.0, true), "a downward drag at the top pulls");
        assert!(refresh::drag(-20.0, false), "while out, the indicator keeps the motion");
        // 150 - 20 at half speed is 65px, short of 100 (a quarter of 400).
        assert_eq!(refresh::release(), None);
        refresh::grab(&placed, 100.0, 50.0);
        assert!(!refresh::drag(150.0, false), "not at the top: the content scrolls instead");
        assert!(refresh::drag(220.0, true));
        assert_eq!(refresh::release().map(|(h, _)| h), Some("reload".to_string()));
        refresh::reset();
    }

    #[test]
    fn interactive_viewer_pans_within_bounds_and_zooms_about_the_pointer() {
        viewer::reset("iv");
        let source = variant("viewer").with_id("iv").prop("height", PropValue::Int(200)).prop("width", PropValue::Int(200)).child(UiNode::new("Text").with_label("map"));
        let staged = |n: &UiNode| {
            let mut n = n.clone();
            viewer::stage_viewers(&mut n);
            n
        };
        let root = staged(&source);
        let placed = layout(&root, 300.0, 300.0);
        // At scale 1 with no margin there is nowhere to pan.
        assert!(viewer::grab(&placed, 50.0, 50.0).0);
        assert!(viewer::drag(-40.0, 0.0).is_some());
        assert_eq!(viewer::current("iv"), (0.0, 0.0, 1.0));
        let _ = viewer::release();
        // Ctrl+wheel up zooms in, keeping the point under the pointer still.
        let root = staged(&source);
        let placed = layout(&root, 300.0, 300.0);
        viewer::wheel(&placed, 100.0, 100.0, 0.0, -100.0, true).expect("over the viewer");
        let (tx, ty, scale) = viewer::current("iv");
        assert!(scale > 1.5 && scale <= 2.5, "{scale}");
        assert!(((100.0 - tx) / scale - 100.0).abs() < 0.01 && ((100.0 - ty) / scale - 100.0).abs() < 0.01);
        // Zoomed in, a drag pans, but not past the content's edge.
        let root = staged(&source);
        let placed = layout(&root, 300.0, 300.0);
        viewer::grab(&placed, 50.0, 50.0);
        let _ = viewer::drag(-1000.0, 0.0);
        let (tx, _, scale) = viewer::current("iv");
        assert!((tx - (200.0 - 200.0 * scale)).abs() < 0.01, "stops at the right edge, got {tx}");
        let _ = viewer::release();
        let inner = staged(&source);
        assert_eq!(inner.children[0].props.get("scale"), Some(&PropValue::Float(scale as f64)));
        viewer::reset("iv");
    }

    #[test]
    fn baseline_moves_its_child_down_to_the_baseline() {
        let mut root = variant("baseline").prop("baseline", PropValue::Int(40)).child(UiNode::new("Text").with_label("x"));
        let own = widgets::first_baseline(&root.children[0], 1000.0).expect("text baseline");
        stage_baselines(&mut root);
        assert_eq!(root.props.get("padding"), Some(&PropValue::Str(format!("{} 0 0 0", 40.0 - own))));
    }

    #[test]
    fn a_divider_draws_its_line_inset_and_centred_in_its_height() {
        let root = UiNode::new("Column").prop("gap", PropValue::Int(0)).child(
            UiNode::new("Divider").prop("height", PropValue::Int(16)).prop("thickness", PropValue::Int(2)).prop("indent", PropValue::Int(20)).prop("endIndent", PropValue::Int(10)),
        ).child(UiNode::new("Text").with_label("after"));
        let placed = layout(&root, 200.0, 100.0);
        let d = placed.iter().find(|p| p.node.kind == "Divider").expect("divider").frame;
        assert_eq!((d.x, d.y, d.w, d.h), (20.0, 7.0, 170.0, 2.0));
        let after = placed.iter().find(|p| p.node.label == "after").expect("text").frame;
        assert_eq!(after.y, 16.0, "the divider takes its full height");
    }

    #[test]
    fn a_transform_composes_translate_rotate_and_scale_about_its_alignment() {
        let f = Frame { x: 0.0, y: 0.0, w: 100.0, h: 50.0, depth: 0 };
        let moved = UiNode::new("Transform").prop("translateX", PropValue::Int(10)).prop("translateFractionY", PropValue::Float(0.5));
        let m = transform_matrix(&moved, f);
        assert_eq!((m.tx, m.ty), (10.0, 25.0));
        // A quarter turn about the top-left corner sends (100, 0) to (0, 100).
        let turned = UiNode::new("Transform").prop("turns", PropValue::Float(0.25)).prop("alignment", PropValue::Str("topLeft".into()));
        let mut p = [tiny_skia::Point::from_xy(100.0, 0.0)];
        transform_matrix(&turned, f).map_points(&mut p);
        assert!((p[0].x).abs() < 0.01 && (p[0].y - 100.0).abs() < 0.01, "{:?}", p[0]);
        let flipped = UiNode::new("Transform").prop("flipX", PropValue::Bool(true));
        assert_eq!(transform_matrix(&flipped, f).sx, -1.0);
    }

    #[test]
    fn a_cross_fade_shows_the_child_its_state_picks() {
        let fade = |state: &str| {
            let mut root = variant("crossFade")
                .prop("crossFadeState", PropValue::Str(state.into()))
                .child(UiNode::new("Text").with_label("one").prop("slot", PropValue::Str("firstChild".into())))
                .child(UiNode::new("Text").with_label("two").prop("slot", PropValue::Str("secondChild".into())));
            resolve_cross_fades(&mut root);
            root
        };
        let first = fade("showFirst");
        assert_eq!(first.kind, "AnimatedSwitcher");
        assert_eq!(first.children.iter().map(|c| c.label.as_str()).collect::<Vec<_>>(), ["one"]);
        assert_eq!(fade("CrossFadeState.showSecond").children[0].label, "two");
    }

    #[test]
    fn a_scrollbar_sets_the_thumb_of_the_scroll_view_inside_it() {
        let mut root = variant("scrollbar")
            .prop("thickness", PropValue::Int(10))
            .child(UiNode::new("ListView").prop("widgetId", PropValue::Str("list".into())).prop("height", PropValue::Int(100)).child(UiNode::new("Column").prop("height", PropValue::Int(400))));
        apply_scrollbars(&mut root, None);
        let list = &root.children[0];
        assert_eq!(thumb_thickness(list), 10.0);
        let placed = layout(&root, 200.0, 100.0);
        let thumb = placed.iter().find(|p| p.thumb).expect("thumb");
        assert_eq!(thumb.frame.w, 10.0);
    }

    #[test]
    fn listeners_hear_the_pointer_innermost_first_with_local_positions() {
        let root = variant("listener")
            .with_id("outer")
            .event("onPointerDown", "outerDown")
            .prop("padding", PropValue::Int(20))
            .child(variant("listener").with_id("inner").event("onPointerDown", "innerDown").prop("height", PropValue::Int(40)));
        let placed = layout(&root, 200.0, 200.0);
        let events = listener_events(&placed, "Down", 30.0, 30.0);
        let handlers: Vec<&str> = events.iter().map(|(h, _)| h.as_str()).collect();
        assert_eq!(handlers, ["innerDown", "outerDown"]);
        assert_eq!(events[0].1.get("x").map(String::as_str), Some("10"));
        assert!(listener_events(&placed, "Up", 30.0, 30.0).is_empty());
    }

    #[test]
    fn mouse_regions_report_enter_hover_and_exit_and_their_cursor() {
        HOVERED.with(|h| h.borrow_mut().clear());
        let root = UiNode::new("Column").child(
            variant("mouseRegion")
                .with_id("region")
                .prop("height", PropValue::Int(50))
                .prop("cursor", PropValue::Str("click".into()))
                .event("onEnter", "enter")
                .event("onHover", "hover")
                .event("onExit", "exit"),
        );
        let placed = layout(&root, 200.0, 200.0);
        let names = |events: Vec<(String, BTreeMap<String, String>)>| events.into_iter().map(|(h, _)| h).collect::<Vec<_>>();
        let (inside, cursor) = hover_events(&placed, Some((10.0, 10.0)));
        assert_eq!(names(inside), ["enter", "hover"]);
        assert_eq!(cursor.as_deref(), Some("click"));
        assert_eq!(names(hover_events(&placed, Some((12.0, 10.0))).0), ["hover"]);
        let (left, cursor) = hover_events(&placed, Some((10.0, 150.0)));
        assert_eq!(names(left), ["exit"]);
        assert!(cursor.is_none());
        assert!(matches!(cursor_icon(Some("SystemMouseCursors.click")), winit::window::CursorIcon::Pointer));
    }

    #[test]
    fn shortcuts_match_the_key_and_its_modifiers() {
        let mut map = HashMap::new();
        map.insert("ctrl+s".to_string(), PropValue::Str("save".into()));
        map.insert("?".to_string(), PropValue::Str("help".into()));
        let root = variant("shortcuts").prop("bindings", PropValue::Map(map)).child(UiNode::new("Text").with_label("x"));
        let placed = layout(&root, 200.0, 200.0);
        let find = |key: Key, mods| key_combos(&key, mods).iter().find_map(|c| shortcut_handler(&placed, c));
        assert_eq!(find(Key::Character("S".into()), (true, false, false, false)).as_deref(), Some("save"));
        assert_eq!(find(Key::Character("s".into()), (false, false, false, false)), None);
        // `?` is typed with Shift; the binding names the character alone.
        assert_eq!(find(Key::Character("?".into()), (false, false, true, false)).as_deref(), Some("help"));
        assert_eq!(key_combos(&Key::Named(NamedKey::Escape), (false, false, false, false)), ["escape"]);
    }
}
