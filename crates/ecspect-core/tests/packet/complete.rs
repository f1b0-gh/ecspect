//! Independent complete packet example through the registered public SDK.
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
    raw_document::RawDocument,
    validation::ValidationPlan,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::PathBuf};

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|value| format!("{value:02x}"))
        .collect()
}

#[test]
fn complete_packets_preserve_capture_facts_and_occurrences() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = root.join("fixtures/conversion/packet");
    let fixture: Value = serde_json::from_slice(&fs::read(folder.join("fixture.json"))?)?;
    let selection = serde_json::from_value(
        json!({"kind":"event", "definition":"events/network/network",
        "activity":"protocol_exchange", "profiles":["profiles/network/packet_source_context"]}),
    )?;
    let catalogue = Catalogue::load(&root)?;
    let native = ValidationPlan::compile(&catalogue, &selection)?;
    let expected = serde_json::to_vec(&fixture["expected"])?;
    let checked = native.validate(&RawDocument::parse(&expected)?);
    assert!(
        checked.structure_valid(),
        "independent expected event: {checked:?}"
    );
    println!("complete independent packet expectation is native-valid");
    let plan = ConversionPlan::load(&catalogue, "ocsf.dhcp_activity.packet_list")?;
    let source = serde_json::to_vec(&fixture["source"])?;
    let context = serde_json::to_vec(&fixture["context"])?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&context),
    };
    let result = plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        format!(
            "complete packet conversion refused: {:?}",
            result.report.refusal
        )
    })?;
    let actual: Value = serde_json::from_str(candidate)?;
    assert_eq!(actual, fixture["expected"]);
    assert_eq!(
        actual["event"]["ecspect"]["packet"]
            .as_array()
            .map(Vec::len),
        Some(5)
    );
    let report = result
        .report
        .fresh_records
        .as_ref()
        .ok_or("missing fresh report")?;
    assert!(report.unconverted_source_paths.is_empty());
    for (index, packet) in fixture["source"]["packet_list"]
        .as_array()
        .ok_or("source array missing")?
        .iter()
        .enumerate()
    {
        for field in packet.as_object().ok_or("source packet missing")?.keys() {
            let pointer = format!("/packet_list/{index}/{field}");
            assert!(
                report.fields.iter().any(|pair| pair.source == pointer),
                "missing report: {pointer}"
            );
        }
    }
    let retry = plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
    assert_eq!(retry.candidate, result.candidate);
    assert_eq!(
        serde_json::to_value(retry.report)?,
        serde_json::to_value(result.report)?
    );
    println!("all packet fields, exact offsets, duplicate occurrences and retry match");

    Ok(())
}
