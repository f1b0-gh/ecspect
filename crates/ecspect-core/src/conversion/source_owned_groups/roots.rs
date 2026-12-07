//! Additional class roots share a pool, never their occurrence references.
use super::{Error, Originals, Refusal, SourceOwnedGroup, invalid};
use crate::{raw_document::RawNode, validation::resolve_pointer};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceOwnedRoot {
    pub source_field: String,
    pub source_array: bool,
    pub event_reference: String,
    pub event_binding: String,
}
#[derive(Debug, Serialize)]
pub struct SourceOwnedRootResult {
    pub source_field: String,
    pub source_array: bool,
    pub event_reference: String,
    pub present: bool,
    pub records: usize,
}
pub(super) fn array(value: &Value, key: &str, default: bool) -> Result<bool, Error> {
    match value.get(key) {
        None => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(invalid("source-owned cardinality must be boolean")),
    }
}
impl SourceOwnedRoot {
    pub(super) fn records(&self, base: &Value) -> Result<Value, Error> {
        if !super::super::contract::name(&self.source_field)
            || !super::super::contract::name(&self.event_binding)
            || self.event_reference.len() > 1024
            || !self
                .event_reference
                .split('.')
                .all(super::super::contract::name)
        {
            return Err(invalid("invalid source-owned root partition"));
        }
        let mut records = base.clone();
        let map = records
            .as_object_mut()
            .ok_or_else(|| invalid("record body required"))?;
        map.insert("source_array".into(), Value::Bool(self.source_array));
        map.insert(
            "event_reference".into(),
            Value::String(self.event_reference.clone()),
        );
        map.insert(
            "event_binding".into(),
            Value::String(self.event_binding.clone()),
        );
        super::source_owned::check_declaration(&records)?;
        Ok(records)
    }
}
fn reference(
    node: RawNode<'_>,
    pool: Option<RawNode<'_>>,
    prefix: &str,
    used: &mut BTreeSet<usize>,
    previous: &mut Option<usize>,
) -> Result<(), Refusal> {
    let pointer = node.string().ok_or(Refusal::ContextShape)?;
    let suffix = pointer.strip_prefix(prefix).ok_or(Refusal::ContextShape)?;
    let index: usize = suffix.parse().map_err(|_| Refusal::ContextShape)?;
    if suffix != index.to_string()
        || previous.is_some_and(|old| old >= index)
        || !used.insert(index)
        || used.len() > 4096
        || pool
            .and_then(|p| p.at(index))
            .is_none_or(|p| p.members().is_none())
    {
        return Err(Refusal::ContextShape);
    }
    *previous = Some(index);
    Ok(())
}
/// All references resolve against ORIGINAL context, before any root writes.
/// Additional-root transactions replay arrays only in canonical append order.
pub(super) fn preflight(
    group: &SourceOwnedGroup,
    originals: &Originals<'_, '_>,
) -> Result<Vec<SourceOwnedRootResult>, Refusal> {
    if group.roots.is_empty() {
        return Ok(Vec::new());
    }
    let target = group.records["target_collection"]
        .as_str()
        .ok_or(Refusal::Representation)?;
    let pool_path = format!("/{}", target.replace('.', "/"));
    let pool = resolve_pointer(originals.context.root(), &pool_path);
    if pool.is_some_and(|p| p.items().is_none()) {
        return Err(Refusal::ContextShape);
    }
    let prefix = format!("{pool_path}/");
    let mut used = BTreeSet::new();
    let mut out = Vec::new();
    let root_reference = group.records["event_reference"]
        .as_str()
        .ok_or(Refusal::Representation)?;
    let root_array =
        array(&group.records, "source_array", true).map_err(|_| Refusal::Representation)?;
    for (field, is_array, owner_ref) in
        std::iter::once((group.source_field.as_str(), root_array, root_reference)).chain(
            group.roots.iter().map(|r| {
                (
                    r.source_field.as_str(),
                    r.source_array,
                    r.event_reference.as_str(),
                )
            }),
        )
    {
        let source = originals.source.root().get(field);
        let count = match source {
            None => 0,
            Some(n) if is_array => n.items().ok_or(Refusal::SourceValue)?.len(),
            Some(n) if n.members().is_some() => 1,
            Some(_) => return Err(Refusal::SourceValue),
        };
        if count > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let pointer = format!("/{}", owner_ref.replace('.', "/"));
        if let Some(value) = resolve_pointer(originals.context.root(), &pointer) {
            let mut previous = None;
            if is_array {
                let items = value.items().ok_or(Refusal::ContextShape)?;
                if items.len() > 4096 {
                    return Err(Refusal::OutputLimit);
                }
                for item in items {
                    reference(item, pool, &prefix, &mut used, &mut previous)?;
                }
            } else {
                reference(value, pool, &prefix, &mut used, &mut previous)?;
            }
        }
        out.push(SourceOwnedRootResult {
            source_field: field.into(),
            source_array: is_array,
            event_reference: owner_ref.into(),
            present: source.is_some(),
            records: count,
        });
    }
    Ok(out)
}
