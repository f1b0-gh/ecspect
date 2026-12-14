//! A valid correspondence cannot authorize invalid extra ECS values in its candidate.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

#[test]
fn extra_ecs_domain_refusal_preserves_conversion_input_and_context() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture = |name: &str| -> Result<Value, Error> {
        Ok(serde_json::from_slice(&fs::read(
            root.join("fixtures/process-exit")
                .join(format!("{name}.json")),
        )?)?)
    };
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.process_activity.exit_code")?;
    let raw = serde_json::to_vec(&fixture("raw")?)?;
    let mut context = fixture("context")?;
    context["network"] = json!({"bytes":42});
    let mut expected = fixture("expected")?;
    expected["network"] = json!({"bytes":42});
    let bytes = serde_json::to_vec(&context)?;
    let good = plan.project(&raw, &bytes)?;
    assert_eq!(
        serde_json::from_str::<Value>(
            good.candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("valid extra field refused".into()))?
        )?,
        expected
    );
    for bad in [json!(1.5), Value::Null, json!("42")] {
        context["network"]["bytes"] = bad;
        let bytes = serde_json::to_vec(&context)?;
        let result = plan.project(&raw, &bytes)?;
        assert!(
            result.candidate.is_none(),
            "invalid extra ECS field produced a normalization candidate"
        );
        assert!(result.report.refusal.is_some());
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
    }
    Ok(())
}
