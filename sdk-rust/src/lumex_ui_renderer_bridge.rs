use crate::lumex_ui_library::{self, UiValueType};
use crate::ui_runtime::{
    self, ChildMode, ChildSlotContract, ContractMember, ContractValueType, TargetPlatform,
    UiDocument, WidgetContract,
};
use std::fmt::Write;

pub fn renderer_contracts() -> Vec<WidgetContract> {
    let universal_properties = [
        ("widgetId", ContractValueType::String, true),
        ("adaptiveBreakpoints", ContractValueType::Any, false),
        ("foldPostures", ContractValueType::Any, false),
        ("fluidity", ContractValueType::Any, false),
        ("sensitivity", ContractValueType::Any, false),
        ("colorGrading", ContractValueType::Any, false),
        ("gradientSpec", ContractValueType::Any, false),
        ("animationSpec", ContractValueType::Any, false),
        ("agiIntent", ContractValueType::Any, false),
        ("agiPermissions", ContractValueType::Any, false),
        ("visible", ContractValueType::Boolean, false),
        ("enabled", ContractValueType::Boolean, false),
        ("semanticsLabel", ContractValueType::String, false),
    ];
    let universal_events = [
        "onInit",
        "onDispose",
        "onFoldOrViewportAdapt",
        "onSensitivityGesture",
        "onAnimationComplete",
    ];

    let mut contracts = lumex_ui_library::widget_catalog()
        .widgets
        .into_iter()
        .map(|definition| {
            let members_are_incomplete = matches!(
                definition.category.as_str(),
                "material" | "widgets" | "cupertino"
            );
            let mut properties = definition
                .properties
                .iter()
                .filter(|property| !matches!(property.name.as_str(), "child" | "children"))
                .map(|property| ContractMember {
                    name: property.name.clone(),
                    value_type: match &property.value_type {
                        UiValueType::Str => ContractValueType::String,
                        UiValueType::I32 => ContractValueType::Integer,
                        UiValueType::F64 => ContractValueType::Number,
                        UiValueType::Bool => ContractValueType::Boolean,
                        UiValueType::Color => ContractValueType::Color,
                        UiValueType::Callback => ContractValueType::Callback,
                        UiValueType::Enum => ContractValueType::Enum,
                        UiValueType::Widget | UiValueType::WidgetList | UiValueType::Duration => {
                            ContractValueType::Any
                        }
                    },
                    required: property.required,
                })
                .collect::<Vec<_>>();
            for (name, value_type, required) in universal_properties {
                if !properties.iter().any(|property| property.name == name) {
                    properties.push(ContractMember {
                        name: name.to_string(),
                        value_type,
                        required,
                    });
                }
            }
            if members_are_incomplete {
                properties.push(ContractMember {
                    name: "*".to_string(),
                    value_type: ContractValueType::Any,
                    required: false,
                });
            }

            let mut events = definition
                .events
                .iter()
                .map(|event| ContractMember {
                    name: event.name.clone(),
                    value_type: ContractValueType::Callback,
                    required: event.required,
                })
                .collect::<Vec<_>>();
            for name in universal_events {
                if !events.iter().any(|event| event.name == name) {
                    events.push(ContractMember {
                        name: name.to_string(),
                        value_type: ContractValueType::Callback,
                        required: false,
                    });
                }
            }
            if members_are_incomplete {
                events.push(ContractMember {
                    name: "*".to_string(),
                    value_type: ContractValueType::Callback,
                    required: false,
                });
            }

            let child_slots = match &definition.child_mode {
                lumex_ui_library::UiChildMode::None => Vec::new(),
                lumex_ui_library::UiChildMode::Single => vec![ChildSlotContract {
                    name: "child".to_string(),
                    mode: ChildMode::Single,
                    required: definition
                        .properties
                        .iter()
                        .any(|property| property.name == "child" && property.required),
                }],
                lumex_ui_library::UiChildMode::Multiple => vec![ChildSlotContract {
                    name: "children".to_string(),
                    mode: ChildMode::Multiple,
                    required: definition
                        .properties
                        .iter()
                        .any(|property| property.name == "children" && property.required),
                }],
            };

            WidgetContract {
                name: definition.name,
                properties,
                events,
                child_slots,
            }
        })
        .collect::<Vec<_>>();
    for extension in section9_extensions() {
        if let Some(existing) = contracts
            .iter_mut()
            .find(|contract| contract.name == extension.name)
        {
            merge_contract(existing, extension);
        } else {
            let mut extension = extension;
            add_universal_members(&mut extension);
            contracts.push(extension);
        }
    }
    contracts
}

pub fn serialize_renderer_contracts() -> Result<String, String> {
    let mut snapshot = String::new();
    for contract in renderer_contracts() {
        write_contract_field(&contract.name, false)?;
        writeln!(snapshot, "widget\t{}", contract.name).expect("write to string");
        for property in &contract.properties {
            write_contract_field(&property.name, true)?;
            writeln!(
                snapshot,
                "property\t{}\t{}\t{}",
                property.name,
                contract_value_type_name(property.value_type),
                requiredness_name(property.required)
            )
            .expect("write to string");
        }
        for event in &contract.events {
            write_contract_field(&event.name, true)?;
            writeln!(
                snapshot,
                "event\t{}\t{}\t{}",
                event.name,
                contract_value_type_name(event.value_type),
                requiredness_name(event.required)
            )
            .expect("write to string");
        }
        for slot in &contract.child_slots {
            write_contract_field(&slot.name, false)?;
            writeln!(
                snapshot,
                "slot\t{}\t{}\t{}",
                slot.name,
                match slot.mode {
                    ChildMode::None => "none",
                    ChildMode::Single => "single",
                    ChildMode::Multiple => "multiple",
                },
                requiredness_name(slot.required)
            )
            .expect("write to string");
        }
    }
    Ok(snapshot)
}

fn write_contract_field(value: &str, allow_wildcard: bool) -> Result<(), String> {
    if !(allow_wildcard && value == "*")
        && (value.is_empty()
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')))
    {
        return Err(format!("contract field '{value}' cannot be serialized"));
    }
    Ok(())
}

fn contract_value_type_name(value_type: ContractValueType) -> &'static str {
    match value_type {
        ContractValueType::Any => "any",
        ContractValueType::String => "string",
        ContractValueType::Integer => "integer",
        ContractValueType::Number => "number",
        ContractValueType::Boolean => "boolean",
        ContractValueType::Color => "color",
        ContractValueType::Callback => "callback",
        ContractValueType::Enum => "enum",
    }
}

fn requiredness_name(required: bool) -> &'static str {
    if required {
        "required"
    } else {
        "optional"
    }
}

fn add_universal_members(contract: &mut WidgetContract) {
    let properties = [
        ("widgetId", ContractValueType::String, true),
        ("adaptiveBreakpoints", ContractValueType::Any, false),
        ("foldPostures", ContractValueType::Any, false),
        ("fluidity", ContractValueType::Any, false),
        ("sensitivity", ContractValueType::Any, false),
        ("colorGrading", ContractValueType::Any, false),
        ("gradientSpec", ContractValueType::Any, false),
        ("animationSpec", ContractValueType::Any, false),
        ("agiIntent", ContractValueType::Any, false),
        ("agiPermissions", ContractValueType::Any, false),
        ("visible", ContractValueType::Boolean, false),
        ("enabled", ContractValueType::Boolean, false),
        ("semanticsLabel", ContractValueType::String, false),
    ];
    for (name, value_type, required) in properties {
        if !contract
            .properties
            .iter()
            .any(|property| property.name == name)
        {
            contract.properties.push(ContractMember {
                name: name.to_string(),
                value_type,
                required,
            });
        }
    }
    for name in [
        "onInit",
        "onDispose",
        "onFoldOrViewportAdapt",
        "onSensitivityGesture",
        "onAnimationComplete",
    ] {
        if !contract.events.iter().any(|event| event.name == name) {
            contract.events.push(ContractMember {
                name: name.to_string(),
                value_type: ContractValueType::Callback,
                required: false,
            });
        }
    }
}

fn merge_contract(existing: &mut WidgetContract, extension: WidgetContract) {
    for property in extension.properties {
        if let Some(current) = existing
            .properties
            .iter_mut()
            .find(|current| current.name == property.name)
        {
            current.required |= property.required;
        } else {
            existing.properties.push(property);
        }
    }
    for event in extension.events {
        if let Some(current) = existing
            .events
            .iter_mut()
            .find(|current| current.name == event.name)
        {
            current.required |= event.required;
        } else {
            existing.events.push(event);
        }
    }
    for slot in extension.child_slots {
        if let Some(current) = existing
            .child_slots
            .iter_mut()
            .find(|current| current.name == slot.name)
        {
            current.required |= slot.required;
            if slot.mode == ChildMode::Single {
                current.mode = ChildMode::Single;
            }
        } else {
            existing.child_slots.push(slot);
        }
    }
}

fn property(name: &str, value_type: ContractValueType, required: bool) -> ContractMember {
    ContractMember {
        name: name.to_string(),
        value_type,
        required,
    }
}

fn event(name: &str, required: bool) -> ContractMember {
    property(name, ContractValueType::Callback, required)
}

fn slot(name: &str, mode: ChildMode, required: bool) -> ChildSlotContract {
    ChildSlotContract {
        name: name.to_string(),
        mode,
        required,
    }
}

fn lumex_contract(
    name: &str,
    properties: &[ContractMember],
    events: &[ContractMember],
    child_slots: &[ChildSlotContract],
) -> WidgetContract {
    WidgetContract {
        name: name.to_string(),
        properties: properties.to_vec(),
        events: events.to_vec(),
        child_slots: child_slots.to_vec(),
    }
}

fn section9_extensions() -> Vec<WidgetContract> {
    use ContractValueType::{Any, Boolean, Color, Enum, Integer, Number, String as StringType};

    let multiple_children = slot("children", ChildMode::Multiple, true);
    let single_child = slot("child", ChildMode::Single, true);
    let optional_child = slot("child", ChildMode::Single, false);

    let mut contracts = Vec::new();
    contracts.push(lumex_contract(
        "Scaffold",
        &[],
        &[],
        &[
            slot("appBar", ChildMode::Single, false),
            slot("body", ChildMode::Single, false),
        ],
    ));
    contracts.push(lumex_contract(
        "AdaptiveScaffold",
        &[],
        &[],
        &[multiple_children.clone()],
    ));
    contracts.push(lumex_contract(
        "ListTile",
        &[],
        &[],
        &[optional_child.clone()],
    ));
    for name in ["SearchField", "RichEditor"] {
        contracts.push(lumex_contract(
            name,
            &[
                property("label", StringType, false),
                property("labelText", StringType, false),
                property("hintText", StringType, false),
                property("placeholder", StringType, false),
                property("value", StringType, false),
                property("initialValue", StringType, false),
                property("multiline", Boolean, false),
                property("readOnly", Boolean, false),
                property("obscureText", Boolean, false),
                property("maxLength", Integer, false),
                property("maxLines", Integer, false),
                property("enabled", Boolean, false),
            ],
            &[event("onChanged", false)],
            &[],
        ));
    }

    for name in ["AdaptiveGrid", "ResponsiveGrid", "Flow"] {
        contracts.push(lumex_contract(
            name,
            &[
                property("columnsByBreakpoint", Any, false),
                property("foldColumns", Any, false),
                property("spacing", Number, false),
                property("runSpacing", Number, false),
            ],
            &[
                event("onGridColumnsChanged", false),
                event("onLayoutBoundsChanged", false),
                event("onWrapTriggered", false),
            ],
            &[multiple_children.clone()],
        ));
    }

    for name in [
        "Column",
        "Row",
        "Flex",
        "Wrap",
        "Flow",
        "Stack",
        "IndexedStack",
        "AdaptiveGrid",
        "ResponsiveGrid",
        "GridView",
        "SliverGrid",
        "SliverList",
        "CustomScrollView",
        "ScrollView",
        "SingleChildScrollView",
        "ListView",
    ] {
        contracts.push(lumex_contract(name, &[], &[], &[multiple_children.clone()]));
    }

    for name in [
        "Padding",
        "Align",
        "Center",
        "SizedBox",
        "AspectRatio",
        "FractionallySizedBox",
        "ConstrainedBox",
        "IntrinsicHeight",
        "IntrinsicWidth",
        "Expanded",
        "Flexible",
        "LayoutBuilder",
        "OrientationBuilder",
        "MediaQuery",
        "Visibility",
        "IgnorePointer",
        "AbsorbPointer",
    ] {
        contracts.push(lumex_contract(name, &[], &[], &[single_child.clone()]));
    }

    for name in ["DualFoldLayout", "TripleFoldLayout"] {
        contracts.push(lumex_contract(
            name,
            &[
                property("hingeZones", Any, true),
                property("foldPosture", Enum, true),
                property("paneWeights", Any, true),
                property("hingeCreasePadding", Number, false),
                property("syncScrollAcrossHinges", Boolean, false),
                property("colorGrading", Any, false),
            ],
            &[
                event("onPostureChange", true),
                event("onHingeAngleChange", true),
                event("onCreaseAvoided", true),
            ],
            &[slot("panels", ChildMode::Multiple, true)],
        ));
    }
    for name in ["FoldZone", "HingeSpacer"] {
        contracts.push(lumex_contract(
            name,
            &[
                property("hingeZones", Any, true),
                property("foldPosture", Enum, true),
                property("hingeCreasePadding", Number, false),
            ],
            &[
                event("onPostureChange", false),
                event("onHingeAngleChange", false),
            ],
            &[optional_child.clone()],
        ));
    }

    contracts.push(lumex_contract(
        "SplitView",
        &[],
        &[event("onPaneSplitChange", false)],
        &[
            slot("primaryPane", ChildMode::Single, true),
            slot("secondaryPane", ChildMode::Single, true),
        ],
    ));
    contracts.push(lumex_contract(
        "MasterDetailPane",
        &[],
        &[event("onPaneSplitChange", false)],
        &[
            slot("primaryPane", ChildMode::Single, true),
            slot("secondaryPane", ChildMode::Single, true),
        ],
    ));
    contracts.push(lumex_contract(
        "Surface",
        &[
            property("color", Color, false),
            property("gradient", Any, false),
            property("colorGrading", Any, false),
            property("borderRadius", Number, false),
            property("elevation", Number, false),
        ],
        &[event("onTap", false), event("onHover", false)],
        &[single_child.clone()],
    ));
    contracts.push(lumex_contract(
        "Text",
        &[
            property("value", StringType, false),
            property("text", StringType, false),
        ],
        &[
            event("onTap", false),
            event("onChange", false),
            event("onSelectionChanged", false),
            event("onFormatCommand", false),
        ],
        &[],
    ));

    for (name, required_properties, events) in [
        (
            "WaveformView",
            vec![("source", StringType)],
            vec!["onPlaybackStateChange"],
        ),
        (
            "PdfViewer",
            vec![("source", StringType)],
            vec!["onPageChange"],
        ),
        (
            "CodeEditor",
            vec![("code", StringType)],
            vec!["onCodeChange"],
        ),
        ("SyntaxHighlighter", vec![("code", StringType)], vec![]),
        (
            "DiffViewer",
            vec![("diffLeft", StringType), ("diffRight", StringType)],
            vec![],
        ),
        ("Chart", vec![("series", Any)], vec!["onDataPointHover"]),
        ("Sparkline", vec![("value", Number)], vec![]),
        (
            "Gauge",
            vec![("value", Number), ("min", Number), ("max", Number)],
            vec!["onGaugeThreshold"],
        ),
    ] {
        contracts.push(lumex_contract(
            name,
            &required_properties
                .into_iter()
                .map(|(name, value_type)| property(name, value_type, true))
                .collect::<Vec<_>>(),
            &events
                .into_iter()
                .map(|name| event(name, false))
                .collect::<Vec<_>>(),
            &[optional_child.clone()],
        ));
    }

    contracts.push(lumex_contract(
        "OtpInput",
        &[
            property("length", Integer, true),
            property("value", Any, false),
        ],
        &[event("onCompleted", true), event("onChange", false)],
        &[],
    ));
    contracts.push(lumex_contract(
        "RatingBar",
        &[property("value", Number, true)],
        &[event("onChange", true)],
        &[],
    ));
    contracts.push(lumex_contract(
        "ColorPicker",
        &[property("color", Color, true)],
        &[event("onChange", true)],
        &[],
    ));
    contracts.push(lumex_contract(
        "FilePicker",
        &[property("acceptedTypes", Any, true)],
        &[event("onChange", true)],
        &[],
    ));
    contracts.push(lumex_contract(
        "DropZone",
        &[property("acceptedTypes", Any, true)],
        &[event("onFilesDropped", true)],
        &[optional_child.clone()],
    ));
    contracts.push(lumex_contract(
        "SignaturePad",
        &[property("strokes", Any, false)],
        &[event("onSignatureEnd", true)],
        &[optional_child.clone()],
    ));
    contracts.push(lumex_contract(
        "DateRangePicker",
        &[property("selectedDate", Any, true)],
        &[event("onDateSelected", true)],
        &[],
    ));

    contracts.push(lumex_contract(
        "QuantumCircuitCanvas",
        &[property("circuit", Any, true)],
        &[
            event("onGateDrop", false),
            event("onQuantumCircuitChanged", false),
        ],
        &[slot("circuitCanvas", ChildMode::Single, false)],
    ));
    contracts.push(lumex_contract(
        "BlochSphereView",
        &[property("blochVector", Any, true)],
        &[event("onMeasurementComplete", false)],
        &[optional_child.clone()],
    ));
    contracts.push(lumex_contract(
        "ProbabilityHistogram",
        &[property("counts", Any, true)],
        &[event("onMeasurementComplete", false)],
        &[optional_child.clone()],
    ));
    contracts.push(lumex_contract(
        "AgiStreamBubble",
        &[property("streamChunks", Any, true)],
        &[event("onApproveAction", false)],
        &[optional_child.clone()],
    ));
    contracts.push(lumex_contract(
        "AgiActionChip",
        &[property("label", StringType, true)],
        &[event("onApproveAction", true)],
        &[],
    ));

    for name in [
        "AnimatedContainer",
        "AnimatedOpacity",
        "AnimatedPadding",
        "Hero",
    ] {
        contracts.push(lumex_contract(
            name,
            &[
                property("duration", Any, false),
                property("curve", Enum, false),
            ],
            &[event("onEnd", false)],
            &[single_child.clone()],
        ));
    }

    contracts
}

pub fn compile_ui_with_sdk_catalog(
    source: &str,
    platform: TargetPlatform,
    viewport_width: f32,
    viewport_height: f32,
    dark_mode: bool,
) -> Result<UiDocument, String> {
    let contracts = renderer_contracts();
    ui_runtime::compile_ui_with_contracts(
        source,
        platform,
        viewport_width,
        viewport_height,
        dark_mode,
        &contracts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TUTORIAL_UI: &str =
        include_str!("../../lumex_projects/lumex_tutorial/lib/frontend/screens/home_screen.lumex");
    const CONTROL_WIDGETS_UI: &str = include_str!(
        "../../lumex_projects/lumex_tutorial/lib/frontend/screens/controls_screen.lumex"
    );
    const WIDGET_CATALOG_UI: &str = include_str!(
        "../../lumex_projects/lumex_tutorial/lib/frontend/screens/widgets_screen.lumex"
    );

    #[test]
    fn embedded_renderer_contract_snapshot_matches_sdk_catalog() {
        assert_eq!(
            serialize_renderer_contracts().expect("serialize SDK contracts"),
            include_str!("../ui-renderer/src/sdk_widget_contracts.lxc")
        );
    }

    #[test]
    fn merges_standard_widget_rules_with_section9_universal_contract() {
        let contracts = renderer_contracts();
        let button = contracts
            .iter()
            .find(|contract| contract.name == "Button")
            .expect("standard Button contract");

        assert!(button
            .properties
            .iter()
            .any(|property| property.name == "widgetId" && property.required));
        assert!(button
            .properties
            .iter()
            .any(|property| property.name == "enabled" && !property.required));
        assert!(button
            .events
            .iter()
            .any(|event| event.name == "onTap" && event.required));
        assert!(button
            .events
            .iter()
            .any(|event| event.name == "onFoldOrViewportAdapt" && !event.required));
        let fold = contracts
            .iter()
            .find(|contract| contract.name == "DualFoldLayout")
            .expect("Lumex dual-fold contract");
        assert!(fold
            .properties
            .iter()
            .any(|property| property.name == "hingeZones" && property.required));
        assert!(fold
            .events
            .iter()
            .any(|event| event.name == "onPostureChange" && event.required));
    }

    #[test]
    fn validates_compiled_ui_against_sdk_catalog_contracts() {
        let valid = r#"pub screen CatalogDriven
    button "Continue"
        widgetId: "continue-action"
        onTap: continueFlow
"#;
        let document = compile_ui_with_sdk_catalog(valid, TargetPlatform::Web, 640.0, 480.0, false)
            .expect("catalog-valid button screen");
        assert_eq!(
            document.root.children[0]
                .properties
                .get("widgetId")
                .map(String::as_str),
            Some(r#""continue-action""#)
        );
        assert_eq!(
            document.root.children[0]
                .events
                .get("onTap")
                .map(String::as_str),
            Some("continueFlow")
        );

        let missing_id = r#"pub screen MissingId
    button "Continue"
        onTap: continueFlow
"#;
        assert!(
            compile_ui_with_sdk_catalog(missing_id, TargetPlatform::Web, 640.0, 480.0, false)
                .unwrap_err()
                .contains("missing required property 'widgetId'")
        );
    }

    #[test]
    fn validates_lumex_specific_widgets_from_section9() {
        let source = r#"pub screen QuantumWorkbench
    QuantumCircuitCanvas
        widgetId: "circuit-main"
        circuit: []
"#;
        let document =
            compile_ui_with_sdk_catalog(source, TargetPlatform::Web, 960.0, 640.0, false)
                .expect("Section 9 Lumex widget contract");
        let canvas = &document.root.children[0];
        assert_eq!(canvas.name, "QuantumCircuitCanvas");
        assert_eq!(canvas.kind, ui_runtime::WidgetKind::Custom);
    }

    #[test]
    fn tutorial_screen_supplies_required_ids_events_and_child_slots() {
        let document =
            compile_ui_with_sdk_catalog(TUTORIAL_UI, TargetPlatform::Web, 1280.0, 800.0, false)
                .expect("tutorial uses valid catalog contracts");
        assert_eq!(document.screen, "HomeScreen");
        assert_eq!(document.root.name, "Column");
    }

    #[test]
    fn tutorial_catalog_controls_use_their_sdk_contracts() {
        let document = compile_ui_with_sdk_catalog(
            CONTROL_WIDGETS_UI,
            TargetPlatform::Web,
            960.0,
            720.0,
            false,
        )
        .expect("tutorial control widgets satisfy catalog contracts");
        assert_eq!(document.screen, "CatalogControls");
        assert_eq!(document.root.children.len(), 7);
    }

    #[test]
    fn tutorial_widget_catalog_covers_every_specialized_renderer_widget() {
        let web = compile_ui_with_sdk_catalog(
            WIDGET_CATALOG_UI,
            TargetPlatform::Web,
            960.0,
            720.0,
            false,
        )
        .expect("catalog screen satisfies Web widget contracts");
        compile_ui_with_sdk_catalog(
            WIDGET_CATALOG_UI,
            TargetPlatform::Windows,
            960.0,
            720.0,
            false,
        )
        .expect("catalog screen satisfies Windows widget contracts");

        fn collect_names(node: &ui_runtime::LayoutNode, names: &mut Vec<String>) {
            names.push(node.name.clone());
            for child in &node.children {
                collect_names(child, names);
            }
        }

        let mut names = Vec::new();
        collect_names(&web.root, &mut names);
        for expected in [
            "Column",
            "Row",
            "Text",
            "Button",
            "Card",
            "Surface",
            "Padding",
            "Center",
            "Divider",
            "Spacer",
            "Wrap",
            "Stack",
            "Scaffold",
            "AdaptiveScaffold",
            "AppBar",
            "ElevatedButton",
            "FilledButton",
            "OutlinedButton",
            "TextButton",
            "IconButton",
            "FloatingActionButton",
            "CupertinoButton",
            "ActionChip",
            "Container",
            "SafeArea",
            "DecoratedBox",
            "Material",
            "Align",
            "SizedBox",
            "Expanded",
            "Flexible",
            "Visibility",
            "IgnorePointer",
            "AbsorbPointer",
            "ListView",
            "SingleChildScrollView",
            "CustomScrollView",
            "ListTile",
            "TextField",
            "TextFormField",
            "SearchBar",
            "SearchField",
            "RichEditor",
            "Checkbox",
            "CheckboxListTile",
            "Radio",
            "RadioListTile",
            "Switch",
            "SwitchListTile",
            "Slider",
            "RangeSlider",
            "LinearProgressIndicator",
            "CircularProgressIndicator",
            "Image",
            "FadeInImage",
            "CircleAvatar",
            "Icon",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}"
            );
        }
    }
}
