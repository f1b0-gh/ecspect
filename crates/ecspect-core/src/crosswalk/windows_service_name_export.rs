//! Export the three guarded name paths from the registered Windows service declaration.
use super::*;
use std::collections::BTreeMap;

pub(super) const ROLE: &str = "record_reported_windows_service_name";
const KEY: &str = "reported_windows_service_names";

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("Missing Windows service correspondence path"))
}

pub(super) fn branches(group: &FreshRecordGroup) -> Result<Vec<RecordProjectionBranch>, Error> {
    let rule = &group.records[KEY];
    let context = text(&rule["context"])?;
    let pool = text(&rule["collection"])?;
    let current = &rule["current"];
    let previous = &rule["previous"];
    let intended = &rule["intended"];
    let service = format!("{}.name", text(&current["source"]["field"])?);
    let previous_name = format!("{}.name", text(&previous["source"]["field"])?);
    let desired = text(&intended["reported_name"])?;
    let role = |definition: &Value| -> Result<Value, Error> {
        let link = text(&definition["anchor_field"])?;
        Ok(json!({
            "designation":definition["designation"],
            "anchor_path":format!("{context}.{link}"),
            "binding":definition["native_binding"],
            "native_reference":definition["native_reference"],
        }))
    };
    let current_role = role(current)?;
    let previous_role = role(previous)?;
    let mut intended_role = role(intended)?;
    intended_role["source_activity_ids"] = intended["source_activities"].clone();
    intended_role["source_status_ids"] = intended["source_status_ids"].clone();
    intended_role["native_context"] = intended["native_context"].clone();
    intended_role["reciprocal_binding"] = intended["reciprocal"].clone();
    intended_role["requires_matching_native_outcome"] = json!(true);
    let name_ref = format!("{pool}.{}", text(&current["name_reference"])?);
    let native_scope = format!("{pool}.native_scope");
    let native_ref = format!("{pool}.native_ref");
    let reciprocal = format!("{pool}.event_ref");
    let state_mode = format!("{pool}.state_mode");
    let desired_path = format!("{pool}.{desired}");
    let stage = json!("original_and_staged_observation_unchanged");
    let name = "service.name";
    let common = |field: String, target: &str, predicate| RecordProjectionBranch {
        field,
        target: target.into(),
        predicate,
        role: ROLE,
    };
    let current_ref = text(&current_role["anchor_path"])?;
    let previous_ref = text(&previous_role["anchor_path"])?;
    let intended_ref = text(&intended_role["anchor_path"])?;
    Ok(vec![
        common(
            service.clone(),
            name,
            json!({
                "encoding":"guarded_service_name_reference",
                "alternatives":[current_role,intended_role],
                "reference_path":name_ref,"stability":stage,
                "authority_paths":[current_ref,intended_ref,native_scope,native_ref,name_ref,reciprocal,state_mode],
            }),
        ),
        common(
            previous_name,
            name,
            json!({
                "encoding":"guarded_previous_service_name_reference","selection":previous_role,
                "reference_path":name_ref,"stability":stage,
                "authority_paths":[previous_ref,native_scope,native_ref,name_ref],
            }),
        ),
        common(
            service,
            &desired_path,
            json!({
                "encoding":"guarded_intended_service_name_literal","selection":intended_role,
                "stability":stage,"excludes_reference_path":name_ref,
                "authority_paths":[intended_ref,native_scope,native_ref,reciprocal,state_mode],
            }),
        ),
    ])
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
) -> Value {
    let declaration = &group.records[KEY];
    json!({
        "operation":KEY,"group_id":group.id,"meaning":group.meaning,"role":ROLE,
        "predicate":branch.predicate,"atomic":true,"scope":"partial_native_projection",
        "source_requirement":attribute["requirement"],"source_array":attribute["is_array"] == true,
        "reserved":declaration["reserved"]["required_class_witness"],
        "distinct_observations":declaration["required_distinct_observations"],
        "hash_preconditions":"original_source_and_context_bytes",
        "unconverted_members":"reported_by_source_pointer",
    })
}

pub(super) fn authority(
    branch: &RecordProjectionBranch,
    authorities: &BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    let (kind, definitions) = record_field_authority(&branch.target, authorities, ecs, inputs)?;
    let mut files = BTreeSet::from_iter(definitions);
    let paths = branch.predicate["authority_paths"]
        .as_array()
        .ok_or_else(|| invalid("Missing Windows service observation authorities"))?;
    let links = paths
        .iter()
        .map(|value| {
            let path = text(value)?;
            let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
            files.extend(definitions.iter().cloned());
            Ok(json!({
                "path":path,"type":kind,"nickel_definitions":definitions,
                "ecs_reference":ecs.field_provenance(path, inputs)?,
            }))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    context["windows_service_link_authorities"] = Value::Array(links);
    Ok((kind, files.into_iter().collect()))
}
