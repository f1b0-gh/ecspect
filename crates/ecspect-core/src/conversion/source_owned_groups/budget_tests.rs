use crate::conversion::{
    AssociationDeclaration, OccurrencePair, associations::declarations_budget,
};
use std::collections::BTreeMap;
fn declared(count: usize) -> AssociationDeclaration {
    AssociationDeclaration {
        source_sha256: "0".repeat(64),
        context_sha256: "1".repeat(64),
        pairs: (0..count)
            .map(|i| OccurrencePair {
                source: format!("/source/{i}"),
                target: format!("/target/{i}"),
            })
            .collect(),
    }
}
#[test]
fn association_count_is_shared_across_partitions_including_empty_projections() {
    let mut all = BTreeMap::from([
        ("one".into(), declared(2048)),
        ("two".into(), declared(2048)),
    ]);
    assert!(declarations_budget(&all).is_ok());
    all.insert("three".into(), declared(1));
    assert!(declarations_budget(&all).is_err());
    all.remove("three");
    all.insert("two".into(), declared(2049));
    assert!(declarations_budget(&all).is_err());
}
#[test]
fn pointer_budget_is_shared_and_digest_shape_stays_checked() {
    let mut first = declared(2);
    for pair in &mut first.pairs {
        pair.source = "s".repeat(300_000);
    }
    let mut all = BTreeMap::from([("one".into(), first.clone())]);
    assert!(declarations_budget(&all).is_ok());
    all.insert("two".into(), first);
    assert!(declarations_budget(&all).is_err());
    all = BTreeMap::from([("one".into(), declared(0))]);
    assert!(declarations_budget(&all).is_ok());
    if let Some(value) = all.get_mut("one") {
        value.source_sha256.clear();
    }
    assert!(declarations_budget(&all).is_err());
}
