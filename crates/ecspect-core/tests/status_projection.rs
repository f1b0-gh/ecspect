//! Maintained outcome pilot: expectations are independent of the conversion table.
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

fn refused(
    plan: &ConversionPlan,
    source: &[u8],
    context: &[u8],
    reason: &str,
) -> Result<(), Error> {
    let result = plan.project(source, context)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    Ok(())
}

#[test]
#[ignore = "maintained status pilot; explicit candidate and independent output witnesses"]
fn maintained_authentication_status_preserves_results_and_context() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_STATUS_ROOT")
            .ok_or_else(|| Error::Invalid("explicit status root required".into()))?,
    )
    .canonicalize()?;
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.authentication.status")?;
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
        for (id, label, outcome, code) in [
            (None, None, None, None),
            (Some(0), None, None, Some(0)),
            (Some(0), Some("Unknown"), None, Some(0)),
            (Some(1), None, Some("success"), None),
            (Some(1), Some("Success"), Some("success"), None),
            (Some(2), None, Some("failure"), None),
            (Some(2), Some("Failure"), Some("failure"), None),
            (Some(99), Some("Provider pending"), None, Some(99)),
            (None, Some("Success"), None, None),
            (None, Some(""), None, None),
            (Some(99), Some("En attente — fournisseur"), None, Some(99)),
        ] {
            let mut source = json!({"class_uid":3002,"activity_id":activity,"independent_source_detail":"unrecognized provider key", "message":"source text awaiting normalization"});
            let mut expected = base.clone();
            if let Some(id) = id {
                source["status_id"] = json!(id);
            }
            if let Some(label) = label {
                source["status"] = json!(label);
                expected["event"]["ecspect"]["result"]["status_label"] = json!(label);
            }
            if let Some(outcome) = outcome {
                expected["event"]["outcome"] = json!(outcome);
            }
            if let Some(code) = code {
                expected["event"]["ecspect"]["result"]["unmapped_status_code"] = json!(code);
            }
            let raw = serde_json::to_vec(&source)?;
            let result = plan.project(&raw, &bytes)?;
            let output = result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("status candidate refused: {:?}", result.report))
            })?;
            assert_eq!(serde_json::from_str::<Value>(output)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, bytes);
            assert!(result.report.refusal.is_none());
            assert!(!result.report.complete_source_conversion);
            assert_eq!(result.report.unconverted_source_attributes, ["message"]);
            assert_eq!(result.report.unrecognized_source_key_count, 1);
            assert!(result.report.source_inventory_available);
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
                plan.project(&raw, output.as_bytes())?.candidate.as_deref(),
                Some(output)
            );
            witnesses.push(json!({"source_json":std::str::from_utf8(&raw).map_err(|e| Error::Invalid(e.to_string()))?,
                "context":base,"expected":expected,"candidate":output,"candidate_sha256":result.report.candidate_sha256}));
        }
        assert_eq!(witnesses.len(), 11);
        let invalid = [
            r#""status_id":null"#,
            r#""status_id":true"#,
            r#""status_id":"1""#,
            r#""status_id":3"#,
            r#""status_id":-1"#,
            r#""status_id":1.5"#,
            r#""status_id":1.00000000000000001"#,
            r#""status":null"#,
            r#""status":42"#,
            r#""status_id":1,"status":"Failure""#,
            r#""status_id":0,"status":"Other""#,
            r#""status_id":2,"status":"Success""#,
            r#""status_id":99"#,
            r#""status_id":99,"status":"""#,
            r#""status_id":99,"status":" \t""#,
            r#""status_id":99,"status":null"#,
            r#""status_id":99,"status":42"#,
            r#""status":[]"#,
            r#""status":{}"#,
        ];
        assert_eq!(invalid.len(), 19);
        for fields in invalid {
            let raw = format!(r#"{{"class_uid":3002,"activity_id":{activity},{fields}}}"#);
            refused(&plan, raw.as_bytes(), &bytes, "source_value")?;
        }
        for (fields, target, value) in [
            (r#""status_id":1"#, "outcome", json!("failure")),
            (
                r#""status_id":1,"status":"Success""#,
                "status_label",
                json!("Failure"),
            ),
            (
                r#""status_id":99,"status":"Provider pending""#,
                "unmapped_status_code",
                json!(0),
            ),
        ] {
            let raw = format!(r#"{{"class_uid":3002,"activity_id":{activity},{fields}}}"#);
            let mut wrong = base.clone();
            if target == "outcome" {
                wrong["event"][target] = value;
            } else {
                wrong["event"]["ecspect"]["result"][target] = value;
            }
            refused(
                &plan,
                raw.as_bytes(),
                &serde_json::to_vec(&wrong)?,
                "target_conflict",
            )?;
        }
        let mut existing = base.clone();
        existing["event"]["outcome"] = json!("success");
        let absent = format!(r#"{{"class_uid":3002,"activity_id":{activity}}}"#);
        refused(
            &plan,
            absent.as_bytes(),
            &serde_json::to_vec(&existing)?,
            "target_without_source",
        )?;
        let raw = format!(r#"{{"class_uid":3002,"activity_id":{activity},"status_id":1}}"#);
        let mut wrong = base.clone();
        wrong["ecspect"]["activity"] = json!("__invalid_activity");
        refused(
            &plan,
            raw.as_bytes(),
            &serde_json::to_vec(&wrong)?,
            "target_invalid",
        )?;
        for (uid, action) in [(3003, activity), (3002, 65535)] {
            let raw = format!(r#"{{"class_uid":{uid},"activity_id":{action},"status_id":1}}"#);
            refused(&plan, raw.as_bytes(), &bytes, "source_header")?;
        }
        routes.push(
            json!({"activity":activity,"accepted":11,"source_refused":19,
            "context_refused":5,"headers_refused":2,"witnesses":witnesses}),
        );
    }
    let output = PathBuf::from(
        env::var_os("ECSPECT_STATUS_REPORT")
            .ok_or_else(|| Error::Invalid("explicit status witness output required".into()))?,
    );
    let report = json!({"catalogue_root":root,"identity":plan.identity(),"routes":routes,
        "complete_source_conversion":false,"ordinary_family_complete":false,"accepted":99,"refused":234});
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.flush()?;
    Ok(())
}
