//! Independently authored associations on the real catalogue; no count projection.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{
        AssociationDeclaration, ObjectAssociationPlan, SourceObjectSelector, TextWitness,
    },
    validation::{Selection, ValidationPlan},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, path::PathBuf};
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
#[test]
#[ignore = "explicit maintained root; raw/context-bound object associations"]
fn maintained_observation_associations_preserve_duplicates_absence_and_parents() -> Result<(), Error>
{
    let root = PathBuf::from(
        env::var_os("ECSPECT_OBJECT_ROOT")
            .ok_or_else(|| Error::Invalid("explicit object root required".into()))?,
    );
    let catalogue = Catalogue::load(&root)?;
    let contract: Value =
        serde_json::from_slice(include_bytes!("fixtures/object-count/contract.json"))?;
    let selection: Selection = serde_json::from_value(contract["selection"].clone())?;
    let native = ValidationPlan::compile(&catalogue, &selection)?;
    let declarations: BTreeMap<String, AssociationDeclaration> = serde_json::from_slice(
        include_bytes!("fixtures/object-count/associations-permuted.json"),
    )?;
    let raw = include_bytes!("fixtures/object-count/raw.json");
    let context = include_bytes!("fixtures/object-count/context.json");
    assert!(native.validate_raw(context)?.structure_valid());
    let canonical: BTreeMap<String, AssociationDeclaration> =
        serde_json::from_slice(include_bytes!("fixtures/object-count/associations.json"))?;
    for (kind, total) in [("anomalies", 5), ("baselines", 1)] {
        let source = SourceObjectSelector::compile(
            &catalogue,
            "detection_finding",
            &["anomaly_analyses", kind, "observations"],
        )?;
        let target = native.object_selector(&format!(
            "event.ecspect.anomaly_analysis.{kind}.observations"
        ))?;
        let plan = ObjectAssociationPlan::new(
            source,
            target,
            vec![
                TextWitness {
                    source_depth: 0,
                    source_field: "value".into(),
                    target_depth: 0,
                    target_field: "observed_value".into(),
                },
                TextWitness {
                    source_depth: 1,
                    source_field: "observation_parameter".into(),
                    target_depth: 1,
                    target_field: "parameter_label".into(),
                },
            ],
        )?;
        let direct = plan.verify(raw, context, &canonical[kind])?;
        assert_eq!(direct.pairs.len(), total);
        if kind == "anomalies" {
            assert_eq!(
                direct.pairs[0].target,
                "/event/ecspect/anomaly_analysis/0/anomalies/0/observations/0"
            );
        }
        let declaration = &declarations[kind];
        let verified = plan.verify(raw, context, declaration)?;
        assert_eq!(verified.pairs.len(), total);
        assert_eq!(verified.source_class, "detection_finding");
        if kind == "anomalies" {
            assert_eq!(
                verified.pairs[0].target,
                "/event/ecspect/anomaly_analysis/0/anomalies/0/observations/1"
            );
            assert_eq!(
                verified.pairs[1].target,
                "/event/ecspect/anomaly_analysis/0/anomalies/0/observations/0"
            );
            assert_eq!(
                verified.pairs[2].source,
                "/anomaly_analyses/0/anomalies/0/observations/2"
            );
            let mut split = declaration.clone();
            let t = split.pairs[0].target.clone();
            split.pairs[0].target = split.pairs[4].target.clone();
            split.pairs[4].target = t;
            assert!(plan.verify(raw, context, &split).is_err());
        } else {
            assert_eq!(
                verified.source_empty_collections,
                ["/anomaly_analyses/1/baselines"]
            );
            assert_eq!(
                verified.target_empty_collections,
                ["/event/ecspect/anomaly_analysis/1/baselines"]
            );
        }
        let mut missing = declaration.clone();
        missing.pairs.pop();
        assert!(plan.verify(raw, context, &missing).is_err());
        let mut changed: Value = serde_json::from_slice(context)?;
        changed["event"]["ecspect"]["anomaly_analysis"][0][kind][0]["observations"][0]["observed_value"] =
            Value::String("different".into());
        let bytes = serde_json::to_vec(&changed)?;
        assert!(
            native.validate_raw(&bytes)?.structure_valid(),
            "structural validity alone must not prove correspondence"
        );
        let mut rebound = declaration.clone();
        rebound.context_sha256 = hash(&bytes);
        assert!(plan.verify(raw, &bytes, &rebound).is_err());
        assert!(plan.verify(raw, b"{}", declaration).is_err());
    }
    Ok(())
}
