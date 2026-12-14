//! Render shared container facts with references relative to one native occurrence.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};

pub(super) const MEMBERS: [&str; 7] = [
    "uid",
    "name",
    "runtime",
    "network_driver",
    "size",
    "labels",
    "tag",
];
pub(super) const NATIVE_TEXT: [(&str, &str, &str, &str); 3] = [
    ("uid", "id", "uid_ref", "container_uid_ref"),
    ("name", "name", "name_ref", "container_name_ref"),
    ("runtime", "runtime", "runtime_ref", "container_runtime_ref"),
];

pub(super) struct Facts {
    pub(super) native: Value,
    pub(super) observation: Value,
}

fn charge(remaining: &mut usize, amount: usize) -> Result<(), Refusal> {
    *remaining = remaining.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

fn text<'a>(node: RawNode<'a>, budget: &mut usize) -> Result<&'a str, Refusal> {
    let value = node.string().ok_or(Refusal::SourceValue)?;
    charge(budget, value.len() + 16)?;
    Ok(value)
}

pub(super) fn stage(
    record: RawNode<'_>,
    pointer: &str,
    budget: &mut usize,
) -> Result<Facts, Refusal> {
    if record.members().is_none() {
        return Err(Refusal::SourceValue);
    }
    charge(budget, pointer.len() + 64)?;
    let mut native = Map::new();
    let mut observation = Map::from_iter([("native_ref".into(), json!(pointer))]);
    for (source, target, reference, _) in NATIVE_TEXT {
        if let Some(node) = record.get(source) {
            let value = text(node, budget)?;
            if matches!(source, "uid" | "name") && value.trim().is_empty() {
                return Err(Refusal::SourceValue);
            }
            charge(budget, pointer.len() + target.len() + reference.len() + 32)?;
            native.insert(target.into(), json!(value));
            observation.insert(reference.into(), json!(format!("{pointer}/{target}")));
        }
    }
    if !native.contains_key("id") && !native.contains_key("name") {
        return Err(Refusal::SourceValue);
    }
    if let Some(driver) = record.get("network_driver") {
        observation.insert("network_driver".into(), json!(text(driver, budget)?));
    }
    if let Some(size) = record.get("size") {
        let size = size
            .number()
            .and_then(|value| value.as_i64())
            .filter(|value| *value >= 0)
            .ok_or(Refusal::SourceValue)?;
        charge(budget, 64)?;
        observation.insert("image_size".into(), json!(size));
    }
    if let Some(labels) = record.get("labels") {
        let labels = labels.items().ok_or(Refusal::SourceValue)?;
        charge(budget, labels.len() * 32 + 32)?;
        let labels = labels
            .map(|label| text(label, budget))
            .collect::<Result<Vec<_>, _>>()?;
        observation.insert("atomic_labels".into(), json!(labels));
    }
    if let Some(tag) = record.get("tag") {
        let tag = text(tag, budget)?;
        charge(budget, pointer.len() + 64)?;
        native.insert("image".into(), json!({"tag":[tag]}));
        observation.insert("tag_ref".into(), json!(format!("{pointer}/image/tag/0")));
    }
    Ok(Facts {
        native: Value::Object(native),
        observation: Value::Object(observation),
    })
}
