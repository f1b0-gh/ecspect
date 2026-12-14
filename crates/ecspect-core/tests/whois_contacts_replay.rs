//! Explicit original row associations, never contact-value or position matching.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociatedLinkedRecordPlan, AssociationDeclaration, OccurrencePair},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn proof(source: &[u8], context: &[u8], pairs: Vec<OccurrencePair>) -> AssociationDeclaration {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    AssociationDeclaration {
        source_sha256: hash(source),
        context_sha256: hash(context),
        pairs,
    }
}
fn owners() -> Vec<OccurrencePair> {
    (0..2)
        .map(|i| OccurrencePair {
            source: format!("/osint/{i}"),
            target: format!("/threat/indicator/{i}"),
        })
        .collect()
}
fn contacts() -> Vec<OccurrencePair> {
    (0..4)
        .map(|i| OccurrencePair {
            source: format!("/osint/{}/whois/domain_contacts/{}", i / 2, i % 2),
            target: format!("/ecspect/target/whois_contact_link/{i}"),
        })
        .collect()
}
#[test]
fn contact_replay_requires_complete_original_row_evidence_and_preserves_owners() -> Result<(), Error>
{
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/contacts-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/contacts-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let source = serde_json::to_vec(
        &json!({"class_uid":5021,"osint":[{"uid":"A","whois":{"domain_contacts":[{"type_id":1},{"type_id":1}]}},{"uid":"B","whois":{"domain_contacts":[{"type_id":1},{"type_id":1}]}}]}),
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-26T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},"threat":{"indicator":[{"id":["A"],"name":"a.example","type":"domain-name"},{"id":["B"],"name":"b.example","type":"domain-name"}]}}),
    )?;
    let result = plan
        .project(&source, &context, &proof(&source, &context, owners()))
        .map_err(|e| Error::Invalid(format!("fresh {e:?}")))?;
    let ctx = result.candidate.as_bytes();
    let root_proof = proof(&source, ctx, owners());
    let linked = proof(&source, ctx, contacts());
    let replay = plan
        .project_with_linked_associations(&source, ctx, &root_proof, &linked)
        .map_err(|e| Error::Invalid(format!("replay {e:?}")))?;
    assert_eq!(replay.candidate, result.candidate);
    let value: Value = serde_json::from_str(&replay.candidate)?;
    assert_eq!(value["entity"]["target"].as_array().map(Vec::len), Some(6));
    assert_eq!(
        value["ecspect"]["target"]["whois_contact_link"],
        json!([
            {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/1"},
            {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/2"},
            {"whois_ref":"/entity/target/3","contact_ref":"/entity/target/4"},
            {"whois_ref":"/entity/target/3","contact_ref":"/entity/target/5"}
        ])
    );
    let mut bads = Vec::new();
    let mut bad = linked.clone();
    bad.source_sha256 = "0".repeat(64);
    bads.push(bad);
    let mut bad = linked.clone();
    bad.context_sha256 = "0".repeat(64);
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs.pop();
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs[0].target = linked.pairs[2].target.clone();
    bad.pairs[2].target = linked.pairs[0].target.clone();
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs[0].target = linked.pairs[1].target.clone();
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs[0].source = linked.pairs[1].source.clone();
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs[0].target = "/ecspect/target/indicator_whois_link/0".into();
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs[0].source = "/osint/0/whois/domain_contacts/00".into();
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs.push(OccurrencePair {
        source: "/osint/0/whois".into(),
        target: "/ecspect/target/indicator_whois_link/0".into(),
    });
    bads.push(bad);
    let mut bad = linked.clone();
    bad.pairs = vec![linked.pairs[0].clone(); 4097];
    bads.push(bad);
    for bad in bads {
        assert!(
            plan.project_with_linked_associations(&source, ctx, &root_proof, &bad)
                .is_err()
        );
    }
    // Native row order is independent from source occurrence order.
    let mut reordered = value.clone();
    let rows = value["ecspect"]["target"]["whois_contact_link"]
        .as_array()
        .ok_or_else(|| Error::Invalid("link rows fixture".into()))?;
    reordered["ecspect"]["target"]["whois_contact_link"] =
        json!([rows[2], rows[1], rows[0], rows[3]]);
    let reordered = serde_json::to_vec(&reordered)?;
    let mut mapping = contacts();
    mapping[0].target = "/ecspect/target/whois_contact_link/2".into();
    mapping[2].target = "/ecspect/target/whois_contact_link/0".into();
    let result = plan
        .project_with_linked_associations(
            &source,
            &reordered,
            &proof(&source, &reordered, owners()),
            &proof(&source, &reordered, mapping),
        )
        .map_err(|e| Error::Invalid(format!("reordered rows {e:?}")))?;
    assert_eq!(result.candidate.as_bytes(), reordered);

    // Different original rows must not collapse two source records to one target.
    let mut collapsed = value.clone();
    collapsed["ecspect"]["target"]["whois_contact_link"][1]["contact_ref"] =
        json!("/entity/target/1");
    let collapsed = serde_json::to_vec(&collapsed)?;
    assert!(
        plan.project_with_linked_associations(
            &source,
            &collapsed,
            &proof(&source, &collapsed, owners()),
            &proof(&source, &collapsed, contacts())
        )
        .is_err()
    );

    // Unclaimed owners remain outside this conversion, including their original links.
    let mut unrelated = value.clone();
    unrelated["threat"]["indicator"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("indicators fixture".into()))?
        .push(json!({"id":["C"],"name":"keep.example","type":"domain-name"}));
    let targets = unrelated["entity"]["target"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("targets fixture".into()))?;
    targets
        .push(json!({"ecspect":{"context":{"role":"whois"},"whois":{"contacts_reported":true}}}));
    targets.push(json!({"sub_type":"billing","ecspect":{"context":{"role":"domain_contact"}}}));
    unrelated["ecspect"]["target"]["indicator_whois_link"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("owner links fixture".into()))?
        .push(json!({"indicator_ref":"/threat/indicator/2","whois_ref":"/entity/target/6"}));
    unrelated["ecspect"]["target"]["whois_contact_link"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("contact links fixture".into()))?
        .push(json!({"whois_ref":"/entity/target/6","contact_ref":"/entity/target/7"}));
    let unrelated = serde_json::to_vec(&unrelated)?;
    let preserved = plan
        .project_with_linked_associations(
            &source,
            &unrelated,
            &proof(&source, &unrelated, owners()),
            &proof(&source, &unrelated, contacts()),
        )
        .map_err(|e| Error::Invalid(format!("unrelated owner {e:?}")))?;
    assert_eq!(preserved.candidate.as_bytes(), unrelated);

    let mut extra: Value = serde_json::from_slice(&source)?;
    extra["osint"][0]["whois"]["domain_contacts"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("contacts fixture".into()))?
        .push(json!({"type_id":3}));
    let expanded = serde_json::to_vec(&extra)?;
    let append = plan
        .project_with_linked_associations(
            &expanded,
            ctx,
            &proof(&expanded, ctx, owners()),
            &proof(&expanded, ctx, contacts()),
        )
        .map_err(|e| Error::Invalid(format!("append {e:?}")))?;
    let v: Value = serde_json::from_str(&append.candidate)?;
    assert_eq!(v["entity"]["target"].as_array().map(Vec::len), Some(7));
    assert_eq!(
        v["ecspect"]["target"]["whois_contact_link"][4],
        json!({"whois_ref":"/entity/target/0","contact_ref":"/entity/target/6"})
    );
    Ok(())
}
