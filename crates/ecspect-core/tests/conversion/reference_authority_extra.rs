//! Additional preservation and selected-object witness boundaries.
use super::*;

#[test]
fn writer_cannot_disable_the_source_binding_after_projection() -> Result<(), Error> {
    let (f, mut spec) = conditional_fixture()?;
    rewrite_schemas(&f, |schema| {
        schema["fields"]["event.ecspect.actor_observation"]["cardinality"] = json!("scalar");
    })?;
    let (mut raw, mut context) = conditional_documents();
    context["event"]["ecspect"]["actor_observation"] =
        context["event"]["ecspect"]["actor_observation"][1].clone();
    let mut expected = context.clone();
    expected["service"][1]["name"] = raw["actor"]["app_name"].clone();
    assert_eq!(
        scalar_project(&f.compile(&spec)?, &raw, &context)?,
        Some(expected)
    );
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture rules".into()))?
        .push(
            json!({"operation":"identity_string", "source_field":"message",
            "target_path":"event.ecspect.actor_observation.mode", "target_object":"objects/actor",
            "meaning":"Synthetic attempt to disable an authority constraint after writing."}),
        );
    raw["message"] = json!("B");
    match f.compile(&spec) {
        Ok(plan) => assert!(
            scalar_project(&plan, &raw, &context)?.is_none(),
            "writer disabled the native source condition"
        ),
        Err(error) => assert!(error.to_string().contains("independent context"), "{error}"),
    }
    Ok(())
}

#[test]
fn all_supplied_distinct_witnesses_must_agree() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    rewrite_schemas(&f, |schema| {
        schema["fields"]["service"]["fields"]["version"] = json!({"cardinality":"scalar"});
        schema["fields"]["event.ecspect.actor_observation"]["fields"]["app_version_ref"] =
            json!({"cardinality":"scalar"});
        let mut reference = schema["record_references"]["actor_id"].clone();
        reference["source"]["descend"][0]["field"] = json!("app_version_ref");
        reference["target"]["descend"][0]["field"] = json!("version");
        reference["within"]["target_field"] = json!("version");
        schema["record_references"]["actor_version"] = reference;
    })?;
    let path = f.0.join("catalogue/actor.ncl");
    let mut object = ecspect_core::evaluate(&path, None)?;
    object["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture fields".into()))?
        .push(json!({"path":"event.ecspect.actor_observation.app_version_ref","type":"keyword"}));
    fs::write(path, nickel(&object)?)?;
    let path = f.0.join("catalogue/service.ncl");
    let mut object = ecspect_core::evaluate(&path, None)?;
    object["ecs_fields"]["actor"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture native fields".into()))?
        .push(json!("service.version"));
    fs::write(path, nickel(&object)?)?;
    let mut second = spec["rules"][0]["reference_route"]["identity"][0].clone();
    second["source_field"] = json!("invoked_by");
    second["links"][0] = json!({"binding":"actor_version","reference":"app_version_ref","owner":"service","field":"version"});
    spec["rules"][0]["reference_route"]["identity"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture identities".into()))?
        .push(second);
    let plan = f.compile(&spec)?;
    let (raw, mut context) = documents();
    context["service"][1]["version"] = json!("client-7");
    context["event"]["ecspect"]["actor_observation"][1]["app_version_ref"] =
        json!("/service/1/version");
    let mut expected = context.clone();
    expected["service"][1]["name"] = raw["actor"]["app_name"].clone();
    assert_eq!(project(&plan, &raw, &context)?, Some(expected.clone()));
    for (value, accepted) in [
        (json!("client-7"), true),
        (json!(""), false),
        (json!("  "), false),
        (json!("other"), false),
        (Value::Null, false),
    ] {
        let mut raw = raw.clone();
        raw["actor"]["invoked_by"] = value;
        assert_eq!(
            project(&plan, &raw, &context)?,
            accepted.then(|| expected.clone())
        );
    }
    Ok(())
}

#[test]
fn eight_distinct_declared_witnesses_are_admitted_but_nine_are_not() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    spec["rules"][0]["source_field"] = json!("device");
    spec["rules"][0]["source_object"] = json!("device");
    spec["rules"][0]["source_value_field"] = json!("name");
    let fields = [
        "uid",
        "uid_alt",
        "instance_uid",
        "boot_uid",
        "autoscale_uid",
        "interface_uid",
        "subnet_uid",
        "vpc_uid",
        "vlan_uid",
    ];
    let identity = spec["rules"][0]["reference_route"]["identity"][0].clone();
    for count in [8, 9] {
        let identities: Vec<_> = (0..count)
            .map(|n| {
                let mut witness = identity.clone();
                witness["source_field"] = json!(fields[n]);
                witness
            })
            .collect();
        spec["rules"][0]["reference_route"]["identity"] = json!(identities);
        match (count, f.compile(&spec)) {
            (8, Ok(_)) => (),
            (9, Err(error)) => assert!(error.to_string().contains("identit"), "{error}"),
            (8, Err(error)) => return Err(error),
            _ => return Err(Error::Invalid("nine witnesses were admitted".into())),
        }
    }
    Ok(())
}
