#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{
        AssociationDeclaration, ObjectAssociationPlan, OccurrencePair, SourceObjectSelector,
        TextWitness,
    },
    validation::{Selection, ValidationPlan},
};
use sha2::{Digest, Sha256};
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
#[test]
fn explicit_indicator_identity_pairs_validate_unique_native_identifier_arrays() -> Result<(), Error>
{
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let native = ValidationPlan::compile(
        &catalogue,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec![
                "profiles/findings/event_aggregation".into(),
                "profiles/findings/original_size_primary".into(),
            ],
        },
    )?;
    let raw = include_bytes!("../../../fixtures/conversion/attack-owners/source.json");
    let context = include_bytes!("../../../fixtures/conversion/attack-owners/context.json");
    assert!(native.validate_raw(context)?.structure_valid());
    let declaration = AssociationDeclaration {
        source_sha256: hash(raw),
        context_sha256: hash(context),
        pairs: vec![
            OccurrencePair {
                source: "/osint/0".into(),
                target: "/threat/indicator/1".into(),
            },
            OccurrencePair {
                source: "/osint/1".into(),
                target: "/threat/indicator/0".into(),
            },
        ],
    };
    let plan = |source_field: &str, target_field: &str| -> Result<ObjectAssociationPlan, Error> {
        ObjectAssociationPlan::new(
            SourceObjectSelector::compile(&catalogue, "detection_finding", &["osint"])?,
            native.object_selector("threat.indicator")?,
            vec![TextWitness {
                source_depth: 0,
                source_field: source_field.into(),
                target_depth: 0,
                target_field: target_field.into(),
            }],
        )
    };
    let values = plan("value", "name")?;
    let verified = values.verify(raw, context, &declaration)?;
    assert_eq!(verified.pairs, declaration.pairs);
    eprintln!(
        "positive control: typed selectors and explicit reversed associations work for scalar witnesses"
    );
    let mut swapped = declaration.clone();
    swapped.pairs[0].target = "/threat/indicator/0".into();
    swapped.pairs[1].target = "/threat/indicator/1".into();
    assert!(values.verify(raw, context, &swapped).is_err());
    assert!(
        plan("uid", "id")?
            .verify(raw, context, &declaration)
            .is_err(),
        "scalar witness contract is unchanged"
    );
    let ids = plan("uid", "id")?.with_unique_identifier_witness(0, true)?;
    let result = ids.verify(raw, context, &declaration);
    assert!(
        result.is_ok(),
        "valid explicit UID associations need native identifier-array support: {result:?}"
    );
    assert_eq!(result?.pairs, declaration.pairs);
    assert!(ids.verify(raw, context, &swapped).is_err());
    assert!(
        plan("uid", "id")?
            .with_unique_identifier_witness(1, true)
            .is_err()
    );
    assert!(
        plan("uid", "id")?
            .with_unique_identifier_witness(0, true)?
            .with_unique_identifier_witness(0, true)
            .is_err()
    );
    assert!(
        plan("uid", "id")?
            .with_unique_identifier_witness(0, false)?
            .verify(raw, context, &declaration)
            .is_err(),
        "identifier cardinality is explicit"
    );
    let original_source: serde_json::Value = serde_json::from_slice(raw)?;
    let original_context: serde_json::Value = serde_json::from_slice(context)?;
    for bad in [
        serde_json::Value::Null,
        serde_json::json!(""),
        serde_json::json!(["ioc-B"]),
        serde_json::json!("ioc-A"),
        serde_json::json!("unknown"),
    ] {
        let mut source = original_source.clone();
        source["osint"][0]["uid"] = bad;
        let bytes = serde_json::to_vec(&source)?;
        let mut declared = declaration.clone();
        declared.source_sha256 = hash(&bytes);
        assert!(
            ids.verify(&bytes, context, &declared).is_err(),
            "missing, ambiguous or changed source UID"
        );
    }
    for bad in [
        serde_json::Value::Null,
        serde_json::json!([]),
        serde_json::json!("ioc-B"),
        serde_json::json!([null]),
        serde_json::json!(["ioc-B", "ioc-B"]),
        serde_json::json!(["ioc-B", "ioc-A"]),
        serde_json::json!(["unknown"]),
    ] {
        let mut target = original_context.clone();
        target["threat"]["indicator"][1]["id"] = bad;
        let bytes = serde_json::to_vec(&target)?;
        let mut declared = declaration.clone();
        declared.context_sha256 = hash(&bytes);
        assert!(
            ids.verify(raw, &bytes, &declared).is_err(),
            "malformed, ambiguous or changed native UID"
        );
    }
    let mut target = original_context.clone();
    target["threat"]["indicator"][1]["id"] = serde_json::json!(["vendor-B", "ioc-B"]);
    let bytes = serde_json::to_vec(&target)?;
    let mut declared = declaration.clone();
    declared.context_sha256 = hash(&bytes);
    assert_eq!(
        ids.verify(raw, &bytes, &declared)?.pairs,
        declaration.pairs,
        "matching a distinct identifier in an array does not change owner identity"
    );
    assert!(
        ids.verify(raw, &bytes, &declaration).is_err(),
        "stale original bytes refuse"
    );
    let mut target = original_context.clone();
    target["threat"]["indicator"][1]["id"] =
        serde_json::json!((0..10000).map(|i| format!("id-{i}")).collect::<Vec<_>>());
    let bytes = serde_json::to_vec(&target)?;
    let mut declared = declaration.clone();
    declared.context_sha256 = hash(&bytes);
    let err = ids
        .verify(raw, &bytes, &declared)
        .err()
        .ok_or_else(|| Error::Invalid("unbounded identifier index accepted".into()))?;
    assert!(err.to_string().contains("identifier index budget"), "{err}");
    Ok(())
}
