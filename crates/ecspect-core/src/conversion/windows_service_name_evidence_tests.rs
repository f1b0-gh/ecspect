//! Preserve service observation identity and intended-state semantics.
use super::select;
use crate::{Error, conversion::Refusal, raw_document::RawDocument};
use serde_json::{Value, json};

fn native() -> Value {
    json!({
        "event":{"ecspect":{"windows_service":{
            "current_ref":"/ecspect/target/service_observation/0",
            "previous_ref":"/ecspect/target/service_observation/1",
        }},"outcome":"failure"},
        "ecspect":{"target":{"service_observation":[
            {"native_scope":"primary","native_ref":"/service","name_ref":"/service/name","command_line":"current"},
            {"native_scope":"primary","native_ref":"/service","name_ref":"/service/name","command_line":"previous"},
        ]}},
        "service":{"name":"svc"},
    })
}

fn source() -> Value {
    json!({
        "activity_id":2,"status_id":2,"win_service":{"name":"svc"},"prev_win_service":{"name":"svc"},
    })
}

fn parse(value: &Value) -> Result<Vec<u8>, Error> {
    Ok(serde_json::to_vec(value)?)
}

#[test]
fn current_and_previous_keep_distinct_observations_with_the_same_name() -> Result<(), Error> {
    let raw = parse(&source())?;
    let event = parse(&native())?;
    let raw = RawDocument::parse(&raw)?;
    let event = RawDocument::parse(&event)?;
    let facts = select(raw.root(), event.root(), event.root())
        .map_err(|error| Error::Invalid(format!("{error:?}")))?;
    assert_eq!(facts.len(), 2);
    assert_eq!(facts[0].target_name, "/service/name");
    assert_eq!(facts[1].target_name, "/service/name");
    assert_ne!(facts[0].observation, facts[1].observation);
    Ok(())
}

#[test]
fn intended_role_requires_explicit_reference_and_matching_outcome() -> Result<(), Error> {
    let mut event = native();
    event["event"]["ecspect"]["windows_service"] = json!({
        "intended_ref":"/ecspect/target/service_observation/0",
        "previous_ref":"/ecspect/target/service_observation/1",
    });
    event["ecspect"]["target"]["service_observation"][0] = json!({
        "native_scope":"primary_intended","native_ref":"/service",
        "event_ref":"/event/ecspect/windows_service","state_mode":"intended_update","desired_name":"desired",
    });
    let mut raw = source();
    raw["win_service"]["name"] = json!("desired");
    for (status, accepted) in [(0, false), (1, false), (2, true), (99, false)] {
        raw["status_id"] = json!(status);
        let input = parse(&raw)?;
        let before = parse(&event)?;
        let input = RawDocument::parse(&input)?;
        let before = RawDocument::parse(&before)?;
        let result = select(input.root(), before.root(), before.root());
        if accepted {
            let facts = result.map_err(|error| Error::Invalid(format!("{error:?}")))?;
            assert_eq!(
                facts[0].target_name,
                "/ecspect/target/service_observation/0/desired_name"
            );
        } else {
            assert!(matches!(result, Err(Refusal::SourceContextIdentity)));
        }
    }
    Ok(())
}

#[test]
fn rejects_aliasing_and_staged_owner_replacement() -> Result<(), Error> {
    let raw = parse(&source())?;
    let raw = RawDocument::parse(&raw)?;
    let mut changed = native();
    changed["event"]["ecspect"]["windows_service"]["previous_ref"] =
        json!("/ecspect/target/service_observation/0");
    let alias = parse(&changed)?;
    let alias = RawDocument::parse(&alias)?;
    assert!(matches!(
        select(raw.root(), alias.root(), alias.root()),
        Err(Refusal::Association)
    ));
    let before = parse(&native())?;
    let before = RawDocument::parse(&before)?;
    assert!(matches!(
        select(raw.root(), before.root(), alias.root()),
        Err(Refusal::TargetConflict)
    ));
    Ok(())
}
