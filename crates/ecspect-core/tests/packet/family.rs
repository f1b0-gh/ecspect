//! Whole-event expectations authored before the ten-class packet declarations.
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::PathBuf,
};
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
#[test]
fn all_packet_classes_preserve_typed_facts_occurrences_and_reported_labels()
-> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases: Vec<Value> = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/packet/cases.json"),
    )?)?;
    let catalogue = Catalogue::load(&root)?;
    let classes = cases
        .iter()
        .map(|c| c["source_class"].as_str().ok_or("missing source class"))
        .collect::<Result<BTreeSet<_>, _>>()?;
    assert_eq!(classes.len(), 10);
    assert_eq!(cases.len(), 125);
    let mut verified = 0;
    let classes = classes.into_iter().collect::<Vec<_>>();
    for batch in classes.chunks(4) {
        let ids = batch
            .iter()
            .map(|class| format!("ocsf.{class}.packet_list"))
            .collect::<Vec<_>>();
        let refs = ids.iter().map(String::as_str).collect::<Vec<_>>();
        let plans = ConversionPlan::load_many(&catalogue, &refs)?;
        assert_eq!(plans.len(), batch.len());
        for (class, plan) in batch.iter().copied().zip(plans) {
            assert_eq!(plan.identity().id, format!("ocsf.{class}.packet_list"));
            let mut count = 0;
            for case in cases.iter().filter(|c| c["source_class"] == class) {
                let source = serde_json::to_vec(&case["source"])?;
                let context = serde_json::to_vec(&case["context"])?;
                let proof = FreshRecordPreconditions {
                    source_sha256: hash(&source),
                    context_sha256: hash(&context),
                };
                let result =
                    plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
                assert_eq!(result.original, source);
                assert_eq!(result.context, context);
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    format!(
                        "{class}/{} refused: {:?}",
                        case["activity"], result.report.refusal
                    )
                })?;
                assert_eq!(
                    serde_json::from_str::<Value>(candidate)?,
                    case["expected"],
                    "{class}/{}",
                    case["activity"]
                );
                assert!(
                    result
                        .report
                        .target_validation
                        .as_ref()
                        .is_some_and(|v| v.structure_valid())
                );
                let fresh = result
                    .report
                    .fresh_records
                    .as_ref()
                    .ok_or("fresh report missing")?;
                assert!(fresh.unconverted_source_paths.is_empty());
                assert_eq!(fresh.roots.len(), 4);
                let pairs = fresh
                    .fields
                    .iter()
                    .map(|p| (p.source.as_str(), p.target.as_str()))
                    .collect::<BTreeMap<_, _>>();
                let members = [
                    ("value", "payload"),
                    ("encoding_id", "payload_encoding"),
                    ("encoding", "payload_encoding_label"),
                    ("format_id", "capture_format"),
                    ("format", "capture_format_label"),
                    ("source_id", "capture_source"),
                    ("source", "capture_source_label"),
                    ("start_offset", "start_offset"),
                    ("end_offset", "end_offset"),
                    ("sequence_number", "sequence_number"),
                ];
                for (i, packet) in case["source"]["packet_list"]
                    .as_array()
                    .ok_or("packet array missing")?
                    .iter()
                    .enumerate()
                {
                    for (member, target) in members {
                        if packet.get(member).is_none() {
                            continue;
                        }
                        let target = if member.ends_with("_id")
                            && matches!(packet[member].as_u64(), Some(0 | 99))
                        {
                            format!("{target}_unmapped_code")
                        } else {
                            target.to_owned()
                        };
                        let source_pointer = format!("/packet_list/{i}/{member}");
                        let target_pointer = format!("/event/ecspect/packet/{}/{target}", i + 1);
                        assert_eq!(
                            pairs.get(source_pointer.as_str()).copied(),
                            Some(target_pointer.as_str()),
                            "{class} {source_pointer}"
                        );
                    }
                }
                let report = serde_json::to_value(&result.report)?;
                let warnings = report["source_advisories"]
                    .as_array()
                    .ok_or("warnings missing")?;
                let expected = case["expected_advisories"]
                    .as_array()
                    .ok_or("expected warnings missing")?;
                assert_eq!(warnings.len(), expected.len());
                for (actual, expected) in warnings.iter().zip(expected) {
                    for (key, value) in expected.as_object().ok_or("expected warning missing")? {
                        assert_eq!(&actual[key], value, "{class} warning {key}");
                    }
                    assert!(actual["meaning"].as_str().is_some_and(|s| !s.is_empty()));
                }
                assert!(!serde_json::to_string(warnings)?.contains("Producer Base64 wording"));
                let retry =
                    plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
                assert_eq!(result.candidate, retry.candidate);
                assert_eq!(report, serde_json::to_value(&retry.report)?);
                count += 1;
                verified += 1;
            }
            println!("{class}: {count} independent cases passed with exact reports and retry");
        }
    }
    assert_eq!(verified, 125);
    Ok(())
}
