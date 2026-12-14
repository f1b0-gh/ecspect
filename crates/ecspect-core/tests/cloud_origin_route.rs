#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::path::PathBuf;

#[test]
fn origin_cloud_is_scoped_to_its_event_and_has_explicit_presence() -> Result<(), Error> {
    let catalogue = Catalogue::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let conversion = ConversionPlan::load(&catalogue, "ocsf.account_change.cloud_context")?;
    let context = json!({
        "@timestamp":"2026-11-20T12:00:00Z",
        "ecspect":{"activity":"create","class":"account_change"},
        "event":{"category":["iam"],"dataset":"qualification.cloud","kind":"event"},
        "user":{"target":{"name":"independently-qualified-subject"}}
    });
    let base = serde_json::to_vec(&context)?;
    let source = json!({
        "class_uid":3001, "activity_id":1, "metadata":{"profiles":["cloud"]},
        "cloud":{"provider":"AWS","region":"eu-west-1","zone":"eu-west-1a","project_uid":"project-1"}
    });
    let raw = serde_json::to_vec(&source)?;
    let projected = conversion.project(&raw, &base)?;
    let candidate = projected.candidate.ok_or_else(|| {
        Error::Invalid(format!("Cloud projection refused: {:?}", projected.report))
    })?;
    let value: Value = serde_json::from_str(&candidate)?;
    assert_eq!(
        value["cloud"],
        json!({"provider":"AWS","region":"eu-west-1","availability_zone":"eu-west-1a",
               "project":{"id":"project-1"}})
    );
    assert_eq!(value["user"], context["user"]);
    assert_eq!(projected.original, raw);
    let replay = conversion.project(&raw, candidate.as_bytes())?;
    assert_eq!(replay.candidate.as_deref(), Some(candidate.as_str()));

    let mut conflicting = value;
    conflicting["cloud"]["provider"] = json!("IndependentProvider");
    let conflicting_bytes = serde_json::to_vec(&conflicting)?;
    let denied = conversion.project(&raw, &conflicting_bytes)?;
    assert!(denied.report.refusal.is_some() && denied.candidate.is_none());

    let invalid_sources = [
        json!({"class_uid":3001,"activity_id":1,"metadata":{"profiles":["cloud"]}}),
        json!({"class_uid":3001,"activity_id":1,"cloud":{"region":"eu-west-1"}}),
        json!({"class_uid":3001,"activity_id":1,"cloud":[{"provider":"AWS"}]}),
    ];
    for invalid in invalid_sources {
        let invalid_bytes = serde_json::to_vec(&invalid)?;
        let denied = conversion.project(&invalid_bytes, &base)?;
        assert!(denied.report.refusal.is_some() && denied.candidate.is_none());
    }

    let without_profile = br#"{"class_uid":3001,"activity_id":1}"#;
    let pass = conversion.project(without_profile, &base)?;
    let pass = pass
        .candidate
        .ok_or_else(|| Error::Invalid(format!("Base event refused: {:?}", pass.report)))?;
    let unchanged: Value = serde_json::from_str(&pass)?;
    assert_eq!(unchanged, context);

    let mut invalid_context = context;
    invalid_context["user"]["target"]["name"] = json!(true);
    let invalid_context = serde_json::to_vec(&invalid_context)?;
    let minimal_cloud = serde_json::to_vec(&json!({
        "class_uid":3001,"activity_id":1,
        "metadata":{"profiles":["cloud"]},"cloud":{"provider":"source-provider"}
    }))?;
    let refused = conversion.project(&minimal_cloud, &invalid_context)?;
    assert!(matches!(
        refused.report.refusal,
        Some(ecspect_core::conversion::Refusal::TargetInvalid)
    ));
    assert!(refused.candidate.is_none());
    assert!(refused.report.cloud_origin.is_none());
    assert!(
        refused
            .report
            .unconverted_source_attributes
            .iter()
            .any(|field| field == "cloud")
    );
    assert_eq!(refused.original, minimal_cloud);
    assert_eq!(refused.context, invalid_context);
    Ok(())
}
