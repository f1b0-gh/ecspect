//! Reuse independent family witnesses without deriving expected values from a plan.
use crate::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, registry},
    snapshot,
};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

#[test]
#[ignore = "maintained four-binding batch; explicit independent witness corpus required"]
fn maintained_batch_preserves_independent_candidates_and_refusals() -> Result<(), Error> {
    let required = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .ok_or_else(|| Error::Invalid(format!("{name} required")))
    };
    let root = required("ECSPECT_BATCH_ROOT")?;
    let inputs: Value = serde_json::from_slice(&fs::read(required("ECSPECT_BATCH_INPUTS")?)?)?;
    let output = required("ECSPECT_BATCH_REPORT")?;
    let groups = inputs["bindings"]
        .as_array()
        .ok_or_else(|| Error::Invalid("batch fixture bindings".into()))?;
    assert_eq!(groups.len(), 4);
    let ids: Vec<_> = groups
        .iter()
        .map(|group| {
            group["id"]
                .as_str()
                .ok_or_else(|| Error::Invalid("batch fixture identity".into()))
        })
        .collect::<Result<_, _>>()?;
    let before = snapshot::capture(&root)?;
    let catalogue = Catalogue::load(&root)?;
    let plans = registry::load_many(&catalogue, &ids)?;
    let mut observations = Vec::new();
    let (mut accepted, mut refused) = (0, 0);
    for ((id, group), plan) in ids.iter().zip(groups).zip(&plans) {
        let single = ConversionPlan::load(&catalogue, id)?;
        assert_eq!(
            serde_json::to_value(plan.identity())?,
            serde_json::to_value(single.identity())?
        );
        assert_eq!(plan.identity().catalogue_sha256, before.sha256);
        assert_eq!(plan.identity().rule_sha256, group["rule_sha256"]);
        assert_eq!(
            serde_json::to_value(&plan.identity().source)?,
            group["source"]
        );
        let cases = group["cases"]
            .as_array()
            .ok_or_else(|| Error::Invalid("batch witness cases".into()))?;
        for (index, case) in cases.iter().enumerate() {
            let raw = case["source_json"]
                .as_str()
                .ok_or_else(|| Error::Invalid("raw witness source".into()))?;
            let context = serde_json::to_vec(&case["context"])?;
            let actual = plan.project(raw.as_bytes(), &context)?;
            let alone = single.project(raw.as_bytes(), &context)?;
            assert_eq!(actual.original, raw.as_bytes());
            assert_eq!(actual.context, context);
            assert_eq!(actual.candidate, alone.candidate, "{id} case {index}");
            assert_eq!(
                serde_json::to_value(&actual.report)?,
                serde_json::to_value(&alone.report)?,
                "{id} case {index}"
            );
            assert!(!actual.report.complete_source_conversion);
            match case["kind"].as_str() {
                Some("accepted") => {
                    let candidate = actual.candidate.as_deref().ok_or_else(|| {
                        Error::Invalid(format!(
                            "{id} case {index}: unexpected refusal {:?}",
                            actual.report.refusal
                        ))
                    })?;
                    assert_eq!(
                        serde_json::from_str::<Value>(candidate)?,
                        case["expected"],
                        "{id} case {index}"
                    );
                    assert!(actual.report.refusal.is_none());
                    accepted += 1;
                }
                Some("refused") => {
                    assert!(actual.candidate.is_none(), "{id} case {index}");
                    assert_eq!(
                        serde_json::to_value(&actual.report.refusal)?,
                        case["reason"],
                        "{id} case {index}"
                    );
                    refused += 1;
                }
                _ => return Err(Error::Invalid("unknown witness expectation".into())),
            }
            observations.push(json!({"binding":id,"case_index":index,"candidate":actual.candidate,"refusal":actual.report.refusal}));
        }
    }
    assert_eq!((accepted, refused), (280, 344));
    assert_eq!(snapshot::capture(&root)?, before);
    let report = json!({"catalogue_sha256":before.sha256,"bindings":ids,"accepted":accepted,"refused":refused,"single_and_batch_reports_identical":true,"complete_source_conversion":false,"observations":observations});
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer(file, &report)?;
    Ok(())
}
