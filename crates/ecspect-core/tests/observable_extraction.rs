use ecspect_core::{
    Error,
    model::observables::ObservableCatalogue,
    observables::{
        Compiler, Plan,
        extract::{ExtractionError, ExtractionLimits},
    },
    raw_document::RawDocument,
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn plan(value: Value) -> Result<Plan> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let declarations: ObservableCatalogue =
        serde_json::from_value(json!({"format_version":1,"observables":value}))?;
    Ok(Compiler::new(&native)
        .compile(&declarations)
        .map_err(|f| Error::Invalid(format!("{f:?}")))?)
}
fn dns() -> Result<Plan> {
    plan(json!({
        "answer-name":{"value_type":"string","fields":[{"path":"dns.answers.name","owner":"dns.answers"}]},
        "answer-data":{"value_type":"string","fields":[{"path":"dns.answers.data","owner":"dns.answers"}]},
        "answer":{"required_observables":["answer-name","answer-data"],"linked_fields":[{"answer-name":"dns.answers.name","answer-data":"dns.answers.data"}]}
    }))
}
#[test]
fn scalar_extraction_keeps_original_numbers_multiplicity_and_unrelated_opaque_numbers() -> Result<()>
{
    let plan = plan(
        json!({"pid":{"value_type":"integer","role":"observed","fields":[{"path":"process.pid","owner":"process"}]}}),
    )?;
    let doc=RawDocument::parse(br#"{"event":{"id":"e"},"process":{"pid":[9007199254740993,9007199254740995.0,9007199254740993,9223372036854775808,1.0000000000000000001,null]},"opaque":1e400}"#)?;
    let report = plan.extract(&doc, &[], ExtractionLimits::default())?;
    assert_eq!(report.occurrences.len(), 3);
    assert_eq!(report.diagnostics.len(), 2);
    let raw = serde_json::to_string(&report)?;
    assert!(raw.contains("9007199254740995.0"));
    assert_eq!(raw.matches("9007199254740993").count(), 2);
    assert!(raw.contains("/process/pid/2"));
    assert!(raw.contains("\"role\":\"observed\""));
    Ok(())
}
#[test]
fn composites_stay_inside_one_owner_and_do_not_zip_independent_arrays() -> Result<()> {
    let plan = dns()?;
    let doc=RawDocument::parse(br#"{"dns":{"answers":[{"name":"a","data":"1"},{"name":"b","data":"2"},{"name":"c"},{"data":"3"},{"name":["d","e"],"data":["4","5"]}]}}"#)?;
    let report = plan.extract(&doc, &["answer"], ExtractionLimits::default())?;
    let result = serde_json::to_value(&report)?;
    assert_eq!(result["occurrences"].as_array().map(Vec::len), Some(2));
    assert_eq!(result["occurrences"][0]["owner"], "/dns/answers/0");
    assert_eq!(result["occurrences"][1]["owner"], "/dns/answers/1");
    assert_eq!(
        result["occurrences"][1]["components"]["answer-data"][0]["value"],
        "2"
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .is_some_and(|v| v.iter().any(|d| d["code"] == "ambiguous_values"))
    );
    Ok(())
}
#[test]
fn damaged_required_array_cannot_be_silently_narrowed_into_a_composite() -> Result<()> {
    let plan = dns()?;
    let doc = RawDocument::parse(br#"{"dns":{"answers":[{"name":["a",42],"data":"1"}]}}"#)?;
    let result = plan.extract(&doc, &["answer"], ExtractionLimits::default())?;
    assert!(result.occurrences.is_empty());
    assert_eq!(result.diagnostics.len(), 1);
    Ok(())
}
#[test]
fn mailbox_parts_join_the_same_parsed_occurrence_only() -> Result<()> {
    let plan = plan(json!({
        "address":{"value_type":"string","fields":[{"path":"email.from.address","owner":"email.from","selector":{"kind":"mailbox","part":"address"}}]},
        "display":{"value_type":"string","fields":[{"path":"email.from.address","owner":"email.from","selector":{"kind":"mailbox","part":"display_name"}}]},
        "mailbox":{"required_observables":["address","display"],"linked_fields":[{"address":"email.from.address","display":"email.from.address"}]}
    }))?;
    let doc = RawDocument::parse(
        br#"{"email":{"from":{"address":["Alice <a@example.org>","Bob <b@example.org>"]}}}"#,
    )?;
    let report = plan.extract(&doc, &["mailbox"], ExtractionLimits::default())?;
    let result = serde_json::to_value(&report)?;
    assert_eq!(report.occurrences.len(), 2);
    assert_eq!(
        result["occurrences"][1]["components"]["address"][0]["value"],
        "b@example.org"
    );
    assert_eq!(
        result["occurrences"][1]["components"]["display"][0]["value"],
        "Bob"
    );
    Ok(())
}
#[test]
fn geographic_numeric_tuples_are_atomic_and_keep_exact_boundaries() -> Result<()> {
    let plan = plan(
        json!({"point":{"value_type":"geo_point","fields":[{"path":"source.geo.location","owner":"source"}]}}),
    )?;
    for (value, count, issues) in [
        ("[2,48]", 1, 0),
        ("[2,\"48\"]", 0, 1),
        ("[[2,48],[3,49]]", 2, 0),
        ("[180.00000000000000001,48]", 0, 1),
    ] {
        let bytes = format!(r#"{{"source":{{"geo":{{"location":{value}}}}}}}"#);
        let doc = RawDocument::parse(bytes.as_bytes())?;
        let report = plan.extract(&doc, &[], ExtractionLimits::default())?;
        assert_eq!(
            (report.occurrences.len(), report.diagnostics.len()),
            (count, issues),
            "{value}"
        );
    }
    Ok(())
}
#[test]
fn limits_and_bad_requests_refuse_the_whole_report() -> Result<()> {
    let plan = dns()?;
    let doc = RawDocument::parse(
        br#"{"dns":{"answers":[{"name":"a","data":"1"},{"name":"b","data":"2"}]}}"#,
    )?;
    for limits in [
        ExtractionLimits {
            results: 1,
            ..ExtractionLimits::default()
        },
        ExtractionLimits {
            output_bytes: 1,
            ..ExtractionLimits::default()
        },
        ExtractionLimits {
            visits: 1,
            ..ExtractionLimits::default()
        },
    ] {
        assert!(matches!(
            plan.extract(&doc, &["answer"], limits),
            Err(ExtractionError::Limit(_))
        ));
    }
    assert!(matches!(
        plan.extract(&doc, &["absent"], ExtractionLimits::default()),
        Err(ExtractionError::UnknownObservable(_))
    ));
    let doc = RawDocument::parse(b"[]")?;
    assert!(matches!(
        plan.extract(&doc, &[], ExtractionLimits::default()),
        Err(ExtractionError::InvalidEvent)
    ));
    Ok(())
}

#[test]
fn requested_names_are_bounded_before_constructing_an_owned_error() -> Result<()> {
    let plan = dns()?;
    let document = RawDocument::parse(b"{}")?;
    let name = "a".repeat(129);
    assert!(matches!(
        plan.extract(&document, &[&name], Default::default()),
        Err(ExtractionError::Limit(_))
    ));
    Ok(())
}

fn mailbox_plan() -> Result<Plan> {
    plan(json!({
        "address":{"value_type":"string","fields":[{"path":"email.from.address","owner":"email.from","selector":{"kind":"mailbox","part":"address"}}]},
        "display":{"value_type":"string","fields":[{"path":"email.from.address","owner":"email.from","selector":{"kind":"mailbox","part":"display_name"}}]},
        "mailbox":{"required_observables":["address","display"],"linked_fields":[{"address":"email.from.address","display":"email.from.address"}]}
    }))
}

#[test]
fn working_values_are_bounded_before_collecting_composite_groups() -> Result<()> {
    let plan = mailbox_plan()?;
    let bytes = serde_json::to_vec(
        &json!({"email":{"from":{"address":["Alice <a@example.org>","Bob <b@example.org>"]}}}),
    )?;
    let document = RawDocument::parse(&bytes)?;
    assert!(matches!(
        plan.extract(
            &document,
            &["mailbox"],
            ExtractionLimits {
                working_bytes: 256,
                ..Default::default()
            }
        ),
        Err(ExtractionError::Limit(_))
    ));
    Ok(())
}

#[test]
fn working_comparisons_cannot_escape_the_traversal_limit() -> Result<()> {
    let plan = mailbox_plan()?;
    let bytes = serde_json::to_vec(
        &json!({"email":{"from":{"address":vec!["Alice <a@example.org>";80]}}}),
    )?;
    let document = RawDocument::parse(&bytes)?;
    assert!(matches!(
        plan.extract(
            &document,
            &["mailbox"],
            ExtractionLimits {
                visits: 6000,
                ..Default::default()
            }
        ),
        Err(ExtractionError::Limit(_))
    ));
    Ok(())
}
