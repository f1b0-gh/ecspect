//! Public packet transaction boundaries, including malformed inputs and stale evidence.
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::PathBuf};

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn packet_public_transaction_refuses_invalid_members_and_stale_inputs() -> Result<(), Box<dyn Error>>
{
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = root.join("fixtures/conversion/packet");
    let fixture: Value = serde_json::from_slice(&fs::read(folder.join("fixture.json"))?)?;
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.dhcp_activity.packet_list")?;
    let context = serde_json::to_vec(&fixture["context"])?;
    let mut bad_lists = vec![
        Value::Null,
        json!({"value":"raw"}),
        json!("raw"),
        json!([null]),
        json!([42]),
        json!([{}]),
    ];
    for (member, bad) in [
        ("value", Value::Null),
        ("value", json!(42)),
        ("start_offset", json!(1.5)),
        ("end_offset", json!(9223372036854775808_u64)),
        ("sequence_number", Value::Null),
        ("sequence_number", json!("42")),
        ("encoding_id", json!(77)),
        ("encoding_id", json!(-1)),
        ("format_id", json!(1.5)),
        ("source_id", Value::Null),
        ("encoding", json!(42)),
        ("format", Value::Null),
        ("source", json!([])),
        ("encoding_id", json!(99)),
        ("format_id", json!(99)),
        ("source_id", json!(99)),
    ] {
        let mut packet = json!({"value":"raw"});
        packet[member] = bad;
        bad_lists.push(json!([packet]));
    }
    for packets in &bad_lists {
        let source =
            serde_json::to_vec(&json!({"class_uid":4004,"activity_id":1,"packet_list":packets}))?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        let result =
            plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
        assert!(result.candidate.is_none(), "admitted {packets}");
        assert!(
            matches!(result.report.refusal, Some(Refusal::SourceValue)),
            "{packets}: {:?}",
            result.report.refusal
        );
        assert_eq!(result.original, source);
        assert_eq!(result.context, context);
    }
    let source = serde_json::to_vec(
        &json!({"class_uid":4004,"activity_id":1,"packet_list":[{"value":"raw"}]}),
    )?;
    for proof in [
        None,
        Some(FreshRecordPreconditions {
            source_sha256: "0".repeat(64),
            context_sha256: hash(&context),
        }),
        Some(FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: "0".repeat(64),
        }),
    ] {
        let result =
            plan.project_with_evidence(&source, &context, &BTreeMap::new(), proof.as_ref())?;
        assert!(result.candidate.is_none());
        assert!(matches!(result.report.refusal, Some(Refusal::Association)));
        assert_eq!(result.original, source);
        assert_eq!(result.context, context);
    }
    // This native profile requires an array even for an existing singleton.
    // Unknown UID content stays in the original and the unconverted-path report.
    let mut singleton = fixture["context"].clone();
    singleton["event"]["ecspect"]["packet"] = json!({"payload":"raw"});
    let invalid_context = serde_json::to_vec(&singleton)?;
    let source = serde_json::to_vec(
        &json!({"class_uid":4004,"activity_id":1,"packet_list":[{"value":"raw","uid":"not a declared packet member"}]}),
    )?;
    let invalid_proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&invalid_context),
    };
    let refused = plan.project_with_evidence(
        &source,
        &invalid_context,
        &BTreeMap::new(),
        Some(&invalid_proof),
    )?;
    assert!(refused.candidate.is_none());
    assert!(matches!(
        refused.report.refusal,
        Some(Refusal::ContextShape)
    ));
    assert_eq!(refused.original, source);
    assert_eq!(refused.context, invalid_context);
    singleton["event"]["ecspect"]["packet"] = json!([{ "payload": "raw" }]);
    let context = serde_json::to_vec(&singleton)?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&context),
    };
    let result = plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| format!("valid array context refused: {:?}", result.report.refusal))?;
    let mut expected = singleton;
    expected["event"]["ecspect"]["packet"] = json!([{"payload":"raw"},{"payload":"raw"}]);
    assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    let report = result
        .report
        .fresh_records
        .as_ref()
        .ok_or("fresh report missing")?;
    assert_eq!(report.unconverted_source_paths, ["/packet_list/0/uid"]);
    assert!(report.context_relocations.is_empty());
    assert!(
        result
            .report
            .target_validation
            .as_ref()
            .is_some_and(|v| v.structure_valid())
    );
    println!(
        "{} malformed inputs, three missing/stale proofs, invalid singleton context and undeclared UID checked",
        bad_lists.len()
    );
    Ok(())
}
