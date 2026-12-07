//! The catalogue export must describe JSON values, not integer-to-text conversion.
use super::*;

fn exported(encoding: Value, referenced: bool) -> Result<Value, Error> {
    let source_type = match encoding["kind"].as_str() {
        Some("text") => "string_t",
        Some("integer_decimal") => "long_t",
        _ => "json_t",
    };
    let mut value = json!({
        "operation":"object_text", "association_id":"data_json",
        "source_field":"query_info", "source_descend":[], "source_object":"query_info",
        "source_value_field":"data", "source_encoding":encoding,
        "target_path":"ecspect.target.query_info_observation.data_json",
        "target_object":"objects/extensions/query_info_observation", "target_kind":"keyword",
        "target_encoding":"scalar", "target_validation":"supplied_context", "witnesses":[],
        "meaning":"Preserve exact opaque query results."
    });
    if referenced {
        value["reference_route"] = json!({
            "source_identity":"selected_object", "anchor":"ecspect.target.query_info_observation",
            "links":[], "owner_field":"data_json", "identity":[{
                "source_field":"name", "links":[{"binding":"query_info_target_query_name_ref",
                    "reference":"name_ref", "owner":"entity.target", "field":"name"}]
            }]
        });
    }
    let Rule::ObjectText(rule) = serde_json::from_value(value)? else {
        return Err(invalid("text projection rule required"));
    };
    let (_, condition) = object_text_projection(
        &rule,
        &json!({"type":source_type, "requirement":"optional"}),
        &rule.source_path(),
    );
    Ok(condition)
}

#[test]
fn json_export_reports_exact_json_domain_and_limits() -> Result<(), Error> {
    let value = exported(json!({"kind":"json_value", "max_bytes":4096}), false)?;
    assert_eq!(value["type"], "json_value");
    assert_eq!(value["null"], "preserved_as_json_null");
    assert_eq!(value["target_equivalence"], "exact_json_value");
    assert_eq!(
        value["source_encoding"],
        json!({"kind":"json_value", "max_bytes":4096})
    );
    assert_eq!(value["encoding"], "compact_json_with_exact_numbers");
    assert_eq!(value["object_keys"], "opaque");
    assert_eq!(value["duplicate_keys"], "refused");
    assert_eq!(value["output_limit"], "refused_without_truncation");
    assert_eq!(
        value["source_validation"],
        "selected_path_presence_and_json_value_shape_only"
    );
    Ok(())
}

#[test]
fn referenced_json_export_preserves_identity_and_value_equality() -> Result<(), Error> {
    let value = exported(json!({"kind":"json_value", "max_bytes":1_048_576}), true)?;
    assert_eq!(value["type"], "json_value");
    assert_eq!(value["null"], "preserved_as_json_null");
    assert_eq!(value["shared_target"], "same_json_value_or_refused");
    assert_eq!(
        value["association"],
        "explicit_source_anchor_with_native_references"
    );
    assert_eq!(value["identity_match"], "all_supplied_source_alternatives");
    assert_eq!(value["reference_route"]["owner_field"], "data_json");
    assert_eq!(value["parent_conversion"], "partial");
    Ok(())
}

#[test]
fn text_and_decimal_exports_keep_their_distinct_domains() -> Result<(), Error> {
    let text = exported(json!({"kind":"text"}), false)?;
    assert_eq!(text["type"], "string");
    assert_eq!(text["null"], "refused");
    assert_eq!(text["target_equivalence"], "exact_encoded_text");
    assert!(text.get("encoding").is_none());
    let integer = exported(json!({"kind":"integer_decimal", "max_bytes":20}), false)?;
    assert_eq!(integer["type"], "integer");
    assert_eq!(integer["null"], "refused");
    assert_eq!(
        integer["target_equivalence"],
        "canonical_signed_decimal_text"
    );
    assert!(integer.get("encoding").is_none());
    Ok(())
}
