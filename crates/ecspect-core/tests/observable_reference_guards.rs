use ecspect_core::{
    Error,
    model::{definitions::ObjectDef, observables::ObservableCatalogue},
    observables::Compiler,
    raw_document::RawDocument,
    validation::SchemaCompiler,
};
use serde_json::{Value, json};

#[test]
fn selected_observable_reference_keeps_inverse_ownership_and_mirror_guards()
-> Result<(), Box<dyn std::error::Error>> {
    let mut fixture: Value =
        serde_json::from_str(include_str!("fixtures/native-validation/mirrors.json"))?;
    fixture["objects"][0]["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture fields".into()))?
        .push(json!({"path":"event.ecspect.manager_fixture.name","type":"keyword"}));
    fixture["schema"]["fields"]["event.ecspect.manager_fixture"]["fields"]["name"] =
        json!({"cardinality":"scalar"});
    fixture["event"]["event"]["ecspect"]["manager_fixture"][1]["name"] = json!("manager");
    let objects: Vec<ObjectDef> = serde_json::from_value(fixture["objects"].clone())?;
    let native = SchemaCompiler::new(objects.into_iter().map(|o| (o.name.clone(), o)).collect())?;
    let mut compiler = Compiler::new(&native);
    let id = "events/identity/authentication";
    compiler.add_reference_context(id,serde_json::from_value(json!({"class":"authentication","domain":"identity","compatible_event_category":["authentication"],"activities":[{"name":"logon"}],"schema":fixture["schema"]}))?)?;
    let target = "event.ecspect.manager_fixture.name";
    let declarations: ObservableCatalogue = serde_json::from_value(
        json!({"format_version":1,"observables":{"manager":{"value_type":"string","fields":[{
            "path":"event.ecspect.manager_fixture.manager_ref","owner":"event.ecspect.manager_fixture",
            "selector":{"kind":"reference","schema":id,"binding":"manager","target":target}
        }]}}}),
    )?;
    let plan = compiler
        .compile(&declarations)
        .map_err(|f| Error::Invalid(format!("{f:?}")))?;
    let reader = plan
        .reference(id, "manager", target)
        .ok_or_else(|| Error::Invalid("reader absent".into()))?;
    let bytes = serde_json::to_vec(&fixture["event"])?;
    let document = RawDocument::parse(&bytes)?;
    let valid = reader.evaluate(&document);
    assert!(valid.diagnostics.is_empty());
    assert_eq!(valid.values.len(), 1);
    assert_eq!(valid.values[0].value.string(), Some("manager"));
    let extraction = plan.extract(&document, &[], Default::default())?;
    assert_eq!(extraction.occurrences.len(), 1);
    for (path, value, code) in [
        (
            "/event/ecspect/manager_fixture/1/parent_ref",
            json!("/event"),
            "reference",
        ),
        (
            "/event/ecspect/manager_fixture/0/native_ref",
            json!("/user/target/1"),
            "reference_mirror",
        ),
        (
            "/user/entity/relationships/supervises/user/id",
            json!(["alice", "alice", "alias"]),
            "reference_mirror",
        ),
        (
            "/user/entity/relationships/supervises/user/domain",
            json!([]),
            "reference_mirror",
        ),
    ] {
        let mut bad = fixture["event"].clone();
        if let Some(slot) = bad.pointer_mut(path) {
            *slot = value;
        } else {
            bad["user"]["entity"]["relationships"]["supervises"]["user"]["domain"] = value;
        }
        let bytes = serde_json::to_vec(&bad)?;
        let document = RawDocument::parse(&bytes)?;
        let result = reader.evaluate(&document);
        assert!(result.values.is_empty(), "{path}");
        assert!(
            result.diagnostics.iter().any(|d| d.code == code),
            "{path}: {:?}",
            result.diagnostics
        );
        let extraction = plan.extract(&document, &[], Default::default())?;
        assert!(extraction.occurrences.is_empty(), "{path}");
        assert!(
            !extraction.diagnostics.is_empty(),
            "silent native refusal: {path}"
        );
    }
    Ok(())
}
