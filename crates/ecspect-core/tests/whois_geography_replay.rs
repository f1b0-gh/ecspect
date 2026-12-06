//! Equivalent native geographic encodings must not become replay conflicts.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociatedLinkedRecordPlan, AssociationDeclaration, OccurrencePair},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn proof(source: &[u8], context: &[u8], linked: bool) -> AssociationDeclaration {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    AssociationDeclaration {
        source_sha256: hash(source),
        context_sha256: hash(context),
        pairs: vec![OccurrencePair {
            source: if linked {
                "/osint/0/whois/domain_contacts/0"
            } else {
                "/osint/0"
            }
            .into(),
            target: if linked {
                "/ecspect/target/whois_contact_link/0"
            } else {
                "/threat/indicator/0"
            }
            .into(),
        }],
    }
}
#[test]
fn equivalent_point_shapes_and_partial_decimal_text_replay_without_rewriting() -> Result<(), Error>
{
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
        "../../../fixtures/conversion/whois/geo-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois_geo"},"threat":{"indicator":[{"id":["A"],"name":"a.test","type":"domain-name"}]}}),
    )?;
    for (location, alternatives) in [
        (
            json!({"country":"CH","lat":48,"long":2}),
            vec![
                json!({"lon":2,"lat":48}),
                json!({"type":"Point","coordinates":[2,48]}),
            ],
        ),
        (json!({"country":"CH","lat":48}), vec![json!("4.8e1")]),
    ] {
        let source = serde_json::to_vec(
            &json!({"class_uid":5021,"osint":[{"uid":"A","whois":{"domain_contacts":[{"type_id":1,"location":location}]}}]}),
        )?;
        let out = plan
            .project(&source, &context, &proof(&source, &context, false))
            .map_err(|e| Error::Invalid(format!("fresh {e:?}")))?;
        for alternative in alternatives {
            let mut original: Value = serde_json::from_str(&out.candidate)?;
            if alternative.is_string() {
                original["entity"]["target"][1]["ecspect"]["location"]["partial_coordinates"]["latitude"] =
                    alternative;
            } else {
                original["entity"]["target"][1]["ecspect"]["domain_contact"]["geo"]["location"] =
                    alternative;
            }
            let original = serde_json::to_vec(&original)?;
            let replay = plan
                .project_with_linked_associations(
                    &source,
                    &original,
                    &proof(&source, &original, false),
                    &proof(&source, &original, true),
                )
                .map_err(|e| {
                    Error::Invalid(format!("equivalent geographic replay refused: {e:?}"))
                })?;
            assert_eq!(replay.candidate.as_bytes(), original);
        }
        let is_point = location.get("long").is_some();
        let invalid = if is_point {
            vec![
                json!({"lon":3,"lat":48}),
                json!([2, 48, 10]),
                json!("u09tvw"),
            ]
        } else {
            vec![json!("48.000000000000000001"), json!(" 48")]
        };
        for alternative in invalid {
            let mut original: Value = serde_json::from_str(&out.candidate)?;
            if is_point {
                original["entity"]["target"][1]["ecspect"]["domain_contact"]["geo"]["location"] =
                    alternative;
            } else {
                original["entity"]["target"][1]["ecspect"]["location"]["partial_coordinates"]["latitude"] =
                    alternative;
            }
            let original = serde_json::to_vec(&original)?;
            assert!(
                plan.project_with_linked_associations(
                    &source,
                    &original,
                    &proof(&source, &original, false),
                    &proof(&source, &original, true)
                )
                .is_err()
            );
        }
    }
    Ok(())
}
