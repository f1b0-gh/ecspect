//! Explicit alternative selection; synthetic routing, not a semantic mapping.
use super::*;
use ecspect_core::validation::{
    NativeReferenceChain, NativeReferenceLink, Selection, ValidationPlan,
};

fn alternative_fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = fixture()?;
    for file in ["auth.ncl", "session.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(file);
        let mut document = ecspect_core::evaluate(&path, None)?;
        let fields = document["schema"]["fields"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture fields".into()))?;
        fields.remove("user.name");
        fields.insert(
            "user".into(),
            json!({"cardinality":"scalar", "fields":{
            "id":{"cardinality":"scalar"}, "name":{"cardinality":"scalar"}}}),
        );
        for (binding, field) in [
            ("actor_owner", None),
            ("actor_name", Some("name")),
            ("actor_id", Some("id")),
        ] {
            let target = match field {
                Some(field) => {
                    json!({"root":"user", "descend":[{"field":field}], "value_type":"string"})
                }
                None => json!({"root":"user"}),
            };
            if field.is_none() {
                document["schema"]["record_references"][binding]["target"] =
                    json!({"root":"service"});
            }
            document["schema"]["record_references"][binding]["target"]["alternatives"] =
                json!([target]);
        }
        fs::write(path, nickel(&document)?)?;
    }
    let route = &mut spec["rules"][0]["reference_route"];
    route["links"][0]["select_alternative"] = json!(true);
    route["identity"][0]["links"][0]["select_alternative"] = json!(true);
    Ok((f, spec))
}

fn native_plan(f: &Fixture) -> Result<ValidationPlan, Error> {
    ValidationPlan::compile(
        &Catalogue::load(&f.0)?,
        &Selection::Event {
            definition: "events/auth".into(),
            activity: "logon".into(),
            profiles: vec!["profiles/flags".into()],
        },
    )
}

fn name_link(owner: &str, explicit: bool) -> Result<NativeReferenceLink, Error> {
    let mut value =
        json!({"binding":"actor_name", "reference":"app_name_ref", "owner":owner, "field":"name"});
    if explicit {
        value["select_alternative"] = json!(true);
    }
    Ok(serde_json::from_value(value)?)
}

#[test]
fn explicit_alternative_projects_only_the_declared_branch_and_replays() -> Result<(), Error> {
    let (f, spec) = alternative_fixture()?;
    let plan = f.compile(&spec)?;
    let (raw, context) = documents();
    let mut expected = context.clone();
    expected["service"][1]["name"] = raw["actor"]["app_name"].clone();
    assert_eq!(project(&plan, &raw, &context)?, Some(expected.clone()));
    assert_eq!(project(&plan, &raw, &expected)?, Some(expected));
    Ok(())
}

#[test]
fn alternative_selection_is_opt_in_and_preserves_legacy_serialization() -> Result<(), Error> {
    let (f, mut spec) = alternative_fixture()?;
    let legacy = name_link("service", false)?;
    assert!(
        serde_json::to_value(&legacy)?
            .get("select_alternative")
            .is_none()
    );
    let plan = native_plan(&f)?;
    assert!(
        NativeReferenceChain::compile(&plan, "event.ecspect.actor_observation", &[legacy]).is_err()
    );
    for explicit in [false, true] {
        spec["rules"][0]["reference_route"]["links"][0]["select_alternative"] = json!(explicit);
        assert_eq!(f.compile(&spec).is_ok(), explicit);
    }
    Ok(())
}

#[test]
fn selected_branch_rejects_other_branches_even_when_their_values_match() -> Result<(), Error> {
    let (f, _) = alternative_fixture()?;
    let plan = native_plan(&f)?;
    let chain = NativeReferenceChain::compile(
        &plan,
        "event.ecspect.actor_observation",
        &[name_link("service", true)?],
    )?;
    let (_, mut context) = documents();
    context["service"][1]["name"] = json!("same");
    context["user"]["name"] = json!("same");
    for (pointer, valid) in [("/service/1/name", true), ("/user/name", false)] {
        context["event"]["ecspect"]["actor_observation"][1]["app_name_ref"] = json!(pointer);
        let bytes = serde_json::to_vec(&context)?;
        assert_eq!(
            chain
                .resolve(
                    &ecspect_core::raw_document::RawDocument::parse(&bytes)?,
                    "/event/ecspect/actor_observation/1"
                )
                .is_ok(),
            valid
        );
    }
    Ok(())
}

#[test]
fn explicit_alternative_cannot_invent_a_target_or_change_its_domain() -> Result<(), Error> {
    let (f, _) = alternative_fixture()?;
    let plan = native_plan(&f)?;
    for owner in ["service", "user"] {
        NativeReferenceChain::compile(
            &plan,
            "event.ecspect.actor_observation",
            &[name_link(owner, true)?],
        )?;
    }
    for owner in ["url", "service.target", "event.ecspect.actor_observation"] {
        assert!(
            NativeReferenceChain::compile(
                &plan,
                "event.ecspect.actor_observation",
                &[name_link(owner, true)?]
            )
            .is_err()
        );
    }
    let mut link = name_link("service", true)?;
    link.field = None;
    assert!(
        NativeReferenceChain::compile_owner_field(
            &plan,
            "event.ecspect.actor_observation",
            &[link],
            "name"
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn alternative_flag_does_not_silently_accept_a_single_target() -> Result<(), Error> {
    let (f, _) = fixture()?;
    let plan = native_plan(&f)?;
    NativeReferenceChain::compile(
        &plan,
        "event.ecspect.actor_observation",
        &[name_link("service", false)?],
    )?;
    assert!(
        NativeReferenceChain::compile(
            &plan,
            "event.ecspect.actor_observation",
            &[name_link("service", true)?]
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn alternative_projection_still_requires_native_owner_consistency() -> Result<(), Error> {
    let (f, spec) = alternative_fixture()?;
    let plan = f.compile(&spec)?;
    let (mut raw, mut context) = documents();
    raw["actor"]["app_uid"] = json!("other");
    context["event"]["ecspect"]["actor_observation"][1]["app_uid_ref"] = json!("/service/0/id");
    assert!(project(&plan, &raw, &context)?.is_none());
    Ok(())
}

#[path = "root_reference_alternative_authority.rs"]
mod admission;
#[path = "reference_authority_regressions.rs"]
mod authority_regressions;
