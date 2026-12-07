//! Independent maintained remediation expectations, including context-only outcomes.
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
#[ignore = "maintained remediation results; explicit independent contexts and source root"]
fn maintained_remediation_results_preserve_details_and_independent_outcomes() -> TestResult {
    let root = PathBuf::from(env::var_os("ECSPECT_REMEDIATION_ROOT").ok_or("root required")?)
        .canonicalize()?;
    let path =
        PathBuf::from(env::var_os("ECSPECT_REMEDIATION_CONTEXTS").ok_or("contexts required")?);
    let fixtures: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(
        fixtures["archive_sha256"],
        "fac92002857852eea49b431d3d40e786d4b177ead60f22c88c8884859ad5ec3c"
    );
    assert_eq!(
        fixtures["definition_sha256"],
        "10e1a83b2e865f28d5ba6461892d07f89be4339a10997804abf731e0c5337741"
    );
    let families = fixtures["families"].as_array().ok_or("families required")?;
    assert_eq!(families.len(), 4);
    let selected = env::var("ECSPECT_REMEDIATION_BINDING")?;
    let matched: Vec<_> = families.iter().filter(|f| f["id"] == selected).collect();
    assert_eq!(matched.len(), 1);
    let fixture = matched[0];
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, &selected)?;
    assert_eq!(
        serde_json::to_value(&plan.identity().source)?,
        fixture["source"]
    );
    let uid = plan.identity().source.class_uid;
    assert!((7001..=7004).contains(&uid));
    let contexts = fixture["routes"].as_array().ok_or("routes required")?;
    let expected_activities = BTreeSet::from([0, 1, 2, 3, 4, 5, 6, 99]);
    assert_eq!(contexts.len(), 8);
    assert_eq!(
        contexts
            .iter()
            .map(|r| r["activity"].as_u64().ok_or("integer activity required"))
            .collect::<Result<BTreeSet<_>, _>>()?,
        expected_activities
    );
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<BTreeSet<_>>(),
        expected_activities
    );
    let mut routes = Vec::new();
    let mut total_refused = 0;
    for route in contexts {
        let activity = route["activity"].as_u64().ok_or("activity required")?;
        let mut base = route["context"].clone();
        assert!(base["event"].get("sequence").is_none());
        assert!(base["event"].get("outcome").is_none());
        base["event"]["sequence"] = json!(9007199254740993_u64);
        let bytes = serde_json::to_vec(&base)?;
        let mut witnesses = Vec::new();
        for independent_outcome in [false, true] {
            for (id, label, outcome, detail, code) in [
                (None, None, None, None, None),
                (None, Some("provider annotation"), None, None, None),
                (None, Some(""), None, None, None),
                (Some(0), None, None, None, Some(0)),
                (Some(0), Some("Unknown"), None, None, Some(0)),
                (Some(1), None, Some("success"), None, None),
                (Some(1), Some("Success"), Some("success"), None, None),
                (Some(2), None, Some("failure"), None, None),
                (Some(2), Some("Failure"), Some("failure"), None, None),
                (Some(3), None, None, Some("does_not_exist"), None),
                (
                    Some(3),
                    Some("Does Not Exist"),
                    None,
                    Some("does_not_exist"),
                    None,
                ),
                (Some(4), None, None, Some("partial"), None),
                (Some(4), Some("Partial"), None, Some("partial"), None),
                (Some(5), None, None, Some("unsupported"), None),
                (
                    Some(5),
                    Some("Unsupported"),
                    None,
                    Some("unsupported"),
                    None,
                ),
                (Some(6), None, None, Some("error"), None),
                (Some(6), Some("Error"), None, Some("error"), None),
                (Some(99), Some("Provider pending"), None, None, Some(99)),
                (
                    Some(99),
                    Some("En attente — fournisseur"),
                    None,
                    None,
                    Some(99),
                ),
            ] {
                let mut context = base.clone();
                if independent_outcome {
                    context["event"]["outcome"] = json!(outcome.unwrap_or("unknown"));
                }
                let mut source = json!({"class_uid":uid,"activity_id":activity,
                    "message":"source awaiting normalization","independent_source_detail":"provider key"});
                let mut expected = context.clone();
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
                if let Some(detail) = detail {
                    expected["event"]["ecspect"]["result"]["remediation_detail"] = json!(detail);
                }
                if let Some(code) = code {
                    expected["event"]["ecspect"]["result"]["unmapped_status_code"] = json!(code);
                }
                let raw = serde_json::to_vec(&source)?;
                let input = serde_json::to_vec(&context)?;
                let result = plan.project(&raw, &input)?;
                let output = result.candidate.as_deref().ok_or_else(|| {
                    format!("remediation refused {id:?}/{activity}: {:?}", result.report)
                })?;
                assert_eq!(serde_json::from_str::<Value>(output)?, expected);
                assert_eq!(result.original, raw);
                assert_eq!(result.context, input);
                assert!(result.report.refusal.is_none());
                assert!(!result.report.complete_source_conversion);
                assert_eq!(result.report.unconverted_source_attributes, ["message"]);
                assert_eq!(result.report.unrecognized_source_key_count, 1);
                if independent_outcome && outcome.is_none() {
                    let report = serde_json::to_value(&result.report)?;
                    assert_eq!(
                        report["rules"][0]["targets"][0]["effect"],
                        "context_preserved"
                    );
                }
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
                witnesses.push(json!({"source_json":std::str::from_utf8(&raw)?,"context":context,
                    "expected":expected,"candidate":output,"candidate_sha256":result.report.candidate_sha256,
                    "independent_outcome":independent_outcome}));
            }
        }
        assert_eq!(witnesses.len(), 38);
        let invalid = [
            r#""status_id":null"#,
            r#""status_id":true"#,
            r#""status_id":"4""#,
            r#""status_id":7"#,
            r#""status_id":-1"#,
            r#""status_id":1.5"#,
            r#""status_id":1.00000000000000001"#,
            r#""status":null"#,
            r#""status":42"#,
            r#""status_id":1,"status":"Partial""#,
            r#""status_id":0,"status":"Other""#,
            r#""status_id":3,"status":"Failure""#,
            r#""status_id":5,"status":"Success""#,
            r#""status_id":99"#,
            r#""status_id":99,"status":"""#,
            r#""status_id":99,"status":" \t""#,
            r#""status_id":99,"status":null"#,
            r#""status_id":99,"status":42"#,
            r#""status":[]"#,
            r#""status":{}"#,
        ];
        for fields in invalid {
            let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},{fields}}}"#);
            refused(&plan, raw.as_bytes(), &bytes, "source_value")?;
        }
        for (id, leaf, value) in [
            (1, "remediation_detail", json!("partial")),
            (4, "remediation_detail", json!("error")),
            (4, "unmapped_status_code", json!(0)),
            (99, "unmapped_status_code", json!(0)),
            (99, "remediation_detail", json!("partial")),
            (4, "status_label", json!("Failure")),
        ] {
            let mut wrong = base.clone();
            wrong["event"]["ecspect"]["result"][leaf] = value;
            let label = if id == 99 {
                "Provider pending"
            } else if id == 1 {
                "Success"
            } else {
                "Partial"
            };
            let source =
                json!({"class_uid":uid,"activity_id":activity,"status_id":id,"status":label});
            refused(
                &plan,
                &serde_json::to_vec(&source)?,
                &serde_json::to_vec(&wrong)?,
                "target_conflict",
            )?;
        }
        let absent = format!(r#"{{"class_uid":{uid},"activity_id":{activity}}}"#);
        for (leaf, value) in [
            ("remediation_detail", json!("partial")),
            ("status_label", json!("Partial")),
            ("unmapped_status_code", json!(0)),
        ] {
            let mut wrong = base.clone();
            wrong["event"]["ecspect"]["result"][leaf] = value;
            refused(
                &plan,
                absent.as_bytes(),
                &serde_json::to_vec(&wrong)?,
                "target_without_source",
            )?;
        }
        for (id, value, reason) in [
            (1, json!("failure"), "target_conflict"),
            (2, json!("success"), "target_conflict"),
            (4, json!("not-an-outcome"), "target_invalid"),
            (0, json!(42), "target_invalid"),
        ] {
            let mut wrong = base.clone();
            wrong["event"]["outcome"] = value;
            let source = json!({"class_uid":uid,"activity_id":activity,"status_id":id});
            refused(
                &plan,
                &serde_json::to_vec(&source)?,
                &serde_json::to_vec(&wrong)?,
                reason,
            )?;
        }
        for (wrong_uid, action) in [(uid + 1, activity), (uid, 65535)] {
            let source = json!({"class_uid":wrong_uid,"activity_id":action,"status_id":4});
            refused(
                &plan,
                &serde_json::to_vec(&source)?,
                &bytes,
                "source_header",
            )?;
        }
        total_refused += 35;
        routes.push(
            json!({"activity":activity,"accepted":38,"source_refused":20,
            "context_refused":13,"headers_refused":2,"witnesses":witnesses}),
        );
    }
    let report = json!({"catalogue_root":root,"identity":plan.identity(),"routes":routes,
        "context_binding":fixture["context_binding"],"context_member":fixture["context_member"],
        "complete_source_conversion":false,"remediation_family_complete":false,
        "accepted":contexts.len()*38,"refused":total_refused});
    let output = PathBuf::from(env::var_os("ECSPECT_REMEDIATION_REPORT").ok_or("report required")?);
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.flush()?;
    Ok(())
}
