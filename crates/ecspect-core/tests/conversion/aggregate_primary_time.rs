use super::*;

fn run(fields: &str, expected_event: Value) -> Result<(), Error> {
    let (f, spec) = temporal_aggregate::fixture()?;
    let plan = f.compile(&spec)?;
    let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"count":2,{fields}}}"#);
    let base = serde_json::to_vec(&context(1))?;
    let result = plan.project(raw.as_bytes(), &base)?;
    let output = result
        .candidate
        .as_ref()
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    let candidate: Value = serde_json::from_str(output)?;
    assert_eq!(candidate["event"], expected_event);
    assert_eq!(result.original, raw.as_bytes());
    assert_eq!(result.context, base);
    assert!(
        result
            .report
            .unconverted_source_attributes
            .iter()
            .any(|p| p == "time")
    );
    assert!(!result.report.complete_source_conversion);
    assert_eq!(
        plan.project(raw.as_bytes(), output.as_bytes())?
            .candidate
            .as_ref(),
        Some(output)
    );
    Ok(())
}

#[test]
fn aggregate_primary_time_equal_aliases_preserve_exact_source_and_context() -> Result<(), Error> {
    for fields in [
        r#""time":0,"start_time":0"#,
        r#""time":0.0,"time_dt":"1970-01-01T01:00:00+01:00","start_time_dt":"1970-01-01T00:00:00Z""#,
        r#""time":0e0,"time_dt":"1970-01-01T00:00:00Z","start_time":0,"start_time_dt":"1969-12-31T23:00:00-01:00""#,
    ] {
        run(fields, json!({"start":"1970-01-01T00:00:00.000Z"}))?;
    }
    run(
        r#""time":-1,"start_time":-1"#,
        json!({"start":"1969-12-31T23:59:59.999Z"}),
    )?;
    Ok(())
}

#[test]
fn aggregate_primary_time_missing_refuses_every_present_window_atomically() -> Result<(), Error> {
    let (f, spec) = temporal_aggregate::fixture()?;
    let plan = f.compile(&spec)?;
    for (fields, index) in [
        (r#""count":2,"start_time":0"#, 0),
        (
            r#""count":2,"time_dt":"1970-01-01T00:00:00Z","start_time":0"#,
            0,
        ),
        (r#""count":2,"end_time":0"#, 1),
        (r#""count":2,"duration":0"#, 2),
    ] {
        temporal_aggregate::refused(&plan, fields, "source_aggregation_time_missing", index)?;
    }
    Ok(())
}

#[test]
fn aggregate_primary_time_conflicts_do_not_publish_partial_windows() -> Result<(), Error> {
    let (f, spec) = temporal_aggregate::fixture()?;
    let plan = f.compile(&spec)?;
    for fields in [
        r#""count":2,"time":1,"start_time":0"#,
        r#""count":2,"time":0,"start_time_dt":"1970-01-01T00:00:00.001Z""#,
        r#""count":2,"time":-1,"start_time":0,"end_time":2,"duration":2"#,
    ] {
        temporal_aggregate::refused(&plan, fields, "source_aggregation_time_conflict", 0)?;
    }
    temporal_aggregate::refused(
        &plan,
        r#""count":2,"time":0,"time_dt":"1970-01-01T00:00:00.001Z","start_time":0"#,
        "source_time_conflict",
        0,
    )?;
    Ok(())
}

#[test]
fn aggregate_primary_time_does_not_infer_optional_boundaries() -> Result<(), Error> {
    run(r#""time":0,"duration":2"#, json!({"duration":2000000}))?;
    run(
        r#""time":0,"end_time":2"#,
        json!({"end":"1970-01-01T00:00:00.002Z"}),
    )?;
    Ok(())
}

#[test]
fn aggregate_primary_time_invalid_values_and_aliases_refuse() -> Result<(), Error> {
    let (f, spec) = temporal_aggregate::fixture()?;
    let plan = f.compile(&spec)?;
    for time in [
        "null",
        "true",
        r#""0""#,
        "{}",
        "[]",
        "0.0000000000000001",
        "9223372036854775808",
    ] {
        temporal_aggregate::refused(
            &plan,
            &format!(r#""count":2,"time":{time},"start_time":0"#),
            "source_value",
            0,
        )?;
    }
    for (alias, reason) in [
        ("1970-01-01T00:00:00", "source_time_offset"),
        ("1970-01-01T00:00:00.0001Z", "source_time_precision"),
        ("1970-01-01T00:00:60Z", "source_time_leap_second"),
    ] {
        temporal_aggregate::refused(
            &plan,
            &format!(r#""count":2,"time":0,"time_dt":"{alias}","duration":0"#),
            reason,
            2,
        )?;
    }
    Ok(())
}

#[test]
fn aggregate_primary_time_keeps_source_reference_pins_strict() -> Result<(), Error> {
    let (f, mut spec) = temporal_aggregate::fixture()?;
    let path = f.0.join("reference/ocsf/1.9.0.ncl");
    let original = ecspect_core::evaluate(&path, None)?;
    for (field, key, value) in [
        ("time", "type", json!("string_t")),
        ("time", "requirement", json!("optional")),
        ("time", "is_array", json!(true)),
        ("time_dt", "profiles", json!([])),
        ("time_dt", "description", json!("Collection time")),
        ("start_time_dt", "type", json!("string_t")),
    ] {
        let mut changed = original.clone();
        changed["classes"]["authentication"]["attributes"][field][key] = value;
        fs::write(&path, nickel(&changed)?)?;
        spec["source"]["nickel_sha256"] = f.spec()?["source"]["nickel_sha256"].clone();
        assert!(f.compile(&spec).is_err(), "admitted invalid {field}.{key}");
    }
    Ok(())
}
