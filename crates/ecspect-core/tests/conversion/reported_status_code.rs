use super::*;

const TARGET: &str = "event.ecspect.result.status_code";
const SECOND: &str = "event.ecspect.result.source_text";

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let fields = json!({TARGET:{"cardinality":"scalar"}, SECOND:{"cardinality":"scalar"}});
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"result","instantiated_as":"result","roles":["target"],
            "fields":[{"path":TARGET,"type":"keyword"},{"path":SECOND,"type":"keyword"}]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"result","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},
            "schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    spec["id"] = json!("ocsf.authentication.reported_status_code");
    spec["rules"] = json!([{"operation":"identity_string","source_field":"status_code",
        "target_path":TARGET,"target_object":"objects/flags",
        "meaning":"Preserve the exact reported source status code; no outcome, error or protocol inferred"}]);
    Ok((f, spec))
}

#[test]
fn string_preserves_text_all_routes_and_does_not_infer_outcome() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        for text in ["", "0", "00403", "0x18", "AccessDenied", "réussi ✓", " 0 "] {
            let raw = serde_json::to_vec(
                &json!({"class_uid":3002,"activity_id":activity,"status_code":text}),
            )?;
            let mut ctx = context(activity);
            ctx["event"]["duration"] = json!(9007199254740993u64);
            let ctx_bytes = serde_json::to_vec(&ctx)?;
            let result = plan.project(&raw, &ctx_bytes)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            let mut expected = ctx;
            expected["event"]["ecspect"]["result"]["status_code"] = json!(text);
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, ctx_bytes);
            assert!(!result.report.complete_source_conversion);
            assert_eq!(serde_json::to_value(result.report.rules[0].effect)?, "copy");
            let again = plan.project(&raw, candidate.as_bytes())?;
            assert_eq!(again.candidate.as_deref(), Some(candidate));
            assert_eq!(
                serde_json::to_value(again.report.rules[0].effect)?,
                "already_present"
            );
        }
    }
    let raw = br#"{"class_uid":3002,"activity_id":1,"status_code":"\u0030\u0030"}"#;
    let escaped_context = serde_json::to_vec(&context(1))?;
    let result = plan.project(raw, &escaped_context)?;
    let candidate = result
        .candidate
        .ok_or_else(|| Error::Invalid("missing escaped-string candidate".into()))?;
    assert_eq!(
        serde_json::from_str::<Value>(&candidate)?["event"]["ecspect"]["result"]["status_code"],
        "00"
    );
    assert_eq!(result.original, raw);
    assert_eq!(result.context, escaped_context);
    Ok(())
}

#[test]
fn string_absence_and_non_text_values_have_distinct_atomic_results() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    let absent = plan.project(br#"{"class_uid":3002,"activity_id":1}"#, &ctx)?;
    assert_eq!(
        serde_json::from_str::<Value>(
            absent
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("missing absent candidate".into()))?
        )?,
        context(1)
    );
    assert_eq!(
        serde_json::to_value(absent.report.rules[0].effect)?,
        "absent"
    );
    for token in [
        "null", "true", "false", "0", "403", "1e400", "[]", "[\"0\"]", "{}",
    ] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"status_code":{token}}}"#);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert!(result.candidate.is_none(), "{token}");
        assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
        assert_eq!(result.original, raw.as_bytes());
        assert_eq!(result.context, ctx);
    }
    Ok(())
}

#[test]
fn string_target_conflicts_do_not_replace_or_invent_source_values() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let mut ctx = context(1);
    ctx["event"]["ecspect"]["result"]["status_code"] = json!("0");
    let ctx = serde_json::to_vec(&ctx)?;
    for (raw, refusal) in [
        (
            br#"{"class_uid":3002,"activity_id":1,"status_code":"00"}"#.as_slice(),
            "target_conflict",
        ),
        (
            br#"{"class_uid":3002,"activity_id":1}"#.as_slice(),
            "target_without_source",
        ),
    ] {
        let result = plan.project(raw, &ctx)?;
        assert!(result.candidate.is_none());
        assert_eq!(serde_json::to_value(result.report.refusal)?, refusal);
        assert_eq!(result.context, ctx);
    }
    let equivalent = plan.project(
        br#"{"class_uid":3002,"activity_id":1,"status_code":"\u0030"}"#,
        &ctx,
    )?;
    assert_eq!(
        equivalent.candidate.as_deref(),
        Some(std::str::from_utf8(&ctx).map_err(|e| Error::Invalid(e.to_string()))?)
    );
    Ok(())
}

#[test]
fn string_admission_requires_scalar_string_source_and_current_keyword_owner() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    f.compile(&spec)?;
    for source in [
        "is_mfa",
        "status_id",
        "count",
        "raw_data_hash",
        "unknown_field",
    ] {
        spec["rules"][0]["source_field"] = json!(source);
        assert!(f.compile(&spec).is_err(), "{source}");
    }
    spec["rules"][0]["source_field"] = json!("status_code");
    for field in [
        json!({"path":TARGET,"type":"long"}),
        json!({"path":TARGET,"type":"keyword","deprecated":true}),
    ] {
        fs::write(
            f.0.join("catalogue/object.ncl"),
            nickel(
                &json!({"name":"result","instantiated_as":"result","roles":["target"],"fields":[field]}),
            )?,
        )?;
        assert!(f.compile(&spec).is_err(), "{field}");
    }
    Ok(())
}

#[test]
fn string_routes_reject_array_leaves_and_implicit_array_parents() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for fields in [
        json!({TARGET:{"cardinality":"array"}}),
        json!({"event.ecspect.result":{"cardinality":"array","fields":{"status_code":{"cardinality":"scalar"}}}}),
    ] {
        fs::write(
            f.0.join("catalogue/raw.ncl"),
            nickel(
                &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}),
            )?,
        )?;
        assert!(f.compile(&spec).is_err(), "{fields}");
    }
    Ok(())
}

#[test]
fn string_late_failure_never_publishes_earlier_projected_fields() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let mut later = spec["rules"][0].clone();
    later["source_field"] = json!("raw_data");
    later["target_path"] = json!(SECOND);
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("missing rules".into()))?
        .push(later);
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"status_code":"0","raw_data":false}"#;
    let result = plan.project(raw, &ctx)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
    assert_eq!(result.original, raw);
    assert_eq!(result.context, ctx);
    Ok(())
}

#[test]
fn string_required_source_is_not_treated_as_optional() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    spec["id"] = json!("ocsf.ntp_activity.version_text");
    spec["source"]["class"] = json!("ntp_activity");
    spec["source"]["class_uid"] = json!(4013);
    spec["rules"][0]["source_field"] = json!("version");
    spec["rules"][0]["target_path"] = json!(SECOND);
    spec["rules"][0]["meaning"] =
        json!("Preserve the required protocol version in this isolated string-operation fixture");
    let plan = f.compile(&spec)?;
    let present = plan.project(
        br#"{"class_uid":4013,"activity_id":0,"version":"04"}"#,
        b"{}",
    )?;
    assert_eq!(
        serde_json::from_str::<Value>(
            present
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("missing required string candidate".into()))?
        )?,
        json!({"event":{"ecspect":{"result":{"source_text":"04"}}}})
    );
    for raw in [
        br#"{"class_uid":4013,"activity_id":0}"#.as_slice(),
        br#"{"class_uid":4013,"activity_id":0,"version":null}"#.as_slice(),
    ] {
        let result = plan.project(raw, b"{}")?;
        assert!(result.candidate.is_none());
        assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
        assert_eq!(result.original, raw);
    }
    Ok(())
}

#[test]
fn string_source_declared_as_array_refuses_at_admission() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    spec["id"] = json!("ocsf.authorize_session.string_admission_fixture");
    spec["source"]["class"] = json!("authorize_session");
    spec["source"]["class_uid"] = json!(3003);
    // These explicit routes exercise source admission, not maintained business mappings.
    spec["routes"] = json!([
        {"source_activities":[1,2,3],"target":{"kind":"event","definition":"events/auth",
            "activity":"logon","profiles":["profiles/flags"]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
    ]);
    f.compile(&spec)?;
    spec["rules"][0]["source_field"] = json!("privileges");
    match f.compile(&spec) {
        Err(error) => assert!(
            error
                .to_string()
                .contains("declared OCSF string cardinality"),
            "unexpected admission failure: {error}"
        ),
        Ok(_) => {
            return Err(Error::Invalid(
                "array-declared string source was admitted".into(),
            ));
        }
    }
    Ok(())
}
