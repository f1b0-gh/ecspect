//! Store structured Image tags by native Container occurrence and source ordinal.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};

fn charge(budget: &mut usize, amount: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

pub(super) fn build(
    tags: RawNode<'_>,
    container: &str,
    budget: &mut usize,
) -> Result<(Value, Value), Refusal> {
    let tags = tags.items().ok_or(Refusal::SourceValue)?;
    charge(budget, tags.len() * 96 + 32)?;
    let mut dictionary = Map::new();
    let mut rows = Vec::new();
    for tag in tags {
        let mut members = tag.members().ok_or(Refusal::SourceValue)?;
        if members.any(|(name, _)| !matches!(name, "name" | "value" | "values")) {
            return Err(Refusal::SourceValue);
        }
        let name = tag
            .get("name")
            .and_then(RawNode::string)
            .filter(|name| !name.is_empty())
            .ok_or(Refusal::SourceValue)?;
        let value = tag.get("value");
        let values = tag.get("values");
        if value.is_none() && values.is_none() {
            return Err(Refusal::SourceValue);
        }
        charge(budget, container.len() + name.len() * 4 + 128)?;
        let key = format!(
            "{container}/labels/{}",
            name.replace('~', "~0").replace('/', "~1")
        );
        let entry = dictionary
            .entry(name)
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .ok_or(Refusal::Representation)?;
        let mut row = Map::from_iter([("key_ref".into(), json!(key))]);
        if let Some(value) = value {
            let pointer = push_value(entry, value, &key, budget)?;
            row.insert("value_ref".into(), json!(pointer));
        }
        if let Some(values) = values {
            let values = values.items().ok_or(Refusal::SourceValue)?;
            charge(budget, values.len() * 32 + 32)?;
            let pointers = values
                .map(|value| push_value(entry, value, &key, budget))
                .collect::<Result<Vec<_>, _>>()?;
            row.insert("values_refs".into(), json!(pointers));
        }
        rows.push(Value::Object(row));
    }
    Ok((Value::Object(dictionary), Value::Array(rows)))
}

fn push_value(
    entry: &mut Vec<Value>,
    value: RawNode<'_>,
    key: &str,
    budget: &mut usize,
) -> Result<String, Refusal> {
    let value = value.string().ok_or(Refusal::SourceValue)?;
    charge(budget, value.len() + key.len() + 64)?;
    let pointer = format!("{key}/{}", entry.len());
    entry.push(json!(value));
    Ok(pointer)
}
