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
fn source_enrichments_remain_distinct_on_every_profile_activity() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let contexts: Vec<Value> =
        serde_json::from_slice(include_bytes!("fixtures/enrichment-profile-contexts.json"))?;
    let mut groups = BTreeMap::<&str, Vec<&Value>>::new();
    for case in &contexts {
        let id = case["id"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Missing enrichment route identity".into()))?;
        groups.entry(id).or_default().push(case);
    }
    assert_eq!(groups.len(), 25);
    assert_eq!(contexts.len(), 114);
    let groups: Vec<_> = groups.into_iter().collect();
    let associations = BTreeMap::new();
    for batch in groups.chunks(4) {
        let ids: Vec<_> = batch.iter().map(|(id, _)| *id).collect();
        let plans = ConversionPlan::load_many(&catalogue, &ids)?;
        assert_eq!(plans.len(), ids.len());
        for (plan, (id, cases)) in plans.iter().zip(batch) {
            for case in cases {
                let source = serde_json::to_vec(&json!({
                    "class_uid":case["class_uid"], "activity_id":case["activity"],
                    "metadata":{"profiles":["cloud"]},
                    "enrichments":[
                        {"name":"resource.name","value":"source-value","data":{"exact.key":"value"},
                         "provider":"source-provider","type":"inventory","short_desc":"description",
                         "src_url":"https://example.com/source"},
                        {"name":"resource.name","value":"source-value","data":null}
                    ]
                }))?;
                let context = serde_json::to_vec(&case["context"])?;
                let proof = FreshRecordPreconditions {
                    source_sha256: sha(&source),
                    context_sha256: sha(&context),
                };
                let output =
                    plan.project_with_evidence(&source, &context, &associations, Some(&proof))?;
                let candidate = output.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "Source enrichment {id} activity {} refused: {:?}",
                        case["activity"], output.report
                    ))
                })?;
                let mut expected = case["context"].clone();
                expected["event"]["ecspect"]["enrichment_observation"] = json!([
                    {"attribute_name":"resource.name","attribute_value":"source-value",
                     "data_json":r#"{"exact.key":"value"}"#,"enrichment_provider":"source-provider",
                     "enrichment_type":"inventory", "short_description":"description"},
                    {"attribute_name":"resource.name","attribute_value":"source-value","data_json":"null"}
                ]);
                assert_eq!(serde_json::from_str::<Value>(candidate)?, expected, "{id}");
                let report = output.report.fresh_records.ok_or_else(|| {
                    Error::Invalid(format!("Source enrichment report missing for {id}"))
                })?;
                assert_eq!(report.roots.len(), 2);
                assert_eq!(report.unconverted_source_paths, ["/enrichments/0/src_url"]);
                assert_eq!(output.original, source);
            }
            eprintln!("{id}: {} activity routes passed", cases.len());
        }
    }
    Ok(())
}
