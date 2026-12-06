//! Pinned ECS identifier arrays require explicit array identity mode.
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
fn proof(source: &[u8], context: &[u8]) -> AssociationDeclaration {
    AssociationDeclaration {
        source_sha256: Sha256::digest(source)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        context_sha256: Sha256::digest(context)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        pairs: vec![OccurrencePair {
            source: "/osint/0".into(),
            target: "/threat/indicator/0".into(),
        }],
    }
}
#[test]
fn native_identifier_arrays_are_explicit_and_duplicate_values_are_refused() -> Result<(), Error> {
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
    let mut declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/linked-declaration.json"
    ))?;
    let source = serde_json::to_vec(&json!({"class_uid":5021,"osint":[{"uid":"A","whois":{}}]}))?;
    let context = json!({"@timestamp":"2026-11-26T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},"threat":{"indicator":[{"id":["other","A"],"name":"example.test","type":"domain-name"}]}});
    let bytes = serde_json::to_vec(&context)?;
    assert!(
        native
            .validate(&RawDocument::parse(&bytes)?)
            .structure_valid()
    );
    declaration["target_identity_array"] = json!(false);
    assert!(
        AssociatedLinkedRecordPlan::compile(
            &declaration,
            &reference,
            "osint_inventory_info",
            &native
        )
        .is_err(),
        "scalar identity mode contradicts the pinned native array"
    );
    declaration["target_identity_array"] = json!(true);
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    );
    assert!(
        plan.is_ok(),
        "array identity plan should compile for an array-valued native field"
    );
    let plan = plan?;
    let converted = plan
        .project(&source, &bytes, &proof(&source, &bytes))
        .map_err(|e| Error::Invalid(format!("array identity projection: {e:?}")))?;
    let value: Value = serde_json::from_str(&converted.candidate)?;
    assert_eq!(value["threat"], context["threat"]);
    assert_eq!(
        value["entity"]["target"],
        json!([{"ecspect":{"context":{"role":"whois"}}}])
    );
    assert_eq!(
        value["ecspect"]["target"]["indicator_whois_link"],
        json!([{"indicator_ref":"/threat/indicator/0","whois_ref":"/entity/target/0"}])
    );
    let mut duplicate = context;
    duplicate["threat"]["indicator"][0]["id"] = json!(["A", "A"]);
    let duplicate = serde_json::to_vec(&duplicate)?;
    assert!(
        plan.project(&source, &duplicate, &proof(&source, &duplicate))
            .is_err()
    );
    Ok(())
}
