//! The cumulative owner reuses six exact ECS leaf contracts without sharing values.
use ecspect_core::{Error, compatibility::Compatibility, model::definitions::ObjectDef};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn check(guard: &Compatibility, value: Value) -> Result<bool, Error> {
    let object: ObjectDef = serde_json::from_value(value)?;
    Ok(guard
        .check_objects(&BTreeMap::from([(
            "objects/extensions/cumulative_traffic_observation".into(),
            object,
        )]))
        .is_empty())
}

fn owner() -> Value {
    let mut fields = Vec::new();
    for entity in ["network", "source", "destination"] {
        for leaf in ["bytes", "packets"] {
            fields.push(json!({
                "path":format!("event.ecspect.cumulative_traffic_observation.{entity}.{leaf}"),
                "type":"long", "ecs_reuse":format!("{entity}.{leaf}")
            }));
        }
    }
    json!({"name":"cumulative_traffic_observation", "instantiated_as":"cumulative_traffic_observation",
           "roles":["target"], "fields":fields})
}

#[test]
fn cumulative_traffic_counters_reuse_exact_ecs_leaf_types() -> Result<(), Error> {
    let guard = Compatibility::load()?;
    assert!(
        check(&guard, owner())?,
        "the six explicit cumulative counter placements must be admitted"
    );
    for (key, value) in [
        ("type", json!("keyword")),
        ("ecs_reuse", json!("source.bytes")),
        ("ecs_reuse", json!("network.packets")),
        ("ecs_reuse", json!("network.bytes.text")),
        ("allowed_values", json!(["1"])),
        ("substring_searchable", json!(true)),
        (
            "path",
            json!("event.ecspect.cumulative_traffic_observation.network.protocol"),
        ),
        (
            "path",
            json!("event.ecspect.traffic_observation.network.bytes"),
        ),
    ] {
        let mut bad = owner();
        bad["fields"][0][key] = value;
        assert!(!check(&guard, bad)?, "accepted counter drift: {key}");
    }
    for (key, value) in [
        ("instantiated_as", json!("traffic_observation")),
        ("roles", json!(["actor"])),
        ("within", json!(["parent"])),
        ("state_graph", json!(true)),
        ("ecs_fields", json!({"target":["network.bytes"]})),
    ] {
        let mut bad = owner();
        bad[key] = value;
        assert!(!check(&guard, bad)?, "accepted counter owner drift: {key}");
    }
    let mut missing = owner();
    missing["fields"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("field fixture".into()))?
        .remove("ecs_reuse");
    assert!(
        !check(&guard, missing)?,
        "reserved counters require ECS provenance"
    );
    Ok(())
}

#[test]
fn admitted_whois_reuse_remains_valid() -> Result<(), Error> {
    let guard = Compatibility::load()?;
    assert!(check(
        &guard,
        json!({"name":"whois_metadata", "instantiated_as":"whois", "roles":["target"],
        "fields":[{"path":"entity.target.ecspect.whois.as.number", "type":"long", "ecs_reuse":"threat.indicator.as.number"}]})
    )?);
    Ok(())
}
