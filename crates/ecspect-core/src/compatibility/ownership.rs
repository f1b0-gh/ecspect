//! Compact declaration context for cross-worker ancestor checks.
use super::Finding;
use crate::model::definitions::ObjectDef;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Projection of a typed object, not a proof of full object or field admission.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectContext {
    name: String,
    within: Vec<String>,
    roles: Vec<String>,
    state_graph: bool,
    has_native_fields: bool,
    has_native_identity: bool,
}
impl From<&ObjectDef> for ObjectContext {
    fn from(object: &ObjectDef) -> Self {
        Self {
            name: object.name.clone(),
            within: object.within.clone(),
            roles: object.roles.clone(),
            state_graph: object.state_graph,
            has_native_fields: !object.ecs_fields.is_empty(),
            has_native_identity: !object.identity_fields.is_empty(),
        }
    }
}
impl ObjectContext {
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Check the generic `within` chain against the complete object collection.
/// Keys are source definition IDs. Duplicate names cannot resolve an ancestor.
/// Specialized metadata bindings and custom path ownership are separate checks.
pub fn check_ownership(objects: &BTreeMap<String, ObjectContext>) -> Vec<Finding> {
    let mut names = BTreeMap::new();
    for object in objects.values() {
        names
            .entry(object.name.as_str())
            .and_modify(|parent| *parent = None)
            .or_insert(Some(object));
    }
    let mut findings = Vec::new();
    for (id, object) in objects {
        if object.within.is_empty() {
            continue;
        }
        let valid = object.roles == ["target"]
            && !object.state_graph
            && !object.has_native_fields
            && !object.has_native_identity
            && object.within.iter().collect::<BTreeSet<_>>().len() == object.within.len()
            && object.within.iter().enumerate().all(|(index, name)| {
                name != &object.name
                    && names
                        .get(name.as_str())
                        .and_then(|parent| *parent)
                        .is_some_and(|parent| {
                            parent.roles == ["target"] && parent.within == object.within[..index]
                        })
            });
        if !valid {
            let mut finding = Finding::error(
                "I5",
                &object.name,
                "within requires an unambiguous declared ancestor chain and target metadata without native identity",
            );
            finding.definition = Some(id.clone());
            findings.push(finding);
        }
    }
    findings
}
