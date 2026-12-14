//! Full-field independent traffic oracle; class ownership remains a separate gate.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::Value;
use std::path::Path;
const SOURCE: &str = include_str!("fixture/source.json");
const CONTEXT: &str = include_str!("fixture/context.json");
const EXPECTED: &str = include_str!("fixture/expected.json");
const REFERENCE: &str = include_str!("fixture/reference.json");
const DECLARATION: &str = include_str!("fixture/declaration.json");
fn setup() -> Result<(Catalogue, ValidationPlan), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/network_traffic/network-traffic-complete")
        .join("fixture");
    let c = Catalogue::load(&root)?;
    let p = ValidationPlan::compile(
        &c,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    Ok((c, p))
}
#[test]
fn independent_full_traffic_oracle_is_native_valid_and_covers_all_source_members()
-> Result<(), Error> {
    let (_, native) = setup()?;
    let expected = RawDocument::parse(EXPECTED.as_bytes())?;
    assert!(
        native.validate(&expected).structure_valid(),
        "{:?}",
        native.validate(&expected)
    );
    let source: Value = serde_json::from_str(SOURCE)?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    for (object, value) in [
        ("network_traffic", &source),
        ("timespan", &source["timespan"]),
    ] {
        let attrs = reference["objects"][object]["attributes"]
            .as_object()
            .ok_or_else(|| Error::Invalid("attributes".into()))?;
        let keys = value
            .as_object()
            .ok_or_else(|| Error::Invalid("object".into()))?;
        assert_eq!(
            keys.keys().collect::<Vec<_>>(),
            attrs.keys().collect::<Vec<_>>()
        );
    }
    Ok(())
}
#[test]
fn complete_traffic_uses_scalar_ecs_counters_and_preserves_all_reported_fields() -> Result<(), Error>
{
    let (c, native) = setup()?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let source = RawDocument::parse(SOURCE.as_bytes())?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let result = plan
        .project(source.root(), &context)
        .map_err(|e| Error::Invalid(format!("complete traffic: {e:?}")))?;
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let actual = RawDocument::parse(result.candidate.as_bytes())?;
    assert_eq!(serde_json::from_str::<Value>(&result.candidate)?, expected);
    let replay = plan
        .project(source.root(), &actual)
        .map_err(|e| Error::Invalid(format!("complete traffic replay: {e:?}")))?;
    assert_eq!(replay.candidate, result.candidate);
    assert_eq!(
        context.write_compact()?,
        RawDocument::parse(CONTEXT.as_bytes())?.write_compact()?
    );
    Ok(())
}

#[test]
fn scalar_counters_preserve_existing_tokens_and_refuse_conflicting_values_atomically()
-> Result<(), Error> {
    let (c, native) = setup()?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let source = RawDocument::parse(SOURCE.as_bytes())?;
    let bytes = r#"{"source":{"ip":"192.0.2.10","bytes":9007199254740993e0},"destination":{"ip":"198.51.100.20"},"network":{"bytes":9007199254740994e0}}"#;
    let context = RawDocument::parse(bytes.as_bytes())?;
    let result = plan
        .project(source.root(), &context)
        .map_err(|e| Error::Invalid(format!("existing counters: {e:?}")))?;
    assert!(result.candidate.contains("9007199254740993e0"));
    assert!(result.candidate.contains("9007199254740994e0"));
    for value in [
        "1",
        "null",
        "[]",
        "true",
        "\"9007199254740994\"",
        "9007199254740993",
    ] {
        let raw = format!(
            "{{\"network\":{{\"bytes\":{value}}},\"source\":{{\"ip\":\"192.0.2.10\"}},\"destination\":{{\"ip\":\"198.51.100.20\"}}}}"
        );
        let bad = RawDocument::parse(raw.as_bytes())?;
        let original = bad.write_compact()?;
        assert!(plan.project(source.root(), &bad).is_err(), "{value}");
        assert_eq!(bad.write_compact()?, original);
    }
    Ok(())
}
#[test]
fn scalar_mode_requires_explicit_numeric_carrier_and_preserves_absence() -> Result<(), Error> {
    let (c, native) = setup()?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    for change in ["array", "text", "inline", "wrong_binding"] {
        let mut bad = declaration.clone();
        match change {
            "array" => bad["fields"][0]["carrier_shape"] = serde_json::json!("array"),
            "text" => bad["fields"][0]["encoding"] = serde_json::json!("text"),
            "inline" => {
                bad["fields"][0]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("field".into()))?
                    .remove("carrier");
            }
            _ => bad["fields"][0]["binding"] = serde_json::json!("traffic_packets"),
        }
        assert!(
            SourceOwnedRecordPlan::compile_with_catalogue(&bad, &reference, &c, &native).is_err(),
            "{change}"
        );
    }
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let empty = RawDocument::parse(b"{}")?;
    let result = plan
        .project(empty.root(), &context)
        .map_err(|e| Error::Invalid(format!("absent counters: {e:?}")))?;
    let value: Value = serde_json::from_str(&result.candidate)?;
    assert!(value.get("network").is_none());
    assert!(value["source"].get("bytes").is_none());
    assert_eq!(
        value["event"]["ecspect"]["traffic_observation"],
        serde_json::json!([{}])
    );
    Ok(())
}
#[test]
fn scalar_counters_refuse_array_owners_and_forged_replay_references() -> Result<(), Error> {
    let (c, native) = setup()?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let source = RawDocument::parse(SOURCE.as_bytes())?;
    let mut context: Value = serde_json::from_str(CONTEXT)?;
    context["source"] = serde_json::json!([{"ip":"192.0.2.10"},{"ip":"192.0.2.11"}]);
    let bytes = serde_json::to_vec(&context)?;
    let bad = RawDocument::parse(&bytes)?;
    assert!(plan.project(source.root(), &bad).is_err());
    let mut expected: Value = serde_json::from_str(EXPECTED)?;
    expected["event"]["ecspect"]["traffic_observation"][0]["bytes_in_ref"] =
        serde_json::json!("/destination/packets");
    // Both values are 1: equal numbers do not authorize the wrong binding.
    let bytes = serde_json::to_vec(&expected)?;
    let bad = RawDocument::parse(&bytes)?;
    assert!(plan.project(source.root(), &bad).is_err());
    Ok(())
}

#[test]
fn scalar_replay_refuses_array_ancestors_even_when_native_allows_them() -> Result<(), Error> {
    let (c, _) = setup()?;
    let native = ValidationPlan::compile(
        &c,
        &Selection::Record {
            definition: "records/array_owners".into(),
        },
    )?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let source = RawDocument::parse(SOURCE.as_bytes())?;
    let mut expected: Value = serde_json::from_str(EXPECTED)?;
    expected["source"] = serde_json::json!([expected["source"].clone()]);
    let traffic = &mut expected["event"]["ecspect"]["traffic_observation"][0];
    traffic["bytes_out_ref"] = serde_json::json!("/source/0/bytes");
    traffic["packets_out_ref"] = serde_json::json!("/source/0/packets");
    let bytes = serde_json::to_vec(&expected)?;
    let context = RawDocument::parse(&bytes)?;
    assert!(
        native.validate(&context).structure_valid(),
        "{:?}",
        native.validate(&context)
    );
    assert!(
        plan.project(source.root(), &context).is_err(),
        "scalar mode accepted array replay through a valid native reference"
    );
    Ok(())
}
#[test]
fn multiple_source_records_share_only_equal_scalar_values_without_merging_records()
-> Result<(), Error> {
    let (c, _) = setup()?;
    let native = ValidationPlan::compile(
        &c,
        &Selection::Record {
            definition: "records/multi_owner".into(),
        },
    )?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let mut declaration: Value = serde_json::from_str(DECLARATION)?;
    declaration["source_array"] = serde_json::json!(true);
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let equal = RawDocument::parse(br#"[{"bytes":1},{"bytes":1}]"#)?;
    let r = plan
        .project(equal.root(), &context)
        .map_err(|e| Error::Invalid(format!("shared scalar: {e:?}")))?;
    let v: Value = serde_json::from_str(&r.candidate)?;
    assert_eq!(v["network"]["bytes"], 1);
    assert_eq!(
        v["event"]["reference"],
        serde_json::json!([
            "/event/ecspect/traffic_observation/0",
            "/event/ecspect/traffic_observation/1"
        ])
    );
    assert_eq!(
        v["event"]["ecspect"]["traffic_observation"],
        serde_json::json!([{"bytes_ref":"/network/bytes"},{"bytes_ref":"/network/bytes"}])
    );
    let different = RawDocument::parse(br#"[{"bytes":1},{"bytes":2}]"#)?;
    assert!(plan.project(different.root(), &context).is_err());
    assert_eq!(
        context.write_compact()?,
        RawDocument::parse(CONTEXT.as_bytes())?.write_compact()?
    );
    Ok(())
}

#[test]
fn timespan_types_preserve_codes_labels_and_units_without_inference() -> Result<(), Error> {
    let (c, native) = setup()?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    for (source, expected) in [
        (
            serde_json::json!({"duration_secs":1,"type_id":2,"type":"Seconds"}),
            serde_json::json!({"duration_seconds":1,"span_type":"seconds","span_type_label":"Seconds"}),
        ),
        (
            serde_json::json!({"duration_days":0,"type_id":0}),
            serde_json::json!({"duration_days":0,"span_type_unmapped_code":0}),
        ),
        (
            serde_json::json!({"duration_months":3,"type_id":99,"type":"reported custom period"}),
            serde_json::json!({"duration_months":3,"span_type_unmapped_code":99,"span_type_label":"reported custom period"}),
        ),
        (
            serde_json::json!({"duration_years":9223372036854775808_u64}),
            serde_json::json!({"duration_years_decimal":"9223372036854775808"}),
        ),
        (
            serde_json::json!({"start_time":1000,"end_time":2000,"type_id":9,"type":"Time Interval"}),
            serde_json::json!({"start_millis":1000,"end_millis":2000,"span_type":"interval","span_type_label":"Time Interval"}),
        ),
    ] {
        let bytes = serde_json::to_vec(&serde_json::json!({"timespan":source}))?;
        let raw = RawDocument::parse(&bytes)?;
        let result = plan
            .project(raw.root(), &context)
            .map_err(|e| Error::Invalid(format!("timespan: {e:?}")))?;
        let value: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(
            value["event"]["ecspect"]["traffic_observation"][0]["timespan"],
            expected
        );
        assert!(value.get("network").is_none());
    }
    Ok(())
}
#[test]
fn timespan_rejects_invalid_presence_pairs_and_values_atomically() -> Result<(), Error> {
    let (c, native) = setup()?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let original = context.write_compact()?;
    for span in [
        serde_json::json!({}),
        serde_json::json!({"type_id":9}),
        serde_json::json!({"start_time_dt":"1970-01-01T00:00:01Z"}),
        serde_json::json!({"duration_secs":1,"type_id":2,"type":"Hours"}),
        serde_json::json!({"duration_secs":1,"type_id":99}),
        serde_json::json!({"duration_secs":1,"type_id":10}),
        serde_json::json!({"duration_secs":null}),
        serde_json::json!({"duration_secs":1.5}),
        serde_json::json!({"duration_secs":-1}),
        serde_json::json!({"duration":-1}),
        serde_json::json!({"start_time":1000,"start_time_dt":"1970-01-01T00:00:02Z"}),
    ] {
        let bytes = serde_json::to_vec(&serde_json::json!({"bytes":99,"timespan":span}))?;
        let raw = RawDocument::parse(&bytes)?;
        assert!(plan.project(raw.root(), &context).is_err(), "{span}");
    }
    assert_eq!(context.write_compact()?, original);
    Ok(())
}
