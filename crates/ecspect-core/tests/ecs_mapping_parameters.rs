use ecspect_core::{Error, ecs::EcsReference};
use serde_json::json;

#[test]
fn pinned_mapping_parameters_preserve_scale_indexing_and_source_options() -> Result<(), Error> {
    let reference = EcsReference::load()?;
    for path in [
        "container.cpu.usage",
        "container.memory.usage",
        "host.cpu.usage",
        "host.target.cpu.usage",
    ] {
        assert_eq!(
            reference.mapping_parameters(path)?,
            json!({"scaling_factor":1000})
        );
    }
    assert_eq!(
        reference.mapping_parameters("event.original")?,
        json!({"index":false,"doc_values":false})
    );
    assert_eq!(
        reference.mapping_parameters("agent.id")?,
        json!({"ignore_above":1024})
    );
    assert_eq!(reference.mapping_parameters("process.pid")?, json!({}));
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("ecs_mapping_parameters_expected.json"))?;
    let mut actual = serde_json::Map::new();
    for (path, field) in reference.paths() {
        if !field.is_multifield() && !field.is_implicit_container() {
            actual.insert(path.to_owned(), reference.mapping_parameters(path)?);
        }
    }
    assert_eq!(actual.len(), 2614);
    assert_eq!(serde_json::Value::Object(actual), expected);
    for path in ["unknown.field", "process", "process.name.text"] {
        assert!(
            reference.mapping_parameters(path).is_err(),
            "accepted non-declaration {path}"
        );
    }
    Ok(())
}

#[test]
fn missing_or_misplaced_scaling_cannot_silently_choose_a_backend_default() -> Result<(), Error> {
    for (kind, parameters) in [
        ("scaled_float", json!({})),
        ("scaled_float", json!({"scaling_factor":0})),
        ("long", json!({"scaling_factor":1000})),
        ("keyword", json!({"unknown":1})),
    ] {
        let decoded = serde_json::from_value::<EcsReference>(
            json!({"version":"9.5.0","source_sha256":"fixture","fields":{"example":{"kind":kind,"many":false,"values":[],"mapping":parameters}}}),
        );
        assert!(
            decoded.is_err()
                || decoded.is_ok_and(|reference| reference.mapping_parameters("example").is_err())
        );
    }
    Ok(())
}

#[test]
fn elastic_plan_preserves_upstream_indexing_options() -> Result<(), Error> {
    let plan = ecspect_core::elastic::Plan::from_definition(json!({
        "id":"mapping-options","ecs_version":"9.5.0","correspondences":{},"fields":[
            {"path":"@timestamp","kind":"date","scope":"ecs","required":true,"many":false},
            {"path":"ecs.version","kind":"keyword","scope":"ecs","required":true,"many":false},
            {"path":"event.original","kind":"keyword","scope":"ecs","required":false,"many":false},
            {"path":"agent.id","kind":"keyword","scope":"ecs","required":false,"many":false}
        ]
    }))?;
    let fields = &plan.mapping()["mappings"]["properties"];
    assert_eq!(
        fields["event"]["properties"]["original"],
        json!({"type":"keyword","index":false,"doc_values":false})
    );
    assert_eq!(
        fields["agent"]["properties"]["id"],
        json!({"type":"keyword","ignore_above":1024})
    );
    assert_eq!(
        fields["@timestamp"],
        json!({"type":"date","format":"strict_date_time"})
    );
    Ok(())
}
