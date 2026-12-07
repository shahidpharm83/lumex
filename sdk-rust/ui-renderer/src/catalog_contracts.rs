use crate::ui_runtime::{
    ChildMode, ChildSlotContract, ContractMember, ContractValueType, WidgetContract,
};
use std::collections::HashSet;

const SDK_CONTRACTS: &str = include_str!("sdk_widget_contracts.lxc");

pub fn sdk_widget_contracts() -> Result<Vec<WidgetContract>, String> {
    parse_contracts(SDK_CONTRACTS)
}

fn parse_contracts(source: &str) -> Result<Vec<WidgetContract>, String> {
    let mut contracts = Vec::new();
    let mut current: Option<WidgetContract> = None;
    let mut names = HashSet::new();

    for (line_index, line) in source.lines().enumerate() {
        let line_number = line_index + 1;
        if line.is_empty() {
            continue;
        }
        let fields = line.split('\t').collect::<Vec<_>>();
        match fields.as_slice() {
            ["widget", name] if is_valid_field(name) => {
                if let Some(contract) = current.take() {
                    if !names.insert(contract.name.clone()) {
                        return Err(format!(
                            "contract snapshot line {line_number}: duplicate widget '{}'",
                            contract.name
                        ));
                    }
                    contracts.push(contract);
                }
                current = Some(WidgetContract {
                    name: (*name).to_string(),
                    properties: Vec::new(),
                    events: Vec::new(),
                    child_slots: Vec::new(),
                });
            }
            ["property", name, value_type, requiredness] => {
                let contract = current.as_mut().ok_or_else(|| {
                    format!("contract snapshot line {line_number}: member has no widget")
                })?;
                let member = ContractMember {
                    name: validate_member_name(name, line_number)?,
                    value_type: parse_value_type(value_type, line_number)?,
                    required: parse_requiredness(requiredness, line_number)?,
                };
                if contract
                    .properties
                    .iter()
                    .any(|property| property.name == member.name)
                {
                    return Err(format!(
                        "contract snapshot line {line_number}: duplicate property '{}'",
                        member.name
                    ));
                }
                contract.properties.push(member);
            }
            ["event", name, value_type, requiredness] => {
                let contract = current.as_mut().ok_or_else(|| {
                    format!("contract snapshot line {line_number}: member has no widget")
                })?;
                let member = ContractMember {
                    name: validate_member_name(name, line_number)?,
                    value_type: parse_value_type(value_type, line_number)?,
                    required: parse_requiredness(requiredness, line_number)?,
                };
                if contract
                    .events
                    .iter()
                    .any(|event| event.name == member.name)
                {
                    return Err(format!(
                        "contract snapshot line {line_number}: duplicate event '{}'",
                        member.name
                    ));
                }
                contract.events.push(member);
            }
            ["slot", name, mode, requiredness] => {
                let contract = current.as_mut().ok_or_else(|| {
                    format!("contract snapshot line {line_number}: slot has no widget")
                })?;
                let slot = ChildSlotContract {
                    name: validate_field(name, line_number)?,
                    mode: parse_child_mode(mode, line_number)?,
                    required: parse_requiredness(requiredness, line_number)?,
                };
                if contract
                    .child_slots
                    .iter()
                    .any(|child_slot| child_slot.name == slot.name)
                {
                    return Err(format!(
                        "contract snapshot line {line_number}: duplicate child slot '{}'",
                        slot.name
                    ));
                }
                contract.child_slots.push(slot);
            }
            _ => {
                return Err(format!(
                    "contract snapshot line {line_number}: malformed record"
                ))
            }
        }
    }

    if let Some(contract) = current {
        if !names.insert(contract.name.clone()) {
            return Err(format!(
                "contract snapshot: duplicate widget '{}'",
                contract.name
            ));
        }
        contracts.push(contract);
    }
    if contracts.is_empty() {
        return Err("contract snapshot contains no widgets".to_string());
    }
    Ok(contracts)
}

fn validate_field(value: &str, line_number: usize) -> Result<String, String> {
    if is_valid_field(value) {
        Ok(value.to_string())
    } else {
        Err(format!(
            "contract snapshot line {line_number}: invalid member name"
        ))
    }
}

fn validate_member_name(value: &str, line_number: usize) -> Result<String, String> {
    if value == "*" || is_valid_field(value) {
        Ok(value.to_string())
    } else {
        Err(format!(
            "contract snapshot line {line_number}: invalid member name"
        ))
    }
}

fn is_valid_field(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn parse_value_type(value: &str, line_number: usize) -> Result<ContractValueType, String> {
    match value {
        "any" => Ok(ContractValueType::Any),
        "string" => Ok(ContractValueType::String),
        "integer" => Ok(ContractValueType::Integer),
        "number" => Ok(ContractValueType::Number),
        "boolean" => Ok(ContractValueType::Boolean),
        "color" => Ok(ContractValueType::Color),
        "callback" => Ok(ContractValueType::Callback),
        "enum" => Ok(ContractValueType::Enum),
        _ => Err(format!(
            "contract snapshot line {line_number}: unknown value type '{value}'"
        )),
    }
}

fn parse_requiredness(value: &str, line_number: usize) -> Result<bool, String> {
    match value {
        "required" => Ok(true),
        "optional" => Ok(false),
        _ => Err(format!(
            "contract snapshot line {line_number}: unknown requiredness '{value}'"
        )),
    }
}

fn parse_child_mode(value: &str, line_number: usize) -> Result<ChildMode, String> {
    match value {
        "none" => Ok(ChildMode::None),
        "single" => Ok(ChildMode::Single),
        "multiple" => Ok(ChildMode::Multiple),
        _ => Err(format!(
            "contract snapshot line {line_number}: unknown child mode '{value}'"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_snapshot_contains_standard_and_section9_contracts() {
        let contracts = sdk_widget_contracts().expect("embedded SDK contracts");
        let button = contracts
            .iter()
            .find(|contract| contract.name == "Button")
            .expect("standard Button contract");
        assert!(button
            .events
            .iter()
            .any(|event| event.name == "onTap" && event.required));

        assert!(contracts
            .iter()
            .any(|contract| contract.name == "QuantumCircuitCanvas"));
    }

    #[test]
    fn malformed_embedded_contract_records_return_errors() {
        let error = parse_contracts("widget\tButton\nproperty\tlabel\tbad\toptional\n")
            .expect_err("unknown contract value type should fail");
        assert!(error.contains("unknown value type 'bad'"));
    }
}
