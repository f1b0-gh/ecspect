//! Conditional parent evidence for a jointly compiled query projection.
//! This does not widen runtime admission or certify complete OCSF conformance.
use crate::{
    Error,
    conversion::{ObjectTextSourceEncoding, Rule},
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Parent {
    pub field: String,
    pub anchor: String,
    pub object: String,
    pub metadata: Value,
}

/// Called only after the worker's fully compiled declaration has been verified.
/// Decline the aggregate if the joint contract is narrower or different; keep
/// ordinary per-field rows. The source attribute set must be accounted for in
/// full, distinguishing values projected from identities only verified.
pub(super) fn parent(rules: &[Rule], source: &Value, class: &str) -> Result<Option<Parent>, Error> {
    if rules.len() != 4 {
        return Ok(None);
    }
    let attribute = &source["classes"][class]["attributes"]["query_info"];
    let object = &source["objects"]["query_info"];
    if attribute["object_type"] != "query_info"
        || attribute["type"] != "object_t"
        || attribute["is_array"] == true
        || object["constraints"] != json!({"at_least_one":["name","uid"]})
    {
        return Ok(None);
    }
    let Some(attributes) = object["attributes"].as_object() else {
        return Ok(None);
    };
    let types = [
        ("bytes", "long_t"),
        ("data", "json_t"),
        ("name", "string_t"),
        ("query_string", "string_t"),
        ("query_time", "timestamp_t"),
        ("query_time_dt", "datetime_t"),
        ("uid", "string_t"),
        ("uid_numeric", "long_t"),
    ];
    if attributes.len() != types.len()
        || types.iter().any(|(field, kind)| {
            attributes
                .get(*field)
                .is_none_or(|a| a["type"] != *kind || a["is_array"] == true)
        })
        || attributes["query_string"]["requirement"] != "required"
    {
        return Ok(None);
    }
    let mut members = BTreeMap::new();
    let mut association_ids = BTreeSet::new();
    let mut common_route = None;
    let mut common_object = None;
    let mut max_json_bytes = 0;
    for rule in rules {
        let member = match rule {
            Rule::ObjectText(r)
                if r.source_value_field == "query_string"
                    && matches!(r.source_encoding, ObjectTextSourceEncoding::Text) =>
            {
                "query_string"
            }
            Rule::ObjectText(r) if r.source_value_field == "data" => {
                let ObjectTextSourceEncoding::JsonValue {
                    max_bytes,
                    object_only: false,
                } = r.source_encoding
                else {
                    return Ok(None);
                };
                max_json_bytes = max_bytes;
                "data"
            }
            Rule::ObjectPairedTimestampMillis(r)
                if r.source_value_field == "query_time"
                    && r.source_datetime_field == "query_time_dt" =>
            {
                "query_time"
            }
            Rule::ObjectNonnegativeInteger(r)
                if r.source_value_field == "bytes" && r.forbidden_target_fields.is_empty() =>
            {
                "bytes"
            }
            _ => return Ok(None),
        };
        let value = serde_json::to_value(rule)?;
        if value["source_field"] != "query_info"
            || value["source_object"] != "query_info"
            || value["source_descend"] != json!([])
            || value["witnesses"] != json!([])
            || value["target_wrapper_per_source"] == true
            || !value["target_scope"].is_null()
            || !value["target_parent_reference"].is_null()
            || !value["source_array_member"].is_null()
            || (matches!(rule, Rule::ObjectText(_))
                && (value["target_encoding"] != "scalar"
                    || value["target_validation"] != "supplied_context"))
        {
            return Ok(None);
        }
        let route = &value["reference_route"];
        let (Some(anchor), Some(owner_field), Some(target), Some(target_object), Some(association)) = (
            route["anchor"].as_str(),
            route["owner_field"].as_str(),
            value["target_path"].as_str(),
            value["target_object"].as_str(),
            value["association_id"].as_str(),
        ) else {
            return Ok(None);
        };
        let Some(identities) = route["identity"].as_array() else {
            return Ok(None);
        };
        let identity_fields = identities
            .iter()
            .filter_map(|v| v["source_field"].as_str())
            .collect::<BTreeSet<_>>();
        if route["source_identity"] != "selected_object"
            || route["links"] != json!([])
            || !route["anchor_reference"].is_null()
            || route
                .get("forbidden_source_fields")
                .is_some_and(|v| v != &json!([]))
            || route
                .get("source_text_agreements")
                .is_some_and(|v| v != &json!([]))
            || route["uid_numeric_identity"].is_null()
            || identities.len() != 2
            || identity_fields != BTreeSet::from(["name", "uid"])
            || target != format!("{anchor}.{owner_field}")
            || !association_ids.insert(association.to_owned())
        {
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
            || common_object
                .as_deref()
                .is_some_and(|prior| prior != target_object)
        {
            return Ok(None);
        }
        common_route = Some(normalized);
        common_object = Some(target_object.to_owned());
        if members
            .insert(
                member,
                json!({"target":target,"association_id":association,
            "operation":value["operation"],"reference_route":route}),
            )
            .is_some()
        {
            return Ok(None);
        }
    }
    if members.len() != 4 || !(1..=1_048_576).contains(&max_json_bytes) {
        return Ok(None);
    }
    let (Some(identity), Some(target_object)) = (common_route, common_object) else {
        return Ok(None);
    };
    let Some(anchor) = identity["anchor"].as_str() else {
        return Ok(None);
    };
    Ok(Some(Parent {
        field: "query_info".into(),
        anchor: anchor.into(),
        object: target_object,
        metadata: json!({
            "operation":"joint_query_parent_projection", "source_object":"query_info",
            "source_attribute":attribute, "source_object_description":object["description"],
            "source_members":attributes, "source_constraints":object["constraints"],
            "projected_members":["bytes","data","query_string","query_time","query_time_dt"],
            "identity_members":["name","uid","uid_numeric"], "member_projections":members,
            "identity_verification":identity, "identity_values_written":false,
            "identity_match":"all_supplied_alternatives_against_independently_supplied_native_owner",
            "numeric_identity_requires":"independently_supplied_uid_and_declared_numeric_encoding",
            "association":"explicit_original_source_and_context_hashes_and_occurrence_bijection_for_each_operation",
            "target_owner_creation":false, "unrelated_target_occurrences":"preserved",
            "source_parent_missing":"absent_unless_required_by_source_or_managed_anchor_present",
            "source_parent_missing_with_managed_anchor":"refused_unpaired_association",
            "optional_source_value_missing":{"managed_target_absent":"absent",
                "managed_target_present":"refused_unsourced_target",
                "time_value_absent_when":"both_query_time_and_query_time_dt_absent"},
            "source_parent_null_or_array":"refused", "query_string_required_when_parent_present":true,
            "identity_presence":"at_least_one_nonblank_name_or_uid",
            "data_encoding":{"kind":"exact_json_value_to_text","max_bytes":max_json_bytes,
                "canonicalization_scope":"new_target_value_only",
                "existing_target":"parse_json_compare_exact_values_preserve_existing_text",
                "object_key_order":"sorted","whitespace":"compact","number_tokens":"exact",
                "array_order":"preserved","null":"preserved","dotted_keys":"literal",
                "duplicate_keys":"refused","over_limit":"refused"},
            "bytes_encoding":{"minimum":0,"maximum":i64::MAX,"unit":"bytes","derived_from_data":false,
                "negative_fraction_or_overflow":"refused"},
            "time_encoding":{"source_fields":["query_time","query_time_dt"],"epoch_unit":"milliseconds",
                "when_both_present":"same_exact_instant","new_target_output":"canonical_utc_milliseconds",
                "existing_target":"compare_exact_instant_preserve_existing_number_or_text",
                "original_offset":"retained_in_original_input","conflict_or_invalid":"refused"},
            "atomic":true, "original_input":"preserved_byte_for_byte",
            "unknown_source_members":"not_projected_retained_only_in_original",
            "complete_source_event_conversion":false, "full_ocsf_conformance":"not_certified",
            "target_validation":"independently_supplied_context_and_full_candidate_validation"
        }),
    }))
}

#[cfg(test)]
#[path = "query_parent_export_tests.rs"]
mod tests;
