#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn pairs(source: &[u8], context: &[u8]) -> BTreeMap<String, AssociationDeclaration> {
    [
        ("finding_owners", vec![("/finding_info", "/entity")]),
        (
            "indicators_owners",
            vec![
                ("/osint/0", "/threat/indicator/1"),
                ("/osint/1", "/threat/indicator/0"),
            ],
        ),
        (
            "related_owners",
            vec![
                (
                    "/finding_info/related_events/0",
                    "/event/ecspect/related_event/1",
                ),
                (
                    "/finding_info/related_events/1",
                    "/event/ecspect/related_event/0",
                ),
            ],
        ),
    ]
    .into_iter()
    .map(|(id, values)| {
        (
            id.into(),
            AssociationDeclaration {
                source_sha256: hash(source),
                context_sha256: hash(context),
                pairs: values
                    .into_iter()
                    .map(|(s, t)| OccurrencePair {
                        source: s.into(),
                        target: t.into(),
                    })
                    .collect(),
            },
        )
    })
    .collect()
}
#[test]
fn registered_detection_finding_attacks_validate_original_owners_and_report_verified_provenance()
-> Result<(), Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.detection_finding.attacks")?;
    let source = include_bytes!("../../../fixtures/conversion/attack-partitions/source.json");
    let context = include_bytes!("../../../fixtures/conversion/attack-partitions/context.json");
    let result = plan.project_with_associations(source, context, &pairs(source, context))?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!(
            "registered conversion refused: {:?}",
            result.report.refusal
        ))
    })?;
    assert_eq!(
        serde_json::from_str::<Value>(candidate)?,
        serde_json::from_slice::<Value>(include_bytes!(
            "../../../fixtures/conversion/attack-partitions/expected.json"
        ))?
    );
    assert_eq!(result.report.source_owned_groups.len(), 1);
    let report = serde_json::to_value(&result.report.source_owned_groups[0])?;
    assert!(report.get("evaluated_source_reference_sha256").is_none());
    for owner in report["owners"]
        .as_array()
        .ok_or_else(|| Error::Invalid("owner report".into()))?
    {
        assert_eq!(
            owner["verification"]["source_vocabulary_sha256"],
            "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee"
        );
    }
    let replay = plan.project_with_associations(
        source,
        candidate.as_bytes(),
        &pairs(source, candidate.as_bytes()),
    )?;
    assert_eq!(replay.candidate.as_deref(), Some(candidate));
    let missing = plan.project(source, context)?;
    assert!(missing.candidate.is_none());
    assert!(matches!(missing.report.refusal, Some(Refusal::Association)));
    let mut changed: Value = serde_json::from_slice(source)?;
    changed["finding_info"]["uid"] = json!("foreign");
    let changed = serde_json::to_vec(&changed)?;
    let refused = plan.project_with_associations(&changed, context, &pairs(&changed, context))?;
    assert!(refused.candidate.is_none());
    assert!(refused.report.refusal.is_some());
    assert_eq!(refused.original, changed.as_slice());
    assert_eq!(refused.context, context);
    for path in [
        "attacks.tactic.uid",
        "finding_info.attacks.tactic.uid",
        "osint.attacks.tactic.uid",
        "finding_info.related_events.attacks.tactic.uid",
    ] {
        assert!(plan.source_descriptions().contains_key(path), "{path}");
    }
    assert!(
        result
            .report
            .unconverted_source_attributes
            .iter()
            .any(|v| v == "finding_info")
    );
    assert!(
        result
            .report
            .unconverted_source_attributes
            .iter()
            .any(|v| v == "osint")
    );
    assert!(
        !result
            .report
            .unconverted_source_attributes
            .iter()
            .any(|v| v == "attacks")
    );
    // Unknown activities preserve the supplied finding context and explicit action;
    // the converter must not invent an event classification for them.
    for (activity, native_activity) in [
        (2, Some("update")),
        (3, Some("close")),
        (0, None),
        (99, None),
    ] {
        let mut raw: Value = serde_json::from_slice(source)?;
        raw["activity_id"] = json!(activity);
        let raw = serde_json::to_vec(&raw)?;
        let mut base: Value = serde_json::from_slice(context)?;
        let mut expected: Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/conversion/attack-partitions/expected.json"
        ))?;
        for event in [&mut base, &mut expected] {
            if let Some(name) = native_activity {
                event["ecspect"]["activity"] = json!(name);
            } else {
                let classification = event["ecspect"]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("fixture classification".into()))?;
                classification.remove("class");
                classification.remove("activity");
                event["event"]["action"] = json!("vendor finding action");
            }
        }
        let base = serde_json::to_vec(&base)?;
        let projected = plan.project_with_associations(&raw, &base, &pairs(&raw, &base))?;
        let candidate = projected.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!(
                "activity {activity}: {:?}",
                projected.report.refusal
            ))
        })?;
        assert_eq!(
            serde_json::from_str::<Value>(candidate)?,
            expected,
            "activity {activity}"
        );
        if native_activity.is_none() {
            let mut foreign: Value = serde_json::from_slice(&base)?;
            foreign["entity"]["sub_type"] = json!("compliance_finding");
            let foreign = serde_json::to_vec(&foreign)?;
            let refused = plan.project_with_associations(&raw, &foreign, &pairs(&raw, &foreign))?;
            assert!(refused.candidate.is_none());
            assert!(matches!(
                refused.report.refusal,
                Some(Refusal::ContextRequirement)
            ));
        }
    }
    Ok(())
}
