//! The CSV must distinguish ECS authority from additive native definitions.
use super::*;
use crate::{ecs::EcsReference, snapshot::Snapshot};
use std::collections::BTreeMap;

fn rule(target: &str) -> Result<Rule, Error> {
    Ok(serde_json::from_value(json!({
        "operation":"guarded_signed_integer", "source_field":"exit_code",
        "source_activities":[2], "source_owner":["process"], "source_object":"process",
        "source_identity":"uid", "target_identity":"process.entity_id",
        "target_path":target, "target_object":"objects/native/process",
        "meaning":"Exit code of the independently identified terminating process."
    }))?)
}

fn inputs() -> Snapshot {
    Snapshot {
        sha256: "a".repeat(64),
        bytes: 0,
        files: BTreeMap::from([("reference/ecs/9.5.0.ncl".into(), "b".repeat(64))]),
    }
}

#[test]
fn guarded_integer_csv_retains_ecs_type_and_reference_provenance() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let target = "process.exit_code";
    let authority = field_authority(&rule(target)?, target, &ecs, &inputs())?
        .ok_or_else(|| invalid("missing exit-code ECS authority"))?;
    assert_eq!(authority["field"], target);
    assert_eq!(authority["type"], "long");
    assert_eq!(authority["many"], false);
    assert_eq!(authority["allowed_values"], json!([]));
    assert_eq!(authority["reference"], "reference/ecs/9.5.0.ncl");
    assert_eq!(authority["reference_sha256"], "b".repeat(64));
    assert_eq!(authority["source_sha256"], ecs.source_sha256);
    assert_eq!(authority["version"], "9.5.0");
    Ok(())
}

#[test]
fn guarded_integer_csv_refuses_missing_ecs_reference_pin() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let mut snapshot = inputs();
    snapshot.files.clear();
    assert!(
        field_authority(
            &rule("process.exit_code")?,
            "process.exit_code",
            &ecs,
            &snapshot
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn guarded_custom_integer_does_not_claim_ecs_authority() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let target = "process.ecspect.custom_code";
    assert!(field_authority(&rule(target)?, target, &ecs, &inputs())?.is_none());
    Ok(())
}
