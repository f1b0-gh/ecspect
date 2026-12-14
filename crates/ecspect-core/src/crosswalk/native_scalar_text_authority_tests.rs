//! To register beside native_text_authority_tests before the CSV authority fix.
use super::*;
use crate::{ecs::EcsReference, snapshot::Snapshot};
use std::collections::BTreeMap;

fn scalar_rule(target: &str) -> Result<Rule, Error> {
    Ok(serde_json::from_value(
        json!({"operation":"identity_string",
        "source_field":"src_url","target_path":target,
        "meaning":"Preserve the incident investigation URL as exact text."}),
    )?)
}

fn inputs() -> Snapshot {
    Snapshot {
        sha256: "a".repeat(64),
        bytes: 0,
        files: BTreeMap::from([("reference/ecs/9.5.0.ncl".into(), "b".repeat(64))]),
    }
}

#[test]
fn scalar_text_exports_direct_ecs_authority_without_a_native_owner() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let authority = field_authority(&scalar_rule("event.url")?, "event.url", &ecs, &inputs())?
        .ok_or_else(|| invalid("missing scalar text ECS authority"))?;
    assert_eq!(authority["reference"], "reference/ecs/9.5.0.ncl");
    assert_eq!(authority["reference_sha256"], "b".repeat(64));
    assert_eq!(authority["source_sha256"], ecs.source_sha256);
    assert_eq!(authority["field"], "event.url");
    assert_eq!(authority["type"], "keyword");
    assert_eq!(authority["many"], false);
    assert_eq!(authority["allowed_values"], json!([]));
    Ok(())
}

#[test]
fn scalar_text_ecs_authority_requires_a_snapshot_reference_pin() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let mut snapshot = inputs();
    snapshot.files.clear();
    assert!(field_authority(&scalar_rule("event.url")?, "event.url", &ecs, &snapshot).is_err());
    Ok(())
}

#[test]
fn scalar_custom_text_does_not_claim_ecs_authority() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let target = "event.ecspect.incident_reference";
    assert!(field_authority(&scalar_rule(target)?, target, &ecs, &inputs())?.is_none());
    Ok(())
}
