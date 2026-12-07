//! Explain the exact owner and both links for a partial Process container conversion.
use super::*;
use crate::conversion::process_container_projection as container;

pub(super) const ROLE: &str = "record_fresh_process_container";

pub(super) fn append(
    records: &Value,
    source: &str,
    owner: &str,
    rows: &mut Vec<RecordProjectionBranch>,
) -> Result<(), Error> {
    let Some(rule) = records
        .get("container_projection")
        .filter(|value| !value.is_null())
    else {
        return Ok(());
    };
    let rule: container::Rule = serde_json::from_value(rule.clone())?;
    let source = format!("{source}.{}", container::SOURCE);
    let forward = format!("{owner}.{}", container::OWNER_REF);
    let common = json!({
        "native_owner":owner,
        "owner_reference":{"binding":rule.binding,"path":forward,"target":container::OBSERVATION},
        "observation_reference":{"binding":container::NATIVE_LINK,
            "path":format!("{}.native_ref",container::OBSERVATION),"target":container::POOL},
        "identity_any_of":["uid","name"],
        "occurrence":"one_independent_native_container_and_observation_per_present_source",
        "coverage":"declared_members_only",
        "unconverted_members":"reported_by_source_pointer",
    });
    let mut root = common.clone();
    root["transformation"] = json!("construct_native_container_and_attach_observation");
    rows.push(RecordProjectionBranch {
        field: source.clone(),
        target: forward,
        role: ROLE,
        predicate: root,
    });
    if rule.privileged {
        let mut predicate = common.clone();
        predicate["transformation"] = json!("exact_boolean_on_same_native_container");
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{}", container::PRIVILEGED),
            target: format!("{}.{}", container::POOL, container::SECURITY_CONTEXT),
            role: ROLE,
            predicate,
        });
    }
    for (member, target, reference, binding) in container::references() {
        let target = format!("{}.{target}", container::POOL);
        let mut predicate = common.clone();
        let transformation = if member == "tag" {
            "singleton_keyword_array"
        } else {
            "exact_keyword_copy"
        };
        predicate["transformation"] = json!(transformation);
        predicate["member_reference"] = json!({
            "binding":binding,"path":format!("{}.{reference}",container::OBSERVATION),
            "target":target,"within_native_reference":true,
        });
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{member}"),
            target,
            role: ROLE,
            predicate,
        });
    }
    for (member, target, transformation) in container::OBSERVATION_MEMBERS {
        let mut predicate = common.clone();
        predicate["transformation"] = json!(transformation);
        rows.push(RecordProjectionBranch {
            field: format!("{source}.{member}"),
            target: format!("{}.{target}", container::OBSERVATION),
            role: ROLE,
            predicate,
        });
    }
    super::process_container_image_export::append(&rule, &source, &common, rows);
    if rule.orchestrator_projection {
        use container::process_container_orchestrator_projection::process_container_orchestrator_facts::{
            MEMBERS, POD_CASE, POOL,
        };
        for (member, target, reference, binding) in MEMBERS {
            let target = format!("{POOL}.{target}");
            let mut predicate = common.clone();
            predicate["transformation"] =
                json!("exact_reported_text_in_separate_orchestrator_occurrence");
            predicate["member_reference"] = json!({
                "binding":binding, "path":format!("{}.{reference}",container::OBSERVATION),
                "target":target, "occurrence":"same_reported_container"
            });
            if member == "pod_uuid" {
                predicate["target_selection"] = json!({
                    "field":format!("{}.pod_binding",container::OBSERVATION),
                    "equals":POD_CASE, "target_lexical":"uuid"
                });
            }
            rows.push(RecordProjectionBranch {
                field: format!("{source}.{member}"),
                target,
                role: ROLE,
                predicate,
            });
        }
    }
    super::process_container_root_evidence_export::append(records, &rule, &source, &common, rows)?;
    Ok(())
}
