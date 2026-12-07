//! Emit the scoped native CSV rows from the evaluated Nickel crosswalk.
use super::*;
use crate::conversion::FreshRecordGroup;
use std::collections::BTreeMap;

pub(super) const ROLE: &str = "record_reported_cis_benchmark";

fn declaration(group: &FreshRecordGroup) -> &Value {
    &group.records["reported_cis_benchmark_result"]["crosswalk"]
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("Missing benchmark crosswalk path"))
}

pub(super) fn branches(group: &FreshRecordGroup) -> Result<Vec<RecordProjectionBranch>, Error> {
    let source = &group.records["reported_cis_benchmark_result"];
    let declaration = declaration(group);
    if source["owner"] != declaration["owner"] {
        return Err(invalid("Benchmark CSV owner differs from the writer"));
    }
    let rows = declaration["rows"]
        .as_array()
        .ok_or_else(|| invalid("Missing benchmark rows"))?;
    rows.iter()
        .map(|row| {
            if !row["predicate"].is_object() {
                return Err(invalid("Missing benchmark projection condition"));
            }
            Ok(RecordProjectionBranch {
                field: text(&row["field"])?.into(),
                target: text(&row["target"])?.into(),
                predicate: row["predicate"].clone(),
                role: ROLE,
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
        "operation":"reported_cis_benchmark_result", "group_id":group.id, "meaning":group.meaning,
        "role":ROLE, "predicate":branch.predicate, "scope":"partial_native_projection",
        "source_requirement":attribute["requirement"], "source_array":attribute["is_array"] == true,
        "source_form_deprecated":attribute["@deprecated"], "atomic":true,
        "hash_preconditions":"original_source_and_context_bytes",
        "unconverted_members":"reported_by_source_pointer",
        "benchmark_link_paths":declaration(group)["links"],
    })
}

pub(super) fn authority(
    branch: &RecordProjectionBranch,
    authorities: &BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    let declared = context
        .as_object_mut()
        .and_then(|metadata| metadata.remove("benchmark_link_paths"))
        .ok_or_else(|| invalid("Missing benchmark binding authorities"))?;
    let links = declared
        .as_array()
        .ok_or_else(|| invalid("Missing benchmark binding authorities"))?;
    let mut files = BTreeSet::new();
    let mut describe = |path| -> Result<Value, Error> {
        let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
        files.extend(definitions.iter().cloned());
        Ok(
            json!({"path":path,"type":kind,"nickel_definitions":definitions,
                  "ecs_reference":ecs.field_provenance(path, inputs)?}),
        )
    };
    context["benchmark_link_authorities"] = Value::Array(
        links
            .iter()
            .map(|link| describe(text(link)?))
            .collect::<Result<_, _>>()?,
    );
    if let Some(leaves) = branch.predicate["authority_leaves"].as_array() {
        context["member_authorities"] = Value::Array(
            leaves
                .iter()
                .map(|leaf| describe(text(leaf)?))
                .collect::<Result<_, _>>()?,
        );
        return Ok(("object".into(), files.into_iter().collect()));
    }
    if branch.predicate["role"] == "generating_rule" {
        context["rule_role_authority"] = describe("rule.ecspect.analytic.context")?;
    }
    if branch.predicate["encoding"] == "exact_signed_long_witness" {
        context["rule_identity_layout_authority"] =
            describe("rule.ecspect.definition.identity_layout")?;
    }
    let (kind, definitions) = record_field_authority(&branch.target, authorities, ecs, inputs)?;
    files.extend(definitions);
    Ok((kind, files.into_iter().collect()))
}
