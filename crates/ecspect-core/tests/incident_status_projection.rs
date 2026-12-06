//! Incident lifecycle expectations independent of authored mappings; source ID is mandatory.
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
#[ignore = "maintained incident lifecycle; explicit independent contexts and source root"]
fn maintained_incident_lifecycle_requires_source_id_and_preserves_context() -> TestResult {
    let root = PathBuf::from(env::var_os("ECSPECT_INCIDENT_ROOT").ok_or("incident root required")?)
        .canonicalize()?;
    let path = PathBuf::from(
        env::var_os("ECSPECT_INCIDENT_CONTEXTS").ok_or("incident contexts required")?,
    );
    let fixtures: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(
        fixtures["archive_sha256"],
        "fac92002857852eea49b431d3d40e786d4b177ead60f22c88c8884859ad5ec3c"
    );
    assert_eq!(
        fixtures["definition_sha256"],
        "058f4f185fbfac6593df964d8d1cbac1c29ef98fd33354df8d745ab88400394a"
    );
    let families = fixtures["families"]
        .as_array()
        .ok_or("context families required")?;
    assert_eq!(families.len(), 1);
    let selected = "ocsf.incident_finding.status";
    let matched: Vec<_> = families.iter().filter(|f| f["id"] == selected).collect();
    assert_eq!(matched.len(), 1);
    let fixture = matched[0];
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, selected)?;
    assert_eq!(
        serde_json::to_value(&plan.identity().source)?,
        fixture["source"]
    );
    let uid = plan.identity().source.class_uid;
    assert_eq!(uid, 2005);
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
    assert_eq!(expected_activities, BTreeSet::from([0, 1, 2, 3, 99]));
    let mut routes = Vec::new();
    let mut refusal_count = 0;
    for route in contexts {
        let activity = route["activity"].as_u64().ok_or("activity required")?;
        let mut base = route["context"].clone();
        assert!(base["event"].get("sequence").is_none());
        assert!(base["event"].get("outcome").is_none());
        // Independent input facts, deliberately unrelated to incident lifecycle.
        base["event"]["sequence"] = json!(9007199254740993_u64);
        base["event"]["outcome"] = json!("unknown");
        let bytes = serde_json::to_vec(&base)?;
        let mut witnesses = Vec::new();
        for (id, label, status, code) in [
            (Some(0), None, None, Some(0)),
            (Some(0), Some("Unknown"), None, Some(0)),
            (Some(1), None, Some("new"), None),
            (Some(1), Some("New"), Some("new"), None),
            (Some(2), None, Some("in_progress"), None),
            (Some(2), Some("In Progress"), Some("in_progress"), None),
            (Some(3), None, Some("on_hold"), None),
            (Some(3), Some("On Hold"), Some("on_hold"), None),
            (Some(4), None, Some("resolved"), None),
            (Some(4), Some("Resolved"), Some("resolved"), None),
            (Some(5), None, Some("closed"), None),
            (Some(5), Some("Closed"), Some("closed"), None),
            (Some(99), Some("Provider pending"), None, Some(99)),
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
                .ok_or_else(|| format!("incident candidate refused: {:?}", result.report))?;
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
        assert_eq!(witnesses.len(), 14);
        let invalid = [
            "",
            r#""status":"New""#,
            r#""status":"""#,
            r#""status_id":null"#,
            r#""status_id":true"#,
            r#""status_id":"1""#,
            r#""status_id":6"#,
            r#""status_id":-1"#,
            r#""status_id":1.5"#,
            r#""status_id":1.00000000000000001"#,
            r#""status_id":1,"status":null"#,
            r#""status_id":1,"status":42"#,
            r#""status_id":1,"status":"In Progress""#,
            r#""status_id":0,"status":"Other""#,
            r#""status_id":3,"status":"Suppressed""#,
            r#""status_id":5,"status":"Archived""#,
            r#""status_id":99"#,
            r#""status_id":99,"status":"""#,
            r#""status_id":99,"status":" \t""#,
            r#""status_id":99,"status":null"#,
            r#""status_id":99,"status":42"#,
            r#""status_id":1,"status":[]"#,
            r#""status_id":1,"status":{}"#,
        ];
        assert_eq!(invalid.len(), 23);
        for fields in invalid {
            let suffix = if fields.is_empty() {
                String::new()
            } else {
                format!(",{fields}")
            };
            let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity}{suffix}}}"#);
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
                "source_value",
            )?;
        }
        // A present code selects one exclusive branch: stale values in the
        // other branch conflict with that source, even though no value is emitted there.
        for (code, target, value, reason) in [
            (1, "status_label", json!("New"), "target_without_source"),
            (1, "unmapped_status_code", json!(0), "target_conflict"),
            (0, "status", json!("new"), "target_conflict"),
        ] {
            let mut wrong = base.clone();
            wrong["ecspect"]["target"]["finding"][target] = value;
            let raw =
                format!(r#"{{"class_uid":{uid},"activity_id":{activity},"status_id":{code}}}"#);
            refused(&plan, raw.as_bytes(), &serde_json::to_vec(&wrong)?, reason)?;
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
            wrong["entity"]["sub_type"] = json!("detection_finding");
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
        refusal_count += 35 + guard_refused;
        routes.push(
            json!({"activity":activity,"accepted":14,"source_refused":26,
            "context_refused":7+guard_refused,"headers_refused":2,"witnesses":witnesses}),
        );
    }
    let output =
        PathBuf::from(env::var_os("ECSPECT_INCIDENT_REPORT").ok_or("incident report required")?);
    let report = json!({"catalogue_root":root,"identity":plan.identity(),"routes":routes,
        "context_binding":fixture["context_binding"],"context_member":fixture["context_member"],
        "complete_source_conversion":false,"incident_family_complete":true,
        "accepted":contexts.len()*14,"refused":refusal_count});
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.flush()?;
    Ok(())
}
