use ecspect_core::{
    Error,
    compatibility::Finding,
    model::observables::ObservableCatalogue,
    observables::{Compiler, Plan},
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn source(definitions: Value) -> Result<ObservableCatalogue, Error> {
    Ok(serde_json::from_value(
        json!({"format_version":1,"observables":definitions}),
    )?)
}
fn admitted(compiler: &Compiler<'_>, definitions: Value) -> Result<Plan, Error> {
    compiler
        .compile(&source(definitions)?)
        .map_err(|issues| Error::Invalid(format!("unexpected findings: {issues:?}")))
}
fn requires_code(result: Result<Plan, Vec<Finding>>, code: &str) -> Result<(), Error> {
    let issues = result
        .err()
        .ok_or_else(|| Error::Invalid("unexpected admission".into()))?;
    assert!(
        issues.iter().any(|f| f.code == code),
        "{} findings, first: {:?}",
        issues.len(),
        &issues[..issues.len().min(8)]
    );
    Ok(())
}

#[test]
fn native_recipes_preserve_declared_owners_roles_and_hash_specialization() -> Result<(), Error> {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let compiler = Compiler::new(&schema);
    let plan = admitted(
        &compiler,
        json!({
            "ip":{"value_type":"ip","role":"observed","fields":[{"path":"source.nat.ip","owner":"source.nat"}]},
            "port":{"value_type":"port","fields":[{"path":"source.nat.port","owner":"source.nat"}]},
            "endpoint":{"required_observables":["ip","port"],"linked_fields":[{"ip":"source.nat.ip","port":"source.nat.port"}]},
            "hash":{"value_type":"string","fields":[{"path":"file.hash.sha256","owner":"file"},{"path":"file.hash.md5","owner":"file"}]},
            "sha256":{"required_observables":["hash"],"algorithm":"sha256"},
            "observed-ip":{"required_observables":["ip"]}
        }),
    )?;
    assert_eq!(plan.len(), 6);
    let get = |name| {
        plan.get(name)
            .ok_or_else(|| Error::Invalid(format!("missing {name}")))
    };
    assert_eq!(get("endpoint")?.associations().len(), 1);
    assert_eq!(
        get("endpoint")?.associations()[0].fields["port"],
        "source.nat.port"
    );
    assert_eq!(get("sha256")?.associations().len(), 1);
    assert_eq!(
        get("sha256")?.associations()[0].fields["hash"],
        "file.hash.sha256"
    );
    assert_eq!(get("observed-ip")?.role(), Some("observed"));
    Ok(())
}

#[test]
fn recipe_admission_refuses_missing_cycles_types_and_lifted_array_owners() -> Result<(), Error> {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let compiler = Compiler::new(&schema);
    for (definitions, code) in [
        (
            json!({"derived":{"required_observables":["missing"]}}),
            "OBS3",
        ),
        (
            json!({"a":{"required_observables":["b"]},"b":{"required_observables":["a"]}}),
            "OBS3",
        ),
        (
            json!({"ip":{"value_type":"ip","fields":[{"path":"source.port","owner":"source"}]}}),
            "OBS2",
        ),
        (
            json!({"ip":{"value_type":"ip","fields":[{"path":"source.nat.ip","owner":"source"}]}}),
            "OBS2",
        ),
        (
            json!({"answer":{"value_type":"string","fields":[{"path":"dns.answers.data","owner":"dns"}]}}),
            "OBS2",
        ),
        (
            json!({"text":{"value_type":"string","fields":[{"path":"process.command_line.text","owner":"process"}]}}),
            "OBS2",
        ),
        (
            json!({"ip":{"value_type":"ip","fields":[{"path":"source.ip","owner":"source"}]},"port":{"value_type":"port","fields":[{"path":"destination.port","owner":"destination"}]},"pair":{"required_observables":["ip","port"],"linked_fields":[{"ip":"source.ip","port":"destination.port"}]}}),
            "OBS4",
        ),
    ] {
        requires_code(compiler.compile(&source(definitions)?), code)?;
    }
    Ok(())
}

#[test]
fn conditions_are_inherited_without_widening_or_contradiction() -> Result<(), Error> {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let compiler = Compiler::new(&schema);
    let mut definitions = json!({
        "type":{"value_type":"string","fields":[{"path":"dns.answers.type","owner":"dns.answers"}]},
        "data":{"value_type":"string","fields":[{"path":"dns.answers.data","owner":"dns.answers"}]},
        "answer":{"required_observables":["type","data"],"associations":[{"fields":{"type":"dns.answers.type","data":"dns.answers.data"},"conditions":[{"field":"dns.answers.type","equals":"A","comparison":"ascii_case_insensitive"}]}]},
        "alias":{"required_observables":["answer"]}
    });
    let plan = admitted(&compiler, definitions.clone())?;
    let alias = plan
        .get("alias")
        .ok_or_else(|| Error::Invalid("missing alias".into()))?;
    assert_eq!(alias.associations()[0].conditions[0].equals, "a");
    definitions["alias"]["associations"] = json!([{"fields":{"type":"dns.answers.type","data":"dns.answers.data"},"conditions":[{"field":"dns.answers.type","equals":"AAAA"}]}]);
    requires_code(compiler.compile(&source(definitions)?), "OBS4")?;
    Ok(())
}

#[test]
fn references_never_resolve_from_a_hidden_loader_or_pointer_name() -> Result<(), Error> {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let compiler = Compiler::new(&schema);
    let definitions = json!({"selected":{"value_type":"ip","fields":[{"path":"related.user","owner":"related","selector":{"kind":"reference","schema":"events/identity/authentication","binding":"seen_ip","target":"related.ip"}}]}});
    requires_code(compiler.compile(&source(definitions)?), "OBS6")?;
    Ok(())
}

#[test]
fn recipe_counts_and_dependency_depth_are_bounded() -> Result<(), Error> {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let compiler = Compiler::new(&schema);
    let primitive = json!({"value_type":"string","fields":[{"path":"user.name","owner":"user"}]});
    let many: serde_json::Map<_, _> = (0..4097)
        .map(|i| (format!("item-{i}"), primitive.clone()))
        .collect();
    requires_code(compiler.compile(&source(Value::Object(many))?), "OBS_LIMIT")?;
    let mut deep = serde_json::Map::from_iter([("item-0".into(), primitive)]);
    for i in 1..65 {
        deep.insert(
            format!("item-{i}"),
            json!({"required_observables":[format!("item-{}",i-1)]}),
        );
    }
    requires_code(compiler.compile(&source(Value::Object(deep))?), "OBS_LIMIT")?;
    Ok(())
}

#[test]
fn declaration_names_are_bounded_before_repeating_them_in_associations() -> Result<(), Error> {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let compiler = Compiler::new(&schema);
    let primitive = json!({"value_type":"string","fields":[{"path":"user.name","owner":"user"}]});
    admitted(&compiler, json!({"a".repeat(128): primitive.clone()}))?;
    requires_code(
        compiler.compile(&source(json!({"a".repeat(129):primitive}))?),
        "OBS_LIMIT",
    )?;
    Ok(())
}

#[test]
fn invalid_dependency_findings_are_bounded_without_returning_a_partial_plan() -> Result<(), Error> {
    let schema = SchemaCompiler::new(BTreeMap::new())?;
    let compiler = Compiler::new(&schema);
    let dependencies: Vec<_> = (0..5000).map(|i| format!("absent-{i}")).collect();
    requires_code(
        compiler.compile(&source(
            json!({"derived":{"required_observables":dependencies}}),
        )?),
        "OBS_LIMIT",
    )?;
    Ok(())
}
