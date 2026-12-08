//! Flutter-style controls drawn natively: `Switch`, `Radio`, `Chip`, `Slider`,
//! `LinearProgressIndicator`, `ListTile` and `AppBar`.
//!
//! Each takes Flutter's main properties (`value`, `groupValue`, `selected`, `min`, `max`,
//! `leading`, `trailing`, `subtitle`, `icon`, `color`, ...). Value controls report a change to
//! their `onChanged` handler (`onSelected` for `Chip`) with the new value in the payload key
//! `value`: `"true"`/`"false"` for switches and chips, the radio's own value, or the slider's
//! number as text. Taps without a change handler fall back to `onTap`.

use super::*;

mod containers;
mod media;
mod navigation;
mod dropdown;
mod datetime;
mod controls;
mod sheet;
mod range;
mod toggle;
mod stepper;
mod rail;
mod autocomplete;
mod avatar;
mod table;
mod datatable;
pub use autocomplete::{paint_list as paint_autocomplete_list, tap as autocomplete_tap};

pub use sheet::{overlay_card, paint_sheet, place_sheet};

pub use controls::{paint_segmented, paint_tile, place_tile, segment_at, segmented_measure, segmented_press, tile_measure, tile_press};

pub use datetime::{measure as date_measure, paint as paint_date_picker, paint_time as paint_time_picker, press as date_press, time_measure, time_press};
mod formfield;

pub use formfield::paint as paint_text_form_field;

pub use dropdown::press as dropdown_press;

pub use table::{first_baseline, measure as table_measure, paint_grid as paint_table_grid, place as place_table};

pub use datatable::{paint as paint_data_table, place as place_data_table, press as data_table_press};

pub use navigation::{destination_at, destinations, nav_measure, paint_navigation_bar, paint_snack_bar, paint_tabs, selected_tab, snack_action_rect, snack_measure, tab_at, tabs_measure};

pub use containers::{dialog_barrier_dismissible, dialog_card, drawer_scrim_hit, paint_alert_dialog, paint_scaffold, place_alert_dialog, place_scaffold};
pub use media::set_asset_root;

/// Kinds drawn by this module.
pub const WIDGET_KINDS: &[&str] = &[
    "Switch",
    "Radio",
    "Chip",
    "Slider",
    "LinearProgressIndicator",
    "ListTile",
    "AppBar",
    "IconButton",
    "Badge",
    "CircularProgressIndicator",
    "Scaffold",
    "AlertDialog",
    "Image",
    "Tabs",
    "SnackBar",
    "RangeSlider",
    "ToggleButtons",
    "Stepper",
    "NavigationRail",
    "Autocomplete",
    "CircleAvatar",
    "Table",
    "DataTable",
    "DropdownMenu",
    "MenuAnchor",
    "TextFormField",
    "TabBar",
    "NavigationBar",
    "DatePicker",
    "TimePicker",
    "SegmentedButton",
    "ExpansionTile",
    "SearchBar",
    "BottomSheet",
];

const SWITCH_W: f32 = 36.0;
const SWITCH_H: f32 = 20.0;
const RADIO_D: f32 = 20.0;
const LABEL_GAP: f32 = 8.0;
const CHIP_H: f32 = 32.0;
const CHIP_PAD: f32 = 12.0;
const SLIDER_W: f32 = 200.0;
const SLIDER_H: f32 = 32.0;
const SLIDER_TRACK: f32 = 4.0;
const SLIDER_THUMB: f32 = 20.0;
const LINEAR_W: f32 = 200.0;
const LINEAR_H: f32 = 4.0;
const TILE_H: f32 = 48.0;
const TILE_SUBTITLE_H: f32 = 64.0;
const TILE_PAD: f32 = 16.0;
const TILE_ICON: f32 = 24.0;
const APP_BAR_H: f32 = 56.0;
const APP_BAR_PAD: f32 = 16.0;
const APP_BAR_TITLE_SIZE: f32 = 20.0;
const CHIP_ICON: f32 = 18.0;
const ICON_BUTTON: f32 = 40.0;
const ICON_BUTTON_GLYPH: f32 = 24.0;
const BADGE_MIN: f32 = 16.0;
const BADGE_PAD: f32 = 4.0;
const BADGE_FILL: Rgb = (179, 38, 30);
const RING_D: f32 = 40.0;
const RING_STROKE: f32 = 4.0;
const RING_STEP_DEG: f32 = 6.0;

pub fn is_widget(kind: &str) -> bool {
    WIDGET_KINDS.contains(&kind)
}

fn is_value_control(kind: &str) -> bool {
    matches!(kind, "Switch" | "Radio" | "Chip" | "Slider" | "RangeSlider" | "ToggleButtons" | "Stepper" | "NavigationRail" | "Tabs" | "TabBar" | "Checkbox" | "NavigationBar" | "SegmentedButton" | "ExpansionTile" | "DataTable")
}

/// A boolean prop: `true`/`false` as a bool or as the text bound from the store.
fn on(node: &UiNode, key: &str) -> bool {
    match node.props.get(key) {
        Some(PropValue::Bool(b)) => *b,
        Some(PropValue::Str(s)) => s == "true",
        _ => false,
    }
}

/// A numeric prop, whether it arrived as a number or as bound text.
fn num(value: Option<&PropValue>) -> Option<f32> {
    match value? {
        PropValue::Int(i) => Some(*i as f32),
        PropValue::Float(f) => Some(*f as f32),
        PropValue::Str(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn text_of<'a>(node: &'a UiNode, key: &str) -> Option<&'a str> {
    text_prop(node.props.get(key)).filter(|s| !s.is_empty())
}

fn handler_of(node: &UiNode, event: &str) -> Option<String> {
    node.events.get(event).map(|binding| binding.handler.clone())
}

/// Whether a radio is the selected one of its group: its `value` equals the `groupValue`.
fn radio_selected(node: &UiNode) -> bool {
    match (text_of(node, "value"), text_of(node, "groupValue")) {
        (Some(value), Some(group)) => value == group,
        _ => false,
    }
}

/// Slider range and current value: `min` (0), `max` (1), `value` (min).
fn slider_range(node: &UiNode) -> (f32, f32, f32) {
    let min = num(node.props.get("min")).unwrap_or(0.0);
    let max = num(node.props.get("max")).unwrap_or(1.0);
    let value = num(node.props.get("value")).unwrap_or(min).clamp(min.min(max), min.max(max));
    (min, max, value)
}

/// Snaps a slider value to its `divisions` steps when the node sets some.
fn snap(node: &UiNode, min: f32, max: f32, value: f32) -> f32 {
    match num(node.props.get("divisions")) {
        Some(divisions) if divisions >= 1.0 && max > min => {
            let step = (max - min) / divisions;
            (min + ((value - min) / step).round() * step).clamp(min, max)
        }
        _ => value,
    }
}

/// Horizontal extent of a slider's thumb centres, inside its frame.
fn slider_span(frame: Frame) -> (f32, f32) {
    (frame.x + SLIDER_THUMB / 2.0, frame.x + frame.w - SLIDER_THUMB / 2.0)
}

/// Size of a widget before its `width`/`height` props apply.
pub fn measure(node: &UiNode, style: &Style, avail_w: f32) -> (f32, f32) {
    let (text_w, text_h) = text_size(label_of(node), style.font_size);
    let gap = |w: f32| if label_of(node).is_empty() { 0.0 } else { LABEL_GAP + w };
    match node.kind.as_str() {
        "Switch" => (SWITCH_W + gap(text_w), SWITCH_H.max(text_h)),
        "Radio" => (RADIO_D + gap(text_w), RADIO_D.max(text_h)),
        "Chip" => {
            let checkmark = on(node, "selected") && text_prop(node.props.get("variant")) == Some("filter") && flag(node, "showCheckmark", true);
            let icon_w = if text_of(node, "icon").is_some() || checkmark { CHIP_ICON + ICON_GAP * 2.0 } else { 0.0 };
            let delete_w = if chip_deletable(node) { CHIP_ICON + ICON_GAP * 2.0 } else { 0.0 };
            let (size, _, _) = slot_text(node, "label", style.font_size, style.weight, None);
            let text_w = text_size(label_of(node), size).0;
            (text_w + icon_w + delete_w + CHIP_PAD * 2.0, CHIP_H)
        }
        "Slider" => (SLIDER_W, SLIDER_H),
        "LinearProgressIndicator" => (LINEAR_W, LINEAR_H),
        "ListTile" => (avail_w, tile_height(node)),
        "AppBar" => (avail_w, num(node.props.get("toolbarHeight")).filter(|h| *h > 0.0).unwrap_or(APP_BAR_H)),
        "IconButton" => (ICON_BUTTON, ICON_BUTTON),
        "Badge" => {
            let text = count_text(node);
            if !badge_visible(node, &text) {
                return (0.0, 0.0);
            }
            let (tw, th) = text_size(&text, style.font_size);
            ((tw + BADGE_PAD * 2.0).max(BADGE_MIN), BADGE_MIN.max(th))
        }
        "CircularProgressIndicator" => (RING_D, RING_D),
        "Scaffold" | "AlertDialog" => (avail_w, 0.0),
        "Image" => media::measure(node),
        "Tabs" | "TabBar" => tabs_measure(avail_w),
        "NavigationBar" => nav_measure(avail_w),
        "DatePicker" => date_measure(node, avail_w),
        "BottomSheet" => (avail_w, 0.0),
        "TimePicker" => time_measure(),
        "DropdownMenu" | "MenuAnchor" => dropdown::measure(node, avail_w),
        "TextFormField" | "SearchBar" | "Autocomplete" => formfield::measure(node, avail_w),
        "SegmentedButton" => segmented_measure(node, avail_w),
        "ExpansionTile" => tile_measure(node, avail_w),
        "SnackBar" => snack_measure(avail_w),
        "RangeSlider" => (SLIDER_W, SLIDER_H),
        "ToggleButtons" => toggle::measure(node, avail_w),
        "Stepper" => stepper::measure(node, avail_w),
        "CircleAvatar" => avatar::measure(node),
        "DataTable" => datatable::measure(node, avail_w),
        "NavigationRail" => rail::measure(node),
        _ => (text_w, text_h),
    }
}

/// Draws a text run vertically centred on `cy`.
fn label(pixmap: &mut Pixmap, font: &fontdue::Font, text: &str, x: f32, cy: f32, size: f32, weight: Weight, clip: Clip, color: Rgb) {
    if text.is_empty() {
        return;
    }
    let font = kit::font_for(weight).unwrap_or(font);
    glyphs(pixmap, font, text, x, cy + size * 0.36, size, clip, color);
}

/// The first of `keys` that the node sets to a colour (Flutter's per-control colour props).
/// A chip with a delete button: an `onDeleted` handler (or an explicit `deleteIcon`).
fn chip_deletable(node: &UiNode) -> bool {
    handler_of(node, "onDeleted").is_some() || text_of(node, "deleteIcon").is_some()
}

/// ListTile height: Material 3 one/two/three-line heights, 8px shorter when `dense`.
pub(crate) fn tile_height(node: &UiNode) -> f32 {
    let base = if on(node, "isThreeLine") { 88.0 } else if text_of(node, "subtitle").is_some() { TILE_SUBTITLE_H } else { TILE_H };
    let base = if on(node, "dense") { base - 8.0 } else { base };
    (base + density(node).1).max(0.0)
}

pub(crate) fn color_of(node: &UiNode, keys: &[&str]) -> Option<Rgb> {
    keys.iter().find_map(|k| node.props.get(*k).and_then(rgb_of))
}

/// Greys a colour when its widget is disabled.
fn tone(color: Rgb, disabled: bool) -> Rgb {
    if disabled { kit::mix(color, palette::SURFACE, 0.5) } else { color }
}

/// Paints a widget's own content (its shapes, icons and text). Fills and shadows come from the
/// generic paint path.
pub fn paint(pixmap: &mut Pixmap, p: &Placed<'_>, font: &fontdue::Font) {
    match p.node.kind.as_str() {
        "Scaffold" => return paint_scaffold(pixmap, p),
        "AlertDialog" => return paint_alert_dialog(pixmap, p, font),
        "Image" => return media::paint(pixmap, p),
        "Tabs" | "TabBar" => return paint_tabs(pixmap, p, font),
        "NavigationBar" => return paint_navigation_bar(pixmap, p, font),
        "DatePicker" => return paint_date_picker(pixmap, p, font),
        "SegmentedButton" => return paint_segmented(pixmap, p, font),
        "BottomSheet" => return paint_sheet(pixmap, p),
        "ExpansionTile" => return paint_tile(pixmap, p, font),
        "RangeSlider" => return range::paint_range(pixmap, p),
        "ToggleButtons" => return toggle::paint(pixmap, p, font),
        "Stepper" => return stepper::paint(pixmap, p, font),
        "CircleAvatar" => return avatar::paint(pixmap, p, font),
        "NavigationRail" => return rail::paint(pixmap, p, font),
        "Table" => return paint_table_grid(pixmap, p),
        "DataTable" => return paint_data_table(pixmap, p, font),
        "TimePicker" => return paint_time_picker(pixmap, p, font),
        "DropdownMenu" | "MenuAnchor" => return dropdown::paint(pixmap, p, font),
        "SnackBar" => return paint_snack_bar(pixmap, p, font),
        _ => {}
    }
    let style = style_of(p.node);
    let node = p.node;
    let f = p.frame;
    let clip = clip_rect(p.clip);
    let cy = f.y + f.h / 2.0;
    let d = style.disabled;
    let text_color = tone(style.color.unwrap_or(palette::ON_SURFACE), d);
    match node.kind.as_str() {
        "Switch" => {
            let checked = on(node, "value");
            let track = Bounds { x: f.x, y: cy - SWITCH_H / 2.0, w: SWITCH_W, h: SWITCH_H };
            // Flutter's colours: `activeTrackColor`/`inactiveTrackColor` (or `trackColor`, or the older
            // `activeColor`), `activeThumbColor`/`inactiveThumbColor` (or `thumbColor`), `trackOutlineColor`.
            let fill = if checked {
                color_of(node, &["activeTrackColor", "trackColor", "activeColor"]).unwrap_or(palette::PRIMARY)
            } else {
                color_of(node, &["inactiveTrackColor", "trackColor"]).unwrap_or(palette::SURFACE_HIGH)
            };
            kit::fill_rounded(pixmap, track, SWITCH_H / 2.0, tone(fill, d), 255, clip);
            if !checked {
                let outline = color_of(node, &["trackOutlineColor"]).unwrap_or(palette::OUTLINE);
                kit::stroke_rounded(pixmap, track, SWITCH_H / 2.0, 2.0, tone(outline, d), clip);
            }
            let icon = text_of(node, "thumbIcon");
            let (thumb, thumb_color) = if checked {
                (18.0, color_of(node, &["activeThumbColor", "thumbColor"]).unwrap_or(palette::ON_PRIMARY))
            } else {
                // An off thumb with an icon is drawn full size, as Material 3 does.
                (if icon.is_some() { 18.0 } else { 14.0 }, color_of(node, &["inactiveThumbColor", "thumbColor"]).unwrap_or(palette::ON_SURFACE_MUTED))
            };
            let cx = if checked { track.x + SWITCH_W - 10.0 } else { track.x + 10.0 };
            let dot = Bounds { x: cx - thumb / 2.0, y: cy - thumb / 2.0, w: thumb, h: thumb };
            kit::fill_rounded(pixmap, dot, thumb / 2.0, tone(thumb_color, d), 255, clip);
            if let Some(icon) = icon {
                let glyph = Frame { x: cx - 7.0, y: cy - 7.0, w: 14.0, h: 14.0, depth: f.depth };
                draw_glyph(pixmap, icon, glyph, tone(fill, d), p.clip);
            }
            label(pixmap, font, label_of(node), f.x + SWITCH_W + LABEL_GAP, cy, style.font_size, style.weight, p.clip, text_color);
        }
        "Radio" => {
            let selected = radio_selected(node);
            let ring = Bounds { x: f.x, y: cy - RADIO_D / 2.0, w: RADIO_D, h: RADIO_D };
            let active = color_of(node, &["activeColor", "fillColor"]).unwrap_or(palette::PRIMARY);
            let ring_color = if selected { active } else { color_of(node, &["inactiveColor"]).unwrap_or(palette::OUTLINE) };
            kit::stroke_rounded(pixmap, ring, RADIO_D / 2.0, 2.0, tone(ring_color, d), clip);
            if selected {
                let dot = Bounds { x: f.x + 5.0, y: cy - 5.0, w: 10.0, h: 10.0 };
                kit::fill_rounded(pixmap, dot, 5.0, tone(active, d), 255, clip);
            }
            label(pixmap, font, label_of(node), f.x + RADIO_D + LABEL_GAP, cy, style.font_size, style.weight, p.clip, text_color);
        }
        "Chip" => {
            let selected = on(node, "selected");
            let body = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
            let fill = if d {
                color_of(node, &["disabledColor"]).unwrap_or(palette::SURFACE_HIGH)
            } else if selected {
                color_of(node, &["selectedColor"]).unwrap_or_else(|| kit::mix(palette::PRIMARY, palette::SURFACE, 0.75))
            } else {
                style.background.unwrap_or(palette::SURFACE_HIGH)
            };
            let radius = length(node.props.get("borderRadius")).unwrap_or(f.h / 2.0);
            kit::fill_rounded(pixmap, body, radius, tone(fill, d), 255, clip);
            if !selected && style.border.is_none() {
                kit::stroke_rounded(pixmap, body, radius, 1.0, tone(palette::OUTLINE, d), clip);
            }
            let mut x = f.x + CHIP_PAD;
            // A selected filter chip shows a check mark before its label (`showCheckmark`, default on).
            let checkmark = selected && style.variant == "filter" && flag(node, "showCheckmark", true) && text_of(node, "icon").is_none();
            if checkmark {
                let icon_frame = Frame { x, y: cy - CHIP_ICON / 2.0, w: CHIP_ICON, h: CHIP_ICON, depth: f.depth };
                draw_glyph(pixmap, "check", icon_frame, color_of(node, &["checkmarkColor"]).unwrap_or(text_color), p.clip);
                x += CHIP_ICON + ICON_GAP * 2.0;
            }
            if let Some(icon) = text_of(node, "icon") {
                let icon_frame = Frame { x, y: cy - CHIP_ICON / 2.0, w: CHIP_ICON, h: CHIP_ICON, depth: f.depth };
                draw_glyph(pixmap, icon, icon_frame, text_color, p.clip);
                x += CHIP_ICON + ICON_GAP * 2.0;
            }
            let (size, weight, label_rgb) = slot_text(node, "label", style.font_size, style.weight, None);
            let label_color = label_rgb.map(|c| tone(c, d)).unwrap_or(text_color);
            label(pixmap, font, label_of(node), x, cy, size, weight, p.clip, label_color);
            if chip_deletable(node) {
                let icon = text_of(node, "deleteIcon").unwrap_or("cancel");
                let icon_frame = Frame { x: f.x + f.w - CHIP_PAD - CHIP_ICON, y: cy - CHIP_ICON / 2.0, w: CHIP_ICON, h: CHIP_ICON, depth: f.depth };
                let color = color_of(node, &["deleteIconColor"]).map(|c| tone(c, d)).unwrap_or(text_color);
                draw_glyph(pixmap, icon, icon_frame, color, p.clip);
            }
        }
        "Slider" => {
            let (min, max, value) = slider_range(node);
            let t = if max > min { (value - min) / (max - min) } else { 0.0 };
            let (x0, x1) = slider_span(f);
            let track_y = cy - SLIDER_TRACK / 2.0;
            let full = Bounds { x: x0, y: track_y, w: (x1 - x0).max(0.0), h: SLIDER_TRACK };
            let active_color = color_of(node, &["activeColor"]).or(style.color).unwrap_or(palette::PRIMARY);
            let inactive = color_of(node, &["inactiveColor"]).unwrap_or(palette::SURFACE_HIGH);
            kit::fill_rounded(pixmap, full, SLIDER_TRACK / 2.0, tone(inactive, d), 255, clip);
            // `secondaryTrackValue` (a buffered amount, say) shows between the value and the end.
            if let Some(secondary) = num(node.props.get("secondaryTrackValue")) {
                let s = if max > min { ((secondary - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
                let w = ((x1 - x0) * s).max(0.0);
                if w > 0.0 {
                    let color = color_of(node, &["secondaryActiveColor"]).unwrap_or_else(|| kit::mix(active_color, inactive, 0.6));
                    kit::fill_rounded(pixmap, Bounds { x: x0, y: track_y, w, h: SLIDER_TRACK }, SLIDER_TRACK / 2.0, tone(color, d), 255, clip);
                }
            }
            let active_w = ((x1 - x0) * t).max(0.0);
            if active_w > 0.0 {
                let active = Bounds { x: x0, y: track_y, w: active_w, h: SLIDER_TRACK };
                kit::fill_rounded(pixmap, active, SLIDER_TRACK / 2.0, tone(active_color, d), 255, clip);
            }
            let cx = x0 + (x1 - x0) * t;
            let thumb = Bounds { x: cx - SLIDER_THUMB / 2.0, y: cy - SLIDER_THUMB / 2.0, w: SLIDER_THUMB, h: SLIDER_THUMB };
            let thumb_color = color_of(node, &["thumbColor"]).unwrap_or(active_color);
            kit::fill_rounded(pixmap, thumb, SLIDER_THUMB / 2.0, tone(thumb_color, d), 255, clip);
        }
        "LinearProgressIndicator" => {
            let track = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
            let track_color = style.background.unwrap_or(palette::SURFACE_HIGH);
            kit::fill_rounded(pixmap, track, f.h / 2.0, track_color, 255, clip);
            // Without a `value` the bar is indeterminate: a fixed segment is shown.
            let fraction = num(node.props.get("value")).map(|v| v.clamp(0.0, 1.0)).unwrap_or(0.3);
            let bar_w = (f.w * fraction).max(0.0);
            if bar_w > 0.0 {
                let bar = Bounds { x: f.x, y: f.y, w: bar_w, h: f.h };
                let color = color_of(node, &["valueColor"]).or(style.color).unwrap_or(palette::PRIMARY);
                kit::fill_rounded(pixmap, bar, f.h / 2.0, tone(color, d), 255, clip);
            }
        }
        "ListTile" => {
            let selected = on(node, "selected");
            let fill = if selected { color_of(node, &["selectedTileColor"]).or(Some(kit::mix(palette::PRIMARY, palette::SURFACE, 0.85))) } else { color_of(node, &["tileColor"]) };
            if let Some(fill) = fill {
                let body = Bounds { x: f.x, y: f.y, w: f.w, h: f.h };
                kit::fill_rounded(pixmap, body, 0.0, tone(fill, d), 255, clip);
            }
            // Flutter: `selectedColor` wins while selected, then `textColor`/`iconColor`.
            let selected_color = if selected { color_of(node, &["selectedColor"]) } else { None };
            let text_color = selected_color.or(color_of(node, &["textColor"])).map(|c| tone(c, d)).unwrap_or(text_color);
            let icon_color = selected_color.or(color_of(node, &["iconColor"])).map(|c| tone(c, d)).unwrap_or(text_color);
            let dense = on(node, "dense");
            let (title_size, title_weight, title_rgb) = slot_text(node, "title", if dense { style.font_size.min(13.0) } else { style.font_size }, style.weight, None);
            let title_color = title_rgb.filter(|_| selected_color.is_none()).map(|c| tone(c, d)).unwrap_or(text_color);
            let (sub_size, sub_weight, sub_rgb) = slot_text(node, "subtitle", if dense { 11.0 } else { 12.0 }, Weight::Regular, None);
            let mut x = f.x + TILE_PAD;
            if let Some(icon) = text_of(node, "leading") {
                let icon_frame = Frame { x, y: cy - TILE_ICON / 2.0, w: TILE_ICON, h: TILE_ICON, depth: f.depth };
                draw_glyph(pixmap, icon, icon_frame, icon_color, p.clip);
                x += TILE_ICON + TILE_PAD;
            }
            match text_of(node, "subtitle") {
                Some(subtitle) => {
                    let gap = if on(node, "isThreeLine") { 14.0 } else { 10.0 };
                    let sub_color = sub_rgb.or(color_of(node, &["textColor"])).map(|c| tone(c, d)).unwrap_or(tone(palette::ON_SURFACE_MUTED, d));
                    label(pixmap, font, label_of(node), x, cy - gap + 1.0, title_size, title_weight, p.clip, title_color);
                    label(pixmap, font, subtitle, x, cy + gap + 1.0, sub_size, sub_weight, p.clip, sub_color);
                }
                None => label(pixmap, font, label_of(node), x, cy, title_size, title_weight, p.clip, title_color),
            }
            if let Some(icon) = text_of(node, "trailing") {
                let icon_frame = Frame { x: f.x + f.w - TILE_PAD - TILE_ICON, y: cy - TILE_ICON / 2.0, w: TILE_ICON, h: TILE_ICON, depth: f.depth };
                draw_glyph(pixmap, icon, icon_frame, icon_color, p.clip);
            }
        }
        "AppBar" => {
            // The toolbar sits below the top inset; the rest of the bar is the inset itself.
            let top = top_inset_at(f.y);
            let cy = f.y + top + (f.h - top) / 2.0;
            let title = label_of(node);
            let fg = color_of(node, &["foregroundColor"]).map(|c| tone(c, d));
            let icon_color = fg.unwrap_or(text_color);
            let (size, weight, title_rgb) = slot_text(node, "title", APP_BAR_TITLE_SIZE, Weight::Medium, None);
            let title_color = title_rgb.map(|c| tone(c, d)).or(fg).unwrap_or(text_color);
            let title_w = text_width(font, title, size);
            // Flutter: the leading widget gets a `leadingWidth` (56) box with its icon centred, and the
            // title starts `titleSpacing` (16) after it, or from the edge without one.
            let spacing = num(node.props.get("titleSpacing")).unwrap_or(APP_BAR_PAD);
            let mut x = f.x + spacing;
            if let Some(icon) = text_of(node, "leading") {
                let lead_w = num(node.props.get("leadingWidth")).unwrap_or(APP_BAR_H);
                let icon_frame = Frame { x: f.x + (lead_w - TILE_ICON) / 2.0, y: cy - TILE_ICON / 2.0, w: TILE_ICON, h: TILE_ICON, depth: f.depth };
                draw_glyph(pixmap, icon, icon_frame, icon_color, p.clip);
                x = f.x + lead_w + spacing;
            }
            // `centerTitle: true` centres the title; otherwise it follows the leading icon.
            let title_x = if on(node, "centerTitle") { f.x + (f.w - title_w) / 2.0 } else { x };
            label(pixmap, font, title, title_x, cy, size, weight, p.clip, title_color);
        }
        "IconButton" => {
            let name = if on(node, "isSelected") { text_of(node, "selectedIcon").or(text_of(node, "icon")) } else { text_of(node, "icon") };
            if let Some(name) = name {
                let size = num(node.props.get("iconSize")).unwrap_or(ICON_BUTTON_GLYPH);
                let glyph = Frame { x: f.x + (f.w - size) / 2.0, y: f.y + (f.h - size) / 2.0, w: size, h: size, depth: f.depth };
                let color = tone(style.color.unwrap_or(palette::ON_SURFACE), d);
                draw_glyph(pixmap, name, glyph, color, p.clip);
            }
        }
        "Badge" => {
            let text = count_text(node);
            if !badge_visible(node, &text) {
                return;
            }
            let fill = node.props.get("backgroundColor").and_then(rgb_of).or(style.background).unwrap_or(BADGE_FILL);
            // A badge keeps its own height, centred in the frame its parent gives it.
            let h = f.h.min(BADGE_MIN.max(text_size(&text, style.font_size).1));
            let body = Bounds { x: f.x, y: f.y + (f.h - h) / 2.0, w: f.w, h };
            kit::fill_rounded(pixmap, body, h / 2.0, tone(fill, d), 255, clip);
            let text_color_badge = color_of(node, &["textColor"]).or(style.color).unwrap_or((255, 255, 255));
            let (tw, _) = text_size(&text, style.font_size);
            label(pixmap, font, &text, f.x + (f.w - tw) / 2.0, body.y + h / 2.0, style.font_size, style.weight, p.clip, tone(text_color_badge, d));
        }
        "CircularProgressIndicator" => {
            let stroke = num(node.props.get("strokeWidth")).unwrap_or(RING_STROKE);
            let radius = (f.w.min(f.h) - stroke) / 2.0;
            let (cx, cy_ring) = (f.x + f.w / 2.0, f.y + f.h / 2.0);
            let track = node.props.get("backgroundColor").and_then(|v| rgb_of(v)).unwrap_or(palette::SURFACE_HIGH);
            let ring: Vec<(f32, f32)> = (0..=360).step_by(RING_STEP_DEG as usize).map(|deg| arc_point(cx, cy_ring, radius, deg as f32)).collect();
            kit::stroke_polyline(pixmap, &ring, stroke, tone(track, d), clip);
            // `value` (0..1) sweeps a clockwise arc from 12 o clock; without it a quarter arc is shown.
            let fraction = num(node.props.get("value")).map(|v| v.clamp(0.0, 1.0)).unwrap_or(0.25);
            let sweep = fraction * 360.0;
            let steps = (sweep / RING_STEP_DEG).ceil().max(1.0) as usize;
            let arc: Vec<(f32, f32)> = (0..=steps).map(|i| arc_point(cx, cy_ring, radius, (sweep * i as f32 / steps as f32).min(sweep))).collect();
            if sweep > 0.0 {
                let color = color_of(node, &["valueColor"]).or(style.color).unwrap_or(palette::PRIMARY);
                kit::stroke_polyline(pixmap, &arc, stroke, tone(color, d), clip);
            }
        }
        _ => {}
    }
}

/// Text of a numeric or text `count`-style prop.
fn count_text(node: &UiNode) -> String {
    match node.props.get("count") {
        Some(PropValue::Int(i)) => i.to_string(),
        Some(PropValue::Float(f)) => (*f as i64).to_string(),
        Some(PropValue::Str(s)) => s.clone(),
        _ => String::new(),
    }
}

/// A badge shows when it has text and `isLabelVisible` is not false.
fn badge_visible(node: &UiNode, text: &str) -> bool {
    let label_visible = !matches!(node.props.get("isLabelVisible"), Some(PropValue::Bool(false)));
    label_visible && !text.is_empty()
}

/// A colour prop as RGB, whether it is a named colour or a hex literal.
fn rgb_of(value: &PropValue) -> Option<Rgb> {
    match value {
        PropValue::Color(c) => Some((c.r, c.g, c.b)),
        PropValue::Str(name) => crate::lumex_ui_library::material_color_rgb(name),
        _ => None,
    }
}

/// Point on a circle at `deg` degrees clockwise from 12 o clock.
fn arc_point(cx: f32, cy: f32, r: f32, deg: f32) -> (f32, f32) {
    let a = (deg - 90.0).to_radians();
    (cx + r * a.cos(), cy + r * a.sin())
}

/// The event a tap on a value control produces, as `(handler, payload)`. Returns `None` when the
/// topmost node is not a value control, or it has no change handler for the tap.
pub fn value_event(placed: &[Placed<'_>], x: f32, y: f32) -> Option<(String, BTreeMap<String, String>)> {
    // A tap inside a `CupertinoPicker` selects the item it lands on.
    let picker = placed.iter().rev().find(|p| {
        let f = p.frame;
        !p.thumb && is_variant(p.node, "picker") && x >= f.x && x < f.x + f.w && y >= f.y && y < f.y + f.h
    });
    if let Some(p) = picker {
        let index = picker_item_at(p, y)?;
        let handler = handler_of(p.node, "onSelectedItemChanged")?;
        return Some((handler, BTreeMap::from([("value".to_string(), index.to_string())])));
    }
    let p = topmost_at(placed, x, y)?;
    if p.thumb || !is_value_control(&p.node.kind) {
        return None;
    }
    let node = p.node;
    if style_of(node).disabled {
        return None;
    }
    if node.kind == "SegmentedButton" {
        return segmented_press(node, p.frame, x);
    }
    if node.kind == "ExpansionTile" {
        return tile_press(node, p.frame, y);
    }
    if node.kind == "RangeSlider" {
        return range::press(node, p.frame, x);
    }
    if node.kind == "ToggleButtons" {
        return toggle::press(node, p.frame, x);
    }
    if node.kind == "Stepper" {
        return stepper::press(node, p.frame, x);
    }
    if node.kind == "NavigationRail" {
        return rail::press(node, p.frame, y);
    }
    if node.kind == "DataTable" {
        return data_table_press(node, p.frame, x, y);
    }
    let (handler, next) = match node.kind.as_str() {
        "Switch" => (handler_of(node, "onChanged")?, (!on(node, "value")).to_string()),
        "Chip" if chip_deletable(node) && x >= p.frame.x + p.frame.w - CHIP_PAD - CHIP_ICON - ICON_GAP => {
            return Some((handler_of(node, "onDeleted")?, BTreeMap::new()));
        }
        "Chip" => (
            handler_of(node, "onSelected").or_else(|| handler_of(node, "onChanged"))?,
            (!on(node, "selected")).to_string(),
        ),
        "Radio" => {
            if radio_selected(node) {
                return None;
            }
            (handler_of(node, "onChanged")?, text_of(node, "value")?.to_string())
        }
        "Checkbox" => (handler_of(node, "onChanged")?, (!(on(node, "checked") || on(node, "value"))).to_string()),
        "NavigationBar" => {
            let index = destination_at(node, p.frame, x)?;
            if index == selected_tab(node) {
                return None;
            }
            (handler_of(node, "onDestinationSelected")?, index.to_string())
        }
        "Tabs" | "TabBar" => {
            let index = tab_at(node, p.frame, x)?;
            if index == selected_tab(node) {
                return None;
            }
            (handler_of(node, "onChanged")?, index.to_string())
        }
        "Slider" => {
            let (min, max, _) = slider_range(node);
            let (x0, x1) = slider_span(p.frame);
            let t = if x1 > x0 { ((x - x0) / (x1 - x0)).clamp(0.0, 1.0) } else { 0.0 };
            let value = snap(node, min, max, min + t * (max - min));
            (handler_of(node, "onChanged")?, value.to_string())
        }
        _ => return None,
    };
    Some((handler, BTreeMap::from([("value".to_string(), next)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The value event a tap at the centre of the first `kind` node produces, after laying out `root`.
    fn tap_kind(root: &UiNode, kind: &str, at_fraction: f32) -> Option<(String, String)> {
        let placed = layout(root, 400.0, 300.0);
        let p = placed.iter().find(|p| p.node.kind == kind).expect("widget laid out");
        let x = p.frame.x + p.frame.w * at_fraction;
        let y = p.frame.y + p.frame.h / 2.0;
        value_event(&placed, x, y).map(|(handler, payload)| (handler, payload["value"].clone()))
    }

    #[test]
    fn switch_reports_the_toggled_value() {
        let on = UiNode::new("Switch").with_label("Wi-Fi").prop("value", PropValue::Bool(true)).event("onChanged", "setWifi");
        assert_eq!(tap_kind(&on, "Switch", 0.1), Some(("setWifi".to_string(), "false".to_string())));
        let off = UiNode::new("Switch").with_label("Wi-Fi").prop("value", PropValue::Str("false".into())).event("onChanged", "setWifi");
        assert_eq!(tap_kind(&off, "Switch", 0.1), Some(("setWifi".to_string(), "true".to_string())));
    }

    #[test]
    fn switch_without_change_handler_has_no_value_event() {
        let root = UiNode::new("Switch").with_label("Wi-Fi").event("onTap", "tapped");
        assert_eq!(tap_kind(&root, "Switch", 0.1), None);
    }

    #[test]
    fn radio_reports_its_value_only_when_not_selected() {
        let unselected = UiNode::new("Radio")
            .with_label("Small")
            .prop("value", PropValue::Str("s".into()))
            .prop("groupValue", PropValue::Str("m".into()))
            .event("onChanged", "pick");
        assert_eq!(tap_kind(&unselected, "Radio", 0.1), Some(("pick".to_string(), "s".to_string())));
        let selected = UiNode::new("Radio")
            .with_label("Small")
            .prop("value", PropValue::Str("s".into()))
            .prop("groupValue", PropValue::Str("s".into()))
            .event("onChanged", "pick");
        assert_eq!(tap_kind(&selected, "Radio", 0.1), None);
    }

    #[test]
    fn a_tap_on_a_chips_delete_icon_fires_on_deleted() {
        let chip = UiNode::new("Chip").with_label("Tag").event("onSelected", "pick").event("onDeleted", "remove");
        let placed = layout(&chip, 400.0, 300.0);
        let f = placed.iter().find(|p| p.node.kind == "Chip").expect("chip").frame;
        let near_end = value_event(&placed, f.x + f.w - 4.0, f.y + f.h / 2.0).map(|(h, _)| h);
        let on_label = value_event(&placed, f.x + 8.0, f.y + f.h / 2.0).map(|(h, _)| h);
        assert_eq!((near_end.as_deref(), on_label.as_deref()), (Some("remove"), Some("pick")));
    }

    #[test]
    fn scrollable_tabs_are_label_sized_from_the_start_offset() {
        let tabs = UiNode::new("TabBar").prop("labels", PropValue::Str("One,Two,Three".into())).prop("isScrollable", PropValue::Bool(true));
        let frame = Frame { x: 0.0, y: 0.0, w: 600.0, h: 48.0, depth: 0 };
        let cells = navigation::tab_cells(&tabs, frame);
        assert_eq!(cells[0].0, 52.0);
        assert!(cells[0].1 < 200.0 && (cells[1].0 - (cells[0].0 + cells[0].1)).abs() < 0.01);
        let fixed = UiNode::new("TabBar").prop("labels", PropValue::Str("One,Two,Three".into()));
        assert_eq!(navigation::tab_cells(&fixed, frame)[1], (200.0, 200.0));
    }

    #[test]
    fn chip_uses_on_selected_and_flips_selection() {
        let chip = UiNode::new("Chip").with_label("Filter").prop("selected", PropValue::Bool(false)).event("onSelected", "toggleFilter");
        assert_eq!(tap_kind(&chip, "Chip", 0.5), Some(("toggleFilter".to_string(), "true".to_string())));
    }

    #[test]
    fn slider_snaps_the_tapped_position_to_its_divisions() {
        let slider = UiNode::new("Slider")
            .prop("min", PropValue::Int(0))
            .prop("max", PropValue::Int(100))
            .prop("divisions", PropValue::Int(4))
            .prop("value", PropValue::Int(0))
            .event("onChanged", "setVolume");
        // Halfway along the track is 50, which is already a division of 25.
        let (handler, value) = tap_kind(&slider, "Slider", 0.5).expect("slider event");
        assert_eq!(handler, "setVolume");
        assert_eq!(value, "50");
        // Near the start the value snaps to 0.
        assert_eq!(tap_kind(&slider, "Slider", 0.05).map(|(_, v)| v), Some("0".to_string()));
    }

    #[test]
    fn icon_button_on_pressed_runs_as_a_tap() {
        let button = UiNode::new("IconButton").prop("icon", PropValue::Str("favorite".into())).event("onPressed", "like");
        let placed = layout(&button, 200.0, 200.0);
        let f = placed[0].frame;
        assert_eq!(hit_test(&placed, f.x + 2.0, f.y + 2.0), Some("like"));
    }

    #[test]
    fn badge_hides_without_text_or_when_label_is_hidden() {
        let empty = UiNode::new("Badge");
        assert!(!badge_visible(&empty, &count_text(&empty)));
        let hidden = UiNode::new("Badge").prop("count", PropValue::Int(3)).prop("isLabelVisible", PropValue::Bool(false));
        assert!(!badge_visible(&hidden, &count_text(&hidden)));
        let shown = UiNode::new("Badge").prop("count", PropValue::Int(3));
        assert_eq!(count_text(&shown), "3");
        assert!(badge_visible(&shown, &count_text(&shown)));
    }
}

#[cfg(test)]
mod checkbox_tests {
    use super::*;
    use crate::lumex_native::layout;

    #[test]
    fn checkbox_reports_the_flipped_value_on_tap() {
        let root = UiNode::new("Checkbox").with_label("Agree").prop("value", PropValue::Bool(false)).event("onChanged", "setAgree");
        let placed = layout(&root, 200.0, 40.0);
        let f = placed[0].frame;
        let (handler, payload) = value_event(&placed, f.x + 5.0, f.y + 5.0).expect("change");
        assert_eq!(handler, "setAgree");
        assert_eq!(payload["value"], "true");
    }
}

#[cfg(test)]
mod list_tile_tests {
    use super::*;

    #[test]
    fn tile_heights_follow_lines_and_density() {
        let one = UiNode::new("ListTile").with_label("a");
        let two = UiNode::new("ListTile").with_label("a").prop("subtitle", PropValue::Str("b".into()));
        let three = two.clone().prop("isThreeLine", PropValue::Bool(true));
        let dense = one.clone().prop("dense", PropValue::Bool(true));
        assert_eq!([tile_height(&one), tile_height(&two), tile_height(&three), tile_height(&dense)], [TILE_H, TILE_SUBTITLE_H, 88.0, TILE_H - 8.0]);
        let compact = one.clone().prop("densityY", PropValue::Float(-2.0));
        assert_eq!(tile_height(&compact), TILE_H - 8.0);
    }
}
