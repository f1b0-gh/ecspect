//! Choose unused interface and address occurrences without changing existing positions.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};
use serde_json::{Map, Value, json};

const MAX_OCCURRENCES: usize = 4096;

pub(super) fn pool_slot(root: RawNode<'_>) -> Result<(usize, bool), Refusal> {
    let target = root.get("entity").and_then(|entity| entity.get("target"));
    match target {
        None => Ok((0, false)),
        Some(value) if value.kind() == Kind::Object => Ok((1, true)),
        Some(value) => Ok((next_index(value)?, false)),
    }
}

#[derive(Default)]
pub(super) struct AddressEdits {
    pub(super) ip: Option<String>,
    pub(super) hostname: Option<String>,
    pub(super) append_owner: Option<Value>,
    pub(super) append_fields: Vec<(&'static str, Value)>,
    pub(super) insert_fields: Vec<(&'static str, Value)>,
}

pub(super) fn address_edits(
    root: RawNode<'_>,
    ip: Option<&str>,
    hostname: Option<&str>,
) -> Result<AddressEdits, Refusal> {
    let mut plan = AddressEdits::default();
    if ip.is_none() && hostname.is_none() {
        return Ok(plan);
    }
    let related = root.get("related");
    let inputs = [("ip", ip), ("hosts", hostname)];
    let mut paths = [None, None];
    if let Some(array) = related.filter(|value| value.kind() == Kind::Array) {
        let index = next_index(array)?;
        let mut row = Map::new();
        for (index_in_plan, (name, value)) in inputs.into_iter().enumerate() {
            if let Some(value) = value {
                paths[index_in_plan] = Some(format!("/related/{index}/{name}/0"));
                row.insert(name.into(), json!([value]));
            }
        }
        plan.append_owner = Some(Value::Object(row));
    } else {
        if related.is_some_and(|value| value.kind() != Kind::Object) {
            return Err(Refusal::ContextShape);
        }
        for (index_in_plan, (name, value)) in inputs.into_iter().enumerate() {
            let Some(value) = value else { continue };
            let index = match related.and_then(|owner| owner.get(name)) {
                None => {
                    plan.insert_fields.push((name, json!([value])));
                    0
                }
                Some(array) => {
                    let index = next_index(array)?;
                    let mut values = array
                        .items()
                        .ok_or(Refusal::ContextShape)?
                        .map(|value| value.string().ok_or(Refusal::ContextShape))
                        .collect::<Result<Vec<_>, _>>()?;
                    values.push(value);
                    plan.append_fields.push((name, json!(values)));
                    index
                }
            };
            paths[index_in_plan] = Some(format!("/related/{name}/{index}"));
        }
    }
    [plan.ip, plan.hostname] = paths;
    Ok(plan)
}

fn next_index(array: RawNode<'_>) -> Result<usize, Refusal> {
    let count = array.items().ok_or(Refusal::ContextShape)?.len();
    if count >= MAX_OCCURRENCES {
        return Err(Refusal::OutputLimit);
    }
    Ok(count)
}

#[cfg(test)]
#[path = "reported_dhcp_relay_transaction_tests.rs"]
mod tests;
