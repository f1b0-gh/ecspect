use ecspect_core::{Error, ecs::EcsReference};
use std::collections::BTreeMap;

#[test]
fn every_pinned_ecs_path_is_resolved_and_type_changes_are_refused() -> Result<(), Error> {
    let reference = EcsReference::load()?;
    let paths = reference.paths();
    assert_eq!(paths.len(), 3418);
    let types = paths
        .iter()
        .map(|(path, field)| (path.to_string(), field.kind().to_owned()))
        .collect();
    assert!(
        ecspect_core::compatibility::Compatibility::load()?
            .check_types(&types)
            .is_empty()
    );
    assert_eq!(paths.values().filter(|f| f.is_multifield()).count(), 120);
    assert_eq!(
        paths.values().filter(|f| f.is_implicit_container()).count(),
        684
    );
    assert_eq!(reference.version(), "9.5.0");
    assert_eq!(
        reference.source_sha256(),
        "bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"
    );
    for (path, field) in &paths {
        let accepted = BTreeMap::from([(path.to_string(), field.kind().to_string())]);
        reference.check_types(&accepted)?;
        let changed = if field.kind() == "keyword" {
            "long"
        } else {
            "keyword"
        };
        assert!(
            reference
                .check_types(&BTreeMap::from([(path.to_string(), changed.into())]))
                .is_err(),
            "accepted change to {path}"
        );
    }
    assert_eq!(paths.get("source.ip").map(|f| f.kind()), Some("ip"));
    assert_eq!(
        paths.get("host.geo.location").map(|f| f.kind()),
        Some("geo_point")
    );
    assert_eq!(
        paths.get("process.name.text").map(|f| f.kind()),
        Some("match_only_text")
    );
    assert!(
        !paths
            .get("process.name.text")
            .is_some_and(|f| f.is_event_field())
    );
    assert!(
        reference
            .check_types(&BTreeMap::from([(
                "source.unknown".into(),
                "keyword".into()
            )]))
            .is_err()
    );
    assert!(reference.check_types(&BTreeMap::new()).is_err());
    Ok(())
}
