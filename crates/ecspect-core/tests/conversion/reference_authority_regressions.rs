//! Review regressions: supplied context, not later writers, grants authority.
use super::*;

fn rewrite_schemas(f: &Fixture, mut update: impl FnMut(&mut Value)) -> Result<(), Error> {
    for file in ["auth.ncl", "session.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(file);
        let mut document = ecspect_core::evaluate(&path, None)?;
        update(&mut document["schema"]);
        fs::write(path, nickel(&document)?)?;
    }
    Ok(())
}

fn conditional_fixture() -> Result<(Fixture, Value), Error> {
    let (f, spec) = alternative_fixture()?;
    rewrite_schemas(&f, |schema| {
        let owner = &mut schema["fields"]["event.ecspect.actor_observation"];
        owner["fields"]["mode"] = json!({"cardinality":"scalar"});
        owner["variant"] = json!({"field":"mode", "required":true, "cases":{"A":{},"B":{}}});
        schema["record_references"]["actor_name"]["source"]["variant"] = json!("A");
    })?;
    let path = f.0.join("catalogue/actor.ncl");
    let mut object = ecspect_core::evaluate(&path, None)?;
    object["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture extension fields".into()))?
        .push(json!({"path":"event.ecspect.actor_observation.mode","type":"keyword"}));
    fs::write(path, nickel(&object)?)?;
    Ok((f, spec))
}

fn conditional_documents() -> (Value, Value) {
    let (raw, mut context) = documents();
    context["event"]["ecspect"]["actor_observation"][0]["mode"] = json!("A");
    context["event"]["ecspect"]["actor_observation"][1]["mode"] = json!("A");
    (raw, context)
}

#[test]
fn inactive_binding_cannot_authorize_a_full_projection() -> Result<(), Error> {
    let (f, spec) = conditional_fixture()?;
    let plan = f.compile(&spec)?;
    let (raw, mut context) = conditional_documents();
    let mut expected = context.clone();
    expected["service"][1]["name"] = raw["actor"]["app_name"].clone();
    assert_eq!(project(&plan, &raw, &context)?, Some(expected));
    context["event"]["ecspect"]["actor_observation"][1]["mode"] = json!("B");
    assert!(
        project(&plan, &raw, &context)?.is_none(),
        "inactive named source supplied projection authority"
    );
    Ok(())
}

fn scalar_project(
    plan: &ConversionPlan,
    raw: &Value,
    context: &Value,
) -> Result<Option<Value>, Error> {
    let input = serde_json::to_vec(raw)?;
    let target = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let declarations = std::collections::BTreeMap::from([(
        "actor_name".into(),
        ecspect_core::conversion::AssociationDeclaration {
            source_sha256: hash(&input),
            context_sha256: hash(&target),
            pairs: vec![ecspect_core::conversion::OccurrencePair {
                source: "/actor".into(),
                target: "/event/ecspect/actor_observation".into(),
            }],
        },
    )]);
    let run = plan.project_with_associations(&input, &target, &declarations)?;
    assert_eq!(run.original, input);
    assert_eq!(run.context, target);
    assert_eq!(run.candidate.is_none(), run.report.refusal.is_some());
    run.candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}

#[test]
fn another_writer_cannot_supply_missing_native_ownership() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    rewrite_schemas(&f, |schema| {
        schema["fields"]["event.ecspect.actor_observation"]["cardinality"] = json!("scalar");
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
    spec["rules"].as_array_mut().ok_or_else(|| Error::Invalid("fixture rules".into()))?
        .push(json!({"operation":"identity_string", "source_field":"message",
            "target_path":"event.ecspect.actor_observation.application_ref", "target_object":"objects/actor",
            "meaning":"Synthetic hostile owner-pointer writer, not a production correspondence."}));
    let plan = f.compile(&spec)?;
    {
        raw["message"] = json!("/service/1");
        context["event"]["ecspect"]["actor_observation"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture scalar actor".into()))?
            .remove("application_ref");
        assert!(
            scalar_project(&plan, &raw, &context)?.is_none(),
            "writer manufactured native owner authority"
        );
    }
    Ok(())
}

#[path = "reference_authority_extra.rs"]
mod extra;
#[path = "reference_authority_untagged.rs"]
mod untagged;
