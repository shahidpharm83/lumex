/// Platform-adaptive rendering engine for Lumex UI widgets.
/// Maps Lumex widget trees to native platform implementations across all 10 targets.
/// Output formats: LumexDart (Android/iOS/macOS/Linux/Web), WinUI3Xaml, ArkTS, LvglC, HtmlCss.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ─── Platform Target ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LumexPlatform {
    Android,
    IOS,
    Windows,
    MacOS,
    Linux,
    Web,
    HarmonyOS,
    Embedded,
    FoldableDual,
    FoldableTriple,
}

impl LumexPlatform {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "android" => LumexPlatform::Android,
            "ios" => LumexPlatform::IOS,
            "windows" => LumexPlatform::Windows,
            "macos" | "darwin" => LumexPlatform::MacOS,
            "linux" => LumexPlatform::Linux,
            "web" | "wasm" => LumexPlatform::Web,
            "harmonyos" | "ohos" => LumexPlatform::HarmonyOS,
            "embedded" | "iot" | "rtos" => LumexPlatform::Embedded,
            "foldable" | "folddual" | "fold-dual" => LumexPlatform::FoldableDual,
            "foldtriple" | "fold-triple" => LumexPlatform::FoldableTriple,
            _ => LumexPlatform::Android,
        }
    }

    pub fn is_mobile(&self) -> bool {
        matches!(self, LumexPlatform::Android | LumexPlatform::IOS | LumexPlatform::HarmonyOS)
    }

    pub fn is_desktop(&self) -> bool {
        matches!(self, LumexPlatform::Windows | LumexPlatform::MacOS | LumexPlatform::Linux)
    }

    pub fn is_web(&self) -> bool {
        *self == LumexPlatform::Web
    }

    pub fn is_foldable(&self) -> bool {
        matches!(self, LumexPlatform::FoldableDual | LumexPlatform::FoldableTriple)
    }

    pub fn supports_dynamic_color(&self) -> bool {
        matches!(self, LumexPlatform::Android | LumexPlatform::HarmonyOS)
    }

    pub fn supports_acrylic(&self) -> bool {
        *self == LumexPlatform::Windows
    }

    pub fn supports_vibrancy(&self) -> bool {
        matches!(self, LumexPlatform::MacOS | LumexPlatform::IOS)
    }
}

// ─── Widget Node (IR) ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetNode {
    pub widget_type: String,
    pub id: String,
    pub props: HashMap<String, serde_json::Value>,
    pub events: HashMap<String, String>, // event_name -> handler_id
    pub children: Vec<WidgetNode>,
    pub platform_overrides: HashMap<String, HashMap<String, serde_json::Value>>,
}

impl WidgetNode {
    pub fn new(widget_type: &str) -> Self {
        Self {
            widget_type: widget_type.to_string(),
            id: uuid_v4(),
            props: HashMap::new(),
            events: HashMap::new(),
            children: Vec::new(),
            platform_overrides: HashMap::new(),
        }
    }

    pub fn prop(mut self, key: &str, value: serde_json::Value) -> Self {
        self.props.insert(key.to_string(), value);
        self
    }

    pub fn child(mut self, child: WidgetNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn platform_prop(
        mut self,
        platform: &str,
        key: &str,
        value: serde_json::Value,
    ) -> Self {
        self.platform_overrides
            .entry(platform.to_string())
            .or_default()
            .insert(key.to_string(), value);
        self
    }

    pub fn get_prop(&self, key: &str, platform: &LumexPlatform) -> Option<&serde_json::Value> {
        let platform_key = format!("{:?}", platform).to_lowercase();
        if let Some(overrides) = self.platform_overrides.get(&platform_key) {
            if let Some(v) = overrides.get(key) {
                return Some(v);
            }
        }
        self.props.get(key)
    }
}

// ─── Render Output ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderOutput {
    pub platform: LumexPlatform,
    pub format: RenderFormat,
    pub content: String,
    pub assets: Vec<AssetRef>,
    pub metadata: RenderMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RenderFormat {
    LumexDart,         // Lumex/Dart code (Android, iOS, macOS, Linux, Web)
    WinUI3Xaml,        // XAML + C# for Windows Fluent UI
    ArkTS,             // ArkTS/ArkUI for HarmonyOS
    LvglC,             // LVGL C for embedded/IoT
    HtmlCss,           // HTML+CSS for web fallback
    JsonWidgetTree,    // JSON IR for dynamic rendering
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetRef {
    pub path: String,
    pub asset_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderMetadata {
    pub widget_count: usize,
    pub depth: usize,
    pub has_animations: bool,
    pub has_platform_specific: bool,
    pub target_fps: u32,
    pub estimated_memory_kb: u32,
}

// ─── Platform Renderer Trait ─────────────────────────────────────────────────

pub trait PlatformRenderer: Send + Sync {
    fn platform(&self) -> &LumexPlatform;
    fn render(&self, root: &WidgetNode, ctx: &RenderContext) -> Result<RenderOutput, RenderError>;
    fn supports_widget(&self, widget_type: &str) -> bool;
    fn map_widget(&self, node: &WidgetNode, ctx: &RenderContext) -> Result<String, RenderError>;
}

#[derive(Debug, Clone)]
pub struct RenderContext {
    pub platform: LumexPlatform,
    pub theme: ThemeContext,
    pub screen_width: f32,
    pub screen_height: f32,
    pub pixel_density: f32,
    pub target_fps: u32,
    pub debug_mode: bool,
    pub indent_level: usize,
}

impl RenderContext {
    pub fn new(platform: LumexPlatform) -> Self {
        let (w, h, dpi) = default_screen_size(&platform);
        Self {
            platform,
            theme: ThemeContext::default(),
            screen_width: w,
            screen_height: h,
            pixel_density: dpi,
            target_fps: 60,
            debug_mode: false,
            indent_level: 0,
        }
    }

    pub fn indent(&self) -> Self {
        let mut c = self.clone();
        c.indent_level += 1;
        c
    }

    pub fn indent_str(&self) -> String {
        "  ".repeat(self.indent_level)
    }
}

#[derive(Debug, Clone)]
pub struct ThemeContext {
    pub brightness: Brightness,
    pub seed_color: Color,
    pub use_material3: bool,
    pub font_family: String,
}

impl Default for ThemeContext {
    fn default() -> Self {
        Self {
            brightness: Brightness::Light,
            seed_color: Color { r: 103, g: 80, b: 164, a: 255 },
            use_material3: true,
            font_family: "Roboto".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Brightness {
    Light,
    Dark,
}

#[derive(Debug, Clone)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn from_hex(hex: u32) -> Self {
        Self {
            a: ((hex >> 24) & 0xFF) as u8,
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
        }
    }

    pub fn to_dart_const(&self) -> String {
        format!("Color(0x{:02X}{:02X}{:02X}{:02X})", self.a, self.r, self.g, self.b)
    }

    pub fn to_css_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn to_winui_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}{:02X}", self.a, self.r, self.g, self.b)
    }

    pub fn to_arkts(&self) -> String {
        format!("'#{:02X}{:02X}{:02X}'", self.r, self.g, self.b)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("Unsupported widget '{0}' on platform {1:?}")]
    UnsupportedWidget(String, LumexPlatform),
    #[error("Missing required prop '{0}' on widget '{1}'")]
    MissingProp(String, String),
    #[error("Invalid prop value '{0}' for '{1}': {2}")]
    InvalidProp(String, String, String),
    #[error("Render error: {0}")]
    Generic(String),
}

// ─── Lumex Native Renderer (Android / iOS / macOS / Linux / Web) ─────────────
// Outputs Lumex/Dart code — the cross-platform native layer.
// macOS uses PlatformMenuBar + macOS window chrome.
// Linux uses Material3 with Libadwaita-compatible tokens.

pub struct LumexNativeRenderer {
    pub platform: LumexPlatform,
}

impl LumexNativeRenderer {
    pub fn new(platform: LumexPlatform) -> Self {
        Self { platform }
    }

    fn platform_ui_import(&self) -> &str {
        match &self.platform {
            LumexPlatform::IOS => "package:lumex_ui/cupertino.dart",
            _ => "package:lumex_ui/material.dart",
        }
    }
}

impl PlatformRenderer for LumexNativeRenderer {
    fn platform(&self) -> &LumexPlatform {
        &self.platform
    }

    fn supports_widget(&self, widget_type: &str) -> bool {
        // Lumex Native supports all standard widgets; platform-only widgets are excluded
        !matches!(
            widget_type,
            "FluentButton" | "FluentTextBox" | "AdwActionRow" | "HarmonyButton" | "EmbeddedLabel"
        )
    }

    fn render(&self, root: &WidgetNode, ctx: &RenderContext) -> Result<RenderOutput, RenderError> {
        let import = self.platform_ui_import();
        let platform_preamble = match &self.platform {
            LumexPlatform::MacOS => format!(
                "import '{import}';\nimport 'package:lumex_ui/services.dart';\n\n\
                 // macOS: wire PlatformMenuBar in your MaterialApp.builder\n\n"
            ),
            LumexPlatform::Linux => format!(
                "import '{import}';\n\n\
                 // Linux: uses Material3 with Libadwaita-compatible tokens\n\n"
            ),
            _ => format!("import '{import}';\n\n"),
        };
        let mut code = platform_preamble;
        code.push_str(&self.map_widget(root, ctx)?);

        Ok(RenderOutput {
            platform: self.platform.clone(),
            format: RenderFormat::LumexDart,
            content: code,
            assets: vec![],
            metadata: RenderMetadata {
                widget_count: count_widgets(root),
                depth: tree_depth(root),
                has_animations: has_animation_widgets(root),
                has_platform_specific: false,
                target_fps: ctx.target_fps,
                estimated_memory_kb: estimate_memory(root),
            },
        })
    }

    fn map_widget(&self, node: &WidgetNode, ctx: &RenderContext) -> Result<String, RenderError> {
        let indent = ctx.indent_str();
        let child_ctx = ctx.indent();

        let mapped = match node.widget_type.as_str() {
            // ── macOS-specific widgets ────────────────────────────────────────
            "AppBar" if self.platform == LumexPlatform::MacOS => {
                let title = str_prop(&node.props, "title", str_prop(&node.props, "text", ""));
                format!("{}// macOS title bar\nCupertinoNavigationBar(\n{}  middle: Text('{}'),\n{}  previousPageTitle: '',\n{})", indent, indent, title, indent, indent)
            }
            "NavigationBar" | "BottomNavigationBar" if self.platform == LumexPlatform::MacOS => {
                // macOS uses sidebar nav, not bottom bar
                let children_code = lumex_widget("NavigationRail", &node.props, &node.children, &child_ctx, self)?;
                children_code
            }
            "Scaffold" if self.platform == LumexPlatform::MacOS => {
                let children_str = node.children.iter()
                    .map(|c| self.map_widget(c, &child_ctx))
                    .collect::<Result<Vec<_>, _>>()?
                    .join(",\n");
                format!("{}Scaffold(\n{}  // macOS: use PlatformMenuBar at MaterialApp level\n{})\n{children}", indent, indent, indent, children = children_str)
            }

            // ── Linux-specific widgets ────────────────────────────────────────
            "AppBar" if self.platform == LumexPlatform::Linux => {
                let title = str_prop(&node.props, "title", str_prop(&node.props, "text", ""));
                // Linux/Libadwaita header bar style
                format!("{}AppBar(\n{}  title: Text('{}'),\n{}  centerTitle: false,\n{}  toolbarHeight: 48.0,\n{})", indent, indent, title, indent, indent, indent)
            }
            "NavigationRail" if self.platform == LumexPlatform::Linux => {
                // Linux uses a narrower, icon-only rail by default (Libadwaita style)
                format!("{}NavigationRail(\n{}  labelType: NavigationRailLabelType.none,\n{}  destinations: [],\n{}  selectedIndex: 0,\n{}  onDestinationSelected: (_) {{}},\n{})", indent, indent, indent, indent, indent, indent)
            }

            // ── Layout ────────────────────────────────────────────────────────
            "Container" => lumex_widget("Container", &node.props, &node.children, &child_ctx, self)?,
            "Row" => lumex_widget("Row", &node.props, &node.children, &child_ctx, self)?,
            "Column" => lumex_widget("Column", &node.props, &node.children, &child_ctx, self)?,
            "Stack" => lumex_widget("Stack", &node.props, &node.children, &child_ctx, self)?,
            "Expanded" => lumex_widget("Expanded", &node.props, &node.children, &child_ctx, self)?,
            "Flexible" => lumex_widget("Flexible", &node.props, &node.children, &child_ctx, self)?,
            "Padding" => lumex_widget("Padding", &node.props, &node.children, &child_ctx, self)?,
            "Center" => lumex_widget("Center", &node.props, &node.children, &child_ctx, self)?,
            "Align" => lumex_widget("Align", &node.props, &node.children, &child_ctx, self)?,
            "SizedBox" => lumex_widget("SizedBox", &node.props, &node.children, &child_ctx, self)?,
            "Wrap" => lumex_widget("Wrap", &node.props, &node.children, &child_ctx, self)?,
            "SafeArea" => lumex_widget("SafeArea", &node.props, &node.children, &child_ctx, self)?,
            "Scaffold" => lumex_widget("Scaffold", &node.props, &node.children, &child_ctx, self)?,

            // ── Text ──────────────────────────────────────────────────────────
            "Text" => {
                let text = str_prop(&node.props, "data", "");
                format!("{}Text('{}')", indent, text.replace('\'', "\\'"))
            }
            "RichText" => lumex_widget("RichText", &node.props, &node.children, &child_ctx, self)?,
            "SelectableText" => {
                let text = str_prop(&node.props, "data", "");
                format!("{}SelectableText('{}')", indent, text.replace('\'', "\\'"))
            }

            // ── Buttons ───────────────────────────────────────────────────────
            "ElevatedButton" => map_lumex_button("ElevatedButton", node, ctx, self)?,
            "FilledButton" => map_lumex_button("FilledButton", node, ctx, self)?,
            "OutlinedButton" => map_lumex_button("OutlinedButton", node, ctx, self)?,
            "TextButton" => map_lumex_button("TextButton", node, ctx, self)?,
            "IconButton" => map_lumex_icon_button(node, ctx, self)?,
            "FloatingActionButton" => lumex_widget("FloatingActionButton", &node.props, &node.children, &child_ctx, self)?,

            // ── Input ─────────────────────────────────────────────────────────
            "TextField" => lumex_widget("TextField", &node.props, &node.children, &child_ctx, self)?,
            "Checkbox" => lumex_widget("Checkbox", &node.props, &node.children, &child_ctx, self)?,
            "Switch" => lumex_widget("Switch", &node.props, &node.children, &child_ctx, self)?,
            "Slider" => lumex_widget("Slider", &node.props, &node.children, &child_ctx, self)?,
            "DropdownButton" => lumex_widget("DropdownButton", &node.props, &node.children, &child_ctx, self)?,

            // ── Navigation ────────────────────────────────────────────────────
            "AppBar" => lumex_widget("AppBar", &node.props, &node.children, &child_ctx, self)?,
            "NavigationBar" => lumex_widget("NavigationBar", &node.props, &node.children, &child_ctx, self)?,
            "NavigationRail" => lumex_widget("NavigationRail", &node.props, &node.children, &child_ctx, self)?,
            "Drawer" => lumex_widget("Drawer", &node.props, &node.children, &child_ctx, self)?,
            "TabBar" => lumex_widget("TabBar", &node.props, &node.children, &child_ctx, self)?,
            "BottomNavigationBar" => lumex_widget("BottomNavigationBar", &node.props, &node.children, &child_ctx, self)?,

            // ── Overlay ───────────────────────────────────────────────────────
            "AlertDialog" => lumex_widget("AlertDialog", &node.props, &node.children, &child_ctx, self)?,
            "SnackBar" => lumex_widget("SnackBar", &node.props, &node.children, &child_ctx, self)?,
            "BottomSheet" => lumex_widget("BottomSheet", &node.props, &node.children, &child_ctx, self)?,

            // ── Scroll ────────────────────────────────────────────────────────
            "ListView" => lumex_widget("ListView", &node.props, &node.children, &child_ctx, self)?,
            "GridView" => lumex_widget("GridView", &node.props, &node.children, &child_ctx, self)?,
            "SingleChildScrollView" => lumex_widget("SingleChildScrollView", &node.props, &node.children, &child_ctx, self)?,
            "CustomScrollView" => lumex_widget("CustomScrollView", &node.props, &node.children, &child_ctx, self)?,

            // ── Animation ─────────────────────────────────────────────────────
            "AnimatedContainer" => lumex_widget("AnimatedContainer", &node.props, &node.children, &child_ctx, self)?,
            "AnimatedOpacity" => lumex_widget("AnimatedOpacity", &node.props, &node.children, &child_ctx, self)?,
            "AnimatedSwitcher" => lumex_widget("AnimatedSwitcher", &node.props, &node.children, &child_ctx, self)?,
            "Hero" => lumex_widget("Hero", &node.props, &node.children, &child_ctx, self)?,

            // ── Images ────────────────────────────────────────────────────────
            "Image" | "ImageNetwork" | "ImageAsset" => map_lumex_image(node, ctx)?,
            "Icon" => {
                let raw = str_prop(&node.props, "icon",
                    &str_prop(&node.props, "name", "Icons.info"));
                // Resolve token: "home" → "Icons.home", "Icons.home" passed through
                let icon = crate::lumex_color_tokens::resolve_icon_dart(raw)
                    .unwrap_or_else(|| raw.to_string());
                let size = node.props.get("size")
                    .or_else(|| node.props.get("fontSize"))
                    .map(|v| format!(", size: {}", dart_num_raw(v)))
                    .unwrap_or_default();
                let color_arg = node.props.get("color")
                    .map(|v| format!(", color: {}", dart_color(v)))
                    .unwrap_or_default();
                format!("{}Icon({}{}{},)", indent, icon, size, color_arg)
            }
            "CircleAvatar" => lumex_widget("CircleAvatar", &node.props, &node.children, &child_ctx, self)?,

            // ── Data Display ──────────────────────────────────────────────────
            "Card" => lumex_widget("Card", &node.props, &node.children, &child_ctx, self)?,
            "ListTile" => lumex_widget("ListTile", &node.props, &node.children, &child_ctx, self)?,
            "Chip" => lumex_widget("Chip", &node.props, &node.children, &child_ctx, self)?,
            "Badge" => lumex_widget("Badge", &node.props, &node.children, &child_ctx, self)?,
            "LinearProgressIndicator" => lumex_widget("LinearProgressIndicator", &node.props, &node.children, &child_ctx, self)?,
            "CircularProgressIndicator" => lumex_widget("CircularProgressIndicator", &node.props, &node.children, &child_ctx, self)?,

            // ── Utility ───────────────────────────────────────────────────────
            "Transform" => lumex_widget("Transform", &node.props, &node.children, &child_ctx, self)?,
            "ClipRRect" => lumex_widget("ClipRRect", &node.props, &node.children, &child_ctx, self)?,
            "BackdropFilter" => lumex_widget("BackdropFilter", &node.props, &node.children, &child_ctx, self)?,
            "CustomPaint" => lumex_widget("CustomPaint", &node.props, &node.children, &child_ctx, self)?,
            "GestureDetector" => lumex_widget("GestureDetector", &node.props, &node.children, &child_ctx, self)?,
            "InkWell" => lumex_widget("InkWell", &node.props, &node.children, &child_ctx, self)?,
            "Semantics" => lumex_widget("Semantics", &node.props, &node.children, &child_ctx, self)?,
            "Focus" => lumex_widget("Focus", &node.props, &node.children, &child_ctx, self)?,
            "Tooltip" => lumex_widget("Tooltip", &node.props, &node.children, &child_ctx, self)?,
            "RepaintBoundary" => lumex_widget("RepaintBoundary", &node.props, &node.children, &child_ctx, self)?,

            // ── Typography variants — all map to Text/RichText ───────────────────
            "DisplayLarge" | "DisplayMedium" | "DisplaySmall"
            | "HeadlineLarge" | "HeadlineMedium" | "HeadlineSmall"
            | "TitleLarge" | "TitleMedium" | "TitleSmall"
            | "BodyLarge" | "BodyMedium" | "BodySmall"
            | "LabelLarge" | "LabelMedium" | "LabelSmall"
            | "Caption" | "Overline" | "Subtitle1" | "Subtitle2"
            | "Headline1" | "Headline2" | "Headline3" | "Headline4" | "Headline5" | "Headline6" => {
                let text = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                let style_map = match node.widget_type.as_str() {
                    "DisplayLarge"    => "displayLarge",
                    "DisplayMedium"   => "displayMedium",
                    "DisplaySmall"    => "displaySmall",
                    "HeadlineLarge"   => "headlineLarge",
                    "HeadlineMedium"  => "headlineMedium",
                    "HeadlineSmall"   => "headlineSmall",
                    "TitleLarge"      => "titleLarge",
                    "TitleMedium"     => "titleMedium",
                    "TitleSmall"      => "titleSmall",
                    "BodyLarge"       => "bodyLarge",
                    "BodyMedium"      => "bodyMedium",
                    "BodySmall"       => "bodySmall",
                    "LabelLarge"      => "labelLarge",
                    "LabelMedium"     => "labelMedium",
                    "LabelSmall"      => "labelSmall",
                    "Caption"         => "bodySmall",
                    "Overline"        => "labelSmall",
                    "Headline1"       => "displayLarge",
                    "Headline2"       => "displayMedium",
                    "Headline3"       => "headlineLarge",
                    "Headline4"       => "headlineMedium",
                    "Headline5"       => "titleLarge",
                    "Headline6"       => "titleMedium",
                    _                 => "bodyMedium",
                };
                format!("{}Text('{}', style: Theme.of(context).textTheme.{})", indent, text.replace('\'', "\\'"), style_map)
            }

            // ── Extended buttons ──────────────────────────────────────────────
            "Button" => map_lumex_button("ElevatedButton", node, ctx, self)?,
            "FilledTonalButton" => map_lumex_button("FilledButton", node, ctx, self)?,
            "ExtendedFAB" => lumex_widget("FloatingActionButton.extended", &node.props, &node.children, &child_ctx, self)?,
            "CupertinoButton" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoButton" } else { "ElevatedButton" },
                &node.props, &node.children, &child_ctx, self)?,
            "DropdownButton" => lumex_widget("DropdownButton", &node.props, &node.children, &child_ctx, self)?,
            "SegmentedButton" => lumex_widget("SegmentedButton", &node.props, &node.children, &child_ctx, self)?,
            "ToggleButtons" => lumex_widget("ToggleButtons", &node.props, &node.children, &child_ctx, self)?,
            "PopupMenuButton" => lumex_widget("PopupMenuButton", &node.props, &node.children, &child_ctx, self)?,
            "BackButton" => format!("{}const BackButton()", indent),
            "CloseButton" => format!("{}const CloseButton()", indent),

            // ── Extended inputs ───────────────────────────────────────────────
            "TextFormField" => lumex_widget("TextFormField", &node.props, &node.children, &child_ctx, self)?,
            "SearchBar" => lumex_widget("SearchBar", &node.props, &node.children, &child_ctx, self)?,
            "SearchAnchor" => lumex_widget("SearchAnchor", &node.props, &node.children, &child_ctx, self)?,
            "Autocomplete" => lumex_widget("Autocomplete", &node.props, &node.children, &child_ctx, self)?,
            "RichEditor" => lumex_widget("TextField", &node.props, &node.children, &child_ctx, self)?,
            "PinInput" | "OtpInput" => lumex_widget("TextField", &node.props, &node.children, &child_ctx, self)?,
            "NumberInput" => lumex_widget("TextField", &node.props, &node.children, &child_ctx, self)?,
            "QuantityStepper" => lumex_widget("Stepper", &node.props, &node.children, &child_ctx, self)?,
            "SignaturePad" => lumex_widget("CustomPaint", &node.props, &node.children, &child_ctx, self)?,
            "RatingBar" => lumex_widget("Row", &node.props, &node.children, &child_ctx, self)?,
            "ColorPicker" => lumex_widget("Column", &node.props, &node.children, &child_ctx, self)?,
            "FilePicker" => format!("{}ElevatedButton(onPressed: () {{}}, child: const Text('Pick File'))", indent),
            "ImagePicker" => format!("{}ElevatedButton(onPressed: () {{}}, child: const Text('Pick Image'))", indent),
            "DatePicker" => format!("{}ElevatedButton(onPressed: () {{}}, child: const Text('Pick Date'))", indent),
            "TimePicker" => format!("{}ElevatedButton(onPressed: () {{}}, child: const Text('Pick Time'))", indent),
            "DateRangePicker" => format!("{}ElevatedButton(onPressed: () {{}}, child: const Text('Pick Range'))", indent),
            "DateTimePicker" => format!("{}ElevatedButton(onPressed: () {{}}, child: const Text('Pick DateTime'))", indent),
            "CupertinoSwitch" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoSwitch" } else { "Switch" },
                &node.props, &node.children, &child_ctx, self)?,
            "CupertinoSlider" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoSlider" } else { "Slider" },
                &node.props, &node.children, &child_ctx, self)?,
            "RangeSlider" => lumex_widget("RangeSlider", &node.props, &node.children, &child_ctx, self)?,
            "CheckboxListTile" => lumex_widget("CheckboxListTile", &node.props, &node.children, &child_ctx, self)?,
            "RadioListTile" => lumex_widget("RadioListTile", &node.props, &node.children, &child_ctx, self)?,
            "RadioGroup" => lumex_widget("Column", &node.props, &node.children, &child_ctx, self)?,
            "SwitchListTile" => lumex_widget("SwitchListTile", &node.props, &node.children, &child_ctx, self)?,
            "Form" => lumex_widget("Form", &node.props, &node.children, &child_ctx, self)?,
            "FormField" => lumex_widget("FormField", &node.props, &node.children, &child_ctx, self)?,

            // ── Extended layout ───────────────────────────────────────────────
            "Box" => lumex_widget("Container", &node.props, &node.children, &child_ctx, self)?,
            "Spacer" => format!("{}const Spacer()", indent),
            "Divider" => format!("{}const Divider()", indent),
            "VerticalDivider" => format!("{}const VerticalDivider()", indent),
            "FractionallySizedBox" => lumex_widget("FractionallySizedBox", &node.props, &node.children, &child_ctx, self)?,
            "IntrinsicHeight" => lumex_widget("IntrinsicHeight", &node.props, &node.children, &child_ctx, self)?,
            "IntrinsicWidth" => lumex_widget("IntrinsicWidth", &node.props, &node.children, &child_ctx, self)?,
            "LimitedBox" => lumex_widget("LimitedBox", &node.props, &node.children, &child_ctx, self)?,
            "ConstrainedBox" => lumex_widget("ConstrainedBox", &node.props, &node.children, &child_ctx, self)?,
            "AspectRatio" => lumex_widget("AspectRatio", &node.props, &node.children, &child_ctx, self)?,
            "FittedBox" => lumex_widget("FittedBox", &node.props, &node.children, &child_ctx, self)?,
            "Offstage" => lumex_widget("Offstage", &node.props, &node.children, &child_ctx, self)?,
            "Visibility" => lumex_widget("Visibility", &node.props, &node.children, &child_ctx, self)?,
            "Baseline" => lumex_widget("Baseline", &node.props, &node.children, &child_ctx, self)?,

            // ── Extended scroll ───────────────────────────────────────────────
            "ReorderableListView" => lumex_widget("ReorderableListView", &node.props, &node.children, &child_ctx, self)?,
            "AnimatedList" => lumex_widget("AnimatedList", &node.props, &node.children, &child_ctx, self)?,
            "NestedScrollView" => lumex_widget("NestedScrollView", &node.props, &node.children, &child_ctx, self)?,
            "SliverList" => lumex_widget("SliverList", &node.props, &node.children, &child_ctx, self)?,
            "SliverGrid" => lumex_widget("SliverGrid", &node.props, &node.children, &child_ctx, self)?,
            "SliverAppBar" => lumex_widget("SliverAppBar", &node.props, &node.children, &child_ctx, self)?,
            "SliverFillRemaining" => lumex_widget("SliverFillRemaining", &node.props, &node.children, &child_ctx, self)?,
            "SliverToBoxAdapter" => lumex_widget("SliverToBoxAdapter", &node.props, &node.children, &child_ctx, self)?,
            "SliverPadding" => lumex_widget("SliverPadding", &node.props, &node.children, &child_ctx, self)?,
            "SliverPersistentHeader" => lumex_widget("SliverPersistentHeader", &node.props, &node.children, &child_ctx, self)?,
            "SliverFixedExtentList" => lumex_widget("SliverFixedExtentList", &node.props, &node.children, &child_ctx, self)?,
            "PageView" => lumex_widget("PageView", &node.props, &node.children, &child_ctx, self)?,

            // ── Extended navigation ───────────────────────────────────────────
            "BottomAppBar" => lumex_widget("BottomAppBar", &node.props, &node.children, &child_ctx, self)?,
            "NavigationDrawer" => lumex_widget("NavigationDrawer", &node.props, &node.children, &child_ctx, self)?,
            "EndDrawer" => lumex_widget("Drawer", &node.props, &node.children, &child_ctx, self)?,
            "TabBarView" => lumex_widget("TabBarView", &node.props, &node.children, &child_ctx, self)?,
            "Tab" => lumex_widget("Tab", &node.props, &node.children, &child_ctx, self)?,
            "CupertinoNavigationBar" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoNavigationBar" } else { "AppBar" },
                &node.props, &node.children, &child_ctx, self)?,
            "CupertinoTabBar" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoTabBar" } else { "BottomNavigationBar" },
                &node.props, &node.children, &child_ctx, self)?,
            "CupertinoTabScaffold" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoTabScaffold" } else { "Scaffold" },
                &node.props, &node.children, &child_ctx, self)?,
            "CupertinoPageScaffold" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoPageScaffold" } else { "Scaffold" },
                &node.props, &node.children, &child_ctx, self)?,
            "MaterialApp" => lumex_widget("MaterialApp", &node.props, &node.children, &child_ctx, self)?,
            "CupertinoApp" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoApp" } else { "MaterialApp" },
                &node.props, &node.children, &child_ctx, self)?,

            // ── Extended overlays ─────────────────────────────────────────────
            "SimpleDialog" => lumex_widget("SimpleDialog", &node.props, &node.children, &child_ctx, self)?,
            "Dialog" => lumex_widget("Dialog", &node.props, &node.children, &child_ctx, self)?,
            "ModalBottomSheet" => lumex_widget("BottomSheet", &node.props, &node.children, &child_ctx, self)?,
            "PersistentBottomSheet" => lumex_widget("BottomSheet", &node.props, &node.children, &child_ctx, self)?,
            "CupertinoActionSheet" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoActionSheet" } else { "BottomSheet" },
                &node.props, &node.children, &child_ctx, self)?,
            "CupertinoAlertDialog" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoAlertDialog" } else { "AlertDialog" },
                &node.props, &node.children, &child_ctx, self)?,
            "CupertinoActivityIndicator" => lumex_widget(
                if self.platform == LumexPlatform::IOS { "CupertinoActivityIndicator" } else { "CircularProgressIndicator" },
                &node.props, &node.children, &child_ctx, self)?,
            "Tooltip" => lumex_widget("Tooltip", &node.props, &node.children, &child_ctx, self)?,
            "Overlay" => lumex_widget("Overlay", &node.props, &node.children, &child_ctx, self)?,
            "PopupMenu" | "DropdownMenu" | "MenuAnchor" => lumex_widget("MenuAnchor", &node.props, &node.children, &child_ctx, self)?,
            "ContextMenu" => lumex_widget("ContextMenu", &node.props, &node.children, &child_ctx, self)?,
            "Banner" | "MaterialBanner" => lumex_widget("MaterialBanner", &node.props, &node.children, &child_ctx, self)?,
            "Snackbar" => lumex_widget("SnackBar", &node.props, &node.children, &child_ctx, self)?,
            "AboutDialog" => lumex_widget("AboutDialog", &node.props, &node.children, &child_ctx, self)?,

            // ── Extended indicators ───────────────────────────────────────────
            "RefreshIndicator" => lumex_widget("RefreshIndicator", &node.props, &node.children, &child_ctx, self)?,
            "LoadingIndicator" => lumex_widget("CircularProgressIndicator", &node.props, &node.children, &child_ctx, self)?,
            "Shimmer" | "Skeleton" => format!("{}Container(color: Colors.grey.shade300, child: const SizedBox.expand())", indent),

            // ── Extended data display ─────────────────────────────────────────
            "ExpansionTile" => lumex_widget("ExpansionTile", &node.props, &node.children, &child_ctx, self)?,
            "ExpansionPanel" => lumex_widget("ExpansionPanel", &node.props, &node.children, &child_ctx, self)?,
            "ExpansionPanelList" => lumex_widget("ExpansionPanelList", &node.props, &node.children, &child_ctx, self)?,
            "ActionChip" => lumex_widget("ActionChip", &node.props, &node.children, &child_ctx, self)?,
            "FilterChip" => lumex_widget("FilterChip", &node.props, &node.children, &child_ctx, self)?,
            "InputChip" => lumex_widget("InputChip", &node.props, &node.children, &child_ctx, self)?,
            "ChoiceChip" => lumex_widget("ChoiceChip", &node.props, &node.children, &child_ctx, self)?,
            "Avatar" | "CircleAvatar" => lumex_widget("CircleAvatar", &node.props, &node.children, &child_ctx, self)?,
            "Badge" | "BadgeCount" => lumex_widget("Badge", &node.props, &node.children, &child_ctx, self)?,
            "DataTable" | "Table" => lumex_widget("DataTable", &node.props, &node.children, &child_ctx, self)?,
            "PaginatedDataTable" => lumex_widget("PaginatedDataTable", &node.props, &node.children, &child_ctx, self)?,
            "DataRow" => lumex_widget("DataRow", &node.props, &node.children, &child_ctx, self)?,
            "DataCell" => lumex_widget("DataCell", &node.props, &node.children, &child_ctx, self)?,

            // ── Images / Media ────────────────────────────────────────────────
            "NetworkImage" | "ImageNetwork" | "CachedNetworkImage" => map_lumex_image(node, ctx)?,
            "AssetImage" | "ImageAsset" => map_lumex_image(node, ctx)?,
            "FadeInImage" => lumex_widget("FadeInImage", &node.props, &node.children, &child_ctx, self)?,
            "SvgImage" => format!("{}SvgPicture.asset('{}')", indent, str_prop(&node.props, "src", "")),
            "LottieAnimation" => format!("{}Lottie.asset('{}')", indent, str_prop(&node.props, "src", "")),
            "VideoPlayer" => lumex_widget("VideoPlayer", &node.props, &node.children, &child_ctx, self)?,
            "AudioPlayer" => lumex_widget("Container", &node.props, &node.children, &child_ctx, self)?,
            "Camera" | "CameraPreview" => lumex_widget("CameraPreview", &node.props, &node.children, &child_ctx, self)?,
            "QRScanner" | "BarcodeScanner" => format!("{}QrCodeScanner(onDetect: (_) {{}})", indent),

            // ── Responsive / Adaptive ─────────────────────────────────────────
            "AdaptiveLayout" => lumex_widget("AdaptiveLayout", &node.props, &node.children, &child_ctx, self)?,
            "AdaptiveScaffold" => lumex_widget("AdaptiveScaffold", &node.props, &node.children, &child_ctx, self)?,
            "BreakpointBuilder" | "WindowSizeClassBuilder" | "LayoutBuilder" | "OrientationBuilder" => {
                lumex_widget("LayoutBuilder", &node.props, &node.children, &child_ctx, self)?
            }
            "ResponsiveGrid" => lumex_widget("GridView", &node.props, &node.children, &child_ctx, self)?,
            "MediaQuery" => lumex_widget("MediaQuery", &node.props, &node.children, &child_ctx, self)?,

            // ── State / Logic widgets ─────────────────────────────────────────
            "FutureBuilder" => lumex_widget("FutureBuilder", &node.props, &node.children, &child_ctx, self)?,
            "StreamBuilder" => lumex_widget("StreamBuilder", &node.props, &node.children, &child_ctx, self)?,
            "ValueListenableBuilder" => lumex_widget("ValueListenableBuilder", &node.props, &node.children, &child_ctx, self)?,
            "Builder" | "StatefulBuilder" => lumex_widget("Builder", &node.props, &node.children, &child_ctx, self)?,
            "TweenAnimationBuilder" => lumex_widget("TweenAnimationBuilder", &node.props, &node.children, &child_ctx, self)?,

            // ── Extended animation ────────────────────────────────────────────
            "AnimatedCrossFade" => lumex_widget("AnimatedCrossFade", &node.props, &node.children, &child_ctx, self)?,
            "AnimatedAlign" => lumex_widget("AnimatedAlign", &node.props, &node.children, &child_ctx, self)?,
            "AnimatedSize" => lumex_widget("AnimatedSize", &node.props, &node.children, &child_ctx, self)?,
            "FadeTransition" => lumex_widget("FadeTransition", &node.props, &node.children, &child_ctx, self)?,
            "ScaleTransition" => lumex_widget("ScaleTransition", &node.props, &node.children, &child_ctx, self)?,
            "SlideTransition" => lumex_widget("SlideTransition", &node.props, &node.children, &child_ctx, self)?,
            "RotationTransition" => lumex_widget("RotationTransition", &node.props, &node.children, &child_ctx, self)?,
            "SizeTransition" => lumex_widget("SizeTransition", &node.props, &node.children, &child_ctx, self)?,
            "DecoratedBox" => lumex_widget("DecoratedBox", &node.props, &node.children, &child_ctx, self)?,
            "Material" | "Ink" => lumex_widget("Material", &node.props, &node.children, &child_ctx, self)?,
            "InkResponse" => lumex_widget("InkResponse", &node.props, &node.children, &child_ctx, self)?,
            "Dismissible" => lumex_widget("Dismissible", &node.props, &node.children, &child_ctx, self)?,
            "Draggable" => lumex_widget("Draggable", &node.props, &node.children, &child_ctx, self)?,
            "DragTarget" => lumex_widget("DragTarget", &node.props, &node.children, &child_ctx, self)?,
            "InteractiveViewer" => lumex_widget("InteractiveViewer", &node.props, &node.children, &child_ctx, self)?,

            // ── Charts / Visualization — render as Container placeholder ──────
            "BarChart" | "LineChart" | "PieChart" | "DonutChart"
            | "ScatterChart" | "RadarChart" | "AreaChart" | "BubbleChart"
            | "Sparkline" | "Gauge" | "HeatMap" | "WaterfallChart"
            | "TreeMap" | "SankeyDiagram" => {
                format!("{}SizedBox(height: 240, child: Center(child: Text('Chart: {}')))", indent, node.widget_type)
            }

            // ── Maps ──────────────────────────────────────────────────────────
            "MapView" | "GoogleMap" | "OpenStreetMap" => {
                format!("{}SizedBox(height: 320, child: Center(child: Text('Map')))", indent)
            }

            // ── Platform / Hardware ───────────────────────────────────────────
            "WebView" => format!("{}WebViewWidget(controller: WebViewController())", indent),
            "AndroidView" | "PlatformView" | "NativeView" => {
                lumex_widget("AndroidView", &node.props, &node.children, &child_ctx, self)?
            }
            "BiometricAuth" | "NFCReader" | "BluetoothScanner"
            | "ARView" | "VRView" | "LocationPicker" => {
                format!("{}Container(/* {} — platform channel required */)", indent, node.widget_type)
            }

            // ── Foldable layout ────────────────────────────────────────────────
            "DualFoldLayout" | "DualScreenScaffold" | "TwoPaneView" if self.platform.is_foldable() => {
                map_dual_screen_scaffold(node, ctx, self)?
            }
            "TripleFoldLayout" | "TripleScreenScaffold" if self.platform == LumexPlatform::FoldableTriple => {
                map_triple_screen_scaffold(node, ctx, self)?
            }
            "DualFoldLayout" | "TwoPaneView" | "FoldableScaffold" => {
                // Non-foldable fallback: render as Row
                lumex_widget("Row", &node.props, &node.children, &child_ctx, self)?
            }
            "TwoPageLayout" => map_two_page_layout(node, ctx, self)?,
            "HingeAngleSensor" | "FoldStateObserver" | "DisplayFeature" => {
                format!("{}Container(/* {} — foldable API */)", indent, node.widget_type)
            }

            // ── Theme wrappers — passthrough ──────────────────────────────────
            "Theme" | "MaterialTheme" => lumex_widget("Theme", &node.props, &node.children, &child_ctx, self)?,
            "CupertinoTheme" => lumex_widget("CupertinoTheme", &node.props, &node.children, &child_ctx, self)?,

            _ => {
                // Universal passthrough: Lumex widget names = Lumex/Dart widget names.
                // Any widget not explicitly handled above is emitted directly as
                // the native widget of the same name. This covers all 677 spec
                // widgets plus any user-defined custom widgets.
                lumex_widget(node.widget_type.as_str(), &node.props, &node.children, &child_ctx, self)
                    .unwrap_or_else(|_| format!("{}const SizedBox.shrink() /* {} */", indent, node.widget_type))
            }
        };

        Ok(mapped)
    }
}

// ─── Windows Fluent UI Renderer ───────────────────────────────────────────────

pub struct WindowsFluentRenderer;

impl PlatformRenderer for WindowsFluentRenderer {
    fn platform(&self) -> &LumexPlatform {
        &LumexPlatform::Windows
    }

    fn supports_widget(&self, widget_type: &str) -> bool {
        // Map Fluent-specific + standard widgets
        matches!(
            widget_type,
            "FluentButton" | "FluentTextBox" | "FluentToggleSwitch"
            | "FluentSlider" | "FluentComboBox" | "FluentContentDialog"
            | "FluentNavigationView" | "FluentTabView" | "FluentInfoBar"
            | "FluentProgressBar" | "FluentProgressRing" | "FluentAcrylic"
            | "FluentMica" | "FluentReveal" | "FluentExpander"
            | "FluentCheckBox" | "FluentRadioButton" | "FluentNumberBox"
            | "Container" | "Row" | "Column" | "Stack" | "Text"
            | "ElevatedButton" | "FilledButton" | "TextButton" | "IconButton"
            | "TextField" | "Checkbox" | "Switch" | "Slider"
            | "Card" | "ListTile" | "Badge" | "CircularProgressIndicator"
            | "LinearProgressIndicator" | "AlertDialog" | "SnackBar"
            | "ListView" | "GridView"
        )
    }

    fn render(&self, root: &WidgetNode, ctx: &RenderContext) -> Result<RenderOutput, RenderError> {
        let code = format!(
            "<!-- WinUI 3 / Fluent UI XAML -->\n\
             <!-- Generated by Lumex Platform Renderer -->\n\
             <Window\n  xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\"\n\
               xmlns:x=\"http://schemas.microsoft.com/winfx/2006/xaml\">\n\
             {}\n\
             </Window>",
            self.map_widget(root, ctx)?
        );
        Ok(RenderOutput {
            platform: LumexPlatform::Windows,
            format: RenderFormat::WinUI3Xaml,
            content: code,
            assets: vec![],
            metadata: RenderMetadata {
                widget_count: count_widgets(root),
                depth: tree_depth(root),
                has_animations: has_animation_widgets(root),
                has_platform_specific: true,
                target_fps: ctx.target_fps,
                estimated_memory_kb: estimate_memory(root),
            },
        })
    }

    fn map_widget(&self, node: &WidgetNode, ctx: &RenderContext) -> Result<String, RenderError> {
        let indent = ctx.indent_str();
        let child_ctx = ctx.indent();

        let xaml = match node.widget_type.as_str() {
            // Fluent-specific
            "FluentButton" | "ElevatedButton" | "FilledButton" => {
                let content = str_prop(&node.props, "label", "Button");
                format!("{}<Button Content=\"{}\" />", indent, content)
            }
            "FluentTextBox" | "TextField" => {
                let ph = str_prop(&node.props, "placeholder", "");
                format!("{}<TextBox PlaceholderText=\"{}\" />", indent, ph)
            }
            "FluentToggleSwitch" | "Switch" => {
                let checked = bool_prop(&node.props, "value", false);
                format!("{}<ToggleSwitch IsOn=\"{}\" />", indent, checked)
            }
            "FluentCheckBox" | "Checkbox" => {
                let checked = bool_prop(&node.props, "value", false);
                format!("{}<CheckBox IsChecked=\"{}\" />", indent, checked)
            }
            "FluentSlider" | "Slider" => {
                let value = f32_prop(&node.props, "value", 0.0);
                let min = f32_prop(&node.props, "min", 0.0);
                let max = f32_prop(&node.props, "max", 100.0);
                format!("{}<Slider Value=\"{}\" Minimum=\"{}\" Maximum=\"{}\" />", indent, value, min, max)
            }
            "FluentProgressBar" | "LinearProgressIndicator" => {
                let value = node.props.get("value").and_then(|v| v.as_f64());
                if let Some(v) = value {
                    format!("{}<ProgressBar Value=\"{}\" Maximum=\"100\" />", indent, v)
                } else {
                    format!("{}<ProgressBar IsIndeterminate=\"True\" />", indent)
                }
            }
            "FluentProgressRing" | "CircularProgressIndicator" => {
                let value = node.props.get("value").and_then(|v| v.as_f64());
                if let Some(v) = value {
                    format!("{}<ProgressRing Value=\"{}\" Maximum=\"100\" />", indent, v)
                } else {
                    format!("{}<ProgressRing IsActive=\"True\" />", indent)
                }
            }
            "Text" => {
                let text = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                let attrs = xaml_color_attrs(&node.props);
                format!("{}<TextBlock Text=\"{}\"{}/>", indent, text, attrs)
            }
            "Card" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                let attrs = xaml_color_attrs(&node.props);
                format!("{}<Border CornerRadius=\"4\" Padding=\"12\"{}>\n{}\n{}</Border>",
                    indent, attrs, children, indent)
            }
            "FluentAcrylic" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Grid>\n{}{}<Grid.Background>\n{}{}{}<AcrylicBrush />\n{}{}</Grid.Background>\n{}</Grid>",
                    indent, children, indent, indent, indent, indent, indent, indent, indent)
            }
            "FluentMica" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Grid SystemBackdrop=\"MicaBackdrop\">\n{}\n{}</Grid>", indent, children, indent)
            }
            "FluentNavigationView" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<NavigationView>\n{}\n{}</NavigationView>", indent, children, indent)
            }
            "FluentContentDialog" | "AlertDialog" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}<ContentDialog Title=\"{}\" />", indent, title)
            }
            "FluentInfoBar" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}<InfoBar Title=\"{}\" IsOpen=\"True\" />", indent, title)
            }
            // ── Layout ────────────────────────────────────────────────────────
            "Row" | "Wrap" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                let attrs = xaml_color_attrs(&node.props);
                format!("{}<StackPanel Orientation=\"Horizontal\"{}>\n{}\n{}</StackPanel>", indent, attrs, children, indent)
            }
            "Column" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                let attrs = xaml_color_attrs(&node.props);
                format!("{}<StackPanel Orientation=\"Vertical\"{}>\n{}\n{}</StackPanel>", indent, attrs, children, indent)
            }
            "Stack" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                let attrs = xaml_color_attrs(&node.props);
                format!("{}<Grid{}>\n{}\n{}</Grid>", indent, attrs, children, indent)
            }
            "Container" | "Box" | "SizedBox" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                let attrs = xaml_color_attrs(&node.props);
                format!("{}<Border{}>\n{}\n{}</Border>", indent, attrs, children, indent)
            }
            "Spacer" => format!("{}<ColumnDefinition Width=\"*\" />", indent),
            "Expanded" | "Flexible" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<StackPanel>\n{}\n{}</StackPanel>", indent, children, indent)
            }
            "Center" | "Align" | "Padding" | "SafeArea" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Border Padding=\"8\">\n{}\n{}</Border>", indent, children, indent)
            }
            "Divider" => format!("{}<Separator />", indent),
            "VerticalDivider" => format!("{}<Separator Margin=\"4,0\" />", indent),

            // ── Typography ────────────────────────────────────────────────────
            "DisplayLarge" | "HeadlineLarge" | "Headline1" | "Headline2" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}<TextBlock Text=\"{}\" Style=\"{{StaticResource TitleTextBlockStyle}}\" />", indent, t)
            }
            "HeadlineMedium" | "HeadlineSmall" | "TitleLarge" | "Headline3" | "Headline4" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}<TextBlock Text=\"{}\" Style=\"{{StaticResource SubtitleTextBlockStyle}}\" />", indent, t)
            }
            "TitleMedium" | "TitleSmall" | "BodyLarge" | "Headline5" | "Headline6" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}<TextBlock Text=\"{}\" Style=\"{{StaticResource BodyStrongTextBlockStyle}}\" />", indent, t)
            }
            "Caption" | "LabelSmall" | "Overline" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}<TextBlock Text=\"{}\" Style=\"{{StaticResource CaptionTextBlockStyle}}\" />", indent, t)
            }
            "RichText" | "SelectableText" | "DefaultTextStyle" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}<TextBlock IsTextSelectionEnabled=\"True\" Text=\"{}\" />", indent, t)
            }

            // ── Buttons ───────────────────────────────────────────────────────
            "TextButton" | "OutlinedButton" => {
                let content = str_prop(&node.props, "label", str_prop(&node.props, "text", "Button"));
                format!("{}<Button Style=\"{{StaticResource AccentButtonStyle}}\" Content=\"{}\" />", indent, content)
            }
            "IconButton" => {
                let icon = str_prop(&node.props, "icon", "&#xE712;");
                format!("{}<AppBarButton Icon=\"{{FontIcon Glyph='{}'}}\" />", indent, icon)
            }
            "FloatingActionButton" | "ExtendedFAB" => {
                let label = str_prop(&node.props, "label", str_prop(&node.props, "text", ""));
                format!("{}<Button Style=\"{{StaticResource AccentButtonStyle}}\" CornerRadius=\"28\" Content=\"{}\" />", indent, label)
            }
            "DropdownButton" | "SegmentedButton" | "ToggleButtons" => {
                format!("{}<ComboBox />", indent)
            }
            "PopupMenuButton" | "MenuButton" => {
                format!("{}<MenuFlyoutItem />", indent)
            }

            // ── Inputs ────────────────────────────────────────────────────────
            "TextFormField" => format!("{}<TextBox />", indent),
            "SearchBar" | "SearchField" | "SearchAnchor" => {
                format!("{}<AutoSuggestBox />", indent)
            }
            "Autocomplete" => format!("{}<AutoSuggestBox />", indent),
            "RichEditor" => format!("{}<RichEditBox />", indent),
            "Radio" | "RadioListTile" | "RadioGroup" => {
                let checked = bool_prop(&node.props, "value", false);
                let title = str_prop(&node.props, "title", "");
                format!("{}<RadioButton IsChecked=\"{}\" Content=\"{}\" />", indent, checked, title)
            }
            "DatePicker" | "DateTimePicker" => format!("{}<CalendarDatePicker />", indent),
            "TimePicker" => format!("{}<TimePicker />", indent),
            "DateRangePicker" => format!("{}<CalendarView SelectionMode=\"Range\" />", indent),
            "ColorPicker" => format!("{}<ColorPicker />", indent),
            "PinInput" | "OtpInput" | "NumberInput" => format!("{}<NumberBox />", indent),
            "RatingBar" => {
                let count = node.props.get("itemCount").and_then(|v| v.as_u64()).unwrap_or(5);
                format!("{}<RatingControl MaxRating=\"{}\" />", indent, count)
            }
            "SignaturePad" => format!("{}<InkCanvas />", indent),
            "FilePicker" | "ImagePicker" => format!("{}<Button Content=\"Browse\" />", indent),
            "Form" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<StackPanel>\n{}\n{}</StackPanel>", indent, children, indent)
            }

            // ── Navigation ────────────────────────────────────────────────────
            "Scaffold" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Grid>\n{}\n{}</Grid>", indent, children, indent)
            }
            "AppBar" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}<NavigationView Header=\"{}\" />", indent, title)
            }
            "BottomAppBar" | "BottomNavigationBar" | "NavigationBar" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<CommandBar>\n{}\n{}</CommandBar>", indent, children, indent)
            }
            "NavigationRail" | "NavigationDrawer" | "Drawer" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<NavigationView>\n{}\n{}</NavigationView>", indent, children, indent)
            }
            "TabBar" | "TabBarView" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<FluentTabView::TabView>\n{}\n{}</FluentTabView::TabView>", indent, children, indent)
            }
            "Tab" => {
                let text = str_prop(&node.props, "text", "Tab");
                format!("{}<TabViewItem Header=\"{}\" />", indent, text)
            }

            // ── Scroll ────────────────────────────────────────────────────────
            "ListView" | "ReorderableListView" | "AnimatedList" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<ListView>\n{}\n{}</ListView>", indent, children, indent)
            }
            "GridView" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<GridView>\n{}\n{}</GridView>", indent, children, indent)
            }
            "SingleChildScrollView" | "CustomScrollView" | "NestedScrollView" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<ScrollViewer>\n{}\n{}</ScrollViewer>", indent, children, indent)
            }
            "PageView" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<FlipView>\n{}\n{}</FlipView>", indent, children, indent)
            }

            // ── Overlays / Dialogs ────────────────────────────────────────────
            "SimpleDialog" | "Dialog" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}<ContentDialog Title=\"{}\" />", indent, title)
            }
            "BottomSheet" | "ModalBottomSheet" | "PersistentBottomSheet" => {
                format!("{}<ContentDialog />", indent)
            }
            "SnackBar" | "Snackbar" => {
                let msg = str_prop(&node.props, "content", str_prop(&node.props, "message", ""));
                format!("{}<InfoBar Message=\"{}\" IsOpen=\"True\" Severity=\"Informational\" />", indent, msg)
            }
            "Tooltip" => {
                let msg = str_prop(&node.props, "message", "");
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<ToolTipService.ToolTip>\n{}<ToolTip Content=\"{}\" />\n{}</ToolTipService.ToolTip>\n{}", indent, indent, msg, indent, children)
            }
            "Banner" | "MaterialBanner" => {
                let msg = str_prop(&node.props, "content", "");
                format!("{}<InfoBar Message=\"{}\" IsOpen=\"True\" />", indent, msg)
            }

            // ── Indicators ────────────────────────────────────────────────────
            "CircularProgressIndicator" | "CupertinoActivityIndicator" | "LoadingIndicator" => {
                format!("{}<ProgressRing IsActive=\"True\" />", indent)
            }
            "RefreshIndicator" | "Shimmer" | "Skeleton" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<ProgressRing />\n{}", indent, children)
            }

            // ── Data display ──────────────────────────────────────────────────
            "ListTile" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}<ListViewItem Content=\"{}\" />", indent, title)
            }
            "ExpansionTile" | "ExpansionPanel" | "ExpansionPanelList" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Expander>\n{}\n{}</Expander>", indent, children, indent)
            }
            "Chip" | "ActionChip" | "FilterChip" | "InputChip" | "ChoiceChip" => {
                let label = str_prop(&node.props, "label", str_prop(&node.props, "text", ""));
                format!("{}<Button CornerRadius=\"16\" Content=\"{}\" />", indent, label)
            }
            "Avatar" | "CircleAvatar" => {
                let text = str_prop(&node.props, "text", "");
                format!("{}<PersonPicture DisplayName=\"{}\" />", indent, text)
            }
            "Badge" | "BadgeCount" => {
                format!("{}<InfoBadge />", indent)
            }
            "DataTable" | "Table" | "PaginatedDataTable" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<ListView>\n{}\n{}</ListView>", indent, children, indent)
            }

            // ── Images / Media ────────────────────────────────────────────────
            "Image" | "NetworkImage" | "AssetImage" | "CachedNetworkImage" | "FadeInImage" => {
                let src = str_prop(&node.props, "src", "");
                format!("{}<Image Source=\"{}\" />", indent, src)
            }
            "Icon" => {
                let raw = str_prop(&node.props, "icon",
                    &str_prop(&node.props, "name", "Icons.info"));
                return Ok(icon_to_xaml(raw, &node.props, &indent));
            }
            "VideoPlayer" => format!("{}<MediaPlayerElement />", indent),
            "WebView" => format!("{}<WebView2 />", indent),
            "Camera" | "CameraPreview" => format!("{}<CaptureElement />", indent),

            // ── Foldable ──────────────────────────────────────────────────────
            "DualFoldLayout" | "TwoPaneView" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<TwoPaneView>\n{}\n{}</TwoPaneView>", indent, children, indent)
            }
            "TripleFoldLayout" | "FoldableScaffold" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Grid>\n{}\n{}</Grid>", indent, children, indent)
            }

            // ── Responsive / Adaptive ─────────────────────────────────────────
            "AdaptiveLayout" | "AdaptiveScaffold" | "BreakpointBuilder" | "ResponsiveGrid" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Grid>\n{}\n{}</Grid>", indent, children, indent)
            }

            // ── Animation ─────────────────────────────────────────────────────
            "AnimatedContainer" | "AnimatedOpacity" | "AnimatedSwitcher"
            | "Hero" | "FadeTransition" | "ScaleTransition" => {
                let children = render_children_xaml(&node.children, &child_ctx, self)?;
                format!("{}<Border>\n{}\n{}</Border>", indent, children, indent)
            }

            // ── Fallback: map any remaining widget to its closest XAML analog ─
            _ => {
                if node.children.is_empty() {
                    let text = str_prop(&node.props, "text", str_prop(&node.props, "data", &node.widget_type));
                    format!("{}<TextBlock Text=\"{}\" />", indent, text)
                } else {
                    let children = render_children_xaml(&node.children, &child_ctx, self)?;
                    format!("{}<StackPanel>\n{}\n{}</StackPanel>", indent, children, indent)
                }
            }
        };

        Ok(xaml)
    }
}

// ─── HarmonyOS ArkTS Renderer ────────────────────────────────────────────────

pub struct HarmonyRenderer;

impl PlatformRenderer for HarmonyRenderer {
    fn platform(&self) -> &LumexPlatform {
        &LumexPlatform::HarmonyOS
    }

    fn supports_widget(&self, _: &str) -> bool { true }

    fn render(&self, root: &WidgetNode, ctx: &RenderContext) -> Result<RenderOutput, RenderError> {
        let code = format!(
            "// ArkTS — Generated by Lumex Platform Renderer\n\
             @Entry\n@Component\nstruct LumexRoot {{\n  build() {{\n{}\n  }}\n}}",
            self.map_widget(root, &ctx.indent().indent())?
        );
        Ok(RenderOutput {
            platform: LumexPlatform::HarmonyOS,
            format: RenderFormat::ArkTS,
            content: code,
            assets: vec![],
            metadata: RenderMetadata {
                widget_count: count_widgets(root),
                depth: tree_depth(root),
                has_animations: has_animation_widgets(root),
                has_platform_specific: true,
                target_fps: ctx.target_fps,
                estimated_memory_kb: estimate_memory(root),
            },
        })
    }

    fn map_widget(&self, node: &WidgetNode, ctx: &RenderContext) -> Result<String, RenderError> {
        let indent = ctx.indent_str();
        let child_ctx = ctx.indent();

        let arkts = match node.widget_type.as_str() {
            "Text" => {
                let text = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                let mods = arkts_color_modifiers(&node.props, &indent);
                format!("{}Text('{}'{})", indent, text, mods)
            }
            "HarmonyButton" | "ElevatedButton" | "FilledButton" => {
                let label = str_prop(&node.props, "label", "Button");
                let mods = arkts_color_modifiers(&node.props, &indent);
                format!("{}Button('{}'{})", indent, label, mods)
            }
            "HarmonyTextInput" | "TextField" => {
                let ph = str_prop(&node.props, "placeholder", "");
                format!("{}TextInput({{ placeholder: '{}' }})", indent, ph)
            }
            "HarmonyToggle" | "Switch" => {
                let value = bool_prop(&node.props, "value", false);
                format!("{}Toggle({{ type: ToggleType.Switch, isOn: {} }})", indent, value)
            }
            "HarmonyList" | "ListView" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}List() {{\n{}\n{}}}", indent, children, indent)
            }
            "Row" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                let mods = arkts_color_modifiers(&node.props, &indent);
                format!("{}Row() {{\n{}\n{}}}{}", indent, children, indent, mods)
            }
            "Column" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                let mods = arkts_color_modifiers(&node.props, &indent);
                format!("{}Column() {{\n{}\n{}}}{}", indent, children, indent, mods)
            }
            "Container" | "Card" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                let mods = arkts_color_modifiers(&node.props, &indent);
                format!("{}Column() {{\n{}\n{}}}{}", indent, children, indent, mods)
            }
            "HarmonyProgress" | "LinearProgressIndicator" => {
                let value = f32_prop(&node.props, "value", 0.0);
                let total = f32_prop(&node.props, "total", 100.0);
                format!("{}Progress({{ value: {}, total: {} }})", indent, value, total)
            }
            "CircularProgressIndicator" | "CupertinoActivityIndicator" | "LoadingIndicator" => {
                format!("{}LoadingProgress()", indent)
            }
            "HarmonyImage" | "Image" | "NetworkImage" | "AssetImage" | "CachedNetworkImage" => {
                let src = str_prop(&node.props, "src", "");
                format!("{}Image('{}')", indent, src)
            }
            "Icon" => {
                let raw = str_prop(&node.props, "icon",
                    &str_prop(&node.props, "name", "Icons.info"));
                return Ok(icon_to_arkts(raw, &node.props, &indent));
            }

            // ── Typography ────────────────────────────────────────────────────
            "DisplayLarge" | "HeadlineLarge" | "Headline1" | "Headline2" | "Headline3" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}Text('{}')\n{indent}  .fontSize(28)\n{indent}  .fontWeight(FontWeight.Bold)", indent, t, indent = indent)
            }
            "TitleLarge" | "TitleMedium" | "HeadlineMedium" | "HeadlineSmall" | "Headline4" | "Headline5" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}Text('{}')\n{indent}  .fontSize(20)\n{indent}  .fontWeight(FontWeight.Medium)", indent, t, indent = indent)
            }
            "Caption" | "LabelSmall" | "Overline" | "BodySmall" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}Text('{}')\n{indent}  .fontSize(12)\n{indent}  .fontColor('#999')", indent, t, indent = indent)
            }
            "RichText" | "SelectableText" => {
                let t = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("{}Text('{}')", indent, t)
            }

            // ── Buttons ───────────────────────────────────────────────────────
            "Button" | "ElevatedButton" | "FilledButton" | "FilledTonalButton" => {
                let label = str_prop(&node.props, "label", str_prop(&node.props, "text", "Button"));
                format!("{}Button('{}')\n{indent}  .type(ButtonType.Normal)", indent, label, indent = indent)
            }
            "TextButton" | "OutlinedButton" => {
                let label = str_prop(&node.props, "label", str_prop(&node.props, "text", ""));
                format!("{}Button('{}')\n{indent}  .type(ButtonType.Capsule)", indent, label, indent = indent)
            }
            "IconButton" => {
                format!("{}ImageAnimator()", indent)
            }
            "FloatingActionButton" | "ExtendedFAB" => {
                let label = str_prop(&node.props, "label", "");
                format!("{}Button('{}')\n{indent}  .type(ButtonType.Circle)", indent, label, indent = indent)
            }
            "DropdownButton" | "SegmentedButton" => {
                format!("{}Select([])", indent)
            }

            // ── Inputs ────────────────────────────────────────────────────────
            "TextField" | "TextFormField" | "SearchField" => {
                let ph = str_prop(&node.props, "placeholder", str_prop(&node.props, "hintText", ""));
                format!("{}TextInput({{ placeholder: '{}' }})", indent, ph)
            }
            "RichEditor" => {
                format!("{}RichText()", indent)
            }
            "SearchBar" | "SearchAnchor" => {
                format!("{}Search({{ placeholder: 'Search...' }})", indent)
            }
            "Checkbox" | "CheckboxListTile" => {
                let checked = bool_prop(&node.props, "value", false);
                let title = str_prop(&node.props, "title", "");
                format!("{}Checkbox({{ select: {} }})\n{indent}  Text('{}')", indent, checked, title, indent = indent)
            }
            "Radio" | "RadioListTile" => {
                let checked = bool_prop(&node.props, "value", false);
                format!("{}Radio({{ value: {}, group: '' }})", indent, checked)
            }
            "Slider" | "CupertinoSlider" => {
                let value = f32_prop(&node.props, "value", 0.0);
                let min = f32_prop(&node.props, "min", 0.0);
                let max = f32_prop(&node.props, "max", 100.0);
                format!("{}Slider({})\n{indent}  .min({})\n{indent}  .max({})", indent, value, min, max, indent = indent)
            }
            "RangeSlider" => format!("{}Slider(0)", indent),
            "DatePicker" | "DateTimePicker" | "CupertinoDatePicker" => {
                format!("{}DatePicker()", indent)
            }
            "TimePicker" | "CupertinoTimerPicker" => {
                format!("{}TimePicker()", indent)
            }
            "RatingBar" => {
                let count = node.props.get("itemCount").and_then(|v| v.as_u64()).unwrap_or(5);
                format!("{}Rating({{ stars: {} }})", indent, count)
            }
            "ColorPicker" => format!("{}ColorPicker()", indent),

            // ── Navigation ────────────────────────────────────────────────────
            "Scaffold" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Navigation() {{\n{}\n{}}}", indent, children, indent)
            }
            "AppBar" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}NavRouter() {{ Text('{}') }}", indent, title)
            }
            "BottomNavigationBar" | "NavigationBar" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Tabs() {{\n{}\n{}}}", indent, children, indent)
            }
            "NavigationRail" | "NavigationDrawer" | "Drawer" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}SideBarContainer() {{\n{}\n{}}}", indent, children, indent)
            }
            "TabBar" | "TabBarView" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Tabs() {{\n{}\n{}}}", indent, children, indent)
            }
            "Tab" => {
                let text = str_prop(&node.props, "text", "");
                format!("{}TabContent() {{ Text('{}') }}", indent, text)
            }

            // ── Scroll ────────────────────────────────────────────────────────
            "SingleChildScrollView" | "CustomScrollView" | "NestedScrollView" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Scroll() {{\n{}\n{}}}", indent, children, indent)
            }
            "GridView" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Grid() {{\n{}\n{}}}", indent, children, indent)
            }
            "PageView" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Swiper() {{\n{}\n{}}}", indent, children, indent)
            }
            "ReorderableListView" | "AnimatedList" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}List() {{\n{}\n{}}}", indent, children, indent)
            }

            // ── Overlays ──────────────────────────────────────────────────────
            "AlertDialog" | "Dialog" | "SimpleDialog" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}/* showDialog: */ Text('{}')", indent, title)
            }
            "BottomSheet" | "ModalBottomSheet" => {
                format!("{}/* showBottomSheet */ Column() {{}}", indent)
            }
            "SnackBar" | "Snackbar" => {
                let msg = str_prop(&node.props, "content", str_prop(&node.props, "message", ""));
                format!("{}promptAction.showToast({{ message: '{}' }})", indent, msg)
            }
            "Tooltip" => {
                let msg = str_prop(&node.props, "message", "");
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Column() {{\n{}\n{}}}\n{indent}.bindPopup(false, {{ message: '{}' }})", indent, children, indent, msg, indent = indent)
            }
            "Banner" | "MaterialBanner" => {
                let msg = str_prop(&node.props, "content", "");
                format!("{}Banner({{ message: '{}' }})", indent, msg)
            }

            // ── Data display ──────────────────────────────────────────────────
            "ListTile" => {
                let title = str_prop(&node.props, "title", "");
                format!("{}ListItem() {{ Text('{}') }}", indent, title)
            }
            "ExpansionTile" | "ExpansionPanel" | "ExpansionPanelList" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}ListItemGroup({{ header: 'Section' }}) {{\n{}\n{}}}", indent, children, indent)
            }
            "Chip" | "ActionChip" | "FilterChip" | "InputChip" | "ChoiceChip" => {
                let label = str_prop(&node.props, "label", str_prop(&node.props, "text", ""));
                format!("{}Button('{}')\n{indent}  .borderRadius(16)", indent, label, indent = indent)
            }
            "Avatar" | "CircleAvatar" => {
                let text = str_prop(&node.props, "text", "A");
                format!("{}Text('{}')\n{indent}  .width(40)\n{indent}  .height(40)\n{indent}  .borderRadius(20)\n{indent}  .backgroundColor('#6750A4')\n{indent}  .textAlign(TextAlign.Center)", indent, text, indent = indent)
            }
            "Badge" | "BadgeCount" => {
                let count = str_prop(&node.props, "count", "0");
                format!("{}Badge({{ count: {} }})", indent, count)
            }
            "DataTable" | "Table" | "PaginatedDataTable" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}List() {{\n{}\n{}}}", indent, children, indent)
            }

            // ── Foldable ──────────────────────────────────────────────────────
            "DualFoldLayout" | "TwoPaneView" | "FoldableScaffold" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}FoldSplitContainer() {{\n{}\n{}}}", indent, children, indent)
            }
            "TripleFoldLayout" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Row() {{\n{}\n{}}}", indent, children, indent)
            }

            // ── Responsive / Adaptive ─────────────────────────────────────────
            "AdaptiveLayout" | "AdaptiveScaffold" | "BreakpointBuilder" | "ResponsiveGrid" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}GridRow() {{\n{}\n{}}}", indent, children, indent)
            }

            // ── Media ─────────────────────────────────────────────────────────
            "VideoPlayer" => format!("{}Video({{ src: '' }})", indent),
            "AudioPlayer" => format!("{}/* Audio player */\nColumn() {{}}", indent),
            "Camera" | "CameraPreview" => format!("{}/* Camera preview */ Column() {{}}", indent),
            "WebView" => format!("{}Web({{ src: 'about:blank' }})", indent),
            "BiometricAuth" | "NFCReader" | "BluetoothScanner" => {
                format!("{}/* {} — requires platform permission */\nColumn() {{}}", indent, node.widget_type)
            }

            // ── Animation ─────────────────────────────────────────────────────
            "AnimatedContainer" | "AnimatedOpacity" | "Hero" | "AnimatedSwitcher" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Column() {{\n{}\n{}}}\n{indent}  .animation({{ duration: 300, curve: Curve.EaseInOut }})", indent, children, indent, indent = indent)
            }
            "FadeTransition" | "ScaleTransition" | "SlideTransition" => {
                let children = render_children_arkts(&node.children, &child_ctx, self)?;
                format!("{}Column() {{\n{}\n{}}}\n{indent}  .transition(TransitionEffect.OPACITY)", indent, children, indent, indent = indent)
            }

            // ── Fallback ──────────────────────────────────────────────────────
            _ => {
                let mods = arkts_color_modifiers(&node.props, &indent);
                if node.children.is_empty() {
                    let text = str_prop(&node.props, "text", str_prop(&node.props, "data", &node.widget_type));
                    format!("{}Text('{}'{})", indent, text.replace('\'', "\\'"), mods)
                } else {
                    let children = render_children_arkts(&node.children, &child_ctx, self)?;
                    format!("{}Column() {{\n{}\n{}}}{}", indent, children, indent, mods)
                }
            }
        };
        Ok(arkts)
    }
}

// ─── Embedded LVGL Renderer ───────────────────────────────────────────────────

pub struct EmbeddedRenderer;

impl PlatformRenderer for EmbeddedRenderer {
    fn platform(&self) -> &LumexPlatform {
        &LumexPlatform::Embedded
    }

    fn supports_widget(&self, _: &str) -> bool { true }

    fn render(&self, root: &WidgetNode, ctx: &RenderContext) -> Result<RenderOutput, RenderError> {
        let code = format!(
            "/* LVGL C — Generated by Lumex Platform Renderer */\n\
             #include \"lvgl/lvgl.h\"\n\n\
             void lumex_ui_init(void) {{\n\
             \tlv_obj_t *screen = lv_scr_act();\n\
             {}\n\
             }}",
            self.map_widget(root, &ctx.indent())?
        );
        Ok(RenderOutput {
            platform: LumexPlatform::Embedded,
            format: RenderFormat::LvglC,
            content: code,
            assets: vec![],
            metadata: RenderMetadata {
                widget_count: count_widgets(root),
                depth: tree_depth(root),
                has_animations: false,
                has_platform_specific: true,
                target_fps: ctx.target_fps.min(30),
                estimated_memory_kb: estimate_memory(root) / 4,
            },
        })
    }

    fn map_widget(&self, node: &WidgetNode, ctx: &RenderContext) -> Result<String, RenderError> {
        let indent = ctx.indent_str();

        let c_code = match node.widget_type.as_str() {
            "EmbeddedLabel" | "Text" => {
                let text = str_prop(&node.props, "text", str_prop(&node.props, "data", ""));
                let styles = lvgl_style_calls(&node.props, "label");
                format!("\t{{\n\t\tlv_obj_t *label = lv_label_create(screen);\n\t\tlv_label_set_text(label, \"{}\");\n{}\t}}", text, styles)
            }
            "EmbeddedButton" | "ElevatedButton" | "FilledButton" => {
                let label = str_prop(&node.props, "label", "");
                let styles = lvgl_style_calls(&node.props, "btn");
                format!("\t{{\n\t\tlv_obj_t *btn = lv_btn_create(screen);\n\t\tlv_obj_t *lbl = lv_label_create(btn);\n\t\tlv_label_set_text(lbl, \"{}\");\n{}\t}}", label, styles)
            }
            "EmbeddedProgressBar" | "LinearProgressIndicator" => {
                let value = f32_prop(&node.props, "value", 0.0) as i32;
                format!("\t{{\n\t\tlv_obj_t *bar = lv_bar_create(screen);\n\t\tlv_bar_set_value(bar, {}, LV_ANIM_OFF);\n\t}}", value)
            }
            "EmbeddedSwitch" | "Switch" => {
                let checked = bool_prop(&node.props, "value", false);
                format!("\t{{\n\t\tlv_obj_t *sw = lv_switch_create(screen);\n\t\tif ({}) lv_obj_add_state(sw, LV_STATE_CHECKED);\n\t}}", checked)
            }
            "EmbeddedCheckbox" | "Checkbox" => {
                let checked = bool_prop(&node.props, "value", false);
                format!("\t{{\n\t\tlv_obj_t *cb = lv_checkbox_create(screen);\n\t\tif ({}) lv_obj_add_state(cb, LV_STATE_CHECKED);\n\t}}", checked)
            }
            "EmbeddedSlider" | "Slider" => {
                let value = f32_prop(&node.props, "value", 0.0) as i32;
                let min = f32_prop(&node.props, "min", 0.0) as i32;
                let max = f32_prop(&node.props, "max", 100.0) as i32;
                format!("\t{{\n\t\tlv_obj_t *sld = lv_slider_create(screen);\n\t\tlv_slider_set_range(sld, {}, {});\n\t\tlv_slider_set_value(sld, {}, LV_ANIM_OFF);\n\t}}", min, max, value)
            }
            "EmbeddedImage" | "Image" | "ImageAsset" | "AssetImage" | "NetworkImage" => {
                let src = str_prop(&node.props, "src", "");
                format!("\t{{\n\t\tlv_obj_t *img = lv_img_create(screen);\n\t\tlv_img_set_src(img, &{});\n\t}}", src.replace(['/', '.', '-'], "_"))
            }

            // ── Typography ────────────────────────────────────────────────────
            "DisplayLarge" | "HeadlineLarge" | "TitleLarge" | "Headline1" | "Headline2" | "Headline3" => {
                let text = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("\t{{\n\t\tlv_obj_t *lbl = lv_label_create(screen);\n\t\tlv_label_set_text(lbl, \"{}\");\n\t\tlv_obj_set_style_text_font(lbl, &lv_font_montserrat_24, 0);\n\t}}", text)
            }
            "RichText" | "SelectableText" => {
                let text = str_prop(&node.props, "data", str_prop(&node.props, "text", ""));
                format!("\t{{\n\t\tlv_obj_t *lbl = lv_label_create(screen);\n\t\tlv_label_set_text(lbl, \"{}\");\n\t}}", text)
            }

            // ── Buttons ───────────────────────────────────────────────────────
            "Button" | "ElevatedButton" | "FilledButton" | "TextButton" | "OutlinedButton" => {
                let label = str_prop(&node.props, "label", str_prop(&node.props, "text", ""));
                format!("\t{{\n\t\tlv_obj_t *btn = lv_btn_create(screen);\n\t\tlv_obj_t *lbl = lv_label_create(btn);\n\t\tlv_label_set_text(lbl, \"{}\");\n\t}}", label)
            }
            "IconButton" | "FloatingActionButton" => {
                format!("\t{{\n\t\tlv_obj_t *btn = lv_btn_create(screen);\n\t\tlv_obj_set_size(btn, 56, 56);\n\t\tlv_obj_set_style_radius(btn, LV_RADIUS_CIRCLE, 0);\n\t}}")
            }
            "DropdownButton" | "SegmentedButton" | "ToggleButtons" => {
                format!("\t{{\n\t\tlv_obj_t *dd = lv_dropdown_create(screen);\n\t\tlv_dropdown_set_options(dd, \"Option 1\\nOption 2\");\n\t}}")
            }

            // ── Inputs ────────────────────────────────────────────────────────
            "TextField" | "TextFormField" | "SearchBar" | "SearchField" | "RichEditor" | "PinInput" | "OtpInput" => {
                let ph = str_prop(&node.props, "placeholder", str_prop(&node.props, "hintText", ""));
                format!("\t{{\n\t\tlv_obj_t *ta = lv_textarea_create(screen);\n\t\tlv_textarea_set_placeholder_text(ta, \"{}\");\n\t}}", ph)
            }
            "NumberInput" | "QuantityStepper" => {
                let value = f32_prop(&node.props, "value", 0.0) as i32;
                format!("\t{{\n\t\tlv_obj_t *spin = lv_spinbox_create(screen);\n\t\tlv_spinbox_set_value(spin, {});\n\t}}", value)
            }
            "RangeSlider" => {
                format!("\t{{\n\t\tlv_obj_t *sld = lv_slider_create(screen);\n\t\tlv_slider_set_mode(sld, LV_SLIDER_MODE_RANGE);\n\t}}")
            }
            "ColorPicker" => {
                format!("\t{{\n\t\tlv_obj_t *cp = lv_colorwheel_create(screen, true);\n\t}}")
            }
            "RatingBar" => {
                let count = node.props.get("itemCount").and_then(|v| v.as_u64()).unwrap_or(5);
                format!("\t{{\n\t\t/* Rating: {} stars */\n\t\tlv_obj_t *row = lv_obj_create(screen);\n\t}}", count)
            }

            // ── Layout ────────────────────────────────────────────────────────
            "Column" | "Row" | "Wrap" | "Stack" | "Container" | "Box" | "Card" | "Scaffold" => {
                format!("\t{{\n\t\tlv_obj_t *cont = lv_obj_create(screen);\n\t\tlv_obj_set_size(cont, LV_PCT(100), LV_PCT(100));\n\t}}")
            }
            "Spacer" | "Divider" | "VerticalDivider" => {
                format!("\t{{ /* spacer/divider */ }}")
            }
            "SizedBox" => {
                let w = node.props.get("width").and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
                let h = node.props.get("height").and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
                format!("\t{{\n\t\tlv_obj_t *box = lv_obj_create(screen);\n\t\tlv_obj_set_size(box, {}, {});\n\t}}", w, h)
            }

            // ── Scroll ────────────────────────────────────────────────────────
            "ListView" | "GridView" | "SingleChildScrollView" | "CustomScrollView" | "PageView" => {
                format!("\t{{\n\t\tlv_obj_t *list = lv_list_create(screen);\n\t\tlv_obj_set_size(list, LV_PCT(100), LV_PCT(100));\n\t}}")
            }

            // ── Navigation ────────────────────────────────────────────────────
            "AppBar" => {
                let title = str_prop(&node.props, "title", "");
                format!("\t{{\n\t\t/* AppBar */\n\t\tlv_obj_t *bar = lv_obj_create(screen);\n\t\tlv_obj_t *lbl = lv_label_create(bar);\n\t\tlv_label_set_text(lbl, \"{}\");\n\t}}", title)
            }
            "BottomNavigationBar" | "NavigationBar" | "TabBar" => {
                format!("\t{{\n\t\tlv_obj_t *tabview = lv_tabview_create(screen, LV_DIR_BOTTOM, 48);\n\t}}")
            }

            // ── Overlays ──────────────────────────────────────────────────────
            "AlertDialog" | "Dialog" | "SimpleDialog" => {
                let title = str_prop(&node.props, "title", "Alert");
                format!("\t{{\n\t\tlv_obj_t *mbox = lv_msgbox_create(NULL, \"{}\", \"\", NULL, true);\n\t}}", title)
            }
            "SnackBar" | "Snackbar" => {
                let msg = str_prop(&node.props, "content", str_prop(&node.props, "message", ""));
                format!("\t{{\n\t\t/* Snackbar */\n\t\tlv_obj_t *lbl = lv_label_create(screen);\n\t\tlv_label_set_text(lbl, \"{}\");\n\t}}", msg)
            }
            "Tooltip" => {
                format!("\t{{ /* Tooltip: use lv_obj_add_flag(obj, LV_OBJ_FLAG_IGNORE_LAYOUT) */ }}")
            }

            // ── Indicators ────────────────────────────────────────────────────
            "CircularProgressIndicator" | "CupertinoActivityIndicator" | "LoadingIndicator" => {
                format!("\t{{\n\t\tlv_obj_t *spin = lv_spinner_create(screen, 1000, 60);\n\t}}")
            }
            "RefreshIndicator" | "Shimmer" | "Skeleton" => {
                format!("\t{{\n\t\tlv_obj_t *bar = lv_bar_create(screen);\n\t\tlv_bar_set_value(bar, 0, LV_ANIM_ON);\n\t}}")
            }

            // ── Data display ──────────────────────────────────────────────────
            "ListTile" => {
                let title = str_prop(&node.props, "title", "");
                format!("\t{{\n\t\tlv_obj_t *btn = lv_list_add_btn(screen, NULL, \"{}\");\n\t}}", title)
            }
            "Chip" | "ActionChip" | "FilterChip" | "InputChip" | "ChoiceChip" => {
                let label = str_prop(&node.props, "label", str_prop(&node.props, "text", ""));
                format!("\t{{\n\t\tlv_obj_t *btn = lv_btn_create(screen);\n\t\tlv_obj_t *lbl = lv_label_create(btn);\n\t\tlv_label_set_text(lbl, \"{}\");\n\t}}", label)
            }
            "Avatar" | "CircleAvatar" => {
                format!("\t{{\n\t\tlv_obj_t *img = lv_img_create(screen);\n\t\tlv_obj_set_size(img, 40, 40);\n\t\tlv_obj_set_style_radius(img, LV_RADIUS_CIRCLE, 0);\n\t}}")
            }

            // ── Foldable: not meaningful on embedded, render as column ─────────
            "DualFoldLayout" | "TripleFoldLayout" | "TwoPaneView" | "FoldableScaffold" => {
                format!("\t{{\n\t\tlv_obj_t *cont = lv_obj_create(screen);\n\t\tlv_obj_set_flex_flow(cont, LV_FLEX_FLOW_ROW);\n\t}}")
            }

            "Icon" => {
                // LVGL: render icon label using LV_SYMBOL or a Unicode codepoint
                let raw = str_prop(&node.props, "icon",
                    &str_prop(&node.props, "name", "Icons.info"));
                let clean = raw.trim_start_matches("Icons.");
                let sym = match clean {
                    "home" => "LV_SYMBOL_HOME", "settings" => "LV_SYMBOL_SETTINGS",
                    "battery_full" | "battery" => "LV_SYMBOL_BATTERY_FULL",
                    "wifi" => "LV_SYMBOL_WIFI", "bluetooth" => "LV_SYMBOL_BLUETOOTH",
                    "volume_up" | "volume_on" => "LV_SYMBOL_VOLUME_MAX",
                    "volume_off" | "mute" => "LV_SYMBOL_MUTE",
                    "arrow_back" | "chevron_left" => "LV_SYMBOL_LEFT",
                    "arrow_forward" | "chevron_right" => "LV_SYMBOL_RIGHT",
                    "arrow_upward" => "LV_SYMBOL_UP", "arrow_downward" => "LV_SYMBOL_DOWN",
                    "close" | "clear" => "LV_SYMBOL_CLOSE",
                    "check" | "done" => "LV_SYMBOL_OK",
                    "add" | "plus" => "LV_SYMBOL_PLUS", "remove" => "LV_SYMBOL_MINUS",
                    "edit" => "LV_SYMBOL_EDIT", "save" => "LV_SYMBOL_SAVE",
                    "delete" | "delete_outline" => "LV_SYMBOL_TRASH",
                    "play_arrow" | "play_circle" => "LV_SYMBOL_PLAY",
                    "pause" => "LV_SYMBOL_PAUSE", "stop" => "LV_SYMBOL_STOP",
                    "skip_next" => "LV_SYMBOL_NEXT", "skip_previous" => "LV_SYMBOL_PREV",
                    "file_download" | "download" => "LV_SYMBOL_DOWNLOAD",
                    "file_upload" | "upload" => "LV_SYMBOL_UPLOAD",
                    "refresh" => "LV_SYMBOL_REFRESH",
                    "person" | "account_circle" => "LV_SYMBOL_USER",
                    "notifications" | "notification_important" => "LV_SYMBOL_BELL",
                    "lock" | "lock_outline" => "LV_SYMBOL_LOCK",
                    "lock_open" | "lock_open_outline" => "LV_SYMBOL_UNLOCK",
                    "search" => "LV_SYMBOL_SEARCH", "image" | "photo" => "LV_SYMBOL_IMAGE",
                    "folder" | "folder_open" => "LV_SYMBOL_DIRECTORY",
                    "library_music" | "music_note" => "LV_SYMBOL_AUDIO",
                    "videocam" | "video_camera_front" => "LV_SYMBOL_VIDEO",
                    "call" | "phone" => "LV_SYMBOL_CALL", "mail" => "LV_SYMBOL_ENVELOPE",
                    "sd_card" | "storage" => "LV_SYMBOL_SD_CARD",
                    "usb" => "LV_SYMBOL_USB", "power" | "power_settings_new" => "LV_SYMBOL_POWER",
                    _ => "LV_SYMBOL_DUMMY",
                };
                let styles = lvgl_style_calls(&node.props, "icon_lbl");
                format!("\t{{\n\t\tlv_obj_t *icon_lbl = lv_label_create(screen);\n\t\tlv_label_set_text(icon_lbl, {});\n{}\t}}",
                    sym, styles)
            }

            // ── Fallback: render any unknown widget as a labeled container ────
            _ => {
                let text = str_prop(&node.props, "text", str_prop(&node.props, "data", &node.widget_type));
                let styles = lvgl_style_calls(&node.props, "lbl");
                if text.is_empty() || text == node.widget_type {
                    format!("\t{{ /* {} — not supported on embedded */ }}", node.widget_type)
                } else {
                    format!("\t{{\n\t\tlv_obj_t *lbl = lv_label_create(screen);\n\t\tlv_label_set_text(lbl, \"{}\");\n{}\t}}", text, styles)
                }
            }
        };
        Ok(c_code)
    }
}

// ─── Renderer Registry ────────────────────────────────────────────────────────

pub struct RendererRegistry {
    renderers: HashMap<String, Box<dyn PlatformRenderer>>,
}

impl RendererRegistry {
    pub fn new() -> Self {
        let mut reg = Self { renderers: HashMap::new() };
        reg.register(Box::new(LumexNativeRenderer::new(LumexPlatform::Android)));
        reg.register(Box::new(LumexNativeRenderer::new(LumexPlatform::IOS)));
        reg.register(Box::new(LumexNativeRenderer::new(LumexPlatform::MacOS)));
        reg.register(Box::new(LumexNativeRenderer::new(LumexPlatform::Linux)));
        reg.register(Box::new(LumexNativeRenderer::new(LumexPlatform::Web)));
        reg.register(Box::new(LumexNativeRenderer::new(LumexPlatform::FoldableDual)));
        reg.register(Box::new(LumexNativeRenderer::new(LumexPlatform::FoldableTriple)));
        reg.register(Box::new(WindowsFluentRenderer));
        reg.register(Box::new(HarmonyRenderer));
        reg.register(Box::new(EmbeddedRenderer));
        reg
    }

    pub fn register(&mut self, renderer: Box<dyn PlatformRenderer>) {
        let key = format!("{:?}", renderer.platform()).to_lowercase();
        self.renderers.insert(key, renderer);
    }

    pub fn get(&self, platform: &LumexPlatform) -> Option<&dyn PlatformRenderer> {
        let key = format!("{:?}", platform).to_lowercase();
        self.renderers.get(&key).map(|r| r.as_ref())
    }

    pub fn render(
        &self,
        platform: &LumexPlatform,
        root: &WidgetNode,
        ctx: &RenderContext,
    ) -> Result<RenderOutput, RenderError> {
        let renderer = self.get(platform)
            .ok_or_else(|| RenderError::Generic(format!("No renderer for {:?}", platform)))?;
        renderer.render(root, ctx)
    }

    pub fn render_all(
        &self,
        root: &WidgetNode,
    ) -> HashMap<String, Result<RenderOutput, RenderError>> {
        let platforms = [
            LumexPlatform::Android,
            LumexPlatform::IOS,
            LumexPlatform::Windows,
            LumexPlatform::MacOS,
            LumexPlatform::Linux,
            LumexPlatform::Web,
            LumexPlatform::HarmonyOS,
            LumexPlatform::Embedded,
            LumexPlatform::FoldableDual,
            LumexPlatform::FoldableTriple,
        ];
        platforms.iter().map(|p| {
            let ctx = RenderContext::new(p.clone());
            let key = format!("{:?}", p).to_lowercase();
            (key, self.render(p, root, &ctx))
        }).collect()
    }
}

impl Default for RendererRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Helper Functions ─────────────────────────────────────────────────────────

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    format!("{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (t >> 96) as u32, (t >> 80) as u16, (t >> 68) as u16 & 0xFFF,
        (t >> 52) as u16 | 0x8000, t as u64 & 0xFFFFFFFFFFFF)
}

fn str_prop<'a>(props: &'a HashMap<String, serde_json::Value>, key: &str, default: &'a str) -> &'a str {
    props.get(key).and_then(|v| v.as_str()).unwrap_or(default)
}

fn bool_prop(props: &HashMap<String, serde_json::Value>, key: &str, default: bool) -> bool {
    props.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
}

fn f32_prop(props: &HashMap<String, serde_json::Value>, key: &str, default: f32) -> f32 {
    props.get(key).and_then(|v| v.as_f64()).map(|v| v as f32).unwrap_or(default)
}

// ─── Cross-platform color / icon helpers ──────────────────────────────────────

/// Resolve a Lumex color token → CSS/HTML hex string usable by WinUI3, ArkTS, and LVGL.
/// Handles: named tokens ("red.500"), raw hex ("#F44336"), design tokens ("$primary").
fn resolve_any_color_css(token: &str) -> String {
    if token.is_empty() { return "transparent".to_string(); }
    // Design token ($primary etc.) → keep as a named placeholder; callers substitute
    if token.starts_with('$') {
        return format!("/* {} */", &token[1..]);
    }
    // Raw hex or rgba pass straight through
    if token.starts_with('#') || token.starts_with("rgb") {
        return token.to_string();
    }
    // Named Material token: "red.500", "blue", "transparent", etc.
    if let Some(css) = crate::lumex_color_tokens::resolve_color_css(token) {
        return css;
    }
    token.to_string()
}

/// Convert a resolved CSS hex (#RRGGBB) to `lv_color_hex(0xRRGGBB)` for LVGL C.
fn css_to_lvgl_color(css: &str) -> String {
    let h = css.trim_start_matches('#');
    if h.len() == 6 || h.len() == 8 {
        // Strip alpha prefix if 8-digit Material hex
        let rgb = if h.len() == 8 { &h[2..] } else { h };
        return format!("lv_color_hex(0x{})", rgb.to_uppercase());
    }
    "lv_color_black()".to_string()
}

/// Build WinUI3 XAML attribute strings for common color/size props.
/// Returns a string like ` Foreground="#F44336" Background="#FFFFFF"` to append inline.
fn xaml_color_attrs(props: &HashMap<String, serde_json::Value>) -> String {
    let mut attrs = String::new();
    if let Some(v) = props.get("color").or_else(|| props.get("foreground")) {
        let c = resolve_any_color_css(v.as_str().unwrap_or(""));
        if !c.is_empty() && !c.starts_with("/*") {
            attrs.push_str(&format!(" Foreground=\"{}\"", c));
        }
    }
    if let Some(v) = props.get("background").or_else(|| props.get("backgroundColor")) {
        let c = resolve_any_color_css(v.as_str().unwrap_or(""));
        if !c.is_empty() && !c.starts_with("/*") {
            attrs.push_str(&format!(" Background=\"{}\"", c));
        }
    }
    if let Some(v) = props.get("fontSize").or_else(|| props.get("size")) {
        if let Some(n) = v.as_f64() {
            attrs.push_str(&format!(" FontSize=\"{}\"", n));
        }
    }
    if let Some(v) = props.get("fontWeight") {
        attrs.push_str(&format!(" FontWeight=\"{}\"", v.as_str().unwrap_or("Normal")));
    }
    if let Some(v) = props.get("opacity") {
        if let Some(n) = v.as_f64() { attrs.push_str(&format!(" Opacity=\"{}\"", n)); }
    }
    if let Some(v) = props.get("width") {
        if let Some(n) = v.as_f64() { attrs.push_str(&format!(" Width=\"{}\"", n)); }
    }
    if let Some(v) = props.get("height") {
        if let Some(n) = v.as_f64() { attrs.push_str(&format!(" Height=\"{}\"", n)); }
    }
    attrs
}

/// Build ArkTS modifier chain for common color/size props.
/// Returns lines like `\n  .fontColor('#F44336')\n  .backgroundColor('#FFCCBC')`.
fn arkts_color_modifiers(props: &HashMap<String, serde_json::Value>, indent: &str) -> String {
    let mut mods = String::new();
    if let Some(v) = props.get("color").or_else(|| props.get("foreground")) {
        let c = resolve_any_color_css(v.as_str().unwrap_or(""));
        if !c.is_empty() && !c.starts_with("/*") {
            mods.push_str(&format!("\n{}  .fontColor('{}')", indent, c));
        }
    }
    if let Some(v) = props.get("background").or_else(|| props.get("backgroundColor")) {
        let c = resolve_any_color_css(v.as_str().unwrap_or(""));
        if !c.is_empty() && !c.starts_with("/*") {
            mods.push_str(&format!("\n{}  .backgroundColor('{}')", indent, c));
        }
    }
    if let Some(v) = props.get("fontSize").or_else(|| props.get("size")) {
        if let Some(n) = v.as_f64() { mods.push_str(&format!("\n{}  .fontSize({})", indent, n)); }
    }
    if let Some(v) = props.get("fontWeight") {
        let fw = match v.as_str().unwrap_or("") {
            "bold" | "700" | "w700" => "FontWeight.Bold",
            "medium" | "500" | "w500" => "FontWeight.Medium",
            _ => "FontWeight.Normal",
        };
        mods.push_str(&format!("\n{}  .fontWeight({})", indent, fw));
    }
    if let Some(v) = props.get("opacity") {
        if let Some(n) = v.as_f64() { mods.push_str(&format!("\n{}  .opacity({})", indent, n)); }
    }
    if let Some(v) = props.get("width") {
        if let Some(n) = v.as_f64() { mods.push_str(&format!("\n{}  .width({})", indent, n)); }
    }
    if let Some(v) = props.get("height") {
        if let Some(n) = v.as_f64() { mods.push_str(&format!("\n{}  .height({})", indent, n)); }
    }
    if let Some(v) = props.get("borderRadius") {
        if let Some(n) = v.as_f64() { mods.push_str(&format!("\n{}  .borderRadius({})", indent, n)); }
    }
    if let Some(v) = props.get("padding") {
        if let Some(n) = v.as_f64() { mods.push_str(&format!("\n{}  .padding({})", indent, n)); }
    }
    mods
}

/// Build LVGL style calls for color/size props on `obj`. Returns extra C statements.
fn lvgl_style_calls(props: &HashMap<String, serde_json::Value>, obj: &str) -> String {
    let mut stmts = String::new();
    if let Some(v) = props.get("color").or_else(|| props.get("foreground")) {
        let css = resolve_any_color_css(v.as_str().unwrap_or(""));
        if !css.starts_with("/*") {
            stmts.push_str(&format!("\t\tlv_obj_set_style_text_color({}, {}, 0);\n", obj, css_to_lvgl_color(&css)));
        }
    }
    if let Some(v) = props.get("background").or_else(|| props.get("backgroundColor")) {
        let css = resolve_any_color_css(v.as_str().unwrap_or(""));
        if !css.starts_with("/*") {
            stmts.push_str(&format!("\t\tlv_obj_set_style_bg_color({}, {}, 0);\n", obj, css_to_lvgl_color(&css)));
            stmts.push_str(&format!("\t\tlv_obj_set_style_bg_opa({}, LV_OPA_COVER, 0);\n", obj));
        }
    }
    if let Some(v) = props.get("fontSize") {
        if let Some(n) = v.as_f64() {
            stmts.push_str(&format!("\t\tlv_obj_set_style_text_font({}, lv_lumex_font({}), 0);\n", obj, n as u32));
        }
    }
    if let Some(v) = props.get("width") {
        if let Some(n) = v.as_f64() { stmts.push_str(&format!("\t\tlv_obj_set_width({}, {});\n", obj, n as i32)); }
    }
    if let Some(v) = props.get("height") {
        if let Some(n) = v.as_f64() { stmts.push_str(&format!("\t\tlv_obj_set_height({}, {});\n", obj, n as i32)); }
    }
    if let Some(v) = props.get("opacity") {
        if let Some(n) = v.as_f64() {
            let opa = (n * 255.0) as u8;
            stmts.push_str(&format!("\t\tlv_obj_set_style_opa({}, {}, 0);\n", obj, opa));
        }
    }
    stmts
}

/// Resolve an icon name to a WinUI3 Segoe MDL2 / Fluent Icons glyph (approximate mapping).
fn icon_to_xaml(name: &str, props: &HashMap<String, serde_json::Value>, indent: &str) -> String {
    // Try to get Material Icons codepoint and render as FontIcon with bundled font
    let clean = name.trim_start_matches("Icons.");
    let icon_line = if let Some(cp) = crate::lumex_color_tokens::resolve_icon_codepoint(clean) {
        format!("<FontIcon FontFamily=\"/Assets/MaterialIcons-Regular.ttf#Material Icons\" Glyph=\"&#x{:X};\"",
            cp)
    } else {
        // Fallback: Segoe MDL2 Assets common icons
        let glyph = match clean {
            "home" => "&#xE10F;", "settings" => "&#xE115;", "search" => "&#xE11A;",
            "arrow_back" => "&#xE0D5;", "menu" => "&#xE700;", "close" | "clear" => "&#xE10A;",
            "add" => "&#xE109;", "edit" => "&#xE104;", "delete" | "delete_outline" => "&#xE107;",
            "share" => "&#xE72D;", "favorite" | "favorite_border" => "&#xE0A5;",
            "star" | "star_border" => "&#xE1CF;", "check" => "&#xE10B;",
            "info" | "info_outline" => "&#xE171;", "warning" => "&#xE7BA;",
            "person" | "account_circle" => "&#xE13D;", "mail" => "&#xE119;",
            "phone" => "&#xE13A;", "camera" => "&#xE722;", "image" | "photo" => "&#xEB9F;",
            "play_arrow" => "&#xE102;", "pause" => "&#xE103;", "stop" => "&#xE15B;",
            "volume_up" => "&#xE15D;", "wifi" => "&#xE701;", "bluetooth" => "&#xE702;",
            "location_on" => "&#xE707;", "notifications" => "&#xEA8F;",
            _ => "&#xE946;", // default: more
        };
        format!("<FontIcon Glyph=\"{}\"", glyph)
    };
    let color_attr = xaml_color_attrs(props);
    format!("{}{}{} />", indent, icon_line, color_attr)
}

/// Resolve an icon name to a HarmonyOS ArkTS Image resource reference.
fn icon_to_arkts(name: &str, props: &HashMap<String, serde_json::Value>, indent: &str) -> String {
    let clean = name.trim_start_matches("Icons.").replace('_', "-");
    let mods = arkts_color_modifiers(props, indent);
    // HarmonyOS system icon resource naming convention
    format!("{}Image($r('sys.media.ic_public_{name}'))\n{indent}  .width(24)\n{indent}  .height(24){mods}",
        indent, name = clean, indent = indent, mods = mods)
}

// ─── Property helpers ─────────────────────────────────────────────────────────

/// Convert a Lumex color value ("$primary", "#RRGGBB", "rgba(r,g,b,a)") → Dart Color literal
fn dart_color(v: &serde_json::Value) -> String {
    let s = v.as_str().unwrap_or("").trim();
    if s.starts_with('$') {
        // Design token reference → theme lookup
        let token = &s[1..];
        return match token {
            "primary"    => "Theme.of(context).colorScheme.primary".into(),
            "secondary"  => "Theme.of(context).colorScheme.secondary".into(),
            "surface"    => "Theme.of(context).colorScheme.surface".into(),
            "background" | "bg" => "Theme.of(context).colorScheme.background".into(),
            "error"      => "Theme.of(context).colorScheme.error".into(),
            "onPrimary"  => "Theme.of(context).colorScheme.onPrimary".into(),
            "text"       => "Theme.of(context).colorScheme.onSurface".into(),
            _ => format!("Theme.of(context).extension<LumexTokens>()?.{} ?? Colors.transparent", token),
        };
    }
    if s.starts_with('#') {
        let hex = s.trim_start_matches('#');
        return match hex.len() {
            6 => format!("const Color(0xFF{})", hex.to_uppercase()),
            8 => format!("const Color(0x{})", hex.to_uppercase()),
            3 => {
                let r = &hex[0..1]; let g = &hex[1..2]; let b = &hex[2..3];
                format!("const Color(0xFF{}{}{}{}{}{})", r, r, g, g, b, b)
            }
            _ => "Colors.transparent".into(),
        };
    }
    if s.starts_with("rgba(") || s.starts_with("rgb(") {
        let nums: Vec<u8> = s.trim_start_matches("rgba(").trim_start_matches("rgb(")
            .trim_end_matches(')')
            .split(',')
            .filter_map(|x| x.trim().parse::<f64>().ok())
            .enumerate()
            .map(|(i, v)| if i == 3 { (v * 255.0) as u8 } else { v as u8 })
            .collect();
        return if nums.len() >= 4 {
            format!("Color.fromARGB({}, {}, {}, {})", nums[3], nums[0], nums[1], nums[2])
        } else if nums.len() == 3 {
            format!("Color.fromRGB({}, {}, {})", nums[0], nums[1], nums[2])
        } else {
            "Colors.transparent".into()
        };
    }
    // Named Material color token: "red", "red.500", "blueAccent.200", etc.
    if let Some(dart_const) = crate::lumex_color_tokens::resolve_color_dart(s) {
        return dart_const;
    }
    // gray alias
    if s == "gray" {
        return "Colors.grey".into();
    }
    format!("/* unknown color: {} */ Colors.transparent", s)
}

/// Convert Lumex numeric/string dimension ("16", "16.0", "16px") → Dart double
fn dart_num_raw(v: &serde_json::Value) -> String {
    if let Some(n) = v.as_f64() { return format!("{}", n); }
    let s = v.as_str().unwrap_or("0").trim_end_matches("px").trim_end_matches('%');
    s.parse::<f64>().map(|n| format!("{}", n)).unwrap_or_else(|_| "0".into())
}

/// EdgeInsets from "8", "8 16", "8 16 8 16" (T R B L) → Dart EdgeInsets
fn dart_edge_insets(v: &serde_json::Value) -> String {
    if let Some(n) = v.as_f64() {
        return format!("const EdgeInsets.all({})", n);
    }
    let s = v.as_str().unwrap_or("0");
    let parts: Vec<&str> = s.split_whitespace().collect();
    match parts.len() {
        1 => {
            let n = parts[0].trim_end_matches("px");
            format!("const EdgeInsets.all({})", n)
        }
        2 => {
            let v_val = parts[0].trim_end_matches("px");
            let h_val = parts[1].trim_end_matches("px");
            format!("const EdgeInsets.symmetric(vertical: {}, horizontal: {})", v_val, h_val)
        }
        4 => {
            let t = parts[0].trim_end_matches("px");
            let r = parts[1].trim_end_matches("px");
            let b = parts[2].trim_end_matches("px");
            let l = parts[3].trim_end_matches("px");
            format!("const EdgeInsets.fromLTRB({}, {}, {}, {})", l, t, r, b)
        }
        _ => format!("const EdgeInsets.all(0)")
    }
}

/// TextStyle from props map
fn dart_text_style(props: &HashMap<String, serde_json::Value>) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(c) = props.get("color") { parts.push(format!("color: {}", dart_color(c))); }
    if let Some(fs) = props.get("fontSize") { parts.push(format!("fontSize: {}", dart_num_raw(fs))); }
    if let Some(fw) = props.get("fontWeight") {
        let w = fw.as_str().unwrap_or("normal");
        let dart_w = match w { "bold" | "700" => "FontWeight.bold", "600" => "FontWeight.w600", "500" => "FontWeight.w500", "300" => "FontWeight.w300", _ => "FontWeight.normal" };
        parts.push(format!("fontWeight: {}", dart_w));
    }
    if let Some(ff) = props.get("fontFamily") {
        parts.push(format!("fontFamily: '{}'", ff.as_str().unwrap_or("")));
    }
    if let Some(lh) = props.get("lineHeight") { parts.push(format!("height: {}", dart_num_raw(lh))); }
    if let Some(ls) = props.get("letterSpacing") { parts.push(format!("letterSpacing: {}", dart_num_raw(ls))); }
    if let Some(td) = props.get("textDecoration") {
        let d = td.as_str().unwrap_or("");
        if d.contains("underline") { parts.push("decoration: TextDecoration.underline".into()); }
    }
    if parts.is_empty() { None } else { Some(format!("TextStyle({})", parts.join(", "))) }
}

/// BoxDecoration from props map
fn dart_box_decoration(props: &HashMap<String, serde_json::Value>) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let bg_key = ["background", "backgroundColor", "bg"];
    for k in &bg_key {
        if let Some(v) = props.get(*k) { parts.push(format!("color: {}", dart_color(v))); break; }
    }
    if let Some(br) = props.get("borderRadius") {
        parts.push(format!("borderRadius: BorderRadius.circular({})", dart_num_raw(br)));
    }
    if let Some(b) = props.get("border") {
        let val = b.as_str().unwrap_or("");
        // "1px solid $border" → BoxBorder
        let parts_b: Vec<&str> = val.split_whitespace().collect();
        if parts_b.len() >= 3 {
            let width = parts_b[0].trim_end_matches("px");
            let color = parts_b[2];
            let color_val = dart_color(&serde_json::Value::String(color.to_string()));
            parts.push(format!("border: Border.all(width: {}, color: {})", width, color_val));
        }
    }
    if let Some(bs) = props.get("boxShadow") {
        let v = bs.as_str().unwrap_or("");
        if !v.is_empty() && v != "none" {
            parts.push("boxShadow: [BoxShadow(blurRadius: 8, color: Colors.black26)]".into());
        }
    }
    if parts.is_empty() { None } else { Some(format!("BoxDecoration({})", parts.join(", "))) }
}

/// Map a Lumex event prop name → Dart callback parameter name
fn dart_event_param(lumex_event: &str) -> &str {
    match lumex_event {
        "onTap" | "onClick"      => "onTap",
        "onDoubleTap"            => "onDoubleTap",
        "onLongPress"            => "onLongPress",
        "onPressed"              => "onPressed",
        "onChanged" | "onValueChanged" => "onChanged",
        "onSubmitted" | "onEditingComplete" => "onFieldSubmitted",
        "onFocusChange"          => "onFocusChange",
        "onHover"                => "onHover",
        "onEnter"                => "onEnter",
        "onExit"                 => "onExit",
        "onDragStart"            => "onDragStart",
        "onDragEnd"              => "onDragEnd",
        "onDragUpdate"           => "onDragUpdate",
        "onWillPop"              => "onWillPop",
        "onRefresh"              => "onRefresh",
        "onExpansionChanged"     => "onExpansionChanged",
        "onSelected"             => "onSelected",
        "onDeleted"              => "onDeleted",
        "onAccept"               => "onAccept",
        "onWillAccept"           => "onWillAccept",
        "onLeave"                => "onLeave",
        _                        => lumex_event,
    }
}

// ─── Core widget emitter — full dynamic property + event mapping ──────────────

fn lumex_widget(
    name: &str,
    props: &HashMap<String, serde_json::Value>,
    children: &[WidgetNode],
    ctx: &RenderContext,
    renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    let indent = ctx.indent_str();
    let child_ctx = ctx.indent();
    let ci = child_ctx.indent_str();

    // ── Collect semantic Dart parameters ──────────────────────────────────────
    let mut dart_params: Vec<String> = Vec::new();

    // Widget ID → key
    if let Some(id) = props.get("widgetId").or(props.get("key")) {
        let id_str = id.as_str().unwrap_or("");
        if !id_str.is_empty() {
            dart_params.push(format!("key: ValueKey('{}')", id_str));
        }
    }

    // ── Layout props ──────────────────────────────────────────────────────────
    if let Some(w) = props.get("width") {
        dart_params.push(format!("width: {}", dart_num_raw(w)));
    }
    if let Some(h) = props.get("height") {
        dart_params.push(format!("height: {}", dart_num_raw(h)));
    }
    if let Some(p) = props.get("padding") {
        dart_params.push(format!("padding: {}", dart_edge_insets(p)));
    }
    if let Some(m) = props.get("margin") {
        dart_params.push(format!("margin: {}", dart_edge_insets(m)));
    }

    // ── Decoration (background, border, borderRadius, boxShadow) ─────────────
    if let Some(deco) = dart_box_decoration(props) {
        dart_params.push(format!("decoration: {}", deco));
    } else if let Some(c) = props.get("color").or(props.get("foregroundColor")) {
        // Some widgets use `color:` directly (Icon, Text, etc.)
        dart_params.push(format!("color: {}", dart_color(c)));
    }

    // ── Text / style props ────────────────────────────────────────────────────
    if let Some(ts) = dart_text_style(props) {
        dart_params.push(format!("style: {}", ts));
    }
    if let Some(ta) = props.get("textAlign") {
        let align = ta.as_str().unwrap_or("start");
        let dart_align = match align { "center" => "TextAlign.center", "right" | "end" => "TextAlign.right", "justify" => "TextAlign.justify", _ => "TextAlign.start" };
        dart_params.push(format!("textAlign: {}", dart_align));
    }
    if let Some(ml) = props.get("maxLines") {
        dart_params.push(format!("maxLines: {}", dart_num_raw(ml)));
    }
    if let Some(ov) = props.get("overflow").or(props.get("textOverflow")) {
        let o = ov.as_str().unwrap_or("clip");
        let dart_o = match o { "ellipsis" => "TextOverflow.ellipsis", "fade" => "TextOverflow.fade", "clip" => "TextOverflow.clip", _ => "TextOverflow.clip" };
        dart_params.push(format!("overflow: {}", dart_o));
    }

    // ── Flex / layout direction ───────────────────────────────────────────────
    for (lx_key, dart_key) in &[
        ("mainAxisAlignment", "mainAxisAlignment"),
        ("crossAxisAlignment", "crossAxisAlignment"),
        ("mainAxisSize", "mainAxisSize"),
    ] {
        if let Some(v) = props.get(*lx_key) {
            let val = v.as_str().unwrap_or("start");
            let qual = match *dart_key {
                "mainAxisAlignment"  => "MainAxisAlignment",
                "crossAxisAlignment" => "CrossAxisAlignment",
                "mainAxisSize"       => "MainAxisSize",
                _                    => "MainAxisAlignment",
            };
            let dart_val = match val {
                "center"        => "center",
                "end"           => "end",
                "spaceBetween"  => "spaceBetween",
                "spaceAround"   => "spaceAround",
                "spaceEvenly"   => "spaceEvenly",
                "stretch"       => "stretch",
                "baseline"      => "baseline",
                "min"           => "min",
                "max"           => "max",
                _               => "start",
            };
            dart_params.push(format!("{}: {}.{}", dart_key, qual, dart_val));
        }
    }
    if let Some(exp) = props.get("expand") {
        if exp.as_bool().unwrap_or(false) {
            dart_params.push("mainAxisSize: MainAxisSize.max".into());
        }
    }
    if let Some(gap) = props.get("gap").or(props.get("spacing")) {
        dart_params.push(format!("spacing: {}", dart_num_raw(gap)));
    }

    // ── Scroll props ──────────────────────────────────────────────────────────
    if let Some(axis) = props.get("scrollDirection") {
        let a = axis.as_str().unwrap_or("vertical");
        dart_params.push(format!("scrollDirection: Axis.{}", a));
    }

    // ── Grid props ────────────────────────────────────────────────────────────
    if let Some(cols) = props.get("crossAxisCount") {
        dart_params.push(format!("gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: {})", dart_num_raw(cols)));
    }

    // ── Semantic / accessibility ──────────────────────────────────────────────
    if let Some(label) = props.get("semanticsLabel").or(props.get("label")) {
        dart_params.push(format!("semanticsLabel: '{}'", label.as_str().unwrap_or("")));
    }
    if let Some(hint) = props.get("hintText").or(props.get("placeholder")) {
        dart_params.push(format!("decoration: const InputDecoration(hintText: '{}')", hint.as_str().unwrap_or("")));
    }

    // ── Boolean widget props ──────────────────────────────────────────────────
    for key in &["enabled", "readOnly", "obscureText", "autofocus", "autocorrect", "checked", "selected", "expanded"] {
        if let Some(v) = props.get(*key) {
            if let Some(b) = v.as_bool() {
                dart_params.push(format!("{}: {}", key, b));
            }
        }
    }
    if let Some(v) = props.get("value") {
        dart_params.push(format!("value: {}", v));
    }
    if let Some(mn) = props.get("min") { dart_params.push(format!("min: {}", dart_num_raw(mn))); }
    if let Some(mx) = props.get("max") { dart_params.push(format!("max: {}", dart_num_raw(mx))); }
    if let Some(el) = props.get("elevation") { dart_params.push(format!("elevation: {}", dart_num_raw(el))); }
    if let Some(op) = props.get("opacity") { dart_params.push(format!("opacity: {}", dart_num_raw(op))); }

    // ── Image props ───────────────────────────────────────────────────────────
    if let Some(src) = props.get("src").or(props.get("image")) {
        let s = src.as_str().unwrap_or("");
        if s.starts_with("http") {
            dart_params.push(format!("image: NetworkImage('{}')", s));
        } else if !s.is_empty() {
            dart_params.push(format!("image: AssetImage('{}')", s));
        }
    }
    if let Some(fit) = props.get("fit").or(props.get("objectFit")) {
        let f = fit.as_str().unwrap_or("cover");
        let dart_fit = match f { "contain" => "BoxFit.contain", "fill" => "BoxFit.fill", "fitWidth" => "BoxFit.fitWidth", "fitHeight" => "BoxFit.fitHeight", "none" => "BoxFit.none", _ => "BoxFit.cover" };
        dart_params.push(format!("fit: {}", dart_fit));
    }

    // ── Event handlers ────────────────────────────────────────────────────────
    for (k, v) in props {
        if !k.starts_with("on") { continue; }
        let handler = v.as_str().unwrap_or("");
        let dart_param = dart_event_param(k);
        if handler.is_empty() {
            dart_params.push(format!("{}: () {{}}", dart_param));
        } else {
            dart_params.push(format!("{}: (dynamic _) => {}()", dart_param, handler));
        }
    }

    // ── Tooltip ───────────────────────────────────────────────────────────────
    if let Some(tip) = props.get("tooltip").or(props.get("title")) {
        dart_params.push(format!("tooltip: '{}'", tip.as_str().unwrap_or("")));
    }

    // ── Build Dart output ─────────────────────────────────────────────────────
    let mut s = format!("{}{}(", indent, name);
    if !dart_params.is_empty() {
        for p in &dart_params {
            s.push_str(&format!("\n{}  {},", indent, p));
        }
    }

    // Children
    match children.len() {
        0 => {}
        1 => {
            let child = renderer.map_widget(&children[0], &child_ctx)?;
            s.push_str(&format!("\n{}  child: {},", indent, child.trim()));
        }
        _ => {
            s.push_str(&format!("\n{}  children: [", indent));
            for child in children {
                let mapped = renderer.map_widget(child, &child_ctx)?;
                s.push_str(&format!("\n{}{},", ci, mapped.trim()));
            }
            s.push_str(&format!("\n{}  ],", indent));
        }
    }

    if dart_params.is_empty() && children.is_empty() {
        s.push(')');
    } else {
        s.push_str(&format!("\n{})", indent));
    }
    Ok(s)
}

fn map_lumex_button(
    name: &str,
    node: &WidgetNode,
    ctx: &RenderContext,
    renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    let indent = ctx.indent_str();
    let child_ctx = ctx.indent();
    // Label: prefer explicit "text" / "label" prop, then first text child, then empty
    let label = str_prop(&node.props, "text", str_prop(&node.props, "label", ""));
    let child_code = if !label.is_empty() {
        let ts = dart_text_style(&node.props)
            .map(|s| format!(", style: {}", s))
            .unwrap_or_default();
        format!("Text('{}'{ts})", label.replace('\'', "\\'"), ts = ts)
    } else if !node.children.is_empty() {
        renderer.map_widget(&node.children[0], &child_ctx)?.trim().to_string()
    } else {
        "const SizedBox.shrink()".into()
    };
    // Event handler
    let on_pressed = str_prop(&node.props, "onTap", str_prop(&node.props, "onPressed", ""));
    let handler = if on_pressed.is_empty() { "() {}".into() } else { format!("(dynamic _) => {}()", on_pressed) };
    // Style props
    let mut extras = String::new();
    if let Some(deco) = dart_box_decoration(&node.props) {
        extras.push_str(&format!("\n{}  style: ButtonStyle(backgroundColor: MaterialStatePropertyAll({})),", indent,
            node.props.get("background").map(|v| dart_color(v)).unwrap_or_else(|| "Colors.transparent".into())));
        let _ = deco; // used for color extraction above
    }
    Ok(format!(
        "{}{name}(\n{indent}  onPressed: {handler},{extras}\n{indent}  child: {child},\n{indent})",
        indent, name = name, indent = indent, handler = handler, extras = extras, child = child_code
    ))
}

fn map_lumex_icon_button(
    node: &WidgetNode,
    ctx: &RenderContext,
    _renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    let indent = ctx.indent_str();
    let raw_icon = str_prop(&node.props, "icon",
        &str_prop(&node.props, "name", "Icons.info"));
    let icon = crate::lumex_color_tokens::resolve_icon_dart(raw_icon)
        .unwrap_or_else(|| raw_icon.to_string());
    let size = node.props.get("size").map(|v| format!(", size: {}", dart_num_raw(v))).unwrap_or_default();
    let color = node.props.get("color").map(|v| format!(", color: {}", dart_color(v))).unwrap_or_default();
    let on_pressed = str_prop(&node.props, "onTap", str_prop(&node.props, "onPressed", ""));
    let handler = if on_pressed.is_empty() { "() {}".into() } else { format!("(dynamic _) => {}()", on_pressed) };
    let tooltip = str_prop(&node.props, "tooltip", str_prop(&node.props, "title", ""));
    let tooltip_line = if tooltip.is_empty() { String::new() } else { format!("\n{}  tooltip: '{}',", indent, tooltip) };
    Ok(format!(
        "{}IconButton(\n{}  icon: Icon({}{}{}),\n{}  onPressed: {},{}  \n{})",
        indent, indent, icon, size, color, indent, handler, tooltip_line, indent
    ))
}

fn map_lumex_image(node: &WidgetNode, ctx: &RenderContext) -> Result<String, RenderError> {
    let indent = ctx.indent_str();
    let src = str_prop(&node.props, "src", str_prop(&node.props, "image", str_prop(&node.props, "name", "")));
    let fit = node.props.get("fit").or(node.props.get("objectFit")).map(|v| {
        let f = v.as_str().unwrap_or("cover");
        let df = match f { "contain" => "BoxFit.contain", "fill" => "BoxFit.fill", "fitWidth" => "BoxFit.fitWidth", "fitHeight" => "BoxFit.fitHeight", "none" => "BoxFit.none", _ => "BoxFit.cover" };
        format!("\n{}  fit: {},", indent, df)
    }).unwrap_or_default();
    let w = node.props.get("width").map(|v| format!("\n{}  width: {},", indent, dart_num_raw(v))).unwrap_or_default();
    let h = node.props.get("height").map(|v| format!("\n{}  height: {},", indent, dart_num_raw(v))).unwrap_or_default();
    let label = node.props.get("semanticsLabel").map(|v| format!("\n{}  semanticLabel: '{}',", indent, v.as_str().unwrap_or(""))).unwrap_or_default();

    let call = match node.widget_type.as_str() {
        "NetworkImage" | "CachedNetworkImage" | "ImageNetwork" if src.starts_with("http") => {
            format!("{}Image.network(\n{}  '{}',{}{}{}{}\n{})", indent, indent, src, fit, w, h, label, indent)
        }
        "AssetImage" | "ImageAsset" => {
            format!("{}Image.asset(\n{}  '{}',{}{}{}{}\n{})", indent, indent, src, fit, w, h, label, indent)
        }
        _ if src.starts_with("http") => {
            format!("{}Image.network(\n{}  '{}',{}{}{}{}\n{})", indent, indent, src, fit, w, h, label, indent)
        }
        _ => {
            format!("{}Image.asset(\n{}  '{}',{}{}{}{}\n{})", indent, indent, src, fit, w, h, label, indent)
        }
    };
    Ok(call)
}

fn map_dual_screen_scaffold(
    node: &WidgetNode,
    ctx: &RenderContext,
    renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    let indent = ctx.indent_str();
    Ok(format!(
        "{}// Dual-screen scaffold (Surface Duo / Galaxy Fold)\n\
         {}TwoPane(\n\
         {}  pane1: {},\n\
         {}  pane2: {},\n\
         {}  panePriority: TwoPanePriority.both,\n\
         {}  direction: Axis.horizontal,\n\
         {})",
        indent, indent, indent,
        renderer.map_widget(node.children.get(0).unwrap_or(&WidgetNode::new("SizedBox")), &ctx.indent())?,
        indent,
        renderer.map_widget(node.children.get(1).unwrap_or(&WidgetNode::new("SizedBox")), &ctx.indent())?,
        indent, indent, indent
    ))
}

fn map_triple_screen_scaffold(
    node: &WidgetNode,
    ctx: &RenderContext,
    renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    let indent = ctx.indent_str();
    Ok(format!(
        "{}// Triple-screen scaffold\n{}Row(\n{}  children: [\n{},\n{},\n{},\n{}  ],\n{})",
        indent, indent, indent,
        renderer.map_widget(node.children.get(0).unwrap_or(&WidgetNode::new("SizedBox")), &ctx.indent().indent())?,
        renderer.map_widget(node.children.get(1).unwrap_or(&WidgetNode::new("SizedBox")), &ctx.indent().indent())?,
        renderer.map_widget(node.children.get(2).unwrap_or(&WidgetNode::new("SizedBox")), &ctx.indent().indent())?,
        indent, indent
    ))
}

fn map_two_page_layout(
    node: &WidgetNode,
    ctx: &RenderContext,
    renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    let indent = ctx.indent_str();
    Ok(format!(
        "{}Row(\n{}  children: [\n{},\n{},\n{}  ],\n{})",
        indent, indent,
        renderer.map_widget(node.children.get(0).unwrap_or(&WidgetNode::new("SizedBox")), &ctx.indent().indent())?,
        renderer.map_widget(node.children.get(1).unwrap_or(&WidgetNode::new("SizedBox")), &ctx.indent().indent())?,
        indent, indent
    ))
}

fn render_children_xaml(
    children: &[WidgetNode],
    ctx: &RenderContext,
    renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    children.iter()
        .map(|c| renderer.map_widget(c, ctx))
        .collect::<Result<Vec<_>, _>>()
        .map(|v| v.join("\n"))
}

fn render_children_arkts(
    children: &[WidgetNode],
    ctx: &RenderContext,
    renderer: &dyn PlatformRenderer,
) -> Result<String, RenderError> {
    children.iter()
        .map(|c| renderer.map_widget(c, ctx))
        .collect::<Result<Vec<_>, _>>()
        .map(|v| v.join("\n"))
}

fn count_widgets(node: &WidgetNode) -> usize {
    1 + node.children.iter().map(count_widgets).sum::<usize>()
}

fn tree_depth(node: &WidgetNode) -> usize {
    1 + node.children.iter().map(tree_depth).max().unwrap_or(0)
}

fn has_animation_widgets(node: &WidgetNode) -> bool {
    if node.widget_type.starts_with("Animated") || node.widget_type.ends_with("Transition") {
        return true;
    }
    node.children.iter().any(has_animation_widgets)
}

fn estimate_memory(node: &WidgetNode) -> u32 {
    let base = 2u32;
    let children_mem: u32 = node.children.iter().map(estimate_memory).sum();
    base + children_mem
}

fn default_screen_size(platform: &LumexPlatform) -> (f32, f32, f32) {
    match platform {
        LumexPlatform::Android => (393.0, 851.0, 2.75),
        LumexPlatform::IOS => (390.0, 844.0, 3.0),
        LumexPlatform::Windows => (1280.0, 720.0, 1.5),
        LumexPlatform::MacOS => (1440.0, 900.0, 2.0),
        LumexPlatform::Linux => (1920.0, 1080.0, 1.0),
        LumexPlatform::Web => (1280.0, 720.0, 1.0),
        LumexPlatform::HarmonyOS => (393.0, 851.0, 2.75),
        LumexPlatform::Embedded => (240.0, 320.0, 1.0),
        LumexPlatform::FoldableDual => (1080.0, 2650.0, 2.4),
        LumexPlatform::FoldableTriple => (2208.0, 1768.0, 2.0),
    }
}

// ─── Public API ───────────────────────────────────────────────────────────────

pub fn render_widget_tree(
    root: &WidgetNode,
    platform: &LumexPlatform,
) -> Result<RenderOutput, RenderError> {
    let registry = RendererRegistry::new();
    let ctx = RenderContext::new(platform.clone());
    registry.render(platform, root, &ctx)
}

pub fn render_all_platforms(root: &WidgetNode) -> HashMap<String, Result<RenderOutput, RenderError>> {
    RendererRegistry::new().render_all(root)
}

pub fn get_platform_theme_tokens(platform: &LumexPlatform, dark: bool) -> HashMap<String, String> {
    let mut tokens = HashMap::new();
    match (platform, dark) {
        (LumexPlatform::Android, false) => {
            tokens.insert("primary".into(), "#6750A4".into());
            tokens.insert("background".into(), "#FFFBFE".into());
            tokens.insert("surface".into(), "#FFFBFE".into());
        }
        (LumexPlatform::Android, true) => {
            tokens.insert("primary".into(), "#D0BCFF".into());
            tokens.insert("background".into(), "#1C1B1F".into());
            tokens.insert("surface".into(), "#1C1B1F".into());
        }
        (LumexPlatform::Windows, false) => {
            tokens.insert("accent".into(), "#0078D4".into());
            tokens.insert("background".into(), "#F3F3F3".into());
            tokens.insert("surface".into(), "#FFFFFF".into());
        }
        (LumexPlatform::Windows, true) => {
            tokens.insert("accent".into(), "#60CDFF".into());
            tokens.insert("background".into(), "#202020".into());
            tokens.insert("surface".into(), "#2C2C2C".into());
        }
        (LumexPlatform::IOS, false) | (LumexPlatform::MacOS, false) => {
            tokens.insert("primary".into(), "#007AFF".into());
            tokens.insert("background".into(), "#FFFFFF".into());
            tokens.insert("surface".into(), "#F2F2F7".into());
        }
        (LumexPlatform::IOS, true) | (LumexPlatform::MacOS, true) => {
            tokens.insert("primary".into(), "#0A84FF".into());
            tokens.insert("background".into(), "#000000".into());
            tokens.insert("surface".into(), "#1C1C1E".into());
        }
        (LumexPlatform::Linux, false) => {
            tokens.insert("accent".into(), "#3584E4".into());
            tokens.insert("background".into(), "#FAFAFA".into());
            tokens.insert("surface".into(), "#FFFFFF".into());
        }
        (LumexPlatform::Linux, true) => {
            tokens.insert("accent".into(), "#78AEED".into());
            tokens.insert("background".into(), "#242424".into());
            tokens.insert("surface".into(), "#303030".into());
        }
        (LumexPlatform::HarmonyOS, false) => {
            tokens.insert("brand".into(), "#1E7BF7".into());
            tokens.insert("background".into(), "#F1F3F5".into());
            tokens.insert("surface".into(), "#FFFFFF".into());
        }
        (LumexPlatform::HarmonyOS, true) => {
            tokens.insert("brand".into(), "#3D97FF".into());
            tokens.insert("background".into(), "#1A1E24".into());
            tokens.insert("surface".into(), "#2C2C2E".into());
        }
        (LumexPlatform::Embedded, _) => {
            tokens.insert("foreground".into(), "#FFFFFF".into());
            tokens.insert("background".into(), "#000000".into());
            tokens.insert("primary".into(), "#007AFF".into());
        }
        _ => {
            tokens.insert("primary".into(), "#6750A4".into());
            tokens.insert("background".into(), "#FFFBFE".into());
        }
    }
    tokens
}
