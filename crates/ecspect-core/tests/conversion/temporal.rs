use super::*;

const DURATION: &str = "event.ecspect.temporal.duration_ns";

fn fixture(primary: bool) -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let (source, text, target) = if primary {
        ("time", "time_dt", "@timestamp")
    } else {
        ("start_time", "start_time_dt", "event.start")
    };
    spec["id"] = json!("ocsf.authentication.temporal.fixture");
    spec["rules"] = json!([
        {"operation":"paired_timestamp_millis","source_field":source,
         "source_datetime_field":text,"target_path":target,
         "meaning":"Synthetic scalar instant fixture; maintained semantic binding is separately reviewed."},
        {"operation":"duration_millis_to_nanos","source_field":"duration",
         "target_path":DURATION,"target_object":"objects/flags",
         "meaning":"Source aggregation duration scaled into an explicitly named native nanosecond field."}
    ]);
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({"name":"temporal",
        "instantiated_as":"temporal","roles":["target"],
        "fields":[{"path":DURATION,"type":"long"}]}))?,
    )?;
    let fields = json!({target:{"cardinality":"scalar"},DURATION:{"cardinality":"scalar"}});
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

pub(super) fn candidate(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    expected: &Value,
) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let base = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &base)?;
    let output = result
        .candidate
        .as_ref()
        .ok_or_else(|| Error::Invalid(format!("temporal refused: {:?}", result.report)))?;
    assert_eq!(serde_json::from_str::<Value>(output)?, *expected);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, base);
    assert!(!result.report.complete_source_conversion);
    let repeated = plan.project(&raw, output.as_bytes())?;
    assert_eq!(repeated.candidate.as_deref(), Some(output.as_ref()));
    Ok(())
}

pub(super) fn refusal(
    plan: &ConversionPlan,
    source: &[u8],
    context: &[u8],
    expected: &str,
) -> Result<(), Error> {
    let output = plan.project(source, context)?;
    assert!(output.candidate.is_none(), "{:?}", output.report);
    assert_eq!(
        serde_json::to_value(&output.report.refusal)?,
        json!(expected)
    );
    assert_eq!(output.original, source);
    assert_eq!(output.context, context);
    Ok(())
}

#[test]
fn temporal_routes_keep_exact_facts_and_do_not_invent_absence() -> Result<(), Error> {
    let (f, spec) = fixture(false)?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let mut ctx = context(activity);
        ctx["exact_context_number"] = json!(9007199254740993_u64);
        for fields in [
            json!({}),
            json!({"start_time":-1}),
            json!({"start_time_dt":"1970-01-01T00:59:59.999+01:00"}),
            json!({"start_time":-1,"start_time_dt":"1969-12-31T23:59:59.999Z","duration":1234}),
        ] {
            let mut source = json!({"class_uid":3002,"activity_id":activity});
            let mut expected = ctx.clone();
            if fields.as_object().is_some_and(|v| !v.is_empty()) {
                expected["event"]["start"] = json!("1969-12-31T23:59:59.999Z");
            }
            if fields.get("duration").is_some() {
                expected["event"]["ecspect"]["temporal"]["duration_ns"] = json!(1_234_000_000_i64);
            }
            for (key, value) in fields
                .as_object()
                .ok_or_else(|| Error::Invalid("fixture object".into()))?
            {
                source[key] = value.clone();
            }
            candidate(&plan, &source, &ctx, &expected)?;
        }
    }
    Ok(())
}

#[test]
fn temporal_invalid_pairs_refuse_atomically_with_specific_diagnostics() -> Result<(), Error> {
    let (f, spec) = fixture(false)?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    for (fields, reason) in [
        (r#""start_time":null"#, "source_value"),
        (r#""start_time":1.000000000000000000001"#, "source_value"),
        (r#""start_time_dt":0"#, "source_value"),
        (
            r#""start_time":0,"start_time_dt":"1970-01-01T00:00:00.001Z""#,
            "source_time_conflict",
        ),
        (
            r#""start_time_dt":"1970-01-01T00:00:00.000001Z""#,
            "source_time_precision",
        ),
        (
            r#""start_time_dt":"1970-01-01T00:00:00""#,
            "source_time_offset",
        ),
        (
            r#""start_time_dt":"1970-01-01T00:00:00-00:00""#,
            "source_time_offset",
        ),
        (
            r#""start_time_dt":"2016-12-31T23:59:60Z""#,
            "source_time_leap_second",
        ),
        (r#""start_time":9223372036854775807"#, "source_time_range"),
        (
            r#""start_time":0,"duration":9223372036855"#,
            "duration_overflow",
        ),
        (r#""start_time":0,"duration":-1"#, "source_value"),
    ] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,{fields}}}"#);
        refusal(&plan, raw.as_bytes(), &ctx, reason)?;
    }
    Ok(())
}

#[test]
fn temporal_existing_instants_are_compared_semantically_without_rewriting() -> Result<(), Error> {
    let (f, spec) = fixture(false)?;
    let plan = f.compile(&spec)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"start_time":0}"#;
    let mut ctx = context(1);
    ctx["event"]["start"] = json!("1970-01-01T01:00:00+01:00");
    let context_bytes = serde_json::to_vec(&ctx)?;
    let out = plan.project(raw, &context_bytes)?;
    let candidate = out
        .candidate
        .ok_or_else(|| Error::Invalid(format!("unexpected refusal {:?}", out.report)))?;
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, ctx);
    ctx["event"]["start"] = json!("1970-01-01T00:00:00.001Z");
    refusal(&plan, raw, &serde_json::to_vec(&ctx)?, "target_conflict")?;
    refusal(
        &plan,
        br#"{"class_uid":3002,"activity_id":1}"#,
        &serde_json::to_vec(&ctx)?,
        "target_without_source",
    )?;
    ctx["event"] = json!([]);
    refusal(&plan, raw, &serde_json::to_vec(&ctx)?, "representation")?;
    Ok(())
}

#[test]
fn temporal_required_primary_epoch_and_ecs_timestamp_authority_are_enforced() -> Result<(), Error> {
    let (f, spec) = fixture(true)?;
    let plan = f.compile(&spec)?;
    let ctx = context(1);
    let mut expected = ctx.clone();
    expected["@timestamp"] = json!("1970-01-01T00:00:00.000Z");
    candidate(
        &plan,
        &json!({"class_uid":3002,"activity_id":1,"time":0}),
        &ctx,
        &expected,
    )?;
    for fields in [json!({}), json!({"time_dt":"1970-01-01T00:00:00Z"})] {
        let mut source = json!({"class_uid":3002,"activity_id":1});
        for (key, value) in fields
            .as_object()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
        {
            source[key] = value.clone();
        }
        refusal(
            &plan,
            &serde_json::to_vec(&source)?,
            &serde_json::to_vec(&ctx)?,
            "source_value",
        )?;
    }
    Ok(())
}

#[test]
fn temporal_admission_rejects_unrelated_sources_types_and_target_representations()
-> Result<(), Error> {
    let (f, spec) = fixture(false)?;
    let _ = f.compile(&spec)?;
    for (key, value) in [
        ("source_field", "count"),
        ("source_datetime_field", "end_time_dt"),
        ("target_path", "event.duration"),
        ("target_path", "@timestamp.extra"),
        ("target_object", "profiles/flags"),
    ] {
        let mut bad = spec.clone();
        bad["rules"][0][key] = json!(value);
        assert!(f.compile(&bad).is_err(), "{key}={value}");
    }
    for rule in [
        json!({"cardinality":"array"}),
        json!({"cardinality":"scalar","date_encoding":"epoch_millis"}),
    ] {
        fs::write(
            f.0.join("catalogue/raw.ncl"),
            nickel(&json!({"record":"unclassified",
            "schema":{"format_version":1,"fields":{"event.start":rule,DURATION:{"cardinality":"scalar"}}}}))?,
        )?;
        assert!(f.compile(&spec).is_err(), "{rule}");
    }
    Ok(())
}

#[test]
fn temporal_numeric_context_and_complete_candidate_constraints_are_respected() -> Result<(), Error>
{
    let (f, spec) = fixture(false)?;
    let plan = f.compile(&spec)?;
    let source = json!({"class_uid":3002,"activity_id":1,"start_time":0});
    let mut ctx = context(1);
    ctx["event"]["start"] = json!(0);
    candidate(&plan, &source, &ctx, &ctx)?;

    // Normal date accepts exact epoch numbers as well as text. The projection
    // preserves either existing representation, then applies the full schema.
    let fields = json!({"event.start":{"cardinality":"scalar", "allowed_values":["1970-01-01T00:00:00.000Z"]},
        DURATION:{"cardinality":"scalar"}});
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
    let constrained = f.compile(&spec)?;
    let ctx = context(1);
    let mut expected = ctx.clone();
    expected["event"]["start"] = json!("1970-01-01T00:00:00.000Z");
    candidate(&constrained, &source, &ctx, &expected)?;
    refusal(
        &constrained,
        br#"{"class_uid":3002,"activity_id":1,"start_time":1000}"#,
        &serde_json::to_vec(&ctx)?,
        "target_invalid",
    )?;
    Ok(())
}

#[test]
fn temporal_duration_output_keeps_i64_precision_and_existing_numeric_spelling() -> Result<(), Error>
{
    let (f, spec) = fixture(false)?;
    let plan = f.compile(&spec)?;
    let ctx = context(1);
    let mut expected = ctx.clone();
    expected["event"]["ecspect"]["temporal"]["duration_ns"] = json!(9_223_372_036_854_000_000_i64);
    candidate(
        &plan,
        &json!({"class_uid":3002,"activity_id":1,"duration":9_223_372_036_854_i64}),
        &ctx,
        &expected,
    )?;
    let context_bytes = br#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"independent"},"service":{"name":"independent"},"event":{"ecspect":{"temporal":{"duration_ns":1000000e0}}}}"#;
    let out = plan.project(
        br#"{"class_uid":3002,"activity_id":1,"duration":1}"#,
        context_bytes,
    )?;
    let output = out
        .candidate
        .ok_or_else(|| Error::Invalid(format!("unexpected refusal {:?}", out.report)))?;
    assert!(output.contains("1000000e0"));
    Ok(())
}

#[test]
fn temporal_authority_uses_official_ecs_without_a_native_owner() -> Result<(), Error> {
    let (f, spec) = fixture(false)?;
    let _ = f.compile(&spec)?;
    let mut false_owner = spec.clone();
    false_owner["rules"][0]["target_object"] = json!("objects/flags");
    assert!(f.compile(&false_owner).is_err());

    let mut ecs_duration = spec.clone();
    ecs_duration["rules"][1]["target_path"] = json!("event.duration");
    ecs_duration["rules"][1]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture rule".into()))?
        .remove("target_object");
    let fields =
        json!({"event.start":{"cardinality":"scalar"},"event.duration":{"cardinality":"scalar"}});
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
    let plan = f.compile(&ecs_duration)?;
    let ctx = context(1);
    let mut expected = ctx.clone();
    expected["event"]["duration"] = json!(1_000_000);
    // Tests typed ECS authority only; this does not justify an aggregate duration
    // as an activity duration in a maintained semantic binding.
    candidate(
        &plan,
        &json!({"class_uid":3002,"activity_id":1,"duration":1}),
        &ctx,
        &expected,
    )?;
    ecs_duration["rules"][1]["target_object"] = json!("objects/flags");
    assert!(f.compile(&ecs_duration).is_err());
    Ok(())
}

#[test]
fn temporal_authority_requires_a_current_owner_for_native_fields() -> Result<(), Error> {
    let (f, mut spec) = fixture(false)?;
    let native_date = "event.ecspect.temporal.instant";
    spec["rules"][0]["target_path"] = json!(native_date);
    spec["rules"][0]["target_object"] = json!("objects/flags");
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({"name":"temporal",
        "instantiated_as":"temporal","roles":["target"],
        "fields":[{"path":native_date,"type":"date"},{"path":DURATION,"type":"long"}]}))?,
    )?;
    let fields = json!({native_date:{"cardinality":"scalar"},DURATION:{"cardinality":"scalar"}});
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
    let plan = f.compile(&spec)?;
    let ctx = context(1);
    let mut expected = ctx.clone();
    expected["event"]["ecspect"]["temporal"]["instant"] = json!("1970-01-01T00:00:00.000Z");
    candidate(
        &plan,
        &json!({"class_uid":3002,"activity_id":1,"start_time":0}),
        &ctx,
        &expected,
    )?;
    for index in [0, 1] {
        let mut missing = spec.clone();
        missing["rules"][index]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("target_object");
        assert!(
            f.compile(&missing).is_err(),
            "native rule {index} has no owner"
        );
        let mut unknown = spec.clone();
        unknown["rules"][index]["target_object"] = json!("objects/missing");
        assert!(f.compile(&unknown).is_err());
    }
    Ok(())
}
