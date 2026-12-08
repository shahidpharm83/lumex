//! `CupertinoPicker`: a wheel of fixed-extent items with the selected one centred on a band.
//!
//! The IR lowers the picker to a Column with the `picker` variant. Like Flutter's, the picker
//! keeps its own position (seeded from `FixedExtentScrollController(initialItem: n)`), unless
//! the app binds `selectedIndex` (or `value`), which then wins whenever it changes. A wheel
//! notch steps one item; a drag moves the wheel with the pointer and settles on the nearest
//! item; a tap picks the item under it. Each change fires `onSelectedItemChanged(index)`.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use tiny_skia::Pixmap;

use super::widgets::handler_of;
use super::{clip_rect, is_variant, number, Placed, PropValue, UiNode};
use crate::lumex_style::{self as kit, palette, Bounds};

/// A picker's default height and item extent, as Flutter lays out a typical picker.
pub(super) const PICKER_H: f32 = 216.0;
const PICKER_EXTENT: f32 = 32.0;
/// iOS picker text size.
const PICKER_TEXT: f32 = 21.0;
/// Pointer travel under which a press and release is a tap.
const TAP_TRAVEL: f32 = 6.0;

#[derive(Default, Clone)]
struct State {
    /// The bound index last seen, so a changed binding moves the wheel.
    bound: Option<usize>,
    index: usize,
    /// How far a drag has moved the wheel, in px (positive: down).
    drag: f32,
}

/// The picker being dragged.
struct Grab {
    id: String,
    start_y: f32,
    centre_y: f32,
    extent: f32,
    count: usize,
    handler: Option<String>,
}

thread_local! {
    static STATES: RefCell<HashMap<String, State>> = RefCell::new(HashMap::new());
    static GRAB: RefCell<Option<Grab>> = const { RefCell::new(None) };
}

fn bound_index(node: &UiNode) -> Option<usize> {
    number(node.props.get("selectedIndex")).or_else(|| number(node.props.get("value"))).map(|v| v.max(0.0) as usize)
}

fn initial_item(node: &UiNode) -> Option<usize> {
    match node.props.get("scrollController") {
        Some(PropValue::Str(raw)) => raw.split("initialItem:").nth(1).and_then(|rest| {
            let digits: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse().ok()
        }),
        _ => None,
    }
}

/// The item shown selected, clamped to `count` items.
pub(super) fn selected(node: &UiNode, count: usize) -> usize {
    let bound = bound_index(node);
    let index = STATES.with(|states| {
        let mut states = states.borrow_mut();
        let state = states.entry(node.id.clone()).or_insert_with(|| State { bound, index: bound.or_else(|| initial_item(node)).unwrap_or(0), drag: 0.0 });
        if bound.is_some() && bound != state.bound {
            state.bound = bound;
            state.index = bound.unwrap_or(0);
        }
        state.index
    });
    index.min(count.saturating_sub(1))
}

fn drag_of(id: &str) -> f32 {
    STATES.with(|states| states.borrow().get(id).map_or(0.0, |s| s.drag))
}

/// Moves picker `id` to `index` and returns the change event, if it moved and has a handler.
fn select(id: &str, index: usize, handler: Option<String>) -> Option<(String, BTreeMap<String, String>)> {
    let changed = STATES.with(|states| {
        let mut states = states.borrow_mut();
        let state = states.entry(id.to_string()).or_default();
        state.drag = 0.0;
        let changed = state.index != index;
        state.index = index;
        changed
    });
    (changed).then_some(())?;
    Some((handler?, BTreeMap::from([("value".to_string(), index.to_string())])))
}

pub(super) fn extent(node: &UiNode) -> f32 {
    number(node.props.get("itemExtent")).filter(|e| *e > 0.0).unwrap_or(PICKER_EXTENT)
}

/// Lays a picker out as a wheel: a clipped box (216 tall unless sized) whose items, each
/// `itemExtent` tall and centred, slide so the selected one sits in the middle (following a
/// drag), fading with distance from it.
pub(super) fn stage_pickers(node: &mut UiNode) {
    for child in &mut node.children {
        stage_pickers(child);
    }
    if !is_variant(node, "picker") || node.children.is_empty() {
        return;
    }
    let extent = extent(node);
    let height = number(node.props.get("height")).unwrap_or(PICKER_H);
    let selected = selected(node, node.children.len());
    let id = node.id.clone();
    let drag = drag_of(&id);
    // Fade by distance from the item at the band's centre, which moves with a drag.
    let centre = selected as f32 - drag / extent;
    let items: Vec<UiNode> = std::mem::take(&mut node.children)
        .into_iter()
        .enumerate()
        .map(|(i, mut item)| {
            if item.kind == "Text" && !item.props.contains_key("fontSize") && !item.props.contains_key("style") {
                item.props.insert("fontSize".into(), PropValue::Float(PICKER_TEXT as f64));
            }
            let distance = (i as f32 - centre).abs();
            UiNode::new("AnimatedOpacity")
                .with_id(format!("{id}~item{i}"))
                .prop("opacity", PropValue::Float((1.0 - 0.3 * distance).max(0.25) as f64))
                .prop("duration", PropValue::Int(if drag != 0.0 { 0 } else { 150 }))
                .prop("height", PropValue::Float(extent as f64))
                .prop("gap", PropValue::Int(0))
                .prop("mainAxisAlignment", PropValue::Str("center".into()))
                .prop("crossAxisAlignment", PropValue::Str("center".into()))
                .child(item)
        })
        .collect();
    let shift = (height - extent) / 2.0 - selected as f32 * extent + drag;
    let mut track = UiNode::new("Transform").with_id(format!("{id}~track")).prop("translateY", PropValue::Float(shift as f64)).prop("gap", PropValue::Int(0));
    track.children = items;
    node.props.insert("height".into(), PropValue::Float(height as f64));
    node.props.insert("overflow".into(), PropValue::Str("hidden".into()));
    node.props.insert("gap".into(), PropValue::Int(0));
    node.children = vec![track];
}

/// The selection band behind a picker's middle item (`CupertinoPickerDefaultSelectionOverlay`:
/// 9px in from each side, radius 8); `selectionOverlay: null` hides it.
pub(super) fn paint_band(pixmap: &mut Pixmap, p: &Placed<'_>) {
    if matches!(p.node.props.get("selectionOverlay"), Some(PropValue::Null)) {
        return;
    }
    let f = p.frame;
    let extent = extent(p.node);
    let band = Bounds { x: f.x + 9.0, y: f.y + (f.h - extent) / 2.0, w: (f.w - 18.0).max(0.0), h: extent };
    kit::fill_rounded(pixmap, band, 8.0, kit::mix(palette::ON_SURFACE, palette::SURFACE, 0.88), 255, clip_rect(p.clip));
}

/// The topmost picker under a point.
fn picker_at<'p, 'a>(placed: &'p [Placed<'a>], x: f32, y: f32) -> Option<&'p Placed<'a>> {
    placed.iter().rev().find(|p| {
        let f = p.frame;
        !p.thumb && is_variant(p.node, "picker") && x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h
    })
}

fn item_count(p: &Placed<'_>) -> usize {
    p.node.children.first().map_or(0, |track| track.children.len())
}

/// Starts a drag (or tap) on the picker under the point. True when there is one.
pub(super) fn grab(placed: &[Placed<'_>], x: f32, y: f32) -> bool {
    let Some(p) = picker_at(placed, x, y) else { return false };
    let grab = Grab {
        id: p.node.id.clone(),
        start_y: y,
        centre_y: p.frame.y + p.frame.h / 2.0,
        extent: extent(p.node),
        count: item_count(p),
        handler: handler_of(p.node, "onSelectedItemChanged"),
    };
    GRAB.with(|g| *g.borrow_mut() = Some(grab));
    true
}

pub(super) fn grabbed() -> bool {
    GRAB.with(|g| g.borrow().is_some())
}

/// Moves a grabbed picker's wheel with the pointer. True when a picker is grabbed.
pub(super) fn drag_to(y: f32) -> bool {
    GRAB.with(|g| {
        let g = g.borrow();
        let Some(grab) = g.as_ref() else { return false };
        // Rubber-band no further than half an item past either end.
        let index = STATES.with(|s| s.borrow().get(&grab.id).map_or(0, |s| s.index)) as f32;
        let max_down = index * grab.extent + grab.extent / 2.0;
        let max_up = (grab.count.saturating_sub(1) as f32 - index) * grab.extent + grab.extent / 2.0;
        let drag = (y - grab.start_y).clamp(-max_up, max_down);
        STATES.with(|s| s.borrow_mut().entry(grab.id.clone()).or_default().drag = drag);
        true
    })
}

/// Ends a grab at `y` after `travel` px of pointer movement: a tap picks the item under the
/// pointer, a drag settles on the item nearest the band. Returns the change event, if any.
pub(super) fn release(y: f32, travel: f32) -> Option<(String, BTreeMap<String, String>)> {
    let grab = GRAB.with(|g| g.borrow_mut().take())?;
    if grab.count == 0 {
        return None;
    }
    let (index, drag) = STATES.with(|s| s.borrow().get(&grab.id).map_or((0, 0.0), |s| (s.index, s.drag)));
    let steps = if travel < TAP_TRAVEL { ((y - grab.centre_y) / grab.extent).round() } else { -(drag / grab.extent).round() };
    let next = (index as f32 + steps).clamp(0.0, grab.count as f32 - 1.0) as usize;
    let event = select(&grab.id, next, grab.handler);
    STATES.with(|s| {
        if let Some(state) = s.borrow_mut().get_mut(&grab.id) {
            state.drag = 0.0;
        }
    });
    event
}

/// A wheel turn of `dy` px over a picker steps it by whole items (at least one per notch).
/// Returns `None` when no picker is under the point, else the change event if any.
pub(super) fn wheel(placed: &[Placed<'_>], x: f32, y: f32, dy: f32) -> Option<Option<(String, BTreeMap<String, String>)>> {
    let p = picker_at(placed, x, y)?;
    let count = item_count(p);
    if count == 0 || dy == 0.0 {
        return Some(None);
    }
    let extent = extent(p.node);
    let steps = (dy / extent).round();
    let steps = if steps == 0.0 { dy.signum() } else { steps };
    let index = selected(p.node, count) as f32;
    let next = (index + steps).clamp(0.0, count as f32 - 1.0) as usize;
    Some(select(&p.node.id, next, handler_of(p.node, "onSelectedItemChanged")))
}

#[cfg(test)]
pub(super) fn reset(id: &str) {
    STATES.with(|s| s.borrow_mut().remove(id));
    GRAB.with(|g| *g.borrow_mut() = None);
}
