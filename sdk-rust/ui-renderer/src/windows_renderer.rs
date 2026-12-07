use crate::ui_runtime::{compile_ui, LayoutNode, TargetPlatform, UiDocument, UiEvent, WidgetKind};
use std::collections::{BTreeMap, HashMap};
use std::ffi::c_void;
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

type Handle = *mut c_void;
type WindowProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const WS_VSCROLL: u32 = 0x00200000;
const SW_SHOW: i32 = 5;
const SW_MAXIMIZE: i32 = 3;
const SB_VERT: i32 = 1;
const SB_LINEUP: u16 = 0;
const SB_LINEDOWN: u16 = 1;
const SB_PAGEUP: u16 = 2;
const SB_PAGEDOWN: u16 = 3;
const SB_THUMBPOSITION: u16 = 4;
const SB_THUMBTRACK: u16 = 5;
const SB_TOP: u16 = 6;
const SB_BOTTOM: u16 = 7;
const SIF_RANGE: u32 = 0x0001;
const SIF_PAGE: u32 = 0x0002;
const SIF_POS: u32 = 0x0004;
const SIF_TRACKPOS: u32 = 0x0010;
const SRCCOPY: u32 = 0x00CC0020;
const WM_DESTROY: u32 = 0x0002;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SIZE: u32 = 0x0005;
const WM_CHAR: u32 = 0x0102;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_PAINT: u32 = 0x000F;
const WM_VSCROLL: u32 = 0x0115;
const WM_DPICHANGED: u32 = 0x02E0;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSELEAVE: u32 = 0x02A3;
const TME_LEAVE: u32 = 0x00000002;
const MK_LBUTTON: usize = 0x0001;
const CS_VREDRAW: u32 = 0x0001;
const CS_HREDRAW: u32 = 0x0002;
const AW_BLEND: u32 = 0x00080000;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const DT_CENTER: u32 = 0x00000001;
const DT_VCENTER: u32 = 0x00000004;
const DT_SINGLELINE: u32 = 0x00000020;
const DT_WORDBREAK: u32 = 0x00000010;
const DT_NOPREFIX: u32 = 0x00000800;
const TRANSPARENT: i32 = 1;
const PS_SOLID: i32 = 0;
const FW_NORMAL: i32 = 400;
const FW_BOLD: i32 = 700;
const DEFAULT_CHARSET: u32 = 1;
const OUT_DEFAULT_PRECIS: u32 = 0;
const CLIP_DEFAULT_PRECIS: u32 = 0;
const CLEARTYPE_QUALITY: u32 = 5;
const DEFAULT_PITCH: u32 = 0;
const FF_DONTCARE: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Message {
    hwnd: Handle,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[repr(C)]
struct PaintStruct {
    hdc: Handle,
    erase: i32,
    paint: Rect,
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct ScrollInfo {
    size: u32,
    mask: u32,
    min: i32,
    max: i32,
    page: u32,
    pos: i32,
    track_pos: i32,
}

#[repr(C)]
struct TrackMouseEventInfo {
    size: u32,
    flags: u32,
    window: Handle,
    hover_time: u32,
}

#[repr(C)]
struct WindowClass {
    style: u32,
    wnd_proc: Option<WindowProc>,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: *mut c_void,
    ) -> Handle;
    fn DefWindowProcW(window: Handle, message: u32, w_param: usize, l_param: isize) -> isize;
    fn ShowWindow(window: Handle, command: i32) -> i32;
    fn UpdateWindow(window: Handle) -> i32;
    fn AnimateWindow(window: Handle, duration: u32, flags: u32) -> i32;
    fn GetMessageW(message: *mut Message, window: Handle, min: u32, max: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn PostQuitMessage(exit_code: i32);
    fn MessageBoxW(window: Handle, text: *const u16, caption: *const u16, kind: u32) -> i32;
    fn SetWindowTextW(window: Handle, text: *const u16) -> i32;
    fn SetFocus(window: Handle) -> Handle;
    fn SetCapture(window: Handle) -> Handle;
    fn ReleaseCapture() -> i32;
    fn BeginPaint(window: Handle, paint: *mut PaintStruct) -> Handle;
    fn EndPaint(window: Handle, paint: *const PaintStruct) -> i32;
    fn GetClientRect(window: Handle, rect: *mut Rect) -> i32;
    fn FillRect(hdc: Handle, rect: *const Rect, brush: Handle) -> i32;
    fn InvalidateRect(window: Handle, rect: *const Rect, erase: i32) -> i32;
    fn SetScrollInfo(window: Handle, bar: i32, info: *const ScrollInfo, redraw: i32) -> i32;
    fn GetScrollInfo(window: Handle, bar: i32, info: *mut ScrollInfo) -> i32;
    fn SetProcessDpiAwarenessContext(context: Handle) -> i32;
    fn GetDpiForSystem() -> u32;
    fn GetDpiForWindow(window: Handle) -> u32;
    fn SetWindowPos(
        window: Handle,
        insert_after: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn SetTimer(window: Handle, id: usize, milliseconds: u32, callback: Handle) -> usize;
    fn KillTimer(window: Handle, id: usize) -> i32;
    fn TrackMouseEvent(event: *mut TrackMouseEventInfo) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateSolidBrush(color: u32) -> Handle;
    fn CreatePen(style: i32, width: i32, color: u32) -> Handle;
    fn CreateCompatibleDC(hdc: Handle) -> Handle;
    fn CreateCompatibleBitmap(hdc: Handle, width: i32, height: i32) -> Handle;
    fn DeleteDC(hdc: Handle) -> i32;
    fn BitBlt(
        destination: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        source: Handle,
        source_x: i32,
        source_y: i32,
        raster_operation: u32,
    ) -> i32;
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        char_set: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> Handle;
    fn SelectObject(hdc: Handle, object: Handle) -> Handle;
    fn DeleteObject(object: Handle) -> i32;
    fn SetBkMode(hdc: Handle, mode: i32) -> i32;
    fn SetTextColor(hdc: Handle, color: u32) -> u32;
    fn RoundRect(
        hdc: Handle,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        ellipse_x: i32,
        ellipse_y: i32,
    ) -> i32;
    fn Ellipse(hdc: Handle, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn MoveToEx(hdc: Handle, x: i32, y: i32, previous: *mut Point) -> i32;
    fn LineTo(hdc: Handle, x: i32, y: i32) -> i32;
    fn DrawTextW(hdc: Handle, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(module: *const u16) -> Handle;
    fn OutputDebugStringW(output: *const u16);
}

static UI_DOCUMENT: OnceLock<Arc<RwLock<UiDocument>>> = OnceLock::new();
static LIVE_REVISION: OnceLock<Arc<AtomicU64>> = OnceLock::new();
static LAST_RENDERED_REVISION: AtomicU64 = AtomicU64::new(0);
type EventHandler = Arc<dyn Fn(UiEvent) + Send + Sync>;
static EVENT_HANDLER: OnceLock<Mutex<Option<EventHandler>>> = OnceLock::new();
static SCROLL_OFFSET: AtomicI32 = AtomicI32::new(0);
static CONTROL_VALUES: OnceLock<Mutex<HashMap<String, ControlValue>>> = OnceLock::new();
static FOCUSED_TEXT_CONTROL: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static DRAGGING_SLIDER: OnceLock<Mutex<Option<(String, usize)>>> = OnceLock::new();
static PRESSED_BUTTON: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static HOVERED_BUTTON: OnceLock<Mutex<Option<String>>> = OnceLock::new();

#[derive(Clone)]
struct DrawItem {
    kind: WidgetKind,
    name: String,
    text: String,
    properties: BTreeMap<String, String>,
    rect: Rect,
    font_size: i32,
    color: u32,
    bold: bool,
}

struct ScreenLayout {
    card: Rect,
    items: Vec<DrawItem>,
    buttons: Vec<ButtonHitTarget>,
    controls: Vec<ControlHitTarget>,
    splitters: Vec<SplitterHitTarget>,
    radius: i32,
    scale: f32,
    scroll_limit: i32,
    is_ide: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SplitterKind {
    Left,
    Right,
    Bottom,
}

#[derive(Clone, Copy)]
struct SplitterHitTarget {
    rect: Rect,
    kind: SplitterKind,
}

#[derive(Clone, Copy)]
struct SplitterDrag {
    kind: SplitterKind,
    start_x: i32,
    start_y: i32,
    start_value: f32,
}

#[derive(Clone)]
struct IdePaneState {
    left_width: f32,
    right_width: f32,
    bottom_height: f32,
    left_collapsed: bool,
    right_collapsed: bool,
    bottom_collapsed: bool,
    dragging: Option<SplitterDrag>,
}

impl Default for IdePaneState {
    fn default() -> Self {
        Self {
            left_width: 255.0,
            right_width: 285.0,
            bottom_height: 165.0,
            left_collapsed: false,
            right_collapsed: false,
            bottom_collapsed: false,
            dragging: None,
        }
    }
}

static IDE_PANE_STATE: OnceLock<Mutex<IdePaneState>> = OnceLock::new();

fn ide_pane_state() -> &'static Mutex<IdePaneState> {
    IDE_PANE_STATE.get_or_init(|| Mutex::new(IdePaneState::default()))
}

struct ButtonHitTarget {
    rect: Rect,
    widget: String,
    widget_id: Option<String>,
    label: String,
    properties: BTreeMap<String, String>,
    events: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
enum ControlValue {
    Text(String),
    Bool(bool),
    Number(f32),
    Range(f32, f32),
}

#[derive(Clone)]
struct ControlHitTarget {
    rect: Rect,
    widget: String,
    widget_id: Option<String>,
    role: NativeWidgetRole,
    label: String,
    state_key: String,
    radio_group: Option<String>,
    properties: BTreeMap<String, String>,
    events: Vec<(String, String)>,
}

struct WidgetSpec {
    kind: WidgetKind,
    name: String,
    text: String,
    properties: BTreeMap<String, String>,
    widget_id: Option<String>,
    events: Vec<(String, String)>,
    is_title: bool,
    children: Vec<WidgetSpec>,
}

struct LayoutMetrics {
    title_size: i32,
    body_size: i32,
    button_size: i32,
    spacing: i32,
    text_color: u32,
    muted_color: u32,
    scale: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NativeWidgetRole {
    Generic,
    Wrapper,
    AppBar,
    Button,
    TextField,
    Checkbox,
    Radio,
    Switch,
    Slider,
    Progress,
    Image,
    Icon,
}

fn native_widget_role(name: &str) -> NativeWidgetRole {
    match name.to_ascii_lowercase().as_str() {
        "scaffold"
        | "adaptivescaffold"
        | "container"
        | "safearea"
        | "decoratedbox"
        | "material"
        | "align"
        | "sizedbox"
        | "expanded"
        | "flexible"
        | "visibility"
        | "ignorepointer"
        | "absorbpointer"
        | "listview"
        | "singlechildscrollview"
        | "customscrollview"
        | "listtile" => NativeWidgetRole::Wrapper,
        "appbar" => NativeWidgetRole::AppBar,
        "elevatedbutton"
        | "filledbutton"
        | "outlinedbutton"
        | "textbutton"
        | "iconbutton"
        | "floatingactionbutton"
        | "cupertinobutton"
        | "actionchip" => NativeWidgetRole::Button,
        "textfield" | "textformfield" | "searchbar" | "searchfield" | "richeditor" => {
            NativeWidgetRole::TextField
        }
        "checkbox" | "checkboxlisttile" => NativeWidgetRole::Checkbox,
        "radio" | "radiolisttile" => NativeWidgetRole::Radio,
        "switch" | "switchlisttile" => NativeWidgetRole::Switch,
        "slider" | "rangeslider" => NativeWidgetRole::Slider,
        name if name.contains("progressindicator") => NativeWidgetRole::Progress,
        "image" | "fadeinimage" | "circleavatar" => NativeWidgetRole::Image,
        "icon" => NativeWidgetRole::Icon,
        _ => NativeWidgetRole::Generic,
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn color_ref(hex: &str) -> u32 {
    let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x00ff_ffff);
    ((value & 0x0000_ff00) | ((value & 0x00ff_0000) >> 16) | ((value & 0x0000_00ff) << 16))
        & 0x00ff_ffff
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FluentButtonStyle {
    Standard,
    Primary,
    Outlined,
    Text,
}

#[derive(Clone, Copy)]
struct FluentPalette {
    accent: u32,
    accent_hover: u32,
    accent_pressed: u32,
    accent_foreground: u32,
    surface: u32,
    control: u32,
    control_hover: u32,
    control_pressed: u32,
    control_border: u32,
    text: u32,
    thumb: u32,
}

fn fluent_palette(dark: bool) -> FluentPalette {
    let (
        accent,
        accent_hover,
        accent_pressed,
        accent_foreground,
        surface,
        control,
        control_hover,
        control_pressed,
        control_border,
        text,
        thumb,
    ) = if dark {
        (
            "#60CDFF", "#75D5FF", "#42B7EF", "#003E4E", "#2B2B2B", "#2D2D2D", "#383838", "#404040",
            "#3D3D3D", "#FFFFFF", "#F3F3F3",
        )
    } else {
        (
            "#005FB8", "#1975CC", "#004C91", "#FFFFFF", "#FFFFFF", "#F9F9F9", "#F2F2F2", "#EAEAEA",
            "#D6D6D6", "#1A1A1A", "#FFFFFF",
        )
    };
    FluentPalette {
        accent: color_ref(accent),
        accent_hover: color_ref(accent_hover),
        accent_pressed: color_ref(accent_pressed),
        accent_foreground: color_ref(accent_foreground),
        surface: color_ref(surface),
        control: color_ref(control),
        control_hover: color_ref(control_hover),
        control_pressed: color_ref(control_pressed),
        control_border: color_ref(control_border),
        text: color_ref(text),
        thumb: color_ref(thumb),
    }
}

fn is_dark_theme(background: &str) -> bool {
    let value = u32::from_str_radix(background.trim_start_matches('#'), 16).unwrap_or(0);
    let red = (value >> 16) & 0xFF;
    let green = (value >> 8) & 0xFF;
    let blue = value & 0xFF;
    (red * 299 + green * 587 + blue * 114) / 1000 < 128
}

fn apply_windows_fluent_theme(document: &mut UiDocument) {
    let dark = is_dark_theme(&document.theme.background);
    document.theme.accent = if dark { "#60CDFF" } else { "#005FB8" }.to_string();
    document.theme.background = if dark { "#202020" } else { "#F3F3F3" }.to_string();
    document.theme.surface = if dark { "#2B2B2B" } else { "#FFFFFF" }.to_string();
    document.theme.text = if dark { "#FFFFFF" } else { "#1A1A1A" }.to_string();
    document.theme.muted_text = if dark { "#B3B3B3" } else { "#616161" }.to_string();
    document.theme.border = if dark { "#3D3D3D" } else { "#D6D6D6" }.to_string();
    document.theme.radius_dp = 6.0;
    document.theme.spacing_dp = 8.0;
    document.theme.font_size_dp = 14.0;
}

fn fluent_button_style(item: &DrawItem) -> FluentButtonStyle {
    let name = item.name.to_ascii_lowercase();
    let style = property_text_from_map(&item.properties, &["buttonStyle", "variant", "style"])
        .unwrap_or_default()
        .to_ascii_lowercase();
    let widget_id = property_text_from_map(&item.properties, &["widgetId"]).unwrap_or_default();
    if matches!(style.as_str(), "primary" | "filled" | "accent")
        || matches!(
            name.as_str(),
            "filledbutton" | "elevatedbutton" | "floatingactionbutton"
        )
        || matches!(
            widget_id.as_str(),
            "build-project" | "run-project" | "agent-send" | "terminal-run"
        )
    {
        FluentButtonStyle::Primary
    } else if style == "text" || name == "textbutton" || name == "hyperlinkbutton" {
        FluentButtonStyle::Text
    } else if style == "outlined" || name == "outlinedbutton" {
        FluentButtonStyle::Outlined
    } else {
        FluentButtonStyle::Standard
    }
}

fn fluent_button_colors(item: &DrawItem, palette: FluentPalette) -> (u32, u32, u32) {
    let style = fluent_button_style(item);
    let pressed = property_enabled_map(&item.properties, &["demoPressed"]);
    let hovered = property_enabled_map(&item.properties, &["demoHovered"]);
    match style {
        FluentButtonStyle::Primary => (
            if pressed {
                palette.accent_pressed
            } else if hovered {
                palette.accent_hover
            } else {
                palette.accent
            },
            palette.accent,
            palette.accent_foreground,
        ),
        FluentButtonStyle::Text => (palette.surface, palette.surface, palette.accent),
        FluentButtonStyle::Standard | FluentButtonStyle::Outlined => (
            if pressed {
                palette.control_pressed
            } else if hovered {
                palette.control_hover
            } else {
                palette.control
            },
            palette.control_border,
            palette.text,
        ),
    }
}

unsafe fn draw_fluent_button(hdc: Handle, item: &DrawItem, palette: FluentPalette, scale: f32) {
    let (fill, border, text_color) = fluent_button_colors(item, palette);
    draw_round_rect(hdc, item.rect, fill, border, (4.0 * scale).round() as i32);
    let mut label = item.clone();
    label.color = text_color;
    draw_item(hdc, &label, true);
}

fn widget_spec(node: &LayoutNode, has_title: &mut bool) -> WidgetSpec {
    let is_title = node.kind == WidgetKind::Text && !*has_title;
    if is_title {
        *has_title = true;
    }
    WidgetSpec {
        kind: node.kind,
        name: node.name.clone(),
        text: node.text.clone().unwrap_or_default(),
        properties: node.properties.clone(),
        widget_id: node.properties.get("widgetId").map(|value| {
            crate::ui_runtime::parse_string_literal(value).unwrap_or_else(|_| value.clone())
        }),
        events: node
            .events
            .iter()
            .map(|(name, handler)| (name.clone(), handler.clone()))
            .collect(),
        is_title,
        children: node
            .children
            .iter()
            .map(|child| widget_spec(child, has_title))
            .collect(),
    }
}

fn line_count(text: &str, width: i32, font_size: i32) -> i32 {
    let char_width = (font_size as f32 * 0.56).max(1.0);
    let chars_per_line = ((width as f32 / char_width).floor() as usize).max(1);
    let chars = text.chars().count().max(1);
    chars.div_ceil(chars_per_line) as i32
}

fn font_size(spec: &WidgetSpec, metrics: &LayoutMetrics) -> i32 {
    let text_style = property_text(spec, &["style"])
        .unwrap_or_default()
        .to_ascii_lowercase();
    if spec.kind == WidgetKind::Text
        && matches!(
            text_style.as_str(),
            "body"
                | "bodylarge"
                | "bodymedium"
                | "bodysmall"
                | "caption"
                | "label"
                | "labelmedium"
                | "labelsmall"
        )
    {
        return metrics.body_size;
    }
    match spec.kind {
        WidgetKind::Button => metrics.button_size,
        WidgetKind::Text if spec.is_title => metrics.title_size,
        WidgetKind::Text => metrics.body_size,
        _ => metrics.body_size,
    }
}

fn widget_width(spec: &WidgetSpec, max_width: i32, metrics: &LayoutMetrics) -> i32 {
    let size = match spec.kind {
        WidgetKind::Text => {
            (spec.text.chars().count() as f32 * font_size(spec, metrics) as f32 * 0.56).round()
                as i32
        }
        WidgetKind::Button => {
            (spec.text.chars().count() as f32 * metrics.button_size as f32 * 0.58).round() as i32
                + (metrics.button_size as f32 * 2.5).round() as i32
        }
        WidgetKind::Column => spec
            .children
            .iter()
            .map(|child| widget_width(child, max_width, metrics))
            .max()
            .unwrap_or(1),
        WidgetKind::Custom => match native_widget_role(&spec.name) {
            NativeWidgetRole::Button => {
                (widget_label(spec).chars().count() as f32 * metrics.button_size as f32 * 0.58)
                    .round() as i32
                    + (metrics.button_size as f32 * 2.5).round() as i32
            }
            NativeWidgetRole::TextField
            | NativeWidgetRole::Slider
            | NativeWidgetRole::Progress
            | NativeWidgetRole::AppBar => max_width,
            NativeWidgetRole::Checkbox | NativeWidgetRole::Radio | NativeWidgetRole::Switch => {
                (widget_label(spec).chars().count() as f32 * metrics.body_size as f32 * 0.56)
                    .round() as i32
                    + metrics.body_size * 2
            }
            NativeWidgetRole::Image => (metrics.body_size * 5).max(64),
            NativeWidgetRole::Icon => (metrics.body_size * 2).max(24),
            NativeWidgetRole::Wrapper if spec.name.eq_ignore_ascii_case("SizedBox") => {
                let width = property_number_from_map(&spec.properties, &["width"], 0.0);
                if width > 0.0 {
                    (width * metrics.scale).round() as i32
                } else {
                    spec.children
                        .iter()
                        .map(|child| widget_width(child, max_width, metrics))
                        .max()
                        .unwrap_or(1)
                }
            }
            NativeWidgetRole::Wrapper | NativeWidgetRole::Generic => spec
                .children
                .iter()
                .map(|child| widget_width(child, max_width, metrics))
                .max()
                .unwrap_or_else(|| {
                    (spec.name.chars().count() as f32 * metrics.body_size as f32 * 0.56).round()
                        as i32
                        + metrics.spacing * 2
                }),
        },
        WidgetKind::Row | WidgetKind::Wrap => {
            let children_width = spec
                .children
                .iter()
                .map(|child| widget_width(child, max_width, metrics))
                .sum::<i32>();
            children_width + metrics.spacing * spec.children.len().saturating_sub(1) as i32
        }
        WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding => spec
            .children
            .first()
            .map(|child| widget_width(child, max_width, metrics) + metrics.spacing * 2)
            .unwrap_or(0),
        WidgetKind::Center => spec
            .children
            .first()
            .map(|child| widget_width(child, max_width, metrics))
            .unwrap_or(0),
        WidgetKind::Divider => max_width,
        WidgetKind::Spacer => 0,
        WidgetKind::Stack => spec
            .children
            .iter()
            .map(|child| widget_width(child, max_width, metrics))
            .max()
            .unwrap_or(0),
    };
    if spec.kind == WidgetKind::Spacer {
        0
    } else {
        size.max(1).min(max_width.max(1))
    }
}

fn widget_height(spec: &WidgetSpec, width: i32, metrics: &LayoutMetrics) -> i32 {
    match spec.kind {
        WidgetKind::Text => {
            let size = font_size(spec, metrics);
            let line_height = if spec.is_title { 1.12 } else { 1.55 };
            (size as f32 * line_height).round() as i32 * line_count(&spec.text, width.max(1), size)
        }
        WidgetKind::Button => ((metrics.button_size as f32 * 2.3).round() as i32)
            .max((32.0 * metrics.scale).round() as i32),
        WidgetKind::Column => {
            let mut height = 0;
            for (index, child) in spec.children.iter().enumerate() {
                if index > 0 {
                    height += metrics.spacing;
                }
                let child_width = if child.kind == WidgetKind::Button {
                    widget_width(child, width, metrics)
                } else {
                    width
                };
                height += widget_height(child, child_width, metrics);
            }
            height
        }
        WidgetKind::Custom => match native_widget_role(&spec.name) {
            NativeWidgetRole::Button => ((metrics.button_size as f32 * 2.3).round() as i32)
                .max((32.0 * metrics.scale).round() as i32),
            NativeWidgetRole::TextField if spec.name.eq_ignore_ascii_case("RichEditor") => {
                let lines = property_number_from_map(&spec.properties, &["maxLines"], 12.0)
                    .ceil()
                    .clamp(1.0, 40.0) as i32;
                (metrics.body_size * lines + metrics.spacing).max(44)
            }
            NativeWidgetRole::TextField => {
                (metrics.body_size * 2).max((44.0 * metrics.scale) as i32)
            }
            NativeWidgetRole::Checkbox | NativeWidgetRole::Radio | NativeWidgetRole::Switch => {
                (metrics.body_size * 2).max(32)
            }
            NativeWidgetRole::Slider | NativeWidgetRole::Progress => {
                (metrics.body_size * 2).max(24)
            }
            NativeWidgetRole::Image => (metrics.body_size * 5).max(64),
            NativeWidgetRole::Icon => (metrics.body_size * 2).max(24),
            NativeWidgetRole::AppBar => {
                (metrics.body_size * 2).max(40)
                    + spec
                        .children
                        .iter()
                        .enumerate()
                        .fold(0, |height, (index, child)| {
                            height
                                + if index > 0 { metrics.spacing } else { 0 }
                                + widget_height(child, width, metrics)
                        })
            }
            NativeWidgetRole::Wrapper if spec.name.eq_ignore_ascii_case("SizedBox") => {
                let height = property_number_from_map(&spec.properties, &["height"], 0.0);
                if height > 0.0 {
                    (height * metrics.scale).round() as i32
                } else {
                    spec.children
                        .iter()
                        .enumerate()
                        .fold(0, |height, (index, child)| {
                            height
                                + if index > 0 { metrics.spacing } else { 0 }
                                + widget_height(child, width, metrics)
                        })
                }
            }
            NativeWidgetRole::Wrapper => {
                spec.children
                    .iter()
                    .enumerate()
                    .fold(0, |height, (index, child)| {
                        height
                            + if index > 0 { metrics.spacing } else { 0 }
                            + widget_height(child, width, metrics)
                    })
            }
            NativeWidgetRole::Generic => {
                let mut height = metrics.body_size + metrics.spacing;
                for child in &spec.children {
                    height += metrics.spacing + widget_height(child, width, metrics);
                }
                height
            }
        },
        WidgetKind::Row | WidgetKind::Wrap => {
            let mut total_height = 0;
            let mut line_width = 0;
            let mut line_height = 0;
            for child in &spec.children {
                let child_width = widget_width(child, width, metrics);
                let child_height = widget_height(child, child_width, metrics);
                let next_width = if line_width == 0 {
                    child_width
                } else {
                    line_width + metrics.spacing + child_width
                };
                if line_width > 0 && next_width > width {
                    total_height += line_height + metrics.spacing;
                    line_width = child_width;
                    line_height = child_height;
                } else {
                    line_width = next_width;
                    line_height = line_height.max(child_height);
                }
            }
            total_height + line_height
        }
        WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding => spec
            .children
            .first()
            .map(|child| {
                widget_height(child, (width - metrics.spacing * 2).max(1), metrics)
                    + metrics.spacing * 2
            })
            .unwrap_or(0),
        WidgetKind::Center => spec
            .children
            .first()
            .map(|child| widget_height(child, width, metrics))
            .unwrap_or(0),
        WidgetKind::Divider => metrics.scale.round().max(1.0) as i32,
        WidgetKind::Spacer => metrics.spacing,
        WidgetKind::Stack => spec
            .children
            .iter()
            .map(|child| widget_height(child, width, metrics))
            .max()
            .unwrap_or(0),
    }
}

fn property_text(spec: &WidgetSpec, names: &[&str]) -> Option<String> {
    property_text_from_map(&spec.properties, names)
}

fn property_text_from_map(properties: &BTreeMap<String, String>, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        properties.get(*name).map(|value| {
            crate::ui_runtime::parse_string_literal(value)
                .unwrap_or_else(|_| value.trim().to_string())
        })
    })
}

fn widget_label(spec: &WidgetSpec) -> String {
    if !spec.text.is_empty() {
        return spec.text.clone();
    }
    let role = native_widget_role(&spec.name);
    let names = match role {
        NativeWidgetRole::Button => &["label", "tooltip"][..],
        NativeWidgetRole::TextField => &[
            "value",
            "initialValue",
            "hintText",
            "placeholder",
            "semanticsLabel",
        ][..],
        NativeWidgetRole::Checkbox | NativeWidgetRole::Radio | NativeWidgetRole::Switch => {
            &["label", "labelText", "title"][..]
        }
        NativeWidgetRole::AppBar => &["title", "label"][..],
        NativeWidgetRole::Image => &["alt", "semanticsLabel"][..],
        NativeWidgetRole::Icon => &["glyph", "icon", "name"][..],
        _ => &[][..],
    };
    property_text(spec, names)
        .or_else(|| {
            (role == NativeWidgetRole::Button)
                .then(|| {
                    spec.children
                        .iter()
                        .find(|child| child.kind == WidgetKind::Text)
                        .map(|child| child.text.clone())
                })
                .flatten()
        })
        .unwrap_or_else(|| {
            if role == NativeWidgetRole::Generic {
                spec.name.clone()
            } else {
                String::new()
            }
        })
}

fn property_number_from_map(
    properties: &BTreeMap<String, String>,
    names: &[&str],
    fallback: f32,
) -> f32 {
    names
        .iter()
        .find_map(|name| properties.get(*name))
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(fallback)
}

fn property_range_from_map(
    properties: &BTreeMap<String, String>,
    name: &str,
) -> Option<(f32, f32)> {
    let value = property_text_from_map(properties, &[name])?;
    let mut values = value
        .trim_matches(|character| matches!(character, '[' | ']'))
        .split(',')
        .map(|part| part.trim().parse::<f32>().ok());
    let start = values.next()??;
    let end = values.next()??;
    if values.next().is_some() || !start.is_finite() || !end.is_finite() {
        return None;
    }
    Some((start, end))
}

fn property_enabled_map(properties: &BTreeMap<String, String>, names: &[&str]) -> bool {
    names
        .iter()
        .find_map(|name| properties.get(*name))
        .map_or(false, |value| matches!(value.trim(), "true" | "\"true\""))
}

fn property_disabled_map(properties: &BTreeMap<String, String>) -> bool {
    properties
        .get("enabled")
        .map_or(false, |value| matches!(value.trim(), "false" | "\"false\""))
}

fn control_state_key(widget: &str, widget_id: Option<&str>, rect: Rect) -> String {
    widget_id.map_or_else(
        || format!("{widget}:{}:{}", rect.left, rect.top),
        |id| format!("{widget}:{id}"),
    )
}

fn button_state_key(button: &ButtonHitTarget) -> String {
    control_state_key(&button.widget, button.widget_id.as_deref(), button.rect)
}

fn control_state() -> &'static Mutex<HashMap<String, ControlValue>> {
    CONTROL_VALUES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn apply_button_interaction_state(
    items: &mut [DrawItem],
    pressed: Option<&str>,
    hovered: Option<&str>,
) {
    for item in items.iter_mut().filter(|item| {
        item.kind == WidgetKind::Button
            || native_widget_role(&item.name) == NativeWidgetRole::Button
    }) {
        let widget_id = property_text_from_map(&item.properties, &["widgetId"]);
        let key = control_state_key(&item.name, widget_id.as_deref(), item.rect);
        let is_hovered = hovered == Some(key.as_str());
        item.properties
            .insert("demoHovered".to_string(), is_hovered.to_string());
        item.properties.insert(
            "demoPressed".to_string(),
            (pressed == Some(key.as_str()) && is_hovered).to_string(),
        );
    }
}

fn initial_control_value(target: &ControlHitTarget) -> ControlValue {
    match target.role {
        NativeWidgetRole::TextField => ControlValue::Text(
            property_text_from_map(&target.properties, &["value", "initialValue"])
                .unwrap_or_default(),
        ),
        NativeWidgetRole::Checkbox | NativeWidgetRole::Switch => ControlValue::Bool(
            property_enabled_map(&target.properties, &["value", "checked"]),
        ),
        NativeWidgetRole::Radio => {
            let value = property_text_from_map(&target.properties, &["value"]).unwrap_or_default();
            let group_value =
                property_text_from_map(&target.properties, &["groupValue"]).unwrap_or_default();
            ControlValue::Bool(value == group_value)
        }
        NativeWidgetRole::Slider if target.widget.eq_ignore_ascii_case("RangeSlider") => {
            let range = property_range_from_map(&target.properties, "values").unwrap_or((
                property_number_from_map(&target.properties, &["min"], 0.0),
                property_number_from_map(&target.properties, &["max"], 100.0),
            ));
            ControlValue::Range(range.0, range.1)
        }
        NativeWidgetRole::Slider => ControlValue::Number(property_number_from_map(
            &target.properties,
            &["value"],
            property_number_from_map(&target.properties, &["min"], 0.0),
        )),
        _ => ControlValue::Number(0.0),
    }
}

fn current_control_value(target: &ControlHitTarget) -> ControlValue {
    control_state()
        .lock()
        .expect("Windows UI control state lock is not poisoned")
        .get(&target.state_key)
        .cloned()
        .unwrap_or_else(|| initial_control_value(target))
}

fn store_control_value(target: &ControlHitTarget, value: ControlValue) {
    control_state()
        .lock()
        .expect("Windows UI control state lock is not poisoned")
        .insert(target.state_key.clone(), value);
}

fn apply_control_values(items: &mut [DrawItem]) {
    let focused = FOCUSED_TEXT_CONTROL
        .get_or_init(|| Mutex::new(None))
        .lock()
        .expect("Windows UI text focus lock is not poisoned")
        .clone();
    let values = control_state()
        .lock()
        .expect("Windows UI control state lock is not poisoned");
    for item in items.iter_mut() {
        let role = native_widget_role(&item.name);
        if !matches!(
            role,
            NativeWidgetRole::TextField
                | NativeWidgetRole::Checkbox
                | NativeWidgetRole::Radio
                | NativeWidgetRole::Switch
                | NativeWidgetRole::Slider
        ) {
            continue;
        }
        let widget_id = property_text_from_map(&item.properties, &["widgetId"]);
        let key = control_state_key(&item.name, widget_id.as_deref(), item.rect);
        if role == NativeWidgetRole::TextField {
            item.properties.insert(
                "focused".to_string(),
                (focused.as_deref() == Some(key.as_str())).to_string(),
            );
        }
        let Some(value) = values.get(&key) else {
            continue;
        };
        match value {
            ControlValue::Text(value) => item.text = value.clone(),
            ControlValue::Bool(value) if role == NativeWidgetRole::Radio => {
                item.properties
                    .insert("selected".to_string(), value.to_string());
            }
            ControlValue::Bool(value) => {
                item.properties
                    .insert("value".to_string(), value.to_string());
            }
            ControlValue::Number(value) => {
                item.properties
                    .insert("value".to_string(), value.to_string());
            }
            ControlValue::Range(start, end) => {
                item.properties
                    .insert("values".to_string(), format!("\"[{start},{end}]\""));
            }
        }
    }
    drop(values);
    let pressed = PRESSED_BUTTON
        .get_or_init(|| Mutex::new(None))
        .lock()
        .expect("Windows UI pressed button state lock is not poisoned")
        .clone();
    let hovered = HOVERED_BUTTON
        .get_or_init(|| Mutex::new(None))
        .lock()
        .expect("Windows UI hovered button state lock is not poisoned")
        .clone();
    apply_button_interaction_state(items, pressed.as_deref(), hovered.as_deref());
}

fn dispatch_control_event(
    target: &ControlHitTarget,
    event_type: &str,
    value: Option<String>,
    checked: Option<bool>,
) {
    for (name, handler) in &target.events {
        let mut payload = BTreeMap::new();
        payload.insert("type".to_string(), event_type.to_string());
        payload.insert("label".to_string(), target.label.clone());
        if let Some(value) = &value {
            payload.insert("value".to_string(), value.clone());
        }
        if let Some(checked) = checked {
            payload.insert("checked".to_string(), checked.to_string());
        }
        dispatch_event(UiEvent {
            screen: current_document().screen,
            widget: target.widget.clone(),
            widget_id: target.widget_id.clone(),
            name: name.clone(),
            handler: handler.clone(),
            payload,
        });
    }
}

fn current_document() -> UiDocument {
    let mut document = UI_DOCUMENT
        .get()
        .expect("UI document is initialized")
        .read()
        .expect("Windows UI document lock is not poisoned")
        .clone();
    apply_windows_fluent_theme(&mut document);
    document
}

fn hovered_button_at(layout: &ScreenLayout, x: i32, y: i32) -> Option<String> {
    layout
        .buttons
        .iter()
        .rev()
        .find(|button| {
            !property_disabled_map(&button.properties)
                && x >= button.rect.left
                && x < button.rect.right
                && y >= button.rect.top
                && y < button.rect.bottom
        })
        .map(button_state_key)
}

fn update_hovered_button(layout: &ScreenLayout, x: i32, y: i32) -> bool {
    let hovered = hovered_button_at(layout, x, y);
    let mut current = HOVERED_BUTTON
        .get_or_init(|| Mutex::new(None))
        .lock()
        .expect("Windows UI hovered button state lock is not poisoned");
    if *current == hovered {
        false
    } else {
        *current = hovered;
        true
    }
}

fn target_at(layout: &ScreenLayout, x: i32, y: i32) -> Option<&ControlHitTarget> {
    layout.controls.iter().rev().find(|target| {
        !property_disabled_map(&target.properties)
            && x >= target.rect.left
            && x < target.rect.right
            && y >= target.rect.top
            && y < target.rect.bottom
    })
}

fn slider_value_at(target: &ControlHitTarget, x: i32) -> f32 {
    let minimum = property_number_from_map(&target.properties, &["min"], 0.0);
    let maximum = property_number_from_map(&target.properties, &["max"], 100.0);
    let min = minimum.min(maximum);
    let max = minimum.max(maximum);
    let width = (target.rect.right - target.rect.left).max(1) as f32;
    let raw = min + ((x - target.rect.left) as f32 / width).clamp(0.0, 1.0) * (max - min);
    let divisions = property_number_from_map(&target.properties, &["divisions"], 0.0);
    let step = if divisions > 0.0 {
        (max - min) / divisions
    } else {
        property_number_from_map(&target.properties, &["step"], 0.0)
    };
    if step > 0.0 {
        (min + ((raw - min) / step).round() * step).clamp(min, max)
    } else {
        raw.clamp(min, max)
    }
}

fn update_slider_value(target: &ControlHitTarget, x: i32, thumb: usize) -> ControlValue {
    if property_disabled_map(&target.properties) {
        return current_control_value(target);
    }
    let value = slider_value_at(target, x);
    let next = match current_control_value(target) {
        ControlValue::Range(start, end) => {
            if thumb == 0 {
                ControlValue::Range(value.min(end), end)
            } else {
                ControlValue::Range(start, value.max(start))
            }
        }
        _ => ControlValue::Number(value),
    };
    store_control_value(target, next.clone());
    match next {
        ControlValue::Number(value) => {
            dispatch_control_event(target, "input", Some(value.to_string()), None);
        }
        ControlValue::Range(start, end) => {
            dispatch_control_event(target, "input", Some(format!("[{start},{end}]")), None);
        }
        _ => {}
    }
    next
}

fn activate_control(target: &ControlHitTarget, layout: &ScreenLayout) {
    match target.role {
        NativeWidgetRole::TextField => {
            *FOCUSED_TEXT_CONTROL
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI text focus lock is not poisoned") =
                Some(target.state_key.clone());
        }
        NativeWidgetRole::Checkbox | NativeWidgetRole::Switch => {
            let checked = !matches!(current_control_value(target), ControlValue::Bool(true));
            store_control_value(target, ControlValue::Bool(checked));
            dispatch_control_event(target, "change", Some(checked.to_string()), Some(checked));
        }
        NativeWidgetRole::Radio => {
            if target.radio_group.is_some() {
                for sibling in &layout.controls {
                    if sibling.role == NativeWidgetRole::Radio
                        && sibling.radio_group == target.radio_group
                    {
                        store_control_value(
                            sibling,
                            ControlValue::Bool(sibling.state_key == target.state_key),
                        );
                    }
                }
            } else {
                store_control_value(target, ControlValue::Bool(true));
            }
            let value = property_text_from_map(&target.properties, &["value"])
                .unwrap_or_else(|| "true".to_string());
            dispatch_control_event(target, "change", Some(value), Some(true));
        }
        _ => {}
    }
}

fn edit_text_control(target: &ControlHitTarget, character: char) {
    if property_disabled_map(&target.properties)
        || property_enabled_map(&target.properties, &["readOnly"])
    {
        return;
    }
    let ControlValue::Text(text) = current_control_value(target) else {
        return;
    };
    let Some(text) = edited_text_value(
        &text,
        character,
        target.widget.eq_ignore_ascii_case("RichEditor"),
    ) else {
        return;
    };
    store_control_value(target, ControlValue::Text(text.clone()));
    dispatch_control_event(target, "input", Some(text), None);
}

fn edited_text_value(current: &str, character: char, multiline: bool) -> Option<String> {
    let mut text = current.to_string();
    match character {
        '\u{8}' => {
            text.pop();
        }
        '\r' | '\n' if multiline => text.push('\n'),
        value if !value.is_control() => text.push(value),
        _ => return None,
    }
    Some(text)
}

fn place_widget(
    spec: &WidgetSpec,
    bounds: Rect,
    metrics: &LayoutMetrics,
    items: &mut Vec<DrawItem>,
    buttons: &mut Vec<ButtonHitTarget>,
    controls: &mut Vec<ControlHitTarget>,
) {
    match spec.kind {
        WidgetKind::Text | WidgetKind::Button => {
            if spec.kind == WidgetKind::Button {
                buttons.push(ButtonHitTarget {
                    rect: bounds,
                    widget: spec.name.clone(),
                    widget_id: spec.widget_id.clone(),
                    label: spec.text.clone(),
                    properties: spec.properties.clone(),
                    events: spec.events.clone(),
                });
            }
            items.push(DrawItem {
                kind: spec.kind,
                name: spec.name.clone(),
                text: spec.text.clone(),
                properties: spec.properties.clone(),
                rect: bounds,
                font_size: font_size(spec, metrics),
                color: if spec.kind == WidgetKind::Button {
                    0x00ff_ffff
                } else if spec.is_title {
                    metrics.text_color
                } else {
                    metrics.muted_color
                },
                bold: spec.is_title,
            });
        }
        WidgetKind::Divider => items.push(DrawItem {
            kind: spec.kind,
            name: spec.name.clone(),
            text: String::new(),
            properties: spec.properties.clone(),
            rect: bounds,
            font_size: 0,
            color: 0,
            bold: false,
        }),
        WidgetKind::Spacer => {}
        WidgetKind::Custom => {
            let role = native_widget_role(&spec.name);
            if role != NativeWidgetRole::Wrapper {
                items.push(DrawItem {
                    kind: WidgetKind::Custom,
                    name: spec.name.clone(),
                    text: widget_label(spec),
                    properties: spec.properties.clone(),
                    rect: bounds,
                    font_size: metrics.body_size,
                    color: metrics.muted_color,
                    bold: false,
                });
            }
            if role == NativeWidgetRole::Button {
                buttons.push(ButtonHitTarget {
                    rect: bounds,
                    widget: spec.name.clone(),
                    widget_id: spec.widget_id.clone(),
                    label: widget_label(spec),
                    properties: spec.properties.clone(),
                    events: spec.events.clone(),
                });
            }
            if matches!(
                role,
                NativeWidgetRole::TextField
                    | NativeWidgetRole::Checkbox
                    | NativeWidgetRole::Radio
                    | NativeWidgetRole::Switch
                    | NativeWidgetRole::Slider
            ) {
                controls.push(ControlHitTarget {
                    rect: bounds,
                    widget: spec.name.clone(),
                    widget_id: spec.widget_id.clone(),
                    role,
                    label: widget_label(spec),
                    state_key: control_state_key(&spec.name, spec.widget_id.as_deref(), bounds),
                    radio_group: (role == NativeWidgetRole::Radio)
                        .then(|| {
                            property_text(spec, &["groupValue"])
                                .map(|value| format!("radio:{value}"))
                        })
                        .flatten(),
                    properties: spec.properties.clone(),
                    events: spec.events.clone(),
                });
            }
            let leading_height = match role {
                NativeWidgetRole::Wrapper => 0,
                NativeWidgetRole::AppBar => (metrics.body_size * 2).max(40),
                NativeWidgetRole::TextField
                | NativeWidgetRole::Checkbox
                | NativeWidgetRole::Radio
                | NativeWidgetRole::Switch
                | NativeWidgetRole::Slider
                | NativeWidgetRole::Progress
                | NativeWidgetRole::Image
                | NativeWidgetRole::Icon
                | NativeWidgetRole::Button => bounds.bottom - bounds.top,
                NativeWidgetRole::Generic => metrics.body_size + metrics.spacing,
            };
            let inset = if role == NativeWidgetRole::Wrapper {
                0
            } else {
                metrics.spacing
            };
            let content = Rect {
                left: bounds.left + inset,
                top: bounds.top
                    + leading_height
                    + if spec.children.is_empty() {
                        0
                    } else {
                        metrics.spacing
                    },
                right: (bounds.right - inset).max(bounds.left + inset),
                bottom: bounds.bottom - inset,
            };
            let mut cursor_y = content.top;
            for child in &spec.children {
                let width = if child.kind == WidgetKind::Button {
                    widget_width(child, content.right - content.left, metrics)
                } else {
                    content.right - content.left
                };
                let height = widget_height(child, width, metrics);
                let child_bounds = Rect {
                    left: content.left,
                    top: cursor_y,
                    right: content.left + width,
                    bottom: cursor_y + height,
                };
                place_widget(child, child_bounds, metrics, items, buttons, controls);
                cursor_y += height + metrics.spacing;
            }
        }
        WidgetKind::Card | WidgetKind::Surface => {
            items.push(DrawItem {
                kind: spec.kind,
                name: spec.name.clone(),
                text: String::new(),
                properties: spec.properties.clone(),
                rect: bounds,
                font_size: 0,
                color: 0,
                bold: false,
            });
            if let Some(child) = spec.children.first() {
                let inset = metrics.spacing;
                let content = Rect {
                    left: bounds.left + inset,
                    top: bounds.top + inset,
                    right: (bounds.right - inset).max(bounds.left + inset),
                    bottom: (bounds.bottom - inset).max(bounds.top + inset),
                };
                place_widget(child, content, metrics, items, buttons, controls);
            }
        }
        WidgetKind::Padding => {
            if let Some(child) = spec.children.first() {
                let inset = metrics.spacing;
                let content = Rect {
                    left: bounds.left + inset,
                    top: bounds.top + inset,
                    right: (bounds.right - inset).max(bounds.left + inset),
                    bottom: (bounds.bottom - inset).max(bounds.top + inset),
                };
                place_widget(child, content, metrics, items, buttons, controls);
            }
        }
        WidgetKind::Center => {
            if let Some(child) = spec.children.first() {
                let available_width = bounds.right - bounds.left;
                let available_height = bounds.bottom - bounds.top;
                let width = widget_width(child, available_width, metrics).min(available_width);
                let height = widget_height(child, width, metrics).min(available_height);
                let child_bounds = Rect {
                    left: bounds.left + (available_width - width) / 2,
                    top: bounds.top + (available_height - height) / 2,
                    right: bounds.left + (available_width + width) / 2,
                    bottom: bounds.top + (available_height + height) / 2,
                };
                place_widget(child, child_bounds, metrics, items, buttons, controls);
            }
        }
        WidgetKind::Stack => {
            let available_width = bounds.right - bounds.left;
            let available_height = bounds.bottom - bounds.top;
            for child in &spec.children {
                let child_bounds = if matches!(
                    child.kind,
                    WidgetKind::Card | WidgetKind::Surface | WidgetKind::Center
                ) {
                    bounds
                } else {
                    let width = widget_width(child, available_width, metrics).min(available_width);
                    let height = widget_height(child, width, metrics).min(available_height);
                    Rect {
                        left: bounds.left,
                        top: bounds.top,
                        right: bounds.left + width,
                        bottom: bounds.top + height,
                    }
                };
                place_widget(child, child_bounds, metrics, items, buttons, controls);
            }
        }
        WidgetKind::Column => {
            let spacer_count = spec
                .children
                .iter()
                .filter(|child| child.kind == WidgetKind::Spacer)
                .count();
            let fixed_height = spec
                .children
                .iter()
                .filter(|child| child.kind != WidgetKind::Spacer)
                .map(|child| widget_height(child, bounds.right - bounds.left, metrics))
                .sum::<i32>()
                + metrics.spacing * spec.children.len().saturating_sub(1) as i32
                + metrics.spacing * spacer_count as i32;
            let spacer_extra = if spacer_count > 0 {
                ((bounds.bottom - bounds.top - fixed_height).max(0)) / spacer_count as i32
            } else {
                0
            };
            let mut cursor_y = bounds.top;
            for (index, child) in spec.children.iter().enumerate() {
                if index > 0 {
                    cursor_y += metrics.spacing;
                }
                let width = if child.kind == WidgetKind::Button {
                    widget_width(child, bounds.right - bounds.left, metrics)
                } else {
                    bounds.right - bounds.left
                };
                let height = widget_height(child, width, metrics)
                    + if child.kind == WidgetKind::Spacer {
                        spacer_extra
                    } else {
                        0
                    };
                let child_bounds = Rect {
                    left: bounds.left,
                    top: cursor_y,
                    right: bounds.left + width,
                    bottom: cursor_y + height,
                };
                place_widget(child, child_bounds, metrics, items, buttons, controls);
                cursor_y += height;
            }
        }
        WidgetKind::Row | WidgetKind::Wrap => {
            let spacer_count = spec
                .children
                .iter()
                .filter(|child| child.kind == WidgetKind::Spacer)
                .count();
            let fixed_width = spec
                .children
                .iter()
                .filter(|child| child.kind != WidgetKind::Spacer)
                .map(|child| widget_width(child, bounds.right - bounds.left, metrics))
                .sum::<i32>();
            let spacer_width = if spacer_count > 0 {
                ((bounds.right
                    - bounds.left
                    - fixed_width
                    - metrics.spacing * spec.children.len().saturating_sub(1) as i32)
                    .max(0))
                    / spacer_count as i32
            } else {
                0
            };
            let mut cursor_x = bounds.left;
            let mut cursor_y = bounds.top;
            let mut line_height = 0;
            for child in &spec.children {
                let width = if child.kind == WidgetKind::Spacer {
                    spacer_width
                } else {
                    widget_width(child, bounds.right - bounds.left, metrics)
                };
                let height = widget_height(child, width, metrics);
                if cursor_x > bounds.left && cursor_x + metrics.spacing + width > bounds.right {
                    cursor_x = bounds.left;
                    cursor_y += line_height + metrics.spacing;
                    line_height = 0;
                }
                if cursor_x > bounds.left {
                    cursor_x += metrics.spacing;
                }
                let child_bounds = Rect {
                    left: cursor_x,
                    top: cursor_y,
                    right: (cursor_x + width).min(bounds.right),
                    bottom: cursor_y + height,
                };
                place_widget(child, child_bounds, metrics, items, buttons, controls);
                cursor_x += width;
                line_height = line_height.max(height);
            }
        }
    }
}

fn calculate_layout(document: &UiDocument, width: i32, height: i32, dpi: u32) -> ScreenLayout {
    if document.screen.eq_ignore_ascii_case("LumexIde") {
        return calculate_ide_layout(document, width, height, dpi);
    }
    let scale = dpi.max(96) as f32 / 96.0;
    let page_padding = (width as f32 * 0.025)
        .clamp(12.0 * scale, 32.0 * scale)
        .round() as i32;
    let padding = (width as f32 * 0.05)
        .clamp(24.0 * scale, 72.0 * scale)
        .round() as i32;
    let card_width = (width - page_padding * 2)
        .min((1120.0 * scale).round() as i32)
        .max(0);
    let card_left = (width - card_width) / 2;
    let content_width = (card_width - padding * 2).max(1);
    let metrics = LayoutMetrics {
        title_size: (width as f32 * 0.06)
            .clamp(document.theme.font_size_dp * 2.0 * scale, 64.0 * scale)
            .round() as i32,
        body_size: (width as f32 * 0.015)
            .clamp(document.theme.font_size_dp * 1.15 * scale, 24.0 * scale)
            .round() as i32,
        button_size: (width as f32 * 0.011)
            .clamp(document.theme.font_size_dp * scale, 18.0 * scale)
            .round() as i32,
        spacing: (width as f32 * 0.0125)
            .clamp(document.theme.spacing_dp * scale, 24.0 * scale)
            .round() as i32,
        text_color: color_ref(&document.theme.text),
        muted_color: color_ref(&document.theme.muted_text),
        scale,
    };
    let mut has_title = false;
    let root = widget_spec(&document.root, &mut has_title);
    let content_height = widget_height(&root, content_width, &metrics);
    let card_height = content_height + padding * 2;
    let card_top = if card_height <= height {
        (height - card_height) / 2
    } else {
        page_padding
    };
    let card = Rect {
        left: card_left,
        top: card_top,
        right: card_left + card_width,
        bottom: card_top + card_height,
    };
    let content_bounds = Rect {
        left: card_left + padding,
        top: card_top + padding,
        right: card_left + padding + content_width,
        bottom: card_top + padding + content_height,
    };
    let mut items = Vec::new();
    let mut buttons = Vec::new();
    let mut controls = Vec::new();
    place_widget(
        &root,
        content_bounds,
        &metrics,
        &mut items,
        &mut buttons,
        &mut controls,
    );

    ScreenLayout {
        card,
        items,
        buttons,
        controls,
        splitters: Vec::new(),
        radius: (document.theme.radius_dp * scale)
            .round()
            .max((4.0 * scale).round()) as i32,
        scale,
        scroll_limit: (card_top + card_height - height + page_padding).max(0),
        is_ide: false,
    }
}

fn find_widget_spec<'a>(spec: &'a WidgetSpec, widget_id: &str) -> Option<&'a WidgetSpec> {
    if spec.widget_id.as_deref() == Some(widget_id) {
        return Some(spec);
    }
    spec.children
        .iter()
        .find_map(|child| find_widget_spec(child, widget_id))
}

fn place_ide_widget(
    root: &WidgetSpec,
    widget_id: &str,
    bounds: Rect,
    metrics: &LayoutMetrics,
    items: &mut Vec<DrawItem>,
    buttons: &mut Vec<ButtonHitTarget>,
    controls: &mut Vec<ControlHitTarget>,
) {
    if let Some(spec) = find_widget_spec(root, widget_id) {
        place_widget(spec, bounds, metrics, items, buttons, controls);
    }
}

fn add_ide_surface(items: &mut Vec<DrawItem>, rect: Rect) {
    items.push(DrawItem {
        kind: WidgetKind::Surface,
        name: "IdePaneSurface".to_string(),
        text: String::new(),
        properties: BTreeMap::new(),
        rect,
        font_size: 0,
        color: 0,
        bold: false,
    });
}

fn calculate_ide_layout(document: &UiDocument, width: i32, height: i32, dpi: u32) -> ScreenLayout {
    let scale = dpi.max(96) as f32 / 96.0;
    let metrics = LayoutMetrics {
        title_size: (20.0 * scale).round() as i32,
        body_size: (13.0 * scale).round() as i32,
        button_size: (12.0 * scale).round() as i32,
        spacing: (5.0 * scale).round().max(1.0) as i32,
        text_color: color_ref(&document.theme.text),
        muted_color: color_ref(&document.theme.muted_text),
        scale,
    };
    let mut has_title = false;
    let root = widget_spec(&document.root, &mut has_title);
    let pane_state = ide_pane_state()
        .lock()
        .expect("Windows IDE pane state lock is not poisoned")
        .clone();
    let width = width.max(0);
    let height = height.max(0);
    let activity_width = (44.0 * scale).round() as i32;
    let splitter_width = (5.0 * scale).round().max(3.0) as i32;
    let top_height = (40.0 * scale).round() as i32;
    let menu_height = (27.0 * scale).round() as i32;
    let target_height = (32.0 * scale).round() as i32;
    let status_height = (24.0 * scale).round() as i32;
    let bottom_max = (height as f32 * 0.45).max(100.0 * scale);
    let bottom_height = if pane_state.bottom_collapsed {
        0
    } else {
        ((pane_state.bottom_height * scale).clamp((90.0 * scale).round(), bottom_max)).round()
            as i32
    };
    let content_top = (top_height + menu_height + target_height).min(height);
    let workspace_bottom = (height - status_height - bottom_height).max(content_top);
    let max_side_width = (width as f32 * 0.38).max(200.0 * scale);
    let left_width = if pane_state.left_collapsed {
        0
    } else {
        ((pane_state.left_width * scale).clamp((160.0 * scale).round(), max_side_width)).round()
            as i32
    };
    let right_width = if pane_state.right_collapsed {
        0
    } else {
        ((pane_state.right_width * scale).clamp((200.0 * scale).round(), max_side_width)).round()
            as i32
    };
    let editor_left = (activity_width + left_width + splitter_width * 2).min(width);
    let editor_right = (width - right_width - splitter_width).max(editor_left);
    let left_splitter_x = (activity_width + left_width).min(width);
    let right_splitter_x = editor_right;
    let bottom_splitter_y = workspace_bottom;
    let activity = Rect {
        left: 0,
        top: content_top,
        right: activity_width.min(width),
        bottom: workspace_bottom,
    };
    let left = Rect {
        left: activity.right,
        top: content_top,
        right: (activity.right + left_width).min(width),
        bottom: workspace_bottom,
    };
    let editor = Rect {
        left: editor_left,
        top: content_top,
        right: editor_right,
        bottom: workspace_bottom,
    };
    let assistant = Rect {
        left: (right_splitter_x + splitter_width).min(width),
        top: content_top,
        right: width,
        bottom: workspace_bottom,
    };
    let terminal = Rect {
        left: 0,
        top: bottom_splitter_y + splitter_width,
        right: width,
        bottom: (height - status_height).max(bottom_splitter_y + splitter_width),
    };
    let mut items = Vec::new();
    let mut buttons = Vec::new();
    let mut controls = Vec::new();
    add_ide_surface(&mut items, left);
    add_ide_surface(&mut items, editor);
    add_ide_surface(&mut items, assistant);
    add_ide_surface(&mut items, terminal);

    let full_width = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    place_ide_widget(
        &root,
        "top-nav",
        Rect {
            bottom: top_height.min(height),
            ..full_width
        },
        &metrics,
        &mut items,
        &mut buttons,
        &mut controls,
    );
    place_ide_widget(
        &root,
        "ide-menu-bar",
        Rect {
            top: top_height.min(height),
            bottom: (top_height + menu_height).min(height),
            ..full_width
        },
        &metrics,
        &mut items,
        &mut buttons,
        &mut controls,
    );
    place_ide_widget(
        &root,
        "target-selector",
        Rect {
            top: (top_height + menu_height).min(height),
            bottom: content_top,
            ..full_width
        },
        &metrics,
        &mut items,
        &mut buttons,
        &mut controls,
    );
    place_ide_widget(
        &root,
        "activity-bar",
        activity,
        &metrics,
        &mut items,
        &mut buttons,
        &mut controls,
    );
    if !pane_state.left_collapsed {
        place_ide_widget(
            &root,
            "left-dock-pane",
            left,
            &metrics,
            &mut items,
            &mut buttons,
            &mut controls,
        );
    }
    place_ide_widget(
        &root,
        "editor-pane",
        editor,
        &metrics,
        &mut items,
        &mut buttons,
        &mut controls,
    );
    if !pane_state.right_collapsed {
        place_ide_widget(
            &root,
            "assistant-pane",
            assistant,
            &metrics,
            &mut items,
            &mut buttons,
            &mut controls,
        );
    }
    if !pane_state.bottom_collapsed {
        place_ide_widget(
            &root,
            "terminal-panel",
            terminal,
            &metrics,
            &mut items,
            &mut buttons,
            &mut controls,
        );
    }
    place_ide_widget(
        &root,
        "ide-status-bar",
        Rect {
            top: (height - status_height).max(0),
            bottom: height,
            ..full_width
        },
        &metrics,
        &mut items,
        &mut buttons,
        &mut controls,
    );
    let splitters = vec![
        SplitterHitTarget {
            rect: Rect {
                left: left_splitter_x,
                top: content_top,
                right: (left_splitter_x + splitter_width).min(width),
                bottom: workspace_bottom,
            },
            kind: SplitterKind::Left,
        },
        SplitterHitTarget {
            rect: Rect {
                left: right_splitter_x,
                top: content_top,
                right: (right_splitter_x + splitter_width).min(width),
                bottom: workspace_bottom,
            },
            kind: SplitterKind::Right,
        },
        SplitterHitTarget {
            rect: Rect {
                left: 0,
                top: bottom_splitter_y,
                right: width,
                bottom: (bottom_splitter_y + splitter_width).min(height),
            },
            kind: SplitterKind::Bottom,
        },
    ];
    let card = full_width;
    ScreenLayout {
        card,
        items,
        buttons,
        controls,
        splitters,
        radius: 0,
        scale,
        scroll_limit: 0,
        is_ide: true,
    }
}

fn scroll_offset_after_wheel(current: i32, wheel_delta: i32, layout: &ScreenLayout) -> i32 {
    let step = (40.0 * layout.scale).round() as i32;
    clamp_scroll_offset(
        current.saturating_sub(wheel_delta.saturating_mul(step) / 120),
        layout,
    )
}

fn clamp_scroll_offset(current: i32, layout: &ScreenLayout) -> i32 {
    current.clamp(0, layout.scroll_limit)
}

fn scroll_offset_after_command(
    current: i32,
    command: u16,
    track_position: i32,
    viewport_height: i32,
    layout: &ScreenLayout,
) -> i32 {
    let line_step = (40.0 * layout.scale).round() as i32;
    let page_step = (viewport_height - line_step).max(line_step);
    let next = match command {
        SB_LINEUP => current.saturating_sub(line_step),
        SB_LINEDOWN => current.saturating_add(line_step),
        SB_PAGEUP => current.saturating_sub(page_step),
        SB_PAGEDOWN => current.saturating_add(page_step),
        SB_THUMBPOSITION | SB_THUMBTRACK => track_position,
        SB_TOP => 0,
        SB_BOTTOM => layout.scroll_limit,
        _ => current,
    };
    clamp_scroll_offset(next, layout)
}

unsafe fn update_scrollbar(window: Handle, layout: &ScreenLayout, viewport_height: i32, pos: i32) {
    let page = viewport_height.max(0) as u32;
    let mut info = ScrollInfo {
        size: std::mem::size_of::<ScrollInfo>() as u32,
        mask: SIF_RANGE | SIF_PAGE | SIF_POS,
        min: 0,
        max: layout
            .scroll_limit
            .saturating_add(viewport_height.saturating_sub(1))
            .max(0),
        page,
        pos: clamp_scroll_offset(pos, layout),
        track_pos: 0,
    };
    SetScrollInfo(window, SB_VERT, &mut info, 1);
}

unsafe fn draw_round_rect(hdc: Handle, rect: Rect, fill: u32, border: u32, radius: i32) {
    let brush = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, border);
    let old_brush = SelectObject(hdc, brush);
    let old_pen = SelectObject(hdc, pen);
    RoundRect(
        hdc,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        radius * 2,
        radius * 2,
    );
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    DeleteObject(pen);
    DeleteObject(brush);
}

unsafe fn draw_item(hdc: Handle, item: &DrawItem, is_button: bool) {
    let font_name = wide("Segoe UI");
    let font = CreateFontW(
        -item.font_size,
        0,
        0,
        0,
        if item.bold { FW_BOLD } else { FW_NORMAL },
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        DEFAULT_PITCH | FF_DONTCARE,
        font_name.as_ptr(),
    );
    let old_font = SelectObject(hdc, font);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, item.color);
    let text = wide(&item.text);
    let format = DT_NOPREFIX
        | if is_button {
            DT_CENTER | DT_VCENTER | DT_SINGLELINE
        } else {
            DT_WORDBREAK
        };
    DrawTextW(hdc, text.as_ptr(), -1, &mut item.rect.clone(), format);
    SelectObject(hdc, old_font);
    DeleteObject(font);
}

unsafe fn draw_custom_item(hdc: Handle, item: &DrawItem, document: &UiDocument, scale: f32) {
    let palette = fluent_palette(is_dark_theme(&document.theme.background));
    let accent = palette.accent;
    let surface = palette.surface;
    let border = palette.control_border;
    let role = native_widget_role(&item.name);
    let mut label_item = item.clone();
    match role {
        NativeWidgetRole::Button => {
            draw_fluent_button(hdc, item, palette, scale);
        }
        NativeWidgetRole::TextField => {
            let field_border = if property_enabled_map(&item.properties, &["focused"]) {
                accent
            } else {
                border
            };
            draw_round_rect(
                hdc,
                item.rect,
                surface,
                field_border,
                (5.0 * scale).round() as i32,
            );
            if label_item.text.is_empty() {
                label_item.text =
                    property_text_from_map(&item.properties, &["hintText", "placeholder"])
                        .unwrap_or_default();
                label_item.color = color_ref(&document.theme.muted_text);
            }
            label_item.rect.left += (10.0 * scale).round() as i32;
            label_item.rect.right -= (8.0 * scale).round() as i32;
            draw_item(hdc, &label_item, false);
        }
        NativeWidgetRole::Checkbox | NativeWidgetRole::Radio => {
            let side = (18.0 * scale).round().max(12.0) as i32;
            let control = Rect {
                left: item.rect.left,
                top: item.rect.top + (item.rect.bottom - item.rect.top - side) / 2,
                right: item.rect.left + side,
                bottom: item.rect.top + (item.rect.bottom - item.rect.top + side) / 2,
            };
            let selected = if role == NativeWidgetRole::Radio {
                item.properties
                    .get("selected")
                    .map(|value| matches!(value.trim(), "true" | "\"true\""))
                    .unwrap_or_else(|| {
                        let value = property_text_from_map(&item.properties, &["value"]);
                        let group = property_text_from_map(&item.properties, &["groupValue"]);
                        value.is_some() && value == group
                    })
            } else {
                property_enabled_map(&item.properties, &["value", "checked", "selected"])
            };
            if role == NativeWidgetRole::Radio {
                let brush = CreateSolidBrush(surface);
                let pen = CreatePen(PS_SOLID, 1, border);
                let old_brush = SelectObject(hdc, brush);
                let old_pen = SelectObject(hdc, pen);
                Ellipse(
                    hdc,
                    control.left,
                    control.top,
                    control.right,
                    control.bottom,
                );
                SelectObject(hdc, old_pen);
                SelectObject(hdc, old_brush);
                DeleteObject(pen);
                DeleteObject(brush);
            } else {
                let fill = if selected { accent } else { surface };
                let outline = if selected { accent } else { border };
                draw_round_rect(hdc, control, fill, outline, (3.0 * scale).round() as i32);
            }
            if selected {
                if role == NativeWidgetRole::Radio {
                    let inset = (side / 3).max(3);
                    let dot = Rect {
                        left: control.left + inset,
                        top: control.top + inset,
                        right: control.right - inset,
                        bottom: control.bottom - inset,
                    };
                    let brush = CreateSolidBrush(accent);
                    let pen = CreatePen(PS_SOLID, 1, accent);
                    let old_brush = SelectObject(hdc, brush);
                    let old_pen = SelectObject(hdc, pen);
                    Ellipse(hdc, dot.left, dot.top, dot.right, dot.bottom);
                    SelectObject(hdc, old_pen);
                    SelectObject(hdc, old_brush);
                    DeleteObject(pen);
                    DeleteObject(brush);
                } else {
                    let pen_width = (2.0 * scale).round().max(1.0) as i32;
                    let pen = CreatePen(PS_SOLID, pen_width, palette.accent_foreground);
                    let old_pen = SelectObject(hdc, pen);
                    MoveToEx(
                        hdc,
                        control.left + (4.0 * scale).round() as i32,
                        control.top + side / 2,
                        null_mut(),
                    );
                    LineTo(
                        hdc,
                        control.left + (side / 2) - (1.0 * scale).round() as i32,
                        control.bottom - (4.0 * scale).round() as i32,
                    );
                    LineTo(
                        hdc,
                        control.right - (3.0 * scale).round() as i32,
                        control.top + (4.0 * scale).round() as i32,
                    );
                    SelectObject(hdc, old_pen);
                    DeleteObject(pen);
                }
            }
            label_item.rect.left = control.right + (8.0 * scale).round() as i32;
            draw_item(hdc, &label_item, false);
        }
        NativeWidgetRole::Switch => {
            let height = (20.0 * scale).round().max(14.0) as i32;
            let width = (38.0 * scale).round().max(28.0) as i32;
            let top = item.rect.top + (item.rect.bottom - item.rect.top - height) / 2;
            let track = Rect {
                left: item.rect.left,
                top,
                right: item.rect.left + width,
                bottom: top + height,
            };
            let enabled = property_enabled_map(&item.properties, &["value", "checked"]);
            let track_color = if enabled { accent } else { surface };
            let track_border = if enabled {
                accent
            } else {
                palette.control_border
            };
            draw_round_rect(hdc, track, track_color, track_border, height / 2);
            let knob = (height - (4.0 * scale).round() as i32).max(8);
            let knob_left = if enabled {
                track.right - knob - (2.0 * scale).round() as i32
            } else {
                track.left + (2.0 * scale).round() as i32
            };
            let knob_rect = Rect {
                left: knob_left,
                top: top + (height - knob) / 2,
                right: knob_left + knob,
                bottom: top + (height + knob) / 2,
            };
            draw_round_rect(hdc, knob_rect, palette.thumb, palette.thumb, knob / 2);
            label_item.rect.left = track.right + (8.0 * scale).round() as i32;
            draw_item(hdc, &label_item, false);
        }
        NativeWidgetRole::Slider | NativeWidgetRole::Progress => {
            let track_height = (4.0 * scale).round().max(2.0) as i32;
            let middle = item.rect.top + (item.rect.bottom - item.rect.top) / 2;
            let track = Rect {
                left: item.rect.left,
                top: middle - track_height / 2,
                right: item.rect.right,
                bottom: middle + track_height / 2,
            };
            let is_progress = role == NativeWidgetRole::Progress;
            let min = property_number_from_map(&item.properties, &["min"], 0.0);
            let max = property_number_from_map(
                &item.properties,
                &["max"],
                if is_progress { 1.0 } else { 100.0 },
            );
            let range = if item.name.eq_ignore_ascii_case("RangeSlider") {
                property_range_from_map(&item.properties, "values")
            } else {
                None
            };
            let value = property_number_from_map(
                &item.properties,
                if is_progress {
                    &["value", "progress"]
                } else {
                    &["value"]
                },
                min,
            );
            let ratio_for = |value: f32| {
                if max > min {
                    ((value - min) / (max - min)).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            };
            let start_ratio = range.map_or(0.0, |(start, _)| ratio_for(start));
            let end_ratio = range.map_or_else(|| ratio_for(value), |(_, end)| ratio_for(end));
            let fill = Rect {
                left: track.left + ((track.right - track.left) as f32 * start_ratio).round() as i32,
                right: track.left + ((track.right - track.left) as f32 * end_ratio).round() as i32,
                ..track
            };
            let track_brush = CreateSolidBrush(border);
            FillRect(hdc, &track, track_brush);
            DeleteObject(track_brush);
            let fill_brush = CreateSolidBrush(accent);
            FillRect(hdc, &fill, fill_brush);
            DeleteObject(fill_brush);
            if !is_progress {
                let knob_size = (14.0 * scale).round().max(10.0) as i32;
                let knob_ratios = range
                    .map(|(start, end)| [ratio_for(start), ratio_for(end)])
                    .unwrap_or([end_ratio, end_ratio]);
                for ratio in knob_ratios
                    .into_iter()
                    .take(if range.is_some() { 2 } else { 1 })
                {
                    let knob_left = track.left
                        + ((track.right - track.left) as f32 * ratio).round() as i32
                        - knob_size / 2;
                    let knob = Rect {
                        left: knob_left,
                        top: middle - knob_size / 2,
                        right: knob_left + knob_size,
                        bottom: middle + knob_size / 2,
                    };
                    draw_round_rect(hdc, knob, accent, accent, knob_size / 2);
                }
            }
        }
        NativeWidgetRole::Image => {
            draw_round_rect(
                hdc,
                item.rect,
                surface,
                border,
                (4.0 * scale).round() as i32,
            );
            draw_item(hdc, item, false);
        }
        NativeWidgetRole::Icon => draw_item(hdc, item, false),
        NativeWidgetRole::AppBar => {
            draw_item(hdc, item, false);
            let line = Rect {
                left: item.rect.left,
                top: item.rect.bottom - (scale.round() as i32).max(1),
                right: item.rect.right,
                bottom: item.rect.bottom,
            };
            let brush = CreateSolidBrush(border);
            FillRect(hdc, &line, brush);
            DeleteObject(brush);
        }
        NativeWidgetRole::Wrapper => {}
        NativeWidgetRole::Generic => {
            draw_round_rect(
                hdc,
                item.rect,
                surface,
                border,
                ((document.theme.radius_dp * scale).round() as i32).max(4),
            );
            draw_item(hdc, item, false);
        }
    }
}

unsafe fn paint_window(window: Handle) {
    let mut paint: PaintStruct = zeroed();
    let hdc = BeginPaint(window, &mut paint);
    if hdc.is_null() {
        return;
    }
    let mut client: Rect = zeroed();
    GetClientRect(window, &mut client);
    let width = client.right - client.left;
    let height = client.bottom - client.top;
    let document = current_document();
    let mut layout = calculate_layout(&document, width, height, GetDpiForWindow(window));
    let scroll_offset = clamp_scroll_offset(SCROLL_OFFSET.load(Ordering::Relaxed), &layout);
    SCROLL_OFFSET.store(scroll_offset, Ordering::Relaxed);

    let mut drawing_hdc = hdc;
    let mut memory_dc = null_mut();
    let mut bitmap = null_mut();
    let mut old_bitmap = null_mut();
    if width > 0 && height > 0 {
        memory_dc = CreateCompatibleDC(hdc);
        if !memory_dc.is_null() {
            bitmap = CreateCompatibleBitmap(hdc, width, height);
            if !bitmap.is_null() {
                old_bitmap = SelectObject(memory_dc, bitmap);
                if !old_bitmap.is_null() {
                    drawing_hdc = memory_dc;
                }
            }
        }
    }

    let background = CreateSolidBrush(color_ref(&document.theme.background));
    FillRect(drawing_hdc, &client, background);
    DeleteObject(background);

    apply_control_values(&mut layout.items);
    if !layout.is_ide {
        let mut visible_card = layout.card;
        visible_card.top -= scroll_offset;
        visible_card.bottom -= scroll_offset;
        let shadow_steps = (8.0 * layout.scale).round().max(1.0) as i32;
        for offset in 1..=shadow_steps {
            let shadow_offset = (offset as f32 * layout.scale).round() as i32;
            let shadow = Rect {
                left: visible_card.left,
                top: visible_card.top + shadow_offset,
                right: visible_card.right,
                bottom: visible_card.bottom + shadow_offset,
            };
            let shade = 0x00f0_f0f0u32.saturating_sub((offset as u32) * 0x0003_0303);
            draw_round_rect(drawing_hdc, shadow, shade, shade, layout.radius);
        }
        draw_round_rect(
            drawing_hdc,
            visible_card,
            color_ref(&document.theme.surface),
            color_ref(&document.theme.border),
            layout.radius,
        );
    }

    for item in &layout.items {
        let mut visible_item = item.clone();
        visible_item.rect.top -= scroll_offset;
        visible_item.rect.bottom -= scroll_offset;
        match visible_item.kind {
            WidgetKind::Card | WidgetKind::Surface
                if layout.is_ide && visible_item.name == "IdePaneSurface" =>
            {
                let brush = CreateSolidBrush(color_ref(&document.theme.surface));
                FillRect(drawing_hdc, &visible_item.rect, brush);
                DeleteObject(brush);
            }
            WidgetKind::Card | WidgetKind::Surface => draw_round_rect(
                drawing_hdc,
                visible_item.rect,
                color_ref(&document.theme.surface),
                color_ref(&document.theme.border),
                ((document.theme.radius_dp * layout.scale).round() as i32)
                    .max((4.0 * layout.scale).round() as i32),
            ),
            WidgetKind::Custom => {
                draw_custom_item(drawing_hdc, &visible_item, &document, layout.scale)
            }
            WidgetKind::Divider => {
                let brush = CreateSolidBrush(color_ref(&document.theme.border));
                FillRect(drawing_hdc, &visible_item.rect, brush);
                DeleteObject(brush);
            }
            WidgetKind::Button => {
                draw_fluent_button(
                    drawing_hdc,
                    &visible_item,
                    fluent_palette(is_dark_theme(&document.theme.background)),
                    layout.scale,
                );
            }
            WidgetKind::Text => draw_item(drawing_hdc, &visible_item, false),
            _ => {}
        }
    }
    for splitter in &layout.splitters {
        let brush = CreateSolidBrush(color_ref(&document.theme.border));
        FillRect(drawing_hdc, &splitter.rect, brush);
        DeleteObject(brush);
    }
    if drawing_hdc != hdc {
        BitBlt(hdc, 0, 0, width, height, drawing_hdc, 0, 0, SRCCOPY);
        SelectObject(memory_dc, old_bitmap);
        DeleteObject(bitmap);
        DeleteDC(memory_dc);
    } else if !bitmap.is_null() {
        DeleteObject(bitmap);
        if !memory_dc.is_null() {
            DeleteDC(memory_dc);
        }
    } else if !memory_dc.is_null() {
        DeleteDC(memory_dc);
    }
    EndPaint(window, &paint);
}

unsafe extern "system" fn window_proc(
    window: Handle,
    message: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    match message {
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            if UI_DOCUMENT.get().is_some() {
                let document = current_document();
                let mut client: Rect = zeroed();
                GetClientRect(window, &mut client);
                let layout = calculate_layout(
                    &document,
                    client.right - client.left,
                    client.bottom - client.top,
                    GetDpiForWindow(window),
                );
                let current = SCROLL_OFFSET.load(Ordering::Relaxed);
                let next = clamp_scroll_offset(current, &layout);
                SCROLL_OFFSET.store(next, Ordering::Relaxed);
                update_scrollbar(window, &layout, client.bottom - client.top, next);
            }
            InvalidateRect(window, null(), 0);
            0
        }
        WM_PAINT => {
            paint_window(window);
            0
        }
        WM_TIMER => {
            if let Some(revision) = LIVE_REVISION.get() {
                let current = revision.load(Ordering::Acquire);
                let previous = LAST_RENDERED_REVISION.load(Ordering::Relaxed);
                if current != previous {
                    LAST_RENDERED_REVISION.store(current, Ordering::Relaxed);
                    InvalidateRect(window, null(), 0);
                }
            }
            0
        }
        WM_VSCROLL => {
            if UI_DOCUMENT.get().is_some() {
                let document = current_document();
                let mut client: Rect = zeroed();
                GetClientRect(window, &mut client);
                let viewport_height = client.bottom - client.top;
                let layout = calculate_layout(
                    &document,
                    client.right - client.left,
                    viewport_height,
                    GetDpiForWindow(window),
                );
                let command = (w_param & 0xFFFF) as u16;
                let track_position = if command == SB_THUMBTRACK || command == SB_THUMBPOSITION {
                    let mut info = ScrollInfo {
                        size: std::mem::size_of::<ScrollInfo>() as u32,
                        mask: SIF_TRACKPOS,
                        min: 0,
                        max: 0,
                        page: 0,
                        pos: 0,
                        track_pos: 0,
                    };
                    GetScrollInfo(window, SB_VERT, &mut info);
                    info.track_pos
                } else {
                    0
                };
                let current = SCROLL_OFFSET.load(Ordering::Relaxed);
                let next = scroll_offset_after_command(
                    current,
                    command,
                    track_position,
                    viewport_height,
                    &layout,
                );
                if next != current {
                    SCROLL_OFFSET.store(next, Ordering::Relaxed);
                    update_scrollbar(window, &layout, viewport_height, next);
                    InvalidateRect(window, null(), 0);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            let document = current_document();
            let mut client: Rect = zeroed();
            GetClientRect(window, &mut client);
            let layout = calculate_layout(
                &document,
                client.right - client.left,
                client.bottom - client.top,
                GetDpiForWindow(window),
            );
            let packed = l_param as u32;
            let x = (packed as u16 as i16) as i32;
            let y = ((packed >> 16) as u16 as i16) as i32 + SCROLL_OFFSET.load(Ordering::Relaxed);
            if layout.is_ide {
                if let Some(splitter) = layout.splitters.iter().find(|splitter| {
                    x >= splitter.rect.left
                        && x < splitter.rect.right
                        && y >= splitter.rect.top
                        && y < splitter.rect.bottom
                }) {
                    let mut state = ide_pane_state()
                        .lock()
                        .expect("Windows IDE pane state lock is not poisoned");
                    let start_value = match splitter.kind {
                        SplitterKind::Left => state.left_width,
                        SplitterKind::Right => state.right_width,
                        SplitterKind::Bottom => state.bottom_height,
                    };
                    state.dragging = Some(SplitterDrag {
                        kind: splitter.kind,
                        start_x: x,
                        start_y: y,
                        start_value,
                    });
                    SetCapture(window);
                    return 0;
                }
            }
            *PRESSED_BUTTON
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI pressed button state lock is not poisoned") =
                hovered_button_at(&layout, x, y);
            update_hovered_button(&layout, x, y);
            SetFocus(window);
            if let Some(target) = target_at(&layout, x, y) {
                if target.role == NativeWidgetRole::TextField {
                    activate_control(target, &layout);
                } else {
                    *FOCUSED_TEXT_CONTROL
                        .get_or_init(|| Mutex::new(None))
                        .lock()
                        .expect("Windows UI text focus lock is not poisoned") = None;
                    if target.role == NativeWidgetRole::Slider {
                        let thumb = match current_control_value(target) {
                            ControlValue::Range(start, end) => {
                                let min =
                                    property_number_from_map(&target.properties, &["min"], 0.0);
                                let max =
                                    property_number_from_map(&target.properties, &["max"], 100.0);
                                let width = (target.rect.right - target.rect.left).max(1) as f32;
                                let start_x = target.rect.left as f32
                                    + (start - min) / (max - min).max(f32::EPSILON) * width;
                                let end_x = target.rect.left as f32
                                    + (end - min) / (max - min).max(f32::EPSILON) * width;
                                usize::from((x as f32 - end_x).abs() < (x as f32 - start_x).abs())
                            }
                            _ => 0,
                        };
                        *DRAGGING_SLIDER
                            .get_or_init(|| Mutex::new(None))
                            .lock()
                            .expect("Windows UI slider state lock is not poisoned") =
                            Some((target.state_key.clone(), thumb));
                        SetCapture(window);
                        update_slider_value(target, x, thumb);
                    }
                }
            } else {
                *FOCUSED_TEXT_CONTROL
                    .get_or_init(|| Mutex::new(None))
                    .lock()
                    .expect("Windows UI text focus lock is not poisoned") = None;
            }
            InvalidateRect(window, null(), 0);
            0
        }
        WM_MOUSEMOVE if w_param & MK_LBUTTON != 0 => {
            let ide_drag = ide_pane_state()
                .lock()
                .expect("Windows IDE pane state lock is not poisoned")
                .dragging;
            if let Some(drag) = ide_drag {
                let mut client: Rect = zeroed();
                GetClientRect(window, &mut client);
                let scale = GetDpiForWindow(window).max(96) as f32 / 96.0;
                let packed = l_param as u32;
                let x = (packed as u16 as i16) as i32;
                let y = ((packed >> 16) as u16 as i16) as i32;
                let mut state = ide_pane_state()
                    .lock()
                    .expect("Windows IDE pane state lock is not poisoned");
                match drag.kind {
                    SplitterKind::Left => {
                        let maximum = ((client.right - client.left) as f32 * 0.38 / scale)
                            .clamp(160.0, 480.0);
                        state.left_width = (drag.start_value + (x - drag.start_x) as f32 / scale)
                            .clamp(160.0, maximum);
                    }
                    SplitterKind::Right => {
                        let maximum = ((client.right - client.left) as f32 * 0.38 / scale)
                            .clamp(200.0, 480.0);
                        state.right_width = (drag.start_value - (x - drag.start_x) as f32 / scale)
                            .clamp(200.0, maximum);
                    }
                    SplitterKind::Bottom => {
                        let maximum =
                            ((client.bottom - client.top) as f32 * 0.45 / scale).max(90.0);
                        state.bottom_height = (drag.start_value
                            - (y - drag.start_y) as f32 / scale)
                            .clamp(90.0, maximum);
                    }
                }
                InvalidateRect(window, null(), 0);
                return 0;
            }
            let dragging = DRAGGING_SLIDER
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI slider state lock is not poisoned")
                .clone();
            let document = current_document();
            let mut client: Rect = zeroed();
            GetClientRect(window, &mut client);
            let layout = calculate_layout(
                &document,
                client.right - client.left,
                client.bottom - client.top,
                GetDpiForWindow(window),
            );
            let packed = l_param as u32;
            let x = (packed as u16 as i16) as i32;
            let y = ((packed >> 16) as u16 as i16) as i32 + SCROLL_OFFSET.load(Ordering::Relaxed);
            if update_hovered_button(&layout, x, y) {
                InvalidateRect(window, null(), 0);
            }
            if let Some((state_key, thumb)) = dragging {
                if let Some(target) = layout
                    .controls
                    .iter()
                    .find(|target| target.state_key == state_key)
                {
                    update_slider_value(target, x, thumb);
                    InvalidateRect(window, null(), 0);
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            let mut tracking = TrackMouseEventInfo {
                size: std::mem::size_of::<TrackMouseEventInfo>() as u32,
                flags: TME_LEAVE,
                window,
                hover_time: 0,
            };
            TrackMouseEvent(&mut tracking);
            let document = current_document();
            let mut client: Rect = zeroed();
            GetClientRect(window, &mut client);
            let layout = calculate_layout(
                &document,
                client.right - client.left,
                client.bottom - client.top,
                GetDpiForWindow(window),
            );
            let packed = l_param as u32;
            let x = (packed as u16 as i16) as i32;
            let y = ((packed >> 16) as u16 as i16) as i32 + SCROLL_OFFSET.load(Ordering::Relaxed);
            if update_hovered_button(&layout, x, y) {
                InvalidateRect(window, null(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            let pressed = PRESSED_BUTTON
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI pressed button state lock is not poisoned")
                .take()
                .is_some();
            let mut hovered = HOVERED_BUTTON
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI hovered button state lock is not poisoned");
            let had_hover = hovered.take().is_some();
            if pressed || had_hover {
                InvalidateRect(window, null(), 0);
            }
            0
        }
        WM_CHAR => {
            let focused = FOCUSED_TEXT_CONTROL
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI text focus lock is not poisoned")
                .clone();
            if let Some(state_key) = focused {
                let document = current_document();
                let mut client: Rect = zeroed();
                GetClientRect(window, &mut client);
                let layout = calculate_layout(
                    &document,
                    client.right - client.left,
                    client.bottom - client.top,
                    GetDpiForWindow(window),
                );
                if let Some(target) = layout.controls.iter().find(|target| {
                    target.state_key == state_key && target.role == NativeWidgetRole::TextField
                }) {
                    if let Some(character) = char::from_u32(w_param as u32) {
                        edit_text_control(target, character);
                        InvalidateRect(window, null(), 0);
                    }
                }
            }
            0
        }
        WM_MOUSEWHEEL => {
            let document = current_document();
            let mut client: Rect = zeroed();
            GetClientRect(window, &mut client);
            let layout = calculate_layout(
                &document,
                client.right - client.left,
                client.bottom - client.top,
                GetDpiForWindow(window),
            );
            let delta = ((w_param >> 16) as u16 as i16) as i32;
            let current = SCROLL_OFFSET.load(Ordering::Relaxed);
            let next = scroll_offset_after_wheel(current, delta, &layout);
            if next != current {
                SCROLL_OFFSET.store(next, Ordering::Relaxed);
                update_scrollbar(window, &layout, client.bottom - client.top, next);
                InvalidateRect(window, null(), 0);
            }
            0
        }
        WM_DPICHANGED if l_param != 0 => {
            let suggested = *(l_param as *const Rect);
            SetWindowPos(
                window,
                null_mut(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(window, null(), 0);
            0
        }
        WM_LBUTTONUP => {
            let pressed = PRESSED_BUTTON
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI pressed button state lock is not poisoned")
                .take()
                .is_some();
            if pressed {
                InvalidateRect(window, null(), 0);
            }
            let document = current_document();
            let mut client: Rect = zeroed();
            GetClientRect(window, &mut client);
            let layout = calculate_layout(
                &document,
                client.right - client.left,
                client.bottom - client.top,
                GetDpiForWindow(window),
            );
            let packed = l_param as u32;
            let x = (packed as u16 as i16) as i32;
            let y = ((packed >> 16) as u16 as i16) as i32 + SCROLL_OFFSET.load(Ordering::Relaxed);
            let ide_drag = ide_pane_state()
                .lock()
                .expect("Windows IDE pane state lock is not poisoned")
                .dragging
                .take();
            if ide_drag.is_some() {
                ReleaseCapture();
                InvalidateRect(window, null(), 0);
                return 0;
            }
            let dragging = DRAGGING_SLIDER
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI slider state lock is not poisoned")
                .take();
            if let Some((state_key, thumb)) = dragging {
                if let Some(target) = layout
                    .controls
                    .iter()
                    .find(|target| target.state_key == state_key)
                {
                    update_slider_value(target, x, thumb);
                }
                ReleaseCapture();
                InvalidateRect(window, null(), 0);
                return 0;
            }
            if let Some(target) = target_at(&layout, x, y) {
                activate_control(target, &layout);
                InvalidateRect(window, null(), 0);
                return 0;
            }
            if let Some(button) = layout.buttons.iter().rev().find(|button| {
                !property_disabled_map(&button.properties)
                    && x >= button.rect.left
                    && x < button.rect.right
                    && y >= button.rect.top
                    && y < button.rect.bottom
            }) {
                if layout.is_ide {
                    let mut state = ide_pane_state()
                        .lock()
                        .expect("Windows IDE pane state lock is not poisoned");
                    match button.widget_id.as_deref() {
                        Some("activity-explorer") => state.left_collapsed = !state.left_collapsed,
                        Some("activity-ai") => state.right_collapsed = !state.right_collapsed,
                        Some("menu-terminal") => state.bottom_collapsed = !state.bottom_collapsed,
                        _ => {}
                    }
                }
                if button.events.is_empty() {
                    let text = wide("Welcome to your Lumex app.");
                    let caption = wide("Lumex Tutorial");
                    MessageBoxW(window, text.as_ptr(), caption.as_ptr(), 0);
                } else {
                    for (name, handler) in &button.events {
                        let mut payload = std::collections::BTreeMap::new();
                        payload.insert("type".to_string(), "pointer".to_string());
                        payload.insert("x".to_string(), x.to_string());
                        payload.insert("y".to_string(), y.to_string());
                        payload.insert("label".to_string(), button.label.clone());
                        let event = UiEvent {
                            screen: document.screen.clone(),
                            widget: button.widget.clone(),
                            widget_id: button.widget_id.clone(),
                            name: name.clone(),
                            handler: handler.clone(),
                            payload,
                        };
                        let title = wide(&event_window_title(&event));
                        SetWindowTextW(window, title.as_ptr());
                        dispatch_event(event);
                    }
                }
                InvalidateRect(window, null(), 0);
            }
            0
        }
        WM_CAPTURECHANGED => {
            let pressed = PRESSED_BUTTON
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI pressed button state lock is not poisoned")
                .take()
                .is_some();
            if pressed {
                InvalidateRect(window, null(), 0);
            }
            ide_pane_state()
                .lock()
                .expect("Windows IDE pane state lock is not poisoned")
                .dragging = None;
            *DRAGGING_SLIDER
                .get_or_init(|| Mutex::new(None))
                .lock()
                .expect("Windows UI slider state lock is not poisoned") = None;
            0
        }
        WM_DESTROY => {
            KillTimer(window, 1);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(window, message, w_param, l_param),
    }
}

pub fn run(source: &str, dark_mode: bool) -> Result<(), String> {
    run_with_event_handler(source, dark_mode, write_debug_event)
}

pub fn run_with_event_handler<F>(source: &str, dark_mode: bool, handler: F) -> Result<(), String>
where
    F: Fn(UiEvent) + Send + Sync + 'static,
{
    let event_handler = EVENT_HANDLER.get_or_init(|| Mutex::new(None));
    *event_handler
        .lock()
        .map_err(|_| "Windows UI event handler lock was poisoned".to_string())? =
        Some(Arc::new(handler));
    let document = compile_ui(source, TargetPlatform::Windows, 820.0, 520.0, dark_mode)?;
    run_document(Arc::new(RwLock::new(document)), Arc::new(AtomicU64::new(0)))
}

pub fn run_shared_document(
    document: Arc<RwLock<UiDocument>>,
    revision: Arc<AtomicU64>,
) -> Result<(), String> {
    run_shared_document_with_event_handler(document, revision, write_debug_event)
}

pub fn run_shared_document_with_event_handler<F>(
    document: Arc<RwLock<UiDocument>>,
    revision: Arc<AtomicU64>,
    handler: F,
) -> Result<(), String>
where
    F: Fn(UiEvent) + Send + Sync + 'static,
{
    let event_handler = EVENT_HANDLER.get_or_init(|| Mutex::new(None));
    *event_handler
        .lock()
        .map_err(|_| "Windows UI event handler lock was poisoned".to_string())? =
        Some(Arc::new(handler));
    run_document(document, revision)
}

fn run_document(document: Arc<RwLock<UiDocument>>, revision: Arc<AtomicU64>) -> Result<(), String> {
    let mut initial_document = document
        .read()
        .map_err(|_| "Windows UI document lock was poisoned".to_string())?
        .clone();
    apply_windows_fluent_theme(&mut initial_document);
    UI_DOCUMENT
        .set(document)
        .map_err(|_| "Windows UI document is already initialized".to_string())?;
    LIVE_REVISION
        .set(revision)
        .map_err(|_| "Windows UI live revision is already initialized".to_string())?;
    LAST_RENDERED_REVISION.store(0, Ordering::Relaxed);
    unsafe {
        if SetProcessDpiAwarenessContext((-4isize) as Handle) == 0 {
            let message = wide("Lumex could not enable per-monitor DPI support.");
            let caption = wide("Lumex");
            MessageBoxW(null_mut(), message.as_ptr(), caption.as_ptr(), 0);
            return Err("could not enable per-monitor DPI support".to_string());
        }
        let scale = GetDpiForSystem().max(96) as f32 / 96.0;
        SCROLL_OFFSET.store(0, Ordering::Relaxed);
        let instance = GetModuleHandleW(null());
        let class_name = wide("LumexTutorialWindow");
        let background = CreateSolidBrush(color_ref(&initial_document.theme.background));
        let class = WindowClass {
            style: CS_HREDRAW | CS_VREDRAW,
            wnd_proc: Some(window_proc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: null_mut(),
            cursor: null_mut(),
            background,
            menu_name: null(),
            class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return Err("could not register the Lumex window class".to_string());
        }

        let title = wide(&format!("Lumex - {}", initial_document.screen));
        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VSCROLL,
            (100.0 * scale).round() as i32,
            (100.0 * scale).round() as i32,
            (820.0 * scale).round() as i32,
            (520.0 * scale).round() as i32,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            return Err("could not create the Lumex window".to_string());
        }

        if SetTimer(window, 1, 200, null_mut()) == 0 {
            return Err("could not start the Windows UI refresh timer".to_string());
        }
        if AnimateWindow(window, initial_document.animation.duration_ms, AW_BLEND) == 0 {
            ShowWindow(window, SW_SHOW);
        }
        ShowWindow(window, SW_MAXIMIZE);
        InvalidateRect(window, null(), 0);
        UpdateWindow(window);
        let mut message: Message = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        Ok(())
    }
}

fn dispatch_event(event: UiEvent) {
    if let Some(event_handler) = EVENT_HANDLER.get() {
        let handler = event_handler
            .lock()
            .expect("Windows UI event handler lock is not poisoned")
            .clone();
        if let Some(handler) = handler {
            handler(event);
        }
    }
}

fn event_window_title(event: &UiEvent) -> String {
    let label = event
        .payload
        .get("label")
        .map(String::as_str)
        .unwrap_or(event.widget.as_str());
    format!(
        "Lumex Tutorial - {} | {}: {}",
        event.screen, event.handler, label
    )
}

fn write_debug_event(event: UiEvent) {
    let message = format!(
        "Lumex UI event: screen={}, widget={}, widgetId={:?}, event={}, handler={}, payload={:?}",
        event.screen, event.widget, event.widget_id, event.name, event.handler, event.payload
    );
    let message = wide(&message);
    unsafe { OutputDebugStringW(message.as_ptr()) };
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: &str = r#"
    pub screen Responsive
        column
            text "Responsive heading"
            text "Body copy adapts to the available content width."
            row
                button "Get started"
                button "Cancel"
    "#;

    fn layout_for_dpi(width: f32, height: f32, dpi: u32) -> ScreenLayout {
        let document = compile_ui(SCREEN, TargetPlatform::Windows, width, height, false).unwrap();
        calculate_layout(&document, width as i32, height as i32, dpi)
    }

    fn layout_for(width: f32, height: f32) -> ScreenLayout {
        layout_for_dpi(width, height, 96)
    }

    #[test]
    fn card_and_type_grow_between_small_and_large_viewports() {
        let small = layout_for(480.0, 800.0);
        let large = layout_for(1600.0, 900.0);
        assert!(large.card.right - large.card.left > small.card.right - small.card.left);
        assert!(large.items[0].font_size > small.items[0].font_size);
        assert_eq!(large.buttons.len(), 2);
    }

    #[test]
    fn action_row_wraps_when_small_viewport_cannot_fit_buttons() {
        let layout = layout_for(270.0, 640.0);
        assert_eq!(layout.buttons.len(), 2);
        assert!(layout.buttons[1].rect.top > layout.buttons[0].rect.top);
    }

    #[test]
    fn long_screens_scroll_with_the_window_viewport() {
        let source = r#"pub screen LongScreen
    column
        text "Line 1"
        text "Line 2"
        text "Line 3"
        text "Line 4"
        text "Line 5"
        text "Line 6"
        text "Line 7"
        text "Line 8"
        text "Line 9"
        text "Line 10"
        text "Line 11"
        text "Line 12"
        text "Line 13"
        text "Line 14"
        text "Line 15"
        text "Line 16"
        text "Line 17"
        text "Line 18"
        text "Line 19"
        text "Line 20"
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 820.0, 520.0, false).unwrap();
        let layout = calculate_layout(&document, 820, 520, 96);
        let scrolled = scroll_offset_after_wheel(0, -120, &layout);

        assert!(layout.scroll_limit > 0);
        assert!(scrolled > 0);
        assert_eq!(
            scroll_offset_after_wheel(layout.scroll_limit, -120, &layout),
            layout.scroll_limit
        );
        assert_eq!(scroll_offset_after_wheel(scrolled, 120, &layout), 0);
        assert_eq!(
            scroll_offset_after_command(0, SB_LINEDOWN, 0, 520, &layout),
            40
        );
        assert_eq!(
            scroll_offset_after_command(0, SB_PAGEDOWN, 0, 520, &layout),
            (520 - 40).min(layout.scroll_limit)
        );
        assert_eq!(
            scroll_offset_after_command(0, SB_THUMBTRACK, layout.scroll_limit + 1, 520, &layout),
            layout.scroll_limit
        );
        assert_eq!(
            scroll_offset_after_command(layout.scroll_limit, SB_TOP, 0, 520, &layout),
            0
        );
        assert_eq!(
            scroll_offset_after_command(0, SB_BOTTOM, 0, 520, &layout),
            layout.scroll_limit
        );
        let resized = calculate_layout(&document, 1200, 1000, 96);
        assert!(resized.scroll_limit < layout.scroll_limit);
        assert_eq!(
            clamp_scroll_offset(layout.scroll_limit, &resized),
            resized.scroll_limit
        );
    }

    #[test]
    fn native_hit_targets_keep_dynamic_event_bindings_and_widget_identity() {
        let source = r#"pub screen NativeEvents
    button "Continue"
        widgetId: "continue-action"
        onTap: continueFlow
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 960.0, 640.0, false).unwrap();
        let layout = calculate_layout(&document, 960, 640, 96);
        let button = &layout.buttons[0];

        assert_eq!(button.widget, "Button");
        assert_eq!(button.widget_id.as_deref(), Some("continue-action"));
        assert_eq!(
            button.events,
            vec![("onTap".to_string(), "continueFlow".to_string())]
        );
    }

    #[test]
    fn native_event_feedback_includes_the_callback_and_control_label() {
        let event = UiEvent {
            screen: "WidgetCatalog".to_string(),
            widget: "FilledButton".to_string(),
            widget_id: Some("filled-button".to_string()),
            name: "onPressed".to_string(),
            handler: "onFilledPressed".to_string(),
            payload: BTreeMap::from([("label".to_string(), "Filled".to_string())]),
        };

        assert_eq!(
            event_window_title(&event),
            "Lumex Tutorial - WidgetCatalog | onFilledPressed: Filled"
        );
    }

    #[test]
    fn native_catalog_controls_get_control_specific_layouts() {
        let source = r#"pub screen NativeControls
    column
        Scaffold
            AppBar
                title: "Settings"
            TextField
                widgetId: "email-field"
                hintText: "name@example.com"
                onChanged: updateEmail
            Checkbox
                widgetId: "terms"
                label: "Accept terms"
                value: true
            Slider
                widgetId: "volume"
                min: 0
                max: 100
                value: 30
            LinearProgressIndicator
                widgetId: "upload"
                value: 0.6
            ElevatedButton
                widgetId: "save"
                onPressed: saveSettings
                slot child:
                    text "Save"
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 960.0, 640.0, false).unwrap();
        let layout = calculate_layout(&document, 960, 640, 96);

        assert!(layout.items.iter().any(|item| item.name == "AppBar"));
        assert!(layout
            .items
            .iter()
            .any(|item| { item.name == "TextField" && item.rect.bottom - item.rect.top >= 44 }));
        assert!(layout
            .items
            .iter()
            .any(|item| item.name == "Checkbox" && item.text == "Accept terms"));
        assert!(layout.items.iter().any(|item| item.name == "Slider"));
        assert!(layout
            .items
            .iter()
            .any(|item| item.name == "LinearProgressIndicator"));
        assert!(layout
            .buttons
            .iter()
            .any(|button| button.widget == "ElevatedButton" && button.label == "Save"));
    }

    #[test]
    fn native_form_controls_receive_interaction_targets_and_initial_values() {
        let source = r#"pub screen InteractiveForm
    column
        TextField
            widgetId: "name"
            hintText: "Name"
            onChanged: updateName
        Checkbox
            widgetId: "updates"
            value: false
            onChanged: toggleUpdates
        Radio
            widgetId: "choice-a"
            value: "a"
            groupValue: "a"
            onChanged: selectChoice
        Radio
            widgetId: "choice-b"
            value: "b"
            groupValue: "a"
            onChanged: selectChoice
        Slider
            widgetId: "volume"
            min: 0
            max: 100
            value: 35
            onChanged: changeVolume
        RangeSlider
            widgetId: "range"
            min: 0
            max: 100
            values: "[20,70]"
            onChanged: changeRange
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 960.0, 640.0, false).unwrap();
        let layout = calculate_layout(&document, 960, 640, 96);

        assert_eq!(layout.controls.len(), 6);
        assert!(matches!(
            initial_control_value(
                layout
                    .controls
                    .iter()
                    .find(|target| target.widget == "Checkbox")
                    .unwrap()
            ),
            ControlValue::Bool(false)
        ));
        assert!(matches!(
            initial_control_value(
                layout
                    .controls
                    .iter()
                    .find(|target| target.widget_id.as_deref() == Some("choice-a"))
                    .unwrap()
            ),
            ControlValue::Bool(true)
        ));
        assert!(matches!(
            initial_control_value(
                layout
                    .controls
                    .iter()
                    .find(|target| target.widget == "Slider")
                    .unwrap()
            ),
            ControlValue::Number(35.0)
        ));
        let slider = layout
            .controls
            .iter()
            .find(|target| target.widget == "Slider")
            .unwrap();
        assert_eq!(slider_value_at(slider, slider.rect.left), 0.0);
        assert_eq!(slider_value_at(slider, slider.rect.right), 100.0);
        assert_eq!(
            edited_text_value("Lum", 'e', false).as_deref(),
            Some("Lume")
        );
        assert_eq!(
            edited_text_value("Lumex", '\u{8}', false).as_deref(),
            Some("Lume")
        );
    }

    #[test]
    fn range_slider_values_parse_to_finite_bounds() {
        let valid = BTreeMap::from([("values".to_string(), r#""[20,70]""#.to_string())]);
        let invalid = BTreeMap::from([("values".to_string(), r#""[20,invalid]""#.to_string())]);

        assert_eq!(
            property_range_from_map(&valid, "values"),
            Some((20.0, 70.0))
        );
        assert_eq!(property_range_from_map(&invalid, "values"), None);
    }

    #[test]
    fn native_layout_draws_cards_dividers_and_spacer_aligned_actions() {
        let source = r#"
pub screen WidgetBasics
    column
        card
            column
                text "Card"
                divider
                center
                    button "Centered"
        row
            button "Left"
            spacer
            button "Right"
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 960.0, 640.0, false).unwrap();
        let layout = calculate_layout(&document, 960, 640, 96);
        assert!(layout
            .items
            .iter()
            .any(|item| item.kind == WidgetKind::Card));
        assert!(layout
            .items
            .iter()
            .any(|item| item.kind == WidgetKind::Divider));
        assert_eq!(layout.buttons.len(), 3);

        let card = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Card)
            .unwrap();
        let centered = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Button && item.text == "Centered")
            .unwrap();
        let card_center = (card.rect.left + card.rect.right) / 2;
        let button_center = (centered.rect.left + centered.rect.right) / 2;
        assert!((card_center - button_center).abs() <= 1);

        let left = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Button && item.text == "Left")
            .unwrap();
        let right = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Button && item.text == "Right")
            .unwrap();
        assert!(right.rect.left > left.rect.right);
        assert!(right.rect.right >= layout.card.right - 120);
    }

    #[test]
    fn native_wrap_reflows_and_stack_centers_over_surface() {
        let source = r#"
pub screen LayoutContainers
    column
        wrap
            button "First"
            button "Second"
            button "Third"
        stack
            surface
                text "Layer background"
            center
                button "Overlay"
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 260.0, 600.0, false).unwrap();
        let layout = calculate_layout(&document, 260, 600, 96);
        let first = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Button && item.text == "First")
            .unwrap();
        let third = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Button && item.text == "Third")
            .unwrap();
        assert!(third.rect.top > first.rect.top);

        let surface = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Surface)
            .unwrap();
        let overlay = layout
            .items
            .iter()
            .find(|item| item.kind == WidgetKind::Button && item.text == "Overlay")
            .unwrap();
        let surface_center = (surface.rect.left + surface.rect.right) / 2;
        let overlay_center = (overlay.rect.left + overlay.rect.right) / 2;
        assert!((surface_center - overlay_center).abs() <= 1);
    }

    #[test]
    fn dpi_scaling_preserves_logical_layout_dimensions() {
        let standard = layout_for_dpi(820.0, 520.0, 96);
        let high_dpi = layout_for_dpi(1230.0, 780.0, 144);
        let card_scale = (high_dpi.card.right - high_dpi.card.left) as f32
            / (standard.card.right - standard.card.left) as f32;
        let title_scale = high_dpi.items[0].font_size as f32 / standard.items[0].font_size as f32;
        assert!((card_scale - 1.5).abs() < 0.02);
        assert!((title_scale - 1.5).abs() < 0.02);
    }

    #[test]
    fn body_text_and_sized_rich_editors_fit_dense_ide_layouts() {
        let source = r#"pub screen DenseIde
    Scaffold
        Column
            Row
                SizedBox
                    width: 420
                    slot child:
                        RichEditor
                            widgetId: "editor"
                            value: "pub fn main()"
                            multiline: true
                            maxLines: 14
                            onChanged: editSource
                SizedBox
                    width: 170
                    slot child:
                        Text "Explorer"
                            style: bodyMedium
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 960.0, 640.0, false).unwrap();
        let layout = calculate_layout(&document, 960, 640, 96);
        let heading = layout
            .items
            .iter()
            .find(|item| item.name == "Text")
            .unwrap();
        let editor = layout
            .controls
            .iter()
            .find(|control| control.widget == "RichEditor")
            .unwrap();

        assert!(heading.font_size < 40);
        assert_eq!(editor.rect.right - editor.rect.left, 420);
        assert!(editor.rect.bottom - editor.rect.top >= 14 * heading.font_size);
    }

    #[test]
    fn ide_panes_have_independent_splitters_and_collapse_targets() {
        let source = r#"pub screen LumexIde
    Column
        widgetId: "ide-root"
        Row
            widgetId: "top-nav"
            Text "Lumex"
        Row
            widgetId: "ide-menu-bar"
            Button "Terminal"
                widgetId: "menu-terminal"
        Row
            widgetId: "target-selector"
            Text "Targets"
        Row
            widgetId: "ide-workbench"
            Column
                widgetId: "activity-bar"
                Button "Explorer"
                    widgetId: "activity-explorer"
                Button "Assistant"
                    widgetId: "activity-ai"
            Column
                widgetId: "left-dock-pane"
                Button "Explorer item"
                    widgetId: "left-item"
            Column
                widgetId: "editor-pane"
                Button "Editor item"
                    widgetId: "editor-item"
            Column
                widgetId: "assistant-pane"
                Button "Assistant item"
                    widgetId: "assistant-item"
        Card
            widgetId: "terminal-panel"
            Text "Terminal content"
        Row
            widgetId: "ide-status-bar"
            Text "Ready"
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 1280.0, 800.0, false).unwrap();
        *ide_pane_state()
            .lock()
            .expect("Windows IDE pane state lock is not poisoned") = IdePaneState::default();
        let initial = calculate_layout(&document, 1280, 800, 96);
        assert!(initial.is_ide);
        assert_eq!(initial.splitters.len(), 3);
        let initial_left_x = initial.splitters[0].rect.left;
        let left_item = initial
            .buttons
            .iter()
            .find(|button| button.widget_id.as_deref() == Some("left-item"))
            .unwrap();
        let editor_item = initial
            .buttons
            .iter()
            .find(|button| button.widget_id.as_deref() == Some("editor-item"))
            .unwrap();
        let assistant_item = initial
            .buttons
            .iter()
            .find(|button| button.widget_id.as_deref() == Some("assistant-item"))
            .unwrap();
        assert!(left_item.rect.left >= 44);
        assert!(editor_item.rect.left > initial.splitters[0].rect.right);
        assert!(assistant_item.rect.left >= initial.splitters[1].rect.right);

        ide_pane_state()
            .lock()
            .expect("Windows IDE pane state lock is not poisoned")
            .left_width = 330.0;
        let resized = calculate_layout(&document, 1280, 800, 96);
        assert!(resized.splitters[0].rect.left > initial_left_x);
        {
            let mut state = ide_pane_state()
                .lock()
                .expect("Windows IDE pane state lock is not poisoned");
            state.left_collapsed = true;
            state.right_collapsed = true;
            state.bottom_collapsed = true;
        }
        let collapsed = calculate_layout(&document, 1280, 800, 96);
        assert!(!collapsed
            .buttons
            .iter()
            .any(|button| button.widget_id.as_deref() == Some("left-item")));
        assert!(!collapsed
            .buttons
            .iter()
            .any(|button| button.widget_id.as_deref() == Some("assistant-item")));
        assert!(!collapsed
            .items
            .iter()
            .any(|item| item.text == "Terminal content"));
        assert_eq!(collapsed.splitters.len(), 3);
        *ide_pane_state()
            .lock()
            .expect("Windows IDE pane state lock is not poisoned") = IdePaneState::default();
    }

    #[test]
    fn windows_documents_receive_fluent_light_and_dark_tokens() {
        let source = "pub screen ThemeProbe\n    text \"Theme\"\n";
        let light = compile_ui(source, TargetPlatform::Windows, 640.0, 480.0, false).unwrap();
        let mut light = light;
        apply_windows_fluent_theme(&mut light);
        assert_eq!(light.theme.background, "#F3F3F3");
        assert_eq!(light.theme.surface, "#FFFFFF");
        assert_eq!(light.theme.accent, "#005FB8");
        assert_eq!(light.theme.font_size_dp, 14.0);

        let dark = compile_ui(source, TargetPlatform::Windows, 640.0, 480.0, true).unwrap();
        let mut dark = dark;
        apply_windows_fluent_theme(&mut dark);
        assert_eq!(dark.theme.background, "#202020");
        assert_eq!(dark.theme.surface, "#2B2B2B");
        assert_eq!(dark.theme.accent, "#60CDFF");
        assert_eq!(dark.theme.radius_dp, 6.0);
    }

    #[test]
    fn windows_buttons_use_neutral_defaults_and_fluent_primary_accent() {
        let source = r#"pub screen ButtonTheme
    button "Open"
        widgetId: "open-file"
    button "Run"
        widgetId: "run-project"
    FilledButton
        widgetId: "save-primary"
        slot child:
            text "Save"
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 640.0, 480.0, true).unwrap();
        let layout = calculate_layout(&document, 640, 480, 96);
        let palette = fluent_palette(true);
        let standard = layout
            .items
            .iter()
            .find(|item| item.text == "Open")
            .unwrap();
        let primary = layout.items.iter().find(|item| item.text == "Run").unwrap();
        assert_eq!(fluent_button_style(standard), FluentButtonStyle::Standard);
        assert_eq!(fluent_button_style(primary), FluentButtonStyle::Primary);
        assert_ne!(fluent_button_colors(standard, palette).0, palette.accent);
        assert_eq!(fluent_button_colors(primary, palette).0, palette.accent);
    }

    #[test]
    fn windows_button_pressed_state_clears_after_release() {
        let source = r#"pub screen ButtonState
    button "Open"
        widgetId: "open-file"
"#;
        let document = compile_ui(source, TargetPlatform::Windows, 640.0, 480.0, true).unwrap();
        let layout = calculate_layout(&document, 640, 480, 96);
        let mut items = layout.items;
        let button = items.iter().find(|item| item.text == "Open").unwrap();
        let widget_id = property_text_from_map(&button.properties, &["widgetId"]);
        let key = control_state_key(&button.name, widget_id.as_deref(), button.rect);

        apply_button_interaction_state(&mut items, None, Some(&key));
        let button = items.iter().find(|item| item.text == "Open").unwrap();
        assert!(property_enabled_map(&button.properties, &["demoHovered"]));
        assert!(!property_enabled_map(&button.properties, &["demoPressed"]));

        apply_button_interaction_state(&mut items, Some(&key), Some(&key));
        let button = items.iter().find(|item| item.text == "Open").unwrap();
        assert!(property_enabled_map(&button.properties, &["demoPressed"]));

        apply_button_interaction_state(&mut items, None, Some(&key));
        let button = items.iter().find(|item| item.text == "Open").unwrap();
        assert!(!property_enabled_map(&button.properties, &["demoPressed"]));
    }
}
