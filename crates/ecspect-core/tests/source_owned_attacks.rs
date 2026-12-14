#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};

fn activity(value: &mut Value, id: u64) {
    if let Some(name) = match id {
        1 => Some("send"),
        2 => Some("receive"),
        3 => Some("scan"),
        4 => Some("trace"),
        5 => Some("relay"),
        _ => None,
    } {
        value["ecspect"]["activity"] = json!(name);
    } else {
        if let Some(object) = value["ecspect"].as_object_mut() {
            object.remove("class");
            object.remove("activity");
        }
        value["ecspect"]["normalization"] = json!({"unmapped":[{
            "source_field":"activity_id", "reason":"unknown_value", "source_value":id.to_string()
        }]});
    }
}

#[test]
fn source_owned_attacks_use_full_conversion_admission_and_reports() -> Result<(), Error> {
    let root = &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ConversionPlan::load(&Catalogue::load(root)?, "ocsf.email_activity.attacks");
    assert!(
        plan.is_ok(),
        "source-owned group must be admitted: {:?}",
        plan.as_ref().err()
    );
    let plan = plan?;
    assert_eq!(plan.identity().id, "ocsf.email_activity.attacks");
    assert_eq!(plan.identity().source.class, "email_activity");
    assert_eq!(plan.identity().source.class_uid, 4009);
    assert!(
        plan.source_descriptions()
            .contains_key("attacks.tactic.uid")
    );
    let attacks: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/attack-export/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/attack-export/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/attack-export/expected.json"
    ))?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        let source = json!({"class_uid":4009,"activity_id":id,"metadata":{"version":"1.9.0"},"attacks":attacks});
        let raw = serde_json::to_vec(&source)?;
        let bytes = serde_json::to_vec(&ctx)?;
        let result = plan.project(&raw, &bytes)?;
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
        assert!(
            result.candidate.is_some(),
            "route {id}: {:?}",
            result.report.refusal
        );
        let output = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid("missing output".into()))?;
        assert_eq!(serde_json::from_str::<Value>(output)?, want);
        assert!(
            result
                .report
                .target_validation
                .as_ref()
                .is_some_and(|v| v.structure_valid())
        );
        assert!(!result.report.complete_source_conversion);
        assert!(
            !result
                .report
                .unconverted_source_attributes
                .iter()
                .any(|p| p == "attacks")
        );
        let report = serde_json::to_value(&result.report)?;
        let groups = report["source_owned_groups"]
            .as_array()
            .ok_or_else(|| Error::Invalid("missing report".into()))?;
        assert_eq!(groups.len(), 1);
        let pairs = groups[0]["fields"]
            .as_array()
            .ok_or_else(|| Error::Invalid("missing pairs".into()))?;
        assert_eq!(pairs.len(), 68);
        assert!(pairs.iter().all(|p| {
            p["source"]
                .as_str()
                .is_some_and(|s| s.starts_with("/attacks/"))
        }));
        let replay = plan.project(&raw, output.as_bytes())?;
        assert_eq!(replay.candidate.as_deref(), Some(output));
        let empty = serde_json::to_vec(&json!({"class_uid":4009,"activity_id":id}))?;
        let absent = plan.project(&empty, &bytes)?;
        assert_eq!(
            absent
                .candidate
                .as_deref()
                .map(serde_json::from_str::<Value>)
                .transpose()?,
            Some(ctx.clone())
        );
        for bad in [
            Value::Null,
            json!({}),
            json!([{"tactic":{"uid_numeric":1}}]),
        ] {
            let mut invalid = source.clone();
            invalid["attacks"] = bad;
            let raw = serde_json::to_vec(&invalid)?;
            let result = plan.project(&raw, &bytes)?;
            assert!(result.candidate.is_none());
            let report = serde_json::to_value(&result.report)?;
            assert_eq!(report["refused_source_owned_group"], "attacks");
        }
    }
    let bytes = serde_json::to_vec(&context)?;
    for source in [
        json!({"class_uid":4008,"activity_id":1,"attacks":attacks}),
        json!({"class_uid":4009,"activity_id":88,"attacks":attacks}),
        json!({"class_uid":4009,"activity_id":1,"metadata":{"version":"0"},"attacks":attacks}),
    ] {
        let raw = serde_json::to_vec(&source)?;
        let out = plan.project(&raw, &bytes)?;
        assert!(out.candidate.is_none());
        assert_eq!(
            serde_json::to_value(&out.report)?["refusal"],
            "source_header"
        );
    }
    Ok(())
}
