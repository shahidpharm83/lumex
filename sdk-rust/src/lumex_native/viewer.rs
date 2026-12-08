//! `InteractiveViewer`: pan and zoom a child inside a clipped viewport.
//!
//! The IR lowers it to a Column with the `viewer` variant. Before layout its children move into a
//! Transform carrying the viewer's pan and scale, so painting and hit testing both follow them.
//! A drag pans (`panEnabled`, `panAxis`), Ctrl+wheel zooms about the pointer (`scaleEnabled`,
//! `minScale` 0.8, `maxScale` 2.5, `scaleFactor` 200) and a plain wheel pans, as Flutter does on
//! desktop. With the default zero `boundaryMargin` the content can't be dragged off the viewport;
//! `boundaryMargin: EdgeInsets.all(double.infinity)` lifts the limit. `onInteractionStart`,
//! `onInteractionUpdate` (with `scale`) and `onInteractionEnd` report each gesture.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use super::widgets::handler_of;
use super::{edges, is_variant, number, text_prop, Edges, Placed, PropValue, UiNode};

#[derive(Clone, Copy)]
struct View {
    tx: f32,
    ty: f32,
    scale: f32,
}

impl Default for View {
    fn default() -> Self {
        View { tx: 0.0, ty: 0.0, scale: 1.0 }
    }
}

/// What a gesture needs to know about the viewer it acts on.
#[derive(Clone)]
struct Viewer {
    id: String,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    min: f32,
    max: f32,
    pan: bool,
    zoom: bool,
    axis: String,
    margin: Option<Edges>,
    factor: f32,
    start: Option<String>,
    update: Option<String>,
    end: Option<String>,
}

thread_local! {
    static VIEWS: RefCell<HashMap<String, View>> = RefCell::new(HashMap::new());
    static GRAB: RefCell<Option<Viewer>> = const { RefCell::new(None) };
}

type Event = (String, BTreeMap<String, String>);

fn view_of(id: &str) -> View {
    VIEWS.with(|v| v.borrow().get(id).copied().unwrap_or_default())
}

/// Moves each viewer's children into a Transform with its current pan and scale.
pub(super) fn stage_viewers(node: &mut UiNode) {
    for child in &mut node.children {
        stage_viewers(child);
    }
    if !is_variant(node, "viewer") || node.children.is_empty() {
        return;
    }
    let view = view_of(&node.id);
    let mut content = UiNode::new("Transform")
        .with_id(format!("{}~view", node.id))
        .prop("translateX", PropValue::Float(view.tx as f64))
        .prop("translateY", PropValue::Float(view.ty as f64))
        .prop("scale", PropValue::Float(view.scale as f64))
        .prop("alignment", PropValue::Str("topLeft".into()))
        .prop("gap", PropValue::Int(0));
    content.children = std::mem::take(&mut node.children);
    node.props.insert("overflow".into(), PropValue::Str("hidden".into()));
    node.props.insert("gap".into(), PropValue::Int(0));
    node.children = vec![content];
}

fn viewer_at(placed: &[Placed<'_>], x: f32, y: f32) -> Option<Viewer> {
    let p = placed.iter().rev().find(|p| {
        let f = p.frame;
        !p.thumb && is_variant(p.node, "viewer") && x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h
    })?;
    let node = p.node;
    let flag = |key: &str| !matches!(node.props.get(key), Some(PropValue::Bool(false)));
    // An infinite margin (or one past any screen) lifts the pan limit.
    let margin = edges(node.props.get("boundaryMargin"), Edges::uniform(0.0));
    let unbounded = matches!(node.props.get("boundaryMargin"), Some(PropValue::Str(s)) if s.contains("inf") || s.contains('%'))
        || [margin.top, margin.right, margin.bottom, margin.left].iter().any(|m| !m.is_finite() || *m > 1.0e6);
    Some(Viewer {
        id: node.id.clone(),
        x: p.frame.x,
        y: p.frame.y,
        w: p.frame.w,
        h: p.frame.h,
        min: number(node.props.get("minScale")).filter(|s| *s > 0.0).unwrap_or(0.8),
        max: number(node.props.get("maxScale")).filter(|s| *s > 0.0).unwrap_or(2.5),
        pan: flag("panEnabled"),
        zoom: flag("scaleEnabled"),
        axis: text_prop(node.props.get("panAxis")).unwrap_or("free").rsplit('.').next().unwrap_or("free").to_string(),
        margin: (!unbounded).then_some(margin),
        factor: number(node.props.get("scaleFactor")).filter(|f| *f > 0.0).unwrap_or(200.0),
        start: handler_of(node, "onInteractionStart"),
        update: handler_of(node, "onInteractionUpdate"),
        end: handler_of(node, "onInteractionEnd"),
    })
}

/// Keeps the scaled content covering the viewport, give or take the boundary margin.
fn clamp(v: &Viewer, mut view: View) -> View {
    view.scale = view.scale.clamp(v.min.min(v.max), v.max.max(v.min));
    if let Some(m) = v.margin {
        let (cw, ch) = (v.w * view.scale, v.h * view.scale);
        let (lo_x, hi_x) = (v.w - cw - m.right, m.left);
        let (lo_y, hi_y) = (v.h - ch - m.bottom, m.top);
        view.tx = if lo_x <= hi_x { view.tx.clamp(lo_x, hi_x) } else { (lo_x + hi_x) / 2.0 };
        view.ty = if lo_y <= hi_y { view.ty.clamp(lo_y, hi_y) } else { (lo_y + hi_y) / 2.0 };
    }
    view
}

fn store(v: &Viewer, view: View) -> View {
    let view = clamp(v, view);
    VIEWS.with(|views| views.borrow_mut().insert(v.id.clone(), view));
    view
}

fn scale_event(handler: &Option<String>, view: View) -> Option<Event> {
    Some((handler.clone()?, BTreeMap::from([("scale".to_string(), format!("{}", view.scale))])))
}

/// Starts a pan on the viewer under the point. Returns `onInteractionStart`, if any, and
/// whether a viewer was grabbed.
pub(super) fn grab(placed: &[Placed<'_>], x: f32, y: f32) -> (bool, Option<Event>) {
    let Some(v) = viewer_at(placed, x, y).filter(|v| v.pan) else { return (false, None) };
    let event = scale_event(&v.start, view_of(&v.id));
    GRAB.with(|g| *g.borrow_mut() = Some(v));
    (true, event)
}

/// Pans the grabbed viewer by a pointer move. `None` when no viewer is grabbed.
pub(super) fn drag(dx: f32, dy: f32) -> Option<Option<Event>> {
    let v = GRAB.with(|g| g.borrow().clone())?;
    let (dx, dy) = match v.axis.as_str() {
        "horizontal" => (dx, 0.0),
        "vertical" => (0.0, dy),
        // `aligned` follows whichever axis the move is mostly along.
        "aligned" => if dx.abs() >= dy.abs() { (dx, 0.0) } else { (0.0, dy) },
        _ => (dx, dy),
    };
    let view = view_of(&v.id);
    let view = store(&v, View { tx: view.tx + dx, ty: view.ty + dy, ..view });
    Some(scale_event(&v.update, view))
}

/// Ends a pan, returning `onInteractionEnd`, if any.
pub(super) fn release() -> Option<Event> {
    let v = GRAB.with(|g| g.borrow_mut().take())?;
    scale_event(&v.end, view_of(&v.id))
}

/// A wheel turn over a viewer: Ctrl zooms about the pointer, otherwise it pans. `None` when no
/// viewer is under the pointer (or it takes neither), else its update event, if any.
pub(super) fn wheel(placed: &[Placed<'_>], x: f32, y: f32, dx: f32, dy: f32, zoom: bool) -> Option<Option<Event>> {
    let v = viewer_at(placed, x, y)?;
    let view = view_of(&v.id);
    let next = if zoom {
        if !v.zoom {
            return None;
        }
        // Flutter: scale *= exp(-dy / scaleFactor), about the point under the pointer.
        let scale = clamp(&v, View { scale: view.scale * (-dy / v.factor).exp(), ..view }).scale;
        let (ux, uy) = (x - v.x, y - v.y);
        View { tx: ux - scale * (ux - view.tx) / view.scale, ty: uy - scale * (uy - view.ty) / view.scale, scale }
    } else {
        if !v.pan {
            return None;
        }
        View { tx: view.tx - dx, ty: view.ty - dy, ..view }
    };
    let view = store(&v, next);
    Some(scale_event(&v.update, view))
}

#[cfg(test)]
pub(super) fn reset(id: &str) {
    VIEWS.with(|v| v.borrow_mut().remove(id));
    GRAB.with(|g| *g.borrow_mut() = None);
}

#[cfg(test)]
pub(super) fn current(id: &str) -> (f32, f32, f32) {
    let v = view_of(id);
    (v.tx, v.ty, v.scale)
}
