use super::*;
use crate::{catalogue::Catalogue, conversion::hash, evaluate, validation::Selection};
use serde_json::json;
use std::{env, fs, path::PathBuf};

#[test]
fn complete_connection_is_atomic_exact_and_keeps_distinct_owners() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_CONNECTION_TEST_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let selection: Selection = serde_json::from_value(
        json!({"kind":"event","definition":"events/network/network","activity":"connection_open","profiles":[]}),
    )?;
    let native = ValidationPlan::compile(&catalogue, &selection)?;
    let reference = evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let declaration = evaluate(
        &root.join("fixtures/conversion/connection-info/declaration.ncl"),
        None,
    )?;
    let plan =
        ConnectionRecordPlan::compile(&declaration, &reference, "network_activity", &native)?;
    let fixture: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/connection-info/network-fixture.json"),
    )?)?;
    let source = serde_json::to_vec(&fixture["source"])?;
    let context = serde_json::to_vec(&fixture["context"])?;
    let preconditions = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&context),
    };
    let result = plan.project(&source, &context, &preconditions);
    assert!(
        result.is_ok(),
        "full connection constructor refused: {result:?}"
    );
    let result = result.map_err(|r| Error::Invalid(format!("{r:?}")))?;
    assert_eq!(
        serde_json::from_str::<Value>(&result.candidate)?,
        fixture["expected"]
    );
    assert_eq!(
        result.candidate,
        plan.project(&source, &context, &preconditions)
            .map_err(|r| Error::Invalid(format!("{r:?}")))?
            .candidate,
        "deterministic original-input retry"
    );
    let mut stale = preconditions.clone();
    stale.context_sha256 = String::new();
    assert!(plan.project(&source, &context, &stale).is_err());
    let mut conflict = fixture["context"].clone();
    conflict["network"]["transport"] = json!("udp");
    let conflict = serde_json::to_vec(&conflict)?;
    let before = conflict.clone();
    assert!(
        plan.project(
            &source,
            &conflict,
            &FreshRecordPreconditions {
                source_sha256: hash(&source),
                context_sha256: hash(&conflict)
            }
        )
        .is_err()
    );
    assert_eq!(conflict, before);
    let absent = br#"{"class_uid":4001,"activity_id":1}"#;
    let result = plan
        .project(
            absent,
            &context,
            &FreshRecordPreconditions {
                source_sha256: hash(absent),
                context_sha256: hash(&context),
            },
        )
        .map_err(|r| Error::Invalid(format!("absent: {r:?}")))?;
    assert_eq!(result.candidate.as_bytes(), context.as_slice());
    for (field, value) in [
        ("protocol_num_ref", "finding_connection_protocol_name"),
        ("session.uid_alt_ref", "finding_connection_session_uid_ref"),
    ] {
        let mut changed = declaration.clone();
        changed["bindings"][field] = json!(value);
        assert!(
            ConnectionRecordPlan::compile(&changed, &reference, "network_activity", &native)
                .is_err(),
            "wrong binding admitted {field}"
        );
    }
    super::cases::check_branches(&plan, &fixture, &reference)?;
    super::boundary_cases::check_boundaries(&plan, &fixture)?;
    println!(
        "complete fixture equals independent expected output; retry, absence, conflict and stale preconditions checked"
    );
    Ok(())
}
