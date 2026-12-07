//! Native admission of independent ticket targets; not a conversion qualification.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;

fn check(plan: &ValidationPlan, value: &Value, accepted: bool, case: &str) -> Result<(), Error> {
    let bytes = serde_json::to_vec(value)?;
    let report = plan.validate_raw(&bytes)?;
    assert_eq!(report.structure_valid(), accepted, "{case}: {report:?}");
    Ok(())
}

#[test]
fn foreign_ticket_targets_preserve_distinct_records_and_require_untagged_url_references()
-> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec!["profiles/findings/original_size_primary".into()],
        },
    )?;
    let expected: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/tickets/expected.json"
    ))?;
    check(
        &plan,
        &expected,
        true,
        "three distinct records share a literal URL",
    )?;

    let mut scalar_url = expected.clone();
    scalar_url["url"] = expected["url"][0].clone();
    for index in 0..3 {
        scalar_url["event"]["ecspect"]["ticket_observation"][index]["url"]["value_ref"] =
            json!("/url/original");
    }
    check(
        &plan,
        &scalar_url,
        true,
        "existing scalar URL is not relocated",
    )?;

    for (case, code, label) in [("unknown", 0, "Unknown"), ("other", 99, "Vendor queue")] {
        let mut value = expected.clone();
        let record = value["event"]["ecspect"]["ticket_observation"][0]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("ticket fixture object required".into()))?;
        record.remove("status");
        record.remove("ticket_type");
        record.insert("unmapped_status_code".into(), json!(code));
        record.insert("unmapped_type_code".into(), json!(code));
        record.insert("status_label".into(), json!(label));
        record.insert("type_label".into(), json!(label));
        check(&plan, &value, true, case)?;
    }

    for (case, remove) in [("UID only", "url"), ("URL only", "record_uid")] {
        let mut value = expected.clone();
        let record = value["event"]["ecspect"]["ticket_observation"][0]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("ticket fixture object required".into()))?;
        record.remove(remove);
        if remove == "url" {
            record.insert("record_uid".into(), json!(""));
            record.insert("record_title".into(), json!(""));
        }
        check(&plan, &value, true, case)?;
    }

    for (case, pointer, replacement) in [
        (
            "wrong URL role",
            "/url/0",
            json!({"original":"https://support.example/ticket/A","ecspect":{"context":{"role":"observed_original_url"}}}),
        ),
        (
            "dangling URL",
            "/event/ecspect/ticket_observation/0/url/value_ref",
            json!("/url/9/original"),
        ),
        (
            "URL object instead of string",
            "/event/ecspect/ticket_observation/0/url/value_ref",
            json!("/url/0"),
        ),
        (
            "foreign scalar ticket reference",
            "/event/ecspect/finding_context/ticket_ref",
            json!("/url/0"),
        ),
        (
            "foreign array ticket reference",
            "/event/ecspect/finding_context/ticket_refs/0",
            json!("/url/0"),
        ),
        (
            "scalar details",
            "/event/ecspect/ticket_observation/0/status_details",
            json!("detail"),
        ),
        (
            "conflicting status",
            "/event/ecspect/ticket_observation/0",
            json!({"binding":"foreign_record","record_uid":"A","status":"new","unmapped_status_code":0}),
        ),
        (
            "conflicting type",
            "/event/ecspect/ticket_observation/0",
            json!({"binding":"foreign_record","record_uid":"A","ticket_type":"internal","unmapped_type_code":99}),
        ),
        (
            "no UID or URL",
            "/event/ecspect/ticket_observation/0",
            json!({"binding":"foreign_record","record_title":"A title is insufficient"}),
        ),
        (
            "invented action target",
            "/event/ecspect/ticket_observation/0",
            json!({"binding":"action_target","record_uid":"A"}),
        ),
    ] {
        let mut value = expected.clone();
        *value
            .pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid(format!("missing fixture pointer {pointer}")))? =
            replacement;
        check(&plan, &value, false, case)?;
    }
    Ok(())
}
