//! Contact arrays retain source occurrences without inferring identity from equal values.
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
fn fresh_contact_arrays_preserve_multiplicity_presence_and_atomic_refusals() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/contacts-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/contacts-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-26T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},"threat":{"indicator":[{"id":["A"],"name":"example.test","type":"domain-name"}]}}),
    )?;
    let source = serde_json::to_vec(
        &json!({"class_uid":5021,"osint":[{"uid":"A","whois":{"domain_contacts":[{"type_id":1,"name":"same","email_addr":"a@example.test"},{"type_id":1,"name":"same","email_addr":"a@example.test"},{"type_id":3,"uid":"C","phone_number":"+33 123"}]}}]}),
    )?;
    let output = plan
        .project(&source, &context, &proof(&source, &context))
        .map_err(|e| Error::Invalid(format!("fresh contacts {e:?}")))?;
    let actual: Value = serde_json::from_str(&output.candidate)?;
    assert_eq!(
        actual["entity"]["target"],
        json!([
            {"ecspect":{"context":{"role":"whois"},"whois":{"contacts_reported":true}}},
            {"name":"same","sub_type":"registrant","ecspect":{"context":{"role":"domain_contact"},"domain_contact":{"email":"a@example.test"}}},
            {"name":"same","sub_type":"registrant","ecspect":{"context":{"role":"domain_contact"},"domain_contact":{"email":"a@example.test"}}},
            {"id":"C","sub_type":"technical","ecspect":{"context":{"role":"domain_contact"},"domain_contact":{"phone":"+33 123"}}}
        ])
    );
    assert_eq!(
        actual["ecspect"]["target"]["whois_contact_link"],
        json!([
            {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/1"},
            {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/2"},
            {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/3"}
        ])
    );
    assert!(
        !output
            .unconverted_source_paths
            .iter()
            .any(|s| s.contains("domain_contacts"))
    );
    assert!(
        plan.project(
            &source,
            output.candidate.as_bytes(),
            &proof(&source, output.candidate.as_bytes())
        )
        .is_err(),
        "existing contact association cannot be guessed from position"
    );
    for (whois, present) in [(json!({}), false), (json!({"domain_contacts":[]}), true)] {
        let source =
            serde_json::to_vec(&json!({"class_uid":5021,"osint":[{"uid":"A","whois":whois}]}))?;
        let result = plan
            .project(&source, &context, &proof(&source, &context))
            .map_err(|e| Error::Invalid(format!("empty contacts {e:?}")))?;
        let actual: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(actual["entity"]["target"].as_array().map(Vec::len), Some(1));
        assert_eq!(
            actual["entity"]["target"][0]["ecspect"]["whois"]
                .get("contacts_reported")
                .is_some(),
            present
        );
        assert!(
            actual["ecspect"]["target"]
                .get("whois_contact_link")
                .is_none()
        );
    }
    for contacts in [
        json!(null),
        json!({}),
        json!([null]),
        json!([{"type_id":1},{}]),
        json!([{"type_id":1},{"type_id":3,"type":"Billing"}]),
        json!([{"type_id":1},{"type_id":99}]),
        json!([{"type_id":1},{"type_id":5,"email_addr":"not-an-email"}]),
        Value::Array(vec![json!({"type_id":1}); 4097]),
    ] {
        let source = serde_json::to_vec(
            &json!({"class_uid":5021,"osint":[{"uid":"A","whois":{"domain_contacts":contacts}}]}),
        )?;
        assert!(
            plan.project(&source, &context, &proof(&source, &context))
                .is_err()
        );
    }
    Ok(())
}
