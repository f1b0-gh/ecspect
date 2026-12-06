//! Unknown and Other Process activities retain the Process owner on the unclassified route.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
    evaluate,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};

const LINEAGE: &str = "/process/ecspect/parentage/lineage_paths";

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn unclassified_retains_the_process_carrier_and_independent_owners() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let record = evaluate(&root.join("catalogue/records/unclassified/main.ncl"), None)?;
    let fields = &record["schema"]["fields"];
    let owner = &fields["process"]["fields"];
    let carrier = evaluate(
        &root.join("catalogue/library/process-parentage-carrier.ncl"),
        None,
    )?;
    let members = carrier["owner_fields"]
        .as_object()
        .ok_or_else(|| Error::Invalid("Process parentage carrier has no owner fields".into()))?;
    for (name, rule) in members {
        assert_eq!(
            owner.get(name),
            Some(rule),
            "missing Process rule for {name}"
        );
    }
    assert_eq!(
        owner["parent"]["fields"]["ecspect.identity.pid_decimal"]["lexical"],
        "integer_decimal"
    );
    assert_eq!(
        fields["ecspect.target.benchmark_result"]["fields"]["ruleset_ref"]["required"],
        true
    );
    assert_eq!(
        fields["ecspect.target.reported_record_finding_info"]["fields"]["data_sources"]["cardinality"],
        "array"
    );
    assert_eq!(
        fields["event.ecspect.collection_logger"]["fields"]["binding"]["required"],
        true
    );
    Ok(())
}

#[test]
fn process_lineage_preserves_order_on_create_unknown_and_other() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(
        &catalogue,
        "ocsf.process_activity.reported_process_identity",
    )?;
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let cases = fixture["groups"]
        .as_array()
        .and_then(|groups| {
            groups
                .iter()
                .find(|group| group["source"]["class"] == "process_activity")
        })
        .and_then(|group| group["cases"].as_array())
        .ok_or_else(|| Error::Invalid("Process activity contexts are missing".into()))?;
    for activity in [1, 0, 99] {
        let case = cases
            .iter()
            .find(|case| case["activity"] == activity)
            .ok_or_else(|| Error::Invalid(format!("Missing activity {activity}")))?;
        let mut context = case["context"].clone();
        context
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("Expected a context object".into()))?
            .remove("process");
        let context = serde_json::to_vec(&context)?;
        for (lineage, valid) in [
            (json!(["/z", "/a", "/z"]), true),
            (json!(["/z", 42]), false),
        ] {
            let input = serde_json::to_vec(&json!({"class_uid": 1007, "activity_id": activity,
                "process": {"pid": 42, "lineage": lineage}}))?;
            let proof = FreshRecordPreconditions {
                source_sha256: digest(&input),
                context_sha256: digest(&context),
            };
            let result =
                plan.project_with_evidence(&input, &context, &BTreeMap::new(), Some(&proof))?;
            assert_eq!(result.original, input);
            assert_eq!(result.context, context);
            if valid {
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "Process activity {activity} refused ordered lineage: {:?}",
                        result.report.refusal
                    ))
                })?;
                let document: Value = serde_json::from_str(candidate)?;
                assert_eq!(document.pointer(LINEAGE), Some(&lineage));
            } else {
                assert!(result.candidate.is_none() && result.report.refusal.is_some());
            }
        }
    }
    Ok(())
}
