use super::*;

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["id"] = json!("ocsf.authentication.synthetic_ecs_window");
    spec["rules"] = json!([
        {"operation":"paired_timestamp_millis","source_field":"start_time",
         "source_datetime_field":"start_time_dt","target_path":"event.start",
         "meaning":"Synthetic temporal window mechanics; no source semantic mapping claimed."},
        {"operation":"paired_timestamp_millis","source_field":"end_time",
         "source_datetime_field":"end_time_dt","target_path":"event.end",
         "meaning":"Synthetic temporal window mechanics; no source semantic mapping claimed."},
        {"operation":"duration_millis_to_nanos","source_field":"duration",
         "target_path":"event.duration","meaning":"Exact duration for the synthetic window."}
    ]);
    let fields = json!({"event.start":{"cardinality":"scalar"},
        "event.end":{"cardinality":"scalar"},"event.duration":{"cardinality":"scalar"}});
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({"name":"flags",
        "classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},
        "schema":{"format_version":1,"fields":fields}}))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified",
        "schema":{"format_version":1,"fields":fields}}))?,
    )?;
    Ok((f, spec))
}

fn refused(plan: &ConversionPlan, fields: &str, reason: &str) -> Result<(), Error> {
    let source = format!(r#"{{"class_uid":3002,"activity_id":1,{fields}}}"#);
    let ctx = serde_json::to_vec(&context(1))?;
    let result = plan.project(source.as_bytes(), &ctx)?;
    assert!(
        result.candidate.is_none(),
        "unexpected candidate: {:?}",
        result.candidate
    );
    assert!(result.report.candidate_sha256.is_none());
    assert_eq!(serde_json::to_value(&result.report.refusal)?, reason);
    assert_eq!(result.original, source.as_bytes());
    assert_eq!(result.context, ctx);
    assert!(!result.report.complete_source_conversion);
    if reason.starts_with("source_window_") {
        assert!(result.report.refused_rule.is_none());
    }
    Ok(())
}

#[test]
fn temporal_window_refuses_reversed_boundaries_atomically() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for fields in [
        r#""start_time":1,"end_time":0"#,
        r#""start_time_dt":"1970-01-01T01:00:00.001+01:00","end_time":0,"duration":0"#,
    ] {
        refused(&plan, fields, "source_window_order")?;
    }
    Ok(())
}

#[test]
fn temporal_window_refuses_inconsistent_duration_and_large_span_without_rounding()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for fields in [
        r#""start_time":-1,"end_time":1,"duration":1"#,
        r#""start_time":0,"end_time":0,"duration":1"#,
        r#""start_time":0,"end_time":9223372036854,"duration":9223372036853"#,
        r#""start_time":-62135596800000,"end_time":253402300799999,"duration":0"#,
    ] {
        refused(&plan, fields, "source_window_duration")?;
    }
    Ok(())
}

#[test]
fn temporal_window_preserves_optional_facts_and_exact_idempotent_outputs() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for (fields, expected_fields) in [
        (json!({}), json!({})),
        (
            json!({"start_time":0}),
            json!({"start":"1970-01-01T00:00:00.000Z"}),
        ),
        (
            json!({"end_time_dt":"1970-01-01T01:00:00+01:00"}),
            json!({"end":"1970-01-01T00:00:00.000Z"}),
        ),
        (json!({"duration":2}), json!({"duration":2000000})),
        (
            json!({"start_time":-1,"end_time":1}),
            json!({"start":"1969-12-31T23:59:59.999Z","end":"1970-01-01T00:00:00.001Z"}),
        ),
        (
            json!({"start_time":-1,"end_time":1,"duration":2}),
            json!({"start":"1969-12-31T23:59:59.999Z","end":"1970-01-01T00:00:00.001Z","duration":2000000}),
        ),
        (
            json!({"start_time":0,"end_time":0,"duration":0}),
            json!({"start":"1970-01-01T00:00:00.000Z","end":"1970-01-01T00:00:00.000Z","duration":0}),
        ),
        (
            json!({"start_time":0,"end_time":9223372036854_i64,"duration":9223372036854_i64}),
            json!({"start":"1970-01-01T00:00:00.000Z","end":"2262-04-11T23:47:16.854Z","duration":9223372036854000000_i64}),
        ),
        (
            json!({"start_time":-62135596800000_i64,"end_time":253402300799999_i64}),
            json!({"start":"0001-01-01T00:00:00.000Z","end":"9999-12-31T23:59:59.999Z"}),
        ),
    ] {
        let mut source = json!({"class_uid":3002,"activity_id":1});
        for (k, v) in fields
            .as_object()
            .ok_or_else(|| Error::Invalid("fixture object".into()))?
        {
            source[k] = v.clone();
        }
        let mut ctx = context(1);
        ctx["event"] = json!({"sequence":9007199254740993_u64,"created":"2026-11-20T12:00:01Z","ingested":"2026-11-20T12:00:02Z"});
        let mut expected = ctx.clone();
        for (k, v) in expected_fields
            .as_object()
            .ok_or_else(|| Error::Invalid("expected object".into()))?
        {
            expected["event"][k] = v.clone();
        }
        let raw = serde_json::to_vec(&source)?;
        let base = serde_json::to_vec(&ctx)?;
        let result = plan.project(&raw, &base)?;
        let candidate = result
            .candidate
            .ok_or_else(|| Error::Invalid(format!("refused {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
        assert_eq!(result.original, raw);
        assert_eq!(result.context, base);
        assert_eq!(
            plan.project(&raw, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate.as_str())
        );
    }
    Ok(())
}

#[test]
fn temporal_window_preserves_numeric_and_offset_context_and_leaf_refusal_precedence()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"start_time":-1,"end_time":1,"duration":2}"#;
    let mut ctx = context(1);
    ctx["event"] = json!({"start":-1,"end":"1970-01-01T01:00:00.001+01:00","duration":2000000});
    let bytes = serde_json::to_vec(&ctx)?;
    let result = plan.project(raw, &bytes)?;
    assert_eq!(
        serde_json::from_str::<Value>(
            &result
                .candidate
                .ok_or_else(|| Error::Invalid("unexpected refusal".into()))?
        )?,
        ctx
    );
    for (fields, reason) in [
        (r#""start_time":null,"end_time":0"#, "source_value"),
        (
            r#""start_time":1,"start_time_dt":"1970-01-01T00:00:00Z","end_time":0"#,
            "source_time_conflict",
        ),
        (
            r#""start_time":1,"end_time":0,"duration":9223372036855"#,
            "duration_overflow",
        ),
        (
            r#""start_time_dt":"1970-01-01T00:00:00.0001Z","end_time":0"#,
            "source_time_precision",
        ),
        (
            r#""start_time_dt":"1970-01-01T00:00:00","end_time":0"#,
            "source_time_offset",
        ),
    ] {
        refused(&plan, fields, reason)?;
    }
    Ok(())
}

#[test]
fn temporal_window_does_not_merge_native_roles_or_depend_on_rule_order() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture rules".into()))?
        .reverse();
    let reversed = f.compile(&spec)?;
    refused(
        &reversed,
        r#""start_time":-1,"end_time":1,"duration":1"#,
        "source_window_duration",
    )?;

    let native = "event.ecspect.temporal.instant";
    spec["rules"][1]["target_path"] = json!(native);
    spec["rules"][1]["target_object"] = json!("objects/flags");
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(
            &json!({"name":"temporal","instantiated_as":"temporal","roles":["target"],
            "fields":[{"path":native,"type":"date"}]}),
        )?,
    )?;
    let fields = json!({"event.start":{"cardinality":"scalar"},
        native:{"cardinality":"scalar"},"event.duration":{"cardinality":"scalar"}});
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({"name":"flags",
        "classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},
        "schema":{"format_version":1,"fields":fields}}))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}))?,
    )?;
    let plan = f.compile(&spec)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"start_time":1,"end_time":0,"duration":0}"#;
    let ctx = serde_json::to_vec(&context(1))?;
    let result = plan.project(raw, &ctx)?;
    let candidate = result
        .candidate
        .ok_or_else(|| Error::Invalid(format!("separate role refused: {:?}", result.report)))?;
    let mut expected = context(1);
    expected["event"] = json!({"start":"1970-01-01T00:00:00.001Z","duration":0,
        "ecspect":{"temporal":{"instant":"1970-01-01T00:00:00.000Z"}}});
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
    Ok(())
}
