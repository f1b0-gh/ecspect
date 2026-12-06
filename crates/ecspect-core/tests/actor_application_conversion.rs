//! Independent examples: preserve the explicitly referenced client, never the API server.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, path::PathBuf, sync::OnceLock};

fn root() -> PathBuf {
    env::var_os("ECSPECT_ACTOR_APPLICATION_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        ConversionPlan::load(
            &Catalogue::load(&root())?,
            "ocsf.api_activity.actor_application_name",
        )
    })
    .as_ref()
    .map_err(|error| Error::Invalid(error.to_string()))
}

fn remove(value: &mut Value, pointer: &str, field: &str) -> Result<(), Error> {
    value
        .pointer_mut(pointer)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid("fixture object absent".into()))?
        .remove(field);
    Ok(())
}

fn fixture(activity: u64) -> Result<(Value, Value, Value), Error> {
    // These are runtime inputs alongside the explicitly selected catalogue.
    // A Cargo source archive must compile without a parent checkout's fixtures.
    let fixtures = root().join("fixtures/actor-application");
    let mut raw: Value = serde_json::from_slice(&std::fs::read(fixtures.join("raw.json"))?)?;
    let mut context: Value =
        serde_json::from_slice(&std::fs::read(fixtures.join("context.json"))?)?;
    let mut expected: Value =
        serde_json::from_slice(&std::fs::read(fixtures.join("expected.json"))?)?;
    let action = match activity {
        1 => "create",
        2 => "read",
        3 => "update",
        4 => "delete",
        0 => "unknown",
        _ => "custom",
    };
    raw["activity_id"] = json!(activity);
    if activity == 99 {
        raw["activity_name"] = json!("Custom API operation");
    }
    for value in [&mut context, &mut expected] {
        value["event"]["action"] = json!(format!("provider.{action}_resource"));
        if matches!(activity, 0 | 99) {
            remove(value, "/ecspect", "class")?;
            remove(value, "/ecspect", "activity")?;
            value["ecspect"]["normalization"]["unmapped"] = json!([{
                "source_field":"activity_id",
                "reason":if activity == 0 {"unknown_value"} else {"unsupported"},
            }]);
        } else {
            value["ecspect"]["activity"] = json!(action);
        }
    }
    Ok((raw, context, expected))
}

fn project(raw: &Value, context: &Value) -> Result<Option<Value>, Error> {
    project_at(raw, context, "/event/ecspect/actor_observation/0")
}
fn project_at(raw: &Value, context: &Value, actor: &str) -> Result<Option<Value>, Error> {
    let source = serde_json::to_vec(raw)?;
    let supplied = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let associations = BTreeMap::from([(
        "actor_application".into(),
        AssociationDeclaration {
            source_sha256: hash(&source),
            context_sha256: hash(&supplied),
            pairs: vec![OccurrencePair {
                source: "/actor".into(),
                target: actor.into(),
            }],
        },
    )]);
    let result = plan()?.project_with_associations(&source, &supplied, &associations)?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, supplied);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(result.candidate.is_none(), result.report.refusal.is_some());
    assert_eq!(
        result.candidate.is_none(),
        result.report.candidate_sha256.is_none()
    );
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Into::into)
}

#[test]
fn all_activities_preserve_the_referenced_client_and_replay_without_touching_neighbors()
-> Result<(), Error> {
    for activity in [0, 1, 2, 3, 4, 99] {
        for canonical in [
            None,
            Some(json!({})),
            Some(json!({"uid":"client-7"})),
            Some(json!({"name":"Client Ω"})),
            Some(json!({"uid":"client-7","name":"Client Ω"})),
        ] {
            let (mut raw, context, expected) = fixture(activity)?;
            if let Some(canonical) = canonical {
                raw["actor"]["application"] = canonical;
            }
            assert_eq!(
                project(&raw, &context)?,
                Some(expected.clone()),
                "activity {activity}"
            );
            assert_eq!(
                project(&raw, &expected)?,
                Some(expected),
                "replay {activity}"
            );
        }
    }
    Ok(())
}

#[test]
fn producer_text_is_not_trimmed_folded_or_parsed() -> Result<(), Error> {
    for activity in [0, 1, 2, 3, 4, 99] {
        for text in ["", " ", "  Client Ω  ", "CLIENT", "00042", "e\u{301}"] {
            let (mut raw, context, mut expected) = fixture(activity)?;
            raw["actor"]["app_name"] = json!(text);
            raw["actor"]["application"] = json!({"uid":"client-7","name":text});
            expected["service"]["origin"][1]["name"] = json!(text);
            assert_eq!(
                project(&raw, &context)?,
                Some(expected),
                "{activity}/{text:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn malformed_or_conflicting_source_never_publishes_a_partial_candidate() -> Result<(), Error> {
    for activity in [0, 1, 2, 3, 4, 99] {
        for mutation in 0..17 {
            let (mut raw, context, _) = fixture(activity)?;
            match mutation {
                0 => remove(&mut raw, "/actor", "app_uid")?,
                1 => raw["actor"]["app_uid"] = json!(""),
                2 => raw["actor"]["app_uid"] = json!(" \t"),
                3 => raw["actor"]["app_uid"] = Value::Null,
                4 => raw["actor"]["app_uid"] = json!("other-client"),
                5 => raw["actor"]["app_name"] = Value::Null,
                6 => raw["actor"]["app_name"] = json!(9007199254740993_u64),
                7 => raw["actor"]["app_name"] = json!([]),
                8 => raw["actor"]["app_name"] = json!({}),
                9 => raw["actor"]["app_name"] = json!(false),
                10 => raw["actor"]["application"] = Value::Null,
                11 => raw["actor"]["application"] = json!([]),
                12 => raw["actor"]["application"] = json!("client-7"),
                13 => raw["actor"]["application"] = json!({"uid":"different-client"}),
                14 => raw["actor"]["application"] = json!({"name":"CLIENT Ω"}),
                15 => raw["actor"]["application"] = json!({"uid":null}),
                _ => raw["actor"]["application"] = json!({"name":null}),
            }
            assert!(
                project(&raw, &context)?.is_none(),
                "accepted {activity}/{mutation}"
            );
        }
    }
    Ok(())
}

#[test]
fn supplied_context_must_establish_the_same_actor_application_and_origin_role() -> Result<(), Error>
{
    for activity in [0, 1, 2, 3, 4, 99] {
        for mutation in 0..8 {
            let (raw, mut context, _) = fixture(activity)?;
            match mutation {
                0 => context["service"]["origin"][1]["name"] = json!("Different client"),
                1 => context["service"]["origin"][1]["id"] = json!("different-id"),
                2 => {
                    context["event"]["ecspect"]["actor_observation"][0]["application_ref"] =
                        json!("/event/ecspect/application_observation/1")
                }
                3 => {
                    context["event"]["ecspect"]["application_observation"][0]["uid_ref"] =
                        json!("/service/origin/0/id")
                }
                4 => {
                    context["event"]["ecspect"]["application_observation"][0]["native_ref"] =
                        json!("/service/origin/0")
                }
                5 => {
                    context["event"]["ecspect"]["application_observation"][0]["native_scope"] =
                        json!("target")
                }
                6 => {
                    context["service"]["target"] = json!({"id":"client-7"});
                    context["event"]["ecspect"]["application_observation"][0]["native_ref"] =
                        json!("/service/target");
                }
                _ => {
                    context["ecspect"]["target"]["event"]["actor_observation_ref"] =
                        json!("/event/ecspect/actor_observation/1")
                }
            }
            assert!(
                project(&raw, &context)?.is_none(),
                "accepted {activity}/{mutation}"
            );
        }
    }
    Ok(())
}

#[test]
fn missing_name_stays_absent_without_bypassing_independent_identity_or_coexistence()
-> Result<(), Error> {
    for activity in [0, 1, 2, 3, 4, 99] {
        let (mut raw, mut context, _) = fixture(activity)?;
        remove(&mut raw, "/actor", "app_name")?;
        remove(
            &mut context,
            "/event/ecspect/application_observation/0",
            "name_ref",
        )?;
        assert_eq!(project(&raw, &context)?, Some(context.clone()));
        // Canonical-only name is outside this explicitly legacy name projection.
        raw["actor"]["application"] = json!({"uid":"client-7","name":"Canonical only"});
        assert_eq!(project(&raw, &context)?, Some(context.clone()));
        raw["actor"]["application"] = json!({"uid":"different-client"});
        assert!(project(&raw, &context)?.is_none());
        remove(&mut raw, "/actor", "application")?;
        remove(&mut raw, "/actor", "app_uid")?;
        assert!(project(&raw, &context)?.is_none());
    }
    Ok(())
}

#[test]
fn class_activity_and_native_validation_are_not_bypassed_by_a_valid_name() -> Result<(), Error> {
    for mutation in 0..5 {
        let (mut raw, mut context, _) = fixture(1)?;
        match mutation {
            0 => raw["class_uid"] = json!(3002),
            1 => raw["activity_id"] = json!(42),
            2 => raw["type_uid"] = json!(600302),
            3 => context["event"]["action"] = json!(""),
            _ => context["ecspect"]["activity"] = json!("delete"),
        }
        assert!(
            project(&raw, &context)?.is_none(),
            "accepted classification mutation {mutation}"
        );
    }
    Ok(())
}

#[test]
fn two_valid_actor_chains_must_not_override_the_event_selected_actor() -> Result<(), Error> {
    let mut accepted = Vec::new();
    for activity in [0, 1, 2, 3, 4, 99] {
        let (raw, mut context, _) = fixture(activity)?;
        context["event"]["ecspect"]["actor_observation"] = json!([
            {"application_ref":"/event/ecspect/application_observation/0"},
            {"application_ref":"/event/ecspect/application_observation/1"}]);
        context["event"]["ecspect"]["application_observation"] = json!([
            {"native_scope":"origin", "native_ref":"/service/origin/1",
             "uid_ref":"/service/origin/1/id", "name_ref":"/service/origin/1/name"},
            {"native_scope":"origin", "native_ref":"/service/origin/0",
             "uid_ref":"/service/origin/0/id", "name_ref":"/service/origin/0/name"}]);
        context["ecspect"]["target"]["event"]["actor_observation_ref"] =
            json!("/event/ecspect/actor_observation/1");
        let observed = project(&raw, &context)?.is_some();
        println!("activity {activity}: unrelated actor accepted={observed}");
        if observed {
            accepted.push(activity);
        }
    }
    assert!(
        accepted.is_empty(),
        "accepted projections through a different valid actor: {accepted:?}"
    );
    Ok(())
}

#[test]
fn the_event_selected_actor_can_be_a_later_array_element() -> Result<(), Error> {
    for activity in [0, 1, 2, 3, 4, 99] {
        let (raw, mut context, _) = fixture(activity)?;
        context["event"]["ecspect"]["actor_observation"] = json!([
            {"application_ref":"/event/ecspect/application_observation/1"},
            {"application_ref":"/event/ecspect/application_observation/0"}]);
        context["event"]["ecspect"]["application_observation"] = json!([
            {"native_scope":"origin", "native_ref":"/service/origin/1",
             "uid_ref":"/service/origin/1/id", "name_ref":"/service/origin/1/name"},
            {"native_scope":"origin", "native_ref":"/service/origin/0",
             "uid_ref":"/service/origin/0/id", "name_ref":"/service/origin/0/name"}]);
        context["ecspect"]["target"]["event"]["actor_observation_ref"] =
            json!("/event/ecspect/actor_observation/1");
        let mut expected = context.clone();
        expected["service"]["origin"][1]["name"] = json!("Client Ω");
        assert_eq!(
            project_at(&raw, &context, "/event/ecspect/actor_observation/1")?,
            Some(expected)
        );
    }
    Ok(())
}

#[test]
fn root_actor_reference_is_required_and_canonical_even_without_a_name_write() -> Result<(), Error> {
    for activity in [0, 1, 2, 3, 4, 99] {
        for absent_name in [false, true] {
            for reference in [
                None,
                Some(Value::Null),
                Some(json!([])),
                Some(json!(0)),
                Some(json!("/event/ecspect/actor_observation/00")),
                Some(json!("/event/ecspect/actor_observation/0/application_ref")),
            ] {
                let (mut raw, mut context, _) = fixture(activity)?;
                if absent_name {
                    remove(&mut raw, "/actor", "app_name")?;
                    remove(
                        &mut context,
                        "/event/ecspect/application_observation/0",
                        "name_ref",
                    )?;
                }
                if let Some(reference) = reference {
                    context["ecspect"]["target"]["event"]["actor_observation_ref"] = reference;
                } else {
                    remove(
                        &mut context,
                        "/ecspect/target/event",
                        "actor_observation_ref",
                    )?;
                }
                assert!(
                    project(&raw, &context)?.is_none(),
                    "accepted missing/malformed anchor {activity}/{absent_name}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn root_anchor_admission_requires_the_declared_scalar_source_binding_and_owner() -> Result<(), Error>
{
    use ecspect_core::validation::{NativeAnchorReference, Selection, ValidationPlan};
    let root = env::var_os("ECSPECT_ACTOR_APPLICATION_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/cloud/api_activity".into(),
            activity: "create".into(),
            profiles: vec![
                "profiles/cloud/event_aggregation".into(),
                "profiles/cloud/api_source_context".into(),
            ],
        },
    )?;
    let binding = "event_actor_observation";
    let source = "ecspect.target.event.actor_observation_ref";
    let anchor = "event.ecspect.actor_observation";
    NativeAnchorReference::compile(&plan, binding, source, anchor)?;
    for (binding, source, anchor) in [
        ("", source, anchor),
        ("unknown", source, anchor),
        (binding, "ecspect.target.event.src_endpoint_ref", anchor),
        (binding, "unknown.path", anchor),
        (binding, source, "service.origin"),
        (
            "actor_application_ref",
            "event.ecspect.actor_observation.application_ref",
            "event.ecspect.application_observation",
        ),
    ] {
        assert!(NativeAnchorReference::compile(&plan, binding, source, anchor).is_err());
    }
    assert!(NativeAnchorReference::compile(&plan, binding, &"x".repeat(1025), anchor).is_err());
    Ok(())
}
