//! A valid native graph cannot justify merging distinct source WHOIS occurrences.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociatedLinkedRecordPlan, AssociationDeclaration, OccurrencePair},
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[test]
fn distinct_source_whois_occurrences_cannot_reuse_one_native_target() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/linked-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/linked-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let source = serde_json::to_vec(
        &json!({"class_uid":5021,"osint":[{"uid":"A","whois":{}},{"uid":"B","whois":{}}]}),
    )?;
    let context = serde_json::to_vec(&json!({"@timestamp":"2026-11-26T12:00:00Z",
        "event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},
        "threat":{"indicator":[{"id":["A"],"name":"first.example","type":"domain-name"},{"id":["B"],"name":"second.example","type":"domain-name"}]},
        "entity":{"target":[{"ecspect":{"context":{"role":"whois"}}}]},
        "ecspect":{"target":{"indicator_whois_link":[
            {"indicator_ref":"/threat/indicator/0","whois_ref":"/entity/target/0"},
            {"indicator_ref":"/threat/indicator/1","whois_ref":"/entity/target/0"}
        ]}}
    }))?;
    assert!(
        native
            .validate(&RawDocument::parse(&context)?)
            .structure_valid()
    );
    let proof = AssociationDeclaration {
        source_sha256: Sha256::digest(&source)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        context_sha256: Sha256::digest(&context)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        pairs: vec![
            OccurrencePair {
                source: "/osint/0".into(),
                target: "/threat/indicator/0".into(),
            },
            OccurrencePair {
                source: "/osint/1".into(),
                target: "/threat/indicator/1".into(),
            },
        ],
    };
    let mut distinct: Value = serde_json::from_slice(&context)?;
    distinct["entity"]["target"] = json!([
        {"ecspect":{"context":{"role":"whois"}}},
        {"ecspect":{"context":{"role":"whois"}}}
    ]);
    distinct["ecspect"]["target"]["indicator_whois_link"][1]["whois_ref"] =
        json!("/entity/target/1");
    let distinct = serde_json::to_vec(&distinct)?;
    let mut distinct_proof = proof.clone();
    distinct_proof.context_sha256 = Sha256::digest(&distinct)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(
        plan.project(&source, &distinct, &distinct_proof).is_ok(),
        "distinct UID-less WHOIS records are valid"
    );
    assert!(
        plan.project(&source, &context, &proof).is_err(),
        "two source singleton occurrences must not collapse into one native record"
    );
    Ok(())
}
