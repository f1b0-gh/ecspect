//! Maintained aggregate windows exercised against hand-specified raw/expected pairs.
use ecspect_core::{
    Error, catalogue::Catalogue, conversion::ConversionPlan, raw_document::RawDocument,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, env, fs, io::Write, path::PathBuf};

fn path(name: &str) -> Result<PathBuf, Error> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| Error::Invalid(format!("{name} required")))
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn context(base: &Value, case: &Value) -> Result<Value, Error> {
    let mut value = base.clone();
    value["event"]["sequence"] = json!(9007199254740993_u64);
    value["event"]["created"] = json!("2026-11-20T12:00:01Z");
    value["event"]["ingested"] = json!("2026-11-20T12:00:02Z");
    if let Some(timestamp) = case.get("context_timestamp") {
        value["@timestamp"] = timestamp.clone();
    }
    for (name, field) in case["context_event"]
        .as_object()
        .ok_or_else(|| Error::Invalid("fixture context_event required".into()))?
    {
        value["event"][name] = field.clone();
    }
    Ok(value)
}

fn source(class_uid: u64, activity: u64, case: &Value) -> Result<String, Error> {
    let fields = case["fields_json"]
        .as_str()
        .ok_or_else(|| Error::Invalid("fixture raw fields required".into()))?;
    let separator = if fields.is_empty() { "" } else { "," };
    Ok(format!(
        r#"{{"class_uid":{class_uid},"activity_id":{activity},"message":"not normalized","provider_extra":true{separator}{fields}}}"#
    ))
}

#[test]
#[ignore = "maintained aggregate window family; independent archived contexts and explicit expected edits"]
fn maintained_aggregate_window_preserves_independent_contexts() -> Result<(), Error> {
    let root = path("ECSPECT_AGGREGATE_ROOT")?.canonicalize()?;
    let context_bytes = fs::read(path("ECSPECT_AGGREGATE_CONTEXTS")?)?;
    let inputs: Value = serde_json::from_slice(&context_bytes)?;
    assert_eq!(
        inputs["archive_sha256"],
        "fac92002857852eea49b431d3d40e786d4b177ead60f22c88c8884859ad5ec3c"
    );
    assert_eq!(inputs["fixture_timestamp"], "2026-11-20T12:00:00Z");
    let case_bytes = fs::read(path("ECSPECT_AGGREGATE_CASES")?)?;
    let cases: Value = serde_json::from_slice(&case_bytes)?;
    assert_eq!(cases["format_version"], 1);
    let accepted = cases["accepted"]
        .as_array()
        .ok_or_else(|| Error::Invalid("accepted cases required".into()))?;
    let refused = cases["refused"]
        .as_array()
        .ok_or_else(|| Error::Invalid("refused cases required".into()))?;
    assert_eq!(accepted.len(), 31);
    assert_eq!(refused.len(), 75);
    let mut case_names = BTreeSet::new();
    for case in accepted.iter().chain(refused) {
        assert!(
            case_names.insert(
                case["case"]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("case name required".into()))?
            )
        );
    }
    let binding = env::var("ECSPECT_AGGREGATE_BINDING")
        .map_err(|_| Error::Invalid("aggregate binding id required".into()))?;
    let families = inputs["families"]
        .as_array()
        .ok_or_else(|| Error::Invalid("aggregate families required".into()))?;
    assert_eq!(families.len(), 84);
    let selected = families
        .iter()
        .filter(|f| f["id"] == binding)
        .collect::<Vec<_>>();
    let [family] = selected.as_slice() else {
        return Err(Error::Invalid(
            "one aggregate binding context required".into(),
        ));
    };
    let class_uid = family["source"]["class_uid"]
        .as_u64()
        .ok_or_else(|| Error::Invalid("aggregate class UID required".into()))?;
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, &binding)?;
    assert_eq!(
        serde_json::to_value(&plan.identity().source)?,
        family["source"]
    );
    let routes = family["routes"]
        .as_array()
        .ok_or_else(|| Error::Invalid("aggregate routes required".into()))?;
    let expected_activities = routes
        .iter()
        .map(|r| {
            r["activity"]
                .as_u64()
                .ok_or_else(|| Error::Invalid("aggregate route activity required".into()))
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    assert_eq!(expected_activities.len(), routes.len());
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<BTreeSet<_>>(),
        expected_activities
    );
    let mut activities = BTreeSet::new();
    let mut reports = Vec::new();
    for row in routes {
        let activity = row["activity"]
            .as_u64()
            .ok_or_else(|| Error::Invalid("aggregate activity required".into()))?;
        assert!(activities.insert(activity));
        let base = &row["context"];
        assert_eq!(base["@timestamp"], "2026-11-20T12:00:00Z");
        for name in [
            "start", "end", "duration", "sequence", "created", "ingested",
        ] {
            assert!(base["event"].get(name).is_none());
        }
        let mut witnesses = Vec::new();
        for case in accepted {
            let raw = source(class_uid, activity, case)?;
            let ctx = context(base, case)?;
            let bytes = serde_json::to_vec(&ctx)?;
            let mut expected = ctx.clone();
            for (name, value) in case["expected_event"]
                .as_object()
                .ok_or_else(|| Error::Invalid("expected event edits required".into()))?
            {
                expected["event"][name] = value.clone();
            }
            let result = plan.project(raw.as_bytes(), &bytes)?;
            let output = result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!(
                    "activity {activity} case {}: {:?}",
                    case["case"], result.report
                ))
            })?;
            assert_eq!(
                serde_json::from_str::<Value>(output)?,
                expected,
                "activity {activity} case {}",
                case["case"]
            );
            assert_eq!(result.original, raw.as_bytes());
            assert_eq!(result.context, bytes);
            assert!(result.report.refusal.is_none());
            assert_eq!(
                result.report.candidate_sha256.as_deref(),
                Some(hash(output.as_bytes()).as_str())
            );
            assert!(!result.report.complete_source_conversion);
            let input = RawDocument::parse(raw.as_bytes())?;
            let expected_unconverted: Vec<_> = ["count", "message", "time", "time_dt"]
                .into_iter()
                .filter(|name| input.root().get(name).is_some())
                .collect();
            assert_eq!(
                result.report.unconverted_source_attributes,
                expected_unconverted
            );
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
                plan.project(raw.as_bytes(), output.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(output)
            );
            witnesses.push(json!({"case":case["case"],"source_json":raw,"context":ctx,"candidate":output,"candidate_sha256":result.report.candidate_sha256}));
        }
        let mut refusals = Vec::new();
        for case in refused {
            let raw = source(class_uid, activity, case)?;
            let ctx = context(base, case)?;
            let bytes = serde_json::to_vec(&ctx)?;
            let result = plan.project(raw.as_bytes(), &bytes)?;
            assert!(
                result.candidate.is_none(),
                "activity {activity} case {}",
                case["case"]
            );
            assert!(result.report.candidate_sha256.is_none());
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                case["reason"],
                "activity {activity} case {}",
                case["case"]
            );
            assert_eq!(result.original, raw.as_bytes());
            assert_eq!(result.context, bytes);
            assert!(!result.report.complete_source_conversion);
            refusals.push(json!({"case":case["case"],"source_json":raw,"context":ctx,"reason":case["reason"]}));
        }
        reports.push(json!({"activity":activity,"witnesses":witnesses,"refusals":refusals}));
    }
    assert_eq!(activities, expected_activities);
    let result = json!({"catalogue_root":root,"identity":plan.identity(),"routes":reports,
        "context_sha256":hash(&context_bytes),"cases_sha256":hash(&case_bytes),
        "accepted":31 * routes.len(),"refused":75 * routes.len(),"complete_source_conversion":false});
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path("ECSPECT_AGGREGATE_REPORT")?)?;
    file.write_all(&serde_json::to_vec_pretty(&result)?)?;
    file.flush()?;
    Ok(())
}
