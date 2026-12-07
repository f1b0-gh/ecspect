//! Independent process-termination correspondence witnesses, with explicit fixtures.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

fn catalogue_root() -> Result<PathBuf, Error> {
    env::var_os("ECSPECT_PROCESS_EXIT_ROOT")
        .map(PathBuf::from)
        .or_else(|| option_env!("CARGO_MANIFEST_DIR").map(|p| PathBuf::from(p).join("../..")))
        .ok_or_else(|| Error::Invalid("catalogue root required".into()))
}
fn fixture(name: &str) -> Result<Value, Error> {
    let root = match env::var_os("ECSPECT_PROCESS_EXIT_FIXTURES") {
        Some(path) => PathBuf::from(path),
        None => catalogue_root()?.join("fixtures/process-exit"),
    };
    Ok(serde_json::from_slice(&fs::read(
        root.join(format!("{name}.json")),
    )?)?)
}
fn plan() -> Result<ConversionPlan, Error> {
    ConversionPlan::load(
        &Catalogue::load(&catalogue_root()?)?,
        "ocsf.process_activity.exit_code",
    )
}

#[test]
fn termination_exit_code_preserves_the_independently_expected_process() -> Result<(), Error> {
    let plan = plan()?;
    let source = serde_json::to_vec(&fixture("raw")?)?;
    let context = serde_json::to_vec(&fixture("context")?)?;
    let result = plan.project(&source, &context)?;
    assert!(
        result.report.refusal.is_none(),
        "{:?}",
        result.report.refusal
    );
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid("expected complete candidate".into()))?;
    assert_eq!(
        serde_json::from_str::<Value>(candidate)?,
        fixture("expected")?
    );
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    Ok(())
}

#[test]
fn exit_code_refuses_another_process_even_with_the_same_pid() -> Result<(), Error> {
    let plan = plan()?;
    let source = serde_json::to_vec(&fixture("raw")?)?;
    for identity in [
        Some(json!("another-process")),
        Some(json!(["process-7"])),
        Some(json!(42)),
        Some(json!("  ")),
        Some(json!("")),
        Some(json!(null)),
        None,
    ] {
        let mut context = fixture("context")?;
        if let Some(value) = identity {
            context["process"]["entity_id"] = value;
        } else {
            context["process"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("fixture process object missing".into()))?
                .remove("entity_id");
        }
        let bytes = serde_json::to_vec(&context)?;
        let result = plan.project(&source, &bytes)?;
        assert!(result.candidate.is_none());
        assert!(result.report.refusal.is_some());
        assert_eq!(result.context, bytes);
        assert_eq!(result.original, source);
    }
    Ok(())
}

#[test]
fn exit_code_refuses_nontermination_and_disagreed_context_activity() -> Result<(), Error> {
    let plan = plan()?;
    for (activity, action) in [
        (1, "create"),
        (3, "handle_open"),
        (4, "inject"),
        (5, "user_id_change"),
        (2, "create"),
    ] {
        let mut source = fixture("raw")?;
        source["activity_id"] = json!(activity);
        source["type_uid"] = json!(100700 + activity);
        let mut context = fixture("context")?;
        context["ecspect"]["activity"] = json!(action);
        let source = serde_json::to_vec(&source)?;
        let context = serde_json::to_vec(&context)?;
        let result = plan.project(&source, &context)?;
        assert!(
            result.candidate.is_none(),
            "activity {activity}, action {action}"
        );
        assert!(result.report.refusal.is_some());
        assert_eq!(result.original, source);
        assert_eq!(result.context, context);
    }
    Ok(())
}

#[test]
fn exit_code_is_signed_exact_and_never_synthesizes_zero() -> Result<(), Error> {
    let plan = plan()?;
    let context = serde_json::to_vec(&fixture("context")?)?;
    for value in [
        None,
        Some(json!(0)),
        Some(json!(-1)),
        Some(json!(137)),
        Some(json!(i64::MIN)),
        Some(json!(i64::MAX)),
    ] {
        let mut source = fixture("raw")?;
        let mut expected = fixture("context")?;
        if let Some(value) = value {
            source["exit_code"] = value.clone();
            expected["process"]["exit_code"] = value;
        } else {
            source
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("fixture source object missing".into()))?
                .remove("exit_code");
        }
        let source = serde_json::to_vec(&source)?;
        let result = plan.project(&source, &context)?;
        assert!(
            result.report.refusal.is_none(),
            "{:?}",
            result.report.refusal
        );
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid("expected exact signed candidate".into()))?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
    }
    // Absence requires no owner witness: valid partial normalization must survive.
    let mut absent = fixture("raw")?;
    absent
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture root".into()))?
        .remove("exit_code");
    absent["process"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture process".into()))?
        .remove("uid");
    let mut independent = fixture("context")?;
    independent["process"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture process".into()))?
        .remove("entity_id");
    let absent = serde_json::to_vec(&absent)?;
    let independent = serde_json::to_vec(&independent)?;
    let result = plan.project(&absent, &independent)?;
    assert_eq!(
        result.candidate.as_deref(),
        Some(std::str::from_utf8(&independent).map_err(|_| Error::Invalid("fixture utf8".into()))?)
    );
    for value in [
        json!(9223372036854775808_u64),
        json!(1.5),
        json!("137"),
        json!(null),
        json!(true),
        json!([]),
    ] {
        let mut source = fixture("raw")?;
        source["exit_code"] = value;
        let bytes = serde_json::to_vec(&source)?;
        let result = plan.project(&bytes, &context)?;
        assert!(result.candidate.is_none());
        assert!(result.report.refusal.is_some());
        assert_eq!(result.original, bytes);
    }
    Ok(())
}

#[test]
fn source_identity_must_be_present_text_and_agree_with_the_target() -> Result<(), Error> {
    let plan = plan()?;
    let context = serde_json::to_vec(&fixture("context")?)?;
    for identity in [
        None,
        Some(json!("")),
        Some(json!("  ")),
        Some(json!(null)),
        Some(json!(42)),
        Some(json!(["process-7"])),
        Some(json!("other-process")),
    ] {
        let mut source = fixture("raw")?;
        if let Some(value) = identity {
            source["process"]["uid"] = value;
        } else {
            source["process"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("fixture owner".into()))?
                .remove("uid");
        }
        let bytes = serde_json::to_vec(&source)?;
        let result = plan.project(&bytes, &context)?;
        assert!(result.candidate.is_none());
        assert!(result.report.refusal.is_some());
        assert_eq!(result.original, bytes);
    }
    for value in [json!(null), json!([]), json!("process-7")] {
        let mut source = fixture("raw")?;
        source["process"] = value;
        assert!(
            plan.project(&serde_json::to_vec(&source)?, &context)?
                .candidate
                .is_none()
        );
    }
    Ok(())
}

#[test]
fn exact_number_tokens_survive_copy_and_replay_without_float_rounding() -> Result<(), Error> {
    let plan = plan()?;
    let context = serde_json::to_vec(&fixture("context")?)?;
    let source = serde_json::to_string(&fixture("raw")?)?;
    for token in [
        "-0",
        "1.37e2",
        "9007199254740993",
        "9223372036854775807",
        "-9223372036854775808",
    ] {
        let source = source.replace("\"exit_code\":137", &format!("\"exit_code\":{token}"));
        let first = plan.project(source.as_bytes(), &context)?;
        let candidate = first.candidate.ok_or_else(|| {
            Error::Invalid(format!(
                "missing exact candidate: {:?}",
                first.report.refusal
            ))
        })?;
        assert!(
            candidate.contains(&format!("\"exit_code\":{token}")),
            "{candidate}"
        );
        let replay = plan.project(source.as_bytes(), candidate.as_bytes())?;
        assert_eq!(replay.candidate.as_deref(), Some(candidate.as_str()));
        assert_eq!(replay.original, source.as_bytes());
    }
    Ok(())
}

#[test]
fn conflicting_and_source_less_targets_refuse_atomically() -> Result<(), Error> {
    let plan = plan()?;
    let source = serde_json::to_vec(&fixture("raw")?)?;
    for value in [json!(1), json!(null), json!("137"), json!([137])] {
        let mut context = fixture("context")?;
        context["process"]["exit_code"] = value;
        let context = serde_json::to_vec(&context)?;
        let result = plan.project(&source, &context)?;
        assert!(result.candidate.is_none());
        assert!(result.report.refusal.is_some());
        assert_eq!(result.original, source);
        assert_eq!(result.context, context);
    }
    let mut source = fixture("raw")?;
    source
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture root".into()))?
        .remove("exit_code");
    let context = serde_json::to_vec(&fixture("expected")?)?;
    let bytes = serde_json::to_vec(&source)?;
    let result = plan.project(&bytes, &context)?;
    assert!(result.candidate.is_none());
    assert!(result.report.refusal.is_some());
    Ok(())
}

#[test]
fn unknown_and_other_do_not_authorize_a_termination_projection() -> Result<(), Error> {
    let plan = plan()?;
    for activity in [0, 99] {
        let mut source = fixture("raw")?;
        source["activity_id"] = json!(activity);
        source["type_uid"] = json!(100700 + activity);
        let context = br#"{"@timestamp":"2026-11-24T10:00:00Z","event":{"kind":"event","dataset":"qualification.process_exit","action":"source-action-retained"},"ecspect":{"record":"unclassified","normalization":{"unmapped":[{"source_field":"activity_id","reason":"unsupported"}]}}}"#;
        let bytes = serde_json::to_vec(&source)?;
        let result = plan.project(&bytes, context)?;
        assert!(result.candidate.is_none());
        assert!(result.report.refusal.is_some());
        source
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture root".into()))?
            .remove("exit_code");
        let bytes = serde_json::to_vec(&source)?;
        let result = plan.project(&bytes, context)?;
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("missing partial candidate: {:?}", result.report))
        })?;
        // Candidate keys are canonically ordered; originals retain source bytes.
        assert_eq!(
            serde_json::from_str::<Value>(candidate)?,
            serde_json::from_slice::<Value>(context)?
        );
        assert_eq!(result.context, context);
        assert_eq!(result.original, bytes);
        assert!(!result.report.complete_source_conversion);
        assert!(
            result
                .report
                .unconverted_source_attributes
                .iter()
                .any(|field| field == "process")
        );
        // Partial records must retain an explicit reason for missing classification.
        // The former fixture omitted this required audit information.
        let mut missing_audit: Value = serde_json::from_slice(context)?;
        missing_audit["ecspect"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture classification metadata".into()))?
            .remove("normalization");
        let missing_audit = serde_json::to_vec(&missing_audit)?;
        let result = plan.project(&bytes, &missing_audit)?;
        assert!(result.candidate.is_none());
        assert!(matches!(
            result.report.refusal,
            Some(ecspect_core::conversion::Refusal::TargetInvalid)
        ));
        assert!(
            result
                .report
                .target_validation
                .as_ref()
                .is_some_and(|report| {
                    report.diagnostics.iter().any(|finding| {
                        finding.diagnostic.code == "required"
                            && finding.diagnostic.path == "/ecspect/normalization/unmapped"
                    })
                })
        );
        assert_eq!(result.original, bytes);
        assert_eq!(result.context, missing_audit);
    }
    Ok(())
}
