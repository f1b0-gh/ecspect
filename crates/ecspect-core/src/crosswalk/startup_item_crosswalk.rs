//! Export the staged Startup Query subject and typed sibling metadata.
use super::*;
use crate::conversion::{FreshRecordGroup, startup_item_projection};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const ROLE: &str = "record_reported_startup_item";
const CLASS: &str = "startup_item_query";

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("Missing startup crosswalk text"))
}

pub(super) fn branches(declaration: &Value) -> Result<Vec<RecordProjectionBranch>, Error> {
    declaration["crosswalk"]
        .as_array()
        .ok_or_else(|| invalid("Missing startup crosswalk rows"))?
        .iter()
        .map(|row| {
            if !row["predicate"].is_object() {
                return Err(invalid("Missing startup placement predicate"));
            }
            Ok(RecordProjectionBranch {
                field: text(&row["field"])?.into(),
                target: text(&row["target"])?.into(),
                role: ROLE,
                predicate: row["predicate"].clone(),
            })
        })
        .collect()
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
) -> Value {
    json!({
        "operation":startup_item_projection::KEY,"group_id":group.id,"meaning":group.meaning,
        "role":ROLE,"predicate":branch.predicate,"atomic":true,
        "source_requirement":attribute["requirement"],"source_array":attribute["is_array"] == true,
        "scope":"startup_query_primary_subject",
        "reserved_source_class":{"path":"event.ecspect.source_schema.classification.schema_class","value":CLASS},
        "hash_preconditions":"original_source_and_context_bytes",
    })
}

pub(super) fn authority(
    branch: &RecordProjectionBranch,
    authorities: &BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    let paths = match branch.predicate["encoding"].as_str() {
        Some("reported_startup_subject") => vec![
            "entity.name",
            "ecspect.target.startup.source_layout",
            "ecspect.target.startup.source_start_type",
            "ecspect.target.startup.source_start_type_unmapped_code",
        ],
        Some("ordered_enum_occurrences") => vec![
            "ecspect.target.startup.run_mode_observations.kind",
            "ecspect.target.startup.run_mode_observations.unmapped_code",
        ],
        _ => return record_field_authority(&branch.target, authorities, ecs, inputs),
    };
    let mut definition_files = BTreeSet::new();
    let mut members = Vec::new();
    for path in paths {
        let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
        definition_files.extend(definitions.iter().cloned());
        members.push(
            json!({"path":path,"type":kind,"nickel_definitions":definitions,
            "ecs_reference":ecs.field_provenance(path, inputs)?}),
        );
    }
    context["member_authorities"] = Value::Array(members);
    Ok(("object".into(), definition_files.into_iter().collect()))
}
