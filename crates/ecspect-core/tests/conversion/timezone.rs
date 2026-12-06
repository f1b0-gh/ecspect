use super::*;

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["rules"] = json!([{
        "operation":"timezone_offset_minutes", "source_field":"timezone_offset",
        "target_path":"event.timezone",
        "meaning":"Explicit reported offset in minutes; no geographical zone inferred."
    }]);
    schema(&f, json!({"cardinality":"scalar"}))?;
    Ok((f, spec))
}

fn schema(f: &Fixture, field: Value) -> Result<(), Error> {
    let fields = json!({"event.timezone":field});
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"flags", "classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},
            "schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified", "schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    Ok(())
}

#[test]
fn timezone_maps_known_offsets_and_preserves_absence_on_all_routes() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let ctx = context(activity);
        for (minutes, text) in [
            (0, "+00:00"),
            (-1, "-00:01"),
            (345, "+05:45"),
            (-210, "-03:30"),
            (1080, "+18:00"),
            (-1080, "-18:00"),
        ] {
            let raw = json!({"class_uid":3002,"activity_id":activity,"timezone_offset":minutes});
            let mut expected = ctx.clone();
            expected["event"]["timezone"] = json!(text);
            temporal::candidate(&plan, &raw, &ctx, &expected)?;
        }
        temporal::candidate(
            &plan,
            &json!({"class_uid":3002,"activity_id":activity}),
            &ctx,
            &ctx,
        )?;
    }
    Ok(())
}

#[test]
fn timezone_preserves_exact_source_numbers_and_refuses_invalid_values() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    for token in ["345.00", "3.45e2", "345000e-3"] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"timezone_offset":{token}}}"#);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert_eq!(result.original, raw.as_bytes());
        let candidate = result
            .candidate
            .ok_or_else(|| Error::Invalid("timezone refused".into()))?;
        assert_eq!(
            serde_json::from_str::<Value>(&candidate)?["event"]["timezone"],
            "+05:45"
        );
    }
    for token in [
        "null",
        "true",
        "[]",
        "{}",
        "\"60\"",
        "0.0000000000000000000001",
        "1081",
        "-1081",
        "1e1000",
    ] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"timezone_offset":{token}}}"#);
        temporal::refusal(&plan, raw.as_bytes(), &ctx, "source_value")?;
    }
    Ok(())
}

#[test]
fn timezone_conflicts_refuse_without_claiming_iana_equivalence() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"timezone_offset":60}"#;
    for zone in [
        json!("Europe/Paris"),
        json!("+02:00"),
        json!("UTC"),
        json!(null),
        json!(["+01:00"]),
    ] {
        let mut ctx = context(1);
        ctx["event"]["timezone"] = zone;
        temporal::refusal(&plan, raw, &serde_json::to_vec(&ctx)?, "target_conflict")?;
    }
    let mut ctx = context(1);
    ctx["event"]["timezone"] = json!("+01:00");
    temporal::refusal(
        &plan,
        br#"{"class_uid":3002,"activity_id":1}"#,
        &serde_json::to_vec(&ctx)?,
        "target_without_source",
    )?;
    Ok(())
}

#[test]
fn timezone_requires_its_pinned_source_and_official_ecs_destination() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for (key, value) in [
        ("source_field", json!("activity_id")),
        ("source_field", json!("duration")),
        ("target_path", json!("event.action")),
        ("target_path", json!("event.ecspect.timezone")),
        ("target_object", json!("objects/flags")),
    ] {
        let mut invalid = spec.clone();
        invalid["rules"][0][key] = value;
        assert!(f.compile(&invalid).is_err(), "accepted {key}");
    }
    Ok(())
}

#[test]
fn timezone_rejects_target_schemas_that_exclude_part_of_its_domain() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for field in [
        json!({"cardinality":"array"}),
        json!({"cardinality":"scalar","allowed_values":["+00:00"]}),
    ] {
        schema(&f, field)?;
        let error = f
            .compile(&spec)
            .err()
            .ok_or_else(|| Error::Invalid("accepted restricted timezone schema".into()))?;
        assert!(
            error.to_string().contains("timezone target excludes"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn timezone_refusal_discards_preceding_staged_timestamp() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let timezone = spec["rules"][0].clone();
    spec["rules"] = json!([
        {"operation":"paired_timestamp_millis", "source_field":"time",
         "source_datetime_field":"time_dt", "target_path":"@timestamp",
         "meaning":"Explicit source instant independent of the reported offset."},
        timezone
    ]);
    for file in ["catalogue/flags.ncl", "catalogue/raw.ncl"] {
        let mut definition = ecspect_core::evaluate(&f.0.join(file), None)?;
        definition["schema"]["fields"]["@timestamp"] = json!({"cardinality":"scalar"});
        fs::write(f.0.join(file), nickel(&definition)?)?;
    }
    let plan = f.compile(&spec)?;
    let mut ctx = context(1);
    ctx["event"]["timezone"] = json!("-00:00");
    let raw = br#"{"class_uid":3002,"activity_id":1,"time":0,"timezone_offset":0}"#;
    temporal::refusal(&plan, raw, &serde_json::to_vec(&ctx)?, "target_conflict")?;
    ctx["event"]["timezone"] = json!("+00:00");
    let mut expected = ctx.clone();
    expected["@timestamp"] = json!("1970-01-01T00:00:00.000Z");
    temporal::candidate(&plan, &serde_json::from_slice(raw)?, &ctx, &expected)?;
    Ok(())
}
