use super::*;
use ecspect_core::raw_document::RawDocument;

const NUMBER: &str = "event.ecspect.security_control.confidence_score";
const DECIMAL: &str = "event.ecspect.security_control.confidence_score_decimal";

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let fields = json!({NUMBER:{"cardinality":"scalar"},DECIMAL:{"cardinality":"scalar","lexical":"integer_decimal"}});
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"security_control","instantiated_as":"security_control","roles":["target"],
            "fields":[{"path":NUMBER,"type":"long"},{"path":DECIMAL,"type":"keyword"}]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"confidence","classes":["authentication","session"],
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
    spec["id"] = json!("ocsf.authentication.confidence_score");
    spec["rules"] = json!([{"operation":"signed_integer_or_decimal","source_field":"confidence_score",
        "target_path":NUMBER,"target_decimal_path":DECIMAL,"target_object":"objects/flags",
        "max_decimal_bytes":64,"meaning":"Source-scale signed confidence; no probability or risk inferred"}]);
    Ok((f, spec))
}

#[test]
fn signed_score_preserves_value_and_chooses_one_exact_representation() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 99] {
        let ctx = serde_json::to_vec(&context(activity))?;
        for (token, text) in [
            ("-12345", None),
            ("12345", None),
            ("-0e999999999999999999999", None),
            ("1e3", None),
            ("1000.000", None),
            ("9007199254740993", None),
            ("9223372036854775807", None),
            ("-9223372036854775808", None),
            ("9223372036854775808", Some("9223372036854775808")),
            ("-9223372036854775809", Some("-9223372036854775809")),
            ("9.2233720368547758080e18", Some("9223372036854775808")),
            ("-1e20", Some("-100000000000000000000")),
        ] {
            let raw = format!(
                r#"{{"class_uid":3002,"activity_id":{activity},"confidence_score":{token}}}"#
            );
            let result = plan.project(raw.as_bytes(), &ctx)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{token}: {:?}", result.report)))?;
            let parsed = RawDocument::parse(candidate.as_bytes())?;
            let owner = parsed
                .root()
                .get("event")
                .and_then(|n| n.get("ecspect"))
                .and_then(|n| n.get("security_control"))
                .ok_or_else(|| Error::Invalid("owner absent".into()))?;
            if let Some(text) = text {
                assert_eq!(
                    owner
                        .get("confidence_score_decimal")
                        .and_then(|n| n.string()),
                    Some(text)
                );
                assert!(owner.get("confidence_score").is_none());
            } else {
                assert_eq!(
                    owner.get("confidence_score").and_then(|n| n.number_token()),
                    Some(token)
                );
                assert!(owner.get("confidence_score_decimal").is_none());
            }
            assert_eq!(result.original, raw.as_bytes());
            assert_eq!(result.context, ctx);
            assert!(!result.report.complete_source_conversion);
            let replay = plan.project(raw.as_bytes(), candidate.as_bytes())?;
            assert_eq!(replay.candidate.as_deref(), Some(candidate));
        }
        let raw = format!(r#"{{"class_uid":3002,"activity_id":{activity}}}"#);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert_eq!(
            serde_json::from_str::<Value>(
                &result
                    .candidate
                    .ok_or_else(|| Error::Invalid("absent score refused".into()))?
            )?,
            context(activity)
        );
    }
    Ok(())
}

#[test]
fn signed_score_refuses_lossy_values_expansion_and_conflicting_branches() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    for (token, reason) in [
        ("null", "source_value"),
        ("true", "source_value"),
        ("\"123\"", "source_value"),
        ("[]", "source_value"),
        ("{}", "source_value"),
        ("-0.5", "source_value"),
        ("9223372036854775807.0000000000000001", "source_value"),
        ("1e-99999999999999999999999", "source_value"),
        ("1e64", "output_limit"),
        ("-1e63", "output_limit"),
        ("1e99999999999999999999999", "output_limit"),
    ] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"confidence_score":{token}}}"#);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert!(result.candidate.is_none(), "{token}");
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            reason,
            "{token}"
        );
        assert_eq!(result.original, raw.as_bytes());
        assert_eq!(result.context, ctx);
    }
    for (score, supplied, reason) in [
        (
            Some("12"),
            json!({"confidence_score_decimal":"12"}),
            "target_conflict",
        ),
        (
            Some("12"),
            json!({"confidence_score":13}),
            "target_conflict",
        ),
        (
            Some("12"),
            json!({"confidence_score":12,"confidence_score_decimal":"12"}),
            "target_conflict",
        ),
        (
            Some("9223372036854775808"),
            json!({"confidence_score":12}),
            "target_conflict",
        ),
        (
            Some("9223372036854775808"),
            json!({"confidence_score_decimal":"09223372036854775808"}),
            "target_conflict",
        ),
        (
            None,
            json!({"confidence_score":12}),
            "target_without_source",
        ),
        (
            None,
            json!({"confidence_score_decimal":"12"}),
            "target_without_source",
        ),
    ] {
        let mut ctx = context(1);
        ctx["event"]["ecspect"]["security_control"] = supplied;
        let ctx = serde_json::to_vec(&ctx)?;
        let raw = score.map_or_else(
            || r#"{"class_uid":3002,"activity_id":1}"#.to_owned(),
            |s| format!(r#"{{"class_uid":3002,"activity_id":1,"confidence_score":{s}}}"#),
        );
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert!(result.candidate.is_none());
        assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
        assert_eq!(result.context, ctx);
    }
    Ok(())
}

#[test]
fn signed_score_admission_requires_typed_scalar_source_targets_and_bound() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for field in ["is_mfa", "status_id", "raw_data", "no_such_field"] {
        let mut changed = spec.clone();
        changed["rules"][0]["source_field"] = json!(field);
        assert!(f.compile(&changed).is_err(), "{field}");
    }
    for bound in [0, 32767] {
        let mut changed = spec.clone();
        changed["rules"][0]["max_decimal_bytes"] = json!(bound);
        assert!(f.compile(&changed).is_err());
    }
    for changed in [
        json!({NUMBER:{"cardinality":"array"},DECIMAL:{"cardinality":"scalar"}}),
        json!({NUMBER:{"cardinality":"scalar"},DECIMAL:{"cardinality":"array"}}),
    ] {
        fs::write(
            f.0.join("catalogue/flags.ncl"),
            nickel(
                &json!({"name":"confidence","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":{"format_version":1,"fields":changed}}),
            )?,
        )?;
        assert!(f.compile(&spec).is_err());
    }
    Ok(())
}
