use ecspect_core::{
    Error,
    model::{definitions::ObjectDef, observables::ObservableCatalogue},
    observables::{Compiler, Plan},
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn compiled(schema: &SchemaCompiler, definitions: Value) -> Result<Plan> {
    let declarations: ObservableCatalogue =
        serde_json::from_value(json!({"format_version":1,"observables":definitions}))?;
    Ok(Compiler::new(schema)
        .compile(&declarations)
        .map_err(|e| Error::Invalid(format!("{e:?}")))?)
}

#[test]
fn component_types_keep_native_types_and_alternative_boundaries() -> Result {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiled(
        &schema,
        json!({
            "ip":{"value_type":"ip","fields":[{"path":"source.ip","owner":"source"},{"path":"destination.ip","owner":"destination"}]},
            "port":{"value_type":"port","fields":[{"path":"source.port","owner":"source"},{"path":"destination.port","owner":"destination"}]},
            "endpoint":{"required_observables":["ip"],"optional_observables":["port"],"associations":[
              {"fields":{"ip":"source.ip"},"optional_fields":{"port":"source.port"},"context_fields":[{"path":"source.domain","owner":"source"}]},
              {"fields":{"ip":"destination.ip"},"optional_fields":{"port":"destination.port"}}]}
        }),
    )?;
    for (alternative, prefix) in [(0, "source"), (1, "destination")] {
        let ip = plan
            .component_storage_type("endpoint", alternative, "ip")
            .ok_or("IP type absent")?;
        assert_eq!(ip.path, format!("{prefix}.ip"));
        assert_eq!(ip.source, "ip");
        assert_eq!(ip.projected, "ip");
        let port = plan
            .component_storage_type("endpoint", alternative, "port")
            .ok_or("port type absent")?;
        assert_eq!(port.source, "long");
        assert_eq!(port.projected, "long");
    }
    assert_eq!(
        plan.context_storage_type("endpoint", 0, "source.domain"),
        Some("keyword")
    );
    assert_eq!(
        plan.context_storage_type("endpoint", 1, "source.domain"),
        None
    );
    for (name, alternative, component) in [
        ("absent", 0, "ip"),
        ("endpoint", 2, "ip"),
        ("endpoint", 0, "missing"),
        ("endpoint", 0, "source.ip"),
    ] {
        assert!(
            plan.component_storage_type(name, alternative, component)
                .is_none()
        );
    }
    assert!(
        plan.context_storage_type("endpoint", 0, "source.ip")
            .is_none()
    );
    Ok(())
}

#[test]
fn selectors_distinguish_source_type_from_projected_type() -> Result {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiled(
        &schema,
        json!({
          "origin":{"value_type":"ip","fields":[{"path":"event.original","owner":"event","selector":{"kind":"header","name":"X-Originating-IP","part":"ip_literal"}}]},
          "message-id":{"value_type":"string","fields":[{"path":"event.original","owner":"event","selector":{"kind":"header","name":"Message-ID","part":"message_ids"}}]},
          "mailbox":{"value_type":"string","fields":[{"path":"email.from.address","owner":"email.from","selector":{"kind":"mailbox","part":"address"}}]},
          "domain":{"value_type":"string","fields":[{"path":"source.domain","owner":"source"}]}
        }),
    )?;
    let origin = plan
        .component_storage_type("origin", 0, "origin")
        .ok_or("origin absent")?;
    assert_eq!((origin.source, origin.projected), ("keyword", "ip"));
    let message = plan
        .component_storage_type("message-id", 0, "message-id")
        .ok_or("message absent")?;
    assert_eq!((message.source, message.projected), ("keyword", "keyword"));
    assert_eq!(
        plan.component_storage_type("mailbox", 0, "mailbox")
            .map(|t| t.projected),
        Some("keyword")
    );
    assert_eq!(plan.storage_field_types().len(), 3);
    assert!(!plan.storage_field_types().contains_key("process.pid"));
    Ok(())
}

#[test]
fn reference_projection_uses_the_target_type_after_the_schema_is_dropped() -> Result {
    let plan = {
        let schema = SchemaCompiler::new(BTreeMap::new())?;
        let mut compiler = Compiler::new(&schema);
        compiler.add_reference_context("events/identity/authentication",serde_json::from_value(json!({
          "class":"authentication","domain":"identity","compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
          "schema":{"format_version":1,"fields":{"related.user":{"cardinality":"array"},"related.ip":{"cardinality":"array"}},
          "record_references":{"seen":{"source":"related.user","target":{"root":"related.ip","value_type":"string"}}}}
        }))?)?;
        let defs = serde_json::from_value(json!({"format_version":1,"observables":{
          "selected":{"value_type":"ip","fields":[{"path":"related.user","owner":"related","selector":{"kind":"reference","schema":"events/identity/authentication","binding":"seen","target":"related.ip"}}]}
        }}))?;
        compiler
            .compile(&defs)
            .map_err(|e| Error::Invalid(format!("{e:?}")))?
    };
    let ty = plan
        .component_storage_type("selected", 0, "selected")
        .ok_or("reference absent")?;
    assert_eq!(ty.path, "related.user");
    assert_eq!(ty.source, "keyword");
    assert_eq!(ty.projected, "ip");
    assert_eq!(plan.storage_field_types().len(), 2);
    assert_eq!(
        plan.storage_field_types()
            .get("related.ip")
            .map(String::as_str),
        Some("ip")
    );
    Ok(())
}

#[test]
fn hash_specializations_resolve_the_inherited_component_not_the_alias() -> Result {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiled(
        &schema,
        json!({
          "hash":{"value_type":"string","fields":[{"path":"file.hash.sha256","owner":"file"}]},
          "sha256":{"required_observables":["hash"],"algorithm":"sha256"}
        }),
    )?;
    assert_eq!(
        plan.component_storage_type("sha256", 0, "hash")
            .map(|t| t.projected),
        Some("keyword")
    );
    assert!(plan.component_storage_type("sha256", 0, "sha256").is_none());
    assert_eq!(plan.storage_field_types().len(), 1);
    Ok(())
}

#[test]
fn custom_context_types_are_retained_without_copying_unused_custom_fields() -> Result {
    let object: ObjectDef = serde_json::from_value(
        json!({"name":"demo","instantiated_as":"demo","roles":["target"],"fields":[
      {"path":"dns.ecspect.demo.flag","type":"boolean"},{"path":"dns.ecspect.demo.count","type":"long"}]}),
    )?;
    let schema = SchemaCompiler::new(BTreeMap::from([("objects/extensions/demo".into(), object)]))?;
    let plan = compiled(
        &schema,
        json!({
          "name":{"value_type":"string","fields":[{"path":"dns.id","owner":"dns"}]},
          "question":{"required_observables":["name"],"associations":[{"fields":{"name":"dns.id"},"context_fields":[{"path":"dns.ecspect.demo.flag","owner":"dns"}]}]}
        }),
    )?;
    assert_eq!(
        plan.context_storage_type("question", 0, "dns.ecspect.demo.flag"),
        Some("boolean")
    );
    assert_eq!(plan.storage_field_types().len(), 2);
    assert!(
        !plan
            .storage_field_types()
            .contains_key("dns.ecspect.demo.count")
    );
    Ok(())
}
