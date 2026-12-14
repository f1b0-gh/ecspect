//! An absent source discriminator must remain independent of projected writes.
use super::*;

#[test]
fn writer_cannot_disable_an_untagged_source_binding() -> Result<(), Error> {
    let (f, mut spec) = conditional_fixture()?;
    rewrite_schemas(&f, |schema| {
        let owner = &mut schema["fields"]["event.ecspect.actor_observation"];
        owner["cardinality"] = json!("scalar");
        owner["variant"] = json!({"field":"mode", "required":false,
            "cases":{"A":{}, "B":{}}, "untagged":{}});
        schema["record_references"]["actor_name"]["source"]["variant"] = json!({"untagged":true});
    })?;
    let (mut raw, mut context) = documents();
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
            "meaning":"Synthetic attempt to disable an untagged source binding."}),
        );
    raw["message"] = json!("B");
    match f.compile(&spec) {
        Ok(plan) => assert!(
            scalar_project(&plan, &raw, &context)?.is_none(),
            "writer disabled the untagged native source condition"
        ),
        Err(error) => assert!(error.to_string().contains("independent context"), "{error}"),
    }
    Ok(())
}
