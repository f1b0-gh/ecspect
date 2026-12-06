//! Materialize reported processor names on occurrence-owned ECS Device records.

use crate::{
    Error,
    conversion::{Refusal, anchored_records::RecordPair, invalid},
    model::relations::ValueType,
    raw_document::RawNode,
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Map, Value, json};

pub(crate) const GROUPS: [(&str, &str); 2] = [
    ("cpu_info_list", "processors"),
    ("gpu_info_list", "graphics_processors"),
];
const CARRIER_FIELDS: [(&str, &str, &str, &str); 2] = [
    ("model", "model_ref", "model.name", "model/name"),
    (
        "vendor_name",
        "vendor_name_ref",
        "vendor.name",
        "vendor/name",
    ),
];

pub(super) fn compile(
    native: &ValidationPlan,
    owner: &str,
    reference: &Value,
) -> Result<(), Error> {
    for (source, collection) in GROUPS {
        let parent = &reference["objects"]["device_hw_info"]["attributes"][source];
        let object = parent["object_type"]
            .as_str()
            .ok_or_else(|| invalid("Processor source object is missing"))?;
        if parent["type"] != "object_t" || parent["is_array"] != true {
            return Err(invalid("Processor Device requires an ordered source array"));
        }
        let prefix = format!("{owner}.{collection}");
        let binding = format!("host_hardware_{collection}");
        native.check_reference_binding(
            &format!("{binding}_device"),
            &format!("{prefix}.device_ref"),
            "device",
            None,
        )?;
        for (field, link, target, _) in CARRIER_FIELDS {
            let member = &reference["objects"][object]["attributes"][field];
            if member["type"] != "string_t"
                || !matches!(member.get("is_array"), None | Some(Value::Bool(false)))
                || member.get("enum").is_some()
            {
                return Err(invalid(
                    "Processor Device requires pinned scalar name and vendor text",
                ));
            }
            native.check_reference_binding(
                &format!("{binding}_{link}"),
                &format!("{prefix}.{link}"),
                &format!("device.{target}"),
                Some(ValueType::String),
            )?;
        }
    }
    Ok(())
}

pub(super) struct Inputs<'a> {
    pub(super) incoming: RawNode<'a>,
    pub(super) prior_hardware: Option<RawNode<'a>>,
    pub(super) original: RawNode<'a>,
    pub(super) source_path: &'a str,
}

pub(super) fn plan(
    inputs: Inputs<'_>,
    values: &mut Map<String, Value>,
    converted: &mut Vec<RecordPair>,
    unconverted: &mut Vec<String>,
    budget: &mut usize,
) -> Result<Vec<Value>, Refusal> {
    let existing_device_count = inputs
        .original
        .get("device")
        .map(|pool| pool.items().map_or(1, |items| items.len()))
        .unwrap_or_default();
    let mut carriers = Vec::new();
    let mut claimed = std::collections::BTreeSet::new();
    for (source, target) in GROUPS {
        let Some(reported) = inputs.incoming.get(source) else {
            continue;
        };
        let records = reported.items().ok_or(Refusal::SourceValue)?;
        let native = values
            .get_mut(target)
            .and_then(Value::as_array_mut)
            .filter(|rows| rows.len() == records.len())
            .ok_or(Refusal::Representation)?;
        let previous = inputs
            .prior_hardware
            .and_then(|body| body.get(target))
            .map(|value| {
                value
                    .items()
                    .map(|items| items.collect::<Vec<_>>())
                    .filter(|items| items.len() == native.len())
                    .ok_or(Refusal::TargetConflict)
            })
            .transpose()?;
        for (index, (report, row)) in records.zip(native).enumerate() {
            let row = row.as_object_mut().ok_or(Refusal::Representation)?;
            let [model, vendor] = CARRIER_FIELDS.map(|(member, _, _, _)| read_text(report, member));
            let names = [model?, vendor?];
            let prior_row = previous
                .as_ref()
                .and_then(|records| records.get(index).copied());
            let device = if let Some(prior) = prior_row {
                for field in ["device_ref", "model_ref", "vendor_name_ref"] {
                    if let Some(link) = prior.get(field) {
                        let text = link.string().ok_or(Refusal::TargetConflict)?;
                        charge(budget, text.len() + 72)?;
                        row.insert(field.into(), Value::String(text.to_owned()));
                    }
                }
                match prior.get("device_ref").and_then(RawNode::string) {
                    Some(pointer) => pointer.to_owned(),
                    None if names.iter().all(Option::is_none) => continue,
                    None => return Err(Refusal::TargetConflict),
                }
            } else if names.iter().all(Option::is_none) {
                continue;
            } else {
                let ordinal = existing_device_count + carriers.len();
                if ordinal >= 4096 {
                    return Err(Refusal::OutputLimit);
                }
                let mut value = Map::new();
                for (name, (_, _, _, path)) in names.iter().zip(CARRIER_FIELDS) {
                    if let Some(text) = name {
                        let (outer, inner) = path.split_once('/').ok_or(Refusal::Representation)?;
                        charge(budget, text.len() + 128)?;
                        value.insert(outer.into(), json!({(inner): text}));
                    }
                }
                carriers.push(Value::Object(value));
                format!("/device/{ordinal}")
            };
            row.insert("device_ref".into(), Value::String(device.clone()));
            for (name, (member, link, _, target_field)) in names.into_iter().zip(CARRIER_FIELDS) {
                let Some(text) = name else { continue };
                let pointer = format!("{device}/{target_field}");
                if let Some(prior) = prior_row
                    && (prior.get(link).and_then(RawNode::string) != Some(pointer.as_str())
                        || resolve_pointer(inputs.original, &pointer).and_then(RawNode::string)
                            != Some(text))
                {
                    return Err(Refusal::TargetConflict);
                }
                let source = format!("{}/{source}/{index}/{member}", inputs.source_path);
                charge(budget, source.len() * 2 + pointer.len() * 2 + 128)?;
                row.insert(link.into(), Value::String(pointer.clone()));
                converted.push(RecordPair {
                    source: source.clone(),
                    target: pointer,
                });
                claimed.insert(source);
            }
        }
    }
    unconverted.retain(|pointer| !claimed.contains(pointer));
    Ok(carriers)
}

fn read_text<'a>(record: RawNode<'a>, member: &str) -> Result<Option<&'a str>, Refusal> {
    record
        .get(member)
        .map(|node| node.string().ok_or(Refusal::SourceValue))
        .transpose()
}

fn charge(budget: &mut usize, size: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(size).ok_or(Refusal::OutputLimit)?;
    Ok(())
}
