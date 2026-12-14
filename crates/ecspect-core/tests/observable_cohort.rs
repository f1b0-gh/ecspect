#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn source_observable_lists_keep_their_event_owner_on_every_profile_activity() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let contexts: Vec<Value> =
        serde_json::from_slice(include_bytes!("fixtures/observable-profile-contexts.json"))?;
    let mut groups = BTreeMap::<&str, Vec<&Value>>::new();
    for case in &contexts {
        let id = case["id"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Missing observable route identity".into()))?;
        groups.entry(id).or_default().push(case);
    }
    assert_eq!(groups.len(), 25);
    assert_eq!(contexts.len(), 114);
    let groups: Vec<_> = groups.into_iter().collect();
    let associations = BTreeMap::new();
    let owner = "/event/ecspect/observable_context";
    for batch in groups.chunks(4) {
        let ids: Vec<_> = batch.iter().map(|(id, _)| *id).collect();
        let plans = ConversionPlan::load_many(&catalogue, &ids)?;
        assert_eq!(plans.len(), ids.len());
        for (plan, (id, cases)) in plans.iter().zip(batch) {
            for case in cases {
                let source = serde_json::to_vec(&json!({
                    "class_uid":case["class_uid"], "activity_id":case["activity"],
                    "metadata":{"profiles":["cloud"]},
                    "observables":[
                        {"name":"device.hostname","type_id":1,"type_uid":9007199254740993_u64},
                        {"name":"device.hostname","type_id":99,"type":"Producer token","value":"reported"}
                    ]
                }))?;
                let context = serde_json::to_vec(&case["context"])?;
                let proof = FreshRecordPreconditions {
                    source_sha256: sha(&source),
                    context_sha256: sha(&context),
                };
                let result =
                    plan.project_with_evidence(&source, &context, &associations, Some(&proof))?;
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "Observable list {id} activity {} refused: {:?}",
                        case["activity"], result.report
                    ))
                })?;
                let mut expected = case["context"].clone();
                expected["event"]["ecspect"]["observable_context"] = json!({"observable_refs":[
                    "/event/ecspect/observable_observation/0","/event/ecspect/observable_observation/1"
                ]});
                expected["event"]["ecspect"]["observable_observation"] = json!([
                    {"reported_path":"device.hostname","observable_type":"hostname",
                     "source_type_uid":9007199254740993_u64,"parent_ref":owner},
                    {"reported_path":"device.hostname","unmapped_type_code":99,
                     "type_label":"Producer token","parent_ref":owner}
                ]);
                assert_eq!(serde_json::from_str::<Value>(candidate)?, expected, "{id}");
                let report = result.report.fresh_records.ok_or_else(|| {
                    Error::Invalid(format!("Observable list report missing for {id}"))
                })?;
                assert_eq!(report.roots.len(), 2);
                assert_eq!(report.references.len(), 2);
                assert_eq!(report.unconverted_source_paths, ["/observables/1/value"]);
                assert_eq!(result.original, source);
            }
            eprintln!("{id}: {} activity routes passed", cases.len());
        }
    }
    Ok(())
}
