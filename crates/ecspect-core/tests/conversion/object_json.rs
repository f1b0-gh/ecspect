use super::*;
use ecspect_core::raw_document::RawDocument;

const TARGET: &str = "event.ecspect.original.unmapped_json";

fn schema() -> Value {
    json!({"format_version":1,"fields":{TARGET:{"cardinality":"scalar"}},
        "record_json_text":{"unmapped":{"source":TARGET,"mode":"object_exact"}}})
}
fn set_schema(f: &Fixture, schema: &Value) -> Result<(), Error> {
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"original_event","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},"schema":schema
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":schema
        }))?,
    )?;
    Ok(())
}
fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"original_event","instantiated_as":"original","roles":["target"],
            "fields":[{"path":TARGET,"type":"match_only_text"}]
        }))?,
    )?;
    set_schema(&f, &schema())?;
    let mut spec = f.spec()?;
    spec["id"] = json!("ocsf.authentication.unmapped");
    spec["rules"] = json!([{"operation":"object_to_json_text","source_field":"unmapped",
        "target_path":TARGET,"target_object":"objects/flags",
        "meaning":"Preserve the source unmapped object exactly; its properties remain unnormalized"}]);
    Ok((f, spec))
}
fn target(candidate: &str) -> Result<String, Error> {
    let document = RawDocument::parse(candidate.as_bytes())?;
    document
        .root()
        .get("event")
        .and_then(|v| v.get("ecspect"))
        .and_then(|v| v.get("original"))
        .and_then(|v| v.get("unmapped_json"))
        .and_then(|v| v.string())
        .map(str::to_owned)
        .ok_or_else(|| Error::Invalid("missing projected JSON object text".into()))
}

// Catches numeric rounding, dotted-key expansion and array occurrence merging.
#[test]
fn object_json_preserves_exact_values_and_absence_in_all_routes() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let ctx = serde_json::to_vec(&context(activity))?;
        for (object, expected) in [
            ("{}", "{}"),
            (
                r#"{"z":1e400,"a.b":[{"n":9007199254740993},{"n":9007199254740992.1},null,null],"a":{"b":false},"slash/":"é\n"}"#,
                r#"{"a":{"b":false},"a.b":[{"n":9007199254740993},{"n":9007199254740992.1},null,null],"slash/":"é\n","z":1e400}"#,
            ),
        ] {
            let raw =
                format!(r#"{{"class_uid":3002,"activity_id":{activity},"unmapped":{object}}}"#);
            let result = plan.project(raw.as_bytes(), &ctx)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            assert_eq!(target(candidate)?, expected);
            assert_eq!(result.original, raw.as_bytes());
            assert_eq!(result.context, ctx);
            assert!(result.report.refusal.is_none());
            assert!(!result.report.complete_source_conversion);
            assert!(result.report.unconverted_source_attributes.is_empty());
        }
        let raw = format!(r#"{{"class_uid":3002,"activity_id":{activity}}}"#);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert_eq!(
            serde_json::from_str::<Value>(
                result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid("absent candidate".into()))?
            )?,
            context(activity)
        );
        assert_eq!(
            serde_json::to_value(result.report.rules[0].effect)?,
            "absent"
        );
    }
    Ok(())
}

// Catches accepting nonobjects, conflicting target data, or a fabricated source.
#[test]
fn object_json_refuses_bad_values_and_preserves_equivalent_target_text() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    for value in ["null", "[]", "[{}]", "1", "true", r#""{}""#] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"unmapped":{value}}}"#);
        let result = plan.project(raw.as_bytes(), &base)?;
        assert!(result.candidate.is_none(), "{value}");
        assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
        assert_eq!(result.original, raw.as_bytes());
    }
    let raw =
        br#"{"class_uid":3002,"activity_id":1,"unmapped":{"n":9007199254740993,"a.b":[1,null,1]}}"#;
    for (value, accepted) in [
        (
            json!(r#"{ "n":9007199254740993.0, "a.b":[1.0,null,1e0] }"#),
            true,
        ),
        (json!(r#"{"n":9007199254740992,"a.b":[1,null,1]}"#), false),
        (
            json!(r#"{"n":9007199254740993,"a":{"b":[1,null,1]}}"#),
            false,
        ),
        (json!(r#"{"n":9007199254740993,"a.b":[null,1,1]}"#), false),
        (
            json!(r#"{"n":9007199254740993,"a.b":[1,null,1],"n":9007199254740993}"#),
            false,
        ),
        (json!("[1]"), false),
        (json!("null"), false),
        (json!("{"), false),
        (json!(null), false),
        (json!({}), false),
    ] {
        let mut ctx = context(1);
        ctx["event"]["ecspect"]["original"]["unmapped_json"] = value.clone();
        let bytes = serde_json::to_vec(&ctx)?;
        let result = plan.project(raw, &bytes)?;
        assert_eq!(
            result.candidate.is_some(),
            accepted,
            "{value}: {:?}",
            result.report
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
        if let Some(candidate) = result.candidate {
            assert_eq!(serde_json::from_str::<Value>(&candidate)?, ctx);
            assert_eq!(
                serde_json::to_value(result.report.rules[0].effect)?,
                "already_present"
            );
        } else {
            assert!(result.report.refusal.is_some());
        }
    }
    let mut ctx = context(1);
    ctx["event"]["ecspect"]["original"]["unmapped_json"] = json!("{}");
    let bytes = serde_json::to_vec(&ctx)?;
    let result = plan.project(br#"{"class_uid":3002,"activity_id":1}"#, &bytes)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "target_without_source"
    );
    Ok(())
}

// A decoder mode alone is insufficient if it only applies under a condition.
#[test]
fn object_json_requires_unconditional_exact_object_validation() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    let mut weak = schema();
    weak["record_json_text"] = json!({});
    set_schema(&f, &weak)?;
    assert!(f.compile(&spec).is_err());
    weak = schema();
    weak["record_json_text"]["unmapped"]["mode"] = json!("syntax");
    set_schema(&f, &weak)?;
    assert!(f.compile(&spec).is_err());
    // The profile covers the native field, but only the event's selected
    // variant checks its encoded JSON: this must not count as unconditional.
    let mut plain = schema();
    plain["record_json_text"] = json!({});
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"original_event","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},"schema":plain
        }))?,
    )?;
    let conditional = json!({"format_version":1,
        "fields":{"user.name":{"required":true,"cardinality":"scalar"},"service.name":{"required":true,"cardinality":"scalar"},"event.action":{"cardinality":"scalar"}},
        "variant":{"field":"event.action","required":false,"cases":{"selected":{"fields":{TARGET:{"cardinality":"scalar"}}}}},
        "record_json_text":{"unmapped":{"source":TARGET,"mode":"object_exact"}}});
    let auth = json!({"class":"authentication","domain":"identity","compatible_event_category":["authentication"],
        "activities":[{"name":"logon"},{"name":"ticket_request"},{"name":"ticket_renewal"},{"name":"preauth"},{"name":"account_switch"}],"schema":conditional});
    fs::write(f.0.join("catalogue/auth.ncl"), nickel(&auth)?)?;
    match f.compile(&spec) {
        Err(Error::Invalid(message)) => {
            assert!(
                message.contains("requires unconditional exact validation"),
                "{message}"
            )
        }
        _ => {
            return Err(Error::Invalid(
                "conditional strict check was not refused at coverage admission".into(),
            ));
        }
    }
    set_schema(&f, &schema())?;
    for source in ["raw_data_size", "raw_data", "is_mfa", "observables"] {
        let mut bad = spec.clone();
        bad["rules"][0]["source_field"] = json!(source);
        assert!(f.compile(&bad).is_err(), "{source}");
    }
    Ok(())
}

// Escaping the compact JSON as a string must be budgeted before building output.
#[test]
fn object_json_output_growth_is_an_atomic_refusal() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    for (count, accepted) in [(200_000, true), (400_000, false)] {
        let raw = format!(
            r#"{{"class_uid":3002,"activity_id":1,"unmapped":{{"quoted":"{}"}}}}"#,
            r#"\""#.repeat(count)
        );
        assert!(raw.len() < 1_048_576);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert_eq!(result.candidate.is_some(), accepted, "{:?}", result.report);
        assert_eq!(result.original, raw.as_bytes());
        assert_eq!(result.context, ctx);
        if !accepted {
            assert_eq!(serde_json::to_value(result.report.refusal)?, "output_limit");
            assert!(result.report.candidate_sha256.is_none());
        }
    }
    Ok(())
}

#[test]
fn object_json_accepts_the_exact_final_document_byte_limit() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    // Literal framing of the canonical result, independent of the serializer.
    let prefix = r#"{"event":{"ecspect":{"original":{"unmapped_json":"{\"v\":\""#;
    let suffix = r#"\"}"}}}}"#;
    let count = 1_048_576 - prefix.len() - suffix.len();
    for (length, accepted) in [(count, true), (count + 1, false)] {
        let raw = format!(
            r#"{{"class_uid":3002,"activity_id":0,"unmapped":{{"v":"{}"}}}}"#,
            "a".repeat(length)
        );
        assert!(raw.len() < 1_048_576);
        let result = plan.project(raw.as_bytes(), b"{}")?;
        assert_eq!(result.candidate.is_some(), accepted, "{:?}", result.report);
        if let Some(candidate) = result.candidate {
            assert_eq!(candidate, format!("{prefix}{}{suffix}", "a".repeat(length)));
            assert_eq!(candidate.len(), 1_048_576);
        } else {
            assert_eq!(serde_json::to_value(result.report.refusal)?, "output_limit");
        }
    }
    Ok(())
}

#[test]
fn object_json_requires_current_text_owner_and_scalar_strict_routes() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for field in [
        json!({"path":TARGET,"type":"keyword"}),
        json!({"path":TARGET,"type":"match_only_text","deprecated":true}),
    ] {
        fs::write(
            f.0.join("catalogue/object.ncl"),
            nickel(&json!({
                "name":"original_event","instantiated_as":"original","roles":["target"],"fields":[field]
            }))?,
        )?;
        assert!(f.compile(&spec).is_err());
    }
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"original_event","instantiated_as":"original","roles":["target"],
            "fields":[{"path":TARGET,"type":"match_only_text"}]
        }))?,
    )?;
    let mut array = schema();
    array["fields"][TARGET]["cardinality"] = json!("array");
    set_schema(&f, &array)?;
    assert!(f.compile(&spec).is_err());
    Ok(())
}
