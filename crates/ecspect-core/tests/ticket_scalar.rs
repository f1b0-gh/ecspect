//! Generic scalar-record mechanics, not a substitute for the complete OCSF ticket contract.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;

#[test]
fn scalar_records_keep_original_paths_and_separate_existing_array_owners() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec!["profiles/findings/original_size_primary".into()],
        },
    )?;
    let reference = json!({"objects":{"scalar_record_probe":{"attributes":{
        "binding":{"type":"string_t","requirement":"required"},
        "uid":{"type":"string_t","requirement":"required"}
    }}}});
    let declaration = json!({"id":"scalar_record_probe", "source_array":false,
    "target_collection":"event.ecspect.ticket_observation",
    "event_reference":"event.ecspect.finding_context.ticket_ref",
    "event_binding":"finding_ticket_ref", "source_object":"scalar_record_probe",
    "companions":[], "children":[], "fields":[
        {"source":"binding","target":"binding","encoding":"text"},
        {"source":"uid","target":"record_uid","encoding":"text"}
    ]});
    // Fail against the old builder: a scalar source/reference pair was unsupported.
    let plan = SourceOwnedRecordPlan::compile(&declaration, &reference, &native)?;
    let base = include_bytes!("../../../fixtures/conversion/tickets/context.json");
    let context = RawDocument::parse(base)?;
    let raw = br#"{"binding":"foreign_record","uid":"A"}"#;
    let input = RawDocument::parse(raw)?;
    let result = plan
        .project(input.root(), &context)
        .map_err(|e| Error::Invalid(format!("scalar projection: {e:?}")))?;
    let mut expected: Value = serde_json::from_slice(base)?;
    expected["event"]["ecspect"]["ticket_observation"] =
        json!([{"binding":"foreign_record","record_uid":"A"}]);
    expected["event"]["ecspect"]["finding_context"]["ticket_ref"] =
        json!("/event/ecspect/ticket_observation/0");
    assert_eq!(serde_json::from_str::<Value>(&result.candidate)?, expected);
    assert!(result.fields.iter().any(
        |p| p.source == "/uid" && p.target == "/event/ecspect/ticket_observation/0/record_uid"
    ));
    assert!(
        result
            .fields
            .iter()
            .any(|p| p.source.is_empty() && p.target == "/event/ecspect/ticket_observation/0")
    );
    assert!(!result.fields.iter().any(|p| p.source.starts_with("/0")));
    let replay = plan
        .project(
            input.root(),
            &RawDocument::parse(result.candidate.as_bytes())?,
        )
        .map_err(|e| Error::Invalid(format!("scalar replay: {e:?}")))?;
    assert_eq!(replay.candidate, result.candidate);

    let mut owned: Value = serde_json::from_slice(base)?;
    owned["event"]["ecspect"]["ticket_observation"] =
        json!([{"binding":"foreign_record","record_uid":"unrelated"}]);
    owned["event"]["ecspect"]["finding_context"]["ticket_refs"] =
        json!(["/event/ecspect/ticket_observation/0"]);
    let bytes = serde_json::to_vec(&owned)?;
    let appended = plan
        .project(input.root(), &RawDocument::parse(&bytes)?)
        .map_err(|e| Error::Invalid(format!("append scalar: {e:?}")))?;
    owned["event"]["ecspect"]["ticket_observation"] = json!([
        {"binding":"foreign_record","record_uid":"unrelated"},
        {"binding":"foreign_record","record_uid":"A"}]);
    owned["event"]["ecspect"]["finding_context"]["ticket_ref"] =
        json!("/event/ecspect/ticket_observation/1");
    assert_eq!(serde_json::from_str::<Value>(&appended.candidate)?, owned);
    for invalid in [
        "null",
        "[]",
        "[{}]",
        "{}",
        "{\"binding\":\"foreign_record\",\"uid\":null}",
    ] {
        assert!(
            plan.project(RawDocument::parse(invalid.as_bytes())?.root(), &context)
                .is_err(),
            "{invalid}"
        );
    }
    for invalid in [
        json!(["/event/ecspect/ticket_observation/0"]),
        json!("/event/ecspect/ticket_observation/00"),
        json!("/event/ecspect/ticket_observation/9"),
    ] {
        let mut value = expected.clone();
        value["event"]["ecspect"]["finding_context"]["ticket_ref"] = invalid;
        assert!(
            plan.project(
                input.root(),
                &RawDocument::parse(&serde_json::to_vec(&value)?)?
            )
            .is_err()
        );
    }
    let mut array = declaration.clone();
    array["source_array"] = json!(true);
    assert!(SourceOwnedRecordPlan::compile(&array, &reference, &native).is_err());
    array["event_reference"] = json!("event.ecspect.finding_context.ticket_refs");
    array["event_binding"] = json!("finding_ticket_refs");
    let array_input = RawDocument::parse(br#"[{"binding":"foreign_record","uid":"A"}]"#)?;
    for explicit in [true, false] {
        if !explicit {
            array
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("declaration".into()))?
                .remove("source_array");
        }
        let array_plan = SourceOwnedRecordPlan::compile(&array, &reference, &native)?;
        let projected = array_plan
            .project(array_input.root(), &context)
            .map_err(|e| Error::Invalid(format!("array regression: {e:?}")))?;
        assert!(projected.fields.iter().any(|p| p.source == "/0/uid"));
        let mut array_expected: Value = serde_json::from_slice(base)?;
        array_expected["event"]["ecspect"]["ticket_observation"] =
            json!([{"binding":"foreign_record","record_uid":"A"}]);
        array_expected["event"]["ecspect"]["finding_context"]["ticket_refs"] =
            json!(["/event/ecspect/ticket_observation/0"]);
        assert_eq!(
            serde_json::from_str::<Value>(&projected.candidate)?,
            array_expected
        );
        assert!(array_plan.project(input.root(), &context).is_err());
    }
    Ok(())
}
