//! Preserve dictionary entries and per-occurrence Image tag references.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};

pub(super) fn stage(tags: RawNode<'_>, container_index: usize) -> Result<(Value, Value), Refusal> {
    append(tags, container_index, Map::new())
}

pub(super) fn append(
    tags: RawNode<'_>,
    container_index: usize,
    mut labels: Map<String, Value>,
) -> Result<(Value, Value), Refusal> {
    let tags = tags.items().ok_or(Refusal::SourceValue)?;
    let mut observations = Vec::new();
    for tag in tags {
        let mut members = tag.members().ok_or(Refusal::SourceValue)?;
        if members.any(|(name, _)| !matches!(name, "name" | "value" | "values")) {
            return Err(Refusal::SourceValue);
        }
        let name = tag
            .get("name")
            .and_then(RawNode::string)
            .filter(|value| !value.is_empty())
            .ok_or(Refusal::SourceValue)?;
        let value = tag
            .get("value")
            .map(|value| value.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        let values = tag
            .get("values")
            .map(|values| values.items().ok_or(Refusal::SourceValue))
            .transpose()?;
        if value.is_none() && values.is_none() {
            return Err(Refusal::SourceValue);
        }
        let escaped = name.replace('~', "~0").replace('/', "~1");
        let key = format!("/container/{container_index}/labels/{escaped}");
        let entry = labels
            .entry(name)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(Refusal::ContextShape)?;
        let mut observation = Map::from_iter([("key_ref".into(), json!(key))]);
        if let Some(value) = value {
            observation.insert("value_ref".into(), json!(format!("{key}/{}", entry.len())));
            entry.push(json!(value));
        }
        if let Some(values) = values {
            let mut pointers = Vec::new();
            for value in values {
                let value = value.string().ok_or(Refusal::SourceValue)?;
                pointers.push(format!("{key}/{}", entry.len()));
                entry.push(json!(value));
            }
            observation.insert("values_refs".into(), json!(pointers));
        }
        observations.push(Value::Object(observation));
    }
    Ok((Value::Object(labels), Value::Array(observations)))
}
