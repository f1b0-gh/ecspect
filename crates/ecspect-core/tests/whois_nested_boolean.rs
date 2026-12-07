//! Boolean-only scalar owners must retain their own requiredness and shape.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{FreshLinkedRecordPlan, FreshRecordPreconditions},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
#[test]
fn nested_boolean_requires_scalar_ancestry_and_its_own_presence_plan() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let mut reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/geo-reference.json"
    ))?;
    reference["objects"]["domain_contact"]["attributes"]["flags"] = json!({"type":"object_t","object_type":"flags","requirement":"optional","description":"Independent scalar flags."});
    reference["objects"]["flags"] = json!({"attributes":{"active":{"type":"boolean_t","requirement":"required","description":"Reported on-premises flag."}}});
    let mut declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/fresh-declaration.json"
    ))?;
    declaration["linked_records"][0]["linked_records"][0]["booleans"] =
        json!([{"source":"flags.active","target":"ecspect.location.is_on_premises"}]);
    let plan =
        FreshLinkedRecordPlan::compile(&declaration, &reference, "osint_inventory_info", &native)?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"}}),
    )?;
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    for (flags, accepted) in [
        (None, true),
        (Some(json!({"active":false})), true),
        (Some(json!({"active":true})), true),
        (Some(json!({})), false),
        (Some(json!(null)), false),
        (Some(json!([])), false),
        (Some(json!({"active":"false"})), false),
        (Some(json!({"active":null})), false),
    ] {
        let mut raw = json!({"class_uid":5021,"osint":[{"type_id":2,"value":"example.test","whois":{"domain_contacts":[{"type_id":1}]}}]});
        if let Some(flags) = &flags {
            raw["osint"][0]["whois"]["domain_contacts"][0]["flags"] = flags.clone();
        }
        let source = serde_json::to_vec(&raw)?;
        let result = plan.project(
            &source,
            &context,
            &FreshRecordPreconditions {
                source_sha256: hash(&source),
                context_sha256: hash(&context),
            },
        );
        assert_eq!(result.is_ok(), accepted, "flags={flags:?}");
        if let Ok(out) = result {
            let value: Value = serde_json::from_str(&out.candidate)?;
            if let Some(flags) = flags {
                assert_eq!(
                    value["entity"]["target"][1]["ecspect"]["location"]["is_on_premises"],
                    flags["active"]
                );
            } else {
                assert!(
                    value["entity"]["target"][1]["ecspect"]
                        .get("location")
                        .is_none(),
                    "an absent optional owner must not synthesize a boolean or an empty location"
                );
            }
        }
    }
    for (key, value) in [("is_array", json!(true)), ("type", json!("string_t"))] {
        let mut wrong = reference.clone();
        wrong["objects"]["domain_contact"]["attributes"]["flags"][key] = value;
        assert!(
            FreshLinkedRecordPlan::compile(&declaration, &wrong, "osint_inventory_info", &native)
                .is_err()
        );
    }
    let mut wrong = reference.clone();
    wrong["objects"]["flags"]["attributes"]["active"]["type"] = json!("string_t");
    assert!(
        FreshLinkedRecordPlan::compile(&declaration, &wrong, "osint_inventory_info", &native)
            .is_err()
    );
    Ok(())
}
