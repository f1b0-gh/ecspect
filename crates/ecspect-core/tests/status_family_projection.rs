//! Reuse independently qualified input contexts; expected status edits remain literal.
//! The external driver must verify the context fixture hash before and after execution.
use ecspect_core::{
    Error, catalogue::Catalogue, conversion::ConversionPlan, raw_document::RawDocument,
};
use serde_json::{Value, json};
use std::{env, fs, io::Write, path::PathBuf};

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
#[ignore = "maintained ordinary status family; explicit independent context fixtures"]
fn maintained_ordinary_status_family_preserves_independent_contexts() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_STATUS_ROOT")
            .ok_or_else(|| Error::Invalid("explicit status root required".into()))?,
    )
    .canonicalize()?;
    let fixture_path =
        PathBuf::from(env::var_os("ECSPECT_STATUS_CONTEXTS").ok_or_else(|| {
            Error::Invalid("explicit independent context fixtures required".into())
        })?);
    let fixtures: Value = serde_json::from_slice(&fs::read(fixture_path)?)?;
    assert_eq!(
        fixtures["archive_sha256"],
        "fac92002857852eea49b431d3d40e786d4b177ead60f22c88c8884859ad5ec3c"
    );
    assert_eq!(
        fixtures["inventory_sha256"],
        "50db2abd3a07f927abc2d602e6f1d1f019ca4b1936e00fd4280557b2105d2cf1"
    );
    let selected = env::var("ECSPECT_STATUS_BINDING")
        .map_err(|_| Error::Invalid("explicit status binding required".into()))?;
    let families = fixtures["families"]
        .as_array()
        .ok_or_else(|| Error::Invalid("context families required".into()))?;
    assert_eq!(families.len(), 80);
    let matched: Vec<_> = families.iter().filter(|f| f["id"] == selected).collect();
    assert_eq!(matched.len(), 1);
    let fixture = matched[0];
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, &selected)?;
    assert_eq!(
        serde_json::to_value(&plan.identity().source)?,
        fixture["source"]
    );
    let uid = plan.identity().source.class_uid;
    let contexts = fixture["routes"]
        .as_array()
        .ok_or_else(|| Error::Invalid("context routes required".into()))?;
    let mut expected_activities = std::collections::BTreeSet::new();
    for route in contexts {
        let activity = route["activity"]
            .as_u64()
            .ok_or_else(|| Error::Invalid("context activity required".into()))?;
        assert!(expected_activities.insert(activity));
    }
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        expected_activities
    );
    let mut routes = Vec::new();
    for route in contexts {
        let activity = route["activity"]
            .as_u64()
            .ok_or_else(|| Error::Invalid("context activity required".into()))?;
        let mut base = route["context"].clone();
        assert!(base.is_object());
        assert!(base["event"].get("sequence").is_none());
        base["event"]["sequence"] = json!(9007199254740993_u64);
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
            let mut source = json!({"class_uid":uid,"activity_id":activity,"independent_source_detail":"unrecognized provider key", "message":"source text awaiting normalization"});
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
            let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},{fields}}}"#);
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
            let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},{fields}}}"#);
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
        let absent = format!(r#"{{"class_uid":{uid},"activity_id":{activity}}}"#);
        refused(
            &plan,
            absent.as_bytes(),
            &serde_json::to_vec(&existing)?,
            "target_without_source",
        )?;
        let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},"status_id":1}}"#);
        let mut wrong = base.clone();
        wrong["event"]["kind"] = json!("__invalid_ecs_kind");
        refused(
            &plan,
            raw.as_bytes(),
            &serde_json::to_vec(&wrong)?,
            "target_invalid",
        )?;
        for (wrong_uid, action) in [(uid + 1, activity), (uid, 65535)] {
            let raw =
                format!(r#"{{"class_uid":{wrong_uid},"activity_id":{action},"status_id":1}}"#);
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
        "context_binding":fixture["context_binding"],"context_member":fixture["context_member"],
        "complete_source_conversion":false,"ordinary_family_complete":false,
        "accepted":contexts.len()*11,"refused":contexts.len()*26});
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.flush()?;
    Ok(())
}
