//! Pin the native namespace limitation separately from source ownership semantics.
use ecspect_core::{Error, ecs::EcsReference};
use std::collections::BTreeMap;
#[test]
fn native_as_and_geo_locations_require_declared_ecs_owners() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    for (field, kind) in [
        ("threat.indicator.as.number", "long"),
        ("threat.indicator.geo.city_name", "keyword"),
        ("threat.enrichments.indicator.as.number", "long"),
        ("source.as.number", "long"),
        ("host.geo.city_name", "keyword"),
    ] {
        assert_eq!(ecs.field_type(field), Some(kind));
        ecs.check_types(&BTreeMap::from([(field.to_owned(), kind.to_owned())]))?;
    }
    for (field, kind) in [
        ("entity.target.as.number", "long"),
        ("entity.target.geo.city_name", "keyword"),
        ("as.number", "long"),
        ("geo.city_name", "keyword"),
        ("organization.geo.city_name", "keyword"),
        ("user.target.geo.city_name", "keyword"),
    ] {
        assert_eq!(
            ecs.field_type(field),
            None,
            "unexpected native location {field}"
        );
        assert!(
            ecs.check_types(&BTreeMap::from([(field.to_owned(), kind.to_owned())]))
                .is_err()
        );
    }
    let paths = ecs.paths();
    let as_paths: Vec<_> = paths
        .keys()
        .filter(|p| p.contains(".as.") && !p.ends_with(".text"))
        .collect();
    let geo_owners: std::collections::BTreeSet<_> = paths
        .keys()
        .filter_map(|p| p.split_once(".geo.").map(|(owner, _)| owner))
        .collect();
    println!(
        "{}",
        serde_json::json!({"ecs_version":ecs.version(),"source_sha256":ecs.source_sha256(),"native_as_paths":as_paths,"native_geo_owners":geo_owners,"limitation":"Native existence/type does not establish WHOIS or contact ownership"})
    );
    Ok(())
}
