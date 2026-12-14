//! Native long output must not become a floating JSON number in downstream readers.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociatedLinkedRecordPlan, AssociationDeclaration, OccurrencePair},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
#[test]
fn linked_integer_output_is_exact_for_standard_json_readers() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/as-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/as-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois_as"},"threat":{"indicator":[{"id":["A"],"name":"a.test","type":"domain-name"}]}}),
    )?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    for (token, expected) in [
        ("6.4512e4", 64512_i64),
        ("9.007199254740993e15", 9007199254740993_i64),
    ] {
        let source=r#"{"class_uid":5021,"osint":[{"uid":"A","whois":{"domain":"a.test","autonomous_system":{"number":NUMBER}}}]}"#.replace("NUMBER",token).into_bytes();
        let association = AssociationDeclaration {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
            pairs: vec![OccurrencePair {
                source: "/osint/0".into(),
                target: "/threat/indicator/0".into(),
            }],
        };
        let out = plan
            .project(&source, &context, &association)
            .map_err(|e| Error::Invalid(format!("integer projection {e:?}")))?;
        let decoded: Value = serde_json::from_str(&out.candidate)?;
        assert_eq!(
            decoded["entity"]["target"][0]["ecspect"]["whois"]["as"]["number"].as_i64(),
            Some(expected),
            "native long must remain an integer for downstream JSON readers"
        );
    }
    Ok(())
}
