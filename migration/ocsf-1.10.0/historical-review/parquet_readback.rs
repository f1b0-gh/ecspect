use ecspect_sdk_core::{
    Error,
    analytics::selection::FieldSelection,
    catalogue::Catalogue,
    conversion::{ConversionPlan, OcsfRelease},
    dataset::DatasetPlan,
    descriptor_store::DescriptorRegistry,
    parquet_native::ParquetDataset,
};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};
#[path = "../../../crates/ecspect-core/tests/support/finding_context.rs"]
mod fixture;
fn main() -> Result<(), Error> {
    let source = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or_else(|| Error::Invalid("source required".into()))?,
    );
    let work = PathBuf::from(
        env::args_os()
            .nth(2)
            .ok_or_else(|| Error::Invalid("output required".into()))?,
    );
    let catalogue = Catalogue::load(&source)?;
    let rule = ConversionPlan::load_for_release(
        &catalogue,
        "ocsf.compliance_finding.reported_risk_assessment",
        OcsfRelease::V1_10_0,
    )?;
    let plan = DatasetPlan::compile(
        &catalogue,
        "release/ocsf_1_10_0",
        "datasets/review/finding_risk",
    )?;
    let fields = [
        "@timestamp",
        "event.dataset",
        "event.kind",
        "event.action",
        "event.outcome",
        "event.category",
        "event.sequence",
        "event.ecspect.finding_context.source_family",
        "entity.id",
        "entity.display_name",
        "entity.sub_type",
        "ecspect.class",
        "ecspect.activity",
        "event.ecspect.security_control.risk_details",
        "event.ecspect.security_control.reported_risk_score",
        "event.ecspect.security_control.reported_risk_score_decimal",
    ];
    let selection = FieldSelection {
        fields: fields.map(str::to_owned).to_vec(),
        subtrees: vec![],
    };
    let codec = ParquetDataset::compile_selected(&plan, &selection)?;
    let context = serde_json::to_vec(&fixture::context("compliance_finding", 1))?;
    let mut candidates = Vec::new();
    for token in [
        "16777216",
        "16777217",
        "-9223372036854775808",
        "9223372036854775807",
        "18446744073709551617",
    ] {
        let raw = format!(
            r#"{{"class_uid":2003,"activity_id":1,"risk_details":"case 🦀","risk_score":{token}}}"#
        );
        let x = rule.project(raw.as_bytes(), &context)?;
        assert_eq!(x.original, raw.as_bytes());
        let candidate = x
            .candidate
            .ok_or_else(|| Error::Invalid(format!("projection refusal {:?}", x.report.refusal)))?;
        let report = plan.validate_raw("finding", candidate.as_bytes())?;
        if !report.structure_valid() {
            return Err(Error::Invalid(format!("finding validation {report:?}")));
        }
        candidates.push(candidate);
    }
    fs::create_dir(work.join("registrations"))?;
    let registry = DescriptorRegistry::open(&work.join("registrations"))?;
    let file = work.join("finding.parquet");
    let documents = candidates
        .iter()
        .map(|row| row.as_bytes())
        .collect::<Vec<_>>();
    codec.write(&file, &registry, "finding", &documents)?;
    let reopened = DescriptorRegistry::open(&work.join("registrations"))?;
    let recovered = codec.read(&file, &reopened)?;
    let mut evidenced = Vec::new();
    assert_eq!(recovered.len(), candidates.len());
    for (row, want) in recovered.iter().zip(&candidates) {
        let after: Value = serde_json::from_str(row)?;
        let before: Value = serde_json::from_str(want)?;
        assert_eq!(before, after);
        evidenced.push(after["event"]["ecspect"]["security_control"].clone());
    }
    println!(
        "{}",
        json!({"dataset":plan.config().dataset,"selection":"finding","rule":rule.identity(),"parquet_bytes":fs::metadata(file)?.len(),"readback":evidenced})
    );
    Ok(())
}
