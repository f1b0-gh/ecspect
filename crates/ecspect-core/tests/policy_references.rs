//! Preserve indexed rule owners and refuse implicit rewrites of scalar references.
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
#[test]
fn fresh_policy_preserves_indexed_references_and_refuses_scalar_reference_rewrites() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/policy/fixture.json"),
    )?)?;
    let plan = ConversionPlan::compile(
        &Catalogue::load(&root)?,
        &fs::read(root.join("fixtures/conversion/policy/declaration.ncl"))?,
    )?;
    let source = serde_json::to_vec(&fixture["source"])?;
    let mut context = fixture["context"].clone();
    context["rule"]["ecspect"] = json!({"analytic":{"context":"generating_rule"}});
    context["event"]["ecspect"] = json!({"security_control":{"firewall_rule_ref":"/rule"}});
    // Prove the original scalar/reference context is valid without extending its pool.
    let scalar = serde_json::to_vec(&context)?;
    let mut absent = fixture["source"].clone();
    absent
        .as_object_mut()
        .ok_or("source object")?
        .remove("policy");
    let absent = serde_json::to_vec(&absent)?;
    let evidence = FreshRecordPreconditions {
        source_sha256: hash(&absent),
        context_sha256: hash(&scalar),
    };
    let unchanged =
        plan.project_with_evidence(&absent, &scalar, &BTreeMap::new(), Some(&evidence))?;
    assert_eq!(unchanged.original, absent);
    assert_eq!(unchanged.context, scalar);
    assert_eq!(
        serde_json::from_str::<Value>(
            unchanged
                .candidate
                .as_deref()
                .ok_or("invalid original scalar context")?
        )?,
        context
    );
    assert!(
        unchanged
            .report
            .target_validation
            .as_ref()
            .is_some_and(|v| v.structure_valid())
    );
    // The shared constructor documents no reference rewrites: refuse atomically.
    let evidence = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&scalar),
    };
    let refused =
        plan.project_with_evidence(&source, &scalar, &BTreeMap::new(), Some(&evidence))?;
    assert_eq!(refused.original, source);
    assert_eq!(refused.context, scalar);
    assert!(refused.candidate.is_none());
    assert!(matches!(
        refused.report.refusal,
        Some(Refusal::TargetInvalid)
    ));
    // An already-indexed owner keeps the same pointer and receives a distinct new policy.
    let original_rule = context["rule"].clone();
    context["rule"] = json!([original_rule]);
    context["event"]["ecspect"]["security_control"]["firewall_rule_ref"] = json!("/rule/0");
    let mut expected = fixture["expected"].clone();
    expected["rule"][0] = original_rule;
    expected["event"]["ecspect"]["security_control"]["firewall_rule_ref"] = json!("/rule/0");
    let encoded = serde_json::to_vec(&context)?;
    let evidence = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&encoded),
    };
    let actual =
        plan.project_with_evidence(&source, &encoded, &BTreeMap::new(), Some(&evidence))?;
    assert_eq!(actual.original, source);
    assert_eq!(actual.context, encoded);
    let candidate: Value =
        serde_json::from_str(actual.candidate.as_deref().ok_or("no indexed candidate")?)?;
    assert_eq!(candidate, expected);
    assert!(
        actual
            .report
            .target_validation
            .as_ref()
            .is_some_and(|v| v.structure_valid())
    );
    let replay =
        plan.project_with_evidence(&source, &encoded, &BTreeMap::new(), Some(&evidence))?;
    assert_eq!(replay.candidate, actual.candidate);
    assert_eq!(
        serde_json::to_value(replay.report)?,
        serde_json::to_value(actual.report)?
    );
    // An already-invalid owner reference must not be repaired or captured by the new policy.
    context["event"]["ecspect"]["security_control"]["firewall_rule_ref"] = json!("/rule/2");
    let invalid = serde_json::to_vec(&context)?;
    let evidence = FreshRecordPreconditions {
        source_sha256: hash(&source),
        context_sha256: hash(&invalid),
    };
    let refused =
        plan.project_with_evidence(&source, &invalid, &BTreeMap::new(), Some(&evidence))?;
    assert!(refused.candidate.is_none());
    assert!(matches!(
        refused.report.refusal,
        Some(Refusal::ContextShape)
    ));
    assert_eq!(refused.original, source);
    assert_eq!(refused.context, invalid);
    Ok(())
}
