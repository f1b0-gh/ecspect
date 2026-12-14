use super::*;
use ecspect_core::raw_document::RawDocument;

const TARGET: &str = "event.ecspect.aggregation.count";

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let fields = json!({TARGET:{"cardinality":"scalar","minimum":0}});
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"aggregation","instantiated_as":"aggregation","roles":["target"],
            "fields":[{"path":TARGET,"type":"long"}]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"aggregation","classes":["authentication","session"],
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
    spec["id"] = json!("ocsf.authentication.count");
    spec["rules"] = json!([{"operation":"identity_nonnegative_integer","source_field":"count",
        "target_path":TARGET,"target_object":"objects/flags",
        "meaning":"Source-reported number of events aggregated into this record; no time window inferred"}]);
    Ok((f, spec))
}

#[test]
fn count_preserves_exact_tokens_without_inventing_a_time_window() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        for token in [
            "0",
            "-0",
            "1",
            "1e3",
            "1000.000",
            "9007199254740993",
            "9223372036854775807",
        ] {
            let raw = format!(r#"{{"class_uid":3002,"activity_id":{activity},"count":{token}}}"#);
            let ctx = serde_json::to_vec(&context(activity))?;
            let result = plan.project(raw.as_bytes(), &ctx)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            let parsed = RawDocument::parse(candidate.as_bytes())?;
            let count = parsed
                .root()
                .get("event")
                .and_then(|v| v.get("ecspect"))
                .and_then(|v| v.get("aggregation"))
                .and_then(|v| v.get("count"));
            assert_eq!(count.and_then(|v| v.number_token()), Some(token));
            let mut expected = context(activity);
            expected["event"]["ecspect"]["aggregation"]["count"] = serde_json::from_str(token)?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw.as_bytes());
            assert_eq!(result.context, ctx);
            assert_eq!(serde_json::to_value(result.report.rules[0].effect)?, "copy");
            assert!(!result.report.complete_source_conversion);
        }
    }
    Ok(())
}

#[test]
fn count_absence_is_not_one_and_invalid_values_refuse_atomically() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    let result = plan.project(br#"{"class_uid":3002,"activity_id":1}"#, &ctx)?;
    assert_eq!(
        serde_json::from_str::<Value>(
            result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("missing candidate".into()))?
        )?,
        context(1)
    );
    assert_eq!(
        serde_json::to_value(result.report.rules[0].effect)?,
        "absent"
    );
    for token in [
        "null",
        "true",
        "\"1\"",
        "[]",
        "{}",
        "-1",
        "0.5",
        "1.00000000000000001",
        "9223372036854775808",
        "9223372036854775807.0000000000000001",
        "18446744073709551615",
        "1e400",
    ] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"count":{token}}}"#);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert!(result.candidate.is_none(), "{token}");
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "source_value",
            "{token}"
        );
        assert_eq!(result.report.refused_rule, Some(0));
        assert_eq!(result.original, raw.as_bytes());
        assert_eq!(result.context, ctx);
    }
    Ok(())
}

#[test]
fn count_conflicts_and_missing_source_preserve_the_independent_context() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = br#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"independent"},"service":{"name":"independent"},"event":{"kind":"event","category":["authentication"],"type":["start"],"action":"logon","ecspect":{"aggregation":{"count":1000.00}}}}"#;
    let result = plan.project(br#"{"class_uid":3002,"activity_id":1,"count":1e3}"#, ctx)?;
    let candidate = result
        .candidate
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    assert_eq!(
        serde_json::from_str::<Value>(&candidate)?,
        serde_json::from_slice::<Value>(ctx)?
    );
    let parsed = RawDocument::parse(candidate.as_bytes())?;
    let token = parsed
        .root()
        .get("event")
        .and_then(|v| v.get("ecspect"))
        .and_then(|v| v.get("aggregation"))
        .and_then(|v| v.get("count"));
    assert_eq!(token.and_then(|v| v.number_token()), Some("1000.00"));
    assert_eq!(
        serde_json::to_value(result.report.rules[0].effect)?,
        "already_present"
    );
    for (raw, reason) in [
        (
            br#"{"class_uid":3002,"activity_id":1,"count":1001}"#.as_slice(),
            "target_conflict",
        ),
        (
            br#"{"class_uid":3002,"activity_id":1}"#.as_slice(),
            "target_without_source",
        ),
    ] {
        let result = plan.project(raw, ctx)?;
        assert!(result.candidate.is_none());
        assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
        assert_eq!(result.context, ctx);
    }
    let invalid_context =
        plan.project(br#"{"class_uid":3002,"activity_id":1,"count":1}"#, b"{}")?;
    assert!(invalid_context.candidate.is_none());
    assert_eq!(
        serde_json::to_value(invalid_context.report.refusal)?,
        "target_invalid"
    );
    Ok(())
}

#[test]
fn count_admission_requires_unenumerated_integer_source_and_current_long_owner() -> Result<(), Error>
{
    let (f, mut spec) = fixture()?;
    f.compile(&spec)?;
    spec["rules"][0]["source_field"] = json!("raw_data_size");
    f.compile(&spec)?;
    for field in ["is_mfa", "status_id", "raw_data", "no_such_field"] {
        spec["rules"][0]["source_field"] = json!(field);
        assert!(f.compile(&spec).is_err(), "{field}");
    }
    spec["rules"][0]["source_field"] = json!("count");
    for field in [
        json!({"path":TARGET,"type":"double"}),
        json!({"path":TARGET,"type":"keyword"}),
        json!({"path":TARGET,"type":"long","deprecated":true}),
    ] {
        fs::write(
            f.0.join("catalogue/object.ncl"),
            nickel(
                &json!({"name":"aggregation","instantiated_as":"aggregation","roles":["target"],"fields":[field]}),
            )?,
        )?;
        assert!(f.compile(&spec).is_err(), "{field}");
    }
    Ok(())
}
