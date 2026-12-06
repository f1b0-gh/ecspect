//! Independent finding lifecycle expectations; no generated mapping used as oracle.
#![forbid(unsafe_code)]
use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan, raw_document::RawDocument};
use serde_json::{Value, json};
use std::{collections::BTreeSet, env, error::Error, fs, io::Write, path::PathBuf};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn refused(plan: &ConversionPlan, source: &[u8], context: &[u8], reason: &str) -> TestResult {
    let result = plan.project(source, context)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    Ok(())
}

#[test]
#[ignore = "maintained finding lifecycle; explicit independent contexts and source root"]
fn maintained_finding_lifecycle_preserves_context_and_activity_outcome() -> TestResult {
    let root = PathBuf::from(env::var_os("ECSPECT_FINDING_ROOT").ok_or("finding root required")?)
        .canonicalize()?;
    let path =
        PathBuf::from(env::var_os("ECSPECT_FINDING_CONTEXTS").ok_or("finding contexts required")?);
    let fixtures: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(
        fixtures["archive_sha256"],
        "fac92002857852eea49b431d3d40e786d4b177ead60f22c88c8884859ad5ec3c"
    );
    assert_eq!(
        fixtures["review_sha256"],
        "ad0d5f8c28ac1210af13d0277e8a3d6a86094de156224da26674d876ae530de6"
    );
    let families = fixtures["families"]
        .as_array()
        .ok_or("context families required")?;
    assert_eq!(families.len(), 6);
    let selected = env::var("ECSPECT_FINDING_BINDING")?;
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
        .ok_or("context routes required")?;
    let mut expected_activities = BTreeSet::new();
    for route in contexts {
        assert!(expected_activities.insert(route["activity"].as_u64().ok_or("activity required")?));
    }
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<BTreeSet<_>>(),
        expected_activities
    );
    let mut routes = Vec::new();
    let mut refusal_count = 0;
    for route in contexts {
        let activity = route["activity"].as_u64().ok_or("activity required")?;
        let mut base = route["context"].clone();
        assert!(base["event"].get("sequence").is_none());
        assert!(base["event"].get("outcome").is_none());
        // Independent input facts, deliberately unrelated to finding lifecycle.
        base["event"]["sequence"] = json!(9007199254740993_u64);
        base["event"]["outcome"] = json!("unknown");
        let bytes = serde_json::to_vec(&base)?;
        let mut witnesses = Vec::new();
        for (id, label, status, code) in [
            (None, None, None, None),
            (Some(0), None, None, Some(0)),
            (Some(0), Some("Unknown"), None, Some(0)),
            (Some(1), None, Some("new"), None),
            (Some(1), Some("New"), Some("new"), None),
            (Some(2), None, Some("in_progress"), None),
            (Some(2), Some("In Progress"), Some("in_progress"), None),
            (Some(3), None, Some("suppressed"), None),
            (Some(3), Some("Suppressed"), Some("suppressed"), None),
            (Some(4), None, Some("resolved"), None),
            (Some(4), Some("Resolved"), Some("resolved"), None),
            (Some(5), None, Some("archived"), None),
            (Some(5), Some("Archived"), Some("archived"), None),
            (Some(6), None, Some("deleted"), None),
            (Some(6), Some("Deleted"), Some("deleted"), None),
            (Some(99), Some("Provider pending"), None, Some(99)),
            (None, Some("New"), None, None),
            (None, Some(""), None, None),
            (Some(99), Some("En attente — fournisseur"), None, Some(99)),
        ] {
            let mut source = json!({"class_uid":uid,"activity_id":activity,
                "message":"source text awaiting normalization","independent_source_detail":"unrecognized provider key"});
            let mut expected = base.clone();
            if let Some(id) = id {
                source["status_id"] = json!(id);
            }
            if let Some(label) = label {
                source["status"] = json!(label);
                expected["ecspect"]["target"]["finding"]["status_label"] = json!(label);
            }
            if let Some(status) = status {
                expected["ecspect"]["target"]["finding"]["status"] = json!(status);
            }
            if let Some(code) = code {
                expected["ecspect"]["target"]["finding"]["unmapped_status_code"] = json!(code);
            }
            let raw = serde_json::to_vec(&source)?;
            let result = plan.project(&raw, &bytes)?;
            let output = result
                .candidate
                .as_deref()
                .ok_or_else(|| format!("finding candidate refused: {:?}", result.report))?;
            assert_eq!(serde_json::from_str::<Value>(output)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, bytes);
            assert!(result.report.refusal.is_none());
            assert!(!result.report.complete_source_conversion);
            assert!(result.report.source_inventory_available);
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
                plan.project(&raw, output.as_bytes())?.candidate.as_deref(),
                Some(output)
            );
            witnesses.push(json!({"source_json":std::str::from_utf8(&raw)?,"context":base,
                "expected":expected,"candidate":output,"candidate_sha256":result.report.candidate_sha256}));
        }
        assert_eq!(witnesses.len(), 19);
        let invalid = [
            r#""status_id":null"#,
            r#""status_id":true"#,
            r#""status_id":"1""#,
            r#""status_id":7"#,
            r#""status_id":-1"#,
            r#""status_id":1.5"#,
            r#""status_id":1.00000000000000001"#,
            r#""status":null"#,
            r#""status":42"#,
            r#""status_id":1,"status":"In Progress""#,
            r#""status_id":0,"status":"Other""#,
            r#""status_id":3,"status":"On Hold""#,
            r#""status_id":5,"status":"Closed""#,
            r#""status_id":99"#,
            r#""status_id":99,"status":"""#,
            r#""status_id":99,"status":" \t""#,
            r#""status_id":99,"status":null"#,
            r#""status_id":99,"status":42"#,
            r#""status":[]"#,
            r#""status":{}"#,
        ];
        assert_eq!(invalid.len(), 20);
        for fields in invalid {
            let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},{fields}}}"#);
            refused(&plan, raw.as_bytes(), &bytes, "source_value")?;
        }
        for (fields, target, value) in [
            (r#""status_id":1"#, "status", json!("resolved")),
            (
                r#""status_id":1,"status":"New""#,
                "status_label",
                json!("Other"),
            ),
            (
                r#""status_id":99,"status":"Provider pending""#,
                "unmapped_status_code",
                json!(0),
            ),
        ] {
            let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},{fields}}}"#);
            let mut wrong = base.clone();
            wrong["ecspect"]["target"]["finding"][target] = value;
            refused(
                &plan,
                raw.as_bytes(),
                &serde_json::to_vec(&wrong)?,
                "target_conflict",
            )?;
        }
        let absent = format!(r#"{{"class_uid":{uid},"activity_id":{activity}}}"#);
        for (field, value) in [
            ("status", json!("new")),
            ("status_label", json!("New")),
            ("unmapped_status_code", json!(0)),
        ] {
            let mut wrong = base.clone();
            wrong["ecspect"]["target"]["finding"][field] = value;
            refused(
                &plan,
                absent.as_bytes(),
                &serde_json::to_vec(&wrong)?,
                "target_without_source",
            )?;
        }
        let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},"status_id":1}}"#);
        let mut wrong = base.clone();
        wrong["event"]["kind"] = json!("__invalid_ecs_kind");
        refused(
            &plan,
            raw.as_bytes(),
            &serde_json::to_vec(&wrong)?,
            "target_invalid",
        )?;
        let guard_refused = if activity != 0 && activity != 99 {
            let mut wrong = base.clone();
            wrong["entity"]["sub_type"] = json!("incident_finding");
            refused(
                &plan,
                raw.as_bytes(),
                &serde_json::to_vec(&wrong)?,
                "context_requirement",
            )?;
            1
        } else {
            0
        };
        for (wrong_uid, action) in [(uid + 1, activity), (uid, 65535)] {
            let raw =
                format!(r#"{{"class_uid":{wrong_uid},"activity_id":{action},"status_id":1}}"#);
            refused(&plan, raw.as_bytes(), &bytes, "source_header")?;
        }
        refusal_count += 29 + guard_refused;
        routes.push(
            json!({"activity":activity,"accepted":19,"source_refused":20,
            "context_refused":7+guard_refused,"headers_refused":2,"witnesses":witnesses}),
        );
    }
    let output =
        PathBuf::from(env::var_os("ECSPECT_FINDING_REPORT").ok_or("finding report required")?);
    let report = json!({"catalogue_root":root,"identity":plan.identity(),"routes":routes,
        "context_binding":fixture["context_binding"],"context_member":fixture["context_member"],
        "complete_source_conversion":false,"finding_family_complete":false,
        "accepted":contexts.len()*19,"refused":refusal_count});
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.flush()?;
    Ok(())
}
