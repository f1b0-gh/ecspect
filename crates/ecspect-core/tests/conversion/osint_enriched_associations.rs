use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{
        AssociationDeclaration, ObjectAssociationPlan, OccurrencePair, SourceObjectSelector,
        TextWitness,
    },
    validation::{NativeObjectSelector, SchemaCompiler},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn source(catalogue: &Catalogue, nested: bool) -> Result<SourceObjectSelector, Error> {
    SourceObjectSelector::compile(
        catalogue,
        "osint_inventory_info",
        if nested {
            &["osint", "answers"]
        } else {
            &["osint"]
        },
    )
}
fn target(wrapped: bool) -> Result<NativeObjectSelector, Error> {
    let fields = if wrapped {
        json!({"threat.enrichments":{"cardinality":"array","fields":{
            "indicator":{"cardinality":"scalar_or_array","fields":{"name":{"cardinality":"scalar"}}}
        }}})
    } else {
        json!({"threat.indicator":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}}})
    };
    SchemaCompiler::new(Default::default())?
        .compile(serde_json::from_value(
            json!({"format_version":1,"fields":fields}),
        )?)?
        .object_selector(if wrapped {
            "threat.enrichments.indicator"
        } else {
            "threat.indicator"
        })
}
fn witness() -> TextWitness {
    TextWitness {
        source_depth: 0,
        source_field: "value".into(),
        target_depth: 0,
        target_field: "name".into(),
    }
}
fn declaration(raw: &[u8], context: &[u8], targets: &[&str]) -> AssociationDeclaration {
    AssociationDeclaration {
        source_sha256: hash(raw),
        context_sha256: hash(context),
        pairs: targets
            .iter()
            .enumerate()
            .map(|(i, p)| OccurrencePair {
                source: format!("/osint/{i}"),
                target: (*p).into(),
            })
            .collect(),
    }
}

#[test]
fn explicit_wrapper_associations_refuse_merging_even_when_schema_allows_arrays() -> Result<(), Error>
{
    let fixture = super::Fixture::new()?;
    let cat = Catalogue::load(&fixture.0)?;
    let plan = ObjectAssociationPlan::new_target_wrapper_per_source(
        source(&cat, false)?,
        target(true)?,
        vec![witness()],
    )?;
    let raw = br#"{"class_uid":5021,"osint":[{"value":"same"},{"value":"same"}]}"#;
    let context=br#"{"threat":{"enrichments":[{"indicator":[{"name":"same"}]},{"indicator":[{"name":"same"}]}]}}"#;
    let pairs = declaration(
        raw,
        context,
        &[
            "/threat/enrichments/1/indicator/0",
            "/threat/enrichments/0/indicator/0",
        ],
    );
    let proof = plan.verify(raw, context, &pairs)?;
    assert_eq!(proof.target_wrappers.len(), 2);
    assert_eq!(proof.target_wrappers[0].target, "/threat/enrichments/1");
    assert!(proof.parents.is_empty());
    let merged = br#"{"threat":{"enrichments":[{"indicator":[{"name":"same"},{"name":"same"}]}]}}"#;
    let pairs = declaration(
        raw,
        merged,
        &[
            "/threat/enrichments/0/indicator/0",
            "/threat/enrichments/0/indicator/1",
        ],
    );
    assert!(plan.verify(raw, merged, &pairs).is_err());
    for targets in [
        vec![],
        vec!["/threat/enrichments/0/indicator/0"],
        vec![
            "/threat/enrichments/0/indicator/0",
            "/threat/enrichments/0/indicator/0",
        ],
    ] {
        assert!(
            plan.verify(raw, context, &declaration(raw, context, &targets))
                .is_err()
        );
    }
    let empty = br#"{"class_uid":5021,"osint":[]}"#;
    assert!(
        plan.verify(empty, b"{}", &declaration(empty, b"{}", &[]))?
            .pairs
            .is_empty()
    );
    let bad = br#"{"threat":{"enrichments":[{"indicator":null}]}}"#;
    assert!(
        plan.verify(empty, bad, &declaration(empty, bad, &[]))
            .is_err()
    );
    Ok(())
}

#[test]
fn wrapper_opt_in_does_not_relax_default_or_admit_unrelated_hierarchies() -> Result<(), Error> {
    let fixture = super::Fixture::new()?;
    let cat = Catalogue::load(&fixture.0)?;
    assert!(
        ObjectAssociationPlan::new(source(&cat, false)?, target(true)?, vec![witness()]).is_err()
    );
    assert!(
        ObjectAssociationPlan::new_target_wrapper_per_source(
            source(&cat, false)?,
            target(false)?,
            vec![witness()]
        )
        .is_err()
    );
    assert!(
        ObjectAssociationPlan::new_target_wrapper_per_source(
            source(&cat, true)?,
            target(true)?,
            vec![witness()]
        )
        .is_err()
    );
    for witnesses in [
        vec![],
        vec![witness(), witness()],
        vec![TextWitness {
            source_depth: 1,
            ..witness()
        }],
    ] {
        assert!(
            ObjectAssociationPlan::new_target_wrapper_per_source(
                source(&cat, false)?,
                target(true)?,
                witnesses
            )
            .is_err()
        );
    }
    let ordinary =
        ObjectAssociationPlan::new(source(&cat, false)?, target(false)?, vec![witness()])?;
    let raw = br#"{"class_uid":5021,"osint":[{"value":"same"}]}"#;
    let context = br#"{"threat":{"indicator":[{"name":"same"}]}}"#;
    let proof = ordinary.verify(
        raw,
        context,
        &declaration(raw, context, &["/threat/indicator/0"]),
    )?;
    let serialized: Value = serde_json::to_value(proof)?;
    assert!(serialized.get("target_wrappers").is_none());
    Ok(())
}
