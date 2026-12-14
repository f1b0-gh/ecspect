#![forbid(unsafe_code)]
use ecspect_core::conversion::SourceOwnedRecordPlan;
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
fn reference() -> Result<Value, Error> {
    let mut reference: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/attack-export/source-reference.json"
    ))?;
    reference["dictionary"] = json!({"types":{"attributes":{"url_t":serde_json::from_str::<Value>(include_str!("../../../fixtures/conversion/attack-export/url-type.json"))?}}});
    Ok(reference)
}
#[test]
fn complete_attack_occurrences_preserve_associations_replay_and_atomic_refusals()
-> Result<(), Error> {
    let root = &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(root)?,
        &Selection::Event {
            definition: "events/messaging/email".into(),
            activity: "send".into(),
            profiles: vec!["profiles/messaging/email_source_context".into()],
        },
    )?;
    let expected = include_str!("../../../fixtures/conversion/attack-export/expected.json");
    let report = native.validate_raw(expected.as_bytes())?;
    assert!(report.structure_valid(), "native expected: {report:?}");
    eprintln!("independent complete expected event passes native/ECS validation");
    let reference = reference()?;
    let group: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/attack-export/declaration.json"
    ))?;
    let declaration = group["source_owned_groups"][0]["records"].clone();
    let plan = SourceOwnedRecordPlan::compile(&declaration, &reference, &native)?;
    let raw = include_str!("../../../fixtures/conversion/attack-export/source.json");
    let source = RawDocument::parse(raw.as_bytes())?;
    let text = include_str!("../../../fixtures/conversion/attack-export/context.json");
    let context = RawDocument::parse(text.as_bytes())?;
    let result = plan.project(source.root(), &context);
    assert!(result.is_ok(), "source-owned construction: {result:?}");
    let result = result.map_err(|r| Error::Invalid(format!("projection: {r:?}")))?;
    let value: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(value, serde_json::from_str::<Value>(expected)?);
    let unique: std::collections::BTreeSet<_> = result
        .fields
        .iter()
        .map(|p| (&p.source, &p.target))
        .collect();
    assert_eq!(
        unique.len(),
        result.fields.len(),
        "duplicate provenance pairs"
    );
    let rendered = RawDocument::parse(result.candidate.as_bytes())?;
    let replay = plan
        .project(source.root(), &rendered)
        .map_err(|r| Error::Invalid(format!("replay: {r:?}")))?;
    assert_eq!(replay.candidate, result.candidate);
    // Equal primitive values may share storage; distinct attack records remain distinct.
    assert_eq!(
        value["event"]["ecspect"]["attacks"]
            .as_array()
            .map(Vec::len),
        Some(3)
    );
    assert_eq!(
        value["event"]["ecspect"]["attacks"][1],
        value["event"]["ecspect"]["attacks"][2]
    );
    for bad_source in [
        r#"[{"tactic":{"name":"n","uid_numeric":7}}]"#,
        r#"[{"tactic":{"uid":"A"}},{"technique":{}}]"#,
        r#"[{"tactic":{"uid":"A"},"extra":1}]"#,
        r#"null"#,
        r#"[{"tactics":[{"uid":"A"}]}]"#,
    ] {
        let doc = RawDocument::parse(bad_source.as_bytes())?;
        assert!(plan.project(doc.root(), &context).is_err(), "{bad_source}");
    }
    for pointer in [
        "/threat/technique/id/0",
        "/threat/tactic/name/99",
        "/related/ip/0",
    ] {
        let mut bad = value.clone();
        bad["event"]["ecspect"]["attacks"][0]["tactic"]["name_ref"] = json!(pointer);
        let bytes = serde_json::to_vec(&bad)?;
        let doc = RawDocument::parse(&bytes)?;
        assert!(
            plan.project(source.root(), &doc).is_err(),
            "foreign reference {pointer}"
        );
    }
    let mut unlinked = value.clone();
    unlinked["ecspect"]["target"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("event");
    let bytes = serde_json::to_vec(&unlinked)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        plan.project(source.root(), &doc).is_err(),
        "equal unlinked records must not become identity"
    );
    // Exact raw number spellings survive untouched context branches.
    let exact_context = text.replacen("{", "{\"opaque_number\":1.00000000000000000000000001,", 1);
    let exact = RawDocument::parse(exact_context.as_bytes())?;
    let converted = plan
        .project(source.root(), &exact)
        .map_err(|r| Error::Invalid(format!("exact context: {r:?}")))?;
    let doc = RawDocument::parse(converted.candidate.as_bytes())?;
    assert_eq!(
        doc.root()
            .get("opaque_number")
            .and_then(|n| n.number_token()),
        Some("1.00000000000000000000000001")
    );
    // Reuse the exact reference already present, even with duplicate primitive values.
    let mut duplicate = value.clone();
    duplicate["threat"]["tactic"]["name"] = json!(["Recon", "Old", "Recon"]);
    duplicate["event"]["ecspect"]["attacks"][1]["tactic"]["name_ref"] =
        json!("/threat/tactic/name/2");
    let bytes = serde_json::to_vec(&duplicate)?;
    let doc = RawDocument::parse(&bytes)?;
    let converted = plan
        .project(source.root(), &doc)
        .map_err(|r| Error::Invalid(format!("explicit duplicate reference: {r:?}")))?;
    assert_eq!(
        serde_json::from_str::<Value>(&converted.candidate)?,
        duplicate
    );
    // Existing pools remain in place; new records get the correct shifted indices.
    let mut seeded: Value = serde_json::from_str(text)?;
    seeded["threat"] = json!({"tactic":{"name":["prior","Recon"]}});
    let bytes = serde_json::to_vec(&seeded)?;
    let doc = RawDocument::parse(&bytes)?;
    let converted = plan
        .project(source.root(), &doc)
        .map_err(|r| Error::Invalid(format!("preseeded pool: {r:?}")))?;
    let seeded: Value = serde_json::from_str(&converted.candidate)?;
    assert_eq!(
        seeded["threat"]["tactic"]["name"],
        json!(["prior", "Recon", "Old"])
    );
    assert_eq!(
        seeded["event"]["ecspect"]["attacks"][0]["tactic"]["name_ref"],
        "/threat/tactic/name/1"
    );
    let empty = RawDocument::parse(b"[]")?;
    let converted = plan
        .project(empty.root(), &context)
        .map_err(|r| Error::Invalid(format!("empty collection: {r:?}")))?;
    let empty_value: Value = serde_json::from_str(&converted.candidate)?;
    assert_eq!(empty_value["event"]["ecspect"]["attacks"], json!([]));
    let oversized = format!("[{}]", vec![r#"{"tactic":{"name":"n"}}"#; 4097].join(","));
    let oversized = RawDocument::parse(oversized.as_bytes())?;
    assert!(plan.project(oversized.root(), &context).is_err());
    let mut wrong = declaration.clone();
    wrong["children"][0]["fields"][0]["binding"] = json!("event_attack_occurrences");
    assert!(SourceOwnedRecordPlan::compile(&wrong, &reference, &native).is_err());
    let mut incomplete = declaration.clone();
    incomplete["fields"] = json!([]);
    assert!(SourceOwnedRecordPlan::compile(&incomplete, &reference, &native).is_err());
    let mut owner = declaration.clone();
    owner["children"][0]["source_object"] = json!("technique");
    assert!(SourceOwnedRecordPlan::compile(&owner, &reference, &native).is_err());
    // Explicitly enlarged parser limits must not enlarge the constructor's budget.
    let large_context = text.replace("raw retained", &"x".repeat(1024 * 1024));
    let limits = ecspect_core::raw_document::Limits {
        max_bytes: 3 * 1024 * 1024,
        ..Default::default()
    };
    let large_context = RawDocument::parse_with_limits(large_context.as_bytes(), limits)?;
    assert!(matches!(
        plan.project(source.root(), &large_context),
        Err(ecspect_core::conversion::Refusal::OutputLimit)
    ));
    let large_source = format!(
        r#"[{{"tactic":{{"name":"{}"}}}}]"#,
        "x".repeat(2 * 1024 * 1024)
    );
    let large_source = RawDocument::parse_with_limits(large_source.as_bytes(), limits)?;
    assert!(matches!(
        plan.project(large_source.root(), &context),
        Err(ecspect_core::conversion::Refusal::OutputLimit)
    ));
    if let Ok(output) = std::env::var("ATTACK_RESULT_DIR") {
        let output = std::path::Path::new(&output);
        std::fs::write(output.join("converted.json"), &result.candidate)?;
        std::fs::write(
            output.join("field-pairs.json"),
            serde_json::to_vec_pretty(&result.fields)?,
        )?;
    }
    Ok(())
}
