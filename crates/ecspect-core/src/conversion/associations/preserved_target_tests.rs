use super::*;
use crate::validation::SchemaCompiler;
use serde_json::{Value, json};

// Synthetic source reference and existing ECS slots exercise association mechanics,
// not a new catalogue mapping. Literal expected owner pairs are independent.
fn plan(array: bool) -> Result<ObjectAssociationPlan, Error> {
    let reference = json!({"classes":{"test":{"uid":1,"attributes":{
        "indicators":{"type":"object_t","object_type":"indicator","is_array":true}
    }}},"objects":{"indicator":{"attributes":{
        "uid":{"type":"string_t"},"attacks":{"type":"object_t","object_type":"attack","is_array":true}
    }},"attack":{"attributes":{"name":{"type":"string_t"}}}}});
    let (owner, field) = if array {
        ("threat.indicator", "id")
    } else {
        ("file", "name")
    };
    let schema = SchemaCompiler::new(Default::default())?.compile(serde_json::from_value(json!({
        "format_version":1,"fields":{owner:{
            "cardinality":"array","fields":{field:{"cardinality":if array {"array"} else {"scalar"}}}
        }}
    }))?)?;
    ObjectAssociationPlan::new(
        SourceObjectSelector::from_reference(&reference, "test", &["indicators"])?,
        schema.object_selector(owner)?,
        vec![TextWitness {
            source_depth: 0,
            source_field: "uid".into(),
            target_depth: 0,
            target_field: field.into(),
        }],
    )?
    .with_unique_identifier_witness(0, array)
}
fn source() -> Value {
    json!({"class_uid":1,"indicators":[{"uid":"B","attacks":[]},{"uid":"A","attacks":[]}]})
}
fn context() -> Value {
    json!({"threat":{"indicator":[{"id":["A"]},{"id":["B"]}]}})
}
fn declaration(raw: &[u8], context: &[u8]) -> AssociationDeclaration {
    AssociationDeclaration {
        source_sha256: hash(raw),
        context_sha256: hash(context),
        pairs: vec![
            OccurrencePair {
                source: "/indicators/0".into(),
                target: "/threat/indicator/1".into(),
            },
            OccurrencePair {
                source: "/indicators/1".into(),
                target: "/threat/indicator/0".into(),
            },
        ],
    }
}
fn verify(
    plan: &ObjectAssociationPlan,
    source: &Value,
    context: &Value,
) -> Result<AssociationVerification, Error> {
    let raw = serde_json::to_vec(source)?;
    let target = serde_json::to_vec(context)?;
    plan.verify(&raw, &target, &declaration(&raw, &target))
}
#[test]
fn opt_in_preserves_unpaired_owners_without_weakening_exhaustive_default() -> Result<(), Error> {
    let strict = plan(true)?;
    assert_eq!(verify(&strict, &source(), &context())?.pairs.len(), 2);
    let supplied = json!({"threat":{"indicator":[{"id":["A"]},{"id":["B"]},{},{"id":["unrelated"]},{"id":["unrelated"]}]}});
    assert!(verify(&strict, &source(), &supplied).is_err());
    let partial = plan(true)?.with_preserved_target_owners()?;
    let result = verify(&partial, &source(), &supplied);
    assert!(
        result.is_ok(),
        "unpaired native owners must remain eligible for preservation: {result:?}"
    );
    let report = serde_json::to_value(result?)?;
    assert_eq!(
        report["target_unmatched"],
        json!([
            "/threat/indicator/2",
            "/threat/indicator/3",
            "/threat/indicator/4"
        ])
    );
    assert_eq!(
        report["pairs"],
        json!([
            {"source":"/indicators/0","target":"/threat/indicator/1"},
            {"source":"/indicators/1","target":"/threat/indicator/0"}
        ])
    );
    Ok(())
}
#[test]
fn optional_projection_filters_only_absent_source_fields() -> Result<(), Error> {
    let candidate = plan(true)?
        .with_preserved_target_owners()?
        .with_source_field_presence("attacks".into());
    assert!(
        candidate.is_ok(),
        "direct owners need explicit source-field presence: {}",
        candidate.err().map(|e| e.to_string()).unwrap_or_default()
    );
    // Recreate after the diagnostic consumed the result; never recompute expected values.
    let candidate = plan(true)?
        .with_preserved_target_owners()?
        .with_source_field_presence("attacks".into())?;
    let raw = json!({"class_uid":1,"indicators":[{"uid":"B","attacks":[]},{"uid":"A","attacks":null},{"other":"kept"}]});
    let report = serde_json::to_value(verify(&candidate, &raw, &context())?)?;
    assert_eq!(
        report["source_field_presence"],
        json!({"field":"attacks","excluded":["/indicators/2"]})
    );
    assert_eq!(
        report["pairs"].as_array().map(Vec::len),
        Some(2),
        "null is present; the value constructor must refuse it separately"
    );
    let empty = serde_json::to_vec(&json!({"class_uid":1,"indicators":[{}]}))?;
    let target = serde_json::to_vec(&json!({"threat":{"indicator":[{}]}}))?;
    let mut declared = declaration(&empty, &target);
    declared.pairs.clear();
    let report = serde_json::to_value(candidate.verify(&empty, &target, &declared)?)?;
    assert_eq!(report["target_unmatched"], json!(["/threat/indicator/0"]));
    assert_eq!(
        report["source_field_presence"]["excluded"],
        json!(["/indicators/0"])
    );
    Ok(())
}
#[test]
fn partial_identity_domain_still_refuses_ambiguity_stale_or_noninjective_pairs() -> Result<(), Error>
{
    let candidate = plan(true)?.with_preserved_target_owners()?;
    for extra in [
        json!({"id":["A"]}),
        json!({"id":["B"]}),
        json!({"id":null}),
        json!({"id":"A"}),
    ] {
        let supplied = json!({"threat":{"indicator":[{"id":["A"]},{"id":["B"]},extra]}});
        assert!(verify(&candidate, &source(), &supplied).is_err());
    }
    for bad in [
        json!({}),
        json!({"id":[]}),
        json!({"id":["A","A"]}),
        json!({"id":["unknown"]}),
    ] {
        let supplied = json!({"threat":{"indicator":[bad,{"id":["B"]},{}]}});
        assert!(verify(&candidate, &source(), &supplied).is_err());
    }
    let supplied = json!({"threat":{"indicator":[{"id":["A"]},{"id":["B"]},{}]}});
    assert!(verify(&candidate, &source(), &supplied).is_ok());
    let raw = serde_json::to_vec(&source())?;
    let target = serde_json::to_vec(&supplied)?;
    let declared = declaration(&raw, &target);
    for wrong in 0..6 {
        let mut d = declared.clone();
        match wrong {
            0 => {
                d.pairs.pop();
            }
            1 => {
                d.pairs[0].target = "/threat/indicator/0".into();
            }
            2 => {
                d.pairs[0].source = "/indicators/01".into();
            }
            3 => {
                d.source_sha256 = "0".repeat(64);
            }
            4 => {
                d.context_sha256 = "0".repeat(64);
            }
            _ => {
                d.pairs[0].source = d.pairs[1].source.clone();
            }
        }
        assert!(
            candidate.verify(&raw, &target, &d).is_err(),
            "invalid case {wrong}"
        );
    }
    let mut duplicate = source();
    duplicate["indicators"][0]["uid"] = json!("A");
    assert!(verify(&candidate, &duplicate, &supplied).is_err());
    let mut reordered = declared;
    reordered.pairs.reverse();
    assert_eq!(
        candidate.verify(&raw, &target, &reordered)?.pairs[0].source,
        "/indicators/0"
    );
    Ok(())
}
#[test]
fn partial_scalar_identity_and_index_work_are_bounded() -> Result<(), Error> {
    let candidate = plan(false)?.with_preserved_target_owners()?;
    let raw = serde_json::to_vec(&source())?;
    let supplied = serde_json::to_vec(&json!({"file":[{"name":"A"},{"name":"B"},{}]}))?;
    let mut declared = declaration(&raw, &supplied);
    declared.pairs[0].target = "/file/1".into();
    declared.pairs[1].target = "/file/0".into();
    assert!(candidate.verify(&raw, &supplied, &declared).is_ok());
    let array = plan(true)?.with_preserved_target_owners()?;
    let mut supplied = context();
    supplied["threat"]["indicator"] = json!([{"id":["A"]},{"id":["B"]},{"id":(0..10000).map(|i|format!("other-{i}")).collect::<Vec<_>>()}]);
    let error = verify(&array, &source(), &supplied)
        .err()
        .ok_or_else(|| invalid("unbounded identifier work accepted"))?;
    assert!(
        error.to_string().contains("identifier index budget"),
        "{error}"
    );
    Ok(())
}
fn parent_plan(declaration: Value) -> Result<ObjectAssociationPlan, Error> {
    let reference = json!({"classes":{"test":{"uid":1,"attributes":{
        "section":{"type":"object_t","object_type":"section"}
    }}},"objects":{"section":{"attributes":{"records":{"type":"object_t","object_type":"record","is_array":true}}},
        "record":{"attributes":{"uid":{"type":"string_t"},"attacks":{"type":"object_t","object_type":"attack","is_array":true}}},
        "attack":{"attributes":{"name":{"type":"string_t"}}}}});
    let native=SchemaCompiler::new(Default::default())?.compile(serde_json::from_value(json!({"format_version":1,"fields":{
        "file":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}},
        "process":{"cardinality":"scalar","fields":{"parent":{"cardinality":"scalar","fields":{"name":{"cardinality":"scalar"},"args":{"cardinality":"array"}}}}}
    }}))?)?;
    ObjectAssociationPlan::new_with_target_parent_reference(
        SourceObjectSelector::from_reference(&reference, "test", &["section", "records"])?,
        native.object_selector("file")?,
        vec![TextWitness {
            source_depth: 0,
            source_field: "uid".into(),
            target_depth: 0,
            target_field: "name".into(),
        }],
        SourceObjectSelector::from_reference(&reference, "test", &["section"])?,
        native.object_selector("process.parent")?,
        serde_json::from_value(declaration)?,
    )?
    .with_unique_identifier_witness(0, false)?
    .with_preserved_target_owners()?
    .with_source_field_presence("attacks".into())
}
#[test]
fn singleton_parent_membership_accepts_explicit_pairs_in_an_independent_order() -> Result<(), Error>
{
    let declaration = json!({"owner":"process.parent","references":"args","order":"membership"});
    let candidate = parent_plan(declaration);
    assert!(
        candidate.is_ok(),
        "explicit singleton membership must compile: {}",
        candidate.err().map(|e| e.to_string()).unwrap_or_default()
    );
    let candidate =
        parent_plan(json!({"owner":"process.parent","references":"args","order":"membership"}))?;
    let raw=br#"{"class_uid":1,"section":{"records":[{"uid":"B","attacks":[]},{"uid":"A","attacks":[]}]}}"#;
    let value = json!({"file":[{"name":"A"},{"name":"B"},{"name":"unrelated"}],"process":{"parent":{"args":["/file/0","/file/1","/file/2"]}}});
    let context = serde_json::to_vec(&value)?;
    let d = AssociationDeclaration {
        source_sha256: hash(raw),
        context_sha256: hash(&context),
        pairs: vec![
            OccurrencePair {
                source: "/section/records/0".into(),
                target: "/file/1".into(),
            },
            OccurrencePair {
                source: "/section/records/1".into(),
                target: "/file/0".into(),
            },
        ],
    };
    let report = serde_json::to_value(candidate.verify(raw, &context, &d)?)?;
    assert_eq!(
        report["parents"],
        json!([{ "source":"/section", "target":"/process/parent" }])
    );
    assert_eq!(
        report["parent_reference"]["links"],
        json!([
            {"source":"/section/records/0","reference":"/process/parent/args/1","target":"/file/1"},
            {"source":"/section/records/1","reference":"/process/parent/args/0","target":"/file/0"}
        ])
    );
    assert_eq!(report["target_unmatched"], json!(["/file/2"]));
    let ordered = parent_plan(json!({"owner":"process.parent","references":"args"}))?;
    assert!(
        ordered.verify(raw, &context, &d).is_err(),
        "default order requirement remains strict"
    );
    for refs in [
        json!(["/file/0", "/file/0", "/file/2"]),
        json!(["/file/0", "/file/1"]),
        json!(["/file/0", "/file/1", "/file/02"]),
        json!(null),
    ] {
        let mut wrong = value.clone();
        wrong["process"]["parent"]["args"] = refs;
        let context = serde_json::to_vec(&wrong)?;
        let mut d = d.clone();
        d.context_sha256 = hash(&context);
        assert!(candidate.verify(raw, &context, &d).is_err());
    }
    Ok(())
}
#[test]
fn absent_optional_projection_does_not_claim_a_parent_identity_proof() -> Result<(), Error> {
    let candidate =
        parent_plan(json!({"owner":"process.parent","references":"args","order":"membership"}))?;
    let context = br#"{"file":[{"name":"A"}],"process":{"parent":{"args":["/file/0"]}}}"#;
    for raw in [
        br#"{"class_uid":1}"#.as_slice(),
        br#"{"class_uid":1,"section":{"records":[{}]}}"#.as_slice(),
    ] {
        let declared = AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(context),
            pairs: vec![],
        };
        let report = serde_json::to_value(candidate.verify(raw, context, &declared)?)?;
        assert_eq!(report["parents"], json!([]));
        assert_eq!(
            report["parent_reference"]["skipped_no_source_projection"],
            json!(true)
        );
        assert_eq!(report["target_unmatched"], json!(["/file/0"]));
    }
    Ok(())
}
