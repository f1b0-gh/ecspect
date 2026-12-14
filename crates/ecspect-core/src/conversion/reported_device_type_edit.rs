//! Apply the Device Type to the exact Config State observation without relocating evidence.

use super::{
    Refusal,
    reported_device_type::{DeviceType, DeviceTypePlan},
};
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{RawDocument, RawNode},
    reported_device_owner::{MatchError, match_config_state},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};

const TYPE: &str = "/host/type";
const POOL: &str = "/ecspect/target/host_observation/";

pub(crate) fn project(
    vocabulary: &DeviceTypePlan,
    plan: &ValidationPlan,
    source: RawNode<'_>,
    context: &RawDocument<'_>,
) -> Result<Option<String>, Refusal> {
    let admitted = vocabulary.admit(source)?;
    let pointer = match_config_state(plan, context, source).map_err(|error| match error {
        MatchError::InvalidNativeContext => Refusal::TargetInvalid,
        _ => Refusal::Association,
    })?;
    let index = pointer
        .strip_prefix(POOL)
        .and_then(|text| text.parse().ok())
        .ok_or(Refusal::Association)?;
    let root = context.root();
    let observation = resolve_pointer(root, pointer).ok_or(Refusal::TargetInvalid)?;
    let original_host_type = resolve_pointer(root, TYPE);
    let mut host_insert = None;
    let mut fields = Vec::new();
    let final_host_type = match admitted.kind {
        DeviceType::Named(name) => {
            if observation.get("unmapped_type_code").is_some() {
                return Err(Refusal::TargetConflict);
            }
            match original_host_type {
                None => host_insert = Some(name),
                Some(node) if node.string() == Some(name) => {}
                Some(_) => return Err(Refusal::TargetConflict),
            }
            preserve_or_insert(&mut fields, observation, "type_ref", json!(TYPE))?;
            Some(name)
        }
        DeviceType::Unmapped(code) => {
            if observation.get("type_ref").is_some() {
                return Err(Refusal::TargetConflict);
            }
            preserve_or_insert(&mut fields, observation, "unmapped_type_code", json!(code))?;
            original_host_type.and_then(RawNode::string)
        }
    };
    match (
        admitted.label,
        observation.get("reported_type_label"),
        observation.get("type_label_ref"),
    ) {
        (None, None, None) => {}
        (Some(label), Some(stored), None) if stored.string() == Some(label) => {}
        (Some(label), None, Some(reference))
            if reference.string() == Some(TYPE) && final_host_type == Some(label) => {}
        (Some(label), None, None) if final_host_type == Some(label) => {
            fields.push(("type_label_ref", json!(TYPE)));
        }
        (Some(label), None, None) => fields.push(("reported_type_label", json!(label))),
        _ => return Err(Refusal::TargetConflict),
    }
    let mut insertions = Vec::new();
    if let Some(host_type) = host_insert {
        insertions.push((
            vec![Segment::Key("host"), Segment::Key("type")],
            json!(host_type),
        ));
    }
    for (field, value) in fields {
        insertions.push((
            vec![
                Segment::Key("ecspect"),
                Segment::Key("target"),
                Segment::Key("host_observation"),
                Segment::Index(index),
                Segment::Key(field),
            ],
            value,
        ));
    }
    if insertions.is_empty() {
        return Ok(None);
    }
    let documents = insertions
        .iter()
        .map(|(_, value)| serde_json::to_string(value))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Refusal::Representation)?;
    let parsed = documents
        .iter()
        .map(|raw| RawDocument::parse(raw.as_bytes()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Refusal::Representation)?;
    let edits: Vec<_> = insertions
        .iter()
        .zip(&parsed)
        .map(|((path, _), raw)| LocatedEdit {
            target: path,
            value: raw.root(),
        })
        .collect();
    let candidate = edit::render_at(root, &edits)
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)?;
    if !plan
        .validate_raw(candidate.as_bytes())
        .map_err(|_| Refusal::Representation)?
        .structure_valid()
    {
        return Err(Refusal::TargetInvalid);
    }
    Ok(Some(candidate))
}

fn preserve_or_insert(
    fields: &mut Vec<(&'static str, Value)>,
    observation: RawNode<'_>,
    key: &'static str,
    value: Value,
) -> Result<(), Refusal> {
    if let Some(found) = observation.get(key) {
        let equal = match value {
            Value::String(text) => found.string() == Some(text.as_str()),
            Value::Number(number) => found.number().and_then(|n| n.as_u64()) == number.as_u64(),
            _ => false,
        };
        if !equal {
            return Err(Refusal::TargetConflict);
        }
    } else {
        fields.push((key, value));
    }
    Ok(())
}
