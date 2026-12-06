//! Export the exact dictionary and fingerprint members for one Process Container.
use super::*;
use crate::conversion::{RawFingerprintRule, process_container_projection as container};

pub(super) fn append(
    declaration: &Value,
    rule: &container::Rule,
    source: &str,
    common: &Value,
    rows: &mut Vec<RecordProjectionBranch>,
) -> Result<(), Error> {
    let mut add = |source: String, target: String, details: Value| {
        let mut predicate = common.clone();
        if let (Some(entries), Some(extra)) = (predicate.as_object_mut(), details.as_object()) {
            entries.extend(extra.clone());
        }
        rows.push(RecordProjectionBranch {
            field: source,
            target,
            role: super::process_container_export::ROLE,
            predicate,
        });
    };
    if rule.root_tags {
        let owner = format!("{}.tags", container::OBSERVATION);
        add(
            format!("{source}.tags"),
            format!("{owner}.key_ref"),
            json!({"transformation":"preserve_ordered_tag_rows_including_empty_list",
                   "dictionary_root":"labels","target_occurrence":"exact_container_observation"}),
        );
        for (member, slot, binding, selection) in [
            ("name", "key_ref", "container_tag_key", "keys"),
            ("value", "value_ref", "container_tag_value_ref", "values"),
            (
                "values",
                "values_refs",
                "container_tag_values_refs",
                "values",
            ),
        ] {
            let target = format!("{owner}.{slot}");
            add(
                format!("{source}.tags[].{member}"),
                target.clone(),
                json!({
                    "transformation":"reference_exact_root_label_entry",
                    "member_reference":{"path":target,"binding":binding,"target":"labels",
                        "dictionary":selection},
                    "dictionary_ownership": if selection == "keys" {"record_root"} else {"same_entry_key_ref"}
                }),
            );
        }
    }
    if let Some(value) = declaration
        .get("container_fingerprint")
        .filter(|value| !value.is_null())
    {
        let rule: RawFingerprintRule = serde_json::from_value(value.clone())?;
        let owner = format!("{}.fingerprint", container::OBSERVATION);
        add(
            format!("{source}.hash"),
            format!("{owner}.value_ref"),
            json!({"transformation":"construct_independent_fingerprint_observation",
                   "target_occurrence":"exact_container_observation"}),
        );
        add(
            format!("{source}.hash.value"),
            "related.hash".into(),
            json!({
                "transformation":"append_exact_reported_hash_without_merging_equal_values",
                "member_reference":{"path":format!("{owner}.value_ref"),
                    "binding":"container_fingerprint","target":"related.hash"}
            }),
        );
        for ((key, reserved, label_target), (id, label, dictionary)) in [
            ("algorithm", "unmapped_algorithm_code", "algorithm_label"),
            ("encoding", "unmapped_encoding_code", "encoding_label"),
            (
                "serialization",
                "unmapped_serialization_code",
                "serialization_label",
            ),
        ]
        .into_iter()
        .zip(rule.components())
        {
            add(
                format!("{source}.hash.{id}"),
                format!("{owner}.{key}"),
                json!({
                    "transformation":"map_pinned_fingerprint_enum",
                    "known_values":dictionary.known_values,
                }),
            );
            add(
                format!("{source}.hash.{id}"),
                format!("{owner}.{reserved}"),
                json!({"transformation":"retain_reserved_source_code","values":[0,99]}),
            );
            add(
                format!("{source}.hash.{label}"),
                format!("{owner}.{label_target}"),
                json!({"transformation":"retain_exact_reported_label"}),
            );
        }
    }
    Ok(())
}
