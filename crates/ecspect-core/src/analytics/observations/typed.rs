//! Association-bound equality index. Original values stay in the occurrence.
//! Private construction requires admitted extraction; this is not a historical
//! record parser or an authorization boundary for arbitrary external values.
use super::{
    PreparationError, encode,
    values::{ValueError, ValuePlan},
};
use crate::observables::{Plan, extract::ObservableOccurrence};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberScope {
    Component,
    Context,
}

/// Owned index member whose key and metadata are also covered by record identity.
/// A key is for equality only; lexical key order is not numeric order. Original
/// evidence is retained once, in the corresponding occurrence component/context.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct StoredMember {
    scope: MemberScope,
    name: String,
    source_field: String,
    path: String,
    source_type: String,
    kind: &'static str,
    key: String,
}
impl StoredMember {
    pub fn scope(&self) -> MemberScope {
        self.scope
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn source_field(&self) -> &str {
        &self.source_field
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn source_type(&self) -> &str {
        &self.source_type
    }
    pub fn kind(&self) -> &str {
        self.kind
    }
    pub fn key(&self) -> &str {
        &self.key
    }
}

pub(super) type ValuePlans = BTreeMap<&'static str, ValuePlan>;

fn error(observable: &str, member: &str, path: &str, cause: ValueError) -> PreparationError {
    PreparationError::TypedValue {
        observable: observable.to_owned(),
        member: member.to_owned(),
        path: path.to_owned(),
        cause: Box::new(cause),
    }
}

/// At most the thirteen supported primitive plans, reused across all occurrences.
/// Selected optional/context types are checked even when absent in an event.
pub(super) fn compile(plan: &Plan, names: &[&str]) -> Result<ValuePlans, PreparationError> {
    let mut values = ValuePlans::new();
    for &name in names {
        let definition = plan
            .get(name)
            .ok_or(PreparationError::Invalid("unknown indexed recipe"))?;
        for (alternative, row) in definition.associations().iter().enumerate() {
            for component in row.fields.keys().chain(row.optional_fields.keys()) {
                let ty = plan
                    .component_storage_type(name, alternative, component)
                    .ok_or(PreparationError::Invalid("component storage type missing"))?;
                if !values.contains_key(ty.projected) {
                    let value = ValuePlan::new(ty.projected)
                        .map_err(|cause| error(name, component, ty.path, cause))?;
                    values.insert(value.kind(), value);
                }
            }
            for context in &row.context_fields {
                let kind = plan
                    .context_storage_type(name, alternative, &context.path)
                    .ok_or(PreparationError::Invalid("context storage type missing"))?;
                if !values.contains_key(kind) {
                    let value = ValuePlan::new(kind)
                        .map_err(|cause| error(name, &context.path, &context.path, cause))?;
                    values.insert(value.kind(), value);
                }
            }
        }
    }
    Ok(values)
}

pub(super) fn bind(
    plan: &Plan,
    values: &ValuePlans,
    occurrence: &ObservableOccurrence<'_>,
    cap: usize,
    budget_name: &'static str,
) -> Result<Vec<StoredMember>, PreparationError> {
    let mut members = Vec::new();
    let mut remaining = cap;
    for (scope, fields) in [
        (MemberScope::Component, &occurrence.components),
        (MemberScope::Context, &occurrence.context),
    ] {
        for (name, atoms) in fields {
            let (field, source_type, kind) = match scope {
                MemberScope::Component => {
                    let ty = plan
                        .component_storage_type(&occurrence.name, occurrence.alternative, name)
                        .ok_or(PreparationError::Invalid(
                            "component outside admitted association",
                        ))?;
                    (ty.path, ty.source, ty.projected)
                }
                MemberScope::Context => {
                    let kind = plan
                        .context_storage_type(&occurrence.name, occurrence.alternative, name)
                        .ok_or(PreparationError::Invalid(
                            "context outside admitted association",
                        ))?;
                    (name.as_str(), kind, kind)
                }
            };
            let value_plan = values
                .get(kind)
                .ok_or(PreparationError::Invalid("compiled value plan missing"))?;
            for atom in atoms {
                if remaining == 0 {
                    return Err(PreparationError::Limit(budget_name));
                }
                let key = value_plan
                    .check(&atom.value)
                    .and_then(|checked| checked.comparison_key())
                    .and_then(|bytes| String::from_utf8(bytes).map_err(ValueError::Utf8))
                    .map_err(|cause| error(&occurrence.name, name, &atom.path, cause))?;
                let member = StoredMember {
                    scope,
                    name: name.clone(),
                    source_field: field.to_owned(),
                    path: atom.path.clone(),
                    source_type: source_type.to_owned(),
                    kind: value_plan.kind(),
                    key,
                };
                // Charge each complete member before retaining it. Full record
                // encoding additionally charges array framing and original payload.
                // One bounded key/encoded member may exist transiently; no RSS claim.
                let size = encode(&member, remaining, budget_name)?.len();
                remaining = remaining
                    .checked_sub(size)
                    .ok_or(PreparationError::Limit(budget_name))?;
                members.push(member);
            }
        }
    }
    Ok(members)
}
