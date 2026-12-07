//! `DatePicker` and `TimePicker`.
//!
//! `DatePicker`: a field showing the date (`YYYY-MM-DD`). Tapping it opens a month grid. Props:
//! `value` (the selected date, required to show one), `firstDate` / `lastDate` (limits, default
//! 1900-01-01 .. 2100-12-31; days outside them are greyed out), `hintText`, `disabled`, and
//! `widgetId` (keeps the open state across redraws, as for `DropdownMenu`). Arrows move between
//! months. Event `onDateChanged` (required to react) gets the chosen date as payload `value`.
//!
//! `TimePicker`: an inline `HH:MM` control with up and down steppers for the hour and minute.
//! Props: `value` (`HH:MM`, default `00:00`), `minuteStep` (default 1), `disabled`. Event
//! `onChanged` gets the new `HH:MM` as payload `value`. The 12-hour display is not implemented.

use super::*;
use std::cell::RefCell;

const FIELD_H: f32 = 40.0;
const FIELD_W: f32 = 240.0;
const CELL: f32 = 36.0;
const HEADER_H: f32 = 40.0;
const WEEK_H: f32 = 24.0;
const POP_PAD: f32 = 8.0;
const POP_GAP: f32 = 4.0;
const ICON: f32 = 20.0;
const DEFAULT_FIRST: (i32, u32, u32) = (1900, 1, 1);
const DEFAULT_LAST: (i32, u32, u32) = (2100, 12, 31);
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

thread_local! {
    static OPEN: RefCell<Option<String>> = const { RefCell::new(None) };
    static VIEW: RefCell<HashMap<String, (i32, u32)>> = RefCell::new(HashMap::new());
}

/// `YYYY-MM-DD` as (year, month, day), if it is a real date.
pub fn parse_date(text: &str) -> Option<(i32, u32, u32)> {
    let mut parts = text.trim().split('-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || d < 1 || d > days_in_month(y, m) {
        return None;
    }
    Some((y, m, d))
}

pub fn format_date(y: i32, m: u32, d: u32) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(y) => 29,
        _ => 28,
    }
}

/// Day of the week, 0 = Sunday (Sakamoto's method).
pub fn weekday(y: i32, m: u32, d: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    ((y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d as i32) % 7).rem_euclid(7) as u32
}

/// A date as one comparable number (year, then month, then day).
fn ordinal(y: i32, m: u32, d: u32) -> i64 {
    y as i64 * 10_000 + m as i64 * 100 + d as i64
}

fn limits(node: &UiNode) -> (i64, i64) {
    let first = text_of(node, "firstDate").and_then(parse_date).unwrap_or(DEFAULT_FIRST);
    let last = text_of(node, "lastDate").and_then(parse_date).unwrap_or(DEFAULT_LAST);
    (ordinal(first.0, first.1, first.2), ordinal(last.0, last.1, last.2))
}

fn is_open(node: &UiNode) -> bool {
    text_of(node, "widgetId").is_some_and(|id| OPEN.with(|o| o.borrow().as_deref() == Some(id)))
}

fn set_open(node: &UiNode, open: bool) {
    let Some(id) = text_of(node, "widgetId") else { return };
    OPEN.with(|o| {
        let mut current = o.borrow_mut();
        if open {
            *current = Some(id.to_string());
        } else if current.as_deref() == Some(id) {
            *current = None;
        }
    });
}

/// The month the popup shows: the last one viewed, else the selected date's, else the first allowed.
fn view_month(node: &UiNode) -> (i32, u32) {
    let Some(id) = text_of(node, "widgetId") else {
        return text_of(node, "value").and_then(parse_date).map(|(y, m, _)| (y, m)).unwrap_or((DEFAULT_FIRST.0, DEFAULT_FIRST.1));
    };
    VIEW.with(|v| {
        *v.borrow_mut().entry(id.to_string()).or_insert_with(|| {
            text_of(node, "value").and_then(parse_date).map(|(y, m, _)| (y, m)).unwrap_or((DEFAULT_FIRST.0, DEFAULT_FIRST.1))
        })
    })
}

fn step_month(node: &UiNode, delta: i32) {
    let Some(id) = text_of(node, "widgetId") else { return };
    let (y, m) = view_month(node);
    let total = y * 12 + m as i32 - 1 + delta;
    VIEW.with(|v| v.borrow_mut().insert(id.to_string(), (total.div_euclid(12), total.rem_euclid(12) as u32 + 1)));
}

pub fn measure(node: &UiNode, avail_w: f32) -> (f32, f32) {
    (length(node.props.get("width")).unwrap_or(FIELD_W.min(avail_w.max(0.0))), FIELD_H)
}

/// The popup under the field.
fn popup(field: Frame) -> Frame {
    let w = 7.0 * CELL + 2.0 * POP_PAD;
    let h = HEADER_H + WEEK_H + 6.0 * CELL + 2.0 * POP_PAD;
    Frame { x: field.x, y: field.y + field.h + POP_GAP, w, h, depth: field.depth }
}

fn grid_origin(pop: Frame) -> (f32, f32) {
    (pop.x + POP_PAD, pop.y + POP_PAD + HEADER_H + WEEK_H)
}

fn prev_arrow(pop: Frame) -> (f32, f32, f32, f32) {
    (pop.x + POP_PAD, pop.y + POP_PAD, CELL, HEADER_H)
}

fn next_arrow(pop: Frame) -> (f32, f32, f32, f32) {
    (pop.x + pop.w - POP_PAD - CELL, pop.y + POP_PAD, CELL, HEADER_H)
}

/// The day under `(x, y)` in the open popup, as (day-of-month, in-range?).
fn day_at(node: &UiNode, pop: Frame, x: f32, y: f32) -> Option<u32> {
    let (y0, m) = view_month(node);
    let (gx, gy) = grid_origin(pop);
    let col = ((x - gx) / CELL).floor();
    let row = ((y - gy) / CELL).floor();
    if col < 0.0 || col > 6.0 || row < 0.0 || row > 5.0 {
        return None;
    }
    let first = weekday(y0, m, 1) as i32;
    let day = row as i32 * 7 + col as i32 - first + 1;
    (day >= 1 && day as u32 <= days_in_month(y0, m)).then_some(day as u32)
}

fn in_range(node: &UiNode, y: i32, m: u32, d: u32) -> bool {
    let (lo, hi) = limits(node);
    let o = ordinal(y, m, d);
    o >= lo && o <= hi
}

pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let node = p.node;
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let field = Bounds { x: f.x, y: f.y, w: f.w, h: f.h.min(FIELD_H) };
    kit::fill_rounded(pixmap, field, 8.0, tone(palette::INPUT, d), 255, clip);
    kit::stroke_rounded(pixmap, field, 8.0, 1.0, tone(palette::OUTLINE, d), clip);
    let cy = f.y + FIELD_H / 2.0;
    let (shown, color) = match text_of(node, "value").and_then(parse_date) {
        Some((y, m, day)) => (format_date(y, m, day), style.color.unwrap_or(palette::ON_SURFACE)),
        None => (text_of(node, "hintText").unwrap_or("Select date").to_string(), palette::PLACEHOLDER),
    };
    label(pixmap, font, &shown, f.x + 12.0, cy, style.font_size, style.weight, p.clip, tone(color, d));
    draw_glyph(pixmap, "calendar_today", Frame { x: f.x + f.w - ICON - 10.0, y: cy - ICON / 2.0, w: ICON, h: ICON, depth: f.depth }, tone(palette::ON_SURFACE_MUTED, d), p.clip);
    if !is_open(node) || d {
        return;
    }
    let window = ClipRect { x0: 0.0, y0: 0.0, x1: pixmap.width() as f32, y1: pixmap.height() as f32 };
    let window_clip = Clip { x0: 0.0, y0: 0.0, x1: window.x1, y1: window.y1, rx: f32::INFINITY, ry: f32::INFINITY };
    let pop = popup(f);
    let body = Bounds { x: pop.x, y: pop.y, w: pop.w, h: pop.h };
    kit::shadow(pixmap, body, 12.0, 6.0, window);
    kit::fill_rounded(pixmap, body, 12.0, palette::SURFACE_HIGH, 255, window);
    let (view_y, view_m) = view_month(node);
    let title = format!("{} {}", MONTHS[(view_m - 1) as usize], view_y);
    let (tw, _) = text_size(&title, style.font_size);
    let (px, py, pw, ph) = prev_arrow(pop);
    draw_glyph(pixmap, "chevron_left", Frame { x: px + (pw - ICON) / 2.0, y: py + (ph - ICON) / 2.0, w: ICON, h: ICON, depth: pop.depth }, palette::ON_SURFACE, window_clip);
    let (nx, ny, nw, nh) = next_arrow(pop);
    draw_glyph(pixmap, "chevron_right", Frame { x: nx + (nw - ICON) / 2.0, y: ny + (nh - ICON) / 2.0, w: ICON, h: ICON, depth: pop.depth }, palette::ON_SURFACE, window_clip);
    label(pixmap, font, &title, pop.x + (pop.w - tw) / 2.0, pop.y + POP_PAD + HEADER_H / 2.0, style.font_size, Weight::Medium, window_clip, palette::ON_SURFACE);
    let week_cy = pop.y + POP_PAD + HEADER_H + WEEK_H / 2.0;
    for (i, name) in WEEKDAYS.iter().enumerate() {
        let (nw_, _) = text_size(name, 12.0);
        let cx = pop.x + POP_PAD + CELL * i as f32 + (CELL - nw_) / 2.0;
        label(pixmap, font, name, cx, week_cy, 12.0, Weight::Medium, window_clip, palette::ON_SURFACE_MUTED);
    }
    let (gx, gy) = grid_origin(pop);
    let selected = text_of(node, "value").and_then(parse_date).filter(|(y, m, _)| *y == view_y && *m == view_m).map(|(_, _, d)| d);
    let first = weekday(view_y, view_m, 1) as usize;
    for day in 1..=days_in_month(view_y, view_m) {
        let idx = first + day as usize - 1;
        let (cx, cy_cell) = (gx + CELL * (idx % 7) as f32, gy + CELL * (idx / 7) as f32);
        let enabled = in_range(node, view_y, view_m, day);
        if selected == Some(day) {
            kit::fill_rounded(pixmap, Bounds { x: cx + 2.0, y: cy_cell + 2.0, w: CELL - 4.0, h: CELL - 4.0 }, (CELL - 4.0) / 2.0, palette::PRIMARY, 255, window);
        }
        let text = day.to_string();
        let (tw, _) = text_size(&text, style.font_size);
        let color = if selected == Some(day) {
            palette::ON_PRIMARY
        } else if enabled {
            palette::ON_SURFACE
        } else {
            palette::PLACEHOLDER
        };
        label(pixmap, font, &text, cx + (CELL - tw) / 2.0, cy_cell + CELL / 2.0, style.font_size, Weight::Regular, window_clip, color);
    }
}

/// Handles a press for the date picker: opens a closed one under the pointer, and while one is
/// open moves months, picks a day, or closes it. Returns `Some(event)` when the press was consumed.
pub fn press(placed: &[Placed<'_>], x: f32, y: f32) -> Option<Option<(String, BTreeMap<String, String>)>> {
    if let Some(open) = placed.iter().rev().find(|p| p.node.kind == "DatePicker" && is_open(p.node)) {
        let node = open.node;
        let pop = popup(open.frame);
        let inside = |(rx, ry, rw, rh): (f32, f32, f32, f32)| x >= rx && x < rx + rw && y >= ry && y < ry + rh;
        if inside(prev_arrow(pop)) {
            step_month(node, -1);
            return Some(None);
        }
        if inside(next_arrow(pop)) {
            step_month(node, 1);
            return Some(None);
        }
        if let Some(day) = day_at(node, pop, x, y) {
            let (vy, vm) = view_month(node);
            set_open(node, false);
            if in_range(node, vy, vm, day) {
                let handler = node.events.get("onDateChanged").or_else(|| node.events.get("onChanged")).map(|b| b.handler.clone());
                return Some(handler.map(|h| (h, BTreeMap::from([("value".to_string(), format_date(vy, vm, day))]))));
            }
            return Some(None);
        }
        // Anywhere else (including the field itself) closes the popup.
        set_open(node, false);
        return Some(None);
    }
    let field = placed.iter().rev().find(|p| !p.thumb && p.node.kind == "DatePicker" && inside(p.frame, p.clip, x, y))?;
    if style_of(field.node).disabled {
        return None;
    }
    set_open(field.node, true);
    Some(None)
}

// ---- TimePicker ----

const TIME_W: f32 = 200.0;
const TIME_H: f32 = 56.0;

/// `HH:MM` as (hour, minute), if valid.
pub fn parse_time(text: &str) -> Option<(u32, u32)> {
    let (h, m) = text.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some((h, m))
}

fn time_of(node: &UiNode) -> (u32, u32) {
    text_of(node, "value").and_then(parse_time).unwrap_or((0, 0))
}

pub fn time_measure() -> (f32, f32) {
    (TIME_W, TIME_H)
}

/// Steps the hour or minute by `delta` (wrapping), returning the new `HH:MM`.
fn stepped(node: &UiNode, hour_column: bool, delta: i32) -> String {
    let (h, m) = time_of(node);
    let step = num(node.props.get("minuteStep")).map(|s| s.max(1.0) as i32).unwrap_or(1);
    let (h, m) = if hour_column {
        ((h as i32 + delta).rem_euclid(24) as u32, m)
    } else {
        let total = (h as i32 * 60 + m as i32 + delta * step).rem_euclid(24 * 60);
        ((total / 60) as u32, (total % 60) as u32)
    };
    format!("{h:02}:{m:02}")
}

/// Column geometry: hour cell on the left, minute cell on the right, separated by a colon.
fn time_columns(f: Frame) -> ((f32, f32), (f32, f32)) {
    let col_w = f.w * 0.4;
    ((f.x, col_w), (f.x + f.w - col_w, col_w))
}

pub fn paint_time(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    let style = style_of(p.node);
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let d = style.disabled;
    let body = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
    kit::fill_rounded(pixmap, body, 8.0, tone(palette::INPUT, d), 255, clip);
    let (h, m) = time_of(p.node);
    let ((hx, hw), (mx, mw)) = time_columns(f);
    let cy = f.y + f.h / 2.0;
    for (cx_col, cw, value) in [(hx, hw, format!("{h:02}")), (mx, mw, format!("{m:02}"))] {
        let cx = cx_col + cw / 2.0;
        draw_glyph(pixmap, "keyboard_arrow_up", Frame { x: cx - ICON / 2.0, y: f.y + 10.0 - ICON / 2.0, w: ICON, h: ICON, depth: f.depth }, tone(palette::ON_SURFACE_MUTED, d), p.clip);
        draw_glyph(pixmap, "keyboard_arrow_down", Frame { x: cx - ICON / 2.0, y: f.y + f.h - 10.0 - ICON / 2.0, w: ICON, h: ICON, depth: f.depth }, tone(palette::ON_SURFACE_MUTED, d), p.clip);
        let (tw, _) = text_size(&value, style.font_size + 6.0);
        label(pixmap, font, &value, cx - tw / 2.0, cy, style.font_size + 6.0, Weight::Medium, p.clip, tone(style.color.unwrap_or(palette::ON_SURFACE), d));
    }
    let (sw, _) = text_size(":", style.font_size + 6.0);
    label(pixmap, font, ":", f.x + f.w / 2.0 - sw / 2.0, cy, style.font_size + 6.0, Weight::Medium, p.clip, tone(palette::ON_SURFACE_MUTED, d));
}

/// A tap on a time picker's steppers: the top half of a column steps up, the bottom half down.
pub fn time_press(placed: &[Placed<'_>], x: f32, y: f32) -> Option<Option<(String, BTreeMap<String, String>)>> {
    let p = placed.iter().rev().find(|p| !p.thumb && p.node.kind == "TimePicker" && inside(p.frame, p.clip, x, y))?;
    if style_of(p.node).disabled {
        return None;
    }
    let ((hx, hw), (mx, mw)) = time_columns(p.frame);
    let hour_column = x >= hx && x < hx + hw;
    let minute_column = x >= mx && x < mx + mw;
    if !hour_column && !minute_column {
        return Some(None);
    }
    let up = y < p.frame.y + p.frame.h / 2.0;
    let value = stepped(p.node, hour_column, if up { 1 } else { -1 });
    let handler = p.node.events.get("onChanged").map(|b| b.handler.clone());
    Some(handler.map(|h| (h, BTreeMap::from([("value".to_string(), value)]))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumex_native::layout;

    #[test]
    fn calendar_math_matches_known_dates() {
        assert_eq!(weekday(2026, 12, 7), 1, "7 December 2026 is a Monday");
        assert_eq!(weekday(2024, 2, 29), 4, "29 February 2024 is a Thursday");
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2100, 2), 28);
        assert_eq!(parse_date("2026-02-30"), None);
        assert_eq!(parse_date("2026-12-07"), Some((2026, 12, 7)));
    }

    #[test]
    fn picking_a_day_reports_it_in_iso_form() {
        let root = UiNode::new("DatePicker")
            .prop("widgetId", PropValue::Str("due".into()))
            .prop("value", PropValue::Str("2026-03-01".into()))
            .event("onDateChanged", "setDue");
        let placed = layout(&root, 300.0, 300.0);
        let field = placed[0].frame;
        assert_eq!(press(&placed, field.x + 5.0, field.y + 5.0), Some(None));
        let pop = popup(field);
        // March 2026 starts on a Sunday, so day 1 is the first cell.
        let (gx, gy) = grid_origin(pop);
        let outcome = press(&placed, gx + 5.0, gy + 5.0).expect("consumed").expect("change");
        assert_eq!(outcome.1["value"], "2026-03-01");
        assert_eq!(outcome.0, "setDue");
    }

    #[test]
    fn days_outside_the_limits_do_not_report_a_change() {
        let root = UiNode::new("DatePicker")
            .prop("widgetId", PropValue::Str("due2".into()))
            .prop("value", PropValue::Str("2026-03-10".into()))
            .prop("firstDate", PropValue::Str("2026-03-05".into()))
            .event("onDateChanged", "setDue");
        let placed = layout(&root, 300.0, 300.0);
        let field = placed[0].frame;
        press(&placed, field.x + 5.0, field.y + 5.0);
        let pop = popup(field);
        let (gx, gy) = grid_origin(pop);
        // Day 1 is before firstDate: consumed, no change.
        assert_eq!(press(&placed, gx + 5.0, gy + 5.0), Some(None));
    }

    #[test]
    fn time_steppers_wrap_and_report_hh_mm() {
        let root = UiNode::new("TimePicker").prop("value", PropValue::Str("23:59".into())).event("onChanged", "setTime");
        assert_eq!(stepped(&root, false, 1), "00:00");
        assert_eq!(stepped(&root, true, 1), "00:59");
        let stepped_by_five = UiNode::new("TimePicker").prop("value", PropValue::Str("10:00".into())).prop("minuteStep", PropValue::Int(5));
        assert_eq!(stepped(&stepped_by_five, false, 1), "10:05");
        assert_eq!(parse_time("09:30"), Some((9, 30)));
        assert_eq!(parse_time("25:00"), None);
    }
}
