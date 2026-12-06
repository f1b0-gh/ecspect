//! Maintained temporal pilot: source instants and expected edits are explicit.
//! Context is retained from the independently qualified authentication status pilot.
use ecspect_core::{
    Error, catalogue::Catalogue, conversion::ConversionPlan, raw_document::RawDocument,
};
use serde_json::{Value, json};
use std::{env, fs, io::Write, path::PathBuf};

fn context(activity: u64) -> Value {
    let mut value = json!({"@timestamp":"2026-11-21T12:00:00Z",
        "event":{"kind":"event","dataset":"qualification.status","category":["authentication"],"sequence":9007199254740993_u64},
        "user":{"name":"independently-qualified-user"},"service":{"name":"independently-qualified-service"}});
    if matches!(activity, 0 | 99) {
        value["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id",
            "reason":if activity == 0 {"unknown_value"} else {"unsupported"}}]);
    } else {
        let (class, action) = match activity {
            1 => ("authentication", "logon"),
            2 => ("session", "end"),
            3 | 4 => ("authentication", "ticket_request"),
            5 => ("authentication", "ticket_renewal"),
            6 => ("authentication", "preauth"),
            _ => ("authentication", "account_switch"),
        };
        value["ecspect"] = json!({"class":class,"activity":action});
        if activity == 2 {
            value["user"] = json!({"target":{"name":"independent-session-subject"}});
        }
    }
    value
}

fn refuse(plan: &ConversionPlan, source: &str, context: &[u8], reason: &str) -> Result<(), Error> {
    let result = plan.project(source.as_bytes(), context)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, source.as_bytes());
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    Ok(())
}

#[test]
#[ignore = "maintained ordinary time pilot; explicit candidate and fresh witnesses"]
fn maintained_authentication_time_preserves_independent_contexts() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_TEMPORAL_ROOT")
            .ok_or_else(|| Error::Invalid("temporal root required".into()))?,
    )
    .canonicalize()?;
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.authentication.event_time")?;
    assert_eq!(plan.identity().source.class, "authentication");
    assert_eq!(plan.identity().source.class_uid, 3002);
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        [0, 1, 2, 3, 4, 5, 6, 7, 99].into_iter().collect()
    );
    let mut routes = Vec::new();
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let base = context(activity);
        let bytes = serde_json::to_vec(&base)?;
        let mut witnesses = Vec::new();
        for (label, fields, existing, generated) in [
            (
                "epoch",
                r#""time":1795262400000"#,
                Some(json!("2026-11-21T12:00:00Z")),
                None,
            ),
            (
                "exact_exponent",
                r#""time":1795262400000e0"#,
                Some(json!("2026-11-21T12:00:00Z")),
                None,
            ),
            (
                "pair_utc",
                r#""time":1795262400000,"time_dt":"2026-11-21T12:00:00Z""#,
                Some(json!("2026-11-21T12:00:00Z")),
                None,
            ),
            (
                "pair_offset",
                r#""time":1795262400000,"time_dt":"2026-11-21T13:00:00+01:00""#,
                Some(json!("2026-11-21T12:00:00Z")),
                None,
            ),
            (
                "pair_zero_precision",
                r#""time":1795262400000,"time_dt":"2026-11-21T12:00:00.000000000000Z""#,
                Some(json!("2026-11-21T12:00:00Z")),
                None,
            ),
            (
                "numeric_context",
                r#""time":1795262400000"#,
                Some(json!(1795262400000_i64)),
                None,
            ),
            (
                "offset_context",
                r#""time":1795262400000"#,
                Some(json!("2026-11-21T13:00:00+01:00")),
                None,
            ),
            (
                "insert_epoch_zero",
                r#""time":0"#,
                None,
                Some("1970-01-01T00:00:00.000Z"),
            ),
            (
                "insert_before_epoch",
                r#""time":-1"#,
                None,
                Some("1969-12-31T23:59:59.999Z"),
            ),
        ] {
            let mut ctx = base.clone();
            if let Some(existing) = existing {
                ctx["@timestamp"] = existing;
            } else {
                ctx.as_object_mut()
                    .ok_or_else(|| Error::Invalid("context object".into()))?
                    .remove("@timestamp");
            }
            let mut expected = ctx.clone();
            if let Some(generated) = generated {
                expected["@timestamp"] = json!(generated);
            }
            let source = format!(
                r#"{{"class_uid":3002,"activity_id":{activity},{fields},"message":"not normalized","provider_extra":true}}"#
            );
            let ctx_bytes = serde_json::to_vec(&ctx)?;
            let result = plan.project(source.as_bytes(), &ctx_bytes)?;
            let output = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{label}: {:?}", result.report)))?;
            assert_eq!(serde_json::from_str::<Value>(output)?, expected);
            assert_eq!(result.original, source.as_bytes());
            assert_eq!(result.context, ctx_bytes);
            assert!(!result.report.complete_source_conversion);
            assert!(result.report.refusal.is_none());
            assert_eq!(result.report.unconverted_source_attributes, ["message"]);
            assert_eq!(result.report.unrecognized_source_key_count, 1);
            let document = RawDocument::parse(output.as_bytes())?;
            assert_eq!(
                document
                    .root()
                    .get("event")
                    .and_then(|v| v.get("sequence"))
                    .and_then(|v| v.number_token()),
                Some("9007199254740993")
            );
            assert_eq!(
                plan.project(source.as_bytes(), output.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(output)
            );
            witnesses.push(
                json!({"case":label,"source_json":source,"context":ctx,"expected":expected,
                "candidate":output,"candidate_sha256":result.report.candidate_sha256}),
            );
        }
        let invalid = [
            ("absent", "", "source_value"),
            (
                "alias_only",
                r#", "time_dt":"2026-11-21T12:00:00Z""#,
                "source_value",
            ),
            ("null", r#", "time":null"#, "source_value"),
            ("boolean", r#", "time":true"#, "source_value"),
            ("string", r#", "time":"1795262400000""#, "source_value"),
            (
                "fraction",
                r#", "time":1795262400000.000000000001"#,
                "source_value",
            ),
            (
                "range",
                r#", "time":9223372036854775807"#,
                "source_time_range",
            ),
            (
                "offset_missing",
                r#", "time":1795262400000,"time_dt":"2026-11-21T12:00:00""#,
                "source_time_offset",
            ),
            (
                "offset_unknown",
                r#", "time":1795262400000,"time_dt":"2026-11-21T12:00:00-00:00""#,
                "source_time_offset",
            ),
            (
                "pair_conflict",
                r#", "time":1795262400000,"time_dt":"2026-11-21T12:00:01Z""#,
                "source_time_conflict",
            ),
            (
                "precision",
                r#", "time":1795262400000,"time_dt":"2026-11-21T12:00:00.0001Z""#,
                "source_time_precision",
            ),
            (
                "leap_second",
                r#", "time":1795262400000,"time_dt":"2016-12-31T23:59:60Z""#,
                "source_time_leap_second",
            ),
            (
                "null_alias",
                r#", "time":1795262400000,"time_dt":null"#,
                "source_value",
            ),
            (
                "numeric_alias",
                r#", "time":1795262400000,"time_dt":1795262400000"#,
                "source_value",
            ),
            ("array", r#", "time":[1795262400000]"#, "source_value"),
        ];
        let mut refusals = Vec::new();
        for (label, fields, reason) in invalid {
            let source = format!(r#"{{"class_uid":3002,"activity_id":{activity}{fields}}}"#);
            refuse(&plan, &source, &bytes, reason)?;
            refusals
                .push(json!({"case":label,"source_json":source,"context":base,"reason":reason}));
        }
        let source =
            format!(r#"{{"class_uid":3002,"activity_id":{activity},"time":1795262400000}}"#);
        let mut conflicting = base.clone();
        conflicting["@timestamp"] = json!("2026-11-21T12:00:01Z");
        refuse(
            &plan,
            &source,
            &serde_json::to_vec(&conflicting)?,
            "target_conflict",
        )?;
        refusals.push(json!({"case":"context_conflict","source_json":source,"context":conflicting,"reason":"target_conflict"}));
        let mut invalid_context = base.clone();
        invalid_context["event"]["category"] = json!(["__invalid_category"]);
        refuse(
            &plan,
            &source,
            &serde_json::to_vec(&invalid_context)?,
            "target_invalid",
        )?;
        refusals.push(json!({"case":"context_invalid","source_json":source,"context":invalid_context,"reason":"target_invalid"}));
        assert_eq!(witnesses.len(), 9);
        assert_eq!(refusals.len(), 17);
        routes.push(json!({"activity":activity,"accepted":9,"refused":17,"witnesses":witnesses,"refusals":refusals}));
    }
    let output = PathBuf::from(
        env::var_os("ECSPECT_TEMPORAL_REPORT")
            .ok_or_else(|| Error::Invalid("fresh temporal report required".into()))?,
    );
    let report = json!({"catalogue_root":root,"identity":plan.identity(),"routes":routes,
        "accepted":81,"refused":153,"complete_source_conversion":false,"ordinary_family_complete":false});
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.flush()?;
    Ok(())
}
