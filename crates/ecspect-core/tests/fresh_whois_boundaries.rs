//! Exhaustive source types, guarded fresh appends and invalid original reference graphs.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{FreshLinkedRecordPlan, FreshRecordPreconditions},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn guard(source: &[u8], context: &[u8]) -> FreshRecordPreconditions {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    FreshRecordPreconditions {
        source_sha256: hash(source),
        context_sha256: hash(context),
    }
}
#[test]
fn fresh_roots_cover_source_types_without_inventing_subtypes_and_refuse_invalid_prestate()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/geo-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/fresh-declaration.json"
    ))?;
    let plan =
        FreshLinkedRecordPlan::compile(&declaration, &reference, "osint_inventory_info", &native)?;
    let base = json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.fresh_whois"}});
    let context = serde_json::to_vec(&base)?;
    for (id, caption, native_type) in [
        (0, "Unknown", None),
        (1, "IP Address", None),
        (2, "Domain", Some("domain-name")),
        (3, "Hostname", None),
        (4, "Hash", None),
        (5, "URL", Some("url")),
        (6, "User Agent", None),
        (7, "Digital Certificate", Some("x509-certificate")),
        (8, "Email", Some("email-message")),
        (9, "Email Address", Some("email-addr")),
        (10, "Vulnerability", None),
        (11, "File", Some("file")),
        (12, "Registry Key", Some("windows-registry-key")),
        (13, "Registry Value", None),
        (14, "Command Line", None),
        (99, "Reported custom type", None),
    ] {
        let source = serde_json::to_vec(
            &json!({"class_uid":5021,"osint":[{"type_id":id,"type":caption,"value":"reported indicator"}]}),
        )?;
        let out = plan
            .project(&source, &context, &guard(&source, &context))
            .map_err(|e| Error::Invalid(format!("type {id}: {e:?}")))?;
        let value: Value = serde_json::from_str(&out.candidate)?;
        let indicator = &value["threat"]["indicator"][0];
        assert_eq!(indicator["type"].as_str(), native_type);
        assert_eq!(
            indicator["ecspect"]["indicator_source"]["type_label"],
            caption
        );
        if native_type.is_none() {
            assert_eq!(
                indicator["ecspect"]["indicator_source"]["type_unmapped_code"],
                id
            );
        } else {
            assert!(
                indicator["ecspect"]["indicator_source"]
                    .get("type_unmapped_code")
                    .is_none()
            );
        }
    }
    let source = serde_json::to_vec(
        &json!({"class_uid":5021,"osint":[{"type_id":2,"value":"new.test","whois":{"domain":"new.test"}}]}),
    )?;
    let mut bad_hash = guard(&source, &context);
    bad_hash.source_sha256 = "0".repeat(64);
    assert!(plan.project(&source, &context, &bad_hash).is_err());
    let mut bad_hash = guard(&source, &context);
    bad_hash.context_sha256 = "0".repeat(64);
    assert!(plan.project(&source, &context, &bad_hash).is_err());
    let mut dangling = base.clone();
    dangling["entity"] =
        json!({"target":[{"name":"trap.test","ecspect":{"context":{"role":"whois"}}}]});
    dangling["ecspect"] = json!({"target":{"indicator_whois_link":[{"indicator_ref":"/threat/indicator/0","whois_ref":"/entity/target/0"}]}});
    let dangling = serde_json::to_vec(&dangling)?;
    assert!(
        plan.project(&source, &dangling, &guard(&source, &dangling))
            .is_err(),
        "future root must not repair a dangling original link"
    );
    let mut existing = base.clone();
    existing["threat"] = json!({"indicator":[{"name":"keep.test","type":"domain-name"}]});
    let existing = serde_json::to_vec(&existing)?;
    for empty in [
        json!({"class_uid":5021}),
        json!({"class_uid":5021,"osint":[]}),
    ] {
        let empty = serde_json::to_vec(&empty)?;
        let out = plan
            .project(&empty, &existing, &guard(&empty, &existing))
            .map_err(|e| Error::Invalid(format!("empty {e:?}")))?;
        assert_eq!(out.candidate.as_bytes(), existing);
        assert!(out.roots.is_empty());
        assert!(!out.absent.is_empty() || !out.empty_collections.is_empty());
    }
    for bad in [
        json!({"class_uid":5021,"osint":null}),
        json!({"class_uid":4001,"osint":[]}),
        json!({"class_uid":5021,"osint":[{"type_id":2,"value":"valid.test"},{"type_id":2,"value":"late.test","whois":{"domain_contacts":[{"type_id":1,"location":{"country":"CH","lat":91}}]}}]}),
    ] {
        let bad = serde_json::to_vec(&bad)?;
        assert!(
            plan.project(&bad, &context, &guard(&bad, &context))
                .is_err()
        );
    }
    let too_many = serde_json::to_vec(
        &json!({"class_uid":5021,"osint":vec![json!({"type_id":2,"value":"x"});4097]}),
    )?;
    assert!(
        plan.project(&too_many, &context, &guard(&too_many, &context))
            .is_err()
    );
    for codes in [
        json!([]),
        json!([1, 1]),
        json!([0]),
        json!([99]),
        json!([2]),
    ] {
        let mut bad = declaration.clone();
        bad["enumerations"][0]["preserved_codes"] = codes;
        assert!(
            FreshLinkedRecordPlan::compile(&bad, &reference, "osint_inventory_info", &native)
                .is_err()
        );
    }
    for targets in [json!([]), json!(["id", "id"]), json!(["missing"])] {
        let mut bad = declaration.clone();
        bad["singleton_text_arrays"] = targets;
        assert!(
            FreshLinkedRecordPlan::compile(&bad, &reference, "osint_inventory_info", &native)
                .is_err()
        );
    }
    let mut bad = declaration.clone();
    bad["fields"][0]["source"] = json!("vendor_name");
    assert!(
        FreshLinkedRecordPlan::compile(&bad, &reference, "osint_inventory_info", &native).is_err(),
        "required source value must be mapped"
    );
    Ok(())
}
