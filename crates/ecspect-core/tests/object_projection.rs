//! Maintained binding, all OCSF activities, independent fixture output and native relations.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, path::PathBuf};
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn bound(
    source: &[u8],
    context: &[u8],
    permuted: bool,
) -> Result<BTreeMap<String, AssociationDeclaration>, Error> {
    let mut d: BTreeMap<String, AssociationDeclaration> = serde_json::from_slice(if permuted {
        include_bytes!("fixtures/object-count/associations-permuted.json").as_slice()
    } else {
        include_bytes!("fixtures/object-count/associations.json").as_slice()
    })?;
    for declaration in d.values_mut() {
        declaration.source_sha256 = hash(source);
        declaration.context_sha256 = hash(context);
    }
    Ok(d)
}
fn route(value: &mut Value, activity: u64) -> Result<(), Error> {
    if matches!(activity, 0 | 99) {
        value
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture object".into()))?
            .remove("ecspect");
    } else {
        value["ecspect"]["activity"] = json!(match activity {
            1 => "open",
            2 => "update",
            _ => "close",
        });
    }
    Ok(())
}
#[test]
#[ignore = "explicit maintained root; all observation count activities and reference validation"]
fn maintained_observation_counts_project_exactly_and_validate_every_route() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_OBJECT_ROOT")
            .ok_or_else(|| Error::Invalid("explicit object root required".into()))?,
    );
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.detection_finding.observation_counts",
    )?;
    assert_eq!(plan.rules().len(), 2);
    let mut accepted = 0;
    let mut refused = 0;
    for activity in [0, 1, 2, 3, 99] {
        let mut source: Value =
            serde_json::from_slice(include_bytes!("fixtures/object-count/raw.json"))?;
        source["activity_id"] = json!(activity);
        if source.get("type_uid").is_some() {
            source["type_uid"] = json!(200400 + activity);
        }
        let source = serde_json::to_vec(&source)?;
        let mut context: Value =
            serde_json::from_slice(include_bytes!("fixtures/object-count/context.json"))?;
        route(&mut context, activity)?;
        let mut expected: Value =
            serde_json::from_slice(include_bytes!("fixtures/object-count/expected.json"))?;
        route(&mut expected, activity)?;
        let bytes = serde_json::to_vec(&context)?;
        let result =
            plan.project_with_associations(&source, &bytes, &bound(&source, &bytes, false)?)?;
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("activity {activity}: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
        assert_eq!(result.report.object_occurrences.len(), 6);
        assert!(
            result
                .report
                .unconverted_source_attributes
                .iter()
                .any(|n| n == "anomaly_analyses")
        );
        assert!(!result.report.complete_source_conversion);
        accepted += 1;
        let again = plan.project_with_associations(
            &source,
            candidate.as_bytes(),
            &bound(&source, candidate.as_bytes(), false)?,
        )?;
        assert_eq!(
            serde_json::from_str::<Value>(
                again
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid(format!("{:?}", again.report)))?
            )?,
            expected
        );
        accepted += 1;
        let permutation =
            plan.project_with_associations(&source, &bytes, &bound(&source, &bytes, true)?)?;
        let value: Value = serde_json::from_str(
            permutation
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", permutation.report)))?,
        )?;
        assert_eq!(
            value["event"]["ecspect"]["anomaly_analysis"][0]["anomalies"][0]["observations"][0]["observation_count"],
            9007199254740993_u64
        );
        assert_eq!(
            value["event"]["ecspect"]["anomaly_analysis"][0]["anomalies"][0]["observations"][1]["observation_count"],
            2
        );
        accepted += 1;
        for (pointer, value, reason) in [
            (
                "/event/ecspect/anomaly_analysis/1/anomalies/0/observations/0/observation_count",
                json!(12),
                "target_conflict",
            ),
            (
                "/event/ecspect/anomaly_analysis/1/anomalies/0/observations/0/observation_count_decimal",
                json!("11"),
                "target_conflict",
            ),
            (
                "/event/ecspect/anomaly_analysis/0/analysis_targets/0/name_ref",
                json!("/related/user/50"),
                "target_invalid",
            ),
            (
                "/event/ecspect/anomaly_analysis/0/finding_ref",
                json!("/related/user/0"),
                "target_invalid",
            ),
        ] {
            let mut bad = context.clone();
            let (owner, field) = pointer
                .rsplit_once('/')
                .ok_or_else(|| Error::Invalid("fixture pointer".into()))?;
            bad.pointer_mut(owner)
                .and_then(Value::as_object_mut)
                .ok_or_else(|| Error::Invalid("fixture owner".into()))?
                .insert(field.into(), value);
            let bad = serde_json::to_vec(&bad)?;
            let result =
                plan.project_with_associations(&source, &bad, &bound(&source, &bad, false)?)?;
            assert!(result.candidate.is_none(), "{activity} {pointer}");
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                reason,
                "{activity} {pointer}"
            );
            assert_eq!(result.original, source);
            assert_eq!(result.context, bad);
            refused += 1;
        }
    }
    assert_eq!((accepted, refused), (15, 20));
    eprintln!(
        "{}",
        json!({"binding":plan.identity(),"activities":[0,1,2,3,99],"accepted":accepted,"refused":refused,"complete_source_conversion":false})
    );
    Ok(())
}
