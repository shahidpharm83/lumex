//! `RefreshIndicator`: pull-to-refresh over a scrollable child.
//!
//! The IR lowers it to a Column with the `refresh` variant. A drag that starts inside it and
//! pulls down while the content is already scrolled to the top moves the indicator in from the
//! top edge, its arc growing with the pull. Released past Flutter's threshold (a quarter of the
//! indicator's height), it fires `onRefresh` and spins briefly; released short, it goes away.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::Instant;

use tiny_skia::Pixmap;

use super::widgets::handler_of;
use super::{clip_rect, is_variant, number, rgb, Placed};
use crate::lumex_style::{self as kit, palette, Bounds};

/// Indicator disc diameter and arc stroke, as Material's.
const DISC: f32 = 40.0;
const STROKE: f32 = 2.5;
/// How long the indicator spins after a refresh is triggered.
const SPIN_MS: f32 = 900.0;
/// A pull moves the indicator at half the pointer's speed, as Flutter's drag factor.
const PULL_FACTOR: f32 = 0.5;

struct Pull {
    id: String,
    threshold: f32,
    handler: Option<String>,
    pull: f32,
}

thread_local! {
    static PULL: RefCell<Option<Pull>> = const { RefCell::new(None) };
    /// The indicator spinning after a refresh: its node id and when it started.
    static SPIN: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) };
}

/// Starts tracking a possible pull on the refresh indicator under the point, if any.
pub(super) fn grab(placed: &[Placed<'_>], x: f32, y: f32) {
    let found = placed.iter().rev().find(|p| {
        let f = p.frame;
        !p.thumb && is_variant(p.node, "refresh") && x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h
    });
    let pull = found.map(|p| Pull { id: p.node.id.clone(), threshold: (p.frame.h * 0.25).max(DISC), handler: handler_of(p.node, "onRefresh"), pull: 0.0 });
    PULL.with(|cell| *cell.borrow_mut() = pull);
}

/// Feeds a drag of `dy` (positive: down). The indicator takes it while it is out, or when the
/// drag is downwards and the content is at its top. True when the indicator took the motion.
pub(super) fn drag(dy: f32, at_top: bool) -> bool {
    PULL.with(|cell| {
        let mut cell = cell.borrow_mut();
        let Some(pull) = cell.as_mut() else { return false };
        if pull.pull > 0.0 || (dy > 0.0 && at_top) {
            pull.pull = (pull.pull + dy * PULL_FACTOR).max(0.0);
            true
        } else {
            false
        }
    })
}

/// Ends a drag: past the threshold the indicator spins and `onRefresh` fires.
pub(super) fn release() -> Option<(String, BTreeMap<String, String>)> {
    let pull = PULL.with(|cell| cell.borrow_mut().take())?;
    if pull.pull < pull.threshold {
        return None;
    }
    SPIN.with(|cell| *cell.borrow_mut() = Some((pull.id, Instant::now())));
    Some((pull.handler?, BTreeMap::new()))
}

/// Drops a pull without refreshing (a cancelled touch).
pub(super) fn cancel() {
    PULL.with(|cell| *cell.borrow_mut() = None);
}

/// How far out the indicator of `id` is, 0..=1, and whether it is spinning.
fn progress(id: &str) -> Option<(f32, Option<f32>)> {
    let spinning = SPIN.with(|cell| {
        let mut cell = cell.borrow_mut();
        match cell.as_ref() {
            Some((spin_id, start)) if spin_id == id => {
                let ms = start.elapsed().as_secs_f32() * 1000.0;
                if ms < SPIN_MS {
                    Some(ms)
                } else {
                    *cell = None;
                    None
                }
            }
            _ => None,
        }
    });
    if let Some(ms) = spinning {
        return Some((1.0, Some(ms)));
    }
    PULL.with(|cell| {
        let cell = cell.borrow();
        let pull = cell.as_ref().filter(|p| p.id == id && p.pull > 0.0)?;
        Some(((pull.pull / pull.threshold).min(1.5), None))
    })
}

/// Draws the indicator of refresh node `p` over its (already painted) content.
pub(super) fn paint(pixmap: &mut Pixmap, p: &Placed<'_>) {
    let Some((t, spin)) = progress(&p.node.id) else { return };
    if spin.is_some() {
        super::ANIMATING.with(|a| a.set(true));
    }
    let f = p.frame;
    let displacement = number(p.node.props.get("displacement")).unwrap_or(40.0);
    let edge = number(p.node.props.get("edgeOffset")).unwrap_or(0.0);
    // The disc slides in from above the top edge to `displacement` below it.
    let cy = f.y + edge - DISC / 2.0 + (displacement + DISC / 2.0) * t.min(1.0);
    let cx = f.x + f.w / 2.0;
    let clip = clip_rect(p.clip);
    let disc = Bounds { x: cx - DISC / 2.0, y: cy - DISC / 2.0, w: DISC, h: DISC };
    let fill = rgb(p.node.props.get("backgroundColor")).unwrap_or(palette::SURFACE_HIGH);
    kit::shadow(pixmap, disc, DISC / 2.0, 2.0, clip);
    kit::fill_rounded(pixmap, disc, DISC / 2.0, fill, 255, clip);
    let color = rgb(p.node.props.get("color")).unwrap_or(palette::PRIMARY);
    let radius = DISC / 2.0 - 10.0;
    let (start, sweep) = match spin {
        Some(ms) => (ms * 0.6, 270.0),
        None => (t * 180.0, (t.min(1.0) * 0.8 * 360.0).max(12.0)),
    };
    let steps = (sweep / 6.0).ceil().max(2.0) as usize;
    let points: Vec<(f32, f32)> = (0..=steps)
        .map(|i| {
            let deg = start + sweep * i as f32 / steps as f32 - 90.0;
            let a = deg.to_radians();
            (cx + radius * a.cos(), cy + radius * a.sin())
        })
        .collect();
    kit::stroke_polyline(pixmap, &points, STROKE, color, clip);
}

#[cfg(test)]
pub(super) fn reset() {
    PULL.with(|cell| *cell.borrow_mut() = None);
    SPIN.with(|cell| *cell.borrow_mut() = None);
}
