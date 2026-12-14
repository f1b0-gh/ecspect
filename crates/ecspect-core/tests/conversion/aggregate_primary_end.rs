use super::*;

fn project(fields: &str, expected: Value) -> Result<(), Error> {
    let (f, spec) = temporal_aggregate::fixture()?;
    let plan = f.compile(&spec)?;
    let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"count":2,{fields}}}"#);
    let base = serde_json::to_vec(&context(1))?;
    let result = plan.project(raw.as_bytes(), &base)?;
    let output = result
        .candidate
        .as_ref()
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    assert_eq!(serde_json::from_str::<Value>(output)?["event"], expected);
    assert_eq!(result.original, raw.as_bytes());
    assert_eq!(result.context, base);
    assert_eq!(
        plan.project(raw.as_bytes(), output.as_bytes())?
            .candidate
            .as_ref(),
        Some(output)
    );
    Ok(())
}

fn refused(fields: &str, expected: &str) -> Result<(), Error> {
    let (f, spec) = temporal_aggregate::fixture()?;
    let plan = f.compile(&spec)?;
    let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"count":2,{fields}}}"#);
    let base = serde_json::to_vec(&context(1))?;
    let result = plan.project(raw.as_bytes(), &base)?;
    assert!(result.candidate.is_none(), "{:?}", result.report);
    assert!(result.report.candidate_sha256.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, expected);
    assert_eq!(result.report.refused_rule, None);
    assert_eq!(result.original, raw.as_bytes());
    assert_eq!(result.context, base);
    Ok(())
}

#[test]
fn aggregate_primary_end_validates_order_without_materializing_start() -> Result<(), Error> {
    project(
        r#""time":0,"end_time":0"#,
        json!({"end":"1970-01-01T00:00:00.000Z"}),
    )?;
    project(
        r#""time":-1,"end_time":0"#,
        json!({"end":"1970-01-01T00:00:00.000Z"}),
    )?;
    refused(r#""time":1,"end_time":0"#, "source_window_order")
}

#[test]
fn aggregate_primary_end_validates_duration_without_an_explicit_start() -> Result<(), Error> {
    project(
        r#""time":0,"end_time":2,"duration":2"#,
        json!({"end":"1970-01-01T00:00:00.002Z","duration":2000000}),
    )?;
    refused(
        r#""time":0,"end_time":2,"duration":1"#,
        "source_window_duration",
    )
}

#[test]
fn aggregate_primary_end_uses_exact_aliases_and_wide_elapsed_arithmetic() -> Result<(), Error> {
    project(
        r#""time":-62135596800000,"end_time_dt":"9999-12-31T23:59:59.999Z""#,
        json!({"end":"9999-12-31T23:59:59.999Z"}),
    )?;
    refused(
        r#""time":-62135596800000,"end_time_dt":"9999-12-31T23:59:59.999Z","duration":1"#,
        "source_window_duration",
    )?;
    refused(
        r#""time":1,"end_time_dt":"1970-01-01T01:00:00+01:00""#,
        "source_window_order",
    )
}

#[test]
fn aggregate_primary_end_preserves_partial_and_unconditional_projections() -> Result<(), Error> {
    project(r#""time":0,"duration":999"#, json!({"duration":999000000}))?;
    let (f, mut spec) = temporal_aggregate::fixture()?;
    for rule in spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules".into()))?
    {
        rule.as_object_mut()
            .ok_or_else(|| Error::Invalid("rule".into()))?
            .remove("source_condition");
    }
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    let result = plan.project(
        br#"{"class_uid":3002,"activity_id":1,"time":1,"end_time":0,"duration":0}"#,
        &base,
    )?;
    assert!(result.candidate.is_some(), "{:?}", result.report);
    Ok(())
}

#[test]
fn aggregate_primary_end_preserves_leaf_and_target_refusal_priority() -> Result<(), Error> {
    let (f, spec) = temporal_aggregate::fixture()?;
    let plan = f.compile(&spec)?;
    temporal_aggregate::refused(
        &plan,
        r#""count":2,"time":1,"end_time":0,"duration":null"#,
        "source_value",
        2,
    )?;
    let mut ctx = context(1);
    ctx["event"] = json!({"end":"1970-01-01T00:00:01Z"});
    let base = serde_json::to_vec(&ctx)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"count":2,"time":1,"end_time":0}"#;
    let result = plan.project(raw, &base)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "target_conflict"
    );
    assert_eq!(result.report.refused_rule, Some(1));
    assert_eq!(result.original, raw);
    assert_eq!(result.context, base);
    Ok(())
}

#[test]
fn final_review_independent_start_cannot_mask_primary_order_or_duration() -> Result<(), Error> {
    let (f, mut spec) = temporal_aggregate::fixture()?;
    spec["source"]["class"] = json!("dns_activity");
    spec["source"]["class_uid"] = json!(4003);
    spec["routes"] = json!([
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}},
        {"source_activities":[1,2,6],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":["profiles/flags"]}}
    ]);
    spec["rules"][0]["source_field"] = json!("query_time");
    spec["rules"][0]["source_datetime_field"] = json!("query_time_dt");
    spec["rules"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("rule".into()))?
        .remove("source_condition");
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    for (fields, refusal) in [
        (
            json!({"query_time":0,"time":100,"end_time":50}),
            Some("source_window_order"),
        ),
        (
            json!({"query_time":0,"time":100,"end_time":150,"duration":150}),
            Some("source_window_duration"),
        ),
        (json!({"query_time":0,"time":100,"end_time":150}), None),
        (
            json!({"query_time":100,"time":100,"end_time":150,"duration":50}),
            None,
        ),
    ] {
        let mut raw = fields;
        raw["class_uid"] = json!(4003);
        raw["activity_id"] = json!(1);
        raw["count"] = json!(2);
        let bytes = serde_json::to_vec(&raw)?;
        let result = plan.project(&bytes, &base)?;
        assert_eq!(result.original, bytes);
        assert_eq!(result.context, base);
        if let Some(reason) = refusal {
            assert!(result.candidate.is_none(), "{:?}", result.report);
            assert!(result.report.candidate_sha256.is_none());
            assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
        } else {
            let output = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            assert_eq!(
                plan.project(&bytes, output.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(output)
            );
        }
    }
    Ok(())
}
