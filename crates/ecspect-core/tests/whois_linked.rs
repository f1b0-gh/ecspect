//! Independent owner associations must govern construction, never equal domains.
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
    }
}
#[test]
fn associated_whois_records_keep_owners_and_refuse_ambiguous_or_late_failures() -> Result<(), Error>
{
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
        "../../../fixtures/conversion/whois/linked-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let source = json!({"class_uid":5021,"osint":[
        {"uid":"A","whois":{"domain":"same.example","isp":"first","name_servers":[],"registrar":"not projected yet"}},
        {"uid":"B","whois":{"domain":"same.example","isp":"second"}}
    ]});
    let context = json!({"@timestamp":"2026-11-26T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},
        "threat":{"indicator":[{"id":["B"],"name":"beta.example","type":"domain-name"},{"id":["A"],"name":"alpha.example","type":"domain-name"},{"id":["unrelated"],"name":"keep.example","type":"domain-name"}]}});
    let src = serde_json::to_vec(&source)?;
    let base = serde_json::to_vec(&context)?;
    let result = plan
        .project(&src, &base, &proof(&src, &base))
        .map_err(|e| Error::Invalid(format!("WHOIS projection: {e:?}")))?;
    let mut expected = context.clone();
    expected["entity"] = json!({"target":[
        {"name":"same.example","ecspect":{"context":{"role":"whois"},"whois":{"isp":"first","name_servers":[]}}},
        {"name":"same.example","ecspect":{"context":{"role":"whois"},"whois":{"isp":"second"}}}
    ]});
    expected["ecspect"] = json!({"target":{"indicator_whois_link":[
        {"indicator_ref":"/threat/indicator/1","whois_ref":"/entity/target/0"},
        {"indicator_ref":"/threat/indicator/0","whois_ref":"/entity/target/1"}
    ]}});
    assert_eq!(serde_json::from_str::<Value>(&result.candidate)?, expected);
    assert!(
        result
            .unconverted_source_paths
            .iter()
            .any(|p| p == "/osint/0/whois/registrar")
    );
    assert_eq!(
        result.association.target_unmatched,
        vec!["/threat/indicator/2"]
    );
    assert!(
        result.association.source_vocabulary_sha256.is_none(),
        "caller supplied reference is not authenticated"
    );
    assert!(
        result
            .fields
            .iter()
            .any(|p| p.source == "/osint/0/whois/isp"
                && p.target == "/entity/target/0/ecspect/whois/isp")
    );
    let replay = plan
        .project(
            &src,
            result.candidate.as_bytes(),
            &proof(&src, result.candidate.as_bytes()),
        )
        .map_err(|e| Error::Invalid(format!("WHOIS replay: {e:?}")))?;
    assert_eq!(replay.candidate, result.candidate);
    let mut reversed = proof(&src, &base);
    reversed.pairs.reverse();
    assert_eq!(
        plan.project(&src, &base, &reversed)
            .map_err(|e| Error::Invalid(format!("reversed pairs: {e:?}")))?
            .candidate,
        result.candidate
    );
    let mut stale = proof(&src, &base);
    stale.context_sha256 = "0".repeat(64);
    assert!(plan.project(&src, &base, &stale).is_err());
    let mut swapped = proof(&src, &base);
    swapped.pairs.swap(0, 1);
    swapped.pairs[0].target = "/threat/indicator/1".into();
    swapped.pairs[1].target = "/threat/indicator/0".into();
    assert!(plan.project(&src, &base, &swapped).is_err());
    for (case, modified) in [
        (
            "late invalid field",
            json!({"class_uid":5021,"osint":[source["osint"][0].clone(),{"uid":"B","whois":{"domain":null}}]}),
        ),
        (
            "missing owner UID",
            json!({"class_uid":5021,"osint":[source["osint"][0].clone(),{"whois":{"domain":"same.example"}}]}),
        ),
        (
            "duplicate owner UID",
            json!({"class_uid":5021,"osint":[source["osint"][0].clone(),{"uid":"A","whois":{"domain":"same.example"}}]}),
        ),
        (
            "null singleton",
            json!({"class_uid":5021,"osint":[source["osint"][0].clone(),{"uid":"B","whois":null}]}),
        ),
    ] {
        let bytes = serde_json::to_vec(&modified)?;
        assert!(
            plan.project(&bytes, &base, &proof(&bytes, &base)).is_err(),
            "{case}"
        );
    }
    let absent = json!({"class_uid":5021,"osint":[{"uid":"A"},{"uid":"B"}]});
    let absent = serde_json::to_vec(&absent)?;
    let empty = plan
        .project(&absent, &base, &proof(&absent, &base))
        .map_err(|e| Error::Invalid(format!("absent WHOIS: {e:?}")))?;
    assert_eq!(serde_json::from_str::<Value>(&empty.candidate)?, context);
    assert!(
        plan.project(
            &absent,
            result.candidate.as_bytes(),
            &proof(&absent, result.candidate.as_bytes())
        )
        .is_err()
    );
    let mut conflict = expected.clone();
    conflict["entity"]["target"][1]["ecspect"]["whois"]["isp"] = json!("different");
    let conflict = serde_json::to_vec(&conflict)?;
    assert!(
        plan.project(&src, &conflict, &proof(&src, &conflict))
            .is_err()
    );
    Ok(())
}
