use axum::{extract::Json, response::IntoResponse};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum UiValueType {
    #[serde(rename = "str")]
    Str,
    #[serde(rename = "i32")]
    I32,
    #[serde(rename = "f64")]
    F64,
    #[serde(rename = "bool")]
    Bool,
    #[serde(rename = "color")]
    Color,
    #[serde(rename = "widget")]
    Widget,
    #[serde(rename = "widgetList")]
    WidgetList,
    #[serde(rename = "callback")]
    Callback,
    #[serde(rename = "duration")]
    Duration,
    #[serde(rename = "enum")]
    Enum,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum UiChildMode {
    None,
    Single,
    Multiple,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UiPropertyDefinition {
    pub name: String,
    pub value_type: UiValueType,
    pub required: bool,
    pub default_value: Option<String>,
    pub enum_values: Vec<String>,
    pub description: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UiEventDefinition {
    pub name: String,
    pub payload: UiValueType,
    pub required: bool,
    pub description: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UiWidgetDefinition {
    pub name: String,
    pub lumex_call: String,
    pub category: String,
    pub description: String,
    pub child_mode: UiChildMode,
    pub properties: Vec<UiPropertyDefinition>,
    pub events: Vec<UiEventDefinition>,
    #[serde(default)]
    pub parent: String,
    #[serde(default)]
    pub library: String,
    #[serde(default, rename = "abstract")]
    pub is_abstract: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaterialIconRecord {
    pub name: String,
    #[serde(alias = "lumexConstant", default)]
    pub native_constant: String,
    pub icon_name: String,
    pub label: String,
    pub codepoint: u32,
    pub codepoint_hex: String,
    pub font_family: String,
    pub style: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaterialIconCatalog {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub icon_count: usize,
    #[serde(default)]
    pub icons: Vec<MaterialIconRecord>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaterialColorRecord {
    pub name: String,
    #[serde(alias = "lumexConstant", default)]
    pub native_constant: String,
    pub hex: String,
    #[serde(default)]
    pub kind: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaterialShadeRecord {
    pub shade: u32,
    pub name: String,
    #[serde(alias = "lumexConstant", default)]
    pub native_constant: String,
    #[serde(default)]
    pub index_expression: String,
    pub hex: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaterialSwatchRecord {
    pub name: String,
    #[serde(alias = "lumexConstant", default)]
    pub native_constant: String,
    pub base_hex: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub shades: Vec<MaterialShadeRecord>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MaterialColorCatalog {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub color_count: usize,
    #[serde(default)]
    pub colors: Vec<MaterialColorRecord>,
    #[serde(default)]
    pub swatches: Vec<MaterialSwatchRecord>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UiWidgetCatalog {
    pub version: String,
    pub widget_count: usize,
    pub widgets: Vec<UiWidgetDefinition>,
    #[serde(default)]
    pub material_icons: MaterialIconCatalog,
    #[serde(default)]
    pub material_colors: MaterialColorCatalog,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WidgetUsageRequest {
    pub widget: String,
    #[serde(default)]
    pub properties: Vec<String>,
    #[serde(default)]
    pub events: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WidgetUsageValidation {
    pub widget: String,
    pub found: bool,
    pub valid: bool,
    pub missing_required_properties: Vec<String>,
    pub missing_required_events: Vec<String>,
    pub unknown_properties: Vec<String>,
    pub unknown_events: Vec<String>,
}

fn property(
    name: &str,
    value_type: UiValueType,
    required: bool,
    description: &str,
) -> UiPropertyDefinition {
    UiPropertyDefinition {
        name: name.to_string(),
        value_type,
        required,
        default_value: None,
        enum_values: Vec::new(),
        description: description.to_string(),
    }
}

fn property_with_default(
    name: &str,
    value_type: UiValueType,
    default_value: &str,
    description: &str,
) -> UiPropertyDefinition {
    UiPropertyDefinition {
        name: name.to_string(),
        value_type,
        required: false,
        default_value: Some(default_value.to_string()),
        enum_values: Vec::new(),
        description: description.to_string(),
    }
}

fn event(name: &str, payload: UiValueType, required: bool, description: &str) -> UiEventDefinition {
    UiEventDefinition {
        name: name.to_string(),
        payload,
        required,
        description: description.to_string(),
    }
}

fn widget(
    name: &str,
    lumex_call: &str,
    category: &str,
    description: &str,
    child_mode: UiChildMode,
    properties: Vec<UiPropertyDefinition>,
    events: Vec<UiEventDefinition>,
) -> UiWidgetDefinition {
    UiWidgetDefinition {
        name: name.to_string(),
        lumex_call: lumex_call.to_string(),
        category: category.to_string(),
        description: description.to_string(),
        child_mode,
        properties,
        events,
        parent: String::new(),
        library: String::new(),
        is_abstract: false,
    }
}

fn lumex_baseline_widgets() -> Vec<UiWidgetDefinition> {
    vec![
        widget(
            "Scaffold",
            "Scaffold",
            "layout",
            "Root surface with frame budget and media-safe content area.",
            UiChildMode::Single,
            vec![property_with_default(
                "fpsCap",
                UiValueType::I32,
                "240",
                "Frame budget target in frames per second.",
            )],
            vec![],
        ),
        widget(
            "AppBar",
            "AppBar",
            "navigation",
            "Top navigation bar with title and optional actions.",
            UiChildMode::None,
            vec![
                property("title", UiValueType::Str, true, "Visible app bar title."),
                property_with_default(
                    "backButton",
                    UiValueType::Bool,
                    "true",
                    "Shows a back affordance when navigation is available.",
                ),
            ],
            vec![event(
                "onBack",
                UiValueType::Bool,
                false,
                "Fired when back is requested.",
            )],
        ),
        widget(
            "Text",
            "Text",
            "display",
            "Read-only text label with typography controls.",
            UiChildMode::None,
            vec![
                property("value", UiValueType::Str, true, "Text content to display."),
                property_with_default(
                    "size",
                    UiValueType::F64,
                    "16",
                    "Font size in logical pixels.",
                ),
                property_with_default("weight", UiValueType::Str, "regular", "Font weight."),
                property_with_default(
                    "color",
                    UiValueType::Color,
                    "onSurface",
                    "Foreground color token.",
                ),
            ],
            vec![],
        ),
        widget(
            "Button",
            "Button",
            "input",
            "Primary tappable action button.",
            UiChildMode::None,
            vec![
                property("label", UiValueType::Str, true, "Button label."),
                property_with_default(
                    "enabled",
                    UiValueType::Bool,
                    "true",
                    "Whether input is accepted.",
                ),
                property_with_default("variant", UiValueType::Enum, "filled", "Visual variant."),
            ],
            vec![event(
                "onTap",
                UiValueType::Bool,
                true,
                "Fired when the button is tapped.",
            )],
        ),
        widget(
            "TextField",
            "TextField",
            "input",
            "Single-line editable text field.",
            UiChildMode::None,
            vec![
                property(
                    "controller",
                    UiValueType::Str,
                    true,
                    "Name of the bound text state.",
                ),
                property_with_default(
                    "placeholder",
                    UiValueType::Str,
                    "",
                    "Hint text shown when empty.",
                ),
                property_with_default("secure", UiValueType::Bool, "false", "Masks entered text."),
            ],
            vec![
                event(
                    "onChanged",
                    UiValueType::Str,
                    false,
                    "Fired when the text changes.",
                ),
                event(
                    "onSubmit",
                    UiValueType::Str,
                    false,
                    "Fired when the keyboard submits.",
                ),
            ],
        ),
        widget(
            "Checkbox",
            "Checkbox",
            "input",
            "Boolean selection control with optional label.",
            UiChildMode::None,
            vec![
                property("value", UiValueType::Bool, true, "Checked state."),
                property_with_default("label", UiValueType::Str, "", "Trailing label."),
            ],
            vec![event(
                "onChanged",
                UiValueType::Bool,
                true,
                "Fired when the checked state changes.",
            )],
        ),
        widget(
            "SwitchTile",
            "SwitchTile",
            "input",
            "Boolean switch with title and subtitle.",
            UiChildMode::None,
            vec![
                property("value", UiValueType::Bool, true, "Switch state."),
                property("title", UiValueType::Str, true, "Primary label."),
                property_with_default("subtitle", UiValueType::Str, "", "Secondary label."),
            ],
            vec![event(
                "onChanged",
                UiValueType::Bool,
                true,
                "Fired when the switch changes.",
            )],
        ),
        widget(
            "Slider",
            "Slider",
            "input",
            "Continuous value selector.",
            UiChildMode::None,
            vec![
                property("value", UiValueType::F64, true, "Current value."),
                property_with_default("min", UiValueType::F64, "0", "Minimum value."),
                property_with_default("max", UiValueType::F64, "1", "Maximum value."),
            ],
            vec![event(
                "onChanged",
                UiValueType::F64,
                true,
                "Fired while the value changes.",
            )],
        ),
        widget(
            "Dropdown",
            "Dropdown",
            "input",
            "Single selection from a list of options.",
            UiChildMode::None,
            vec![
                property(
                    "items",
                    UiValueType::WidgetList,
                    true,
                    "Available option values.",
                ),
                property("value", UiValueType::Str, true, "Selected option."),
                property_with_default(
                    "placeholder",
                    UiValueType::Str,
                    "",
                    "Hint when no option is selected.",
                ),
            ],
            vec![event(
                "onChanged",
                UiValueType::Str,
                true,
                "Fired when the selection changes.",
            )],
        ),
        widget(
            "Card",
            "Card",
            "layout",
            "Elevated surface containing one child widget.",
            UiChildMode::Single,
            vec![
                property_with_default("elevation", UiValueType::F64, "2", "Shadow depth."),
                property_with_default("radius", UiValueType::F64, "12", "Corner radius."),
            ],
            vec![event(
                "onTap",
                UiValueType::Bool,
                false,
                "Fired when the card is tapped.",
            )],
        ),
        widget(
            "Container",
            "Container",
            "layout",
            "Styled box with padding, color, and one child.",
            UiChildMode::Single,
            vec![
                property_with_default("pad", UiValueType::F64, "16", "Inner padding."),
                property_with_default(
                    "color",
                    UiValueType::Color,
                    "surface",
                    "Background color token.",
                ),
                property_with_default("radius", UiValueType::F64, "0", "Corner radius."),
            ],
            vec![],
        ),
        widget(
            "Row",
            "Row",
            "layout",
            "Horizontal arrangement of child widgets.",
            UiChildMode::Multiple,
            vec![property_with_default(
                "gap",
                UiValueType::F64,
                "8",
                "Space between children.",
            )],
            vec![],
        ),
        widget(
            "Column",
            "Column",
            "layout",
            "Vertical arrangement of child widgets.",
            UiChildMode::Multiple,
            vec![property_with_default(
                "gap",
                UiValueType::F64,
                "8",
                "Space between children.",
            )],
            vec![],
        ),
        widget(
            "Stack",
            "Stack",
            "layout",
            "Overlapping child widgets with alignment.",
            UiChildMode::Multiple,
            vec![property_with_default(
                "alignment",
                UiValueType::Str,
                "topLeft",
                "Child alignment.",
            )],
            vec![],
        ),
        widget(
            "ListView",
            "ListView",
            "layout",
            "Scrollable list with recycled children.",
            UiChildMode::None,
            vec![
                property(
                    "items",
                    UiValueType::WidgetList,
                    true,
                    "Items rendered by the builder.",
                ),
                property(
                    "itemBuilder",
                    UiValueType::Callback,
                    true,
                    "Callback producing one child per item.",
                ),
                property_with_default(
                    "recycle",
                    UiValueType::Bool,
                    "true",
                    "Reuses off-screen children.",
                ),
            ],
            vec![event(
                "onScroll",
                UiValueType::F64,
                false,
                "Fired with the current scroll offset.",
            )],
        ),
        widget(
            "GridView",
            "GridView",
            "layout",
            "Scrollable multi-column grid.",
            UiChildMode::Multiple,
            vec![
                property("columns", UiValueType::I32, true, "Number of columns."),
                property_with_default("gap", UiValueType::F64, "8", "Space between cells."),
            ],
            vec![event(
                "onScroll",
                UiValueType::F64,
                false,
                "Fired with the current scroll offset.",
            )],
        ),
        widget(
            "Image",
            "Image",
            "display",
            "Decorative or content image with fit controls.",
            UiChildMode::None,
            vec![
                property(
                    "source",
                    UiValueType::Str,
                    true,
                    "Asset URL or resource name.",
                ),
                property_with_default("fit", UiValueType::Enum, "cover", "Image fit mode."),
                property_with_default(
                    "width",
                    UiValueType::F64,
                    "-1",
                    "Explicit width or -1 for intrinsic.",
                ),
                property_with_default(
                    "height",
                    UiValueType::F64,
                    "-1",
                    "Explicit height or -1 for intrinsic.",
                ),
            ],
            vec![],
        ),
        widget(
            "Badge",
            "Badge",
            "display",
            "Small count or status marker attached to content.",
            UiChildMode::Single,
            vec![
                property("label", UiValueType::Str, true, "Badge label."),
                property_with_default("tone", UiValueType::Enum, "info", "Color tone."),
            ],
            vec![],
        ),
        widget(
            "Chip",
            "Chip",
            "input",
            "Compact selectable label.",
            UiChildMode::None,
            vec![
                property("label", UiValueType::Str, true, "Chip label."),
                property_with_default("selected", UiValueType::Bool, "false", "Selection state."),
            ],
            vec![event(
                "onTap",
                UiValueType::Bool,
                false,
                "Fired when the chip is tapped.",
            )],
        ),
        widget(
            "ProgressIndicator",
            "ProgressIndicator",
            "feedback",
            "Determinate or indeterminate progress display.",
            UiChildMode::None,
            vec![property_with_default(
                "value",
                UiValueType::F64,
                "-1",
                "Progress from 0 to 1, or -1 for indeterminate.",
            )],
            vec![],
        ),
        widget(
            "Tabs",
            "Tabs",
            "navigation",
            "Tab strip with selected index.",
            UiChildMode::None,
            vec![
                property("labels", UiValueType::WidgetList, true, "Tab labels."),
                property(
                    "selectedIndex",
                    UiValueType::I32,
                    true,
                    "Selected tab index.",
                ),
            ],
            vec![event(
                "onChanged",
                UiValueType::I32,
                true,
                "Fired when the selected tab changes.",
            )],
        ),
        widget(
            "NavigationBar",
            "NavigationBar",
            "navigation",
            "Bottom navigation destinations.",
            UiChildMode::None,
            vec![
                property(
                    "destinations",
                    UiValueType::WidgetList,
                    true,
                    "Destination labels.",
                ),
                property(
                    "selectedIndex",
                    UiValueType::I32,
                    true,
                    "Selected destination index.",
                ),
            ],
            vec![event(
                "onChanged",
                UiValueType::I32,
                true,
                "Fired when the destination changes.",
            )],
        ),
        widget(
            "Drawer",
            "Drawer",
            "overlay",
            "Side sheet containing navigation content.",
            UiChildMode::Single,
            vec![property_with_default(
                "edge",
                UiValueType::Enum,
                "start",
                "Edge anchor.",
            )],
            vec![event(
                "onDismiss",
                UiValueType::Bool,
                false,
                "Fired when the drawer closes.",
            )],
        ),
        widget(
            "Dialog",
            "Dialog",
            "overlay",
            "Modal dialog with content and confirm action.",
            UiChildMode::Single,
            vec![
                property("content", UiValueType::Widget, true, "Dialog body."),
                property_with_default("title", UiValueType::Str, "", "Dialog title."),
            ],
            vec![event(
                "onConfirm",
                UiValueType::Bool,
                true,
                "Fired when the user confirms.",
            )],
        ),
        widget(
            "ScrollView",
            "ScrollView",
            "layout",
            "Scrollable viewport around a single child.",
            UiChildMode::Single,
            vec![property_with_default(
                "axis",
                UiValueType::Enum,
                "vertical",
                "Scroll axis.",
            )],
            vec![event(
                "onScroll",
                UiValueType::F64,
                false,
                "Fired with the current scroll offset.",
            )],
        ),
    ]
}

#[derive(Clone, Copy)]
enum EntryField {
    RequiredProps,
    OptionalProps,
    RequiredEvents,
    OptionalEvents,
}

struct ReferenceEntry {
    header: String,
    category: String,
    required_props: String,
    optional_props: String,
    required_events: String,
    optional_events: String,
}

enum ReferenceMember {
    Member(String, String),
    AllTextFieldProperties,
    AllTextFieldEvents,
}

impl ReferenceEntry {
    fn new(header: String, category: String) -> Self {
        Self {
            header,
            category,
            required_props: String::new(),
            optional_props: String::new(),
            required_events: String::new(),
            optional_events: String::new(),
        }
    }
}

fn entry_buffer_mut(entry: &mut ReferenceEntry, field: EntryField) -> &mut String {
    match field {
        EntryField::RequiredProps => &mut entry.required_props,
        EntryField::OptionalProps => &mut entry.optional_props,
        EntryField::RequiredEvents => &mut entry.required_events,
        EntryField::OptionalEvents => &mut entry.optional_events,
    }
}

fn numbered_heading(line: &str) -> Option<&str> {
    let mut end = 0;
    let mut saw_digit = false;
    for (index, character) in line.char_indices() {
        if character.is_ascii_digit() || character == '.' {
            saw_digit = true;
            end = index + character.len_utf8();
        } else {
            break;
        }
    }
    if !saw_digit {
        return None;
    }
    let rest = line[end..].trim_start();
    if rest.is_empty() {
        None
    } else {
        Some(rest)
    }
}

fn category_slug(input: &str) -> String {
    let trimmed = input.trim();
    let without_number = numbered_heading(trimmed).unwrap_or(trimmed);
    let without_package = without_number
        .split('(')
        .next()
        .unwrap_or(without_number)
        .trim();
    let mut result = String::new();
    for character in without_package.chars() {
        if character.is_ascii_alphanumeric() {
            result.push(character.to_ascii_lowercase());
        } else if !result.is_empty() && !result.ends_with('_') {
            result.push('_');
        }
    }
    while result.ends_with('_') {
        result.pop();
    }
    result
}

fn pascal_case(input: &str) -> String {
    let mut result = String::new();
    let mut capitalize = true;
    for character in input.chars() {
        if character.is_ascii_alphanumeric() {
            if capitalize {
                result.extend(character.to_uppercase());
            } else {
                result.push(character);
            }
            capitalize = false;
        } else {
            capitalize = true;
        }
    }
    result
}

fn lower_camel(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect();
    let mut characters = cleaned.chars();
    match characters.next() {
        Some(first) => first.to_lowercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

fn widget_names(header: &str) -> Vec<String> {
    let name_part = header.split('(').next().unwrap_or(header).trim();
    let mut names = Vec::new();
    let mut root_base = String::new();
    for raw_part in name_part.split(" / ") {
        let raw_part = raw_part.trim();
        let stripped = raw_part.strip_prefix('@').unwrap_or(raw_part);
        let part = if stripped.starts_with('.') {
            format!("{}{}", root_base, stripped)
        } else {
            stripped.to_string()
        };
        let without_generics = part.split('<').next().unwrap_or(&part).trim();
        let name = pascal_case(without_generics);
        if name.is_empty() {
            continue;
        }
        if root_base.is_empty() {
            root_base = name.clone();
        }
        names.push(name);
    }
    names
}

fn split_commas(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut paren_depth = 0;
    let mut angle_depth = 0;
    for (index, character) in input.char_indices() {
        match character {
            '(' => paren_depth += 1,
            ')' if paren_depth > 0 => paren_depth -= 1,
            '<' => angle_depth += 1,
            '>' if angle_depth > 0 => angle_depth -= 1,
            ',' if paren_depth == 0 && angle_depth == 0 => {
                let item = input[start..index].trim();
                if !item.is_empty() {
                    result.push(item.to_string());
                }
                start = index + character.len_utf8();
            }
            _ => {}
        }
    }
    let tail = input[start..].trim();
    if !tail.is_empty() {
        result.push(tail.to_string());
    }
    result
}

fn split_member_descriptor(token: &str) -> (&str, &str) {
    let mut angle_depth = 0;
    for (index, character) in token.char_indices() {
        match character {
            '(' if angle_depth == 0 => {
                let description = token[index + character.len_utf8()..]
                    .trim_end_matches(')')
                    .trim();
                return (token[..index].trim(), description);
            }
            '<' => angle_depth += 1,
            '>' if angle_depth > 0 => angle_depth -= 1,
            _ => {}
        }
    }
    (token.trim(), "")
}

fn parse_member_tokens(input: &str) -> Vec<ReferenceMember> {
    let mut result = Vec::new();
    for token in split_commas(input) {
        let token = token.trim();
        let lowered = token.to_ascii_lowercase();
        if lowered.contains("all textfield properties") {
            result.push(ReferenceMember::AllTextFieldProperties);
            if let Some((_, tail)) = token.split_once(')') {
                let tail = tail.trim_start_matches(|character: char| {
                    character == '+' || character.is_whitespace()
                });
                if !tail.is_empty() {
                    result.extend(parse_member_tokens(tail));
                }
            }
            continue;
        }
        if lowered.contains("all textfield events") {
            result.push(ReferenceMember::AllTextFieldEvents);
            if let Some((_, tail)) = token.split_once(')') {
                let tail = tail.trim_start_matches(|character: char| {
                    character == '+' || character.is_whitespace()
                });
                if !tail.is_empty() {
                    result.extend(parse_member_tokens(tail));
                }
            }
            continue;
        }
        if token.starts_with("(None") {
            continue;
        }
        let (main, description) = split_member_descriptor(token);
        for part in main.replace('&', "/").split('/') {
            let name = lower_camel(part.split('<').next().unwrap_or(part).trim());
            if name.is_empty() || name == "none" {
                continue;
            }
            result.push(ReferenceMember::Member(name, description.to_string()));
        }
    }
    result
}

fn infer_property_type(name: &str, descriptor: &str) -> UiValueType {
    let lower_name = name.to_ascii_lowercase();
    let lower_descriptor = descriptor.to_ascii_lowercase();
    if lower_name.contains("builder")
        || lower_name.contains("callback")
        || lower_descriptor.contains("builder")
        || lower_descriptor.contains("callback")
    {
        return UiValueType::Callback;
    }
    if lower_descriptor.contains("list<widget>")
        || matches!(
            name,
            "children" | "slivers" | "actions" | "tabs" | "destinations"
        )
    {
        return UiValueType::WidgetList;
    }
    if lower_name == "child"
        || lower_name == "sliver"
        || lower_name.ends_with("child")
        || lower_descriptor.contains("widget")
    {
        return UiValueType::Widget;
    }
    if lower_name.ends_with("color") || lower_descriptor.contains("color") {
        return UiValueType::Color;
    }
    if lower_name.contains("duration") || lower_descriptor.contains("duration") {
        return UiValueType::Duration;
    }
    if lower_descriptor.contains("bool")
        || matches!(
            name,
            "autofocus"
                | "enabled"
                | "obscureText"
                | "readOnly"
                | "primary"
                | "reverse"
                | "shrinkWrap"
                | "selected"
                | "visible"
                | "offstage"
                | "pinned"
                | "floating"
                | "expanded"
                | "canPop"
                | "enableDrag"
                | "enableFeedback"
                | "forceActionsBelow"
                | "isExtended"
                | "isLabelVisible"
                | "looping"
                | "multiSelectionEnabled"
                | "showCursor"
                | "showSelectedLabels"
                | "showUnselectedLabels"
        )
    {
        return UiValueType::Bool;
    }
    if lower_descriptor.contains("double")
        || lower_descriptor.contains("float")
        || matches!(
            name,
            "width"
                | "height"
                | "size"
                | "radius"
                | "elevation"
                | "opacity"
                | "fontSize"
                | "itemExtent"
                | "minHeight"
                | "strokeWidth"
                | "min"
                | "max"
        )
    {
        return UiValueType::F64;
    }
    if lower_descriptor.contains("int")
        || matches!(
            name,
            "index"
                | "selectedIndex"
                | "currentIndex"
                | "flex"
                | "maxLines"
                | "minLines"
                | "maxLength"
                | "currentStep"
                | "initialFirstRowIndex"
                | "rowsPerPage"
                | "quarterTurns"
        )
    {
        return UiValueType::I32;
    }
    if lower_descriptor.contains("string")
        || lower_descriptor.contains("str")
        || name == "controller"
        || lower_name.ends_with("text")
        || matches!(
            name,
            "label"
                | "title"
                | "subtitle"
                | "message"
                | "hintText"
                | "placeholder"
                | "tooltip"
                | "data"
        )
    {
        return UiValueType::Str;
    }
    UiValueType::Enum
}

fn infer_event_payload(name: &str, descriptor: &str) -> UiValueType {
    let lower_name = name.to_ascii_lowercase();
    let lower_descriptor = descriptor.to_ascii_lowercase();
    if lower_descriptor.contains("bool") {
        UiValueType::Bool
    } else if lower_descriptor.contains("int") {
        UiValueType::I32
    } else if lower_descriptor.contains("double") {
        UiValueType::F64
    } else if lower_descriptor.contains("duration") {
        UiValueType::Duration
    } else if lower_descriptor.contains("datetime") || lower_descriptor.contains("string") {
        UiValueType::Str
    } else if lower_descriptor.contains("callback")
        || lower_descriptor.contains("builder")
        || lower_name.contains("builder")
    {
        UiValueType::Callback
    } else {
        UiValueType::Bool
    }
}

fn member_description(required: bool, descriptor: &str, kind: &str) -> String {
    let requirement = if required { "required" } else { "optional" };
    if descriptor.is_empty() {
        format!("{requirement} {kind}.")
    } else {
        format!("{requirement} {kind}: {descriptor}")
    }
}

fn push_property(properties: &mut Vec<UiPropertyDefinition>, candidate: UiPropertyDefinition) {
    if let Some(existing) = properties
        .iter_mut()
        .find(|item| item.name == candidate.name)
    {
        if candidate.required {
            existing.required = true;
        }
        if existing.description.is_empty() {
            existing.description = candidate.description;
        }
    } else {
        properties.push(candidate);
    }
}

fn push_event(events: &mut Vec<UiEventDefinition>, candidate: UiEventDefinition) {
    if let Some(existing) = events.iter_mut().find(|item| item.name == candidate.name) {
        if candidate.required {
            existing.required = true;
        }
        if existing.description.is_empty() {
            existing.description = candidate.description;
        }
    } else {
        events.push(candidate);
    }
}

fn property_definitions(
    input: &str,
    required: bool,
    catalog_so_far: &[UiWidgetDefinition],
) -> Vec<UiPropertyDefinition> {
    let mut properties = Vec::new();
    for member in parse_member_tokens(input) {
        match member {
            ReferenceMember::Member(name, descriptor) => {
                let value_type = infer_property_type(&name, &descriptor);
                let description = member_description(required, &descriptor, "property");
                push_property(
                    &mut properties,
                    UiPropertyDefinition {
                        name,
                        value_type,
                        required,
                        default_value: None,
                        enum_values: Vec::new(),
                        description,
                    },
                );
            }
            ReferenceMember::AllTextFieldProperties => {
                if let Some(text_field) =
                    catalog_so_far.iter().find(|item| item.name == "TextField")
                {
                    for candidate in &text_field.properties {
                        push_property(&mut properties, candidate.clone());
                    }
                }
            }
            ReferenceMember::AllTextFieldEvents => {}
        }
    }
    if !properties.iter().any(|item| item.name == "key") {
        push_property(
            &mut properties,
            UiPropertyDefinition {
                name: "key".to_string(),
                value_type: UiValueType::Str,
                required: false,
                default_value: None,
                enum_values: Vec::new(),
                description: "optional property: widget identity key.".to_string(),
            },
        );
    }
    properties
}

fn event_definitions(
    input: &str,
    required: bool,
    catalog_so_far: &[UiWidgetDefinition],
) -> Vec<UiEventDefinition> {
    let mut events = Vec::new();
    for member in parse_member_tokens(input) {
        match member {
            ReferenceMember::Member(name, descriptor) => {
                let payload = infer_event_payload(&name, &descriptor);
                let description = member_description(required, &descriptor, "event");
                push_event(
                    &mut events,
                    UiEventDefinition {
                        name,
                        payload,
                        required,
                        description,
                    },
                );
            }
            ReferenceMember::AllTextFieldEvents => {
                if let Some(text_field) =
                    catalog_so_far.iter().find(|item| item.name == "TextField")
                {
                    for candidate in &text_field.events {
                        push_event(&mut events, candidate.clone());
                    }
                }
            }
            ReferenceMember::AllTextFieldProperties => {}
        }
    }
    events
}

fn push_entry_widgets(entry: &ReferenceEntry, widgets: &mut Vec<UiWidgetDefinition>) {
    let names = widget_names(&entry.header);
    if names.is_empty() {
        return;
    }
    let mut properties = property_definitions(&entry.required_props, true, widgets);
    for candidate in property_definitions(&entry.optional_props, false, widgets) {
        push_property(&mut properties, candidate);
    }
    let mut events = event_definitions(&entry.required_events, true, widgets);
    for candidate in event_definitions(&entry.optional_events, false, widgets) {
        push_event(&mut events, candidate);
    }
    for name in names {
        widgets.push(widget(
            &name,
            &name,
            &entry.category,
            &format!("{} widget from {}.", name, entry.category),
            if properties
                .iter()
                .any(|item| item.name == "children" || item.name == "slivers")
            {
                UiChildMode::Multiple
            } else if properties
                .iter()
                .any(|item| item.name == "child" || item.name == "sliver")
            {
                UiChildMode::Single
            } else {
                UiChildMode::None
            },
            properties.clone(),
            events.clone(),
        ));
    }
}

pub fn is_widget_call_name(name: &str) -> bool {
    static WIDGET_CALLS: OnceLock<HashSet<String>> = OnceLock::new();
    // Check the Lumex UI reference catalog first (fast path)
    if WIDGET_CALLS
        .get_or_init(|| {
            widget_catalog()
                .widgets
                .into_iter()
                .map(|item| item.name)
                .collect()
        })
        .contains(name)
    {
        return true;
    }
    // Also check the lumex_std spec files (lumex.widgets.*)
    crate::lumex_widget_specs::is_lumex_std_widget(name)
}

fn parse_lumex_ui_reference() -> Vec<UiWidgetDefinition> {
    let mut widgets = Vec::new();
    let mut entry: Option<ReferenceEntry> = None;
    let mut field: Option<EntryField> = None;
    let mut category = "lumex_ui".to_string();
    for line in include_str!("../../flutter_3_47_widgets_api.txt").lines() {
        let trimmed = line.trim();
        if let Some(header) = trimmed.strip_prefix("- ") {
            if let Some(previous) = entry.take() {
                push_entry_widgets(&previous, &mut widgets);
            }
            entry = Some(ReferenceEntry::new(
                header.trim().to_string(),
                category.clone(),
            ));
            field = None;
            continue;
        }
        if trimmed.starts_with("===") {
            if let Some(previous) = entry.take() {
                push_entry_widgets(&previous, &mut widgets);
            }
            let label = trimmed.trim_matches('=').trim();
            if !label.is_empty() {
                category = category_slug(label);
            }
            field = None;
            continue;
        }
        if trimmed.starts_with("---") {
            if let Some(previous) = entry.take() {
                push_entry_widgets(&previous, &mut widgets);
            }
            field = None;
            continue;
        }
        if let Some(label) = numbered_heading(trimmed) {
            if let Some(previous) = entry.take() {
                push_entry_widgets(&previous, &mut widgets);
            }
            category = category_slug(label);
            field = None;
            continue;
        }
        if trimmed.is_empty() {
            if field.is_none() {
                if let Some(previous) = entry.take() {
                    push_entry_widgets(&previous, &mut widgets);
                }
            }
            field = None;
            continue;
        }
        let Some(current) = entry.as_mut() else {
            continue;
        };
        let parsed_field = [
            ("Required Props :", EntryField::RequiredProps),
            ("Optional Props :", EntryField::OptionalProps),
            ("Required Events:", EntryField::RequiredEvents),
            ("Optional Events:", EntryField::OptionalEvents),
        ]
        .into_iter()
        .find_map(|(prefix, parsed)| {
            trimmed
                .strip_prefix(prefix)
                .map(|rest| (parsed, rest.trim()))
        });
        if let Some((parsed, rest)) = parsed_field {
            let buffer = entry_buffer_mut(current, parsed);
            buffer.push(' ');
            buffer.push_str(rest);
            field = Some(parsed);
        } else if let Some(active) = field {
            let buffer = entry_buffer_mut(current, active);
            buffer.push(' ');
            buffer.push_str(trimmed);
        }
    }
    if let Some(previous) = entry {
        push_entry_widgets(&previous, &mut widgets);
    }
    widgets
}

#[derive(Deserialize)]
struct OfficialWidgetRecord {
    name: String,
    #[serde(default)]
    parent: String,
    #[serde(default)]
    library: String,
    #[serde(rename = "abstract", default)]
    is_abstract: bool,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
struct OfficialWidgetCatalogFile {
    #[serde(default)]
    widgets: Vec<OfficialWidgetRecord>,
}

fn official_widget(record: &OfficialWidgetRecord) -> UiWidgetDefinition {
    let child_mode = match record.parent.as_str() {
        "MultiChildRenderObjectWidget" => UiChildMode::Multiple,
        "SingleChildRenderObjectWidget" => UiChildMode::Single,
        _ => UiChildMode::None,
    };
    let mut properties = vec![property(
        "key",
        UiValueType::Widget,
        false,
        "Widget identity key.",
    )];
    match &child_mode {
        UiChildMode::Single => properties.push(property(
            "child",
            UiValueType::Widget,
            false,
            "Single child widget.",
        )),
        UiChildMode::Multiple => properties.push(property(
            "children",
            UiValueType::WidgetList,
            false,
            "Multiple child widgets.",
        )),
        UiChildMode::None => {}
    }
    let description = if record.description.trim().is_empty() {
        format!("{} widget from the Lumex UI catalog.", record.name)
    } else {
        record.description.trim().to_string()
    };
    let mut definition = widget(
        &record.name,
        &record.name,
        if record.library.is_empty() {
            "lumex_ui"
        } else {
            &record.library
        },
        &description,
        child_mode.clone(),
        properties,
        Vec::new(),
    );
    definition.parent = record.parent.clone();
    definition.library = record.library.clone();
    definition.is_abstract = record.is_abstract;
    definition
}

fn merge_official_widget(
    widgets: &mut Vec<UiWidgetDefinition>,
    known: &mut HashSet<String>,
    record: &OfficialWidgetRecord,
) {
    let candidate = official_widget(record);
    if let Some(existing) = widgets.iter_mut().find(|item| item.name == candidate.name) {
        if existing.parent.is_empty() {
            existing.parent = candidate.parent;
        }
        if existing.library.is_empty() {
            existing.library = candidate.library;
        }
        if existing.description.trim().is_empty() {
            existing.description = candidate.description;
        }
        existing.is_abstract = candidate.is_abstract;
        return;
    }
    if known.insert(candidate.name.clone()) {
        widgets.push(candidate);
    }
}

fn official_catalog_records() -> Vec<OfficialWidgetRecord> {
    let catalog: OfficialWidgetCatalogFile =
        serde_json::from_str(include_str!("../../flutter_official_widgets.json"))
            .expect("official Lumex UI widget catalog");
    catalog.widgets
}

fn official_addition_records() -> Vec<OfficialWidgetRecord> {
    serde_json::from_str(include_str!("../../flutter_3_47_widget_additions.json"))
        .expect("widget additions")
}

pub fn material_icon_catalog() -> MaterialIconCatalog {
    serde_json::from_str(include_str!("../../flutter_material_icons.json"))
        .expect("Lumex Material icon catalog")
}

pub fn material_color_catalog() -> MaterialColorCatalog {
    serde_json::from_str(include_str!("../../flutter_material_colors.json"))
        .expect("Lumex Material color catalog")
}

/// Resolves a Material color name to RGB: `"blueGrey.400"` (family.shade) or a plain
/// name such as `"white"`. Returns `None` for unknown names.
/// Resolves a Material colour name to RGB. Accepts `"white"`, `"Colors.white"`, a swatch family
/// with no shade (`"teal"` → its base colour), and a shade (`"blue.shade700"`, `"blue.700"`).
pub fn material_color_rgb(name: &str) -> Option<(u8, u8, u8)> {
    static CATALOG: std::sync::OnceLock<MaterialColorCatalog> = std::sync::OnceLock::new();
    let catalog = CATALOG.get_or_init(material_color_catalog);
    let name = name.strip_prefix("Colors.").unwrap_or(name);
    let hex = match name.split_once('.') {
        Some((family, shade)) => {
            let shade: u32 = shade.strip_prefix("shade").unwrap_or(shade).parse().ok()?;
            let swatch = catalog.swatches.iter().find(|s| s.name == family)?;
            &swatch.shades.iter().find(|s| s.shade == shade)?.hex
        }
        None => match catalog.colors.iter().find(|c| c.name == name) {
            Some(color) => &color.hex,
            None => &catalog.swatches.iter().find(|s| s.name == name)?.base_hex,
        },
    };
    parse_argb_hex(hex)
}

/// The ligature text for a Lumex icon name: `"ten_k"` → `"10k"`, `"menu"` → `"menu"`.
/// Returns the name itself when the catalog has no entry for it.
pub fn material_icon_text(name: &str) -> String {
    static CATALOG: std::sync::OnceLock<MaterialIconCatalog> = std::sync::OnceLock::new();
    let catalog = CATALOG.get_or_init(material_icon_catalog);
    catalog
        .icons
        .iter()
        .find(|icon| icon.name == name && icon.style == "filled")
        .map(|icon| icon.icon_name.clone())
        .unwrap_or_else(|| name.to_string())
}

/// Maps a Lumex icon name (`"menu"`, `"play_arrow"`) to its codepoint in the filled
/// Material Icons font. Returns `None` for unknown names.
pub fn material_icon_codepoint(name: &str) -> Option<char> {
    static CATALOG: std::sync::OnceLock<MaterialIconCatalog> = std::sync::OnceLock::new();
    let catalog = CATALOG.get_or_init(material_icon_catalog);
    catalog
        .icons
        .iter()
        .find(|icon| icon.name == name && icon.style == "filled")
        .and_then(|icon| char::from_u32(icon.codepoint))
}

fn parse_argb_hex(hex: &str) -> Option<(u8, u8, u8)> {
    let digits = hex.trim_start_matches('#');
    let rgb = if digits.len() == 8 { &digits[2..] } else { digits };
    if rgb.len() != 6 {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&rgb[range], 16).ok();
    Some((channel(0..2)?, channel(2..4)?, channel(4..6)?))
}

#[cfg(test)]
mod material_color_name_tests {
    use super::material_color_rgb;

    #[test]
    fn material_color_names_resolve_to_the_palette() {
        // blueGrey.100 = #FFCFD8DC, green.400 = #FF66BB6A (Material palette).
        assert_eq!(material_color_rgb("blueGrey.100"), Some((0xCF, 0xD8, 0xDC)));
        assert_eq!(material_color_rgb("green.400"), Some((0x66, 0xBB, 0x6A)));
        assert_eq!(material_color_rgb("white"), Some((0xFF, 0xFF, 0xFF)));
        assert_eq!(material_color_rgb("notAColor.400"), None);
        assert_eq!(material_color_rgb("blueGrey.999"), None);
    }

    #[test]
    fn material_icon_names_map_to_font_codepoints() {
        use super::material_icon_codepoint;
        // Codepoints from flutter_material_icons.json (the catalog the SDK ships).
        assert_eq!(material_icon_codepoint("add"), Some('\u{e047}'));
        assert_eq!(material_icon_codepoint("menu"), Some('\u{e3dc}'));
        assert_eq!(material_icon_codepoint("not_an_icon"), None);
    }
}

pub fn widget_catalog() -> UiWidgetCatalog {
    let mut widgets = parse_lumex_ui_reference();
    let mut known: HashSet<String> = widgets.iter().map(|item| item.name.clone()).collect();
    for candidate in lumex_baseline_widgets() {
        if known.insert(candidate.name.clone()) {
            widgets.push(candidate);
        }
    }
    for record in official_catalog_records() {
        merge_official_widget(&mut widgets, &mut known, &record);
    }
    for record in official_addition_records() {
        merge_official_widget(&mut widgets, &mut known, &record);
    }
    UiWidgetCatalog {
        version: "3.47.0".to_string(),
        widget_count: widgets.len(),
        widgets,
        material_icons: material_icon_catalog(),
        material_colors: material_color_catalog(),
    }
}

pub fn validate_usage(request: &WidgetUsageRequest) -> WidgetUsageValidation {
    let catalog = widget_catalog();
    let Some(definition) = catalog
        .widgets
        .iter()
        .find(|item| item.name == request.widget)
    else {
        return WidgetUsageValidation {
            widget: request.widget.clone(),
            found: false,
            valid: false,
            missing_required_properties: Vec::new(),
            missing_required_events: Vec::new(),
            unknown_properties: request.properties.clone(),
            unknown_events: request.events.clone(),
        };
    };
    let known_properties: HashSet<&str> = definition
        .properties
        .iter()
        .map(|item| item.name.as_str())
        .collect();
    let known_events: HashSet<&str> = definition
        .events
        .iter()
        .map(|item| item.name.as_str())
        .collect();
    let requested_properties: HashSet<&str> = request
        .properties
        .iter()
        .map(|item| item.as_str())
        .collect();
    let requested_events: HashSet<&str> = request.events.iter().map(|item| item.as_str()).collect();
    let missing_required_properties = definition
        .properties
        .iter()
        .filter(|item| item.required && !requested_properties.contains(item.name.as_str()))
        .map(|item| item.name.clone())
        .collect::<Vec<_>>();
    let missing_required_events = definition
        .events
        .iter()
        .filter(|item| item.required && !requested_events.contains(item.name.as_str()))
        .map(|item| item.name.clone())
        .collect::<Vec<_>>();
    let unknown_properties = request
        .properties
        .iter()
        .filter(|item| !known_properties.contains(item.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_events = request
        .events
        .iter()
        .filter(|item| !known_events.contains(item.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let valid = missing_required_properties.is_empty()
        && missing_required_events.is_empty()
        && unknown_properties.is_empty()
        && unknown_events.is_empty();
    WidgetUsageValidation {
        widget: request.widget.clone(),
        found: true,
        valid,
        missing_required_properties,
        missing_required_events,
        unknown_properties,
        unknown_events,
    }
}

pub async fn catalog_handler() -> impl IntoResponse {
    Json(widget_catalog())
}

pub async fn material_icons_handler() -> impl IntoResponse {
    Json(material_icon_catalog())
}

pub async fn material_colors_handler() -> impl IntoResponse {
    Json(material_color_catalog())
}

pub async fn validate_handler(Json(request): Json<WidgetUsageRequest>) -> impl IntoResponse {
    Json(validate_usage(&request))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_uses_pascal_case_widget_names() {
        let catalog = widget_catalog();
        assert_eq!(catalog.widget_count, catalog.widgets.len());
        assert!(catalog.widgets.iter().all(|item| {
            let mut bytes = item.name.bytes();
            matches!(bytes.next(), Some(first) if first.is_ascii_uppercase())
                && bytes.all(|byte| byte.is_ascii_alphanumeric())
                && item.lumex_call == item.name
        }));
    }

    #[test]
    fn widget_calls_use_pascal_case_names() {
        assert!(is_widget_call_name("ElevatedButton"));
        assert!(is_widget_call_name("TextField"));
        assert!(!is_widget_call_name("lx_elevated_button"));
        assert!(!is_widget_call_name("text_field"));
    }

    #[test]
    fn catalog_includes_properties_events_and_required_flags() {
        let catalog = widget_catalog();
        let button = catalog
            .widgets
            .iter()
            .find(|item| item.name == "ElevatedButton")
            .expect("ElevatedButton widget");
        assert!(button
            .properties
            .iter()
            .any(|item| item.name == "child" && item.required));
        assert!(button
            .properties
            .iter()
            .any(|item| item.name == "style" && !item.required));
        assert!(button
            .events
            .iter()
            .any(|item| item.name == "onPressed" && item.required));
        assert!(catalog
            .widgets
            .iter()
            .any(|item| item.name == "TextField" && item.events.len() >= 2));
    }

    #[test]
    fn catalog_includes_lumex_ui_3_47_reference_widgets() {
        let catalog = widget_catalog();
        assert!(catalog.widget_count >= 235);
        for name in [
            "Preview",
            "MaterialUiCompatibilityBridge",
            "FlViewRenderer",
            "SelectableRegion",
            "ReorderableListViewBuilder",
            "FloatingActionButtonExtended",
            "CupertinoListSectionInsetGrouped",
            "CupertinoSliverRefreshControl",
        ] {
            assert!(
                catalog.widgets.iter().any(|item| item.name == name),
                "missing widget {name}"
            );
        }
        let lumex_widgets = parse_lumex_ui_reference();
        assert!(lumex_widgets
            .iter()
            .filter(|item| item.name != "Dismissible")
            .all(|item| item
                .properties
                .iter()
                .any(|property| property.name == "key" && !property.required)));
        assert!(lumex_widgets
            .iter()
            .find(|item| item.name == "Dismissible")
            .expect("Dismissible widget")
            .properties
            .iter()
            .any(|property| property.name == "key" && property.required));
    }

    #[test]
    fn catalog_includes_official_lumex_ui_catalog() {
        let catalog = widget_catalog();
        assert!(
            catalog.widget_count >= 543,
            "expected full official catalog plus 3.47 additions, got {}",
            catalog.widget_count
        );
        for name in [
            "TreeSliver",
            "CarouselView",
            "ClipRSuperellipse",
            "CupertinoExpansionTile",
            "DropdownMenuFormField",
            "RadioGroup",
            "SensitiveContent",
            "CupertinoMenuAnchor",
        ] {
            assert!(
                catalog.widgets.iter().any(|item| item.name == name),
                "missing widget {name}"
            );
        }
        let elevated = catalog
            .widgets
            .iter()
            .find(|item| item.name == "ElevatedButton")
            .expect("ElevatedButton widget");
        assert_eq!(elevated.library, "material");
        assert!(!elevated.parent.is_empty());
        let tree_sliver = catalog
            .widgets
            .iter()
            .find(|item| item.name == "TreeSliver")
            .expect("TreeSliver widget");
        assert_eq!(tree_sliver.library, "widgets");
        assert_eq!(tree_sliver.parent, "StatefulWidget");
        assert!(catalog
            .widgets
            .iter()
            .any(|item| item.name == "ParentDataWidget" && item.is_abstract));
    }

    #[test]
    fn text_form_field_inherits_text_field_members() {
        let catalog = widget_catalog();
        let text_form_field = catalog
            .widgets
            .iter()
            .find(|item| item.name == "TextFormField")
            .expect("TextFormField widget");
        assert!(text_form_field
            .properties
            .iter()
            .any(|item| item.name == "controller"));
        assert!(text_form_field
            .properties
            .iter()
            .any(|item| item.name == "initialValue"));
        assert!(text_form_field
            .events
            .iter()
            .any(|item| item.name == "onChanged"));
        assert!(text_form_field
            .events
            .iter()
            .any(|item| item.name == "onSaved"));
    }

    #[test]
    fn validate_usage_reports_missing_required_members() {
        let result = validate_usage(&WidgetUsageRequest {
            widget: "ElevatedButton".to_string(),
            properties: vec!["child".to_string()],
            events: Vec::new(),
        });
        assert!(result.found);
        assert!(!result.valid);
        assert!(result
            .missing_required_events
            .contains(&"onPressed".to_string()));
        assert!(result.missing_required_properties.is_empty());
    }

    #[test]
    fn validate_usage_rejects_unknown_members() {
        let result = validate_usage(&WidgetUsageRequest {
            widget: "Text".to_string(),
            properties: vec!["data".to_string(), "onClick".to_string()],
            events: vec!["onTap".to_string()],
        });
        assert!(!result.valid);
        assert_eq!(result.unknown_properties, vec!["onClick".to_string()]);
        assert_eq!(result.unknown_events, vec!["onTap".to_string()]);
    }

    #[test]
    fn validate_usage_accepts_complete_usage() {
        let result = validate_usage(&WidgetUsageRequest {
            widget: "ElevatedButton".to_string(),
            properties: vec!["child".to_string(), "style".to_string()],
            events: vec!["onPressed".to_string()],
        });
        assert!(result.found);
        assert!(result.valid);
    }

    #[test]
    fn validate_usage_reports_missing_widget() {
        let result = validate_usage(&WidgetUsageRequest {
            widget: "MissingWidget".to_string(),
            properties: Vec::new(),
            events: Vec::new(),
        });
        assert!(!result.found);
        assert!(!result.valid);
    }

    #[test]
    fn widget_catalog_includes_all_lumex_material_icons() {
        let catalog = widget_catalog().material_icons;
        assert_eq!(catalog.icon_count, catalog.icons.len());
        assert!(catalog.icons.len() >= 7999);
        let home = catalog
            .icons
            .iter()
            .find(|item| item.native_constant == "Icons.home")
            .expect("Icons.home");
        assert_eq!(home.codepoint, 0xe318);
        assert_eq!(home.style, "filled");
        assert!(catalog.icons.iter().any(|item| item.style == "outlined"));
        assert!(catalog.icons.iter().any(|item| item.style == "rounded"));
        assert!(catalog.icons.iter().any(|item| item.style == "sharp"));
    }

    #[test]
    fn widget_catalog_includes_all_lumex_material_colors() {
        let catalog = widget_catalog().material_colors;
        let shade_count: usize = catalog.swatches.iter().map(|item| item.shades.len()).sum();
        assert_eq!(catalog.color_count, catalog.colors.len() + shade_count);
        assert!(catalog
            .colors
            .iter()
            .any(|item| item.native_constant == "Colors.black" && item.hex == "#FF000000"));
        let red_500 = catalog
            .swatches
            .iter()
            .find(|item| item.name == "red")
            .and_then(|item| item.shades.iter().find(|shade| shade.shade == 500))
            .expect("Colors.red.shade500");
        assert_eq!(red_500.native_constant, "Colors.red.shade500");
        assert_eq!(red_500.index_expression, "Colors.red[500]");
        assert_eq!(red_500.hex, "#FFF44336");
    }
}

#[cfg(test)]
mod material_color_resolution_tests {
    use super::material_color_rgb;

    #[test]
    fn named_colors_resolve_in_every_spelling() {
        assert_eq!(material_color_rgb("white"), Some((255, 255, 255)));
        assert_eq!(material_color_rgb("Colors.white"), Some((255, 255, 255)));
        assert_eq!(material_color_rgb("teal"), material_color_rgb("teal.shade500"));
        assert!(material_color_rgb("red").is_some());
        assert_eq!(material_color_rgb("blue.shade700"), Some((25, 118, 210)));
        assert_eq!(material_color_rgb("blue.700"), Some((25, 118, 210)));
        assert_eq!(material_color_rgb("not_a_color"), None);
    }
}
