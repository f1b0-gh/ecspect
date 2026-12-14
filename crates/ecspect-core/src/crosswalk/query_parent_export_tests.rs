use super::*;
use serde_json::json;

fn source() -> Value {
    json!({"classes":{"sample":{"attributes":{"query_info":{"type":"object_t","object_type":"query_info","requirement":"optional"}}}},
    "objects":{"query_info":{"constraints":{"at_least_one":["name","uid"]},"attributes":{
        "query_string":{"type":"string_t","requirement":"required"},
        "data":{"type":"json_t","requirement":"optional"},
        "bytes":{"type":"long_t","requirement":"optional"},
        "query_time":{"type":"timestamp_t","requirement":"optional"},
        "query_time_dt":{"type":"datetime_t","requirement":"optional"},
        "name":{"type":"string_t","requirement":"recommended"},
        "uid":{"type":"string_t","requirement":"recommended"},
        "uid_numeric":{"type":"long_t","requirement":"optional"}
    }}}})
}

fn declarations(anchor: &str, owner: &str, object: &str) -> Vec<Value> {
    let mut values = Vec::new();
    for (operation, member, target) in [
        ("object_text", "query_string", "statement"),
        ("object_text", "data", "data_json"),
        (
            "object_paired_timestamp_millis",
            "query_time",
            "executed_at",
        ),
        ("object_nonnegative_integer", "bytes", "result_bytes"),
    ] {
        let link = |field: &str, native: &str| json!({"binding":format!("query_{field}"),"reference":format!("{field}_ref"),"owner":owner,"field":native});
        let mut rule = json!({"operation":operation,"association_id":target,
            "source_field":"query_info","source_descend":[],"source_object":"query_info",
            "source_value_field":member,"target_path":format!("{anchor}.{target}"),
            "target_object":object,"witnesses":[],"meaning":"Preserve reported query facts in the independently identified owner.",
            "reference_route":{"source_identity":"selected_object","anchor":anchor,"links":[],"owner_field":target,
                "identity":[{"source_field":"name","links":[link("name","name")]},{"source_field":"uid","links":[link("uid","id")]}],
                "uid_numeric_identity":{"encoding":"number","links":[link("uid_numeric","raw.uid_numeric")]}}});
        if operation == "object_text" {
            rule["target_encoding"] = json!("scalar");
            rule["target_validation"] = json!("supplied_context");
        }
        if member == "query_string" {
            rule["target_kind"] = json!("wildcard");
        }
        if member == "data" {
            rule["source_encoding"] = json!({"kind":"json_value","max_bytes":1048576});
        }
        if member == "query_time" {
            rule["source_datetime_field"] = json!("query_time_dt");
        }
        if member == "bytes" {
            rule["forbidden_target_fields"] = json!([]);
        }
        values.push(rule);
    }
    values
}

fn decide(values: Vec<Value>, source: &Value) -> Result<Option<Parent>, Error> {
    let rules = values
        .into_iter()
        .map(serde_json::from_value)
        .collect::<Result<Vec<Rule>, _>>()?;
    parent(&rules, source, "sample")
}

#[test]
fn coherent_query_parent_distinguishes_projected_values_from_verified_identities()
-> Result<(), Error> {
    for (anchor, owner, object) in [
        (
            "ecspect.target.query",
            "entity",
            "objects/extensions/query_metadata",
        ),
        (
            "ecspect.target.query_info_observation",
            "entity.target",
            "objects/extensions/query_info_observation",
        ),
    ] {
        let found = decide(declarations(anchor, owner, object), &source())?
            .ok_or_else(|| crate::Error::Invalid("complete query parent missing".into()))?;
        assert_eq!(found.field, "query_info");
        assert_eq!(found.anchor, anchor);
        assert_eq!(found.object, object);
        assert_eq!(
            found.metadata["identity_members"],
            json!(["name", "uid", "uid_numeric"])
        );
        assert_eq!(
            found.metadata["projected_members"],
            json!([
                "bytes",
                "data",
                "query_string",
                "query_time",
                "query_time_dt"
            ])
        );
        assert_eq!(found.metadata["target_owner_creation"], false);
        assert_eq!(found.metadata["complete_source_event_conversion"], false);
        assert_eq!(
            found.metadata["data_encoding"]["object_key_order"],
            "sorted"
        );
    }
    Ok(())
}

#[test]
fn incomplete_or_mixed_query_contracts_do_not_gain_a_parent() -> Result<(), Error> {
    let base = declarations(
        "ecspect.target.query",
        "entity",
        "objects/extensions/query_metadata",
    );
    for index in 0..base.len() {
        let mut missing = base.clone();
        missing.remove(index);
        assert!(
            decide(missing, &source())?.is_none(),
            "missing operation {index}"
        );
    }
    for (pointer, changed) in [
        ("/reference_route/anchor", json!("other.anchor")),
        ("/reference_route/identity/0/links/0/owner", json!("rule")),
        ("/source_object", json!("other_object")),
        ("/source_field", json!("other_field")),
        ("/source_descend", json!(["nested"])),
        ("/target_object", json!("objects/other")),
        ("/reference_route/owner_field", json!("other")),
        ("/association_id", json!("data_json")),
    ] {
        let mut mixed = base.clone();
        *mixed[0]
            .pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid(pointer.into()))? = changed;
        assert!(decide(mixed, &source())?.is_none(), "mixed {pointer}");
    }
    let mut narrow = base.clone();
    for rule in &mut narrow {
        rule["reference_route"]["forbidden_source_fields"] = json!(["uid", "uid_numeric"]);
        rule["reference_route"]["uid_numeric_identity"] = Value::Null;
        rule["reference_route"]["identity"] =
            json!([rule["reference_route"]["identity"][0].clone()]);
    }
    assert!(
        decide(narrow, &source())?.is_none(),
        "query_action must remain partial"
    );
    for (pointer, changed) in [
        (
            "/classes/sample/attributes/query_info/is_array",
            json!(true),
        ),
        (
            "/objects/query_info/attributes/new_fact",
            json!({"type":"string_t"}),
        ),
        (
            "/objects/query_info/attributes/query_string/requirement",
            json!("optional"),
        ),
    ] {
        let mut reference = source();
        let (parent, key) = pointer
            .rsplit_once('/')
            .ok_or_else(|| Error::Invalid(pointer.into()))?;
        reference
            .pointer_mut(parent)
            .ok_or_else(|| Error::Invalid(parent.into()))?[key] = changed;
        assert!(
            decide(base.clone(), &reference)?.is_none(),
            "source change {pointer}"
        );
    }
    Ok(())
}

#[test]
fn query_parent_encoding_describes_new_and_equivalent_existing_values() -> Result<(), Error> {
    let found = decide(
        declarations(
            "ecspect.target.query",
            "entity",
            "objects/extensions/query_metadata",
        ),
        &source(),
    )?
    .ok_or_else(|| Error::Invalid("query parent missing".into()))?;
    let data = &found.metadata["data_encoding"];
    assert_eq!(data["canonicalization_scope"], "new_target_value_only");
    assert_eq!(
        data["existing_target"],
        "parse_json_compare_exact_values_preserve_existing_text"
    );
    let time = &found.metadata["time_encoding"];
    assert_eq!(time["new_target_output"], "canonical_utc_milliseconds");
    assert_eq!(
        time["existing_target"],
        "compare_exact_instant_preserve_existing_number_or_text"
    );
    assert!(
        time.get("output").is_none(),
        "unconditional canonical-output claim"
    );
    Ok(())
}

#[test]
fn query_parent_absence_distinguishes_unpaired_and_unsourced_targets() -> Result<(), Error> {
    let found = decide(
        declarations(
            "ecspect.target.query",
            "entity",
            "objects/extensions/query_metadata",
        ),
        &source(),
    )?
    .ok_or_else(|| Error::Invalid("query parent missing".into()))?;
    assert_eq!(
        found.metadata["source_parent_missing"],
        "absent_unless_required_by_source_or_managed_anchor_present"
    );
    assert_eq!(
        found.metadata["source_parent_missing_with_managed_anchor"],
        "refused_unpaired_association"
    );
    assert_eq!(
        found.metadata["optional_source_value_missing"],
        json!({
            "managed_target_absent":"absent", "managed_target_present":"refused_unsourced_target",
            "time_value_absent_when":"both_query_time_and_query_time_dt_absent"
        })
    );
    Ok(())
}
