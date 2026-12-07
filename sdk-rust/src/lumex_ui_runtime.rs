/// Lumex UI Runtime — dynamic rendering engine for all 10 platforms.
///
/// Provides:
///  - Dynamic props:  change color/style/value at runtime, triggers re-render
///  - Dynamic events: bind, rebind, unbind handlers at runtime
///  - Animation:      platform-native curves (M3, iOS spring, Fluent, ArkUI)
///  - Theme runtime:  live token updates for all 10 platforms
///  - Custom widgets: users register their own widget types that compose builtins
///  - Diff engine:    computes minimal patch list between two widget trees
///  - Platform bridge:dispatches patches to LumexDart/WinUI3/ArkTS/LVGL renderers
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::lumex_platform_renderer::{
    LumexPlatform, RenderContext, RenderError, RenderOutput, WidgetNode,
};

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 1 — DYNAMIC PROP SYSTEM
// ═══════════════════════════════════════════════════════════════════════════════

/// Every widget property is typed.  Values can be literals or reactive bindings
/// to a StateStore entry — when the store changes the widget auto-re-renders.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum PropValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Color(ColorValue),
    EdgeInsets(EdgeInsetsValue),
    Size(f64, f64),       // width, height
    Offset(f64, f64),     // x, y
    Duration(u64),        // milliseconds
    Curve(EasingCurve),
    TextStyle(TextStyleValue),
    List(Vec<PropValue>),
    Map(HashMap<String, PropValue>),
    /// Reference into a StateStore — resolved at render time
    Binding(String),
    /// A child widget tree embedded as a prop value
    Widget(Box<WidgetNode>),
}

impl PartialEq for PropValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (PropValue::Null, PropValue::Null) => true,
            (PropValue::Bool(a), PropValue::Bool(b)) => a == b,
            (PropValue::Int(a), PropValue::Int(b)) => a == b,
            (PropValue::Float(a), PropValue::Float(b)) => a == b,
            (PropValue::Str(a), PropValue::Str(b)) => a == b,
            (PropValue::Color(a), PropValue::Color(b)) => a == b,
            (PropValue::EdgeInsets(a), PropValue::EdgeInsets(b)) => a == b,
            (PropValue::Size(aw,ah), PropValue::Size(bw,bh)) => aw==bw && ah==bh,
            (PropValue::Offset(ax,ay), PropValue::Offset(bx,by)) => ax==bx && ay==by,
            (PropValue::Duration(a), PropValue::Duration(b)) => a == b,
            (PropValue::Curve(a), PropValue::Curve(b)) => a == b,
            (PropValue::TextStyle(_), PropValue::TextStyle(_)) => false, // deep compare not needed
            (PropValue::List(a), PropValue::List(b)) => a == b,
            (PropValue::Binding(a), PropValue::Binding(b)) => a == b,
            (PropValue::Widget(_), PropValue::Widget(_)) => false, // widget nodes compared by id elsewhere
            _ => false,
        }
    }
}

impl PropValue {
    pub fn color(r: u8, g: u8, b: u8, a: u8) -> Self {
        PropValue::Color(ColorValue { r, g, b, a })
    }

    pub fn from_hex(hex: u32) -> Self {
        PropValue::Color(ColorValue {
            a: ((hex >> 24) & 0xFF) as u8,
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
        })
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self { PropValue::Bool(v) => Some(*v), _ => None }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            PropValue::Float(v) => Some(*v),
            PropValue::Int(v) => Some(*v as f64),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { PropValue::Str(v) => Some(v.as_str()), _ => None }
    }
    pub fn as_color(&self) -> Option<&ColorValue> {
        match self { PropValue::Color(c) => Some(c), _ => None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColorValue { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }

impl ColorValue {
    pub fn to_dart(&self) -> String {
        format!("Color(0x{:02X}{:02X}{:02X}{:02X})", self.a, self.r, self.g, self.b)
    }
    pub fn to_css(&self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("rgba({},{},{},{:.3})", self.r, self.g, self.b, self.a as f32 / 255.0)
        }
    }
    pub fn to_winui(&self) -> String {
        format!("#{:02X}{:02X}{:02X}{:02X}", self.a, self.r, self.g, self.b)
    }
    pub fn to_arkts(&self) -> String {
        format!("'#{:02X}{:02X}{:02X}'", self.r, self.g, self.b)
    }
    pub fn to_lvgl(&self) -> String {
        format!("lv_color_make({}, {}, {})", self.r, self.g, self.b)
    }
    pub fn lerp(&self, other: &ColorValue, t: f64) -> ColorValue {
        let t = t.clamp(0.0, 1.0);
        ColorValue {
            r: (self.r as f64 + (other.r as f64 - self.r as f64) * t) as u8,
            g: (self.g as f64 + (other.g as f64 - self.g as f64) * t) as u8,
            b: (self.b as f64 + (other.b as f64 - self.b as f64) * t) as u8,
            a: (self.a as f64 + (other.a as f64 - self.a as f64) * t) as u8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EdgeInsetsValue {
    pub top: f64, pub right: f64, pub bottom: f64, pub left: f64,
}
impl EdgeInsetsValue {
    pub fn all(v: f64) -> Self { Self { top: v, right: v, bottom: v, left: v } }
    pub fn symmetric(vertical: f64, horizontal: f64) -> Self {
        Self { top: vertical, right: horizontal, bottom: vertical, left: horizontal }
    }
    pub fn to_dart(&self) -> String {
        if self.top == self.right && self.right == self.bottom && self.bottom == self.left {
            format!("EdgeInsets.all({})", self.top)
        } else {
            format!("EdgeInsets.fromLTRB({}, {}, {}, {})", self.left, self.top, self.right, self.bottom)
        }
    }
    pub fn to_css(&self) -> String {
        format!("{}px {}px {}px {}px", self.top, self.right, self.bottom, self.left)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextStyleValue {
    pub font_family: Option<String>,
    pub font_size: Option<f64>,
    pub font_weight: Option<String>, // "w400", "w700", "bold"
    pub font_style: Option<String>,  // "normal", "italic"
    pub color: Option<ColorValue>,
    pub letter_spacing: Option<f64>,
    pub line_height: Option<f64>,
    pub decoration: Option<String>,  // "underline", "lineThrough", "overline"
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 2 — REACTIVE STATE STORE
// ═══════════════════════════════════════════════════════════════════════════════

pub type StateListener = Arc<dyn Fn(&str, &PropValue) + Send + Sync>;

/// Reactive key-value store. Widget prop `Binding("key")` auto-tracks the key.
/// When a value changes all registered listeners are notified.
pub struct StateStore {
    values: RwLock<HashMap<String, PropValue>>,
    listeners: RwLock<HashMap<String, Vec<StateListener>>>,
}

impl StateStore {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            values: RwLock::new(HashMap::new()),
            listeners: RwLock::new(HashMap::new()),
        })
    }

    pub fn set(&self, key: &str, value: PropValue) {
        {
            let mut vals = self.values.write().unwrap();
            vals.insert(key.to_string(), value.clone());
        }
        let listeners = self.listeners.read().unwrap();
        if let Some(fns) = listeners.get(key) {
            for f in fns { f(key, &value); }
        }
    }

    pub fn get(&self, key: &str) -> Option<PropValue> {
        self.values.read().unwrap().get(key).cloned()
    }

    pub fn get_or(&self, key: &str, default: PropValue) -> PropValue {
        self.values.read().unwrap().get(key).cloned().unwrap_or(default)
    }

    pub fn subscribe(&self, key: &str, listener: StateListener) {
        self.listeners.write().unwrap()
            .entry(key.to_string()).or_default().push(listener);
    }

    pub fn unsubscribe_all(&self, key: &str) {
        self.listeners.write().unwrap().remove(key);
    }

    pub fn resolve(&self, value: &PropValue) -> PropValue {
        match value {
            PropValue::Binding(key) => self.get(key).unwrap_or(PropValue::Null),
            other => other.clone(),
        }
    }

    /// Batch update — only fires listeners once per key at end.
    pub fn batch(&self, updates: Vec<(&str, PropValue)>) {
        let mut changed: Vec<(String, PropValue)> = Vec::new();
        {
            let mut vals = self.values.write().unwrap();
            for (key, val) in updates {
                vals.insert(key.to_string(), val.clone());
                changed.push((key.to_string(), val));
            }
        }
        let listeners = self.listeners.read().unwrap();
        for (key, val) in &changed {
            if let Some(fns) = listeners.get(key.as_str()) {
                for f in fns { f(key, val); }
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 3 — EVENT SYSTEM
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventPayload {
    pub event_type: String,
    pub widget_id: String,
    pub data: HashMap<String, serde_json::Value>,
}

pub type EventHandlerFn = Arc<dyn Fn(EventPayload) + Send + Sync>;

/// Per-widget event binding. Each slot holds an ordered list of handlers.
/// Handlers can be added, removed, or replaced by name at runtime.
pub struct EventBus {
    /// widget_id -> event_name -> [(handler_id, fn)]
    handlers: RwLock<HashMap<String, HashMap<String, Vec<(String, EventHandlerFn)>>>>,
}

impl EventBus {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { handlers: RwLock::new(HashMap::new()) })
    }

    /// Bind a handler to widget_id::event_name. handler_id lets you rebind/unbind later.
    pub fn bind(&self, widget_id: &str, event: &str, handler_id: &str, f: EventHandlerFn) {
        let mut h = self.handlers.write().unwrap();
        h.entry(widget_id.to_string())
            .or_default()
            .entry(event.to_string())
            .or_default()
            .push((handler_id.to_string(), f));
    }

    /// Replace the handler with the given handler_id; keeps other handlers for same event.
    pub fn rebind(&self, widget_id: &str, event: &str, handler_id: &str, f: EventHandlerFn) {
        let mut h = self.handlers.write().unwrap();
        if let Some(events) = h.get_mut(widget_id) {
            if let Some(handlers) = events.get_mut(event) {
                for entry in handlers.iter_mut() {
                    if entry.0 == handler_id {
                        entry.1 = f;
                        return;
                    }
                }
                // Not found — append as new
                handlers.push((handler_id.to_string(), f));
            }
        }
    }

    /// Remove a specific handler by handler_id.
    pub fn unbind(&self, widget_id: &str, event: &str, handler_id: &str) {
        let mut h = self.handlers.write().unwrap();
        if let Some(events) = h.get_mut(widget_id) {
            if let Some(handlers) = events.get_mut(event) {
                handlers.retain(|(id, _)| id != handler_id);
            }
        }
    }

    /// Remove all handlers for a widget.
    pub fn unbind_widget(&self, widget_id: &str) {
        self.handlers.write().unwrap().remove(widget_id);
    }

    /// Dispatch an event — calls all handlers in registration order.
    pub fn dispatch(&self, payload: EventPayload) {
        let h = self.handlers.read().unwrap();
        if let Some(events) = h.get(&payload.widget_id) {
            if let Some(handlers) = events.get(&payload.event_type) {
                for (_, f) in handlers { f(payload.clone()); }
            }
        }
    }

    /// List all bound events for a widget (useful for IDE tooling).
    pub fn list_events(&self, widget_id: &str) -> Vec<String> {
        self.handlers.read().unwrap()
            .get(widget_id)
            .map(|e| e.keys().cloned().collect())
            .unwrap_or_default()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 4 — ANIMATION RUNTIME
// ═══════════════════════════════════════════════════════════════════════════════

/// Platform-native easing curves.
/// Each platform has its own motion language — we map to the right curve per target.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EasingCurve {
    // Generic
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    // Material You (Android / Web)
    M3Emphasized,          // cubic-bezier(0.2, 0, 0, 1.0)
    M3EmphasizedDecelerate,// cubic-bezier(0.05, 0.7, 0.1, 1.0)
    M3EmphasizedAccelerate,// cubic-bezier(0.3, 0, 0.8, 0.15)
    M3Standard,            // cubic-bezier(0.2, 0, 0, 1.0)
    M3StandardDecelerate,  // cubic-bezier(0, 0, 0, 1)
    M3StandardAccelerate,  // cubic-bezier(0.3, 0, 1, 1)
    // iOS / macOS (spring-based)
    IOSSpringDefault,      // spring(damping:0.825, response:0.55)
    IOSSpringBouncy,       // spring(damping:0.7, response:0.4)
    IOSSpringSmooth,       // spring(damping:1.0, response:0.5)
    IOSEaseInOut,          // kCAMediaTimingFunctionEaseInEaseOut
    // Windows Fluent
    FluentFastInFastOut,   // cubic-bezier(0.9, 0.1, 0.1, 0.9)
    FluentFastInSlowOut,   // cubic-bezier(0.1, 0.9, 0.2, 1.0)
    FluentSlowInFastOut,   // cubic-bezier(0.8, 0, 1.0, 0.1)
    FluentPointToPoint,    // cubic-bezier(0.6, 0.04, 0.98, 0.335)
    // HarmonyOS ArkUI
    ArkUIInterpolatingSpring(f64, f64, f64, f64), // velocity, mass, stiffness, damping
    ArkUIFriction(f64),    // friction coefficient
    ArkUIResponsive,
    // Cubic bezier (custom)
    CubicBezier(f64, f64, f64, f64), // p1x, p1y, p2x, p2y
}

impl EasingCurve {
    pub fn to_dart(&self) -> String {
        match self {
            EasingCurve::Linear => "Curves.linear".into(),
            EasingCurve::EaseIn => "Curves.easeIn".into(),
            EasingCurve::EaseOut => "Curves.easeOut".into(),
            EasingCurve::EaseInOut => "Curves.easeInOut".into(),
            EasingCurve::M3Emphasized => "Curves.easeInOutCubicEmphasized".into(),
            EasingCurve::M3EmphasizedDecelerate => "Curves.decelerateEasing".into(),
            EasingCurve::M3EmphasizedAccelerate => "Curves.accelerateEasing".into(),
            EasingCurve::M3Standard => "Curves.easeInOutCubic".into(),
            EasingCurve::M3StandardDecelerate => "Curves.decelerateEasing".into(),
            EasingCurve::M3StandardAccelerate => "Curves.accelerateEasing".into(),
            EasingCurve::IOSSpringDefault => "Curves.elasticOut".into(),
            EasingCurve::IOSSpringBouncy => "Curves.bounceOut".into(),
            EasingCurve::IOSSpringSmooth => "Curves.easeOutQuart".into(),
            EasingCurve::IOSEaseInOut => "Curves.easeInOut".into(),
            EasingCurve::FluentFastInFastOut => "Curves.fastLinearToSlowEaseIn".into(),
            EasingCurve::FluentFastInSlowOut => "Curves.easeOutExpo".into(),
            EasingCurve::FluentSlowInFastOut => "Curves.easeInExpo".into(),
            EasingCurve::FluentPointToPoint => "Curves.easeInOutSine".into(),
            EasingCurve::ArkUIResponsive => "Curves.easeOut".into(),
            EasingCurve::ArkUIInterpolatingSpring(_, _, s, d) =>
                format!("SpringSimulation({}, {})", s, d),
            EasingCurve::ArkUIFriction(f) => format!("Curves.easeOutExpo /* friction:{} */", f),
            EasingCurve::CubicBezier(p1x, p1y, p2x, p2y) =>
                format!("Cubic({}, {}, {}, {})", p1x, p1y, p2x, p2y),
        }
    }

    pub fn to_css(&self) -> String {
        match self {
            EasingCurve::Linear => "linear".into(),
            EasingCurve::EaseIn => "ease-in".into(),
            EasingCurve::EaseOut => "ease-out".into(),
            EasingCurve::EaseInOut => "ease-in-out".into(),
            EasingCurve::M3Emphasized => "cubic-bezier(0.2, 0, 0, 1)".into(),
            EasingCurve::M3EmphasizedDecelerate => "cubic-bezier(0.05, 0.7, 0.1, 1)".into(),
            EasingCurve::M3EmphasizedAccelerate => "cubic-bezier(0.3, 0, 0.8, 0.15)".into(),
            EasingCurve::M3Standard => "cubic-bezier(0.2, 0, 0, 1)".into(),
            EasingCurve::FluentFastInFastOut => "cubic-bezier(0.9, 0.1, 0.1, 0.9)".into(),
            EasingCurve::FluentFastInSlowOut => "cubic-bezier(0.1, 0.9, 0.2, 1)".into(),
            EasingCurve::CubicBezier(p1x,p1y,p2x,p2y) =>
                format!("cubic-bezier({}, {}, {}, {})", p1x, p1y, p2x, p2y),
            _ => "ease".into(),
        }
    }

    pub fn to_winui(&self) -> String {
        match self {
            EasingCurve::Linear => "LinearEase".into(),
            EasingCurve::EaseIn => "PowerEase { Power=2, EasingMode=EaseIn }".into(),
            EasingCurve::EaseOut => "PowerEase { Power=2, EasingMode=EaseOut }".into(),
            EasingCurve::EaseInOut => "PowerEase { Power=2, EasingMode=EaseInOut }".into(),
            EasingCurve::FluentFastInFastOut => "CubicEase { EasingMode=EaseInOut }".into(),
            EasingCurve::FluentFastInSlowOut => "PowerEase { Power=5, EasingMode=EaseOut }".into(),
            EasingCurve::FluentSlowInFastOut => "PowerEase { Power=5, EasingMode=EaseIn }".into(),
            _ => "CubicEase { EasingMode=EaseInOut }".into(),
        }
    }

    pub fn to_arkts(&self) -> String {
        match self {
            EasingCurve::Linear => "Curve.Linear".into(),
            EasingCurve::EaseIn => "Curve.EaseIn".into(),
            EasingCurve::EaseOut => "Curve.EaseOut".into(),
            EasingCurve::EaseInOut => "Curve.EaseInOut".into(),
            EasingCurve::ArkUIResponsive => "Curve.Responsive".into(),
            EasingCurve::ArkUIFriction(f) => format!("curves.friction({})", f),
            EasingCurve::ArkUIInterpolatingSpring(v, m, s, d) =>
                format!("curves.interpolatingSpring({}, {}, {}, {})", v, m, s, d),
            _ => "Curve.EaseInOut".into(),
        }
    }

    /// Evaluate the curve at t ∈ [0,1]. Returns a value in [0,1].
    pub fn evaluate(&self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            EasingCurve::Linear => t,
            EasingCurve::EaseIn => t * t,
            EasingCurve::EaseOut => t * (2.0 - t),
            EasingCurve::EaseInOut => {
                if t < 0.5 { 2.0 * t * t } else { -1.0 + (4.0 - 2.0 * t) * t }
            }
            EasingCurve::M3Emphasized | EasingCurve::M3Standard =>
                cubic_bezier(0.2, 0.0, 0.0, 1.0, t),
            EasingCurve::M3EmphasizedDecelerate =>
                cubic_bezier(0.05, 0.7, 0.1, 1.0, t),
            EasingCurve::M3EmphasizedAccelerate =>
                cubic_bezier(0.3, 0.0, 0.8, 0.15, t),
            EasingCurve::FluentFastInFastOut =>
                cubic_bezier(0.9, 0.1, 0.1, 0.9, t),
            EasingCurve::FluentFastInSlowOut =>
                cubic_bezier(0.1, 0.9, 0.2, 1.0, t),
            EasingCurve::FluentSlowInFastOut =>
                cubic_bezier(0.8, 0.0, 1.0, 0.1, t),
            EasingCurve::IOSSpringDefault | EasingCurve::IOSSpringBouncy => {
                // Approximate damped spring: x(t) = 1 - e^(-6t) * cos(2πt)
                let decay = 6.0;
                1.0 - (-decay * t).exp() * (std::f64::consts::TAU * t).cos()
            }
            EasingCurve::CubicBezier(p1x, p1y, p2x, p2y) =>
                cubic_bezier(*p1x, *p1y, *p2x, *p2y, t),
            _ => cubic_bezier(0.4, 0.0, 0.2, 1.0, t),
        }
    }
}

/// Numerical cubic-bezier solver (Newton-Raphson, matches browser behaviour).
fn cubic_bezier(p1x: f64, p1y: f64, p2x: f64, p2y: f64, t: f64) -> f64 {
    let cx = 3.0 * p1x;
    let bx = 3.0 * (p2x - p1x) - cx;
    let ax = 1.0 - cx - bx;
    let cy = 3.0 * p1y;
    let by = 3.0 * (p2y - p1y) - cy;
    let ay = 1.0 - cy - by;
    // Solve for x parameter that gives the desired t
    let mut u = t;
    for _ in 0..8 {
        let x_val = ((ax * u + bx) * u + cx) * u - t;
        let dx = (3.0 * ax * u + 2.0 * bx) * u + cx;
        if dx.abs() < 1e-10 { break; }
        u -= x_val / dx;
    }
    ((ay * u + by) * u + cy) * u
}

/// Spec for a single animation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationSpec {
    pub prop: String,
    pub from: PropValue,
    pub to: PropValue,
    pub duration_ms: u64,
    pub curve: EasingCurve,
    pub delay_ms: u64,
    pub repeat: AnimationRepeat,
    pub reverse_on_repeat: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AnimationRepeat {
    Once,
    Count(u32),
    Infinite,
}

/// Runtime state of one running animation.
#[derive(Debug, Clone)]
pub struct AnimationState {
    pub spec: AnimationSpec,
    pub elapsed_ms: u64,
    pub iteration: u32,
    pub running: bool,
    pub finished: bool,
}

impl AnimationState {
    pub fn new(spec: AnimationSpec) -> Self {
        Self { spec, elapsed_ms: 0, iteration: 0, running: false, finished: false }
    }

    /// Advance by delta_ms. Returns the interpolated PropValue for this frame.
    pub fn tick(&mut self, delta_ms: u64) -> PropValue {
        if self.finished || !self.running { return self.spec.to.clone(); }
        if self.elapsed_ms < self.spec.delay_ms {
            self.elapsed_ms += delta_ms;
            return self.spec.from.clone();
        }
        let active_elapsed = self.elapsed_ms.saturating_sub(self.spec.delay_ms);
        self.elapsed_ms += delta_ms;
        let raw_t = active_elapsed as f64 / self.spec.duration_ms.max(1) as f64;
        let (t, done_iter) = if raw_t >= 1.0 { (1.0, true) } else { (raw_t, false) };
        let curved_t = if self.reverse_on_repeat() && self.iteration % 2 == 1 {
            self.spec.curve.evaluate(1.0 - t)
        } else {
            self.spec.curve.evaluate(t)
        };

        if done_iter {
            self.iteration += 1;
            match &self.spec.repeat {
                AnimationRepeat::Once => { self.finished = true; }
                AnimationRepeat::Count(n) if self.iteration >= *n => { self.finished = true; }
                _ => { self.elapsed_ms = self.spec.delay_ms; }
            }
        }

        interpolate_prop(&self.spec.from, &self.spec.to, curved_t)
    }

    fn reverse_on_repeat(&self) -> bool { self.spec.reverse_on_repeat }
}

fn interpolate_prop(from: &PropValue, to: &PropValue, t: f64) -> PropValue {
    match (from, to) {
        (PropValue::Float(a), PropValue::Float(b)) =>
            PropValue::Float(a + (b - a) * t),
        (PropValue::Int(a), PropValue::Int(b)) =>
            PropValue::Int((*a as f64 + (*b as f64 - *a as f64) * t) as i64),
        (PropValue::Color(a), PropValue::Color(b)) =>
            PropValue::Color(a.lerp(b, t)),
        (PropValue::Size(aw, ah), PropValue::Size(bw, bh)) =>
            PropValue::Size(aw + (bw - aw) * t, ah + (bh - ah) * t),
        (PropValue::Offset(ax, ay), PropValue::Offset(bx, by)) =>
            PropValue::Offset(ax + (bx - ax) * t, ay + (by - ay) * t),
        (PropValue::EdgeInsets(a), PropValue::EdgeInsets(b)) =>
            PropValue::EdgeInsets(EdgeInsetsValue {
                top:    a.top    + (b.top    - a.top)    * t,
                right:  a.right  + (b.right  - a.right)  * t,
                bottom: a.bottom + (b.bottom - a.bottom) * t,
                left:   a.left   + (b.left   - a.left)   * t,
            }),
        // Non-interpolatable types snap at t=0.5
        _ => if t < 0.5 { from.clone() } else { to.clone() },
    }
}

/// Per-widget animation controller. Holds multiple named animations.
pub struct AnimationController {
    animations: RwLock<HashMap<String, AnimationState>>,
}

impl AnimationController {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { animations: RwLock::new(HashMap::new()) })
    }

    pub fn add(&self, name: &str, spec: AnimationSpec) {
        self.animations.write().unwrap()
            .insert(name.to_string(), AnimationState::new(spec));
    }

    pub fn start(&self, name: &str) {
        if let Some(anim) = self.animations.write().unwrap().get_mut(name) {
            anim.running = true;
            anim.elapsed_ms = 0;
            anim.iteration = 0;
            anim.finished = false;
        }
    }

    pub fn stop(&self, name: &str) {
        if let Some(anim) = self.animations.write().unwrap().get_mut(name) {
            anim.running = false;
        }
    }

    pub fn reset(&self, name: &str) {
        if let Some(anim) = self.animations.write().unwrap().get_mut(name) {
            anim.elapsed_ms = 0;
            anim.iteration = 0;
            anim.finished = false;
            anim.running = false;
        }
    }

    /// Advance all running animations. Returns map of prop -> current value.
    pub fn tick(&self, delta_ms: u64) -> HashMap<String, PropValue> {
        let mut result = HashMap::new();
        for (name, anim) in self.animations.write().unwrap().iter_mut() {
            if anim.running {
                result.insert(name.clone(), anim.tick(delta_ms));
            }
        }
        result
    }

    pub fn is_running(&self, name: &str) -> bool {
        self.animations.read().unwrap()
            .get(name).map(|a| a.running).unwrap_or(false)
    }

    pub fn is_finished(&self, name: &str) -> bool {
        self.animations.read().unwrap()
            .get(name).map(|a| a.finished).unwrap_or(true)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 5 — NATIVE THEME RUNTIME (all 10 platforms)
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeToken {
    pub name: String,
    pub value: PropValue,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformTheme {
    pub platform: LumexPlatform,
    pub mode: ThemeMode,
    pub tokens: HashMap<String, PropValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ThemeMode { Light, Dark, HighContrast, System }

impl PlatformTheme {
    // ── Android / Material You ────────────────────────────────────────────────
    pub fn android_light() -> Self {
        let mut t = HashMap::new();
        // M3 color roles — seed: #6750A4 (purple)
        t.insert("primary".into(),              PropValue::from_hex(0xFF6750A4));
        t.insert("on_primary".into(),           PropValue::from_hex(0xFFFFFFFF));
        t.insert("primary_container".into(),    PropValue::from_hex(0xFFEADDFF));
        t.insert("on_primary_container".into(), PropValue::from_hex(0xFF21005D));
        t.insert("secondary".into(),            PropValue::from_hex(0xFF625B71));
        t.insert("on_secondary".into(),         PropValue::from_hex(0xFFFFFFFF));
        t.insert("secondary_container".into(),  PropValue::from_hex(0xFFE8DEF8));
        t.insert("tertiary".into(),             PropValue::from_hex(0xFF7D5260));
        t.insert("on_tertiary".into(),          PropValue::from_hex(0xFFFFFFFF));
        t.insert("tertiary_container".into(),   PropValue::from_hex(0xFFFFD8E4));
        t.insert("error".into(),                PropValue::from_hex(0xFFB3261E));
        t.insert("on_error".into(),             PropValue::from_hex(0xFFFFFFFF));
        t.insert("error_container".into(),      PropValue::from_hex(0xFFF9DEDC));
        t.insert("background".into(),           PropValue::from_hex(0xFFFFFBFE));
        t.insert("on_background".into(),        PropValue::from_hex(0xFF1C1B1F));
        t.insert("surface".into(),              PropValue::from_hex(0xFFFFFBFE));
        t.insert("on_surface".into(),           PropValue::from_hex(0xFF1C1B1F));
        t.insert("surface_variant".into(),      PropValue::from_hex(0xFFE7E0EC));
        t.insert("on_surface_variant".into(),   PropValue::from_hex(0xFF49454F));
        t.insert("outline".into(),              PropValue::from_hex(0xFF79747E));
        t.insert("outline_variant".into(),      PropValue::from_hex(0xFFCAC4D0));
        t.insert("shadow".into(),               PropValue::from_hex(0xFF000000));
        t.insert("scrim".into(),                PropValue::from_hex(0xFF000000));
        t.insert("inverse_surface".into(),      PropValue::from_hex(0xFF313033));
        t.insert("inverse_on_surface".into(),   PropValue::from_hex(0xFFF4EFF4));
        t.insert("inverse_primary".into(),      PropValue::from_hex(0xFFD0BCFF));
        // Typography
        t.insert("font_family".into(),          PropValue::Str("Roboto".into()));
        t.insert("display_large_size".into(),   PropValue::Float(57.0));
        t.insert("display_medium_size".into(),  PropValue::Float(45.0));
        t.insert("display_small_size".into(),   PropValue::Float(36.0));
        t.insert("headline_large_size".into(),  PropValue::Float(32.0));
        t.insert("headline_medium_size".into(), PropValue::Float(28.0));
        t.insert("headline_small_size".into(),  PropValue::Float(24.0));
        t.insert("title_large_size".into(),     PropValue::Float(22.0));
        t.insert("title_medium_size".into(),    PropValue::Float(16.0));
        t.insert("title_small_size".into(),     PropValue::Float(14.0));
        t.insert("body_large_size".into(),      PropValue::Float(16.0));
        t.insert("body_medium_size".into(),     PropValue::Float(14.0));
        t.insert("body_small_size".into(),      PropValue::Float(12.0));
        t.insert("label_large_size".into(),     PropValue::Float(14.0));
        t.insert("label_medium_size".into(),    PropValue::Float(12.0));
        t.insert("label_small_size".into(),     PropValue::Float(11.0));
        // Shapes (M3 corner radii)
        t.insert("shape_extra_small".into(),    PropValue::Float(4.0));
        t.insert("shape_small".into(),          PropValue::Float(8.0));
        t.insert("shape_medium".into(),         PropValue::Float(12.0));
        t.insert("shape_large".into(),          PropValue::Float(16.0));
        t.insert("shape_extra_large".into(),    PropValue::Float(28.0));
        // Motion
        t.insert("duration_short1".into(),      PropValue::Duration(50));
        t.insert("duration_short2".into(),      PropValue::Duration(100));
        t.insert("duration_short3".into(),      PropValue::Duration(150));
        t.insert("duration_short4".into(),      PropValue::Duration(200));
        t.insert("duration_medium1".into(),     PropValue::Duration(250));
        t.insert("duration_medium2".into(),     PropValue::Duration(300));
        t.insert("duration_medium3".into(),     PropValue::Duration(350));
        t.insert("duration_medium4".into(),     PropValue::Duration(400));
        t.insert("duration_long1".into(),       PropValue::Duration(450));
        t.insert("duration_long2".into(),       PropValue::Duration(500));
        t.insert("easing_emphasized".into(),    PropValue::Curve(EasingCurve::M3Emphasized));
        t.insert("easing_standard".into(),      PropValue::Curve(EasingCurve::M3Standard));
        Self { platform: LumexPlatform::Android, mode: ThemeMode::Light, tokens: t }
    }

    pub fn android_dark() -> Self {
        let mut theme = Self::android_light();
        theme.mode = ThemeMode::Dark;
        let t = &mut theme.tokens;
        t.insert("primary".into(),              PropValue::from_hex(0xFFD0BCFF));
        t.insert("on_primary".into(),           PropValue::from_hex(0xFF381E72));
        t.insert("primary_container".into(),    PropValue::from_hex(0xFF4F378B));
        t.insert("on_primary_container".into(), PropValue::from_hex(0xFFEADDFF));
        t.insert("secondary".into(),            PropValue::from_hex(0xFFCCC2DC));
        t.insert("on_secondary".into(),         PropValue::from_hex(0xFF332D41));
        t.insert("background".into(),           PropValue::from_hex(0xFF1C1B1F));
        t.insert("on_background".into(),        PropValue::from_hex(0xFFE6E1E5));
        t.insert("surface".into(),              PropValue::from_hex(0xFF1C1B1F));
        t.insert("on_surface".into(),           PropValue::from_hex(0xFFE6E1E5));
        t.insert("surface_variant".into(),      PropValue::from_hex(0xFF49454F));
        t.insert("on_surface_variant".into(),   PropValue::from_hex(0xFFCAC4D0));
        t.insert("outline".into(),              PropValue::from_hex(0xFF938F99));
        theme
    }

    // ── iOS / Cupertino ───────────────────────────────────────────────────────
    pub fn ios_light() -> Self {
        let mut t = HashMap::new();
        t.insert("blue".into(),         PropValue::from_hex(0xFF007AFF));
        t.insert("green".into(),        PropValue::from_hex(0xFF34C759));
        t.insert("indigo".into(),       PropValue::from_hex(0xFF5856D6));
        t.insert("orange".into(),       PropValue::from_hex(0xFFFF9500));
        t.insert("pink".into(),         PropValue::from_hex(0xFFFF2D55));
        t.insert("purple".into(),       PropValue::from_hex(0xFFAF52DE));
        t.insert("red".into(),          PropValue::from_hex(0xFFFF3B30));
        t.insert("teal".into(),         PropValue::from_hex(0xFF5AC8FA));
        t.insert("yellow".into(),       PropValue::from_hex(0xFFFFCC00));
        t.insert("background".into(),   PropValue::from_hex(0xFFFFFFFF));
        t.insert("grouped_background".into(), PropValue::from_hex(0xFFF2F2F7));
        t.insert("secondary_grouped_background".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("label".into(),        PropValue::from_hex(0xFF000000));
        t.insert("secondary_label".into(), PropValue::from_hex(0xFF8A8A8E));
        t.insert("tertiary_label".into(),  PropValue::from_hex(0xFFC7C7CC));
        t.insert("separator".into(),    PropValue::from_hex(0xFFC6C6C8));
        t.insert("fill".into(),         PropValue::from_hex(0x1F787880));
        t.insert("secondary_fill".into(), PropValue::from_hex(0x28787880));
        t.insert("tertiary_fill".into(), PropValue::from_hex(0x3D787880));
        t.insert("destructive".into(),  PropValue::from_hex(0xFFFF3B30));
        // SF Pro font sizes
        t.insert("font_family".into(),  PropValue::Str("SF Pro".into()));
        t.insert("large_title".into(),  PropValue::Float(34.0));
        t.insert("title1".into(),       PropValue::Float(28.0));
        t.insert("title2".into(),       PropValue::Float(22.0));
        t.insert("title3".into(),       PropValue::Float(20.0));
        t.insert("headline".into(),     PropValue::Float(17.0));
        t.insert("body".into(),         PropValue::Float(17.0));
        t.insert("callout".into(),      PropValue::Float(16.0));
        t.insert("subheadline".into(),  PropValue::Float(15.0));
        t.insert("footnote".into(),     PropValue::Float(13.0));
        t.insert("caption1".into(),     PropValue::Float(12.0));
        t.insert("caption2".into(),     PropValue::Float(11.0));
        // Spring motion
        t.insert("easing_default".into(), PropValue::Curve(EasingCurve::IOSSpringDefault));
        t.insert("easing_bouncy".into(),  PropValue::Curve(EasingCurve::IOSSpringBouncy));
        t.insert("duration_short".into(), PropValue::Duration(200));
        t.insert("duration_medium".into(), PropValue::Duration(300));
        t.insert("duration_long".into(),  PropValue::Duration(500));
        Self { platform: LumexPlatform::IOS, mode: ThemeMode::Light, tokens: t }
    }

    pub fn ios_dark() -> Self {
        let mut theme = Self::ios_light();
        theme.mode = ThemeMode::Dark;
        let t = &mut theme.tokens;
        t.insert("blue".into(),         PropValue::from_hex(0xFF0A84FF));
        t.insert("green".into(),        PropValue::from_hex(0xFF30D158));
        t.insert("background".into(),   PropValue::from_hex(0xFF000000));
        t.insert("grouped_background".into(), PropValue::from_hex(0xFF1C1C1E));
        t.insert("label".into(),        PropValue::from_hex(0xFFFFFFFF));
        t.insert("secondary_label".into(), PropValue::from_hex(0xFF8E8E93));
        t.insert("separator".into(),    PropValue::from_hex(0xFF38383A));
        theme
    }

    // ── Windows / Fluent UI / WinUI 3 ────────────────────────────────────────
    pub fn windows_light() -> Self {
        let mut t = HashMap::new();
        // Accent palette (default Windows blue)
        t.insert("accent_light3".into(),   PropValue::from_hex(0xFF99EBFF));
        t.insert("accent_light2".into(),   PropValue::from_hex(0xFF54C9F5));
        t.insert("accent_light1".into(),   PropValue::from_hex(0xFF19A0F0));
        t.insert("accent".into(),          PropValue::from_hex(0xFF0078D4));
        t.insert("accent_dark1".into(),    PropValue::from_hex(0xFF006CBE));
        t.insert("accent_dark2".into(),    PropValue::from_hex(0xFF005EA7));
        t.insert("accent_dark3".into(),    PropValue::from_hex(0xFF004E8C));
        // Fill colors
        t.insert("control_fill_default".into(),   PropValue::Color(ColorValue { r:255, g:255, b:255, a:179 }));
        t.insert("control_fill_secondary".into(),  PropValue::Color(ColorValue { r:249, g:249, b:249, a:128 }));
        t.insert("control_fill_tertiary".into(),   PropValue::Color(ColorValue { r:249, g:249, b:249, a:77 }));
        t.insert("control_fill_disabled".into(),   PropValue::Color(ColorValue { r:249, g:249, b:249, a:77 }));
        t.insert("control_fill_input".into(),      PropValue::Color(ColorValue { r:255, g:255, b:255, a:224 }));
        // Text colors
        t.insert("text_primary".into(),            PropValue::Color(ColorValue { r:0, g:0, b:0, a:228 }));
        t.insert("text_secondary".into(),          PropValue::Color(ColorValue { r:0, g:0, b:0, a:153 }));
        t.insert("text_tertiary".into(),           PropValue::Color(ColorValue { r:0, g:0, b:0, a:92 }));
        t.insert("text_disabled".into(),           PropValue::Color(ColorValue { r:0, g:0, b:0, a:92 }));
        t.insert("text_on_accent".into(),          PropValue::from_hex(0xFFFFFFFF));
        // Background
        t.insert("background_mica".into(),         PropValue::from_hex(0xFFF3F3F3));
        t.insert("background_acrylic".into(),      PropValue::Color(ColorValue { r:252, g:252, b:252, a:204 }));
        t.insert("layer_on_mica".into(),           PropValue::Color(ColorValue { r:255, g:255, b:255, a:128 }));
        t.insert("layer_alt".into(),               PropValue::from_hex(0xFFFFFFFF));
        t.insert("solid_background".into(),        PropValue::from_hex(0xFFF3F3F3));
        t.insert("card_background".into(),         PropValue::Color(ColorValue { r:255, g:255, b:255, a:179 }));
        // Stroke
        t.insert("control_stroke".into(),          PropValue::Color(ColorValue { r:0, g:0, b:0, a:15 }));
        t.insert("surface_stroke".into(),          PropValue::Color(ColorValue { r:117, g:117, b:117, a:102 }));
        t.insert("focus_stroke_outer".into(),      PropValue::from_hex(0xFF000000));
        // Typography — Segoe UI Variable
        t.insert("font_family".into(),             PropValue::Str("Segoe UI Variable".into()));
        t.insert("font_caption".into(),            PropValue::Float(12.0));
        t.insert("font_body".into(),               PropValue::Float(14.0));
        t.insert("font_body_strong".into(),        PropValue::Float(14.0));
        t.insert("font_body_large".into(),         PropValue::Float(18.0));
        t.insert("font_subtitle".into(),           PropValue::Float(20.0));
        t.insert("font_title".into(),              PropValue::Float(28.0));
        t.insert("font_title_large".into(),        PropValue::Float(40.0));
        t.insert("font_display".into(),            PropValue::Float(68.0));
        // Corner radii (Fluent)
        t.insert("radius_overlay".into(),          PropValue::Float(8.0));
        t.insert("radius_medium".into(),           PropValue::Float(4.0));
        t.insert("radius_small".into(),            PropValue::Float(2.0));
        // Motion
        t.insert("duration_fast".into(),           PropValue::Duration(83));
        t.insert("duration_normal".into(),         PropValue::Duration(167));
        t.insert("duration_slow".into(),           PropValue::Duration(333));
        t.insert("easing_fast_out".into(),         PropValue::Curve(EasingCurve::FluentFastInSlowOut));
        t.insert("easing_fast_in".into(),          PropValue::Curve(EasingCurve::FluentSlowInFastOut));
        Self { platform: LumexPlatform::Windows, mode: ThemeMode::Light, tokens: t }
    }

    pub fn windows_dark() -> Self {
        let mut theme = Self::windows_light();
        theme.mode = ThemeMode::Dark;
        let t = &mut theme.tokens;
        t.insert("text_primary".into(),   PropValue::Color(ColorValue { r:255, g:255, b:255, a:228 }));
        t.insert("text_secondary".into(), PropValue::Color(ColorValue { r:255, g:255, b:255, a:153 }));
        t.insert("background_mica".into(), PropValue::from_hex(0xFF202020));
        t.insert("solid_background".into(), PropValue::from_hex(0xFF202020));
        t.insert("control_fill_default".into(), PropValue::Color(ColorValue { r:255, g:255, b:255, a:15 }));
        t.insert("layer_on_mica".into(), PropValue::Color(ColorValue { r:255, g:255, b:255, a:5 }));
        theme
    }

    pub fn windows_high_contrast() -> Self {
        let mut theme = Self::windows_light();
        theme.mode = ThemeMode::HighContrast;
        let t = &mut theme.tokens;
        t.insert("background_mica".into(),   PropValue::from_hex(0xFF000000));
        t.insert("text_primary".into(),      PropValue::from_hex(0xFFFFFFFF));
        t.insert("accent".into(),            PropValue::from_hex(0xFF1AEBFF));
        t.insert("control_stroke".into(),    PropValue::from_hex(0xFFFFFFFF));
        theme
    }

    // ── macOS / AppKit ────────────────────────────────────────────────────────
    pub fn macos_light() -> Self {
        let mut t = HashMap::new();
        t.insert("accent".into(),             PropValue::from_hex(0xFF007AFF));
        t.insert("label".into(),              PropValue::from_hex(0xFF000000));
        t.insert("secondary_label".into(),    PropValue::Color(ColorValue { r:0, g:0, b:0, a:128 }));
        t.insert("tertiary_label".into(),     PropValue::Color(ColorValue { r:0, g:0, b:0, a:64 }));
        t.insert("quaternary_label".into(),   PropValue::Color(ColorValue { r:0, g:0, b:0, a:25 }));
        t.insert("text".into(),               PropValue::from_hex(0xFF000000));
        t.insert("placeholder_text".into(),   PropValue::Color(ColorValue { r:0, g:0, b:0, a:64 }));
        t.insert("selected_text".into(),      PropValue::from_hex(0xFF000000));
        t.insert("link".into(),               PropValue::from_hex(0xFF0068DA));
        t.insert("separator".into(),          PropValue::Color(ColorValue { r:0, g:0, b:0, a:25 }));
        t.insert("background".into(),         PropValue::from_hex(0xFFFFFFFF));
        t.insert("window_background".into(),  PropValue::from_hex(0xFFECECEC));
        t.insert("under_window_background".into(), PropValue::from_hex(0xFFD6D6D6));
        t.insert("control_background".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("selected_control".into(),   PropValue::from_hex(0xFFB3D7FF));
        t.insert("control".into(),            PropValue::Color(ColorValue { r:255, g:255, b:255, a:255 }));
        t.insert("control_text".into(),       PropValue::Color(ColorValue { r:0, g:0, b:0, a:217 }));
        t.insert("disabled_control_text".into(), PropValue::Color(ColorValue { r:0, g:0, b:0, a:64 }));
        t.insert("grid".into(),               PropValue::Color(ColorValue { r:0, g:0, b:0, a:25 }));
        t.insert("header_text".into(),        PropValue::from_hex(0xFF000000));
        t.insert("font_family".into(),        PropValue::Str("SF Pro".into()));
        t.insert("easing_default".into(),     PropValue::Curve(EasingCurve::IOSSpringSmooth));
        Self { platform: LumexPlatform::MacOS, mode: ThemeMode::Light, tokens: t }
    }

    pub fn macos_dark() -> Self {
        let mut theme = Self::macos_light();
        theme.mode = ThemeMode::Dark;
        let t = &mut theme.tokens;
        t.insert("background".into(),         PropValue::from_hex(0xFF1E1E1E));
        t.insert("window_background".into(),  PropValue::from_hex(0xFF292929));
        t.insert("control_background".into(), PropValue::from_hex(0xFF1E1E1E));
        t.insert("label".into(),              PropValue::from_hex(0xFFFFFFFF));
        t.insert("text".into(),               PropValue::from_hex(0xFFFFFFFF));
        t.insert("separator".into(),          PropValue::Color(ColorValue { r:255, g:255, b:255, a:25 }));
        theme
    }

    // ── Linux / GTK4 / Libadwaita ─────────────────────────────────────────────
    pub fn linux_light() -> Self {
        let mut t = HashMap::new();
        t.insert("accent_bg".into(),       PropValue::from_hex(0xFF3584E4));
        t.insert("accent_fg".into(),       PropValue::from_hex(0xFFFFFFFF));
        t.insert("accent_color".into(),    PropValue::from_hex(0xFF3584E4));
        t.insert("destructive_bg".into(),  PropValue::from_hex(0xFFE01B24));
        t.insert("destructive_fg".into(),  PropValue::from_hex(0xFFFFFFFF));
        t.insert("success_bg".into(),      PropValue::from_hex(0xFF2EC27E));
        t.insert("success_fg".into(),      PropValue::from_hex(0xFFFFFFFF));
        t.insert("warning_bg".into(),      PropValue::from_hex(0xFFE5A50A));
        t.insert("warning_fg".into(),      PropValue::from_hex(0xFF000000));
        t.insert("error_bg".into(),        PropValue::from_hex(0xFFE01B24));
        t.insert("error_fg".into(),        PropValue::from_hex(0xFFFFFFFF));
        t.insert("window_bg".into(),       PropValue::from_hex(0xFFFAFAFA));
        t.insert("window_fg".into(),       PropValue::from_hex(0xFF1A1A1A));
        t.insert("view_bg".into(),         PropValue::from_hex(0xFFFFFFFF));
        t.insert("view_fg".into(),         PropValue::from_hex(0xFF1A1A1A));
        t.insert("headerbar_bg".into(),    PropValue::from_hex(0xFFEBEBEB));
        t.insert("headerbar_fg".into(),    PropValue::from_hex(0xFF1A1A1A));
        t.insert("headerbar_border".into(),PropValue::from_hex(0xFFD3D3D3));
        t.insert("sidebar_bg".into(),      PropValue::from_hex(0xFFEEEEEE));
        t.insert("sidebar_fg".into(),      PropValue::from_hex(0xFF1A1A1A));
        t.insert("card_bg".into(),         PropValue::from_hex(0xFFFFFFFF));
        t.insert("card_fg".into(),         PropValue::from_hex(0xFF1A1A1A));
        t.insert("dialog_bg".into(),       PropValue::from_hex(0xFFFFFFFF));
        t.insert("dialog_fg".into(),       PropValue::from_hex(0xFF1A1A1A));
        t.insert("popover_bg".into(),      PropValue::from_hex(0xFFFFFFFF));
        t.insert("popover_fg".into(),      PropValue::from_hex(0xFF1A1A1A));
        t.insert("thumbnail_bg".into(),    PropValue::from_hex(0xFFEBEBEB));
        t.insert("borders".into(),         PropValue::Color(ColorValue { r:0, g:0, b:0, a:36 }));
        t.insert("font_family".into(),     PropValue::Str("Cantarell".into()));
        t.insert("easing_default".into(),  PropValue::Curve(EasingCurve::EaseInOut));
        t.insert("duration_fast".into(),   PropValue::Duration(100));
        t.insert("duration_slow".into(),   PropValue::Duration(250));
        Self { platform: LumexPlatform::Linux, mode: ThemeMode::Light, tokens: t }
    }

    pub fn linux_dark() -> Self {
        let mut theme = Self::linux_light();
        theme.mode = ThemeMode::Dark;
        let t = &mut theme.tokens;
        t.insert("window_bg".into(),    PropValue::from_hex(0xFF242424));
        t.insert("window_fg".into(),    PropValue::from_hex(0xFFFFFFFF));
        t.insert("view_bg".into(),      PropValue::from_hex(0xFF1E1E1E));
        t.insert("view_fg".into(),      PropValue::from_hex(0xFFFFFFFF));
        t.insert("headerbar_bg".into(), PropValue::from_hex(0xFF303030));
        t.insert("headerbar_fg".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("sidebar_bg".into(),   PropValue::from_hex(0xFF292929));
        t.insert("card_bg".into(),      PropValue::from_hex(0xFF292929));
        t.insert("accent_bg".into(),    PropValue::from_hex(0xFF3584E4));
        theme
    }

    // ── Web / Material Web ────────────────────────────────────────────────────
    pub fn web_light() -> Self {
        let mut t = HashMap::new();
        t.insert("primary".into(),        PropValue::from_hex(0xFF6750A4));
        t.insert("background".into(),     PropValue::from_hex(0xFFFFFBFE));
        t.insert("surface".into(),        PropValue::from_hex(0xFFFFFBFE));
        t.insert("on_surface".into(),     PropValue::from_hex(0xFF1C1B1F));
        t.insert("font_family".into(),    PropValue::Str("Roboto, sans-serif".into()));
        t.insert("breakpoint_compact".into(),  PropValue::Float(600.0));
        t.insert("breakpoint_medium".into(),   PropValue::Float(840.0));
        t.insert("breakpoint_expanded".into(), PropValue::Float(1200.0));
        t.insert("breakpoint_large".into(),    PropValue::Float(1600.0));
        t.insert("easing_default".into(), PropValue::Curve(EasingCurve::M3Emphasized));
        t.insert("duration_short".into(), PropValue::Duration(200));
        t.insert("duration_medium".into(),PropValue::Duration(300));
        Self { platform: LumexPlatform::Web, mode: ThemeMode::Light, tokens: t }
    }

    // ── HarmonyOS / ArkUI ─────────────────────────────────────────────────────
    pub fn harmonyos_light() -> Self {
        let mut t = HashMap::new();
        t.insert("brand".into(),             PropValue::from_hex(0xFF007DFF));
        t.insert("warning".into(),           PropValue::from_hex(0xFFFF7D00));
        t.insert("alert".into(),             PropValue::from_hex(0xFFFF4B4B));
        t.insert("confirm".into(),           PropValue::from_hex(0xFF007DFF));
        t.insert("background_primary".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("background_secondary".into(),PropValue::from_hex(0xFFF1F3F5));
        t.insert("background_tertiary".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("text_primary".into(),      PropValue::from_hex(0xFF000000));
        t.insert("text_secondary".into(),    PropValue::Color(ColorValue { r:0, g:0, b:0, a:153 }));
        t.insert("text_tertiary".into(),     PropValue::Color(ColorValue { r:0, g:0, b:0, a:92 }));
        t.insert("text_fourth".into(),       PropValue::Color(ColorValue { r:0, g:0, b:0, a:38 }));
        t.insert("icon_primary".into(),      PropValue::from_hex(0xFF000000));
        t.insert("icon_secondary".into(),    PropValue::Color(ColorValue { r:0, g:0, b:0, a:153 }));
        t.insert("list_divider".into(),      PropValue::Color(ColorValue { r:0, g:0, b:0, a:20 }));
        t.insert("font_family".into(),       PropValue::Str("HarmonyOS Sans".into()));
        t.insert("easing_default".into(),    PropValue::Curve(EasingCurve::ArkUIResponsive));
        t.insert("duration_fast".into(),     PropValue::Duration(100));
        t.insert("duration_medium".into(),   PropValue::Duration(200));
        Self { platform: LumexPlatform::HarmonyOS, mode: ThemeMode::Light, tokens: t }
    }

    pub fn harmonyos_dark() -> Self {
        let mut theme = Self::harmonyos_light();
        theme.mode = ThemeMode::Dark;
        let t = &mut theme.tokens;
        t.insert("background_primary".into(),   PropValue::from_hex(0xFF000000));
        t.insert("background_secondary".into(),  PropValue::from_hex(0xFF1A1A1A));
        t.insert("text_primary".into(),          PropValue::from_hex(0xFFFFFFFF));
        t.insert("text_secondary".into(),        PropValue::Color(ColorValue { r:255, g:255, b:255, a:153 }));
        theme
    }

    // ── Embedded / LVGL ───────────────────────────────────────────────────────
    pub fn embedded_default() -> Self {
        let mut t = HashMap::new();
        t.insert("background".into(), PropValue::from_hex(0xFF000000));
        t.insert("foreground".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("primary".into(),    PropValue::from_hex(0xFF007AFF));
        t.insert("secondary".into(),  PropValue::from_hex(0xFF30D158));
        t.insert("danger".into(),     PropValue::from_hex(0xFFFF3B30));
        t.insert("warning".into(),    PropValue::from_hex(0xFFFF9500));
        t.insert("surface".into(),    PropValue::from_hex(0xFF1C1C1E));
        t.insert("border".into(),     PropValue::from_hex(0xFF38383A));
        t.insert("font_size".into(),  PropValue::Float(14.0));
        t.insert("font_family".into(),PropValue::Str("embedded_default".into()));
        Self { platform: LumexPlatform::Embedded, mode: ThemeMode::Dark, tokens: t }
    }

    pub fn embedded_monochrome() -> Self {
        let mut theme = Self::embedded_default();
        let t = &mut theme.tokens;
        t.insert("background".into(), PropValue::from_hex(0xFF000000));
        t.insert("foreground".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("primary".into(),    PropValue::from_hex(0xFFFFFFFF));
        t.insert("surface".into(),    PropValue::from_hex(0xFF000000));
        theme
    }

    pub fn embedded_epaper() -> Self {
        let mut theme = Self::embedded_monochrome();
        let t = &mut theme.tokens;
        t.insert("background".into(), PropValue::from_hex(0xFFFFFFFF));
        t.insert("foreground".into(), PropValue::from_hex(0xFF000000));
        theme
    }

    /// Live-update a single theme token and notify listeners.
    pub fn set_token(&mut self, name: &str, value: PropValue) {
        self.tokens.insert(name.to_string(), value);
    }

    pub fn get_token(&self, name: &str) -> Option<&PropValue> {
        self.tokens.get(name)
    }

    pub fn get_color(&self, name: &str) -> Option<&ColorValue> {
        self.tokens.get(name).and_then(|p| p.as_color())
    }
}

pub struct ThemeRuntime {
    themes: RwLock<HashMap<LumexPlatform, HashMap<ThemeMode, PlatformTheme>>>,
    listeners: RwLock<Vec<Arc<dyn Fn(&LumexPlatform, &str, &PropValue) + Send + Sync>>>,
}

impl ThemeRuntime {
    pub fn new() -> Arc<Self> {
        let mut themes: HashMap<LumexPlatform, HashMap<ThemeMode, PlatformTheme>> = HashMap::new();
        macro_rules! add {
            ($map:expr, $t:expr) => {
                $map.entry($t.platform.clone()).or_default().insert($t.mode.clone(), $t);
            }
        }
        add!(themes, PlatformTheme::android_light());
        add!(themes, PlatformTheme::android_dark());
        add!(themes, PlatformTheme::ios_light());
        add!(themes, PlatformTheme::ios_dark());
        add!(themes, PlatformTheme::windows_light());
        add!(themes, PlatformTheme::windows_dark());
        add!(themes, PlatformTheme::windows_high_contrast());
        add!(themes, PlatformTheme::macos_light());
        add!(themes, PlatformTheme::macos_dark());
        add!(themes, PlatformTheme::linux_light());
        add!(themes, PlatformTheme::linux_dark());
        add!(themes, PlatformTheme::web_light());
        add!(themes, PlatformTheme::harmonyos_light());
        add!(themes, PlatformTheme::harmonyos_dark());
        add!(themes, PlatformTheme::embedded_default());
        Arc::new(Self {
            themes: RwLock::new(themes),
            listeners: RwLock::new(Vec::new()),
        })
    }

    pub fn get(&self, platform: &LumexPlatform, mode: &ThemeMode) -> Option<PlatformTheme> {
        self.themes.read().unwrap()
            .get(platform)?
            .get(mode)
            .cloned()
    }

    pub fn token(&self, platform: &LumexPlatform, mode: &ThemeMode, name: &str) -> Option<PropValue> {
        self.get(platform, mode)?.tokens.get(name).cloned()
    }

    /// Live-update a token — fires all theme listeners.
    pub fn set_token(&self, platform: &LumexPlatform, mode: &ThemeMode, name: &str, value: PropValue) {
        {
            let mut themes = self.themes.write().unwrap();
            if let Some(p_themes) = themes.get_mut(platform) {
                if let Some(theme) = p_themes.get_mut(mode) {
                    theme.set_token(name, value.clone());
                }
            }
        }
        let listeners = self.listeners.read().unwrap();
        for f in listeners.iter() { f(platform, name, &value); }
    }

    pub fn on_change(&self, f: Arc<dyn Fn(&LumexPlatform, &str, &PropValue) + Send + Sync>) {
        self.listeners.write().unwrap().push(f);
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 6 — CUSTOM WIDGET REGISTRY
// ═══════════════════════════════════════════════════════════════════════════════

/// Schema for one prop on a custom widget definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropSchema {
    pub name: String,
    pub prop_type: PropType,
    pub required: bool,
    pub default: Option<PropValue>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropType {
    Bool, Int, Float, Str, Color, EdgeInsets,
    Size, Offset, Duration, Curve, TextStyle,
    Widget, List(Box<PropType>), Enum(Vec<String>),
    Any,
}

/// Schema for one event on a custom widget definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventSchema {
    pub name: String,
    pub payload_fields: Vec<(String, PropType)>,
    pub required: bool,
    pub description: String,
}

/// A user-defined widget type.  The `builder` takes resolved props and
/// returns a WidgetNode tree using existing built-in widgets.
pub struct CustomWidgetDef {
    pub name: String,
    pub props: Vec<PropSchema>,
    pub events: Vec<EventSchema>,
    pub description: String,
    /// Build function: (props, state_store) → WidgetNode tree
    pub builder: Arc<dyn Fn(HashMap<String, PropValue>, Arc<StateStore>) -> WidgetNode + Send + Sync>,
}

impl std::fmt::Debug for CustomWidgetDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CustomWidgetDef({})", self.name)
    }
}

pub struct WidgetRegistry {
    builtins: RwLock<Vec<String>>,
    custom: RwLock<HashMap<String, CustomWidgetDef>>,
}

impl WidgetRegistry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            builtins: RwLock::new(BUILTIN_WIDGETS.iter().map(|s| s.to_string()).collect()),
            custom: RwLock::new(HashMap::new()),
        })
    }

    /// Register a user-defined widget type.
    pub fn register(&self, def: CustomWidgetDef) {
        self.custom.write().unwrap().insert(def.name.clone(), def);
    }

    /// Remove a registered custom widget.
    pub fn unregister(&self, name: &str) {
        self.custom.write().unwrap().remove(name);
    }

    pub fn is_builtin(&self, name: &str) -> bool {
        self.builtins.read().unwrap().iter().any(|n| n == name)
    }

    pub fn is_custom(&self, name: &str) -> bool {
        self.custom.read().unwrap().contains_key(name)
    }

    pub fn exists(&self, name: &str) -> bool {
        self.is_builtin(name) || self.is_custom(name)
    }

    /// Expand a custom widget into its builtin tree.
    pub fn expand(
        &self, name: &str,
        props: HashMap<String, PropValue>,
        state: Arc<StateStore>,
    ) -> Option<WidgetNode> {
        let custom = self.custom.read().unwrap();
        custom.get(name).map(|def| (def.builder)(props, state))
    }

    pub fn prop_schema(&self, name: &str) -> Option<Vec<PropSchema>> {
        self.custom.read().unwrap().get(name).map(|d| d.props.clone())
    }

    pub fn event_schema(&self, name: &str) -> Option<Vec<EventSchema>> {
        self.custom.read().unwrap().get(name).map(|d| d.events.clone())
    }

    pub fn list_custom(&self) -> Vec<String> {
        self.custom.read().unwrap().keys().cloned().collect()
    }

    pub fn all_widgets(&self) -> Vec<String> {
        let mut all: Vec<String> = self.builtins.read().unwrap().clone();
        all.extend(self.custom.read().unwrap().keys().cloned());
        all
    }
}

static BUILTIN_WIDGETS: &[&str] = &[
    // core/layout
    "Container","Row","Column","Stack","IndexedStack","Flex","Wrap","Flow",
    "Expanded","Flexible","Spacer","Padding","Center","Align","SizedBox",
    "FractionallySizedBox","AspectRatio","ConstrainedBox","UnconstrainedBox",
    "LimitedBox","OverflowBox","SizedOverflowBox","IntrinsicWidth","IntrinsicHeight",
    "Baseline","FittedBox","RotatedBox","LayoutBuilder","OrientationBuilder",
    "SafeArea","Scaffold","AppBar","MaterialApp","WidgetsApp",
    // core/text
    "Text","RichText","SelectableText","EditableText","DefaultTextStyle",
    "TextField","TextFormField",
    // core/input
    "Checkbox","CheckboxListTile","Switch","SwitchListTile","Radio","RadioListTile",
    "Slider","RangeSlider","Form","FormField","DropdownButton","DropdownMenu",
    "SearchBar","SearchAnchor","Autocomplete","Stepper","InteractiveViewer",
    // core/buttons
    "ElevatedButton","FilledButton","OutlinedButton","TextButton","IconButton",
    "FloatingActionButton","GestureDetector","InkWell","InkResponse","PopScope",
    "BackButton","CloseButton",
    // core/navigation
    "NavigationBar","NavigationRail","NavigationDrawer","Drawer","TabBar",
    "TabBarView","BottomNavigationBar","BottomAppBar","SliverAppBar","PageView",
    "Navigator","Tooltip",
    // core/overlay
    "AlertDialog","SimpleDialog","Dialog","BottomSheet","SnackBar","MaterialBanner",
    "PopupMenuButton","ExpansionTile","ExpansionPanelList","Dismissible",
    "Overlay","OverlayPortal",
    // core/scroll
    "ListView","GridView","SingleChildScrollView","Scrollbar","ListWheelScrollView",
    "CustomScrollView","NestedScrollView","PageView","ReorderableListView",
    "RefreshIndicator",
    // core/sliver
    "SliverList","SliverGrid","SliverToBoxAdapter","SliverPadding",
    "SliverFillRemaining","SliverAppBar","SliverPersistentHeader",
    // core/animation
    "AnimatedContainer","AnimatedOpacity","AnimatedAlign","AnimatedPadding",
    "AnimatedSize","AnimatedSwitcher","AnimatedCrossFade","Hero","TweenAnimationBuilder",
    "FadeTransition","SlideTransition","ScaleTransition","RotationTransition",
    // core/data_display
    "Card","ListTile","DataTable","Chip","ActionChip","FilterChip","ChoiceChip",
    "InputChip","Badge","CircleAvatar","LinearProgressIndicator",
    "CircularProgressIndicator","CalendarDatePicker",
    // core/images
    "Image","Icon","ImageIcon","LumexLogo",
    // core/utility
    "Transform","ClipRect","ClipRRect","ClipOval","BackdropFilter","ColorFiltered",
    "ShaderMask","CustomPaint","RepaintBoundary","AbsorbPointer","IgnorePointer",
    "MouseRegion","Listener","Focus","FocusScope","Shortcuts","Actions",
    "Semantics","Draggable","DragTarget",
    // cupertino
    "CupertinoApp","CupertinoButton","CupertinoSwitch","CupertinoSlider",
    "CupertinoTextField","CupertinoAlertDialog","CupertinoActionSheet",
    "CupertinoActivityIndicator","CupertinoTabScaffold","CupertinoNavigationBar",
    // platform adapters
    "AndroidMaterialApp","AndroidScaffold",
    "FluentApp","FluentNavigationView","FluentButton","FluentTextBox",
    "FluentToggleSwitch","FluentSlider","FluentContentDialog",
    "IOSApp","MacOSApp","MacOSScaffold","LinuxApp","AdwApplicationWindow",
    "WebApp","HarmonyApp","EmbeddedApp",
    "DualScreenScaffold","TripleScreenScaffold",
];

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 7 — WIDGET DIFF / PATCH ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WidgetPatch {
    /// Update one or more props on a node.
    UpdateProps { id: String, props: HashMap<String, serde_json::Value> },
    /// Rebind an event handler reference.
    UpdateEvent { id: String, event: String, handler_id: String },
    /// Replace the entire subtree at this id.
    ReplaceNode { id: String, new_node: WidgetNode },
    /// Insert a child at index.
    InsertChild { parent_id: String, index: usize, child: WidgetNode },
    /// Remove a child by id.
    RemoveChild { parent_id: String, child_id: String },
    /// Move a child to a new index.
    MoveChild { parent_id: String, child_id: String, new_index: usize },
    /// Change widget type (full re-mount).
    ChangeType { id: String, new_node: WidgetNode },
    /// No change.
    Noop,
}

pub struct DiffEngine;

impl DiffEngine {
    pub fn diff(old: &WidgetNode, new: &WidgetNode) -> Vec<WidgetPatch> {
        let mut patches = Vec::new();
        Self::diff_node(old, new, &mut patches);
        patches
    }

    fn diff_node(old: &WidgetNode, new: &WidgetNode, out: &mut Vec<WidgetPatch>) {
        if old.widget_type != new.widget_type {
            out.push(WidgetPatch::ChangeType { id: old.id.clone(), new_node: new.clone() });
            return;
        }

        // Props diff
        let mut changed_props: HashMap<String, serde_json::Value> = HashMap::new();
        for (k, v) in &new.props {
            if old.props.get(k) != Some(v) {
                changed_props.insert(k.clone(), v.clone());
            }
        }
        for k in old.props.keys() {
            if !new.props.contains_key(k) {
                changed_props.insert(k.clone(), serde_json::Value::Null);
            }
        }
        if !changed_props.is_empty() {
            out.push(WidgetPatch::UpdateProps { id: old.id.clone(), props: changed_props });
        }

        // Events diff
        for (event, new_handler) in &new.events {
            if old.events.get(event) != Some(new_handler) {
                out.push(WidgetPatch::UpdateEvent {
                    id: old.id.clone(),
                    event: event.clone(),
                    handler_id: new_handler.clone(),
                });
            }
        }

        // Children diff (key-based LCS-style)
        let old_children = &old.children;
        let new_children = &new.children;

        // Build id map for old children
        let old_map: HashMap<&str, (usize, &WidgetNode)> = old_children.iter()
            .enumerate().map(|(i, c)| (c.id.as_str(), (i, c))).collect();

        for (new_idx, new_child) in new_children.iter().enumerate() {
            if let Some((old_idx, old_child)) = old_map.get(new_child.id.as_str()) {
                if *old_idx != new_idx {
                    out.push(WidgetPatch::MoveChild {
                        parent_id: new.id.clone(),
                        child_id: new_child.id.clone(),
                        new_index: new_idx,
                    });
                }
                Self::diff_node(old_child, new_child, out);
            } else {
                out.push(WidgetPatch::InsertChild {
                    parent_id: new.id.clone(),
                    index: new_idx,
                    child: new_child.clone(),
                });
            }
        }

        // Find removed children
        let new_ids: std::collections::HashSet<&str> =
            new_children.iter().map(|c| c.id.as_str()).collect();
        for old_child in old_children {
            if !new_ids.contains(old_child.id.as_str()) {
                out.push(WidgetPatch::RemoveChild {
                    parent_id: old.id.clone(),
                    child_id: old_child.id.clone(),
                });
            }
        }
    }

    /// Applies a patch list to a widget tree. Returns the modified root.
    pub fn apply(mut root: WidgetNode, patches: &[WidgetPatch]) -> WidgetNode {
        for patch in patches {
            Self::apply_patch(&mut root, patch);
        }
        root
    }

    fn apply_patch(node: &mut WidgetNode, patch: &WidgetPatch) {
        match patch {
            WidgetPatch::UpdateProps { id, props } if &node.id == id => {
                for (k, v) in props {
                    if v.is_null() { node.props.remove(k); }
                    else { node.props.insert(k.clone(), v.clone()); }
                }
            }
            WidgetPatch::UpdateEvent { id, event, handler_id } if &node.id == id => {
                node.events.insert(event.clone(), handler_id.clone());
            }
            WidgetPatch::ReplaceNode { id, new_node } => {
                if &node.id == id { *node = new_node.clone(); return; }
                for child in &mut node.children {
                    if child.id == *id { *child = new_node.clone(); return; }
                }
            }
            WidgetPatch::InsertChild { parent_id, index, child } if &node.id == parent_id => {
                let idx = (*index).min(node.children.len());
                node.children.insert(idx, child.clone());
            }
            WidgetPatch::RemoveChild { parent_id, child_id } if &node.id == parent_id => {
                node.children.retain(|c| &c.id != child_id);
            }
            WidgetPatch::MoveChild { parent_id, child_id, new_index } if &node.id == parent_id => {
                if let Some(pos) = node.children.iter().position(|c| &c.id == child_id) {
                    let child = node.children.remove(pos);
                    let idx = (*new_index).min(node.children.len());
                    node.children.insert(idx, child);
                }
            }
            WidgetPatch::ChangeType { id, new_node } if &node.id == id => {
                *node = new_node.clone();
            }
            _ => {
                for child in &mut node.children {
                    Self::apply_patch(child, patch);
                }
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 8 — PLATFORM CODE GENERATORS (native look + animation + theme)
// ═══════════════════════════════════════════════════════════════════════════════

/// Generates Lumex/Dart code with full Material You / Cupertino native theming
/// and animation bindings.
pub struct LumexDartCodeGen;

impl LumexDartCodeGen {
    pub fn generate_theme(theme: &PlatformTheme) -> String {
        match theme.platform {
            LumexPlatform::Android => Self::material_you_theme(theme),
            LumexPlatform::IOS | LumexPlatform::MacOS => Self::cupertino_theme(theme),
            _ => Self::material_you_theme(theme),
        }
    }

    fn material_you_theme(theme: &PlatformTheme) -> String {
        let primary  = theme.get_color("primary")
            .map(|c| c.to_dart()).unwrap_or("Color(0xFF6750A4)".into());
        let surface  = theme.get_color("surface")
            .map(|c| c.to_dart()).unwrap_or("Color(0xFFFFFBFE)".into());
        let bg       = theme.get_color("background")
            .map(|c| c.to_dart()).unwrap_or("Color(0xFFFFFBFE)".into());
        let error    = theme.get_color("error")
            .map(|c| c.to_dart()).unwrap_or("Color(0xFFB3261E)".into());
        let font     = theme.get_token("font_family")
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or("Roboto".into());
        let is_dark  = theme.mode == ThemeMode::Dark;

        format!(
r#"ThemeData(
  useMaterial3: true,
  brightness: {},
  colorScheme: ColorScheme.fromSeed(
    seedColor: {},
    brightness: {},
    surface: {},
    background: {},
    error: {},
  ),
  textTheme: GoogleFonts.{font}TextTheme(),
  fontFamily: '{font}',
  pageTransitionsTheme: const PageTransitionsTheme(builders: {{
    TargetPlatform.android: PredictiveBackPageTransitionsBuilder(),
  }}),
)"#,
            if is_dark { "Brightness.dark" } else { "Brightness.light" },
            primary, if is_dark { "Brightness.dark" } else { "Brightness.light" },
            surface, bg, error,
            font = font.to_lowercase().replace(' ', "_"),
        )
    }

    fn cupertino_theme(theme: &PlatformTheme) -> String {
        let primary = theme.get_color("blue")
            .or_else(|| theme.get_color("accent"))
            .map(|c| c.to_dart())
            .unwrap_or("CupertinoColors.activeBlue".into());
        let is_dark = theme.mode == ThemeMode::Dark;
        format!(
r#"CupertinoThemeData(
  brightness: {},
  primaryColor: {},
  textTheme: CupertinoTextThemeData(
    textStyle: TextStyle(fontFamily: 'SF Pro Display'),
  ),
)"#,
            if is_dark { "Brightness.dark" } else { "Brightness.light" },
            primary,
        )
    }

    pub fn generate_animation(spec: &AnimationSpec) -> String {
        let curve = spec.curve.to_dart();
        let dur   = spec.duration_ms;
        format!(
r#"AnimationController(vsync: this, duration: Duration(milliseconds: {dur}))
  ..forward();
// curve: {curve}
// from: {:?}  to: {:?}"#,
            spec.from, spec.to,
        )
    }
}

/// Generates WinUI 3 XAML + C# for Windows Fluent native theming.
pub struct WinUICodeGen;

impl WinUICodeGen {
    pub fn generate_theme(theme: &PlatformTheme) -> String {
        let accent = theme.get_color("accent")
            .map(|c| c.to_winui()).unwrap_or("#FF0078D4".into());
        let mode = match theme.mode {
            ThemeMode::Light => "Light",
            ThemeMode::Dark => "Dark",
            ThemeMode::HighContrast => "HighContrast",
            ThemeMode::System => "Default",
        };
        format!(
r#"<Application.Resources>
  <ResourceDictionary>
    <ResourceDictionary.ThemeDictionaries>
      <ResourceDictionary x:Key="{mode}">
        <Color x:Key="SystemAccentColor">{accent}</Color>
        <StaticResource x:Key="NavigationViewBackground"
                        ResourceKey="MicaBackground"/>
      </ResourceDictionary>
    </ResourceDictionary.ThemeDictionaries>
  </ResourceDictionary>
</Application.Resources>"#
        )
    }

    pub fn generate_animation(spec: &AnimationSpec) -> String {
        let easing = spec.curve.to_winui();
        format!(
r#"<Storyboard x:Name="{prop}Animation">
  <DoubleAnimation Storyboard.TargetProperty="{prop}"
                   Duration="0:0:0.{dur}"
                   EasingFunction="<{easing}/>"/>
</Storyboard>"#,
            prop = spec.prop,
            dur  = spec.duration_ms,
            easing = easing,
        )
    }
}

/// Generates ArkTS / ArkUI code for HarmonyOS native theming.
pub struct ArkTSCodeGen;

impl ArkTSCodeGen {
    pub fn generate_theme(theme: &PlatformTheme) -> String {
        let brand  = theme.get_color("brand")
            .map(|c| c.to_arkts()).unwrap_or("'#007DFF'".into());
        let bg     = theme.get_color("background_primary")
            .map(|c| c.to_arkts()).unwrap_or("'#FFFFFF'".into());
        let text   = theme.get_color("text_primary")
            .map(|c| c.to_arkts()).unwrap_or("'#000000'".into());
        format!(
r#"// HarmonyOS ArkUI Theme Tokens
export const AppTheme = {{
  brand: {brand},
  background: {bg},
  textPrimary: {text},
  fontFamily: 'HarmonyOS Sans',
  radius: {{ small: 4, medium: 8, large: 16 }},
}};"#
        )
    }

    pub fn generate_animation(spec: &AnimationSpec) -> String {
        let curve = spec.curve.to_arkts();
        format!(
r#"animateTo({{ duration: {dur}, curve: {curve} }}, () => {{
  // Animate '{prop}'
}});"#,
            dur   = spec.duration_ms,
            curve = curve,
            prop  = spec.prop,
        )
    }
}

/// Generates LVGL C code for embedded / IoT targets.
pub struct LvglCodeGen;

impl LvglCodeGen {
    pub fn generate_theme(theme: &PlatformTheme) -> String {
        let bg  = theme.get_color("background")
            .map(|c| c.to_lvgl()).unwrap_or("lv_color_black()".into());
        let fg  = theme.get_color("foreground")
            .map(|c| c.to_lvgl()).unwrap_or("lv_color_white()".into());
        let pri = theme.get_color("primary")
            .map(|c| c.to_lvgl()).unwrap_or("lv_color_make(0, 122, 255)".into());
        format!(
r#"/* Lumex Embedded Theme */
static lv_style_t style_bg;
static lv_style_t style_primary;
void lumex_theme_init(void) {{
    lv_style_init(&style_bg);
    lv_style_set_bg_color(&style_bg, {bg});
    lv_style_set_text_color(&style_bg, {fg});
    lv_style_init(&style_primary);
    lv_style_set_bg_color(&style_primary, {pri});
    lv_style_set_text_color(&style_primary, lv_color_white());
}}"#
        )
    }

    pub fn generate_animation(spec: &AnimationSpec) -> String {
        format!(
r#"lv_anim_t anim_{prop};
lv_anim_init(&anim_{prop});
lv_anim_set_time(&anim_{prop}, {dur});
lv_anim_set_path_cb(&anim_{prop}, lv_anim_path_ease_in_out);
lv_anim_start(&anim_{prop});"#,
            prop = spec.prop.replace('.', "_"),
            dur  = spec.duration_ms,
        )
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 9 — LUMEX UI RUNTIME (top-level orchestrator)
// ═══════════════════════════════════════════════════════════════════════════════

pub struct LumexRuntime {
    pub state:    Arc<StateStore>,
    pub events:   Arc<EventBus>,
    pub theme:    Arc<ThemeRuntime>,
    pub registry: Arc<WidgetRegistry>,
    /// Per-widget animation controllers: widget_id -> controller
    animations:   RwLock<HashMap<String, Arc<AnimationController>>>,
    /// Current widget tree
    tree:         RwLock<Option<WidgetNode>>,
}

impl LumexRuntime {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            state:    StateStore::new(),
            events:   EventBus::new(),
            theme:    ThemeRuntime::new(),
            registry: WidgetRegistry::new(),
            animations: RwLock::new(HashMap::new()),
            tree:     RwLock::new(None),
        })
    }

    // ── Tree management ───────────────────────────────────────────────────────

    pub fn has_tree(&self) -> bool {
        self.tree.read().unwrap().is_some()
    }

    /// Returns a clone of the current tree root, or None if nothing is mounted.
    pub fn tree_snapshot(&self) -> Option<WidgetNode> {
        self.tree.read().unwrap().clone()
    }

    pub fn mount(&self, root: WidgetNode) {
        *self.tree.write().unwrap() = Some(root);
    }

    /// Update a subset of props on a live widget without full re-build.
    pub fn update_props(&self, widget_id: &str, props: HashMap<String, serde_json::Value>) {
        let patch = WidgetPatch::UpdateProps { id: widget_id.to_string(), props };
        let mut tree = self.tree.write().unwrap();
        if let Some(root) = tree.take() {
            *tree = Some(DiffEngine::apply(root, &[patch]));
        }
    }

    /// Rebuild and diff — apply only the minimal change set.
    pub fn rebuild(&self, new_root: WidgetNode) {
        let mut tree = self.tree.write().unwrap();
        if let Some(old_root) = tree.clone() {
            let patches = DiffEngine::diff(&old_root, &new_root);
            *tree = Some(DiffEngine::apply(old_root, &patches));
        } else {
            *tree = Some(new_root);
        }
    }

    // ── State helpers ─────────────────────────────────────────────────────────

    pub fn set(&self, key: &str, value: PropValue) {
        self.state.set(key, value);
    }

    pub fn get(&self, key: &str) -> Option<PropValue> {
        self.state.get(key)
    }

    pub fn bind(&self, key: &str, listener: StateListener) {
        self.state.subscribe(key, listener);
    }

    // ── Event helpers ─────────────────────────────────────────────────────────

    pub fn on(&self, widget_id: &str, event: &str, handler_id: &str, f: EventHandlerFn) {
        self.events.bind(widget_id, event, handler_id, f);
    }

    pub fn off(&self, widget_id: &str, event: &str, handler_id: &str) {
        self.events.unbind(widget_id, event, handler_id);
    }

    pub fn emit(&self, widget_id: &str, event_type: &str, data: HashMap<String, serde_json::Value>) {
        self.events.dispatch(EventPayload {
            event_type: event_type.to_string(),
            widget_id: widget_id.to_string(),
            data,
        });
    }

    // ── Animation helpers ────────────────────────────────────────────────────

    pub fn animation_controller(&self, widget_id: &str) -> Arc<AnimationController> {
        self.animations.write().unwrap()
            .entry(widget_id.to_string())
            .or_insert_with(AnimationController::new)
            .clone()
    }

    pub fn animate(
        &self, widget_id: &str, anim_name: &str,
        from: PropValue, to: PropValue,
        duration_ms: u64, curve: EasingCurve,
    ) {
        let ctrl = self.animation_controller(widget_id);
        ctrl.add(anim_name, AnimationSpec {
            prop: anim_name.to_string(),
            from, to, duration_ms, curve,
            delay_ms: 0,
            repeat: AnimationRepeat::Once,
            reverse_on_repeat: false,
        });
        ctrl.start(anim_name);
    }

    /// Tick all animations. Call on every frame (pass delta_ms since last tick).
    pub fn tick_animations(&self, delta_ms: u64) -> HashMap<String, HashMap<String, PropValue>> {
        let controllers = self.animations.read().unwrap();
        let mut result = HashMap::new();
        for (widget_id, ctrl) in controllers.iter() {
            let frame = ctrl.tick(delta_ms);
            if !frame.is_empty() {
                result.insert(widget_id.clone(), frame);
            }
        }
        result
    }

    // ── Custom widget registration ────────────────────────────────────────────

    pub fn register_widget(&self, def: CustomWidgetDef) {
        self.registry.register(def);
    }

    // ── Theme helpers ─────────────────────────────────────────────────────────

    pub fn set_theme_token(&self, platform: &LumexPlatform, mode: &ThemeMode, name: &str, value: PropValue) {
        self.theme.set_token(platform, mode, name, value);
    }

    pub fn theme_token(&self, platform: &LumexPlatform, mode: &ThemeMode, name: &str) -> Option<PropValue> {
        self.theme.token(platform, mode, name)
    }

    // ── Render ────────────────────────────────────────────────────────────────

    /// Render to native code for the given platform and theme mode.
    /// Expands custom widgets, resolves state bindings, then calls the platform renderer.
    pub fn render(
        &self, platform: &LumexPlatform, mode: &ThemeMode,
    ) -> Result<RenderOutput, RenderError> {
        let tree = self.tree.read().unwrap();
        let root = tree.as_ref().ok_or_else(|| RenderError::Generic("No widget tree mounted".into()))?;
        let expanded = self.expand_custom_widgets(root.clone());
        let resolved = self.resolve_bindings(expanded);

        let platform_theme = self.theme.get(platform, mode);
        let ctx = self.build_render_context(platform, platform_theme.as_ref());

        // Delegate to platform renderer
        use crate::lumex_platform_renderer::{RendererRegistry};
        let registry = RendererRegistry::new();
        registry.render(platform, &resolved, &ctx)
    }

    fn expand_custom_widgets(&self, node: WidgetNode) -> WidgetNode {
        if self.registry.is_custom(&node.widget_type) {
            let props: HashMap<String, PropValue> = node.props.iter().map(|(k, v)| {
                let pv = serde_json::from_value::<PropValue>(v.clone())
                    .unwrap_or(PropValue::Null);
                (k.clone(), pv)
            }).collect();
            if let Some(expanded) = self.registry.expand(&node.widget_type, props, self.state.clone()) {
                return self.expand_custom_widgets(expanded);
            }
        }
        WidgetNode {
            children: node.children.into_iter()
                .map(|c| self.expand_custom_widgets(c)).collect(),
            ..node
        }
    }

    fn resolve_bindings(&self, node: WidgetNode) -> WidgetNode {
        let resolved_props: HashMap<String, serde_json::Value> = node.props.iter().map(|(k, v)| {
            if let Ok(PropValue::Binding(key)) = serde_json::from_value::<PropValue>(v.clone()) {
                let resolved = self.state.get(&key).unwrap_or(PropValue::Null);
                (k.clone(), serde_json::to_value(resolved).unwrap_or(serde_json::Value::Null))
            } else {
                (k.clone(), v.clone())
            }
        }).collect();
        WidgetNode {
            props: resolved_props,
            children: node.children.into_iter()
                .map(|c| self.resolve_bindings(c)).collect(),
            ..node
        }
    }

    fn build_render_context(&self, platform: &LumexPlatform, theme: Option<&PlatformTheme>) -> RenderContext {
        let mut ctx = RenderContext::new(platform.clone());
        if let Some(pt) = theme {
            if let Some(PropValue::Str(font)) = pt.tokens.get("font_family") {
                ctx.theme.font_family = font.clone();
            }
            ctx.theme.brightness = match pt.mode {
                ThemeMode::Dark | ThemeMode::HighContrast =>
                    crate::lumex_platform_renderer::Brightness::Dark,
                _ => crate::lumex_platform_renderer::Brightness::Light,
            };
        }
        ctx
    }

    // ── Code generation helpers ───────────────────────────────────────────────

    pub fn generate_theme_code(&self, platform: &LumexPlatform, mode: &ThemeMode) -> String {
        let Some(theme) = self.theme.get(platform, mode) else {
            return "// No theme found".into();
        };
        match platform {
            LumexPlatform::Android | LumexPlatform::IOS |
            LumexPlatform::MacOS  | LumexPlatform::Linux |
            LumexPlatform::Web    | LumexPlatform::FoldableDual |
            LumexPlatform::FoldableTriple =>
                LumexDartCodeGen::generate_theme(&theme),
            LumexPlatform::Windows =>
                WinUICodeGen::generate_theme(&theme),
            LumexPlatform::HarmonyOS =>
                ArkTSCodeGen::generate_theme(&theme),
            LumexPlatform::Embedded =>
                LvglCodeGen::generate_theme(&theme),
        }
    }

    pub fn generate_animation_code(
        &self, platform: &LumexPlatform, spec: &AnimationSpec,
    ) -> String {
        match platform {
            LumexPlatform::Android | LumexPlatform::IOS |
            LumexPlatform::MacOS  | LumexPlatform::Linux |
            LumexPlatform::Web =>
                LumexDartCodeGen::generate_animation(spec),
            LumexPlatform::Windows =>
                WinUICodeGen::generate_animation(spec),
            LumexPlatform::HarmonyOS =>
                ArkTSCodeGen::generate_animation(spec),
            LumexPlatform::Embedded =>
                LvglCodeGen::generate_animation(spec),
            _ => LumexDartCodeGen::generate_animation(spec),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 10 — LUMEX LANGUAGE INTEGRATION
// Lumex .lumex source → WidgetNode trees with dynamic prop / event bindings
// ═══════════════════════════════════════════════════════════════════════════════

/// Builds a WidgetNode from Lumex source tree data (produced by the compiler's
/// widget-node emission phase). Props and events land here as JSON; the runtime
/// resolves Binding() refs and custom types.
pub struct LumexWidgetBuilder;

impl LumexWidgetBuilder {
    /// Create a widget node with strongly-typed Lumex props.
    pub fn node(widget_type: &str) -> LumexWidgetNodeBuilder {
        LumexWidgetNodeBuilder::new(widget_type)
    }
}

pub struct LumexWidgetNodeBuilder {
    node: WidgetNode,
}

impl LumexWidgetNodeBuilder {
    fn new(widget_type: &str) -> Self {
        Self {
            node: WidgetNode {
                widget_type: widget_type.to_string(),
                id: uuid_v4(),
                props: HashMap::new(),
                events: HashMap::new(),
                children: Vec::new(),
                platform_overrides: HashMap::new(),
            },
        }
    }

    pub fn id(mut self, id: &str) -> Self {
        self.node.id = id.to_string();
        self
    }

    /// Set a prop from a typed PropValue.
    pub fn prop(mut self, key: &str, value: PropValue) -> Self {
        self.node.props.insert(
            key.to_string(),
            serde_json::to_value(&value).unwrap_or(serde_json::Value::Null),
        );
        self
    }

    /// Bind a prop to a reactive state key.
    pub fn bind(self, key: &str, state_key: &str) -> Self {
        self.prop(key, PropValue::Binding(state_key.to_string()))
    }

    /// Register an event handler id.
    pub fn event(mut self, event: &str, handler_id: &str) -> Self {
        self.node.events.insert(event.to_string(), handler_id.to_string());
        self
    }

    /// Set a platform-specific prop override.
    pub fn platform_prop(mut self, platform: &str, key: &str, value: PropValue) -> Self {
        self.node.platform_overrides
            .entry(platform.to_string())
            .or_default()
            .insert(key.to_string(), serde_json::to_value(&value).unwrap_or_default());
        self
    }

    pub fn child(mut self, child: WidgetNode) -> Self {
        self.node.children.push(child);
        self
    }

    pub fn children(mut self, children: Vec<WidgetNode>) -> Self {
        self.node.children.extend(children);
        self
    }

    pub fn build(self) -> WidgetNode {
        self.node
    }
}

// ─── UUID helper (no dependency) ─────────────────────────────────────────────
fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    // Simple pseudo-UUID from time + counter
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        nanos, (n >> 16) & 0xFFFF, n & 0xFFF,
        0x8000 | (n >> 32 & 0x3FFF), n & 0xFFFFFFFFFFFF)
}

// ═══════════════════════════════════════════════════════════════════════════════
// SECTION 11 — PUBLIC API  (what Lumex language builtins call into)
// ═══════════════════════════════════════════════════════════════════════════════

pub use self::{
    PropValue as LxPropValue,
    ColorValue as LxColor,
    EasingCurve as LxCurve,
    AnimationSpec as LxAnimSpec,
    AnimationRepeat as LxAnimRepeat,
    AnimationController as LxAnimCtrl,
    StateStore as LxState,
    EventBus as LxEventBus,
    EventPayload as LxEvent,
    ThemeRuntime as LxTheme,
    ThemeMode as LxThemeMode,
    PlatformTheme as LxPlatformTheme,
    WidgetRegistry as LxRegistry,
    CustomWidgetDef as LxCustomWidget,
    PropSchema as LxPropSchema,
    EventSchema as LxEventSchema,
    PropType as LxPropType,
    DiffEngine as LxDiff,
    WidgetPatch as LxPatch,
    LumexRuntime as LxRuntime,
    LumexWidgetBuilder as LxWidget,
};
