#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

fn proof(source: &[u8], context: &[u8]) -> FreshRecordPreconditions {
    let digest = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    FreshRecordPreconditions {
        source_sha256: digest(source),
        context_sha256: digest(context),
    }
}

#[test]
fn inventory_cloud_appends_a_distinct_resource_owner() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(
        &catalogue,
        "ocsf.cloud_resources_inventory_info.cloud_context",
    )?;
    let declared = std::fs::read_to_string(
        root.join("correspondences/native/cloud_resources_inventory_info_cloud_context.ncl"),
    )?;
    let guarded = r#""untagged_selectors"=["ecspect.project_account.identity_layout","ecspect.project_account.id_layout"]"#;
    assert_eq!(declared.matches(guarded).count(), 1);
    let conflicting = declared.replace(guarded, r#""untagged_selectors"=["project"]"#);
    let error = ConversionPlan::compile(&catalogue, conflicting.as_bytes())
        .err()
        .ok_or_else(|| {
            Error::Invalid("A fresh writer accepted a selector that overlaps project.id".into())
        })?;
    assert!(
        error
            .to_string()
            .contains("untagged fresh selectors must be bounded distinct unwritten paths")
    );

    let unknown = declared.replace(guarded, r#""untagged_selectors"=["ecspect.project_account.identity_layout","ecspect.project_account.id_layout","bogus.kind"]"#);
    let rejected = ConversionPlan::compile(&catalogue, unknown.as_bytes())
        .err()
        .ok_or_else(|| Error::Invalid("Accepted an undeclared native selector".into()))?;
    assert!(rejected.to_string().contains("native optional selector"));

    for activity in [0, 1, 2, 99] {
        let mut context = json!({
            "@timestamp":"2026-11-20T12:00:00Z",
            "cloud":{"provider":"collector-origin","account":{"id":"observed-account"},
                "target":[{"provider":"prior-resource"}]},
            "event":{"dataset":"qualification.cloud","kind":"asset"},
        });
        match activity {
            1 | 2 => {
                context["event"]["action"] = json!(if activity == 1 { "log" } else { "collect" })
            }
            _ => {
                context["event"]["kind"] = json!("event");
                context["ecspect"]["normalization"]["unmapped"] = json!([{
                    "reason": if activity == 0 { "unknown_value" } else { "unsupported" },
                    "source_field":"activity_id"
                }]);
            }
        }
        let source = json!({
            "class_uid":5023,"activity_id":activity,
            "cloud":{"provider":"inventoried-platform","region":"source-region",
                     "zone":"source-zone","project_uid":"source-project",
                     "org":{"uid":"governing-org-id"}}
        });
        let raw = serde_json::to_vec(&source)?;
        let base = serde_json::to_vec(&context)?;
        let identity = proof(&raw, &base);
        let no_links = BTreeMap::new();
        let missing = plan.project(&raw, &base)?;
        assert!(matches!(missing.report.refusal, Some(Refusal::Association)));
        let out = plan.project_with_evidence(&raw, &base, &no_links, Some(&identity))?;
        let candidate = out.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!(
                "Inventory cloud route {activity} refused: {:?}",
                out.report
            ))
        })?;
        let projected: Value = serde_json::from_str(candidate)?;
        assert_eq!(projected["cloud"]["provider"], context["cloud"]["provider"]);
        assert_eq!(projected["cloud"]["account"], context["cloud"]["account"]);
        assert_eq!(
            projected["cloud"]["target"],
            json!([
                {"provider":"prior-resource"},
                {"provider":"inventoried-platform","region":"source-region",
                 "availability_zone":"source-zone","project":{"id":"source-project"}}
            ])
        );
        let fresh = out
            .report
            .fresh_records
            .ok_or_else(|| Error::Invalid("Missing resource report".into()))?;
        assert_eq!(fresh.roots.len(), 1);
        assert!(
            fresh
                .unconverted_source_paths
                .iter()
                .any(|p| p == "/cloud/org")
        );
        let replay = plan.project_with_evidence(&raw, &base, &no_links, Some(&identity))?;
        assert_eq!(replay.candidate.as_deref(), Some(candidate));
        let stale =
            plan.project_with_evidence(&raw, candidate.as_bytes(), &no_links, Some(&identity))?;
        assert!(matches!(stale.report.refusal, Some(Refusal::Association)));
        assert!(stale.candidate.is_none());

        let invalid = serde_json::to_vec(&json!({
            "class_uid":5023,"activity_id":activity,"cloud":{"region":"unknown-provider"}
        }))?;
        let refused =
            plan.project_with_evidence(&invalid, &base, &no_links, Some(&proof(&invalid, &base)))?;
        assert!(matches!(refused.report.refusal, Some(Refusal::SourceValue)));
        assert!(refused.candidate.is_none());
    }
    Ok(())
}
