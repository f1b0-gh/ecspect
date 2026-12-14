//! Synthetic mechanics tests; these do not qualify an actor/application mapping.
use super::*;
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair};
use std::collections::BTreeMap;

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["rules"] = json!([{
        "operation":"object_text", "association_id":"actor_name",
        "source_field":"actor", "source_descend":[], "source_object":"actor",
        "source_value_field":"app_name", "target_path":"service.name",
        "target_object":"objects/service", "target_kind":"keyword",
        "target_encoding":"scalar", "target_validation":"supplied_context", "witnesses":[],
        "reference_route":{
            "source_identity":"selected_object", "anchor":"event.ecspect.actor_observation",
            "links":[{"binding":"actor_name", "reference":"app_name_ref", "owner":"service", "field":"name"}],
            "identity":[{"source_field":"app_uid", "links":[{"binding":"actor_id", "reference":"app_uid_ref", "owner":"service", "field":"id"}]}]
        },
        "meaning":"Synthetic independent application identity and native reference routing, not a semantic catalogue mapping."
    }]);
    let schema = json!({"format_version":1,"fields":{
        "user.name":{"cardinality":"scalar"},
        "service":{"cardinality":"array","fields":{"id":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}}},
        "event.ecspect.actor_observation":{"cardinality":"array","fields":{
            "application_ref":{"cardinality":"scalar"},"app_name_ref":{"cardinality":"scalar"},"app_uid_ref":{"cardinality":"scalar"}}}
    },"record_references":{
        "actor_owner":{"source":{"root":"event.ecspect.actor_observation","descend":[{"field":"application_ref"}]},"target":"service"},
        "actor_name":{"source":{"root":"event.ecspect.actor_observation","descend":[{"field":"app_name_ref"}]},
            "target":{"root":"service","descend":[{"field":"name"}],"value_type":"string"},
            "within":{"kind":"source_ancestor_reference","depth":0,"field":"application_ref","target_field":"name"}},
        "actor_id":{"source":{"root":"event.ecspect.actor_observation","descend":[{"field":"app_uid_ref"}]},
            "target":{"root":"service","descend":[{"field":"id"}],"value_type":"string"},
            "within":{"kind":"source_ancestor_reference","depth":0,"field":"application_ref","target_field":"id"}}
    }});
    for file in ["auth.ncl", "session.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(file);
        let mut document = ecspect_core::evaluate(&path, None)?;
        document["schema"] = schema.clone();
        fs::write(path, nickel(&document)?)?;
    }
    let manifest = f.0.join("catalogue/manifest.ncl");
    let mut document = ecspect_core::evaluate(&manifest, None)?;
    document["entries"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("entries".into()))?
        .extend([
            json!({"id":"objects/service","kind":"native_object","module":"service.ncl"}),
            json!({"id":"objects/actor","kind":"extension_object","module":"actor.ncl"}),
        ]);
    fs::write(manifest, nickel(&document)?)?;
    fs::write(
        f.0.join("catalogue/service.ncl"),
        nickel(
            &json!({"name":"service","instantiated_as":"service","roles":["actor"],"ecs_fields":{"actor":["service.name","service.id"]},"fields":[]}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/actor.ncl"),
        nickel(
            &json!({"name":"actor","instantiated_as":"actor_observation","roles":["target"],"fields":[
                {"path":"event.ecspect.actor_observation.application_ref","type":"keyword"},
                {"path":"event.ecspect.actor_observation.app_name_ref","type":"keyword"},
                {"path":"event.ecspect.actor_observation.app_uid_ref","type":"keyword"}
            ]}),
        )?,
    )?;
    Ok((f, spec))
}

fn documents() -> (Value, Value) {
    (
        json!({"class_uid":3002,"activity_id":1,"actor":{"app_uid":"client-7","app_name":"Client Ω"}}),
        json!({"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"user"},
        "service":[{"id":"other","name":"Untouched"},{"id":"client-7"}],
        "event":{"ecspect":{"actor_observation":[
            {"application_ref":"/service/0","app_uid_ref":"/service/0/id"},
            {"application_ref":"/service/1","app_uid_ref":"/service/1/id","app_name_ref":"/service/1/name"}
        ]}}}),
    )
}

fn project(plan: &ConversionPlan, raw: &Value, context: &Value) -> Result<Option<Value>, Error> {
    let input = serde_json::to_vec(raw)?;
    let target = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let declarations = BTreeMap::from([(
        "actor_name".into(),
        AssociationDeclaration {
            source_sha256: hash(&input),
            context_sha256: hash(&target),
            pairs: if raw.get("actor").is_some() {
                vec![OccurrencePair {
                    source: "/actor".into(),
                    target: "/event/ecspect/actor_observation/1".into(),
                }]
            } else {
                vec![]
            },
        },
    )]);
    let run = plan.project_with_associations(&input, &target, &declarations)?;
    assert_eq!(run.original, input);
    assert_eq!(run.context, target);
    assert_eq!(run.candidate.is_none(), run.report.refusal.is_some());
    assert!(!run.report.complete_source_conversion);
    run.candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}

#[test]
fn root_reference_preserves_selected_owner_and_replays_exactly() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let (raw, context) = documents();
    let mut expected = context.clone();
    expected["service"][1]["name"] = json!("Client Ω");
    assert_eq!(project(&plan, &raw, &context)?, Some(expected.clone()));
    assert_eq!(project(&plan, &raw, &expected)?, Some(expected));
    Ok(())
}

#[test]
fn root_reference_refuses_missing_wrong_and_self_generated_identity() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for value in [
        Value::Null,
        json!(""),
        json!(" "),
        json!(false),
        json!(42),
        json!("foreign"),
    ] {
        let (mut raw, context) = documents();
        raw["actor"]["app_uid"] = value;
        assert!(project(&plan, &raw, &context)?.is_none());
    }
    let (mut raw, context) = documents();
    raw["actor"] = json!({"app_name":"Client Ω"});
    assert!(project(&plan, &raw, &context)?.is_none());
    let mut circular = spec;
    circular["rules"][0]["reference_route"]["identity"][0]["source_field"] = json!("app_name");
    assert!(f.compile(&circular).is_err());
    Ok(())
}

#[test]
fn root_reference_preserves_native_ownership_and_conflict_refusals() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for mutation in 0..6 {
        let (raw, mut context) = documents();
        match mutation {
            0 => {
                context["event"]["ecspect"]["actor_observation"][1]["application_ref"] =
                    json!("/service/0")
            }
            1 => {
                context["event"]["ecspect"]["actor_observation"][1]["app_name_ref"] =
                    json!("/service/0/name")
            }
            2 => {
                context["event"]["ecspect"]["actor_observation"][1]["app_uid_ref"] =
                    json!("/service/0/id")
            }
            3 => {
                context["event"]["ecspect"]["actor_observation"][1]["app_name_ref"] =
                    json!("/service/01/name")
            }
            4 => context["event"]["ecspect"]["actor_observation"][1]["app_name_ref"] = Value::Null,
            _ => context["service"][1]["name"] = json!("Conflict"),
        }
        assert!(
            project(&plan, &raw, &context)?.is_none(),
            "mutation {mutation}"
        );
    }
    Ok(())
}

#[test]
fn root_reference_distinguishes_absent_leaf_absent_owner_and_invalid_shapes() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let (mut raw, mut context) = documents();
    raw["actor"] = json!({"app_uid":"client-7"});
    context["event"]["ecspect"]["actor_observation"][1] = json!({
        "application_ref":"/service/1","app_uid_ref":"/service/1/id"
    });
    assert_eq!(project(&plan, &raw, &context)?, Some(context.clone()));
    for value in [Value::Null, json!([]), json!(true), json!("actor")] {
        raw["actor"] = value;
        assert!(project(&plan, &raw, &context)?.is_none());
    }
    let (mut raw, mut context) = documents();
    raw.as_object_mut()
        .ok_or_else(|| Error::Invalid("source".into()))?
        .remove("actor");
    assert!(project(&plan, &raw, &context)?.is_none());
    context["event"]["ecspect"]["actor_observation"] = json!([]);
    assert_eq!(project(&plan, &raw, &context)?, Some(context));
    Ok(())
}

#[test]
fn root_reference_requires_explicit_bounded_independent_mode() -> Result<(), Error> {
    let (f, original) = fixture()?;
    // Establish a positive preparation first; unrelated setup failures are not refusals.
    f.compile(&original)?;
    for mutation in 0..5 {
        let mut spec = original.clone();
        let route = &mut spec["rules"][0]["reference_route"];
        match mutation {
            0 => {
                route
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("route".into()))?
                    .remove("source_identity");
            }
            1 => route["source_identity"] = json!("parent_presence"),
            2 => route["identity"] = json!([]),
            3 => {
                route["identity"] =
                    json!([route["identity"][0].clone(), route["identity"][0].clone()])
            }
            _ => route["identity"][0]["source_field"] = json!("app_name"),
        }
        assert!(f.compile(&spec).is_err(), "mutation {mutation}");
    }
    Ok(())
}

#[path = "root_reference_alternatives.rs"]
mod alternatives;

#[path = "source_text_agreement.rs"]
mod source_agreements;
