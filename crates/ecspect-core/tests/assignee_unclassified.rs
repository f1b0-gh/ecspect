//! Unknown activities retain an explicit assignment without inventing event classification.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{FreshLinkedRecordPlan, FreshRecordPreconditions},
    evaluate,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
#[test]
fn unclassified_assignee_reuses_native_reference_and_rejects_invalid_targets() -> Result<(), Error>
{
    let root = std::env::var_os("ECSPECT_ASSIGNEE_TEST_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let fixture: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/assignee-group/unclassified.json"),
    )?)?;
    let selection: Selection = serde_json::from_value(fixture["selection"].clone())?;
    let native = ValidationPlan::compile(&Catalogue::load(&root)?, &selection)?;
    let reference = evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let cases = fixture["cases"]
        .as_array()
        .ok_or_else(|| Error::Invalid("The assignee fixture must declare a case array".into()))?;
    for case in cases {
        let source = serde_json::to_vec(&case["source"])?;
        let context = serde_json::to_vec(&case["context"])?;
        assert!(native.validate_raw(&context)?.structure_valid());
        let plan = FreshLinkedRecordPlan::compile(
            &fixture["declaration"],
            &reference,
            "detection_finding",
            &native,
        )?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        let result = plan
            .project(&source, &context, &proof)
            .map_err(|e| Error::Invalid(format!("unclassified assignment refused: {e:?}")))?;
        let candidate: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(candidate, case["expected"]);
        assert!(candidate["ecspect"].get("class").is_none());
        assert!(candidate["ecspect"].get("activity").is_none());
        for (path, value) in [
            (
                "/event/ecspect/finding_context/assignee_group_ref",
                json!("/group/0"),
            ),
            (
                "/event/ecspect/finding_context/assignee_group_ref",
                json!("/group/99"),
            ),
            (
                "/event/ecspect/finding_context/assignee_group_ref",
                json!(["/group/1"]),
            ),
            (
                "/group/1/ecspect/context/role",
                json!("classification_policy_group"),
            ),
        ] {
            let mut bad = candidate.clone();
            *bad.pointer_mut(path).ok_or_else(|| {
                Error::Invalid(format!("Missing assignee fixture member {path}"))
            })? = value;
            assert!(
                !native
                    .validate_raw(&serde_json::to_vec(&bad)?)?
                    .structure_valid(),
                "accepted {path}: {bad}"
            );
        }
    }
    Ok(())
}
