use super::*;

pub(super) fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["id"] = json!("ocsf.authentication.aggregate.fixture");
    spec["rules"] = json!([
        {"operation":"paired_timestamp_millis","source_field":"start_time","source_datetime_field":"start_time_dt","target_path":"event.start","source_condition":"aggregate","meaning":"Synthetic mechanics of a source-reported aggregation window."},
        {"operation":"paired_timestamp_millis","source_field":"end_time","source_datetime_field":"end_time_dt","target_path":"event.end","source_condition":"aggregate","meaning":"Synthetic mechanics of a source-reported aggregation window."},
        {"operation":"duration_millis_to_nanos","source_field":"duration","target_path":"event.duration","source_condition":"aggregate","meaning":"Synthetic aggregation duration; not a class certification."}
    ]);
    let fields = json!({"event.start":{"cardinality":"scalar"},"event.end":{"cardinality":"scalar"},"event.duration":{"cardinality":"scalar"}});
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(
            &json!({"name":"flags","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":{"format_version":1,"fields":fields}}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}))?,
    )?;
    Ok((f, spec))
}

fn compile(f: &Fixture, spec: &Value) -> Result<ConversionPlan, Error> {
    let result = f.compile(spec);
    assert!(
        result.is_ok(),
        "aggregate condition should be admitted: {:?}",
        result.as_ref().err()
    );
    result
}

pub(super) fn refused(
    plan: &ConversionPlan,
    fields: &str,
    reason: &str,
    index: usize,
) -> Result<(), Error> {
    let raw = format!(r#"{{"class_uid":3002,"activity_id":1,{fields}}}"#);
    let _ = ecspect_core::raw_document::RawDocument::parse(raw.as_bytes())?;
    let ctx = serde_json::to_vec(&context(1))?;
    let result = plan.project(raw.as_bytes(), &ctx)?;
    assert!(result.candidate.is_none(), "{:?}", result.report);
    assert!(result.report.candidate_sha256.is_none());
    assert_eq!(serde_json::to_value(&result.report.refusal)?, reason);
    assert_eq!(result.report.refused_rule, Some(index));
    assert_eq!(result.original, raw.as_bytes());
    assert_eq!(result.context, ctx);
    assert!(!result.report.complete_source_conversion);
    Ok(())
}

#[test]
fn aggregate_condition_accepts_exact_counts_and_preserves_full_candidate() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = compile(&f, &spec)?;
    for count in [
        "2",
        "2.0",
        "2e0",
        "9007199254740993",
        "9223372036854775807",
        "9223372036854775807.0",
        "9223372036854775808",
        "18446744073709551616",
        "1e1000000",
    ] {
        let raw = format!(
            r#"{{"class_uid":3002,"activity_id":1,"count":{count},"time":0,"start_time":0,"end_time":2,"duration":2}}"#
        );
        let mut ctx = context(1);
        ctx["exact_context_number"] = json!(9007199254740993_u64);
        ctx["event"] = json!({"created":"2026-11-20T12:00:01Z","ingested":"2026-11-20T12:00:02Z"});
        let mut expected = ctx.clone();
        expected["event"]["start"] = json!("1970-01-01T00:00:00.000Z");
        expected["event"]["end"] = json!("1970-01-01T00:00:00.002Z");
        expected["event"]["duration"] = json!(2000000);
        let base = serde_json::to_vec(&ctx)?;
        let result = plan.project(raw.as_bytes(), &base)?;
        let output = result
            .candidate
            .ok_or_else(|| Error::Invalid(format!("unexpected refusal: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(&output)?, expected);
        assert_eq!(result.original, raw.as_bytes());
        assert_eq!(result.context, base);
        assert!(!result.report.complete_source_conversion);
        assert!(
            result
                .report
                .unconverted_source_attributes
                .iter()
                .any(|v| v == "count")
        );
        assert_eq!(
            plan.project(raw.as_bytes(), output.as_bytes())?
                .candidate
                .as_deref(),
            Some(output.as_str())
        );
    }
    Ok(())
}

#[test]
fn aggregate_condition_missing_count_is_not_inferred_from_boundaries() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = compile(&f, &spec)?;
    for (fields, index) in [
        (r#""start_time":0"#, 0),
        (r#""end_time_dt":"1970-01-01T00:00:00Z""#, 1),
        (r#""duration":0"#, 2),
    ] {
        refused(&plan, fields, "source_aggregation_count_missing", index)?;
    }
    Ok(())
}

#[test]
fn aggregate_condition_rejects_invalid_count_without_rounding_or_coercion() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = compile(&f, &spec)?;
    for count in [
        "null",
        "false",
        r#""2""#,
        "2.1",
        "2.0000000000000001",
        "9007199254740993.1",
        "-1",
        "-9223372036854775809",
        "-1e1000000",
        "[2]",
        "{}",
    ] {
        refused(
            &plan,
            &format!(r#""count":{count},"start_time":0"#),
            "source_aggregation_count_invalid",
            0,
        )?;
    }
    Ok(())
}

#[test]
fn aggregate_condition_discrete_count_is_distinct_from_invalid_count() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = compile(&f, &spec)?;
    for count in ["0", "1", "-0", "0e99999999999999999"] {
        refused(
            &plan,
            &format!(r#""count":{count},"duration":0"#),
            "source_not_aggregate",
            2,
        )?;
    }
    Ok(())
}

#[test]
fn aggregate_condition_absent_temporal_fields_preserve_independent_context() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = compile(&f, &spec)?;
    for fields in ["", r#", "count":1"#, r#", "count":null"#] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1{fields}}}"#);
        let mut ctx = context(1);
        ctx["event"] = json!({"created":"2026-11-20T12:00:01Z","ingested":"2026-11-20T12:00:02Z"});
        let base = serde_json::to_vec(&ctx)?;
        let result = plan.project(raw.as_bytes(), &base)?;
        let output = result
            .candidate
            .ok_or_else(|| Error::Invalid(format!("unexpected refusal: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(&output)?, ctx);
        assert_eq!(result.original, raw.as_bytes());
        assert_eq!(result.context, base);
    }
    let raw = br#"{"class_uid":3002,"activity_id":1}"#;
    let mut ctx = context(1);
    ctx["event"] = json!({"start":"1970-01-01T00:00:00Z"});
    let base = serde_json::to_vec(&ctx)?;
    let result = plan.project(raw, &base)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(&result.report.refusal)?,
        "target_without_source"
    );
    assert_eq!(result.original, raw);
    assert_eq!(result.context, base);
    Ok(())
}

#[test]
fn aggregate_condition_does_not_change_unconditional_rules_or_their_identity() -> Result<(), Error>
{
    let (f, mut spec) = fixture()?;
    let guarded = compile(&f, &spec)?;
    for rule in spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules fixture".into()))?
    {
        rule.as_object_mut()
            .ok_or_else(|| Error::Invalid("rule fixture".into()))?
            .remove("source_condition");
    }
    let ordinary = f.compile(&spec)?;
    assert_ne!(
        guarded.identity().rule_sha256,
        ordinary.identity().rule_sha256
    );
    assert!(
        serde_json::to_value(ordinary.rules())?
            .as_array()
            .is_some_and(|rows| rows.iter().all(|r| r.get("source_condition").is_none()))
    );
    let base = serde_json::to_vec(&context(1))?;
    let result = ordinary.project(
        br#"{"class_uid":3002,"activity_id":1,"start_time":0}"#,
        &base,
    )?;
    assert!(result.candidate.is_some());
    Ok(())
}

#[test]
fn aggregate_condition_preserves_temporal_leaf_error_priority() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = compile(&f, &spec)?;
    refused(&plan, r#""start_time":null"#, "source_value", 0)?;
    refused(
        &plan,
        r#""start_time_dt":"2026-11-20T12:00:00""#,
        "source_time_offset",
        0,
    )?;
    refused(
        &plan,
        r#""count":false,"duration":9223372036855"#,
        "duration_overflow",
        2,
    )?;
    Ok(())
}

#[test]
fn aggregate_condition_admission_requires_a_pinned_scalar_integer_count() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let _ = compile(&f, &spec)?;
    let source_path = f.0.join("reference/ocsf/1.9.0.ncl");
    let source = ecspect_core::evaluate(&source_path, None)?;
    for shape in [
        json!(null),
        json!({"type":"long_t"}),
        json!({"type":"integer_t","is_array":true}),
        json!({"type":"integer_t","enum":{"2":{}}}),
    ] {
        let mut changed = source.clone();
        if shape.is_null() {
            changed["classes"]["authentication"]["attributes"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("attributes fixture".into()))?
                .remove("count");
        } else {
            changed["classes"]["authentication"]["attributes"]["count"] = shape;
        }
        fs::write(&source_path, nickel(&changed)?)?;
        spec["source"]["nickel_sha256"] = f.spec()?["source"]["nickel_sha256"].clone();
        assert!(f.compile(&spec).is_err());
    }
    Ok(())
}
