#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, OccurrencePair, SourceOwnedGroupPlan},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn associations(source: &[u8], context: &[u8]) -> BTreeMap<String, AssociationDeclaration> {
    [
        ("finding_owners", vec![("/finding_info", "/entity")]),
        (
            "indicators_owners",
            vec![
                ("/osint/0", "/threat/indicator/1"),
                ("/osint/1", "/threat/indicator/0"),
            ],
        ),
        (
            "related_owners",
            vec![
                (
                    "/finding_info/related_events/0",
                    "/event/ecspect/related_event/1",
                ),
                (
                    "/finding_info/related_events/1",
                    "/event/ecspect/related_event/0",
                ),
            ],
        ),
    ]
    .into_iter()
    .map(|(id, pairs)| {
        (
            id.into(),
            AssociationDeclaration {
                source_sha256: hash(source),
                context_sha256: hash(context),
                pairs: pairs
                    .into_iter()
                    .map(|(s, t)| OccurrencePair {
                        source: s.into(),
                        target: t.into(),
                    })
                    .collect(),
            },
        )
    })
    .collect()
}
#[test]
fn one_transaction_checks_original_owners_and_preserves_all_six_occurrences() -> Result<(), Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec![
                "profiles/findings/event_aggregation".into(),
                "profiles/findings/original_size_primary".into(),
            ],
        },
    )?;
    let spec: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/attack-partitions/declaration-corrected.json"
    ))?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/attack-partitions/reference.json"
    ))?;
    let raw = include_bytes!("../../../fixtures/conversion/attack-partitions/source.json");
    let supplied = include_bytes!("../../../fixtures/conversion/attack-partitions/context.json");
    assert!(native.validate_raw(supplied)?.structure_valid());
    assert!(
        native
            .validate_raw(include_bytes!(
                "../../../fixtures/conversion/attack-partitions/expected.json"
            ))?
            .structure_valid()
    );
    let prepared = SourceOwnedGroupPlan::compile(&spec, &reference, "detection_finding", &native);
    assert!(
        prepared.is_ok(),
        "one shared owner group must compile: {:?}",
        prepared.err()
    );
    let plan = SourceOwnedGroupPlan::compile(&spec, &reference, "detection_finding", &native)?;
    let map = associations(raw, supplied);
    let result = plan
        .project(raw, supplied, &map)
        .map_err(|e| Error::Invalid(format!("mixed owners: {e:?}")))?;
    assert_eq!(
        serde_json::from_str::<Value>(&result.0)?,
        serde_json::from_slice::<Value>(include_bytes!(
            "../../../fixtures/conversion/attack-partitions/expected.json"
        ))?
    );
    assert_eq!(
        plan.project(
            raw,
            result.0.as_bytes(),
            &associations(raw, result.0.as_bytes())
        )
        .map_err(|e| Error::Invalid(format!("mixed replay: {e:?}")))?
        .0,
        result.0
    );
    for id in ["finding_owners", "indicators_owners", "related_owners"] {
        let mut missing = map.clone();
        missing.remove(id);
        assert!(plan.project(raw, supplied, &missing).is_err());
    }
    let mut wrong = map.clone();
    wrong
        .get_mut("related_owners")
        .ok_or_else(|| Error::Invalid("map".into()))?
        .pairs
        .swap(0, 1);
    assert!(
        plan.project(raw, supplied, &wrong).is_ok(),
        "declaration list order must not become owner identity"
    );
    let mut stale = map.clone();
    stale
        .get_mut("related_owners")
        .ok_or_else(|| Error::Invalid("map".into()))?
        .context_sha256 = "0".repeat(64);
    assert!(plan.project(raw, supplied, &stale).is_err());
    let mut swapped = map.clone();
    let p = &mut swapped
        .get_mut("related_owners")
        .ok_or_else(|| Error::Invalid("map".into()))?
        .pairs;
    p[0].target = "/event/ecspect/related_event/0".into();
    p[1].target = "/event/ecspect/related_event/1".into();
    assert!(
        plan.project(raw, supplied, &swapped).is_err(),
        "late owner mismatch must not publish root or indicator attacks"
    );
    let mut original: Value = serde_json::from_slice(supplied)?;
    original["threat"]["indicator"].as_array_mut().ok_or_else(||Error::Invalid("fixture".into()))?.push(json!({"id":["untouched"],"type":"url","name":"https://untouched.example/","url":{"full":"https://untouched.example/"}}));
    let extra = serde_json::to_vec(&original)?;
    let converted = plan
        .project(raw, &extra, &associations(raw, &extra))
        .map_err(|e| Error::Invalid(format!("unrelated owner: {e:?}")))?;
    assert_eq!(
        serde_json::from_str::<Value>(&converted.0)?["threat"]["indicator"][2],
        original["threat"]["indicator"][2]
    );
    for pointer in [
        "/finding_info/uid",
        "/osint/0/uid",
        "/finding_info/related_events/0/uid",
    ] {
        let mut bad: Value = serde_json::from_slice(raw)?;
        *bad.pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("fixture".into()))? = json!("foreign");
        let bytes = serde_json::to_vec(&bad)?;
        assert!(
            plan.project(&bytes, supplied, &associations(&bytes, supplied))
                .is_err(),
            "identity conflict {pointer}"
        );
    }
    // Only related attacks remain: parent identity must still be checked even
    // though finding_info itself has no attack collection to project.
    let mut related_only: Value = serde_json::from_slice(raw)?;
    related_only
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("attacks");
    related_only["finding_info"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("attacks");
    for indicator in related_only["osint"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
    {
        indicator
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("attacks");
    }
    let bytes = serde_json::to_vec(&related_only)?;
    let mut declared = associations(&bytes, supplied);
    for id in ["finding_owners", "indicators_owners"] {
        declared
            .get_mut(id)
            .ok_or_else(|| Error::Invalid("map".into()))?
            .pairs
            .clear();
    }
    let converted = plan
        .project(&bytes, supplied, &declared)
        .map_err(|e| Error::Invalid(format!("related only: {e:?}")))?;
    let converted: Value = serde_json::from_str(&converted.0)?;
    assert_eq!(
        converted["event"]["ecspect"]["attacks"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
    assert_eq!(
        converted["threat"]["indicator"],
        serde_json::from_slice::<Value>(supplied)?["threat"]["indicator"]
    );
    related_only["finding_info"]["uid"] = json!("wrong-parent");
    let bad = serde_json::to_vec(&related_only)?;
    for value in declared.values_mut() {
        value.source_sha256 = hash(&bad);
    }
    assert!(
        plan.project(&bad, supplied, &declared).is_err(),
        "parent identity cannot depend on finding attacks being present"
    );

    for null_path in [
        "/attacks",
        "/finding_info/attacks",
        "/osint/0/attacks",
        "/finding_info/related_events/0/attacks",
    ] {
        let mut source: Value = serde_json::from_slice(raw)?;
        *source
            .pointer_mut(null_path)
            .ok_or_else(|| Error::Invalid("fixture".into()))? = Value::Null;
        let bytes = serde_json::to_vec(&source)?;
        assert!(
            plan.project(&bytes, supplied, &associations(&bytes, supplied))
                .is_err(),
            "null {null_path}"
        );
    }
    let mut wrong_class: Value = serde_json::from_slice(raw)?;
    wrong_class["class_uid"] = json!(99999);
    let bytes = serde_json::to_vec(&wrong_class)?;
    assert!(
        plan.project(&bytes, supplied, &associations(&bytes, supplied))
            .is_err()
    );
    let mut extra_map = map.clone();
    extra_map.insert("undeclared".into(), map["finding_owners"].clone());
    assert!(plan.project(raw, supplied, &extra_map).is_err());
    for mutation in 0..4 {
        let mut invalid = spec.clone();
        match mutation {
            0 => invalid["owners"][1]["association_id"] = json!("finding_owners"),
            1 => invalid["owners"][1]["target_identity_array"] = json!(false),
            2 => invalid["owners"][2]["parent"]["membership"]["references"] = json!("missing"),
            _ => invalid["owners"][0]["source_object"] = json!("osint"),
        }
        assert!(
            SourceOwnedGroupPlan::compile(&invalid, &reference, "detection_finding", &native)
                .is_err(),
            "invalid owner declaration {mutation}"
        );
    }
    let mut oversized: Value = serde_json::from_slice(raw)?;
    let many = json!(vec![json!({"tactic":{"uid":"TA0001"}}); 1200]);
    oversized["attacks"] = many.clone();
    oversized["finding_info"]["attacks"] = many;
    let bytes = serde_json::to_vec(&oversized)?;
    assert!(
        matches!(
            plan.project(&bytes, supplied, &associations(&bytes, supplied)),
            Err(ecspect_core::conversion::Refusal::OutputLimit)
        ),
        "one transaction must bound nested records across all owners"
    );
    // Review counterexamples: optional-field filtering must keep original ordinals.
    let mut ordered_spec = spec.clone();
    ordered_spec["owners"][2]["parent"]["membership"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("membership fixture".into()))?
        .remove("order");
    let ordered_plan =
        SourceOwnedGroupPlan::compile(&ordered_spec, &reference, "detection_finding", &native)?;
    let mut sparse: Value = serde_json::from_slice(raw)?;
    sparse["finding_info"]["related_events"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("related fixture".into()))?
        .swap(0, 1);
    sparse["finding_info"]["related_events"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("related fixture".into()))?
        .remove("attacks");
    let sparse = serde_json::to_vec(&sparse)?;
    let mut sparse_pairs = associations(&sparse, supplied);
    sparse_pairs
        .get_mut("related_owners")
        .ok_or_else(|| Error::Invalid("map".into()))?
        .pairs = vec![OccurrencePair {
        source: "/finding_info/related_events/1".into(),
        target: "/event/ecspect/related_event/1".into(),
    }];
    assert!(
        plan.project(&sparse, supplied, &sparse_pairs).is_ok(),
        "membership positive control"
    );
    let original_order_ok = ordered_plan
        .project(&sparse, supplied, &sparse_pairs)
        .is_ok();
    let mut swapped_context: Value = serde_json::from_slice(supplied)?;
    swapped_context["event"]["ecspect"]["related_event_context"]["current"]["record_refs"] =
        json!([
            "/event/ecspect/related_event/1",
            "/event/ecspect/related_event/0"
        ]);
    let swapped_context = serde_json::to_vec(&swapped_context)?;
    for value in sparse_pairs.values_mut() {
        value.context_sha256 = hash(&swapped_context);
    }
    assert!(
        plan.project(&sparse, &swapped_context, &sparse_pairs)
            .is_ok(),
        "membership does not impose source order"
    );
    let reordered_rejected = ordered_plan
        .project(&sparse, &swapped_context, &sparse_pairs)
        .is_err();

    // A freely supplied evaluated reference must not acquire a verified upstream pin.
    let mut other_reference = reference.clone();
    other_reference["objects"]["attack"]["description"] =
        json!("Independent caller reference metadata");
    let other_plan =
        SourceOwnedGroupPlan::compile(&spec, &other_reference, "detection_finding", &native)?;
    let first = serde_json::to_value(&result.1)?;
    let second = serde_json::to_value(
        other_plan
            .project(raw, supplied, &map)
            .map_err(|e| Error::Invalid(format!("second reference: {e:?}")))?
            .1,
    )?;
    let first_hash = hash(&serde_json::to_vec(&reference)?);
    let second_hash = hash(&serde_json::to_vec(&other_reference)?);
    assert_ne!(first_hash, second_hash);
    let reference_provenance_ok = first["evaluated_source_reference_sha256"] == json!(first_hash)
        && second["evaluated_source_reference_sha256"] == json!(second_hash)
        && first["owners"][0]["verification"]
            .get("source_vocabulary_sha256")
            .is_none()
        && second["owners"][0]["verification"]
            .get("source_vocabulary_sha256")
            .is_none();
    eprintln!(
        "review_original_order_ok={original_order_ok} review_reordered_rejected={reordered_rejected} review_reference_provenance_ok={reference_provenance_ok}"
    );
    assert!(
        original_order_ok && reordered_rejected && reference_provenance_ok,
        "review counterexamples remain"
    );
    Ok(())
}
