//! Linked-record enumeration uses source captions and actual scoped native authority.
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
fn linked_enumerations_keep_known_unmapped_and_label_only_distinct() -> Result<(), Error> {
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
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-26T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},"threat":{"indicator":[{"id":["A"],"name":"example.test","type":"domain-name"}]}}),
    )?;
    for (whois, want) in [
        (json!({}), json!({})),
        (
            json!({"dnssec_status_id":1,"dnssec_status":"Signed"}),
            json!({"dnssec_status":"signed","dnssec_status_label":"Signed"}),
        ),
        (
            json!({"dnssec_status_id":2}),
            json!({"dnssec_status":"unsigned"}),
        ),
        (
            json!({"dnssec_status_id":0,"dnssec_status":"Unknown"}),
            json!({"dnssec_status_unmapped_code":0,"dnssec_status_label":"Unknown"}),
        ),
        (
            json!({"dnssec_status_id":99,"dnssec_status":"Vendor"}),
            json!({"dnssec_status_unmapped_code":99,"dnssec_status_label":"Vendor"}),
        ),
        (
            json!({"dnssec_status":"A label without a code"}),
            json!({"dnssec_status_label":"A label without a code"}),
        ),
    ] {
        let source =
            serde_json::to_vec(&json!({"class_uid":5021,"osint":[{"uid":"A","whois":whois}]}))?;
        let result = plan
            .project(&source, &context, &proof(&source, &context))
            .map_err(|e| Error::Invalid(format!("enum projection {whois}: {e:?}")))?;
        let value: Value = serde_json::from_str(&result.candidate)?;
        let actual = value["entity"]["target"][0]["ecspect"]
            .get("whois")
            .cloned()
            .unwrap_or(json!({}));
        assert_eq!(actual, want);
        assert!(
            !result
                .unconverted_source_paths
                .iter()
                .any(|p| p.contains("dnssec_status"))
        );
        let replay = plan
            .project(
                &source,
                result.candidate.as_bytes(),
                &proof(&source, result.candidate.as_bytes()),
            )
            .map_err(|e| Error::Invalid(format!("enum replay {e:?}")))?;
        assert_eq!(result.candidate, replay.candidate);
    }
    for whois in [
        json!({"dnssec_status_id":3}),
        json!({"dnssec_status_id":1,"dnssec_status":"Unsigned"}),
        json!({"dnssec_status_id":99}),
        json!({"dnssec_status_id":99,"dnssec_status":" "}),
        json!({"dnssec_status_id":null}),
        json!({"dnssec_status":null}),
        json!({"dnssec_status_id":1.5}),
        json!({"dnssec_status_id":"1"}),
    ] {
        let source =
            serde_json::to_vec(&json!({"class_uid":5021,"osint":[{"uid":"A","whois":whois}]}))?;
        assert!(
            plan.project(&source, &context, &proof(&source, &context))
                .is_err(),
            "{whois}"
        );
    }
    let mut source_required = reference.clone();
    source_required["objects"]["whois"]["attributes"]["dnssec_status_id"]["requirement"] =
        json!("required");
    let required = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &source_required,
        "osint_inventory_info",
        &native,
    )?;
    let source = serde_json::to_vec(
        &json!({"class_uid":5021,"osint":[{"uid":"A","whois":{"dnssec_status":"Signed"}}]}),
    )?;
    assert!(
        required
            .project(&source, &context, &proof(&source, &context))
            .is_err()
    );
    for (path, value) in [
        (
            "/linked_records/0/enumerations/0/known_values",
            json!([{"source_id":1,"target_value":"signed"}]),
        ),
        (
            "/linked_records/0/enumerations/0/known_values",
            json!([{"source_id":1,"target_value":"signed"},{"source_id":2,"target_value":"not_native"}]),
        ),
        (
            "/linked_records/0/enumerations/0/target_label",
            json!("name"),
        ),
        (
            "/linked_records/0/enumerations/0/target_unmapped",
            json!("ecspect.whois.dnssec_status"),
        ),
        (
            "/linked_records/0/enumerations/0/source_label",
            json!("registrar"),
        ),
    ] {
        let mut bad = declaration.clone();
        *bad.pointer_mut(path)
            .ok_or_else(|| Error::Invalid("enum fixture path".into()))? = value;
        assert!(
            AssociatedLinkedRecordPlan::compile(&bad, &reference, "osint_inventory_info", &native)
                .is_err(),
            "{path}"
        );
    }
    Ok(())
}
