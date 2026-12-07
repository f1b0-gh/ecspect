//! Conditional joint scan evidence, after the native worker admits all operations.
//! This describes bounded conversion and independent identity checks, not full OCSF validity.
use crate::{Error, conversion::Rule};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Parent {
    pub field: String,
    pub anchor: String,
    pub object: String,
    pub reference: String,
    pub metadata: Value,
}

pub(super) fn parent(rules: &[Rule], source: &Value, class: &str) -> Result<Option<Parent>, Error> {
    const ANCHOR: &str = "event.ecspect.malware_scan";
    const OBJECT: &str = "objects/extensions/malware_scan_context";
    const REFERENCE: &str = "event.ecspect.security_control.malware_scan_ref";
    let attribute = &source["classes"][class]["attributes"]["malware_scan_info"];
    let object = &source["objects"]["malware_scan_info"];
    if rules.len() != 8
        || attribute["type"] != "object_t"
        || attribute["object_type"] != "malware_scan_info"
        || attribute["is_array"] == true
        || object["constraints"] != json!({"at_least_one":["name","uid"]})
    {
        return Ok(None);
    }
    let Some(attributes) = object["attributes"].as_object() else {
        return Ok(None);
    };
    let types = [
        ("name", "string_t"),
        ("uid", "string_t"),
        ("uid_numeric", "long_t"),
        ("type_id", "integer_t"),
        ("type", "string_t"),
        ("start_time", "timestamp_t"),
        ("start_time_dt", "datetime_t"),
        ("end_time", "timestamp_t"),
        ("end_time_dt", "datetime_t"),
        ("size", "long_t"),
        ("num_files", "integer_t"),
        ("num_infected", "integer_t"),
        ("num_volumes", "integer_t"),
        ("unique_malware_count", "integer_t"),
    ];
    if attributes.len() != types.len()
        || types.iter().any(|(field, kind)| {
            attributes
                .get(*field)
                .is_none_or(|a| a["type"] != *kind || a["is_array"] == true)
        })
        || attributes["type_id"]["requirement"] != "required"
    {
        return Ok(None);
    }
    let known = [
        (1, "manual"),
        (2, "scheduled"),
        (3, "content_update"),
        (4, "quarantined_items"),
        (5, "attached_media"),
        (6, "user_logon"),
        (7, "early_launch_antimalware"),
    ];
    let mut members = BTreeMap::new();
    let mut associations = BTreeSet::new();
    let mut common_route = None;
    let mut trigger = Value::Null;
    for rule in rules {
        let (member, target_leaf) = match rule {
            Rule::ObjectPairedEnumeration(r)
                if r.source_id_field == "type_id"
                    && r.source_label_field == "type"
                    && r.require_other_label
                    && r.target_label_path == format!("{ANCHOR}.trigger_type_label")
                    && r.target_unmapped_path == format!("{ANCHOR}.trigger_type_unmapped_code")
                    && r.known_values.len() == known.len()
                    && known.iter().all(|(id, value)| {
                        r.known_values
                            .iter()
                            .any(|v| v.source_id == *id && v.target_value == *value)
                    }) =>
            {
                ("type_id", "trigger_type")
            }
            Rule::ObjectPreservedTimestampPair(r)
                if r.source_value_field == "start_time"
                    && r.source_datetime_field == "start_time_dt"
                    && r.target_datetime_path == format!("{ANCHOR}.start_time_dt") =>
            {
                ("start_time", "start_time")
            }
            Rule::ObjectPreservedTimestampPair(r)
                if r.source_value_field == "end_time"
                    && r.source_datetime_field == "end_time_dt"
                    && r.target_datetime_path == format!("{ANCHOR}.end_time_dt") =>
            {
                ("end_time", "end_time")
            }
            Rule::ObjectNonnegativeInteger(r)
                if r.source_value_field == "size" && r.forbidden_target_fields.is_empty() =>
            {
                ("size", "bytes_scanned")
            }
            Rule::ObjectSignedIntegerOrDecimal(r) if r.max_decimal_bytes == 32766 => {
                let leaf = match r.source_value_field.as_str() {
                    "num_files" => "files_scanned",
                    "num_infected" => "infected_count",
                    "num_volumes" => "volumes_scanned",
                    "unique_malware_count" => "unique_malware_count",
                    _ => return Ok(None),
                };
                if r.target_decimal_path != format!("{ANCHOR}.{leaf}_decimal") {
                    return Ok(None);
                }
                (r.source_value_field.as_str(), leaf)
            }
            _ => return Ok(None),
        };
        let value = serde_json::to_value(rule)?;
        if value["source_field"] != "malware_scan_info"
            || value["source_object"] != "malware_scan_info"
            || value["source_descend"] != json!([])
            || value["target_object"] != OBJECT
            || value["target_path"] != format!("{ANCHOR}.{target_leaf}")
            || value.get("witnesses").is_some_and(|v| v != &json!([]))
            || value["target_wrapper_per_source"] == true
        {
            return Ok(None);
        }
        let route = &value["reference_route"];
        let Some(identity) = route["identity"].as_array() else {
            return Ok(None);
        };
        let identity_fields = identity
            .iter()
            .filter_map(|v| v["source_field"].as_str())
            .collect::<BTreeSet<_>>();
        if route["source_identity"] != "selected_object"
            || route["anchor"] != ANCHOR
            || route["links"] != json!([])
            || route["owner_field"] != target_leaf
            || !route["anchor_reference"].is_null()
            || route
                .get("forbidden_source_fields")
                .is_some_and(|v| v != &json!([]))
            || route
                .get("source_text_agreements")
                .is_some_and(|v| v != &json!([]))
            || identity.len() != 2
            || identity_fields != BTreeSet::from(["name", "uid"])
            || identity.iter().any(|item| {
                let (binding, reference, field) = match item["source_field"].as_str() {
                    Some("name") => ("security_scan_target_scan_name_ref", "name_ref", "name"),
                    Some("uid") => ("security_scan_target_scan_uid_ref", "uid_ref", "id"),
                    _ => return true,
                };
                item["links"]
                    != json!([{
                        "binding": binding, "reference": reference, "owner": "entity.target",
                        "field": field, "scope": null
                    }])
            })
            || route["uid_numeric_identity"]["encoding"] != "number"
            || route["uid_numeric_identity"]["links"]
                != json!([{
                    "binding": "security_scan_target_scan_uid_numeric_ref",
                    "reference": "uid_numeric_ref", "owner": "entity.target",
                    "field": "raw.uid_numeric", "scope": null
                }])
        {
            return Ok(None);
        }
        let Some(association) = value["association_id"].as_str() else {
            return Ok(None);
        };
        if !associations.insert(association.to_owned()) {
            return Ok(None);
        }
        let mut normalized = route.clone();
        let Some(fields) = normalized.as_object_mut() else {
            return Ok(None);
        };
        fields.remove("owner_field");
        if common_route
            .as_ref()
            .is_some_and(|prior| prior != &normalized)
        {
            return Ok(None);
        }
        common_route = Some(normalized);
        if member == "type_id" {
            if value["constructed_anchor_reference"]
                != json!({"binding":"security_control_malware_scan_ref","source":REFERENCE})
                || value["target_validation"] != "supplied_context"
            {
                return Ok(None);
            }
            trigger = json!({"known_values":value["known_values"],"unknown_codes":[0,99],
                "known_caption":if value["label_policy"]=="preserve_reported" {"reported_label_preserved_with_advisory"} else {"exact_pinned_caption"},
                "code_authority":"source_id","label_inferred":false,"other_label_required":true,
                "missing_id":"refused","optional_label_missing":"absent","null":"refused"});
        }
        if members.insert(member.to_owned(), value).is_some() {
            return Ok(None);
        }
    }
    if members.len() != 8 || trigger.is_null() {
        return Ok(None);
    }
    let Some(identity) = common_route else {
        return Ok(None);
    };
    Ok(Some(Parent {
        field: "malware_scan_info".into(),
        anchor: ANCHOR.into(),
        object: OBJECT.into(),
        reference: REFERENCE.into(),
        metadata: json!({
            "operation":"joint_malware_scan_parent_projection","source_object":"malware_scan_info",
            "source_attribute":attribute,"source_object_description":object["description"],
            "source_members":attributes,"source_constraints":object["constraints"],
            "projected_members":["type_id","type","start_time","start_time_dt","end_time","end_time_dt","size","num_files","num_infected","num_volumes","unique_malware_count"],
            "identity_members":["name","uid","uid_numeric"],"identity_values_written":false,
            "identity_verification":identity,"identity_match":"all_supplied_alternatives_against_independently_supplied_native_owner",
            "numeric_identity_requires":"independently_supplied_textual_uid_and_exact_numeric_owner",
            "identity_presence":"at_least_one_nonblank_name_or_uid",
            "member_projections":members,"trigger":trigger,
            "association":"explicit_original_source_and_context_hashes_and_occurrence_bijection_for_each_operation",
            "target_owner_creation":false,"unrelated_target_occurrences":"preserved",
            "constructed_reference":{"binding":"security_control_malware_scan_ref","source":REFERENCE,
                "target_anchor":ANCHOR,"identity_evidence":"original_context_before_projection",
                "when":"admitted_source_parent","existing_equal":"preserved","conflict":"atomic_refusal",
                "source_absent":"not_created","source_absent_with_managed_reference":"refused"},
            "source_parent_null_or_array":"refused","source_parent_missing":"absent_unless_required_or_managed_anchor_present",
            "optional_source_value_missing":{"managed_target_absent":"absent","managed_target_present":"refused_unsourced_target"},
            "times":{"source_pairs":[["start_time","start_time_dt"],["end_time","end_time_dt"]],
                "epoch_unit":"milliseconds","output":"supplied_representations_only","datetime_output":"original_text_with_offset",
                "missing_partner":"not_synthesized","agreement":"same_exact_instant_when_both_present",
                "existing_epoch":"equal_exact_integer_value","existing_datetime":"literal_text_equality",
                "utc_year_range":[1,9999],"submillisecond_precision":"refused_unless_zero",
                "unknown_offset":"refused","leap_second":"refused","invalid_calendar":"refused"},
            "size":{"unit":"bytes","minimum":0,"maximum":i64::MAX,"derived_from_counters":false},
            "counters":{"unit_conversion":"none","numeric_domain":"signed_64_bit","outside_domain":"exclusive_canonical_decimal_text",
                "max_decimal_bytes":32766,"fraction":"refused","nonnegativity_inferred":false},
            "atomic":true,"original_input":"preserved_byte_for_byte","unknown_source_members":"retained_only_in_original",
            "parent_conversion":"conditional_joint_projection","whole_source_validated":false,
            "complete_source_conversion":false,"semantic_equivalence":"not_certified"
        }),
    }))
}
#[cfg(test)]
#[path = "scan_parent_export_tests.rs"]
mod tests;
