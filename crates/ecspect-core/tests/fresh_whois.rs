//! UID-less OSINT records are created, never matched by equal values or array positions.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{FreshLinkedRecordPlan, FreshRecordPreconditions},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn preconditions(source: &[u8], context: &[u8]) -> FreshRecordPreconditions {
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
fn fresh_osint_without_uid_preserves_occurrences_and_requires_original_input_hashes()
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
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.fresh_whois"},"sentinel":9007199254740993_u64}),
    )?;
    let source = serde_json::to_vec(&json!({"class_uid":5021,"osint":[
        {"type_id":2,"type":"Domain","value":"same.test","name":"dns.question.name","whois":{"domain":"same.test","domain_contacts":[{"type_id":1,"location":{"country":"CH","lat":48}},{"type_id":2,"location":{"country":"US","long":-71}}]}},
        {"type_id":2,"value":"same.test","whois":{"domain":"same.test"}},
        {"type_id":2,"value":"same.test","uid":"duplicate"},{"type_id":2,"value":"same.test","uid":"duplicate"}
    ]}))?;
    let request = preconditions(&source, &context);
    let out = plan
        .project(&source, &context, &request)
        .map_err(|e| Error::Invalid(format!("fresh OSINT {e:?}")))?;
    let value: Value = serde_json::from_str(&out.candidate)?;
    assert_eq!(
        value["threat"]["indicator"].as_array().map(Vec::len),
        Some(4)
    );
    assert!(value["threat"]["indicator"][0].get("id").is_none());
    assert_eq!(
        value["threat"]["indicator"][0]["ecspect"]["indicator"]["source_attribute"],
        "dns.question.name"
    );
    assert_eq!(value["threat"]["indicator"][0]["name"], "same.test");
    assert_eq!(value["threat"]["indicator"][2]["id"], json!(["duplicate"]));
    assert_eq!(value["threat"]["indicator"][3]["id"], json!(["duplicate"]));
    assert_eq!(out.roots.len(), 4);
    assert!(
        out.fields
            .iter()
            .any(|p| p.source == "/osint/2/uid" && p.target == "/threat/indicator/2/id/0")
    );
    assert_eq!(
        value["entity"]["target"][1]["ecspect"]["location"]["partial_coordinates"]["latitude"],
        "48"
    );
    assert_eq!(
        value["entity"]["target"][2]["ecspect"]["location"]["partial_coordinates"]["longitude"],
        "-71"
    );
    for index in [1, 2] {
        assert!(
            value["entity"]["target"][index]["ecspect"]["domain_contact"]["geo"]
                .get("location")
                .is_none()
        );
    }
    assert!(out.candidate.contains("9007199254740993"));
    let replay = plan
        .project(&source, &context, &request)
        .map_err(|e| Error::Invalid(format!("original-input replay {e:?}")))?;
    assert_eq!(replay.candidate, out.candidate);
    assert!(
        plan.project(&source, out.candidate.as_bytes(), &request)
            .is_err()
    );
    let hashes = preconditions(&source, out.candidate.as_bytes());
    assert_eq!(out.candidate_sha256, hashes.context_sha256);
    let mut populated: Value = serde_json::from_slice(&context)?;
    populated["threat"] =
        json!({"indicator":[{"name":"same.test","type":"domain-name","id":["existing"]}]});
    let populated = serde_json::to_vec(&populated)?;
    let appended = plan
        .project(&source, &populated, &preconditions(&source, &populated))
        .map_err(|e| Error::Invalid(format!("append {e:?}")))?;
    let appended: Value = serde_json::from_str(&appended.candidate)?;
    assert_eq!(
        appended["threat"]["indicator"].as_array().map(Vec::len),
        Some(5)
    );
    assert_eq!(
        appended["threat"]["indicator"][0]["id"],
        json!(["existing"])
    );
    assert_eq!(
        appended["ecspect"]["target"]["indicator_whois_link"][0]["indicator_ref"],
        "/threat/indicator/1"
    );
    for item in [
        json!({"value":"x"}),
        json!({"type_id":2}),
        json!({"type_id":2,"value":"x","uid":null}),
        json!({"type_id":2,"value":"x","type":"wrong"}),
        json!({"type_id":15,"value":"x"}),
        json!({"type_id":99,"value":"x"}),
    ] {
        let bad = serde_json::to_vec(
            &json!({"class_uid":5021,"osint":[{"type_id":2,"value":"valid.test"},item]}),
        )?;
        assert!(
            plan.project(&bad, &context, &preconditions(&bad, &context))
                .is_err()
        );
    }
    let root_only = serde_json::to_vec(
        &json!({"class_uid":5021,"osint":[{"type_id":2,"value":"no-whois.test"}]}),
    )?;
    let only = plan
        .project(&root_only, &context, &preconditions(&root_only, &context))
        .map_err(|e| Error::Invalid(format!("root-only {e:?}")))?;
    let only: Value = serde_json::from_str(&only.candidate)?;
    assert_eq!(only["threat"]["indicator"][0]["name"], "no-whois.test");
    assert!(only.get("entity").is_none());
    Ok(())
}
