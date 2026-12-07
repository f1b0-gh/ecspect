//! Explicit ECS-derived placements keep upstream type authority and owner scope.
use ecspect_core::{Error, compatibility::Compatibility, model::definitions::ObjectDef};
use serde_json::{Value, json};
use std::collections::BTreeMap;
fn object() -> Value {
    json!({"name":"whois_reuse_metadata","instantiated_as":"whois","roles":["target"],"fields":[{"path":"entity.target.ecspect.whois.as.number","type":"long","ecs_reuse":"threat.indicator.as.number"}]})
}
fn check(guard: &Compatibility, value: Value) -> Result<bool, Error> {
    let object: ObjectDef = serde_json::from_value(value)?;
    Ok(guard
        .check_objects(&BTreeMap::from([(
            "objects/extensions/reuse".into(),
            object,
        )]))
        .is_empty())
}
#[test]
fn explicit_ecs_reuse_requires_exact_types_paths_and_owners() -> Result<(), Error> {
    let guard = Compatibility::load()?;
    assert!(check(&guard, object())?);
    for (path, source, kind) in [
        (
            "entity.target.ecspect.whois.as.organization.name",
            "threat.indicator.as.organization.name",
            "keyword",
        ),
        (
            "entity.target.ecspect.domain_contact.geo.city_name",
            "threat.indicator.geo.city_name",
            "keyword",
        ),
        (
            "entity.target.ecspect.domain_contact.geo.location",
            "threat.indicator.geo.location",
            "geo_point",
        ),
    ] {
        let mut value = object();
        value["fields"][0] = json!({"path":path,"type":kind,"ecs_reuse":source});
        if path.contains("domain_contact") {
            value["instantiated_as"] = json!("domain_contact");
        }
        assert!(check(&guard, value)?, "{path}");
    }
    for (key, value) in [
        ("type", json!("keyword")),
        ("ecs_reuse", json!("source.as.number")),
        ("ecs_reuse", json!("threat.indicator.as.missing")),
        (
            "ecs_reuse",
            json!("threat.indicator.as.organization.name.text"),
        ),
        (
            "path",
            json!("entity.target.ecspect.domain_contact.geo.number"),
        ),
        ("path", json!("entity.target.ecspect.whois.as.other_number")),
        ("path", json!("entity.target.ecspect.whois.other_as.number")),
        ("path", json!("threat.indicator.as.number")),
        ("substring_searchable", json!(true)),
        ("allowed_values", json!(["1"])),
    ] {
        let mut bad = object();
        bad["fields"][0][key] = value;
        assert!(!check(&guard, bad)?, "accepted invalid {key}");
    }
    for (key, value) in [
        ("instantiated_as", json!("domain_contact")),
        ("roles", json!(["actor"])),
        ("within", json!(["parent"])),
        ("state_graph", json!(true)),
        ("ecs_fields", json!({"target":["entity.target.name"]})),
    ] {
        let mut bad = object();
        bad[key] = value;
        assert!(!check(&guard, bad)?, "accepted wrong owner {key}");
    }
    let mut absent = object();
    absent["fields"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture field".into()))?
        .remove("ecs_reuse");
    assert!(!check(&guard, absent)?);
    let mut null = object();
    null["fields"][0]["ecs_reuse"] = Value::Null;
    assert!(serde_json::from_value::<ObjectDef>(null).is_err());
    // Existing ordinary extension fields stay valid; no generic permission is added.
    let mut ordinary = object();
    ordinary["fields"][0] =
        json!({"path":"entity.target.ecspect.whois.registrar","type":"keyword"});
    assert!(check(&guard, ordinary)?);
    Ok(())
}
