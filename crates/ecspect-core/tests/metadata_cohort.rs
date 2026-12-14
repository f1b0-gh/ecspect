#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn registered_metadata_preserves_reporting_identity_on_every_route() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let contexts: Vec<Value> =
        serde_json::from_slice(include_bytes!("fixtures/metadata-profile-contexts.json"))?;
    let mut groups = BTreeMap::<&str, Vec<&Value>>::new();
    for case in &contexts {
        let id = case["id"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Missing metadata route identity".into()))?;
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
                let base = serde_json::to_vec(&case["context"])?;
                for named in [true, false] {
                    let product = if named {
                        json!({"name":"Reported Product","vendor_name":"Vendor","version":"11.3.0","language":"en"})
                    } else {
                        json!({"uid":"source-008","uid_numeric":9007199254740993_i64,"language":"en"})
                    };
                    let source = serde_json::to_vec(&json!({
                        "class_uid":case["class_uid"], "activity_id":case["activity"],
                        "metadata":{"version":"1.9.0","product":product,"labels":["source-data"]}
                    }))?;
                    let proof = FreshRecordPreconditions {
                        source_sha256: digest(&source),
                        context_sha256: digest(&base),
                    };
                    let projected =
                        plan.project_with_evidence(&source, &base, &associations, Some(&proof))?;
                    let candidate = projected.candidate.as_deref().ok_or_else(|| {
                        Error::Invalid(format!(
                            "{id} activity {} named={named} refused: {:?}",
                            case["activity"], projected.report
                        ))
                    })?;
                    let mut expected = case["context"].clone();
                    expected["event"]["ecspect"]["source_schema"] = json!({"version":"1.9.0"});
                    if named {
                        expected["observer"] = json!({"product":"Reported Product","vendor":"Vendor","version":"11.3.0"});
                    } else {
                        expected["ecspect"]["target"]["observer"] = json!({
                            "product_uid":"source-008", "product_uid_numeric":9007199254740993_i64
                        });
                    }
                    assert_eq!(serde_json::from_str::<Value>(candidate)?, expected, "{id}");
                    assert_eq!(projected.original, source);
                    let report = projected
                        .report
                        .fresh_records
                        .ok_or_else(|| Error::Invalid("Missing metadata report".into()))?;
                    assert_eq!(
                        report.unconverted_source_paths,
                        ["/metadata/labels", "/metadata/product/language"]
                    );

                    let refused = plan.project_with_evidence(
                        &source,
                        candidate.as_bytes(),
                        &associations,
                        Some(&proof),
                    )?;
                    assert!(refused.candidate.is_none());
                    assert!(
                        matches!(refused.report.refusal, Some(Refusal::Association)),
                        "{:?}",
                        refused.report
                    );
                }
            }
            eprintln!("{id}: {} metadata activity routes passed", cases.len());
        }
    }
    Ok(())
}
