//! Preserve reported Image identifiers and tag ordinals on one Container occurrence.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};

pub(super) struct Facts {
    pub(super) native: Value,
    pub(super) observation: Value,
}

fn charge(budget: &mut usize, bytes: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(bytes).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

fn text<'a>(node: RawNode<'a>, budget: &mut usize) -> Result<&'a str, Refusal> {
    let value = node.string().ok_or(Refusal::SourceValue)?;
    charge(budget, value.len() + 16)?;
    Ok(value)
}

pub(super) fn stage(
    image: RawNode<'_>,
    pointer: &str,
    legacy: Option<&str>,
    budget: &mut usize,
) -> Result<Facts, Refusal> {
    charge(budget, pointer.len() * 4 + 128)?;
    let uid = text(image.get("uid").ok_or(Refusal::SourceValue)?, budget)?;
    if uid.trim().is_empty() {
        return Err(Refusal::SourceValue);
    }
    let numeric = image
        .get("uid_numeric")
        .map(|node| {
            node.number()
                .and_then(|value| value.as_i64())
                .map(|value| value.to_string())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()?;
    let (identifier, uid_path, numeric_path) = match numeric.as_deref() {
        Some(numeric) if numeric != uid => (json!([uid, numeric]), "id/0", Some("id/1")),
        Some(_) => (json!(uid), "id", Some("id")),
        None => (json!(uid), "id", None),
    };
    let mut native = Map::from_iter([("id".into(), identifier)]);
    let mut observation =
        Map::from_iter([("uid_ref".into(), json!(format!("{pointer}/{uid_path}")))]);
    if let Some(path) = numeric_path {
        observation.insert("uid_numeric_ref".into(), json!(format!("{pointer}/{path}")));
    }
    if let Some(name) = image.get("name") {
        native.insert("name".into(), json!(text(name, budget)?));
        observation.insert("name_ref".into(), json!(format!("{pointer}/name")));
    }

    let mut tags = Vec::new();
    if let Some(tag) = legacy {
        charge(budget, tag.len() + 16)?;
        tags.push(tag);
    }
    if let Some(tag) = image.get("tag") {
        let ordinal = tags.len();
        tags.push(text(tag, budget)?);
        observation.insert("tag_ref".into(), json!(format!("{pointer}/tag/{ordinal}")));
    }
    if !tags.is_empty() {
        native.insert("tag".into(), json!(tags));
    }
    if let Some(labels) = image.get("labels") {
        let labels = labels.items().ok_or(Refusal::SourceValue)?;
        charge(budget, labels.len() * 32 + 32)?;
        let labels = labels
            .map(|node| text(node, budget))
            .collect::<Result<Vec<_>, _>>()?;
        observation.insert("atomic_labels".into(), json!(labels));
    }
    Ok(Facts {
        native: Value::Object(native),
        observation: Value::Object(observation),
    })
}
