//! Composition must combine compatible leaf cardinalities without weakening constraints.
use super::*;

fn fixture(base: Value, profile: Value) -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["rules"] = json!([{"operation":"paired_timestamp_millis",
        "source_field":"start_time","source_datetime_field":"start_time_dt",
        "target_path":"event.start","meaning":"Synthetic composed scalar admission."}]);
    for (file, class, activities) in [
        (
            "auth.ncl",
            "authentication",
            vec![
                "logon",
                "ticket_request",
                "ticket_renewal",
                "preauth",
                "account_switch",
            ],
        ),
        ("session.ncl", "session", vec!["end"]),
    ] {
        fs::write(
            f.0.join("catalogue").join(file),
            nickel(&json!({
                "class":class,"domain":"identity","compatible_event_category":["authentication"],
                "activities":activities.iter().map(|name|json!({"name":name})).collect::<Vec<_>>(),
                "schema":base
            }))?,
        )?;
    }
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"flags","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},"schema":profile
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified",
            "schema":{"format_version":1,"fields":{"event.start":{"cardinality":"scalar"}}}
        }))?,
    )?;
    Ok((f, spec))
}

fn field(shape: Value) -> Value {
    json!({"format_version":1,"fields":{"event.start":shape}})
}

#[test]
fn temporal_composition_scalar_and_permissive_leaf_project_in_both_orders() -> Result<(), Error> {
    for (base, profile) in [
        (json!({}), json!({"cardinality":"scalar"})),
        (json!({"cardinality":"scalar"}), json!({})),
    ] {
        let (f, spec) = fixture(field(base), field(profile))?;
        let plan = f.compile(&spec)?;
        let raw = br#"{"class_uid":3002,"activity_id":1,"start_time":0}"#;
        let ctx = serde_json::to_vec(&context(1))?;
        let result = plan.project(raw, &ctx)?;
        let output = result
            .candidate
            .ok_or_else(|| Error::Invalid(format!("unexpected refusal: {:?}", result.report)))?;
        let mut expected = context(1);
        expected["event"]["start"] = json!("1970-01-01T00:00:00.000Z");
        assert_eq!(serde_json::from_str::<Value>(&output)?, expected);
        assert_eq!(result.original, raw);
        assert_eq!(result.context, ctx);
        assert!(!result.report.complete_source_conversion);
    }
    Ok(())
}

#[test]
fn temporal_composition_permissive_leaves_do_not_prove_scalar() -> Result<(), Error> {
    let (f, spec) = fixture(field(json!({})), field(json!({})))?;
    assert!(f.compile(&spec).is_err());
    Ok(())
}

#[test]
fn temporal_composition_scalar_does_not_override_array_or_date_encoding() -> Result<(), Error> {
    for incompatible in [
        json!({"cardinality":"array"}),
        json!({"cardinality":"scalar","date_encoding":"epoch_millis"}),
    ] {
        for (base, profile) in [
            (incompatible.clone(), json!({"cardinality":"scalar"})),
            (json!({"cardinality":"scalar"}), incompatible),
        ] {
            let (f, spec) = fixture(field(base), field(profile))?;
            assert!(f.compile(&spec).is_err());
        }
    }
    Ok(())
}

#[test]
fn temporal_composition_permissive_leaf_retains_value_constraints() -> Result<(), Error> {
    let (f, spec) = fixture(
        field(json!({"allowed_values":["1970-01-01T00:00:00.000Z"]})),
        field(json!({"cardinality":"scalar"})),
    )?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    let accepted = plan.project(
        br#"{"class_uid":3002,"activity_id":1,"start_time":0}"#,
        &ctx,
    )?;
    assert!(accepted.candidate.is_some());
    let rejected = plan.project(
        br#"{"class_uid":3002,"activity_id":1,"start_time":1}"#,
        &ctx,
    )?;
    assert!(rejected.candidate.is_none());
    assert!(rejected.report.candidate_sha256.is_none());
    assert_eq!(rejected.context, ctx);
    Ok(())
}

#[test]
fn temporal_composition_does_not_infer_scalar_parent_from_flat_leaf() -> Result<(), Error> {
    for shape in [
        json!({"cardinality":"scalar_or_array"}),
        json!({"cardinality":"array"}),
    ] {
        let mut base = field(json!({}));
        base["fields"] = json!({"event":shape});
        let (f, spec) = fixture(base, field(json!({"cardinality":"scalar"})))?;
        assert!(f.compile(&spec).is_err());
    }
    Ok(())
}
