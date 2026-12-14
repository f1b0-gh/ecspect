//! Independent rejection and replay cases for linked enum contracts.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociatedLinkedRecordPlan, AssociationDeclaration, OccurrencePair},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn proof(source: &[u8], context: &[u8]) -> AssociationDeclaration {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    AssociationDeclaration {
        source_sha256: hash(source),
        context_sha256: hash(context),
        pairs: vec![OccurrencePair {
            source: "/osint/0".into(),
            target: "/threat/indicator/0".into(),
        }],
    }
}
#[test]
fn linked_enum_contracts_refuse_wrong_domains_and_do_not_overwrite_existing_facts()
-> Result<(), Error> {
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
        "../../../fixtures/conversion/whois/enum-declaration.json"
    ))?;
    for (member, value) in [
        ("target_unmapped", json!("ecspect.whois.created_at")),
        ("target_unmapped", json!("ecspect.whois.registrar")),
        (
            "target_unmapped",
            json!("ecspect.domain_contact.unmapped_type_code"),
        ),
        ("target_label", json!("ecspect.whois.contacts_reported")),
        ("target", json!("ecspect.domain_contact.type_label")),
        ("source_label", json!("dnssec_status_id")),
        ("known_values", json!([])),
        (
            "known_values",
            json!([{"source_id":1,"target_value":"signed"},{"source_id":1,"target_value":"unsigned"}]),
        ),
        (
            "known_values",
            json!([{"source_id":1,"target_value":"signed"},{"source_id":2,"target_value":"signed"}]),
        ),
        (
            "known_values",
            json!([{"source_id":99,"target_value":"signed"}]),
        ),
    ] {
        let mut bad = declaration.clone();
        bad["linked_records"][0]["enumerations"][0][member] = value;
        assert!(
            AssociatedLinkedRecordPlan::compile(&bad, &reference, "osint_inventory_info", &native)
                .is_err(),
            "{member}: {bad}"
        );
    }
    for (member, key, value) in [
        ("dnssec_status_id", "is_array", json!(true)),
        ("dnssec_status_id", "is_array", json!("false")),
        ("dnssec_status_id", "requirement", json!(null)),
        ("dnssec_status_id", "type", json!("string_t")),
        ("dnssec_status_id", "sibling", json!("registrar")),
        ("dnssec_status", "enum", json!({})),
        ("dnssec_status", "is_array", json!(true)),
    ] {
        let mut bad = reference.clone();
        bad["objects"]["whois"]["attributes"][member][key] = value;
        assert!(
            AssociatedLinkedRecordPlan::compile(
                &declaration,
                &bad,
                "osint_inventory_info",
                &native
            )
            .is_err(),
            "{member}.{key}"
        );
    }
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-26T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},"threat":{"indicator":[{"id":["A"],"name":"example.test","type":"domain-name"}]}}),
    )?;
    let source = br#"{"class_uid":5021,"osint":[{"uid":"A","whois":{"dnssec_status_id":1e0,"dnssec_status":"Signed"}}]}"#;
    let projected = plan
        .project(source, &context, &proof(source, &context))
        .map_err(|e| Error::Invalid(format!("exact enum: {e:?}")))?;
    let value: Value = serde_json::from_str(&projected.candidate)?;
    assert_eq!(
        value["entity"]["target"][0]["ecspect"]["whois"]["dnssec_status"],
        "signed"
    );
    for whois in [
        json!({}),
        json!({"dnssec_status_id":2}),
        json!({"dnssec_status_id":0}),
        json!({"dnssec_status_id":99,"dnssec_status":"Vendor"}),
    ] {
        let source =
            serde_json::to_vec(&json!({"class_uid":5021,"osint":[{"uid":"A","whois":whois}]}))?;
        let original = projected.candidate.as_bytes();
        assert!(
            plan.project(&source, original, &proof(&source, original))
                .is_err(),
            "must not replace {whois}"
        );
    }
    for whois in [
        json!({"dnssec_status_id":u64::MAX}),
        json!({"dnssec_status_id":-1}),
        json!({"dnssec_status_id":true}),
        json!({"dnssec_status":[]}),
        json!({"dnssec_status":"x".repeat(600_000)}),
    ] {
        let source =
            serde_json::to_vec(&json!({"class_uid":5021,"osint":[{"uid":"A","whois":whois}]}))?;
        assert!(
            plan.project(&source, &context, &proof(&source, &context))
                .is_err()
        );
    }
    let mut required = reference.clone();
    required["objects"]["whois"]["attributes"]["dnssec_status"]["requirement"] = json!("required");
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &required,
        "osint_inventory_info",
        &native,
    )?;
    let source = br#"{"class_uid":5021,"osint":[{"uid":"A","whois":{"dnssec_status_id":1}}]}"#;
    assert!(
        plan.project(source, &context, &proof(source, &context))
            .is_err()
    );
    Ok(())
}
