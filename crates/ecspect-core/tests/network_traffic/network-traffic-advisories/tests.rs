//! Advisory recommendations must preserve valid data and keep occurrence scope.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::Path;
const REFERENCE: &str = include_str!("../network-traffic-complete/fixture/reference.json");
const DECLARATION: &str = include_str!("../network-traffic-complete/fixture/declaration.json");
const CONTEXT: &str = include_str!("../network-traffic-complete/fixture/context.json");
fn setup(array: bool) -> Result<(Catalogue, ValidationPlan, Value, Value), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/network_traffic/network-traffic-advisories")
        .join("../network-traffic-complete/fixture");
    let catalogue = Catalogue::load(&root)?;
    let native = ValidationPlan::compile(
        &catalogue,
        &Selection::Record {
            definition: if array {
                "records/multi_owner"
            } else {
                "records/raw"
            }
            .into(),
        },
    )?;
    let mut declaration: Value = serde_json::from_str(DECLARATION)?;
    declaration["source_array"] = json!(array);
    declaration["children"][0]["advisories"] = serde_json::from_str(include_str!("rules.json"))?;
    Ok((
        catalogue,
        native,
        declaration,
        serde_json::from_str(REFERENCE)?,
    ))
}
#[test]
fn compound_recommendation_warns_without_changing_values_and_replays() -> Result<(), Error> {
    let (catalogue, native, declaration, reference) = setup(false)?;
    let plan = SourceOwnedRecordPlan::compile_with_catalogue(
        &declaration,
        &reference,
        &catalogue,
        &native,
    )?;
    let source = RawDocument::parse(
        br#"{"timespan":{"duration_secs":1,"duration_days":0,"type_id":2,"type":"Seconds"}}"#,
    )?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let result = plan
        .project(source.root(), &context)
        .map_err(|e| Error::Invalid(format!("{e:?}")))?;
    let report = serde_json::to_value(&result)?;
    let warnings = report["advisories"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing advisories".into()))?;
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0]["id"], "compound_duration_recommends_other");
    assert_eq!(warnings[0]["source_pointer"], "/timespan");
    assert_eq!(
        warnings[0]["source_reference"],
        "/objects/timespan/description"
    );
    assert_eq!(warnings[0]["severity"], "warning");
    assert_eq!(
        warnings[0]["related_fields"],
        json!(["duration_secs", "duration_days", "type_id"])
    );
    let candidate: Value = serde_json::from_str(&result.candidate)?;
    assert_eq!(
        candidate["event"]["ecspect"]["traffic_observation"][0]["timespan"],
        json!({"duration_seconds":1,"duration_days":0,"span_type":"seconds","span_type_label":"Seconds"})
    );
    let doc = RawDocument::parse(result.candidate.as_bytes())?;
    let replay = plan
        .project(source.root(), &doc)
        .map_err(|e| Error::Invalid(format!("{e:?}")))?;
    assert_eq!(replay.candidate, result.candidate);
    assert_eq!(
        serde_json::to_value(replay)?["advisories"],
        report["advisories"]
    );
    Ok(())
}
#[test]
fn compliant_absent_and_single_duration_types_do_not_invent_warnings() -> Result<(), Error> {
    let (catalogue, native, declaration, reference) = setup(false)?;
    let plan = SourceOwnedRecordPlan::compile_with_catalogue(
        &declaration,
        &reference,
        &catalogue,
        &native,
    )?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    for span in [
        json!({"duration_secs":1,"duration_days":2,"type_id":99,"type":"Compound"}),
        json!({"duration_secs":1,"duration_days":2}),
        json!({"duration_secs":1,"type_id":2}),
        json!({"start_time":1000,"end_time":2000,"type_id":9}),
    ] {
        let bytes = serde_json::to_vec(&json!({"timespan":span}))?;
        let source = RawDocument::parse(&bytes)?;
        let result = plan
            .project(source.root(), &context)
            .map_err(|e| Error::Invalid(format!("{e:?}")))?;
        assert!(serde_json::to_value(result)?.get("advisories").is_none());
    }
    Ok(())
}
#[test]
fn interval_missing_numeric_bounds_warns_without_fabricating_them() -> Result<(), Error> {
    let (catalogue, native, declaration, reference) = setup(false)?;
    let plan = SourceOwnedRecordPlan::compile_with_catalogue(
        &declaration,
        &reference,
        &catalogue,
        &native,
    )?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    for (span, missing) in [
        (json!({"start_time":1000,"type_id":9}), json!(["end_time"])),
        (
            json!({"duration":1,"type_id":9}),
            json!(["start_time", "end_time"]),
        ),
        (
            json!({"duration":1,"start_time_dt":"1970-01-01T00:00:01Z","type_id":9}),
            json!(["start_time", "end_time"]),
        ),
    ] {
        let bytes = serde_json::to_vec(&json!({"timespan":span}))?;
        let source = RawDocument::parse(&bytes)?;
        let result = plan
            .project(source.root(), &context)
            .map_err(|e| Error::Invalid(format!("{e:?}")))?;
        let report = serde_json::to_value(&result)?;
        assert_eq!(
            report["advisories"][0]["id"],
            "interval_recommends_epoch_bounds"
        );
        assert_eq!(report["advisories"][0]["related_fields"], missing);
        let value: Value = serde_json::from_str(&result.candidate)?;
        let target = &value["event"]["ecspect"]["traffic_observation"][0]["timespan"];
        assert!(target.get("end_millis").is_none());
        if span.get("start_time").is_none() {
            assert!(target.get("start_millis").is_none());
        }
    }
    Ok(())
}
#[test]
fn array_occurrences_keep_their_own_advisories_and_invalid_values_still_refuse() -> Result<(), Error>
{
    let (catalogue, native, declaration, reference) = setup(true)?;
    let plan = SourceOwnedRecordPlan::compile_with_catalogue(
        &declaration,
        &reference,
        &catalogue,
        &native,
    )?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let source=RawDocument::parse(br#"[{"timespan":{"start_time":1000,"type_id":9}},{"timespan":{"duration_secs":1,"duration_days":2,"type_id":2}}]"#)?;
    let result = plan
        .project(source.root(), &context)
        .map_err(|e| Error::Invalid(format!("{e:?}")))?;
    let report = serde_json::to_value(result)?;
    assert_eq!(report["advisories"][0]["source_pointer"], "/0/timespan");
    assert_eq!(report["advisories"][1]["source_pointer"], "/1/timespan");
    for input in [
        br#"[{"timespan":{"duration_secs":null,"type_id":2}}]"#.as_slice(),
        br#"[{"timespan":{"duration_secs":-1,"type_id":2}}]"#.as_slice(),
        br#"[{"timespan":{"start_time":1000,"start_time_dt":"bad","type_id":9}}]"#.as_slice(),
    ] {
        assert!(
            plan.project(RawDocument::parse(input)?.root(), &context)
                .is_err()
        );
    }
    Ok(())
}
#[test]
fn advisory_declarations_require_real_bounded_source_fields_enum_and_provenance()
-> Result<(), Error> {
    let (catalogue, native, original, reference) = setup(false)?;
    for (pointer, value) in [
        ("/children/0/advisories/0/id", json!("")),
        ("/children/0/advisories/0/meaning", json!("")),
        ("/children/0/advisories/0/source_note", json!("/missing")),
        (
            "/children/0/advisories/0/condition/fields",
            json!(["missing", "duration"]),
        ),
        (
            "/children/0/advisories/0/condition/fields",
            json!(["duration", "duration"]),
        ),
        ("/children/0/advisories/0/condition/fields", json!([])),
        (
            "/children/0/advisories/0/condition/enum_field",
            json!("duration"),
        ),
        ("/children/0/advisories/0/condition/code", json!(1000)),
    ] {
        let mut declaration = original.clone();
        *declaration
            .pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("fixture pointer".into()))? = value;
        assert!(
            SourceOwnedRecordPlan::compile_with_catalogue(
                &declaration,
                &reference,
                &catalogue,
                &native
            )
            .is_err(),
            "{pointer}"
        );
    }
    Ok(())
}

#[test]
fn group_report_prefixes_advisories_with_the_original_source_root() -> Result<(), Error> {
    let (catalogue, native, declaration, mut reference) = setup(false)?;
    reference["classes"] = json!({"fixture":{"uid":4001,"attributes":{
        "traffic":{"type":"object_t","object_type":"network_traffic","requirement":"optional","description":"Reported traffic observation"}
    }}});
    let group = json!({"id":"traffic","source_field":"traffic","meaning":"Reported traffic","records":declaration});
    let plan = ecspect_core::conversion::SourceOwnedGroupPlan::compile_with_catalogue(
        &group, &reference, "fixture", &catalogue, &native,
    )?;
    let source = br#"{"class_uid":4001,"traffic":{"timespan":{"start_time":1,"type_id":9}}}"#;
    let (candidate, report) = plan
        .project(
            source,
            CONTEXT.as_bytes(),
            &std::collections::BTreeMap::new(),
        )
        .map_err(|e| Error::Invalid(format!("{e:?}")))?;
    let report = serde_json::to_value(report)?;
    assert_eq!(
        report["advisories"][0]["source_pointer"],
        "/traffic/timespan"
    );
    assert_eq!(
        report["advisories"][0]["related_fields"],
        json!(["end_time"])
    );
    assert!(report["evaluated_source_reference_sha256"].is_string());
    let (replayed, replay_report) = plan
        .project(
            source,
            candidate.as_bytes(),
            &std::collections::BTreeMap::new(),
        )
        .map_err(|e| Error::Invalid(format!("{e:?}")))?;
    assert_eq!(replayed, candidate);
    assert_eq!(
        serde_json::to_value(replay_report)?["advisories"],
        report["advisories"]
    );
    Ok(())
}

#[test]
fn advisory_evidence_budget_refuses_atomically_without_changing_ordinary_capacity()
-> Result<(), Error> {
    let (catalogue, native, mut declaration, reference) = setup(true)?;
    declaration["children"][0]["advisories"][1]["meaning"] = json!("x".repeat(4096));
    let mut ordinary = declaration.clone();
    ordinary["children"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("child object".into()))?
        .remove("advisories");
    let quiet =
        SourceOwnedRecordPlan::compile_with_catalogue(&ordinary, &reference, &catalogue, &native)?;
    let noisy = SourceOwnedRecordPlan::compile_with_catalogue(
        &declaration,
        &reference,
        &catalogue,
        &native,
    )?;
    let bytes = serde_json::to_vec(&vec![json!({"timespan":{"start_time":1,"type_id":9}}); 200])?;
    let source = RawDocument::parse(&bytes)?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    assert!(quiet.project(source.root(), &context).is_ok());
    assert!(matches!(
        noisy.project(source.root(), &context),
        Err(ecspect_core::conversion::Refusal::OutputLimit)
    ));
    assert_eq!(
        context.write_compact()?,
        RawDocument::parse(CONTEXT.as_bytes())?.write_compact()?
    );
    Ok(())
}
