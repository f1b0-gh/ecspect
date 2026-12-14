use ecspect_core::{
    Error,
    model::{definitions::EventSchema, observables::ObservableCatalogue},
    observables::{Compiler, Plan},
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const ID: &str = "events/identity/authentication";
fn event(schema: Value) -> Result<EventSchema, Error> {
    Ok(serde_json::from_value(json!({
        "class":"authentication","domain":"identity",
        "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
        "schema":schema
    }))?)
}
fn schema() -> Value {
    json!({"format_version":1,"fields":{
        "related.user":{"cardinality":"array"},
        "related.ip":{"cardinality":"array"},
        "user":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}},
        "process.pid":{"required":true,"cardinality":"scalar"}
    },"record_references":{
        "seen_ip":{"source":"related.user","target":{"root":"related.ip","value_type":"string"}},
        "seen_user":{"source":"related.user","target":"user","requires":["name"]}
    }})
}
fn declarations(binding: &str, target: &str, kind: &str) -> Result<ObservableCatalogue, Error> {
    Ok(serde_json::from_value(
        json!({"format_version":1,"observables":{
            "selected":{"value_type":kind,"fields":[{"path":"related.user","owner":"related",
                "selector":{"kind":"reference","schema":ID,"binding":binding,"target":target}}]},
            "alias":{"required_observables":["selected"]}
        }}),
    )?)
}
fn compile(compiler: &Compiler<'_>, source: &ObservableCatalogue) -> Result<Plan, Error> {
    compiler
        .compile(source)
        .map_err(|f| Error::Invalid(format!("{f:?}")))
}

#[test]
fn explicit_native_context_admits_scalar_and_object_projections() -> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let mut compiler = Compiler::new(&native);
    compiler.add_reference_context(ID, event(schema())?)?;
    for (binding, target, kind) in [
        ("seen_ip", "related.ip", "ip"),
        ("seen_user", "user.name", "string"),
    ] {
        let plan = compile(&compiler, &declarations(binding, target, kind)?)?;
        assert_eq!(plan.len(), 2);
        assert!(plan.get("alias").is_some());
    }
    Ok(())
}

#[test]
fn native_context_identity_is_checked_and_failed_replacement_is_atomic() -> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let mut compiler = Compiler::new(&native);
    for id in [
        "schema/events/identity/authentication.yml",
        "events/network/authentication",
        "events/identity/network",
    ] {
        assert!(
            compiler
                .add_reference_context(id, event(schema())?)
                .is_err(),
            "{id}"
        );
    }
    compiler.add_reference_context(ID, event(schema())?)?;
    let mut bad = schema();
    bad["record_references"]["seen_ip"]["source"] = json!("process.pid");
    assert!(compiler.add_reference_context(ID, event(bad)?).is_err());
    compile(&compiler, &declarations("seen_ip", "related.ip", "ip")?)?;
    Ok(())
}

#[test]
fn selected_binding_must_prove_exact_source_target_and_value_domain() -> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let mut compiler = Compiler::new(&native);
    compiler.add_reference_context(ID, event(schema())?)?;
    for (binding, target, kind) in [
        ("absent", "related.ip", "ip"),
        ("seen_ip", "user.name", "string"),
        ("seen_user", "user", "string"),
        ("seen_user", "process.pid", "integer"),
    ] {
        assert!(
            compiler
                .compile(&declarations(binding, target, kind)?)
                .is_err(),
            "{binding}/{target}"
        );
    }
    let mut wrong = declarations("seen_ip", "related.ip", "ip")?;
    wrong
        .observables
        .get_mut("selected")
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .fields[0]
        .path = "related.hosts".into();
    assert!(compiler.compile(&wrong).is_err());
    Ok(())
}
