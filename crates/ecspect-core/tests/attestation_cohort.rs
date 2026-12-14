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
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn registered_attestations_preserve_both_native_owner_representations() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let cases: Vec<Value> =
        serde_json::from_slice(include_bytes!("fixtures/attestation-profile-contexts.json"))?;
    let mut groups = BTreeMap::<&str, Vec<&Value>>::new();
    for case in &cases {
        let id = case["id"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Missing attestation route ID".into()))?;
        groups.entry(id).or_default().push(case);
    }
    assert_eq!(groups.len(), 25);
    assert_eq!(cases.len(), 114);
    let groups: Vec<_> = groups.into_iter().collect();
    let associations = BTreeMap::new();
    for batch in groups.chunks(4) {
        let ids: Vec<_> = batch.iter().map(|(id, _)| *id).collect();
        let plans = ConversionPlan::load_many(&catalogue, &ids)?;
        assert_eq!(plans.len(), ids.len());
        for (plan, (id, cases)) in plans.iter().zip(batch) {
            for case in cases {
                let raw = serde_json::to_vec(&json!({
                    "class_uid":case["class_uid"],"activity_id":case["activity"],
                    "attestation_list":[
                        {"uid":"same","fingerprint":{"algorithm_id":3,"value":"first"}},
                        {"uid":"same","signatures":[
                            {"algorithm_id":2,"digest":{"algorithm_id":0,"value":"repeat"},"developer_uid":"observed"},
                            {"algorithm_id":99,"algorithm":"Vendor form","digest":{"algorithm_id":3,"value":"repeat"}}
                        ]}
                    ]
                }))?;
                for array in [false, true] {
                    let mut context = case["context"].clone();
                    let prefix = if array {
                        context["related"] = json!([{"hash":["prior"]}]);
                        "/related/1/hash"
                    } else {
                        context["related"] = json!({"hash":["prior"]});
                        "/related/hash"
                    };
                    let original = serde_json::to_vec(&context)?;
                    let proof = FreshRecordPreconditions {
                        source_sha256: digest(&raw),
                        context_sha256: digest(&original),
                    };
                    let result =
                        plan.project_with_evidence(&raw, &original, &associations, Some(&proof))?;
                    let output = result.candidate.as_deref().ok_or_else(|| {
                        Error::Invalid(format!(
                            "{id} activity {} array={array} refused: {:?}",
                            case["activity"], result.report
                        ))
                    })?;
                    let first = usize::from(!array);
                    let reference = |offset| format!("{prefix}/{}", first + offset);
                    context["related"] = if array {
                        json!([{"hash":["prior"]},{"hash":["first","repeat","repeat"]}])
                    } else {
                        json!({"hash":["prior","first","repeat","repeat"]})
                    };
                    context["event"]["ecspect"]["attestations"] = json!([
                        {"uid":"same","fingerprint":{"algorithm":"sha256","value_ref":reference(0)}},
                        {"uid":"same","signatures":[
                            {"algorithm":"rsa","digest":{"unmapped_algorithm_code":0,"value_ref":reference(1)}},
                            {"unmapped_algorithm_code":99,"algorithm_label":"Vendor form",
                             "digest":{"algorithm":"sha256","value_ref":reference(2)}}
                        ]}
                    ]);
                    assert_eq!(serde_json::from_str::<Value>(output)?, context, "{id}");
                    assert_eq!(result.original, raw);
                    let report = result
                        .report
                        .fresh_records
                        .ok_or_else(|| Error::Invalid("Missing attestation report".into()))?;
                    assert_eq!(report.references.len(), 3);
                    assert_eq!(
                        report.unconverted_source_paths,
                        ["/attestation_list/1/signatures/0/developer_uid"]
                    );
                    let stale = plan.project_with_evidence(
                        &raw,
                        output.as_bytes(),
                        &associations,
                        Some(&proof),
                    )?;
                    assert!(stale.candidate.is_none());
                    assert!(matches!(stale.report.refusal, Some(Refusal::Association)));
                }
            }
            eprintln!("{id}: {} attestation activity routes passed", cases.len());
        }
    }
    Ok(())
}
