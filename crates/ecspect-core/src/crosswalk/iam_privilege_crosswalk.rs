//! Resolve IAM privilege rows from the evaluated Nickel crosswalk.
use super::*;
use crate::conversion::FreshRecordGroup;
use std::collections::BTreeMap;

pub(super) const ROLE: &str = "record_reported_iam_privilege";

fn model(group: &FreshRecordGroup) -> &Value {
    &group.records["reported_iam_privilege_info"]["crosswalk"]
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| invalid("Missing IAM crosswalk declaration"))
}

pub(super) fn branches(group: &FreshRecordGroup) -> Result<Vec<RecordProjectionBranch>, Error> {
    let rule = &group.records["reported_iam_privilege_info"];
    let declaration = model(group);
    if rule["owner"] != declaration["owner"]
        || rule["analysis_identity"] != declaration["analysis_identity"]
    {
        return Err(invalid("IAM crosswalk scope differs from the writer"));
    }
    let rows = declaration["rows"]
        .as_array()
        .ok_or_else(|| invalid("IAM export rows missing"))?;
    rows.iter()
        .map(|row| {
            if !row["predicate"].is_object() {
                return Err(invalid("Missing IAM projection condition"));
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

pub(crate) fn descriptions(
    group: &FreshRecordGroup,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    branches(group)?
        .into_iter()
        .map(|row| {
            let selection = format!("class:iam_analysis_finding.{}", row.field);
            let resolved = resolve_source(reference, &selection).map_err(Error::Invalid)?;
            let canonical = text(&resolved["canonical"])?;
            let attribute = canonical
                .split('.')
                .fold(reference, |value, member| &value[member]);
            Ok((row.field, text(&attribute["description"])?.into()))
        })
        .collect()
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
) -> Value {
    json!({
        "operation":"reported_iam_privilege_info","group_id":group.id,"meaning":group.meaning,
        "role":ROLE,"predicate":branch.predicate,"scope":"partial_native_projection","atomic":true,
        "owner":group.records["reported_iam_privilege_info"]["owner"],
        "analysis_identity":group.records["reported_iam_privilege_info"]["analysis_identity"],
        "source_requirement":attribute["requirement"],"source_array":attribute["is_array"] == true,
        "reserved_source_class":{"path":"event.ecspect.source_schema.classification.schema_class","value":"iam_analysis_finding"},
        "hash_preconditions":"original_source_and_context_bytes",
        "iam_link_paths":model(group)["links"],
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
        .and_then(|metadata| metadata.remove("iam_link_paths"))
        .ok_or_else(|| invalid("Missing IAM crosswalk link authorities"))?;
    let links = declared
        .as_array()
        .ok_or_else(|| invalid("Missing IAM crosswalk link authorities"))?;
    let owned_object = branch.predicate["encoding"] == "owned_attack_capability"
        || (branch.predicate["encoding"] == "reported_accessor"
            && branch.predicate.get("member_encoding").is_none());
    let (kind, definitions) = if owned_object {
        let prefix = format!("{}.", branch.target);
        let definitions: BTreeSet<_> = authorities
            .range(prefix.clone()..)
            .take_while(|(path, _)| path.starts_with(&prefix))
            .flat_map(|(_, authority)| authority.definitions.iter().cloned())
            .collect();
        if definitions.is_empty() {
            return Err(invalid("IAM owned object has no typed member authorities"));
        }
        ("object".into(), definitions.into_iter().collect())
    } else {
        record_field_authority(&branch.target, authorities, ecs, inputs)?
    };
    let mut all: BTreeSet<_> = definitions.into_iter().collect();
    let mut linked = Vec::new();
    for link in links
        .iter()
        .filter(|_| branch.predicate["encoding"] != "reported_accessor")
    {
        let path = text(link)?;
        let (kind, sources) = record_field_authority(path, authorities, ecs, inputs)?;
        all.extend(sources.iter().cloned());
        linked.push(json!({"path":path,"type":kind,"nickel_definitions":sources,
                           "ecs_reference":ecs.field_provenance(path, inputs)?}));
    }
    if branch.predicate["encoding"] == "reported_accessor" {
        let path = "related.user";
        let (kind, sources) = record_field_authority(path, authorities, ecs, inputs)?;
        all.extend(sources.iter().cloned());
        context["iam_accessor_value_authority"] = json!({
            "path":path,"type":kind,"nickel_definitions":sources,
            "ecs_reference":ecs.field_provenance(path, inputs)?
        });
    } else {
        context["iam_privilege_link_authorities"] = Value::Array(linked);
    }
    Ok((kind, all.into_iter().collect()))
}
