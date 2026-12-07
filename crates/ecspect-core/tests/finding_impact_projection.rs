//! Independently specified magnitude-of-harm mappings, never urgency or outcome.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::PathBuf};
#[path = "support/finding_context.rs"]
mod fixture;
use fixture::context;

fn root() -> PathBuf {
    std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn check(class: &str, uid: u64) -> Result<(), Error> {
    let id = format!("ocsf.{class}.impact");
    let plan = ConversionPlan::load(&Catalogue::load(&root())?, &id)?;
    assert_eq!(plan.identity().source.class_uid, uid);
    let activities: &[u64] = if class == "data_security_finding" {
        &[0, 1, 2, 3, 4, 99]
    } else {
        &[0, 1, 2, 3, 99]
    };
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<BTreeSet<_>>(),
        activities.iter().copied().collect::<BTreeSet<_>>()
    );
    for &activity in activities {
        let ctx = context(class, activity);
        let bytes = serde_json::to_vec(&ctx)?;
        for (code, caption, level, unmapped) in [
            (None, None, None, None),
            (None, Some("Provider description"), None, None),
            (Some(0), None, None, Some(0)),
            (Some(0), Some("Unknown"), None, Some(0)),
            (Some(1), None, Some("low"), None),
            (Some(1), Some("Low"), Some("low"), None),
            (Some(2), Some("Medium"), Some("medium"), None),
            (Some(3), Some("High"), Some("high"), None),
            (Some(4), Some("Critical"), Some("critical"), None),
            (Some(99), Some("Provider impact"), None, Some(99)),
        ] {
            let mut raw = json!({"class_uid":uid,"activity_id":activity});
            let mut expected = ctx.clone();
            if let Some(code) = code {
                raw["impact_id"] = json!(code);
            }
            if let Some(label) = caption {
                raw["impact"] = json!(label);
                expected["event"]["ecspect"]["finding_context"]["impact_label"] = json!(label);
            }
            if let Some(level) = level {
                expected["event"]["ecspect"]["finding_context"]["impact_level"] = json!(level);
            }
            if let Some(code) = unmapped {
                expected["event"]["ecspect"]["finding_context"]["unmapped_impact_code"] =
                    json!(code);
            }
            let source = serde_json::to_vec(&raw)?;
            let result = plan.project(&source, &bytes)?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!(
                    "{id}/{activity}: valid impact refused: {:?}",
                    result.report
                ))
            })?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, source);
            assert_eq!(result.context, bytes);
            assert!(!result.report.complete_source_conversion);
            assert_eq!(
                plan.project(&source, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
        }
        for fragment in [
            r#""impact_id":null"#,
            r#""impact_id":true"#,
            r#""impact_id":"1""#,
            r#""impact_id":5"#,
            r#""impact_id":-1"#,
            r#""impact_id":1.5"#,
            r#""impact_id":1.00000000000000001"#,
            r#""impact_id":99"#,
            r#""impact_id":99,"impact":" ""#,
            r#""impact":null"#,
            r#""impact_id":1,"impact":"High""#,
            r#""impact":[]"#,
        ] {
            let raw = format!("{{\"class_uid\":{uid},\"activity_id\":{activity},{fragment}}}");
            let result = plan.project(raw.as_bytes(), &bytes)?;
            assert!(result.candidate.is_none(), "invalid impact accepted: {raw}");
            assert_eq!(result.original, raw.as_bytes());
            assert_eq!(result.context, bytes);
        }
        let raw =
            serde_json::to_vec(&json!({"class_uid":uid,"activity_id":activity,"impact_id":1}))?;
        let mut conflict = ctx.clone();
        conflict["event"]["ecspect"]["finding_context"]["impact_level"] = json!("critical");
        assert!(
            plan.project(&raw, &serde_json::to_vec(&conflict)?)?
                .candidate
                .is_none()
        );
        let mut mixed = ctx.clone();
        mixed["event"]["ecspect"]["finding_context"]["unmapped_impact_code"] = json!(0);
        assert!(
            plan.project(&raw, &serde_json::to_vec(&mixed)?)?
                .candidate
                .is_none(),
            "known and unknown branches cannot coexist"
        );
        if (1..=4).contains(&activity) {
            let mut foreign = ctx.clone();
            foreign["entity"]["sub_type"] = json!("foreign_finding");
            assert!(
                plan.project(&raw, &serde_json::to_vec(&foreign)?)?
                    .candidate
                    .is_none()
            );
        }
    }
    Ok(())
}

macro_rules! cases {
    ($($class:ident => $uid:literal),+ $(,)?) => {$(
        #[test]
        fn $class() -> Result<(), Error> {check(stringify!($class), $uid)}
    )+};
}

cases! {
    security_finding => 2001,
    vulnerability_finding => 2002,
    compliance_finding => 2003,
    detection_finding => 2004,
    incident_finding => 2005,
    data_security_finding => 2006,
    application_security_posture_finding => 2007,
    iam_analysis_finding => 2008,
}
