//! Flutter-style values in Lumex source, lowered to the flat props every Lumex backend reads.
//!
//! Lumex widgets take Flutter's property names, so authors also write Flutter's values:
//! `padding: EdgeInsets.symmetric(horizontal: 16)`, `decoration: BoxDecoration(color: Colors.indigo,
//! borderRadius: BorderRadius.circular(12))`, `style: TextStyle(fontSize: 18, fontWeight:
//! FontWeight.w600)`, `mainAxisAlignment: MainAxisAlignment.center`, `icon: Icon(Icons.add)`.
//! [`normalize`] rewrites them once, at IR build time, into the plain values the renderers already
//! understand (`padding: "0 16 0 16"`, `background`, `borderRadius: 12`, `fontSize`, `"center"`,
//! `"add"`), so every widget and every platform gets them, not just the ones that parse them.
//!
//! A prop the author also set directly wins over the same prop derived from a compound value.

use std::collections::BTreeMap;

use super::{parse_hex_color, split_top_level};
use crate::lumex_ir::LxWidget;
use crate::lumex_ui_runtime::{ColorValue, PropValue};

/// A constructor call such as `EdgeInsets.only(left: 8, top: 4)`.
pub(super) struct Call {
    pub name: String,
    pub positional: Vec<String>,
    pub named: Vec<(String, String)>,
}

impl Call {
    fn arg(&self, key: &str) -> Option<&str> {
        self.named.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    fn num(&self, key: &str) -> Option<f64> {
        self.arg(key).and_then(number)
    }

    fn pos_num(&self, i: usize) -> Option<f64> {
        self.positional.get(i).and_then(|v| number(v))
    }
}

/// Parses `Name(args)` or `Name.ctor(args)`, where the name starts with a capital letter and the
/// final `)` closes the first `(`. Arguments are split at top-level commas into `key: value` pairs
/// and positional values.
pub(super) fn call(raw: &str) -> Option<Call> {
    let s = raw.trim();
    let open = s.find('(')?;
    let name = s[..open].trim();
    let first = name.chars().next()?;
    if !first.is_ascii_uppercase() || !s.ends_with(')') || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_') {
        return None;
    }
    // The first `(` must close at the very end, so `A(1) + B(2)` is not one call.
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for (i, c) in s.char_indices().skip(open) {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None => match c {
                '"' | '\'' => quote = Some(c),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth -= 1;
                    if depth == 0 && i != s.len() - 1 {
                        return None;
                    }
                }
                _ => {}
            },
        }
    }
    let inner = &s[open + 1..s.len() - 1];
    let mut positional = Vec::new();
    let mut named = Vec::new();
    for part in split_top_level(inner) {
        match part.find(':') {
            Some(colon) if is_identifier(part[..colon].trim()) => named.push((part[..colon].trim().to_string(), part[colon + 1..].trim().to_string())),
            _ => positional.push(part),
        }
    }
    Some(Call { name: name.to_string(), positional, named })
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn unquote(s: &str) -> &str {
    let s = s.trim();
    let quoted = s.len() >= 2 && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')));
    if quoted {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// A number: `12`, `12.5`, `12px`, or `double.infinity`.
pub(super) fn number(raw: &str) -> Option<f64> {
    let s = raw.trim();
    if s == "double.infinity" || s == "double.maxFinite" {
        return Some(f64::INFINITY);
    }
    s.trim_end_matches("px").trim().parse::<f64>().ok()
}

/// A colour: `#RRGGBB`, `Color(0xAARRGGBB)`, `Color.fromARGB(a, r, g, b)`, `Color.fromRGBO(r, g, b,
/// opacity)`, `Colors.teal`, `Colors.teal.shade200`, `Colors.teal[200]`, `Colors.white70`, each
/// optionally followed by `.withOpacity(x)`, `.withValues(alpha: x)` or `.withAlpha(n)`.
pub(super) fn color(raw: &str) -> Option<ColorValue> {
    let mut s = raw.trim();
    let mut alpha: Option<u8> = None;
    for suffix in [".withOpacity(", ".withValues(", ".withAlpha("] {
        if let Some(at) = s.find(suffix) {
            if s.ends_with(')') {
                let arg = &s[at + suffix.len()..s.len() - 1];
                let arg = arg.rsplit(':').next().unwrap_or(arg).trim();
                alpha = number(arg).map(|v| if suffix == ".withAlpha(" { v.clamp(0.0, 255.0) as u8 } else { (v.clamp(0.0, 1.0) * 255.0).round() as u8 });
                s = &s[..at];
            }
        }
    }
    let mut c = color_base(s)?;
    if let Some(a) = alpha {
        c.a = a;
    }
    Some(c)
}

fn color_base(s: &str) -> Option<ColorValue> {
    if let Some(c) = parse_hex_color(s) {
        return Some(c);
    }
    if let Some(c) = call(s) {
        let byte = |v: Option<f64>| v.map(|v| v.clamp(0.0, 255.0) as u8);
        return match c.name.as_str() {
            "Color" => {
                let hex = c.positional.first()?.trim();
                let hex = hex.strip_prefix("0x").or_else(|| hex.strip_prefix("0X"))?;
                let v = u32::from_str_radix(hex, 16).ok()?;
                let a = if hex.len() > 6 { (v >> 24) as u8 } else { 255 };
                Some(ColorValue { a, r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 })
            }
            "Color.fromARGB" => Some(ColorValue { a: byte(c.pos_num(0))?, r: byte(c.pos_num(1))?, g: byte(c.pos_num(2))?, b: byte(c.pos_num(3))? }),
            "Color.fromRGBO" => Some(ColorValue {
                r: byte(c.pos_num(0))?,
                g: byte(c.pos_num(1))?,
                b: byte(c.pos_num(2))?,
                a: (c.pos_num(3)?.clamp(0.0, 1.0) * 255.0).round() as u8,
            }),
            _ => None,
        };
    }
    let name = s.strip_prefix("Colors.")?;
    // `Colors.teal[200]` is the same swatch shade as `Colors.teal.shade200`.
    let name = match name.split_once('[') {
        Some((family, shade)) => format!("{family}.{}", shade.trim_end_matches(']')),
        None => name.to_string(),
    };
    let (r, g, b) = crate::lumex_ui_library::material_color_rgb(&name)?;
    let a = match name.as_str() {
        "transparent" => 0,
        "white70" | "black87" => 222,
        "white60" | "black54" => 153,
        "white54" | "black45" => 138,
        "white38" | "black38" => 97,
        "white30" | "white24" | "black26" => 66,
        "white12" | "black12" => 31,
        "white10" => 26,
        _ => 255,
    };
    Some(ColorValue { r, g, b, a })
}

/// `EdgeInsets.*` and `EdgeInsetsDirectional.*` as the `"top right bottom left"` string `padding`
/// and `margin` take (start is left, end is right).
pub(super) fn edge_insets(raw: &str) -> Option<String> {
    let s = raw.trim();
    if matches!(s, "EdgeInsets.zero" | "EdgeInsetsDirectional.zero") {
        return Some("0 0 0 0".to_string());
    }
    let c = call(s)?;
    let n = |key: &str| c.num(key).unwrap_or(0.0);
    let (t, r, b, l) = match c.name.as_str() {
        "EdgeInsets.all" | "EdgeInsetsDirectional.all" => {
            let v = c.pos_num(0)?;
            (v, v, v, v)
        }
        "EdgeInsets.symmetric" | "EdgeInsetsDirectional.symmetric" => (n("vertical"), n("horizontal"), n("vertical"), n("horizontal")),
        "EdgeInsets.only" => (n("top"), n("right"), n("bottom"), n("left")),
        "EdgeInsetsDirectional.only" => (n("top"), n("end"), n("bottom"), n("start")),
        "EdgeInsets.fromLTRB" | "EdgeInsetsDirectional.fromSTEB" => (c.pos_num(1)?, c.pos_num(2)?, c.pos_num(3)?, c.pos_num(0)?),
        _ => return None,
    };
    Some(format!("{} {} {} {}", fmt(t), fmt(r), fmt(b), fmt(l)))
}

fn fmt(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        v.to_string()
    }
}

/// A corner radius: a number, `BorderRadius.circular(r)`, `BorderRadius.all(Radius.circular(r))`,
/// `Radius.circular(r)`, or `BorderRadius.only/vertical/horizontal(...)` (the largest corner, as
/// Lumex draws one radius for all corners).
pub(super) fn radius(raw: &str) -> Option<f64> {
    let s = raw.trim();
    if let Some(v) = number(s) {
        return Some(v);
    }
    if matches!(s, "BorderRadius.zero" | "Radius.zero" | "BorderRadiusDirectional.zero") {
        return Some(0.0);
    }
    let c = call(s)?;
    match c.name.as_str() {
        "BorderRadius.circular" | "Radius.circular" | "BorderRadiusDirectional.circular" => c.pos_num(0),
        "Radius.elliptical" => Some(c.pos_num(0)?.max(c.pos_num(1).unwrap_or(0.0))),
        "BorderRadius.all" | "BorderRadiusDirectional.all" => radius(c.positional.first()?),
        _ if c.name.starts_with("BorderRadius") => c.named.iter().filter_map(|(_, v)| radius(v)).reduce(f64::max),
        _ => None,
    }
}

/// An outline: `(colour, width)`, or `None` inside when the border is turned off
/// (`BorderSide.none`, `BorderStyle.none`, `InputBorder.none`).
fn border(raw: &str) -> Option<Option<(Option<ColorValue>, f64)>> {
    let s = raw.trim();
    if matches!(s, "BorderSide.none" | "InputBorder.none" | "Border()" | "null") {
        return Some(None);
    }
    let c = call(s)?;
    match c.name.as_str() {
        "BorderSide" | "Border.all" => {
            if c.arg("style").is_some_and(|v| v.trim().ends_with("none")) {
                return Some(None);
            }
            Some(Some((c.arg("color").and_then(color), c.num("width").unwrap_or(1.0))))
        }
        "Border.fromBorderSide" => border(c.positional.first()?),
        // Lumex draws one outline, so a Border with several sides takes the first one given.
        "Border" | "BorderDirectional" | "Border.symmetric" => c.named.iter().find_map(|(_, v)| border(v)),
        "OutlineInputBorder" | "UnderlineInputBorder" => match c.arg("borderSide") {
            Some(side) => border(side),
            None => Some(Some((None, 1.0))),
        },
        _ => None,
    }
}

/// A shape such as `RoundedRectangleBorder(borderRadius: ..., side: ...)`: its corner radius and
/// outline. Stadium and circle shapes are fully rounded.
fn shape(raw: &str) -> Option<(Option<f64>, Option<Option<(Option<ColorValue>, f64)>>)> {
    let s = raw.trim();
    let round = |name: &str| matches!(name, "StadiumBorder" | "CircleBorder" | "BoxShape.circle" | "OvalBorder");
    if round(s) {
        return Some((Some(FULL_ROUND), None));
    }
    let c = call(s)?;
    let side = c.arg("side").and_then(border);
    match c.name.as_str() {
        n if round(n) => Some((Some(FULL_ROUND), side)),
        "RoundedRectangleBorder" | "ContinuousRectangleBorder" | "BeveledRectangleBorder" | "RoundedSuperellipseBorder" => {
            Some((c.arg("borderRadius").and_then(radius).or(Some(0.0)), side))
        }
        "OutlineInputBorder" => Some((c.arg("borderRadius").and_then(radius), border(s))),
        _ => None,
    }
}

/// A radius large enough to round any Lumex box into a pill or circle.
const FULL_ROUND: f64 = 9999.0;

/// `Icon(Icons.add)`, `Icons.add`, `Icons.add_outlined` or `CupertinoIcons.add` as the icon name the
/// Lumex icon font knows (`"add"`). Lumex draws the filled style, so style suffixes are dropped.
pub(super) fn icon_name(raw: &str) -> Option<String> {
    let s = raw.trim();
    if let Some(c) = call(s) {
        if matches!(c.name.as_str(), "Icon" | "ImageIcon") {
            return icon_name(c.positional.first()?);
        }
        return None;
    }
    let name = s.strip_prefix("Icons.").or_else(|| s.strip_prefix("CupertinoIcons."))?;
    let name = ["_outlined", "_rounded", "_sharp"].iter().find_map(|suffix| name.strip_suffix(suffix)).unwrap_or(name);
    Some(name.to_string())
}

/// `Text('Save')` or `Text("Save")` as the plain string `"Save"`.
fn text_widget(raw: &str) -> Option<String> {
    let c = call(raw)?;
    if !matches!(c.name.as_str(), "Text" | "SelectableText") {
        return None;
    }
    let first = c.positional.first()?;
    let inner = unquote(first);
    (inner.len() != first.trim().len()).then(|| inner.to_string())
}

/// Props whose Flutter value is a widget placed in a scaffold-style slot.
const SLOT_KEYS: &[&str] = &["appBar", "body", "bottomNavigationBar", "floatingActionButton", "drawer", "endDrawer", "bottomSheet", "navigationBar", "tabBar"];

/// A widget written inline as a Flutter constructor, such as `AppBar(title: Text('Home'))` or
/// `Center(child: Text('Hi'))`, as the block form's widget: `child:`/`children:` become children, a
/// leading quoted string (or an `Icon`'s glyph) the label, and the other arguments its props.
pub(super) fn inline_widget(raw: &str) -> Option<LxWidget> {
    let c = call(raw)?;
    let mut w = LxWidget { kind: c.name.clone(), label: String::new(), props: Default::default(), children: Vec::new() };
    if let Some(first) = c.positional.first() {
        let inner = unquote(first);
        if inner.len() != first.trim().len() || c.name == "Icon" {
            w.label = inner.to_string();
        }
    }
    for (key, value) in &c.named {
        match key.as_str() {
            "child" => w.children.extend(inline_widget(value)),
            "children" => {
                let list = value.trim();
                let inner = list.strip_prefix('[').and_then(|l| l.strip_suffix(']')).unwrap_or(list);
                w.children.extend(split_top_level(inner).iter().filter_map(|item| inline_widget(item)));
            }
            _ => {
                w.props.insert(key.clone(), value.clone());
            }
        }
    }
    Some(w)
}

/// Moves inline widget values of slot props (`appBar: AppBar(...)`) and of `child:`/`children:`
/// into `w`'s children, each slot child tagged with its `slot`. None when there is nothing to move.
pub(super) fn inline_slots(w: &LxWidget) -> Option<LxWidget> {
    let movable = |key: &str| SLOT_KEYS.contains(&key) || key == "child" || key == "children";
    if !w.props.iter().any(|(k, v)| movable(k) && call(v).is_some()) {
        return None;
    }
    let mut out = w.clone();
    let mut moved = Vec::new();
    for key in SLOT_KEYS.iter().chain(["child", "children"].iter()) {
        let Some(raw) = w.props.get(*key) else { continue };
        let items: Vec<LxWidget> = if *key == "children" {
            let list = raw.trim();
            let inner = list.strip_prefix('[').and_then(|l| l.strip_suffix(']')).unwrap_or(list);
            split_top_level(inner).iter().filter_map(|item| inline_widget(item)).collect()
        } else {
            inline_widget(raw).into_iter().collect()
        };
        if items.is_empty() {
            continue;
        }
        out.props.remove(*key);
        for mut item in items {
            // A Cupertino page's `child:` is its body slot; elsewhere `child:` is a plain child.
            if SLOT_KEYS.contains(key) || (*key == "child" && w.kind == "CupertinoPageScaffold") {
                item.props.insert("slot".to_string(), key.to_string());
            }
            moved.push(item);
        }
    }
    moved.extend(out.children);
    out.children = moved;
    Some(out)
}

/// `Duration(milliseconds: 300)` or `Duration(seconds: 1)` in milliseconds.
fn duration_ms(raw: &str) -> Option<i64> {
    let c = call(raw)?;
    if c.name != "Duration" {
        return None;
    }
    let part = |key: &str, ms: f64| c.num(key).unwrap_or(0.0) * ms;
    let total = part("microseconds", 0.001) + part("milliseconds", 1.0) + part("seconds", 1000.0) + part("minutes", 60_000.0) + part("hours", 3_600_000.0);
    Some(total.round() as i64)
}

/// `Size(w, h)`, `Size.square(s)` or `Size.fromHeight(h)` as `(width, height)`.
fn size(raw: &str) -> Option<(Option<f64>, Option<f64>)> {
    let c = call(raw)?;
    match c.name.as_str() {
        "Size" => Some((c.pos_num(0), c.pos_num(1))),
        "Size.square" => Some((c.pos_num(0), c.pos_num(0))),
        "Size.fromHeight" => Some((None, c.pos_num(0))),
        "Size.fromWidth" => Some((c.pos_num(0), None)),
        _ => None,
    }
}

/// `Offset(dx, dy)` (or `Offset.zero`) as its two components.
fn offset(raw: &str) -> Option<(f64, f64)> {
    let s = raw.trim();
    if s == "Offset.zero" {
        return Some((0.0, 0.0));
    }
    let c = call(s)?;
    (c.name == "Offset").then_some((c.pos_num(0)?, c.pos_num(1)?))
}

/// The value inside `AlwaysStoppedAnimation(x)` (a transition driven by a fixed value), else `raw`.
fn stopped(raw: &str) -> &str {
    let s = raw.trim();
    for prefix in ["AlwaysStoppedAnimation<double>(", "AlwaysStoppedAnimation<Offset>(", "AlwaysStoppedAnimation("] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return rest.strip_suffix(')').unwrap_or(rest).trim();
        }
    }
    s
}

/// A `Matrix4` written as `Matrix4.rotationZ(a)`, `Matrix4.translationValues(x, y, z)`,
/// `Matrix4.diagonal3Values(sx, sy, sz)` or `Matrix4.identity()` (with `..rotateZ(a)`,
/// `..translate(x, y)` and `..scale(s)` cascades), as the props the native `Transform` reads.
fn matrix(raw: &str) -> Option<Vec<(&'static str, f64)>> {
    let s = raw.trim();
    let mut parts = s.split("..");
    let head = parts.next()?.trim();
    let mut out: Vec<(&'static str, f64)> = Vec::new();
    let mut apply = |c: &Call, out: &mut Vec<(&'static str, f64)>| -> bool {
        match c.name.as_str() {
            "Matrix4.identity" => {}
            "Matrix4.rotationZ" | "rotateZ" => out.push(("angle", c.pos_num(0).unwrap_or(0.0))),
            "Matrix4.translationValues" | "translate" | "Matrix4.translation" => {
                out.push(("translateX", c.pos_num(0).unwrap_or(0.0)));
                out.push(("translateY", c.pos_num(1).unwrap_or(0.0)));
            }
            "Matrix4.diagonal3Values" | "scale" | "Matrix4.diagonal3" => {
                let sx = c.pos_num(0).unwrap_or(1.0);
                out.push(("scaleX", sx));
                out.push(("scaleY", c.pos_num(1).unwrap_or(sx)));
            }
            _ => return false,
        }
        true
    };
    let first = call(head)?;
    if !apply(&first, &mut out) {
        return None;
    }
    for cascade in parts {
        // Cascade methods start lower-case, so parse them with a capitalised stand-in name.
        let cascade = cascade.trim();
        let open = cascade.find('(')?;
        let stand_in = format!("X{}", &cascade[open..]);
        let mut c = call(&stand_in)?;
        c.name = cascade[..open].trim().to_string();
        if !apply(&c, &mut out) {
            return None;
        }
    }
    Some(out)
}

/// A key combination as Lumex matches it: modifiers in the order `ctrl+alt+shift+meta`, then the
/// key in lower case (`"ctrl+s"`, `"escape"`, `"f5"`). Accepts `"Ctrl+S"`-style strings,
/// `SingleActivator(LogicalKeyboardKey.keyS, control: true)` and `CharacterActivator('?')`.
pub(super) fn key_combo(raw: &str) -> Option<String> {
    let s = unquote(raw);
    let (mut ctrl, mut alt, mut shift, mut meta) = (false, false, false, false);
    let key: String;
    if let Some(c) = call(s) {
        let flag = |k: &str| c.arg(k).is_some_and(|v| v.trim() == "true");
        match c.name.as_str() {
            "SingleActivator" | "LogicalKeySet" => {
                ctrl = flag("control");
                alt = flag("alt");
                shift = flag("shift");
                meta = flag("meta");
                let mut keys = Vec::new();
                for p in &c.positional {
                    let name = p.trim().strip_prefix("LogicalKeyboardKey.").unwrap_or(p.trim());
                    match name {
                        "control" | "controlLeft" | "controlRight" => ctrl = true,
                        "alt" | "altLeft" | "altRight" => alt = true,
                        "shift" | "shiftLeft" | "shiftRight" => shift = true,
                        "meta" | "metaLeft" | "metaRight" => meta = true,
                        other => keys.push(other.to_string()),
                    }
                }
                let name = keys.pop()?;
                // `keyS` is the S key, `digit1` the 1 key.
                key = name.strip_prefix("key").or_else(|| name.strip_prefix("digit")).filter(|k| k.len() == 1).map_or(name.clone(), str::to_string);
            }
            "CharacterActivator" => key = unquote(c.positional.first()?).to_string(),
            _ => return None,
        }
    } else {
        let mut last = None;
        for part in s.split('+') {
            match part.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "alt" | "option" => alt = true,
                "shift" => shift = true,
                "meta" | "cmd" | "command" | "super" | "win" => meta = true,
                "" => {}
                other => last = Some(other.to_string()),
            }
        }
        key = last?;
    }
    let key = match key.to_ascii_lowercase().as_str() {
        "esc" => "escape".to_string(),
        "return" => "enter".to_string(),
        "space" | " " => "space".to_string(),
        "del" => "delete".to_string(),
        other => other.to_string(),
    };
    let mut combo = String::new();
    for (on, name) in [(ctrl, "ctrl+"), (alt, "alt+"), (shift, "shift+"), (meta, "meta+")] {
        if on {
            combo.push_str(name);
        }
    }
    combo.push_str(&key);
    Some(combo)
}

/// A `bindings`/`shortcuts` map (`{SingleActivator(...): save, "ctrl+o": open}`) as combo → handler.
pub(super) fn shortcut_map(raw: &str) -> Option<PropValue> {
    let s = raw.trim();
    let inner = s.strip_prefix('{')?.strip_suffix('}')?;
    let mut map = std::collections::HashMap::new();
    for part in split_top_level(inner) {
        // The colon between key and handler is the last one outside brackets and quotes.
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        let mut at = None;
        for (i, c) in part.char_indices() {
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => {}
                None => match c {
                    '"' | '\'' => quote = Some(c),
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    ':' if depth == 0 => at = Some(i),
                    _ => {}
                },
            }
        }
        let Some(at) = at else { continue };
        let Some(combo) = key_combo(&part[..at]) else { continue };
        let handler = part[at + 1..].trim();
        // `() => save()` and `save` both name the handler `save`.
        let handler = handler.rsplit("=>").next().unwrap_or(handler).trim().trim_end_matches("()").trim();
        let handler = unquote(handler);
        if !handler.is_empty() {
            map.insert(combo, PropValue::Str(handler.to_string()));
        }
    }
    Some(PropValue::Map(map))
}

/// Enum values written with their type, such as `MainAxisAlignment.center` or `FontWeight.w600`:
/// the member name, which is what Lumex's own props take. Colours and icons are not enums.
fn enum_member(raw: &str) -> Option<&str> {
    let (ty, member) = raw.trim().split_once('.')?;
    let first = ty.chars().next()?;
    let is_type = first.is_ascii_uppercase() && ty.chars().all(|c| c.is_ascii_alphanumeric());
    let is_member = member.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && member.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let not_enum = matches!(ty, "Colors" | "Icons" | "CupertinoIcons" | "CupertinoColors" | "AppStore" | "Theme" | "MediaQuery" | "Navigator");
    (is_type && is_member && !not_enum).then_some(member)
}

/// Props that hold text the user reads: never treated as an enum or a constructor.
const TEXT_KEYS: &[&str] = &["text", "value", "hintText", "helperText", "errorText", "semanticsLabel", "message", "placeholder", "tooltip"];

/// Props that hold a widget or text in Flutter; a `Text('...')` written there becomes the string.
const LABEL_KEYS: &[&str] = &["title", "label", "subtitle", "content", "hint", "labelText", "prefix", "suffix", "counter", "header", "footer"];

/// Props that hold an icon in Flutter; `Icon(Icons.x)` written there becomes the name `"x"`.
const ICON_KEYS: &[&str] = &["icon", "selectedIcon", "leading", "trailing", "prefixIcon", "suffixIcon", "avatar", "deleteIcon", "activeIcon", "secondary", "thumbIcon"];

const EDGE_KEYS: &[&str] = &[
    "padding",
    "margin",
    "contentPadding",
    "insetPadding",
    "titlePadding",
    "actionsPadding",
    "labelPadding",
    "buttonPadding",
    "tilePadding",
    "childrenPadding",
    "scrollPadding",
];

const DURATION_KEYS: &[&str] = &["duration", "reverseDuration", "animationDuration", "transitionDuration", "showDuration", "waitDuration"];

fn is_color_key(key: &str) -> bool {
    key == "color" || key == "background" || key == "foreground" || key.ends_with("Color")
}

/// Kinds that paint a plain box behind their children, where Flutter's `color` is that box's fill
/// rather than a text colour.
fn is_box(kind: &str) -> bool {
    matches!(kind, "Container" | "AnimatedContainer" | "ColoredBox" | "DecoratedBox" | "Material" | "Ink" | "Scaffold" | "CupertinoPageScaffold")
}

fn set(props: &mut BTreeMap<String, PropValue>, key: &str, value: PropValue) {
    props.entry(key.to_string()).or_insert(value);
}

fn set_num(props: &mut BTreeMap<String, PropValue>, key: &str, value: f64) {
    if value.is_finite() {
        set(props, key, PropValue::Float(value));
    }
}

fn set_border(props: &mut BTreeMap<String, PropValue>, side: Option<(Option<ColorValue>, f64)>) {
    match side {
        Some((c, width)) => {
            if let Some(c) = c {
                set(props, "borderColor", PropValue::Color(c));
            }
            set_num(props, "borderWidth", width);
        }
        None => set(props, "border", PropValue::Str("none".into())),
    }
}

fn set_shape(props: &mut BTreeMap<String, PropValue>, raw: &str) -> bool {
    let Some((r, side)) = shape(raw) else { return false };
    if let Some(r) = r {
        set_num(props, "borderRadius", r);
    }
    if let Some(side) = side {
        set_border(props, side);
    }
    true
}

/// Rewrites a widget's Flutter-style values in place. `kind` is the widget name as written
/// (`Container`, `ElevatedButton`), before Lumex maps it to a native kind.
pub(super) fn normalize(kind: &str, props: &mut BTreeMap<String, PropValue>) {
    let keys: Vec<String> = props.keys().cloned().collect();
    for key in keys {
        let Some(PropValue::Str(raw)) = props.get(&key).cloned() else { continue };
        // A transition driven by a fixed value (`AlwaysStoppedAnimation(0.25)`) takes that value.
        let written = raw.trim().to_string();
        let raw = stopped(&written).to_string();
        if raw != written {
            match number(&raw) {
                Some(v) => {
                    props.insert(key.clone(), PropValue::Float(v));
                    continue;
                }
                None => {
                    props.insert(key.clone(), PropValue::Str(raw.clone()));
                }
            }
        }
        if TEXT_KEYS.contains(&key.as_str()) {
            continue;
        }
        let replace = |props: &mut BTreeMap<String, PropValue>, value: PropValue| {
            props.insert(key.clone(), value);
        };
        match key.as_str() {
            "decoration" | "foregroundDecoration" => {
                if let Some(c) = call(&raw) {
                    if key == "decoration" && decoration(kind, &c, props) {
                        props.remove(&key);
                    }
                }
            }
            "visualDensity" => {
                let (x, y) = match enum_member(&raw) {
                    Some("compact") => (-2.0, -2.0),
                    Some("comfortable") => (-1.0, -1.0),
                    Some("standard") => (0.0, 0.0),
                    Some("adaptivePlatformDensity") => (0.0, 0.0),
                    _ => match call(&raw) {
                        Some(c) if c.name == "VisualDensity" => (c.num("horizontal").unwrap_or(0.0), c.num("vertical").unwrap_or(0.0)),
                        _ => continue,
                    },
                };
                set(props, "densityX", PropValue::Float(x));
                set(props, "densityY", PropValue::Float(y));
                props.remove(&key);
            }
            "colorFilter" => {
                if color_filter(&raw, props) {
                    props.remove(&key);
                }
            }
            "imageFilter" | "filter" => {
                if image_filter(&raw, props) {
                    props.remove(&key);
                }
            }
            "shaderCallback" => {
                if shader_gradient(&raw, props) {
                    props.remove(&key);
                }
            }
            "constraints" => {
                if constraints(&raw, props) {
                    props.remove(&key);
                }
            }
            "style" | "textStyle" => {
                if raw.contains("textTheme.") {
                    // `styled` puts the type-scale name under `style`.
                    if styled(&raw, props) && key != "style" {
                        props.remove(&key);
                    }
                } else if call(&raw).is_some() && styled(&raw, props) {
                    props.remove(&key);
                }
            }
            _ if slot_style_prefix(&key).is_some() => {
                if let Some(prefix) = slot_style_prefix(&key) {
                    if slot_style(prefix, &raw, props) {
                        props.remove(&key);
                    }
                }
            }
            "shape" => {
                if set_shape(props, &raw) {
                    props.remove(&key);
                }
            }
            "side" | "border" if call(&raw).is_some() || raw.ends_with(".none") => {
                if let Some(side) = border(&raw) {
                    props.remove(&key);
                    set_border(props, side);
                }
            }
            "borderRadius" | "radius" => {
                if let Some(r) = radius(&raw) {
                    replace(props, PropValue::Float(r));
                }
            }
            "alignment" => {
                if let Some(member) = enum_member(&raw) {
                    replace(props, PropValue::Str(member.to_string()));
                }
                if matches!(kind, "Container" | "AnimatedContainer") {
                    // A Column stands in for the Container: place its child the same way.
                    let a = text_of(props, "alignment").unwrap_or_default().to_ascii_lowercase();
                    let along = |lo: &str, hi: &str| if a.starts_with(lo) { "start" } else if a.starts_with(hi) { "end" } else { "center" };
                    let vertical = along("top", "bottom");
                    let across = if a.ends_with("left") || a.ends_with("start") {
                        "start"
                    } else if a.ends_with("right") || a.ends_with("end") {
                        "end"
                    } else {
                        "center"
                    };
                    set(props, "mainAxisAlignment", PropValue::Str(vertical.into()));
                    set(props, "crossAxisAlignment", PropValue::Str(across.into()));
                }
            }
            "clipBehavior" => {
                let member = enum_member(&raw).unwrap_or(&raw).to_string();
                if member != "none" {
                    set(props, "overflow", PropValue::Str("hidden".into()));
                }
                replace(props, PropValue::Str(member));
            }
            "width" | "height" | "minWidth" | "maxWidth" | "minHeight" | "maxHeight" if number(&raw) == Some(f64::INFINITY) => {
                replace(props, PropValue::Str("100%".into()));
            }
            "minimumSize" | "fixedSize" | "maximumSize" | "preferredSize" => {
                if let Some((w, h)) = size(&raw) {
                    let (wk, hk) = match key.as_str() {
                        "minimumSize" => ("minWidth", "minHeight"),
                        "maximumSize" => ("maxWidth", "maxHeight"),
                        _ => ("width", "height"),
                    };
                    w.into_iter().for_each(|w| set_num(props, wk, w));
                    h.into_iter().for_each(|h| set_num(props, hk, h));
                    props.remove(&key);
                }
            }
            k if EDGE_KEYS.contains(&k) => {
                if let Some(edges) = edge_insets(&raw) {
                    replace(props, PropValue::Str(edges));
                }
            }
            "transform" => {
                if let Some(parts) = matrix(&raw) {
                    props.remove(&key);
                    for (k, v) in parts {
                        if k == "angle" {
                            // Several rotations add up.
                            let before = match props.get("angle") {
                                Some(PropValue::Float(a)) => *a,
                                _ => 0.0,
                            };
                            props.insert("angle".to_string(), PropValue::Float(before + v));
                        } else {
                            props.insert(k.to_string(), PropValue::Float(v));
                        }
                    }
                    // `Transform(transform: ...)` and a Container's transform turn about the top-left
                    // corner unless an alignment says otherwise.
                    let origin_key = if kind == "Transform" { "alignment" } else { "transformAlignment" };
                    set(props, origin_key, PropValue::Str("topLeft".into()));
                }
            }
            "transformAlignment" => {
                if let Some(member) = enum_member(&raw) {
                    replace(props, PropValue::Str(member.to_string()));
                }
            }
            "offset" | "position" | "translation" => {
                if let Some((dx, dy)) = offset(&raw) {
                    props.remove(&key);
                    // `Transform.translate(offset:)` moves by px; a SlideTransition's `position` and a
                    // FractionalTranslation's `translation` move by fractions of the child's size.
                    let (kx, ky) = if key == "offset" { ("translateX", "translateY") } else { ("translateFractionX", "translateFractionY") };
                    set_num(props, kx, dx);
                    set_num(props, ky, dy);
                }
            }
            "type" if kind == "Material" => {
                let member = enum_member(&raw).unwrap_or(&raw).to_string();
                match member.as_str() {
                    "circle" => set_num(props, "borderRadius", FULL_ROUND),
                    "card" => set_num(props, "borderRadius", 12.0),
                    "button" => set_num(props, "borderRadius", 4.0),
                    "transparency" => {
                        props.remove("background");
                        props.remove("color");
                        set_num(props, "elevation", 0.0);
                    }
                    _ => {}
                }
                replace(props, PropValue::Str(member));
            }
            "textScaler" => {
                // `TextScaler.linear(1.3)`; `TextScaler.noScaling` is 1.
                let factor = call(&raw).filter(|c| c.name == "TextScaler.linear").and_then(|c| c.pos_num(0)).or_else(|| (raw == "TextScaler.noScaling").then_some(1.0));
                if let Some(f) = factor {
                    replace(props, PropValue::Float(f));
                }
            }
            k if DURATION_KEYS.contains(&k) => {
                if let Some(ms) = duration_ms(&raw) {
                    replace(props, PropValue::Int(ms));
                }
            }
            k if ICON_KEYS.contains(&k) => {
                // A `WidgetStatePropertyAll(Icon(...))` holds the same icon in every state.
                if let Some(name) = icon_name(state_value(&raw)) {
                    replace(props, PropValue::Str(name));
                } else if let Some(text) = text_widget(&raw) {
                    replace(props, PropValue::Str(text));
                }
            }
            k if LABEL_KEYS.contains(&k) => {
                if let Some(text) = text_widget(&raw) {
                    replace(props, PropValue::Str(text));
                }
            }
            k if is_color_key(k) => {
                if let Some(c) = color(state_value(&raw)) {
                    replace(props, PropValue::Color(c));
                }
            }
            _ => {
                if let Some(member) = enum_member(&raw) {
                    replace(props, PropValue::Str(member.to_string()));
                }
            }
        }
    }
    // Flutter's `enabled: false` is Lumex's `disabled: true` (a Hero's `enabled` only stops its flight).
    if kind != "Hero" && matches!(props.get("enabled"), Some(PropValue::Bool(false))) {
        set(props, "disabled", PropValue::Bool(true));
    }
    // A Container's `color` fills its box; Lumex's `color` on a Column is the text colour.
    if is_box(kind) {
        if let Some(c) = props.remove("color") {
            set(props, "background", c);
        }
    }
    // `BoxShape.circle` written directly on a Container-like widget.
    if text_of(props, "shape").as_deref() == Some("circle") {
        set_num(props, "borderRadius", FULL_ROUND);
    }
}

fn text_of(props: &BTreeMap<String, PropValue>, key: &str) -> Option<String> {
    match props.get(key) {
        Some(PropValue::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

/// `BoxDecoration`, `ShapeDecoration` or `InputDecoration` spread into the widget's own props.
fn decoration(kind: &str, c: &Call, props: &mut BTreeMap<String, PropValue>) -> bool {
    match c.name.as_str() {
        "BoxDecoration" | "ShapeDecoration" => {
            if let Some(fill) = c.arg("color").and_then(color) {
                set(props, "background", PropValue::Color(fill));
            }
            if let Some(r) = c.arg("borderRadius").and_then(radius) {
                set_num(props, "borderRadius", r);
            }
            if let Some(side) = c.arg("border").and_then(border) {
                set_border(props, side);
            }
            if let Some(s) = c.arg("shape") {
                set_shape(props, s);
            }
            if let Some(shadows) = c.arg("boxShadow").or(c.arg("shadows")) {
                // Lumex draws one soft shadow by elevation; a blur of b px reads as elevation b/2.
                let first = shadows.trim().trim_start_matches('[').trim_end_matches(']');
                if let Some(shadow) = split_top_level(first).first().and_then(|s| call(s)) {
                    let blur = shadow.num("blurRadius").unwrap_or(0.0) + shadow.num("spreadRadius").unwrap_or(0.0);
                    set_num(props, "elevation", (blur / 2.0).max(1.0));
                }
            }
            if let Some(g) = c.arg("gradient").and_then(call) {
                gradient(&g, props);
            }
            true
        }
        "InputDecoration" | "InputDecoration.collapsed" => {
            for (key, value) in &c.named {
                let lumex_key = match key.as_str() {
                    "fillColor" => "background",
                    "label" => "labelText",
                    "hint" => "hintText",
                    other => other,
                };
                match key.as_str() {
                    "border" | "enabledBorder" | "focusedBorder" => {
                        if key == "border" {
                            if let Some(side) = border(value) {
                                set_border(props, side);
                            }
                            if let Some((Some(r), _)) = shape(value) {
                                set_num(props, "borderRadius", r);
                            }
                            if value.trim().starts_with("UnderlineInputBorder") {
                                set(props, "variant", PropValue::Str("underline".into()));
                            }
                        }
                    }
                    "filled" => {}
                    _ => {
                        let mut parsed = BTreeMap::new();
                        parsed.insert(lumex_key.to_string(), PropValue::Str(unquote(value).to_string()));
                        normalize(kind, &mut parsed);
                        if let Some(v) = parsed.remove(lumex_key) {
                            set(props, lumex_key, v);
                        }
                    }
                }
            }
            if c.name == "InputDecoration.collapsed" {
                if let Some(hint) = c.arg("hintText") {
                    set(props, "hintText", PropValue::Str(unquote(hint).to_string()));
                }
                set(props, "border", PropValue::Str("none".into()));
            }
            true
        }
        _ => false,
    }
}

/// `ColorFilter.mode(color, BlendMode.srcIn)` as `filterColor` and `filterMode`;
/// `ColorFilter.matrix([20 numbers])` as `colorMatrix`.
fn color_filter(raw: &str, props: &mut BTreeMap<String, PropValue>) -> bool {
    let Some(c) = call(raw) else { return false };
    match c.name.as_str() {
        "ColorFilter.mode" => {
            let Some(tint) = c.positional.first().and_then(|v| color(v)) else { return false };
            let mode = c.positional.get(1).and_then(|m| enum_member(m)).unwrap_or("srcIn");
            set(props, "filterColor", PropValue::Color(tint));
            set(props, "filterMode", PropValue::Str(mode.to_string()));
            true
        }
        "ColorFilter.matrix" => {
            let Some(list) = c.positional.first() else { return false };
            let inner = list.trim().trim_start_matches(|ch: char| ch == '<' || ch == '>' || ch == '[' || ch.is_ascii_alphabetic()).trim_end_matches(']');
            let values: Vec<PropValue> = split_top_level(inner).iter().filter_map(|v| number(v)).map(PropValue::Float).collect();
            if values.len() != 20 {
                return false;
            }
            set(props, "colorMatrix", PropValue::List(values));
            true
        }
        _ => false,
    }
}

/// `ImageFilter.blur(sigmaX: 4, sigmaY: 4)` as `blurX` and `blurY`.
fn image_filter(raw: &str, props: &mut BTreeMap<String, PropValue>) -> bool {
    let Some(c) = call(raw) else { return false };
    if c.name != "ImageFilter.blur" {
        return false;
    }
    let x = c.num("sigmaX").unwrap_or(0.0);
    let y = c.num("sigmaY").unwrap_or(x);
    set(props, "blurX", PropValue::Float(x));
    set(props, "blurY", PropValue::Float(y));
    true
}

/// A `ShaderMask` callback such as `(bounds) => LinearGradient(...).createShader(bounds)`: the
/// gradient's colours and direction as `maskGradient`, `maskBegin` and `maskEnd`.
fn shader_gradient(raw: &str, props: &mut BTreeMap<String, PropValue>) -> bool {
    let Some(at) = raw.find("Gradient(") else { return false };
    let start = raw[..at].rfind(|c: char| !c.is_ascii_alphanumeric()).map_or(0, |i| i + 1);
    let open = at + "Gradient".len();
    let mut depth = 0i32;
    let mut end = None;
    for (i, ch) in raw[open..].char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(open + i + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(g) = end.and_then(|end| call(&raw[start..end])) else { return false };
    let mut found = BTreeMap::new();
    gradient(&g, &mut found);
    let Some(colors) = found.remove("gradient") else { return false };
    set(props, "maskGradient", colors);
    for (from, to) in [("gradientBegin", "maskBegin"), ("gradientEnd", "maskEnd")] {
        if let Some(v) = found.remove(from) {
            set(props, to, v);
        }
    }
    true
}

/// `LinearGradient(colors: [...], begin: Alignment.topLeft, end: ...)`: the colours and direction
/// under `gradient`, `gradientBegin` and `gradientEnd`. Radial and sweep gradients keep their colours
/// and are drawn as linear ones.
fn gradient(g: &Call, props: &mut BTreeMap<String, PropValue>) {
    let Some(list) = g.arg("colors") else { return };
    let inner = list.trim().trim_start_matches('[').trim_end_matches(']');
    let colors: Vec<PropValue> = split_top_level(inner).iter().filter_map(|s| color(s)).map(PropValue::Color).collect();
    if colors.len() < 2 {
        return;
    }
    if let Some(PropValue::Color(first)) = colors.first() {
        set(props, "background", PropValue::Color(first.clone()));
    }
    set(props, "gradient", PropValue::List(colors));
    let side = |key: &str, default: &str| g.arg(key).and_then(enum_member).unwrap_or(default).to_string();
    set(props, "gradientBegin", PropValue::Str(side("begin", "centerLeft")));
    set(props, "gradientEnd", PropValue::Str(side("end", "centerRight")));
}

/// `BoxConstraints(...)`, `.tightFor`, `.tight(Size)`, `.loose(Size)` and `.expand` as `minWidth`,
/// `maxWidth`, `minHeight`, `maxHeight`, `width` and `height`. Infinite limits are no limit.
fn constraints(raw: &str, props: &mut BTreeMap<String, PropValue>) -> bool {
    let Some(c) = call(raw) else { return false };
    match c.name.as_str() {
        "BoxConstraints" => {
            for key in ["minWidth", "maxWidth", "minHeight", "maxHeight"] {
                if let Some(v) = c.num(key) {
                    set_num(props, key, v);
                }
            }
        }
        "BoxConstraints.tightFor" | "BoxConstraints.tightForFinite" => {
            for key in ["width", "height"] {
                if let Some(v) = c.num(key) {
                    set_num(props, key, v);
                }
            }
        }
        "BoxConstraints.expand" => {
            for key in ["width", "height"] {
                match c.num(key) {
                    Some(v) => set_num(props, key, v),
                    None => set(props, key, PropValue::Str("100%".into())),
                }
            }
        }
        "BoxConstraints.tight" | "BoxConstraints.loose" => {
            let Some((w, h)) = c.positional.first().and_then(|s| size(s)) else { return false };
            let (wk, hk) = if c.name.ends_with("tight") { ("width", "height") } else { ("maxWidth", "maxHeight") };
            w.into_iter().for_each(|w| set_num(props, wk, w));
            h.into_iter().for_each(|h| set_num(props, hk, h));
        }
        _ => return false,
    }
    true
}

/// A `style:` value. `TextStyle(...)` spreads into `fontSize`, `fontWeight`, `color`, `lineHeight`
/// and friends; `Theme.of(context).textTheme.titleLarge` becomes the type-scale name `titleLarge`
/// (with any `.copyWith(...)` spread on top); `ElevatedButton.styleFrom(...)` and `ButtonStyle(...)`
/// spread into the button's colours, padding, shape and size.
fn styled(raw: &str, props: &mut BTreeMap<String, PropValue>) -> bool {
    let s = raw.trim();
    if let Some(at) = s.find("textTheme.") {
        let rest = &s[at + "textTheme.".len()..];
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        if let Some(copy) = rest.find(".copyWith(").map(|i| &rest[i + 1..]) {
            if let Some(c) = call(&format!("TextStyle{}", &copy["copyWith".len()..])) {
                text_style(&c, props);
            }
        }
        props.insert("style".to_string(), PropValue::Str(name));
        return true;
    }
    let Some(c) = call(s) else { return false };
    if c.name == "TextStyle" || c.name == "GoogleFonts" || c.name.starts_with("GoogleFonts.") {
        text_style(&c, props);
        return true;
    }
    if c.name.ends_with(".styleFrom") || c.name == "ButtonStyle" {
        button_style(&c, props);
        return true;
    }
    false
}

/// Props holding the text style of one text slot of a widget, and the prefix their lowered
/// values take: `titleTextStyle: TextStyle(fontSize: 18)` becomes `titleFontSize: 18`.
fn slot_style_prefix(key: &str) -> Option<&'static str> {
    Some(match key {
        "titleTextStyle" => "title",
        "subtitleTextStyle" => "subtitle",
        "leadingAndTrailingTextStyle" => "leadingAndTrailing",
        "labelStyle" => "label",
        "unselectedLabelStyle" => "unselectedLabel",
        "toolbarTextStyle" => "toolbar",
        "hintStyle" => "hint",
        "helperStyle" => "helper",
        "errorStyle" => "error",
        "counterStyle" => "counter",
        "floatingLabelStyle" => "floatingLabel",
        "selectedLabelStyle" => "selectedLabel",
        "headerStyle" => "header",
        "dayStyle" => "day",
        _ => return None,
    })
}

/// Lowers a slot's `TextStyle(...)` (or `textTheme.x`) under `prefix`: `{prefix}FontSize`,
/// `{prefix}FontWeight`, `{prefix}Color`, `{prefix}Style` (a type-scale name), and so on.
fn slot_style(prefix: &str, raw: &str, props: &mut BTreeMap<String, PropValue>) -> bool {
    let mut inner = BTreeMap::new();
    if !styled(raw, &mut inner) {
        return false;
    }
    for (key, value) in inner {
        let mut chars = key.chars();
        let Some(first) = chars.next() else { continue };
        set(props, &format!("{prefix}{}{}", first.to_ascii_uppercase(), chars.as_str()), value);
    }
    true
}

fn text_style(c: &Call, props: &mut BTreeMap<String, PropValue>) {
    for (key, value) in &c.named {
        let value = value.trim();
        match key.as_str() {
            "fontSize" | "letterSpacing" | "wordSpacing" => {
                if let Some(v) = number(value) {
                    set_num(props, key, v);
                }
            }
            "height" => {
                if let Some(v) = number(value) {
                    set_num(props, "lineHeight", v);
                }
            }
            "fontWeight" => set(props, "fontWeight", PropValue::Str(enum_member(value).unwrap_or(value).to_string())),
            "fontStyle" => set(props, "fontStyle", PropValue::Str(enum_member(value).unwrap_or(value).to_string())),
            "decoration" => set(props, "textDecoration", PropValue::Str(enum_member(value).unwrap_or(value).to_string())),
            "fontFamily" => set(props, "fontFamily", PropValue::Str(unquote(value).to_string())),
            "color" => {
                if let Some(col) = color(value) {
                    set(props, "color", PropValue::Color(col));
                }
            }
            "backgroundColor" => {
                if let Some(col) = color(value) {
                    set(props, "background", PropValue::Color(col));
                }
            }
            _ => {}
        }
    }
}

/// Unwraps `WidgetStatePropertyAll(x)`, `MaterialStatePropertyAll(x)` and `...Property.all(x)`.
fn state_value(raw: &str) -> &str {
    let s = raw.trim();
    for wrapper in ["WidgetStatePropertyAll(", "MaterialStatePropertyAll(", "WidgetStateProperty.all(", "MaterialStateProperty.all(", "WidgetStatePropertyAll<", "MaterialStatePropertyAll<"] {
        if let Some(rest) = s.strip_prefix(wrapper) {
            let rest = if wrapper.ends_with('<') { rest.split_once('(').map_or(rest, |(_, r)| r) } else { rest };
            return rest.strip_suffix(')').unwrap_or(rest).trim();
        }
    }
    s
}

fn button_style(c: &Call, props: &mut BTreeMap<String, PropValue>) {
    for (key, value) in &c.named {
        let value = state_value(value);
        match key.as_str() {
            "backgroundColor" => {
                if let Some(col) = color(value) {
                    set(props, "background", PropValue::Color(col));
                }
            }
            "foregroundColor" | "iconColor" => {
                if let Some(col) = color(value) {
                    set(props, "color", PropValue::Color(col));
                }
            }
            "padding" => {
                if let Some(edges) = edge_insets(value) {
                    set(props, "padding", PropValue::Str(edges));
                }
            }
            "elevation" => {
                if let Some(v) = number(value) {
                    set_num(props, "elevation", v);
                }
            }
            "shape" => {
                set_shape(props, value);
            }
            "side" => {
                if let Some(side) = border(value) {
                    set_border(props, side);
                }
            }
            "minimumSize" | "fixedSize" | "maximumSize" => {
                if let Some((w, h)) = size(value) {
                    let (wk, hk) = match key.as_str() {
                        "minimumSize" => ("minWidth", "minHeight"),
                        "maximumSize" => ("maxWidth", "maxHeight"),
                        _ => ("width", "height"),
                    };
                    w.into_iter().for_each(|w| set_num(props, wk, w));
                    h.into_iter().for_each(|h| set_num(props, hk, h));
                }
            }
            "textStyle" => {
                if let Some(t) = call(value) {
                    text_style(&t, props);
                }
            }
            _ => {}
        }
    }
}

/// A named constructor written as the widget's kind, such as `FilledButton.tonal`,
/// `FloatingActionButton.extended` or `SizedBox.expand`: the widget name Lumex knows for it, with
/// the props that constructor implies.
pub(super) fn constructor_kind(kind: &str, props: &mut BTreeMap<String, PropValue>) -> String {
    let Some((base, ctor)) = kind.split_once('.') else { return kind.to_string() };
    match (base, ctor) {
        ("SizedBox", "expand") => {
            set(props, "width", PropValue::Str("100%".into()));
            set(props, "height", PropValue::Str("100%".into()));
        }
        ("SizedBox", "shrink") => {
            set(props, "width", PropValue::Int(0));
            set(props, "height", PropValue::Int(0));
        }
        ("SizedBox", "square") | ("SizedBox", "fromSize") => {
            if let Some(d) = props.get("dimension").cloned() {
                set(props, "width", d.clone());
                set(props, "height", d);
            }
        }
        ("ListView" | "GridView", "horizontal") => set(props, "scrollDirection", PropValue::Str("horizontal".into())),
        _ => {}
    }
    let mut chars = ctor.chars();
    let capitalised: String = chars.next().map(|c| c.to_ascii_uppercase()).into_iter().chain(chars).collect();
    let joined = format!("{base}{capitalised}");
    if super::material_alias(&joined).is_some() {
        joined
    } else {
        base.to_string()
    }
}

/// Native kinds whose text comes from the node's label, and the Flutter props that hold it.
fn label_source(native: &str) -> Option<&'static [&'static str]> {
    Some(match native {
        "AppBar" | "ListTile" => &["title"],
        "Chip" | "Button" | "Tab" => &["label", "text"],
        "Switch" | "Radio" | "Checkbox" => &["label"],
        _ => return None,
    })
}

/// Text and icons that Flutter passes as child widgets (`ElevatedButton(child: Text('Save'))`,
/// `AppBar(title: Text('Home'))`) or as text props (`label:`, `title:`) become the node's label and
/// icon, which is where the native widgets draw them from.
pub(super) fn lift_label(native: &str, label: &mut String, props: &mut BTreeMap<String, PropValue>, children: &mut Vec<LxWidget>) {
    // `Icon "star"` (or `Icon "Icons.star"`) names its glyph in the label.
    if native == "Icon" && !label.is_empty() && !props.contains_key("icon") {
        let name = icon_name(label).unwrap_or_else(|| label.clone());
        props.insert("icon".to_string(), PropValue::Str(name));
        label.clear();
    }
    let Some(sources) = label_source(native) else { return };
    if label.is_empty() {
        for key in sources {
            if let Some(PropValue::Str(text)) = props.get(*key) {
                *label = text.clone();
                break;
            }
        }
    }
    let slot_of = |w: &LxWidget| w.props.get("slot").cloned().unwrap_or_default();
    // The single text child (or the one in the `title`/`label`/`child` slot) is the label.
    if label.is_empty() {
        let texts: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, w)| w.kind == "Text" && w.children.is_empty() && matches!(slot_of(w).as_str(), "" | "child" | "title" | "label"))
            .map(|(i, _)| i)
            .collect();
        let others = children.len() - texts.len();
        let lone_child = texts.len() == 1 && (others == 0 || native == "AppBar");
        if lone_child {
            let text = children.remove(texts[0]);
            *label = text.label.clone();
            for key in ["fontSize", "fontWeight", "style", "color"] {
                if let Some(v) = text.props.get(key) {
                    props.entry(key.to_string()).or_insert_with(|| super::parse_prop_value(v));
                }
            }
        }
    }
    // A ListTile has no free child: with a title, a lone text child is its subtitle.
    if native == "ListTile" && !label.is_empty() && !props.contains_key("subtitle") {
        if let [only] = children.as_slice() {
            if only.kind == "Text" && only.children.is_empty() && matches!(slot_of(only).as_str(), "" | "subtitle") {
                props.insert("subtitle".to_string(), PropValue::Str(only.label.clone()));
                children.clear();
            }
        }
    }
    // An icon in a button's `icon` slot (`ElevatedButton.icon(icon: Icon(...))`) or an AppBar's
    // leading icon. Unslotted icon children stay children: they keep their own size and colour.
    if !props.contains_key("icon") && native != "AppBar" {
        if let Some(i) = children.iter().position(|w| w.kind == "Icon" && w.children.is_empty() && slot_of(w) == "icon") {
            let name = icon_from_widget(&children[i]);
            if let Some(name) = name {
                children.remove(i);
                props.insert("icon".to_string(), PropValue::Str(name));
            }
        }
    }
    if native == "AppBar" && !props.contains_key("leading") {
        if let Some(i) = children.iter().position(|w| w.kind == "Icon" && slot_of(w) == "leading") {
            if let Some(name) = icon_from_widget(&children[i]) {
                children.remove(i);
                props.insert("leading".to_string(), PropValue::Str(name));
            }
        }
    }
}

fn icon_from_widget(w: &LxWidget) -> Option<String> {
    let raw = w.props.get("icon").cloned().unwrap_or_else(|| w.label.clone());
    if raw.is_empty() {
        return None;
    }
    Some(icon_name(&raw).unwrap_or(raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalized(kind: &str, pairs: &[(&str, &str)]) -> BTreeMap<String, PropValue> {
        let mut props: BTreeMap<String, PropValue> = pairs.iter().map(|(k, v)| (k.to_string(), PropValue::Str(v.to_string()))).collect();
        normalize(kind, &mut props);
        props
    }

    fn rgb(v: Option<&PropValue>) -> Option<(u8, u8, u8, u8)> {
        match v? {
            PropValue::Color(c) => Some((c.r, c.g, c.b, c.a)),
            _ => None,
        }
    }

    #[test]
    fn edge_insets_constructors_become_top_right_bottom_left() {
        assert_eq!(edge_insets("EdgeInsets.all(8)").as_deref(), Some("8 8 8 8"));
        assert_eq!(edge_insets("EdgeInsets.symmetric(horizontal: 16, vertical: 4)").as_deref(), Some("4 16 4 16"));
        assert_eq!(edge_insets("EdgeInsets.only(left: 2, bottom: 6.5)").as_deref(), Some("0 0 6.5 2"));
        assert_eq!(edge_insets("EdgeInsets.fromLTRB(1, 2, 3, 4)").as_deref(), Some("2 3 4 1"));
        assert_eq!(edge_insets("EdgeInsetsDirectional.only(start: 12)").as_deref(), Some("0 0 0 12"));
        assert_eq!(edge_insets("EdgeInsets.zero").as_deref(), Some("0 0 0 0"));
    }

    #[test]
    fn flutter_colours_parse_with_opacity() {
        assert_eq!(color("Color(0xFF2196F3)").map(|c| (c.r, c.g, c.b, c.a)), Some((0x21, 0x96, 0xF3, 255)));
        assert_eq!(color("Color(0x802196F3)").map(|c| c.a), Some(0x80));
        assert_eq!(color("Color.fromARGB(255, 10, 20, 30)").map(|c| (c.r, c.g, c.b)), Some((10, 20, 30)));
        assert_eq!(color("Color.fromRGBO(10, 20, 30, 0.5)").map(|c| c.a), Some(128));
        let shade = color("Colors.blue.shade200").map(|c| (c.r, c.g, c.b));
        assert!(shade.is_some());
        assert_eq!(color("Colors.blue[200]").map(|c| (c.r, c.g, c.b)), shade);
        assert_eq!(color("Colors.black.withOpacity(0.5)").map(|c| c.a), Some(128));
        assert_eq!(color("Colors.white.withValues(alpha: 0.25)").map(|c| c.a), Some(64));
    }

    #[test]
    fn a_box_decoration_spreads_into_fill_radius_border_and_shadow() {
        let props = normalized(
            "Container",
            &[(
                "decoration",
                "BoxDecoration(color: Color(0xFF112233), borderRadius: BorderRadius.circular(12), border: Border.all(color: Colors.red, width: 2), boxShadow: [BoxShadow(blurRadius: 8, color: Colors.black26)])",
            )],
        );
        assert_eq!(rgb(props.get("background")), Some((0x11, 0x22, 0x33, 255)));
        assert_eq!(props.get("borderRadius"), Some(&PropValue::Float(12.0)));
        assert_eq!(props.get("borderWidth"), Some(&PropValue::Float(2.0)));
        assert!(rgb(props.get("borderColor")).is_some());
        assert_eq!(props.get("elevation"), Some(&PropValue::Float(4.0)));
        assert!(!props.contains_key("decoration"));
    }

    #[test]
    fn slot_text_styles_lower_under_their_slot_prefix() {
        let props = normalized("ListTile", &[("titleTextStyle", "TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: Colors.red)"), ("subtitleTextStyle", "Theme.of(context).textTheme.bodySmall")]);
        assert!(matches!(props.get("titleFontSize"), Some(PropValue::Float(v)) if *v == 18.0) || props.get("titleFontSize") == Some(&PropValue::Int(18)));
        assert!(matches!(props.get("titleColor"), Some(PropValue::Color(_))));
        assert_eq!(props.get("titleFontWeight"), Some(&PropValue::Str("w600".into())));
        assert_eq!(props.get("subtitleStyle"), Some(&PropValue::Str("bodySmall".into())));
        assert!(!props.contains_key("titleTextStyle") && !props.contains_key("subtitleTextStyle"));
    }

    #[test]
    fn visual_density_lowers_to_density_units() {
        let compact = normalized("ListTile", &[("visualDensity", "VisualDensity.compact")]);
        assert_eq!((compact.get("densityX"), compact.get("densityY")), (Some(&PropValue::Float(-2.0)), Some(&PropValue::Float(-2.0))));
        let custom = normalized("ListTile", &[("visualDensity", "VisualDensity(horizontal: 0, vertical: -4)")]);
        assert_eq!(custom.get("densityY"), Some(&PropValue::Float(-4.0)));
    }

    #[test]
    fn a_circle_shape_and_a_gradient_are_kept() {
        let props = normalized("Container", &[("decoration", "BoxDecoration(shape: BoxShape.circle, gradient: LinearGradient(colors: [Colors.red, Colors.blue], begin: Alignment.topCenter, end: Alignment.bottomCenter))")]);
        assert_eq!(props.get("borderRadius"), Some(&PropValue::Float(FULL_ROUND)));
        assert!(matches!(props.get("gradient"), Some(PropValue::List(l)) if l.len() == 2));
        assert_eq!(props.get("gradientBegin"), Some(&PropValue::Str("topCenter".into())));
    }

    #[test]
    fn a_containers_colour_is_its_fill_and_its_alignment_places_the_child() {
        let props = normalized("Container", &[("color", "Colors.amber"), ("alignment", "Alignment.bottomRight")]);
        assert!(props.get("color").is_none());
        assert!(rgb(props.get("background")).is_some());
        assert_eq!(props.get("alignment"), Some(&PropValue::Str("bottomRight".into())));
        assert_eq!(props.get("mainAxisAlignment"), Some(&PropValue::Str("end".into())));
        assert_eq!(props.get("crossAxisAlignment"), Some(&PropValue::Str("end".into())));
    }

    #[test]
    fn a_texts_colour_stays_its_text_colour() {
        let props = normalized("Text", &[("color", "Colors.amber")]);
        assert!(rgb(props.get("color")).is_some());
        assert!(props.get("background").is_none());
    }

    #[test]
    fn box_constraints_become_size_limits() {
        let props = normalized("Container", &[("constraints", "BoxConstraints(minWidth: 40, maxWidth: double.infinity, maxHeight: 200)")]);
        assert_eq!(props.get("minWidth"), Some(&PropValue::Float(40.0)));
        assert_eq!(props.get("maxHeight"), Some(&PropValue::Float(200.0)));
        assert!(props.get("maxWidth").is_none());
        let tight = normalized("ConstrainedBox", &[("constraints", "BoxConstraints.tightFor(width: 64, height: 32)")]);
        assert_eq!(tight.get("width"), Some(&PropValue::Float(64.0)));
        let expand = normalized("ConstrainedBox", &[("constraints", "BoxConstraints.expand(height: 10)")]);
        assert_eq!(expand.get("width"), Some(&PropValue::Str("100%".into())));
        assert_eq!(expand.get("height"), Some(&PropValue::Float(10.0)));
    }

    #[test]
    fn a_text_style_spreads_into_font_props_and_a_theme_style_keeps_its_name() {
        let props = normalized("Text", &[("style", "TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: Colors.teal, height: 1.4, letterSpacing: 0.5)")]);
        assert_eq!(props.get("fontSize"), Some(&PropValue::Float(18.0)));
        assert_eq!(props.get("fontWeight"), Some(&PropValue::Str("w600".into())));
        assert_eq!(props.get("lineHeight"), Some(&PropValue::Float(1.4)));
        assert_eq!(props.get("letterSpacing"), Some(&PropValue::Float(0.5)));
        assert!(rgb(props.get("color")).is_some());
        assert!(props.get("style").is_none());
        let themed = normalized("Text", &[("style", "Theme.of(context).textTheme.titleLarge?.copyWith(fontWeight: FontWeight.bold)")]);
        assert_eq!(themed.get("style"), Some(&PropValue::Str("titleLarge".into())));
        assert_eq!(themed.get("fontWeight"), Some(&PropValue::Str("bold".into())));
    }

    #[test]
    fn a_button_style_spreads_into_colours_padding_and_shape() {
        let props = normalized(
            "ElevatedButton",
            &[("style", "ElevatedButton.styleFrom(backgroundColor: Colors.indigo, foregroundColor: Colors.white, padding: EdgeInsets.all(20), shape: StadiumBorder(), minimumSize: Size(120, 48))")],
        );
        assert!(rgb(props.get("background")).is_some());
        assert!(rgb(props.get("color")).is_some());
        assert_eq!(props.get("padding"), Some(&PropValue::Str("20 20 20 20".into())));
        assert_eq!(props.get("borderRadius"), Some(&PropValue::Float(FULL_ROUND)));
        assert_eq!(props.get("minWidth"), Some(&PropValue::Float(120.0)));
        let states = normalized("TextButton", &[("style", "ButtonStyle(backgroundColor: WidgetStatePropertyAll(Colors.red))")]);
        assert!(rgb(states.get("background")).is_some());
    }

    #[test]
    fn a_shape_on_a_card_sets_its_radius_and_outline() {
        let props = normalized("Card", &[("shape", "RoundedRectangleBorder(borderRadius: BorderRadius.circular(20), side: BorderSide(color: Colors.grey, width: 1.5))")]);
        assert_eq!(props.get("borderRadius"), Some(&PropValue::Float(20.0)));
        assert_eq!(props.get("borderWidth"), Some(&PropValue::Float(1.5)));
    }

    #[test]
    fn input_decoration_spreads_into_field_props() {
        let props = normalized(
            "TextField",
            &[("decoration", "InputDecoration(labelText: 'Email', hintText: 'you@example.com', prefixIcon: Icon(Icons.email_outlined), helperText: 'Work address', border: OutlineInputBorder(borderRadius: BorderRadius.circular(4)))")],
        );
        assert_eq!(props.get("labelText"), Some(&PropValue::Str("Email".into())));
        assert_eq!(props.get("hintText"), Some(&PropValue::Str("you@example.com".into())));
        assert_eq!(props.get("prefixIcon"), Some(&PropValue::Str("email".into())));
        assert_eq!(props.get("helperText"), Some(&PropValue::Str("Work address".into())));
        assert_eq!(props.get("borderRadius"), Some(&PropValue::Float(4.0)));
    }

    #[test]
    fn enums_icons_text_widgets_and_durations_are_unwrapped() {
        let props = normalized(
            "Column",
            &[
                ("mainAxisAlignment", "MainAxisAlignment.spaceBetween"),
                ("icon", "Icon(Icons.add)"),
                ("title", "Text('Hello')"),
                ("duration", "Duration(milliseconds: 250)"),
                ("scrollDirection", "Axis.horizontal"),
                ("padding", "EdgeInsets.all(4)"),
                ("hintText", "Type.here"),
            ],
        );
        assert_eq!(props.get("mainAxisAlignment"), Some(&PropValue::Str("spaceBetween".into())));
        assert_eq!(props.get("icon"), Some(&PropValue::Str("add".into())));
        assert_eq!(props.get("title"), Some(&PropValue::Str("Hello".into())));
        assert_eq!(props.get("duration"), Some(&PropValue::Int(250)));
        assert_eq!(props.get("scrollDirection"), Some(&PropValue::Str("horizontal".into())));
        assert_eq!(props.get("padding"), Some(&PropValue::Str("4 4 4 4".into())));
        // Text the user reads is left alone.
        assert_eq!(props.get("hintText"), Some(&PropValue::Str("Type.here".into())));
    }

    #[test]
    fn only_whole_calls_are_calls() {
        assert!(call("EdgeInsets.all(8)").is_some());
        assert!(call("EdgeInsets.all(8) + EdgeInsets.all(2)").is_none());
        assert!(call("lower(8)").is_none());
        assert!(call("Text('a, b')").is_some_and(|c| c.positional.len() == 1));
    }

    #[test]
    fn named_constructors_map_to_known_widgets() {
        let mut props = BTreeMap::new();
        assert_eq!(constructor_kind("FilledButton.tonal", &mut props), "FilledButtonTonal");
        assert_eq!(constructor_kind("FloatingActionButton.extended", &mut props), "FloatingActionButtonExtended");
        assert_eq!(constructor_kind("ListView.builder", &mut props), "ListView");
        assert_eq!(constructor_kind("SizedBox.expand", &mut props), "SizedBox");
        assert_eq!(props.get("width"), Some(&PropValue::Str("100%".into())));
    }
}
