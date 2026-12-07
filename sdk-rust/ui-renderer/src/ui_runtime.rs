use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetPlatform {
    Android,
    Ios,
    Windows,
    Macos,
    Linux,
    Harmonyos,
    Web,
    Embedded,
}

impl TargetPlatform {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "android" => Ok(Self::Android),
            "ios" => Ok(Self::Ios),
            "windows" => Ok(Self::Windows),
            "macos" => Ok(Self::Macos),
            "linux" => Ok(Self::Linux),
            "harmonyos" | "harmony" => Ok(Self::Harmonyos),
            "web" => Ok(Self::Web),
            "embedded" | "embedded/iot" | "iot" => Ok(Self::Embedded),
            _ => Err(format!("unsupported UI platform '{value}'")),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WidgetKind {
    Column,
    Row,
    Text,
    Button,
    Card,
    Surface,
    Padding,
    Center,
    Divider,
    Spacer,
    Wrap,
    Stack,
    Custom,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WidgetNode {
    pub kind: WidgetKind,
    pub name: String,
    pub text: Option<String>,
    pub properties: BTreeMap<String, String>,
    pub events: BTreeMap<String, String>,
    pub children: Vec<WidgetNode>,
    pub child_slots: BTreeMap<String, Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayoutNode {
    pub kind: WidgetKind,
    pub name: String,
    pub text: Option<String>,
    pub properties: BTreeMap<String, String>,
    pub events: BTreeMap<String, String>,
    pub bounds: LayoutRect,
    pub children: Vec<LayoutNode>,
    pub child_slots: BTreeMap<String, Vec<usize>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractValueType {
    Any,
    String,
    Integer,
    Number,
    Boolean,
    Color,
    Callback,
    Enum,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractMember {
    pub name: String,
    pub value_type: ContractValueType,
    pub required: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChildMode {
    None,
    Single,
    Multiple,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChildSlotContract {
    pub name: String,
    pub mode: ChildMode,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WidgetContract {
    pub name: String,
    pub properties: Vec<ContractMember>,
    pub events: Vec<ContractMember>,
    pub child_slots: Vec<ChildSlotContract>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeTokens {
    pub platform: TargetPlatform,
    pub accent: String,
    pub background: String,
    pub surface: String,
    pub text: String,
    pub muted_text: String,
    pub border: String,
    pub radius_dp: f32,
    pub spacing_dp: f32,
    pub font_size_dp: f32,
    pub animation_duration_ms: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Easing {
    Linear,
    EaseOut,
    EaseInOut,
    Spring,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnimationSpec {
    pub duration_ms: u32,
    pub easing: Easing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UiDocument {
    pub screen: String,
    pub platform: TargetPlatform,
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub theme: ThemeTokens,
    pub animation: AnimationSpec,
    pub root: LayoutNode,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(dead_code)]
pub struct UiEvent {
    pub screen: String,
    pub widget: String,
    pub widget_id: Option<String>,
    pub name: String,
    pub handler: String,
    pub payload: BTreeMap<String, String>,
}

struct SourceLine {
    number: usize,
    indent: usize,
    text: String,
}

pub fn compile_ui(
    source: &str,
    platform: TargetPlatform,
    viewport_width: f32,
    viewport_height: f32,
    dark_mode: bool,
) -> Result<UiDocument, String> {
    compile_ui_with_contracts(
        source,
        platform,
        viewport_width,
        viewport_height,
        dark_mode,
        &[],
    )
}

pub fn compile_ui_with_contracts(
    source: &str,
    platform: TargetPlatform,
    viewport_width: f32,
    viewport_height: f32,
    dark_mode: bool,
    contracts: &[WidgetContract],
) -> Result<UiDocument, String> {
    if !viewport_width.is_finite()
        || !viewport_height.is_finite()
        || viewport_width <= 0.0
        || viewport_height <= 0.0
    {
        return Err("viewport dimensions must be finite and greater than zero".to_string());
    }

    let (screen, body) = parse_screen_source(source)?;
    let mut index = 0;
    let nodes = parse_children(&body, &mut index, body[0].indent, contracts)?;
    if index != body.len() {
        return Err(format!(
            "line {}: invalid indentation in screen body",
            body[index].number
        ));
    }
    if !contracts.is_empty() {
        validate_contracts(&nodes, contracts)?;
    }
    let root = if nodes.len() == 1
        && matches!(
            nodes[0].kind,
            WidgetKind::Column
                | WidgetKind::Row
                | WidgetKind::Card
                | WidgetKind::Surface
                | WidgetKind::Padding
                | WidgetKind::Center
                | WidgetKind::Stack
        ) {
        nodes.into_iter().next().expect("single root node")
    } else {
        WidgetNode {
            kind: WidgetKind::Column,
            name: "Column".to_string(),
            text: None,
            properties: BTreeMap::new(),
            events: BTreeMap::new(),
            children: nodes,
            child_slots: BTreeMap::new(),
        }
    };
    let theme = theme_tokens(platform, dark_mode);
    let bounds = LayoutRect {
        x: theme.spacing_dp,
        y: theme.spacing_dp,
        width: (viewport_width - theme.spacing_dp * 2.0).max(0.0),
        height: (viewport_height - theme.spacing_dp * 2.0).max(0.0),
    };
    let root = layout_node(&root, bounds, &theme);
    Ok(UiDocument {
        screen,
        platform,
        viewport_width,
        viewport_height,
        animation: AnimationSpec {
            duration_ms: theme.animation_duration_ms,
            easing: Easing::EaseOut,
        },
        theme,
        root,
    })
}

fn validate_contracts(nodes: &[WidgetNode], contracts: &[WidgetContract]) -> Result<(), String> {
    for node in nodes {
        let contract = contracts
            .iter()
            .find(|contract| contract.name == node.name)
            .ok_or_else(|| format!("widget '{}' has no registered contract", node.name))?;
        validate_members(
            &node.name,
            "property",
            &node.properties,
            &contract.properties,
        )?;
        validate_members(&node.name, "event", &node.events, &contract.events)?;

        for (slot_name, indices) in &node.child_slots {
            let slot = contract
                .child_slots
                .iter()
                .find(|slot| slot.name == *slot_name)
                .ok_or_else(|| {
                    format!(
                        "widget '{}' has unknown child slot '{slot_name}'",
                        node.name
                    )
                })?;
            if slot.mode == ChildMode::Single && indices.len() > 1 {
                return Err(format!(
                    "widget '{}' child slot '{}' accepts at most one child",
                    node.name, slot.name
                ));
            }
        }
        for slot in &contract.child_slots {
            if slot.required && node.child_slots.get(&slot.name).map_or(true, Vec::is_empty) {
                return Err(format!(
                    "widget '{}' is missing required child slot '{}'",
                    node.name, slot.name
                ));
            }
        }
        validate_contracts(&node.children, contracts)?;
    }
    Ok(())
}

fn validate_members(
    widget: &str,
    member_kind: &str,
    values: &BTreeMap<String, String>,
    definitions: &[ContractMember],
) -> Result<(), String> {
    let allows_undocumented_members = definitions.iter().any(|definition| definition.name == "*");
    for definition in definitions
        .iter()
        .filter(|definition| definition.name != "*")
    {
        let Some(value) = values.get(&definition.name) else {
            if definition.required {
                return Err(format!(
                    "widget '{widget}' is missing required {member_kind} '{}'",
                    definition.name
                ));
            }
            continue;
        };
        if !is_valid_contract_value(value, definition.value_type) {
            return Err(format!(
                "widget '{widget}' has invalid {member_kind} '{}' for {:?}",
                definition.name, definition.value_type
            ));
        }
    }
    if !allows_undocumented_members {
        if let Some(name) = values.keys().find(|name| {
            !definitions
                .iter()
                .any(|definition| definition.name == **name)
                && !(member_kind == "property" && is_state_binding_property(name))
        }) {
            return Err(format!(
                "widget '{widget}' has unknown {member_kind} '{name}'"
            ));
        }
    }
    Ok(())
}

fn is_state_binding_property(name: &str) -> bool {
    matches!(
        name,
        "bindText" | "bindValue" | "bindChecked" | "bindVisible" | "bindEnabled"
    )
}

fn is_valid_contract_value(value: &str, value_type: ContractValueType) -> bool {
    let value = value.trim();
    match value_type {
        ContractValueType::Any => !value.is_empty(),
        ContractValueType::String => is_quoted_string(value),
        ContractValueType::Integer => value.parse::<i64>().is_ok(),
        ContractValueType::Number => value.parse::<f64>().is_ok_and(f64::is_finite),
        ContractValueType::Boolean => matches!(value, "true" | "false"),
        ContractValueType::Color => {
            is_quoted_string(value)
                || value.starts_with('#')
                || value
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '_')
        }
        ContractValueType::Callback => {
            !value.is_empty()
                && value.chars().all(|character| {
                    !character.is_control() || matches!(character, '\n' | '\r' | '\t')
                })
        }
        ContractValueType::Enum => {
            is_quoted_string(value)
                || value
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '_')
        }
    }
}

fn is_quoted_string(value: &str) -> bool {
    value.starts_with('"') && parse_string_literal(value).is_ok()
}

fn parse_screen_source(source: &str) -> Result<(String, Vec<SourceLine>), String> {
    let mut screen = None;
    let mut screen_indent = 0;
    let mut screen_line = 0;
    let mut body = Vec::new();
    let mut in_screen = false;

    for (index, raw_line) in source.lines().enumerate() {
        let line_number = index + 1;
        if raw_line.contains('\t') {
            return Err(format!(
                "line {line_number}: tabs are not allowed in UI indentation"
            ));
        }
        let indent = raw_line.len() - raw_line.trim_start_matches(' ').len();
        let content = raw_line[indent..].trim_end();
        if content.is_empty() || content.starts_with("module ") {
            continue;
        }

        if let Some(name) = content
            .strip_prefix("pub screen ")
            .or_else(|| content.strip_prefix("screen "))
        {
            if screen.is_some() {
                return Err(format!(
                    "line {line_number}: only one screen is supported per file"
                ));
            }
            if name.is_empty()
                || !name.chars().enumerate().all(|(i, ch)| {
                    ch == '_' || ch.is_ascii_alphanumeric() && (i > 0 || !ch.is_ascii_digit())
                })
            {
                return Err(format!("line {line_number}: invalid screen name"));
            }
            screen = Some(name.to_string());
            screen_indent = indent;
            screen_line = line_number;
            in_screen = true;
            continue;
        }

        if in_screen {
            if indent <= screen_indent {
                break;
            }
            body.push(SourceLine {
                number: line_number,
                indent,
                text: content.to_string(),
            });
        }
    }

    let screen = screen.ok_or_else(|| "no 'pub screen' declaration found".to_string())?;
    if body.is_empty() {
        return Err(format!("line {screen_line}: screen body is empty"));
    }
    if body[0].indent != screen_indent + 4 {
        return Err(format!(
            "line {}: screen body must be indented by four spaces",
            body[0].number
        ));
    }
    Ok((screen, body))
}

fn parse_children(
    lines: &[SourceLine],
    index: &mut usize,
    indent: usize,
    contracts: &[WidgetContract],
) -> Result<Vec<WidgetNode>, String> {
    let mut children = Vec::new();
    while let Some(line) = lines.get(*index) {
        if line.indent < indent {
            break;
        }
        if line.indent > indent {
            return Err(format!("line {}: unexpected indentation", line.number));
        }
        children.push(parse_node(lines, index, indent, contracts)?);
    }
    Ok(children)
}

fn parse_node(
    lines: &[SourceLine],
    index: &mut usize,
    indent: usize,
    contracts: &[WidgetContract],
) -> Result<WidgetNode, String> {
    let line = &lines[*index];
    let line_number = line.number;
    let (widget_name, remainder) = line
        .text
        .split_once(' ')
        .map_or((line.text.as_str(), ""), |(name, rest)| (name, rest.trim()));
    if widget_name.is_empty()
        || !widget_name.chars().enumerate().all(|(index, character)| {
            character == '_'
                || character == '.'
                || character.is_ascii_alphanumeric() && (index > 0 || !character.is_ascii_digit())
        })
    {
        return Err(format!(
            "line {}: unsupported widget '{}'",
            line.number, line.text
        ));
    }

    let kind = match widget_name.to_ascii_lowercase().as_str() {
        "column" => WidgetKind::Column,
        "row" => WidgetKind::Row,
        "text" => WidgetKind::Text,
        "button" => WidgetKind::Button,
        "card" => WidgetKind::Card,
        "surface" => WidgetKind::Surface,
        "padding" => WidgetKind::Padding,
        "center" => WidgetKind::Center,
        "divider" => WidgetKind::Divider,
        "spacer" => WidgetKind::Spacer,
        "wrap" => WidgetKind::Wrap,
        "stack" => WidgetKind::Stack,
        _ => WidgetKind::Custom,
    };
    let name = match kind {
        WidgetKind::Column => "Column",
        WidgetKind::Row => "Row",
        WidgetKind::Text => "Text",
        WidgetKind::Button => "Button",
        WidgetKind::Card => "Card",
        WidgetKind::Surface => "Surface",
        WidgetKind::Padding => "Padding",
        WidgetKind::Center => "Center",
        WidgetKind::Divider => "Divider",
        WidgetKind::Spacer => "Spacer",
        WidgetKind::Wrap => "Wrap",
        WidgetKind::Stack => "Stack",
        WidgetKind::Custom => widget_name,
    };
    let text =
        if !remainder.is_empty() {
            if matches!(kind, WidgetKind::Text | WidgetKind::Button) {
                Some(parse_string_literal(remainder).map_err(|error| {
                    format!("line {line_number}: invalid widget string: {error}")
                })?)
            } else {
                return Err(format!(
                    "line {line_number}: only text and button accept positional string content"
                ));
            }
        } else {
            None
        };

    *index += 1;
    let mut node = WidgetNode {
        kind,
        name: name.to_string(),
        text,
        properties: BTreeMap::new(),
        events: BTreeMap::new(),
        children: Vec::new(),
        child_slots: BTreeMap::new(),
    };
    let child_indent = indent + 4;
    while let Some(body_line) = lines.get(*index) {
        if body_line.indent < child_indent {
            if body_line.indent > indent {
                return Err(format!(
                    "line {}: nested entries must be indented by four spaces",
                    body_line.number
                ));
            }
            break;
        }
        if body_line.indent > child_indent {
            return Err(format!(
                "line {}: nested entries must be indented by four spaces",
                body_line.number
            ));
        }

        if let Some(slot_name) = parse_slot_declaration(&body_line.text) {
            *index += 1;
            let slot_indent = child_indent + 4;
            let slot_children = parse_children(lines, index, slot_indent, contracts)?;
            let slot_indices = node.child_slots.entry(slot_name).or_default();
            for child in slot_children {
                slot_indices.push(node.children.len());
                node.children.push(child);
            }
            continue;
        }

        if let Some((name, value)) = parse_member_declaration(&body_line.text) {
            let is_contract_event = contracts
                .iter()
                .find(|contract| contract.name == node.name)
                .map_or(false, |contract| {
                    contract.events.iter().any(|event| event.name == name)
                });
            let is_event = is_event_name(name) || is_contract_event;
            let mut raw_value = value.to_string();
            *index += 1;
            if is_event && value.trim_end().ends_with("=>") {
                let mut has_body = false;
                while let Some(callback_line) = lines.get(*index) {
                    if callback_line.indent <= child_indent {
                        break;
                    }
                    raw_value.push('\n');
                    raw_value.push_str(&callback_line.text);
                    has_body = true;
                    *index += 1;
                }
                if !has_body {
                    return Err(format!(
                        "line {}: event callback body is empty",
                        body_line.number
                    ));
                }
            }
            let target = if is_event {
                &mut node.events
            } else {
                &mut node.properties
            };
            if target.insert(name.to_string(), raw_value).is_some() {
                return Err(format!(
                    "line {}: duplicate member '{}'",
                    body_line.number, name
                ));
            }
            continue;
        }

        let child = parse_node(lines, index, child_indent, contracts)?;
        let contract_slot = contracts
            .iter()
            .find(|contract| contract.name == node.name)
            .and_then(|contract| {
                contract
                    .child_slots
                    .iter()
                    .find(|slot| matches!(slot.name.as_str(), "child" | "children"))
                    .map(|slot| slot.name.as_str())
            });
        let slot_name = contract_slot.unwrap_or_else(|| {
            if matches!(
                kind,
                WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding | WidgetKind::Center
            ) {
                "child"
            } else {
                "children"
            }
        });
        let indices = node.child_slots.entry(slot_name.to_string()).or_default();
        indices.push(node.children.len());
        node.children.push(child);
    }

    let content_properties: &[&str] = if kind == WidgetKind::Button {
        &["label"]
    } else if kind == WidgetKind::Text {
        &["value", "text", "data"]
    } else {
        &[]
    };
    let explicitly_set_content = content_properties
        .iter()
        .filter_map(|name| node.properties.get(*name).map(|value| (*name, value)))
        .collect::<Vec<_>>();
    if node.text.is_some() {
        if let Some((content_property, _)) = explicitly_set_content.first() {
            return Err(format!(
                "line {line_number}: positional text duplicates property '{content_property}'"
            ));
        }
    } else {
        if explicitly_set_content.len() > 1 {
            return Err(format!(
                "line {line_number}: text content must be declared using only one of {}",
                content_properties.join(", ")
            ));
        }
        if let Some((content_property, raw)) = explicitly_set_content.first() {
            node.text = Some(parse_string_literal(raw).map_err(|error| {
                format!("line {line_number}: '{content_property}' must be a quoted string: {error}")
            })?);
        }
    }
    if let Some(text) = &node.text {
        if !content_properties.is_empty() {
            let raw = explicitly_set_content
                .first()
                .map(|(_, value)| (*value).clone())
                .unwrap_or_else(|| quote_lumex_string(text));
            for content_property in content_properties {
                node.properties
                    .entry((*content_property).to_string())
                    .or_insert_with(|| raw.clone());
            }
        }
    }

    let wrapper_slot = node
        .child_slots
        .get("child")
        .or_else(|| node.child_slots.get("children"));
    if contracts.is_empty()
        && matches!(
            kind,
            WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding | WidgetKind::Center
        )
        && wrapper_slot.map_or(0, Vec::len) > 1
    {
        return Err(format!(
            "line {line_number}: {kind:?} must contain exactly one widget"
        ));
    }
    if contracts.is_empty()
        && matches!(
            kind,
            WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding | WidgetKind::Center
        )
        && node.children.is_empty()
    {
        return Err(format!(
            "line {line_number}: {kind:?} must contain a widget"
        ));
    }
    Ok(node)
}

fn parse_member_declaration(value: &str) -> Option<(&str, &str)> {
    let (name, value) = value.split_once(':')?;
    let name = name.trim();
    let value = value.trim();
    if name.is_empty()
        || !name.chars().enumerate().all(|(index, character)| {
            character == '_'
                || character.is_ascii_alphanumeric() && (index > 0 || !character.is_ascii_digit())
        })
        || value.is_empty()
    {
        return None;
    }
    Some((name, value))
}

fn parse_slot_declaration(value: &str) -> Option<String> {
    let value = value.trim();
    if let Some(name) = value
        .strip_prefix("slot ")
        .and_then(|value| value.strip_suffix(':'))
    {
        let name = name.trim();
        if !name.is_empty()
            && name
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            return Some(name.to_string());
        }
        return None;
    }
    match value {
        "child:" => Some("child".to_string()),
        "children:" => Some("children".to_string()),
        _ => None,
    }
}

fn is_event_name(name: &str) -> bool {
    name.strip_prefix("on")
        .and_then(|suffix| suffix.chars().next())
        .map_or(false, |first| first == '_' || first.is_ascii_uppercase())
}

fn quote_lumex_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                use std::fmt::Write as _;
                write!(output, "\\u{:04x}", character as u32)
                    .expect("writing to a String cannot fail");
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

pub fn parse_string_literal(literal: &str) -> Result<String, String> {
    let chars: Vec<char> = literal.chars().collect();
    if chars.len() < 2 || chars[0] != '"' || chars[chars.len() - 1] != '"' {
        return Err("expected a quoted string".to_string());
    }

    let mut output = String::new();
    let mut index = 1;
    while index < chars.len() - 1 {
        let current = chars[index];
        if current == '"' {
            return Err("unescaped quote".to_string());
        }
        if current != '\\' {
            if current <= '\u{1f}' {
                return Err("unescaped control character".to_string());
            }
            output.push(current);
            index += 1;
            continue;
        }

        index += 1;
        let escaped = *chars
            .get(index)
            .filter(|_| index < chars.len() - 1)
            .ok_or_else(|| "incomplete escape".to_string())?;
        match escaped {
            '"' => output.push('"'),
            '\\' => output.push('\\'),
            '/' => output.push('/'),
            'b' => output.push('\u{0008}'),
            'f' => output.push('\u{000c}'),
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            'u' => {
                let high = parse_hex_quad(&chars, index + 1)?;
                index += 4;
                let scalar = if (0xd800..=0xdbff).contains(&high) {
                    if chars.get(index + 1) != Some(&'\\') || chars.get(index + 2) != Some(&'u') {
                        return Err(
                            "high surrogate must be followed by a low surrogate".to_string()
                        );
                    }
                    let low = parse_hex_quad(&chars, index + 3)?;
                    if !(0xdc00..=0xdfff).contains(&low) {
                        return Err("invalid low surrogate".to_string());
                    }
                    index += 6;
                    0x10000 + (((high as u32 - 0xd800) << 10) | (low as u32 - 0xdc00))
                } else if (0xdc00..=0xdfff).contains(&high) {
                    return Err("unexpected low surrogate".to_string());
                } else {
                    high as u32
                };
                output.push(
                    char::from_u32(scalar).ok_or_else(|| "invalid Unicode escape".to_string())?,
                );
                index += 1;
                continue;
            }
            _ => return Err(format!("unsupported escape '\\{escaped}'")),
        }
        index += 1;
    }
    Ok(output)
}

fn parse_hex_quad(chars: &[char], start: usize) -> Result<u16, String> {
    let mut value = 0u16;
    for offset in 0..4 {
        let digit = chars
            .get(start + offset)
            .filter(|_| start + offset < chars.len() - 1)
            .and_then(|character| character.to_digit(16))
            .ok_or_else(|| "invalid Unicode escape".to_string())?;
        value = (value << 4) | digit as u16;
    }
    Ok(value)
}

pub fn theme_tokens(platform: TargetPlatform, dark_mode: bool) -> ThemeTokens {
    let (accent, light_background, light_surface, light_text, muted, border, radius, spacing) =
        match platform {
            TargetPlatform::Android => (
                "#6750A4", "#FEF7FF", "#F3EDF7", "#1D1B20", "#49454F", "#CAC4D0", 24.0, 16.0,
            ),
            TargetPlatform::Ios => (
                "#007AFF", "#F2F2F7", "#FFFFFF", "#1C1C1E", "#636366", "#D1D1D6", 14.0, 16.0,
            ),
            TargetPlatform::Windows => (
                "#0078D4", "#F3F3F3", "#FFFFFF", "#1A1A1A", "#5D5D5D", "#D6D6D6", 8.0, 12.0,
            ),
            TargetPlatform::Macos => (
                "#0A84FF", "#F5F5F7", "#FFFFFF", "#1D1D1F", "#6E6E73", "#D2D2D7", 12.0, 16.0,
            ),
            TargetPlatform::Linux => (
                "#3584E4", "#F6F5F4", "#FFFFFF", "#241F31", "#5E5C64", "#C0BFBC", 12.0, 16.0,
            ),
            TargetPlatform::Harmonyos => (
                "#0A59F7", "#F5F6F8", "#FFFFFF", "#182431", "#68727D", "#D6DAE0", 16.0, 16.0,
            ),
            TargetPlatform::Web => (
                "#06B6D4", "#F8FAFC", "#FFFFFF", "#0F172A", "#475569", "#CBD5E1", 12.0, 16.0,
            ),
            TargetPlatform::Embedded => (
                "#20A464", "#F1F5F2", "#FFFFFF", "#15231A", "#526359", "#BFCBC2", 4.0, 8.0,
            ),
        };
    ThemeTokens {
        platform,
        accent: accent.to_string(),
        background: if dark_mode {
            "#101827"
        } else {
            light_background
        }
        .to_string(),
        surface: if dark_mode { "#1B2738" } else { light_surface }.to_string(),
        text: if dark_mode { "#F1F5F9" } else { light_text }.to_string(),
        muted_text: if dark_mode { "#A8B5C7" } else { muted }.to_string(),
        border: if dark_mode { "#3A4A5E" } else { border }.to_string(),
        radius_dp: radius,
        spacing_dp: spacing,
        font_size_dp: if platform == TargetPlatform::Embedded {
            16.0
        } else {
            14.0
        },
        animation_duration_ms: if platform == TargetPlatform::Embedded {
            140
        } else {
            240
        },
    }
}

fn layout_node(node: &WidgetNode, bounds: LayoutRect, theme: &ThemeTokens) -> LayoutNode {
    let children = match node.kind {
        WidgetKind::Column => layout_linear_children(&node.children, bounds, theme, false),
        WidgetKind::Row => layout_linear_children(&node.children, bounds, theme, true),
        WidgetKind::Wrap => layout_wrap_children(&node.children, bounds, theme),
        WidgetKind::Stack => node
            .children
            .iter()
            .map(|child| {
                let child_bounds = if child.kind == WidgetKind::Center {
                    bounds
                } else if matches!(child.kind, WidgetKind::Card | WidgetKind::Surface) {
                    bounds
                } else {
                    let width = intrinsic_width(child, theme).min(bounds.width);
                    let height = intrinsic_height(child, theme).min(bounds.height);
                    LayoutRect {
                        x: bounds.x,
                        y: bounds.y,
                        width,
                        height,
                    }
                };
                layout_node(child, child_bounds, theme)
            })
            .collect(),
        WidgetKind::Custom => layout_linear_children(&node.children, bounds, theme, false),
        WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding => {
            let content = inset_bounds(bounds, theme.spacing_dp);
            node.children
                .first()
                .map(|child| vec![layout_node(child, content, theme)])
                .unwrap_or_default()
        }
        WidgetKind::Center => node
            .children
            .first()
            .map(|child| {
                let width = intrinsic_width(child, theme).min(bounds.width);
                let height = intrinsic_height(child, theme).min(bounds.height);
                let child_bounds = LayoutRect {
                    x: bounds.x + (bounds.width - width) / 2.0,
                    y: bounds.y + (bounds.height - height) / 2.0,
                    width,
                    height,
                };
                vec![layout_node(child, child_bounds, theme)]
            })
            .unwrap_or_default(),
        WidgetKind::Text | WidgetKind::Button | WidgetKind::Divider | WidgetKind::Spacer => {
            Vec::new()
        }
    };
    LayoutNode {
        kind: node.kind,
        name: node.name.clone(),
        text: node.text.clone(),
        properties: node.properties.clone(),
        events: node.events.clone(),
        bounds,
        children,
        child_slots: node.child_slots.clone(),
    }
}

fn layout_linear_children(
    children: &[WidgetNode],
    bounds: LayoutRect,
    theme: &ThemeTokens,
    horizontal: bool,
) -> Vec<LayoutNode> {
    let gap = theme.spacing_dp;
    let available = if horizontal {
        (bounds.width - gap * children.len().saturating_sub(1) as f32).max(0.0)
    } else {
        (bounds.height - gap * children.len().saturating_sub(1) as f32).max(0.0)
    };
    let desired: Vec<f32> = children
        .iter()
        .map(|child| {
            if horizontal {
                match child.kind {
                    WidgetKind::Column | WidgetKind::Row | WidgetKind::Spacer => 0.0,
                    _ => intrinsic_width(child, theme),
                }
            } else {
                match child.kind {
                    WidgetKind::Column | WidgetKind::Spacer => 0.0,
                    WidgetKind::Wrap => wrap_content_height(&child.children, bounds.width, theme),
                    _ => intrinsic_height(child, theme),
                }
            }
        })
        .collect();
    let fixed: f32 = desired.iter().sum();
    let flexible = desired.iter().filter(|size| **size == 0.0).count();
    let flex_size = if flexible > 0 {
        ((available - fixed).max(0.0)) / flexible as f32
    } else {
        0.0
    };
    let mut cursor = if horizontal { bounds.x } else { bounds.y };
    children
        .iter()
        .zip(desired)
        .map(|(child, desired_size)| {
            let size = if desired_size == 0.0 {
                flex_size
            } else {
                desired_size
            };
            let child_bounds = if horizontal {
                LayoutRect {
                    x: cursor,
                    y: bounds.y,
                    width: size,
                    height: intrinsic_height(child, theme).min(bounds.height),
                }
            } else {
                LayoutRect {
                    x: bounds.x,
                    y: cursor,
                    width: if child.kind == WidgetKind::Button {
                        intrinsic_width(child, theme)
                    } else {
                        bounds.width
                    },
                    height: size,
                }
            };
            cursor += size + gap;
            layout_node(child, child_bounds, theme)
        })
        .collect()
}

fn inset_bounds(bounds: LayoutRect, inset: f32) -> LayoutRect {
    LayoutRect {
        x: bounds.x + inset,
        y: bounds.y + inset,
        width: (bounds.width - inset * 2.0).max(0.0),
        height: (bounds.height - inset * 2.0).max(0.0),
    }
}

fn layout_wrap_children(
    children: &[WidgetNode],
    bounds: LayoutRect,
    theme: &ThemeTokens,
) -> Vec<LayoutNode> {
    wrap_child_bounds(children, bounds, theme)
        .into_iter()
        .zip(children)
        .map(|(child_bounds, child)| layout_node(child, child_bounds, theme))
        .collect()
}

fn wrap_content_height(children: &[WidgetNode], width: f32, theme: &ThemeTokens) -> f32 {
    wrap_child_bounds(
        children,
        LayoutRect {
            x: 0.0,
            y: 0.0,
            width,
            height: f32::MAX,
        },
        theme,
    )
    .iter()
    .map(|bounds| bounds.y + bounds.height)
    .fold(0.0, f32::max)
}

fn wrap_child_bounds(
    children: &[WidgetNode],
    bounds: LayoutRect,
    theme: &ThemeTokens,
) -> Vec<LayoutRect> {
    let mut x = bounds.x;
    let mut y = bounds.y;
    let mut run_height: f32 = 0.0;
    children
        .iter()
        .map(|child| {
            let width = intrinsic_width(child, theme).min(bounds.width);
            let height = intrinsic_height(child, theme);
            if x > bounds.x && x + theme.spacing_dp + width > bounds.x + bounds.width {
                x = bounds.x;
                y += run_height + theme.spacing_dp;
                run_height = 0.0;
            }
            if x > bounds.x {
                x += theme.spacing_dp;
            }
            let child_bounds = LayoutRect {
                x,
                y,
                width,
                height,
            };
            x += width;
            run_height = run_height.max(height);
            child_bounds
        })
        .collect()
}

fn intrinsic_width(node: &WidgetNode, theme: &ThemeTokens) -> f32 {
    let gap = theme.spacing_dp;
    match node.kind {
        WidgetKind::Text => {
            node.text.as_deref().unwrap_or("").chars().count() as f32 * theme.font_size_dp * 0.58
        }
        WidgetKind::Button => {
            node.text.as_deref().unwrap_or("").chars().count() as f32 * theme.font_size_dp * 0.62
                + gap * 2.0
        }
        WidgetKind::Row | WidgetKind::Wrap => {
            node.children
                .iter()
                .map(|child| intrinsic_width(child, theme))
                .sum::<f32>()
                + gap * node.children.len().saturating_sub(1) as f32
        }
        WidgetKind::Column => node
            .children
            .iter()
            .map(|child| intrinsic_width(child, theme))
            .fold(0.0, f32::max),
        WidgetKind::Custom => node
            .children
            .iter()
            .map(|child| intrinsic_width(child, theme))
            .fold(
                node.name.chars().count() as f32 * theme.font_size_dp * 0.58,
                f32::max,
            ),
        WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding => node
            .children
            .first()
            .map(|child| intrinsic_width(child, theme) + gap * 2.0)
            .unwrap_or(0.0),
        WidgetKind::Center => node
            .children
            .first()
            .map(|child| intrinsic_width(child, theme))
            .unwrap_or(0.0),
        WidgetKind::Divider => 1.0,
        WidgetKind::Spacer => 0.0,
        WidgetKind::Stack => node
            .children
            .iter()
            .map(|child| intrinsic_width(child, theme))
            .fold(0.0, f32::max),
    }
}

fn intrinsic_height(node: &WidgetNode, theme: &ThemeTokens) -> f32 {
    let gap = theme.spacing_dp;
    match node.kind {
        WidgetKind::Text => theme.font_size_dp * 2.0,
        WidgetKind::Button => theme.font_size_dp * 3.2,
        WidgetKind::Row => node
            .children
            .iter()
            .map(|child| intrinsic_height(child, theme))
            .fold(0.0, f32::max),
        WidgetKind::Column | WidgetKind::Custom => {
            node.children
                .iter()
                .map(|child| intrinsic_height(child, theme))
                .sum::<f32>()
                + gap * node.children.len().saturating_sub(1) as f32
                + if node.children.is_empty() {
                    theme.font_size_dp * 2.0
                } else {
                    0.0
                }
        }
        WidgetKind::Wrap => node
            .children
            .iter()
            .map(|child| intrinsic_height(child, theme))
            .fold(0.0, f32::max),
        WidgetKind::Card | WidgetKind::Surface | WidgetKind::Padding => node
            .children
            .first()
            .map(|child| intrinsic_height(child, theme) + gap * 2.0)
            .unwrap_or(0.0),
        WidgetKind::Center => node
            .children
            .first()
            .map(|child| intrinsic_height(child, theme))
            .unwrap_or(0.0),
        WidgetKind::Divider => 1.0,
        WidgetKind::Spacer => 0.0,
        WidgetKind::Stack => node
            .children
            .iter()
            .map(|child| intrinsic_height(child, theme))
            .fold(0.0, f32::max),
    }
}

pub fn animation_progress(spec: AnimationSpec, elapsed_ms: u32) -> f32 {
    if spec.duration_ms == 0 || elapsed_ms >= spec.duration_ms {
        return 1.0;
    }
    let progress = elapsed_ms as f32 / spec.duration_ms as f32;
    match spec.easing {
        Easing::Linear => progress,
        Easing::EaseOut => 1.0 - (1.0 - progress).powi(3),
        Easing::EaseInOut => {
            if progress < 0.5 {
                4.0 * progress.powi(3)
            } else {
                1.0 - (-2.0 * progress + 2.0).powi(3) / 2.0
            }
        }
        Easing::Spring => {
            let value = 1.0 - (-6.0 * progress).exp() * (10.0 * progress).cos();
            value.clamp(0.0, 1.0)
        }
    }
}

pub fn apply_state_bindings(
    document: &mut UiDocument,
    state: &BTreeMap<String, String>,
) -> Result<(), String> {
    fn resolve_binding(
        properties: &BTreeMap<String, String>,
        binding: &str,
        state: &BTreeMap<String, String>,
    ) -> Result<Option<String>, String> {
        let Some(path) = properties.get(binding) else {
            return Ok(None);
        };
        let path = path.trim().trim_matches('"');
        let value = state
            .get(path)
            .ok_or_else(|| format!("UI binding '{binding}' references unknown state '{path}'"))?;
        Ok(Some(value.clone()))
    }

    fn quote_property(value: &str) -> String {
        let mut quoted = String::with_capacity(value.len() + 2);
        quoted.push('"');
        for character in value.chars() {
            match character {
                '"' => quoted.push_str("\\\""),
                '\\' => quoted.push_str("\\\\"),
                '\u{08}' => quoted.push_str("\\b"),
                '\u{0c}' => quoted.push_str("\\f"),
                '\n' => quoted.push_str("\\n"),
                '\r' => quoted.push_str("\\r"),
                '\t' => quoted.push_str("\\t"),
                character if character <= '\u{1f}' => {
                    use std::fmt::Write as _;
                    write!(quoted, "\\u{:04x}", character as u32)
                        .expect("writing to a String cannot fail");
                }
                character => quoted.push(character),
            }
        }
        quoted.push('"');
        quoted
    }

    fn apply_node(node: &mut LayoutNode, state: &BTreeMap<String, String>) -> Result<(), String> {
        if let Some(value) = resolve_binding(&node.properties, "bindText", state)? {
            node.text = Some(value);
        }
        if let Some(value) = resolve_binding(&node.properties, "bindValue", state)? {
            node.properties
                .insert("value".to_string(), quote_property(&value));
        }
        if let Some(value) = resolve_binding(&node.properties, "bindChecked", state)? {
            node.properties.insert("value".to_string(), value);
        }
        if let Some(value) = resolve_binding(&node.properties, "bindVisible", state)? {
            node.properties.insert("visible".to_string(), value);
        }
        if let Some(value) = resolve_binding(&node.properties, "bindEnabled", state)? {
            node.properties.insert("enabled".to_string(), value);
        }
        for child in &mut node.children {
            apply_node(child, state)?;
        }
        Ok(())
    }

    apply_node(&mut document.root, state)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: &str = r#"
module sample.home

pub screen HomeScreen
    column
        text "Hello, Lumex"
        row
            button "Continue"
            text "Ready"
"#;

    #[test]
    fn parses_nested_widget_tree_and_layout() {
        let document = compile_ui(SCREEN, TargetPlatform::Windows, 800.0, 600.0, false).unwrap();
        assert_eq!(document.screen, "HomeScreen");
        assert_eq!(document.root.kind, WidgetKind::Column);
        assert_eq!(
            document.root.children[0].text.as_deref(),
            Some("Hello, Lumex")
        );
        assert_eq!(document.root.children[1].kind, WidgetKind::Row);
        assert!(document.root.bounds.width < 800.0);
    }

    #[test]
    fn store_bindings_update_text_and_control_properties() {
        let source = r#"pub screen BoundScreen
    column
        text "Old status"
            bindText: AppStore.status_message
        TextField
            widgetId: "name"
            bindValue: AppStore.name
"#;
        let mut document = compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false).unwrap();
        let mut state = BTreeMap::new();
        state.insert("AppStore.status_message".to_string(), "Running".to_string());
        state.insert("AppStore.name".to_string(), "Lumex".to_string());

        apply_state_bindings(&mut document, &state).unwrap();

        assert_eq!(document.root.children[0].text.as_deref(), Some("Running"));
        assert_eq!(document.root.children[1].properties["value"], r#""Lumex""#);
    }

    #[test]
    fn preserves_dynamic_properties_events_and_named_child_slots() {
        let source = r#"
pub screen DynamicContracts
    column
        button "Continue"
            widgetId: "continue-action"
            enabled: true
            onTap: continueFlow
        card
            slot leading:
                text "Leading"
            child:
                text "Card content"
"#;
        let document = compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false).unwrap();
        let button = &document.root.children[0];
        assert_eq!(button.properties["widgetId"], r#""continue-action""#);
        assert_eq!(button.properties["enabled"], "true");
        assert_eq!(button.events["onTap"], "continueFlow");

        let card = &document.root.children[1];
        assert_eq!(card.child_slots["leading"], vec![0]);
        assert_eq!(card.child_slots["child"], vec![1]);
        assert_eq!(card.children[0].text.as_deref(), Some("Leading"));
    }

    #[test]
    fn preserves_multiline_event_callback_bodies() {
        let source = r#"pub screen CallbackBody
    button "Continue"
        widgetId: "continue-action"
        onTap: (event) =>
            continueFlow(event)
            recordAction(event)
"#;
        let document = compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false).unwrap();
        assert_eq!(
            document.root.children[0].events["onTap"],
            "(event) =>\ncontinueFlow(event)\nrecordAction(event)"
        );
    }

    #[test]
    fn validates_required_and_typed_dynamic_members_against_contracts() {
        let contract = WidgetContract {
            name: "Button".to_string(),
            properties: vec![
                ContractMember {
                    name: "widgetId".to_string(),
                    value_type: ContractValueType::String,
                    required: true,
                },
                ContractMember {
                    name: "enabled".to_string(),
                    value_type: ContractValueType::Boolean,
                    required: false,
                },
                ContractMember {
                    name: "label".to_string(),
                    value_type: ContractValueType::String,
                    required: true,
                },
            ],
            events: vec![ContractMember {
                name: "onTap".to_string(),
                value_type: ContractValueType::Callback,
                required: true,
            }],
            child_slots: Vec::new(),
        };
        let valid = r#"pub screen Valid
    button "Continue"
        widgetId: "continue-action"
        enabled: true
        bindText: AppStore.status_message
        onTap: continueFlow
"#;
        let valid_result = compile_ui_with_contracts(
            valid,
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
            &[contract.clone()],
        );
        assert!(valid_result.is_ok(), "{valid_result:?}");

        let missing_event = r#"pub screen MissingEvent
    button "Continue"
        widgetId: "continue-action"
"#;
        assert!(compile_ui_with_contracts(
            missing_event,
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
            &[contract.clone()]
        )
        .unwrap_err()
        .contains("missing required event 'onTap'"));

        let invalid_type = r#"pub screen InvalidType
    button "Continue"
        widgetId: "continue-action"
        enabled: maybe
        onTap: continueFlow
"#;
        assert!(compile_ui_with_contracts(
            invalid_type,
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
            &[contract.clone()]
        )
        .unwrap_err()
        .contains("invalid property 'enabled'"));

        let unknown = r#"pub screen Unknown
    button "Continue"
        widgetId: "continue-action"
        customFlag: true
        onTap: continueFlow
"#;
        assert!(compile_ui_with_contracts(
            unknown,
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
            &[contract]
        )
        .unwrap_err()
        .contains("unknown property 'customFlag'"));
    }

    #[test]
    fn validates_named_child_slot_requiredness_and_cardinality() {
        let contracts = [
            WidgetContract {
                name: "Column".to_string(),
                properties: Vec::new(),
                events: Vec::new(),
                child_slots: vec![ChildSlotContract {
                    name: "children".to_string(),
                    mode: ChildMode::Multiple,
                    required: true,
                }],
            },
            WidgetContract {
                name: "Card".to_string(),
                properties: Vec::new(),
                events: Vec::new(),
                child_slots: vec![ChildSlotContract {
                    name: "content".to_string(),
                    mode: ChildMode::Single,
                    required: true,
                }],
            },
            WidgetContract {
                name: "Text".to_string(),
                properties: vec![
                    ContractMember {
                        name: "value".to_string(),
                        value_type: ContractValueType::String,
                        required: true,
                    },
                    ContractMember {
                        name: "data".to_string(),
                        value_type: ContractValueType::String,
                        required: true,
                    },
                ],
                events: Vec::new(),
                child_slots: Vec::new(),
            },
        ];
        let missing = "pub screen Missing\n    column\n";
        assert!(compile_ui_with_contracts(
            missing,
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
            &contracts
        )
        .unwrap_err()
        .contains("missing required child slot 'children'"));

        let too_many = r#"pub screen TooMany
    card
        slot content:
            text "One"
            text "Two"
"#;
        assert!(compile_ui_with_contracts(
            too_many,
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
            &contracts
        )
        .unwrap_err()
        .contains("accepts at most one child"));
    }

    #[test]
    fn parses_and_validates_catalog_widget_names_without_renderer_specific_branches() {
        let contracts = [
            WidgetContract {
                name: "QuantumCircuitCanvas".to_string(),
                properties: vec![
                    ContractMember {
                        name: "widgetId".to_string(),
                        value_type: ContractValueType::String,
                        required: true,
                    },
                    ContractMember {
                        name: "qubitCount".to_string(),
                        value_type: ContractValueType::Integer,
                        required: true,
                    },
                ],
                events: vec![ContractMember {
                    name: "onGateDrop".to_string(),
                    value_type: ContractValueType::Callback,
                    required: false,
                }],
                child_slots: vec![ChildSlotContract {
                    name: "circuitCanvas".to_string(),
                    mode: ChildMode::Single,
                    required: true,
                }],
            },
            WidgetContract {
                name: "Text".to_string(),
                properties: vec![
                    ContractMember {
                        name: "value".to_string(),
                        value_type: ContractValueType::String,
                        required: true,
                    },
                    ContractMember {
                        name: "text".to_string(),
                        value_type: ContractValueType::String,
                        required: true,
                    },
                    ContractMember {
                        name: "data".to_string(),
                        value_type: ContractValueType::String,
                        required: true,
                    },
                ],
                events: Vec::new(),
                child_slots: Vec::new(),
            },
        ];
        let source = r#"pub screen QuantumWorkbench
    QuantumCircuitCanvas
        widgetId: "circuit-main"
        qubitCount: 5
        onGateDrop: addGate
        slot circuitCanvas:
            text "Drop a gate"
"#;
        let document =
            compile_ui_with_contracts(source, TargetPlatform::Web, 960.0, 640.0, false, &contracts)
                .unwrap();
        let canvas = &document.root.children[0];
        assert_eq!(canvas.kind, WidgetKind::Custom);
        assert_eq!(canvas.name, "QuantumCircuitCanvas");
        assert_eq!(canvas.properties["qubitCount"], "5");
        assert_eq!(canvas.events["onGateDrop"], "addGate");
        assert_eq!(canvas.child_slots["circuitCanvas"], vec![0]);
    }

    #[test]
    fn parses_contract_callback_members_without_on_prefix_as_events() {
        let contracts = [
            WidgetContract {
                name: "ListView".to_string(),
                properties: vec![ContractMember {
                    name: "widgetId".to_string(),
                    value_type: ContractValueType::String,
                    required: true,
                }],
                events: vec![ContractMember {
                    name: "itemBuilder".to_string(),
                    value_type: ContractValueType::Callback,
                    required: true,
                }],
                child_slots: vec![ChildSlotContract {
                    name: "children".to_string(),
                    mode: ChildMode::Multiple,
                    required: true,
                }],
            },
            WidgetContract {
                name: "Text".to_string(),
                properties: ["value", "text", "data"]
                    .into_iter()
                    .map(|name| ContractMember {
                        name: name.to_string(),
                        value_type: ContractValueType::String,
                        required: false,
                    })
                    .collect(),
                events: Vec::new(),
                child_slots: Vec::new(),
            },
        ];
        let source = r#"pub screen CallbackProperty
    ListView
        widgetId: "items"
        itemBuilder: buildItem
        text "Item"
"#;

        let document =
            compile_ui_with_contracts(source, TargetPlatform::Web, 640.0, 480.0, false, &contracts)
                .unwrap();
        let list = &document.root.children[0];
        assert_eq!(list.events["itemBuilder"], "buildItem");
        assert!(!list.properties.contains_key("itemBuilder"));
    }

    #[test]
    fn row_children_use_intrinsic_control_dimensions() {
        let document = compile_ui(
            "pub screen RowScreen\n    row\n        button \"Continue\"\n        text \"Ready\"\n",
            TargetPlatform::Windows,
            800.0,
            600.0,
            false,
        )
        .unwrap();
        let button = &document.root.children[0];
        let text = &document.root.children[1];
        assert!(button.bounds.width < document.root.bounds.width);
        assert!((button.bounds.height - 44.8).abs() < 0.01);
        assert!(text.bounds.x > button.bounds.x);
        assert!(text.bounds.height < 100.0);
    }

    #[test]
    fn platform_themes_have_distinct_tokens_and_embedded_motion_budget() {
        let windows = theme_tokens(TargetPlatform::Windows, false);
        let ios = theme_tokens(TargetPlatform::Ios, false);
        let embedded = theme_tokens(TargetPlatform::Embedded, false);
        assert_ne!(windows.accent, ios.accent);
        assert!(windows.radius_dp < ios.radius_dp);
        assert_eq!(embedded.animation_duration_ms, 140);
    }

    #[test]
    fn easing_has_stable_endpoints_and_moves_during_transition() {
        let spec = AnimationSpec {
            duration_ms: 240,
            easing: Easing::EaseOut,
        };
        assert_eq!(animation_progress(spec, 0), 0.0);
        assert!(animation_progress(spec, 120) > 0.5);
        assert_eq!(animation_progress(spec, 240), 1.0);
    }

    #[test]
    fn invalid_ui_indentation_is_reported() {
        let source = "pub screen Bad\n    column\n      text \"bad\"\n";
        assert!(compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false)
            .unwrap_err()
            .contains("four spaces"));
    }

    #[test]
    fn decodes_lumex_string_escapes_without_external_dependencies() {
        let source = r#"pub screen Escapes
    column
        text "quote: \" rocket: \uD83D\uDE80 line:\nnext"
"#;
        let document = compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false).unwrap();
        assert_eq!(
            document.root.children[0].text.as_deref(),
            Some("quote: \" rocket: 🚀 line:\nnext")
        );
    }

    #[test]
    fn rejects_invalid_unicode_string_escapes() {
        let source = "pub screen Invalid\n    column\n        text \"\\uD800\"\n";
        assert!(compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false)
            .unwrap_err()
            .contains("low surrogate"));
    }

    #[test]
    fn lays_out_card_padding_center_divider_and_flexible_spacer() {
        let source = r#"
pub screen LayoutBasics
    column
        card
            padding
                column
                    text "Card content"
                    divider
                    center
                        button "Centered"
        spacer
        text "Footer"
"#;
        let document = compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false).unwrap();
        let card = &document.root.children[0];
        assert_eq!(card.kind, WidgetKind::Card);
        assert_eq!(card.children[0].kind, WidgetKind::Padding);
        assert_eq!(card.children[0].children[0].kind, WidgetKind::Column);
        assert_eq!(
            card.children[0].children[0].children[1].kind,
            WidgetKind::Divider
        );
        assert_eq!(
            card.children[0].children[0].children[2].children[0].kind,
            WidgetKind::Button
        );
        assert!(document.root.children[1].bounds.height > 0.0);
        assert!(card.children[0].bounds.x > card.bounds.x);
    }

    #[test]
    fn single_child_wrappers_reject_ambiguous_multiple_children() {
        let source = "pub screen Bad\n    card\n        text \"one\"\n        text \"two\"\n";
        assert!(compile_ui(source, TargetPlatform::Web, 640.0, 480.0, false)
            .unwrap_err()
            .contains("exactly one widget"));
    }

    #[test]
    fn wrap_reflows_children_and_stack_layers_surface_with_centered_content() {
        let source = r#"
pub screen LayoutContainers
    column
        wrap
            text "Left section"
            text "Center section"
            text "Right section"
        stack
            surface
                text "Layer background"
            center
                button "Overlay"
"#;
        let document = compile_ui(source, TargetPlatform::Web, 220.0, 500.0, false).unwrap();
        let wrap = &document.root.children[0];
        assert!(wrap.children[1].bounds.y > wrap.children[0].bounds.y);
        assert!(wrap.children[2].bounds.y > wrap.children[1].bounds.y);

        let stack = &document.root.children[1];
        assert_eq!(stack.children[0].bounds, stack.bounds);
        assert_eq!(stack.children[1].bounds, stack.bounds);
        let overlay = &stack.children[1].children[0];
        let stack_center = stack.bounds.x + stack.bounds.width / 2.0;
        let overlay_center = overlay.bounds.x + overlay.bounds.width / 2.0;
        assert!((stack_center - overlay_center).abs() < 0.01);
    }
}
