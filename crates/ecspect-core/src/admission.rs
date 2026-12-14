//! Native binding declaration admission, independent from source evaluation.
use crate::{Error, catalogue::Catalogue, ecs::EcsReference, evaluate};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    id: String,
    name: String,
    instantiated_as: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    metadata: String,
    native_id: String,
    native_name: String,
    requires: Vec<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    format_version: u32,
    ecs_version: String,
    native_object: Selection,
    metadata_object: Selection,
    approved_native_fields: BTreeMap<String, Vec<String>>,
    bindings: BTreeMap<String, Binding>,
    metadata_fields: BTreeMap<String, String>,
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

fn identity(model: &Value, selection: &Selection, roles: &[&str]) -> Result<(), Error> {
    if selection.id.is_empty()
        || model["name"] != selection.name
        || model["instantiated_as"] != selection.instantiated_as
    {
        return Err(invalid(format!(
            "binding declaration identity: {}",
            selection.id
        )));
    }
    let declared = model["roles"]
        .as_array()
        .ok_or_else(|| invalid("binding roles must be an array"))?;
    if declared.len() != roles.len() {
        return Err(invalid("binding roles must exactly match policy"));
    }
    for role in roles {
        if declared.iter().filter(|v| v.as_str() == Some(role)).count() != 1 {
            return Err(invalid(format!(
                "missing or duplicate binding role: {role}"
            )));
        }
    }
    Ok(())
}

/// Compare policy to evaluated declarations and the independently pinned ECS reference.
/// This is the identity/metadata binding gate, not the complete catalogue invariant suite.
/// Prerequisite path resolution needs full schema context (including custom fields).
pub fn check_binding_declarations(
    policy: &Value,
    native: &Value,
    metadata: &Value,
) -> Result<(), Error> {
    let policy: Policy = serde_json::from_value(policy.clone())?;
    if policy.format_version != 1
        || policy.ecs_version != "9.5.0"
        || policy.bindings.is_empty()
        || policy.metadata_fields.is_empty()
        || !policy
            .bindings
            .keys()
            .eq(policy.approved_native_fields.keys())
    {
        return Err(invalid("unsupported binding policy version or role sets"));
    }
    let roles: Vec<_> = policy.bindings.keys().map(String::as_str).collect();
    identity(native, &policy.native_object, &roles)?;
    identity(metadata, &policy.metadata_object, &roles)?;
    let reference = EcsReference::load()?;
    for (role, binding) in &policy.bindings {
        let approved = &policy.approved_native_fields[role];
        if approved.is_empty()
            || !approved.contains(&binding.native_id)
            || !approved.contains(&binding.native_name)
            || binding.metadata.is_empty()
            || binding.requires.is_empty()
            || binding.requires.iter().any(Vec::is_empty)
            || !policy
                .metadata_fields
                .keys()
                .any(|p| p.starts_with(&format!("{}.", binding.metadata)))
            || binding.metadata
                != format!("ecspect.{role}.{}", policy.metadata_object.instantiated_as)
        {
            return Err(invalid(format!("invalid approved binding: {role}")));
        }
        reference.check_types(
            &approved
                .iter()
                .map(|p| (p.clone(), "keyword".to_owned()))
                .collect(),
        )?;
        if native["identity_fields"][role] != binding.native_id {
            return Err(invalid(format!("native identity role drift: {role}")));
        }
        let fields = native["ecs_fields"][role]
            .as_array()
            .ok_or_else(|| invalid("native ECS fields must be an array"))?;
        for path in approved {
            if fields
                .iter()
                .filter(|v| v.as_str() == Some(path.as_str()))
                .count()
                != 1
            {
                return Err(invalid(format!(
                    "missing or duplicate admitted native field: {role}/{path}"
                )));
            }
        }
    }
    let fields = metadata["fields"]
        .as_array()
        .ok_or_else(|| invalid("metadata fields must be an array"))?;
    for (path, kind) in &policy.metadata_fields {
        let selected: Vec<_> = fields.iter().filter(|v| v["path"] == *path).collect();
        if selected.len() != 1 || selected[0]["type"] != *kind {
            return Err(invalid(format!("metadata binding leaf/type drift: {path}")));
        }
    }
    Ok(())
}

pub fn check_bindings(root: &Path) -> Result<(), Error> {
    EcsReference::check_root(root)?;
    let catalogue = Catalogue::load(root)?;
    let policy = evaluate(&root.join("catalogue/policies/user-context.ncl"), None)?;
    let typed: Policy = serde_json::from_value(policy.clone())?;
    check_binding_declarations(
        &policy,
        &catalogue.definition(&typed.native_object.id)?,
        &catalogue.definition(&typed.metadata_object.id)?,
    )
}
