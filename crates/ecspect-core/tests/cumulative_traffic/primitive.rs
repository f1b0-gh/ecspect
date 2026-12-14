//! Independent primitive composition, including exact values and distinct owners.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::Path;

const SOURCE: &str = include_str!("fixture/source.json");
const CONTEXT: &str = include_str!("fixture/context.json");
const EXPECTED: &str = include_str!("fixture/expected.json");

fn setup() -> Result<(Catalogue, ValidationPlan), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cumulative_traffic/fixture");
    let catalogue = Catalogue::load(&root)?;
    let plan = ValidationPlan::compile(
        &catalogue,
        &Selection::Record {
            definition: "records/raw".into(),
        },
    )?;
    Ok((catalogue, plan))
}

fn plans<'a>(
    catalogue: &Catalogue,
    native: &'a ValidationPlan,
) -> Result<(SourceOwnedRecordPlan<'a>, SourceOwnedRecordPlan<'a>), Error> {
    let reference: Value = serde_json::from_str(include_str!("fixture/reference.json"))?;
    let current = serde_json::from_str(include_str!("fixture/traffic-declaration.json"))?;
    let cumulative = serde_json::from_str(include_str!("fixture/cumulative-declaration.json"))?;
    Ok((
        SourceOwnedRecordPlan::compile_with_catalogue(&current, &reference, catalogue, native)?,
        SourceOwnedRecordPlan::compile_with_catalogue(&cumulative, &reference, catalogue, native)?,
    ))
}

fn apply(plan: &SourceOwnedRecordPlan<'_>, value: &Value, context: &str) -> Result<String, Error> {
    let bytes = serde_json::to_vec(value)?;
    let raw = RawDocument::parse(&bytes)?;
    let original = RawDocument::parse(context.as_bytes())?;
    Ok(plan
        .project(raw.root(), &original)
        .map_err(|error| Error::Invalid(format!("traffic primitive: {error:?}")))?
        .candidate)
}

#[test]
fn independent_expected_result_is_native_valid() -> Result<(), Error> {
    let (_, native) = setup()?;
    let expected = RawDocument::parse(EXPECTED.as_bytes())?;
    let report = native.validate(&expected);
    assert!(report.structure_valid(), "{report:?}");
    Ok(())
}

#[test]
fn different_delta_and_cumulative_values_and_windows_survive_both_orders_and_replay()
-> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let (current, cumulative) = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let expected: Value = serde_json::from_str(EXPECTED)?;
    for reverse in [false, true] {
        let candidate = if reverse {
            let first = apply(&cumulative, &source["cumulative_traffic"], CONTEXT)?;
            apply(&current, &source["traffic"], &first)?
        } else {
            let first = apply(&current, &source["traffic"], CONTEXT)?;
            apply(&cumulative, &source["cumulative_traffic"], &first)?
        };
        assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
        assert_eq!(apply(&current, &source["traffic"], &candidate)?, candidate);
        assert_eq!(
            apply(&cumulative, &source["cumulative_traffic"], &candidate)?,
            candidate
        );
    }
    Ok(())
}

#[test]
fn equal_values_do_not_collapse_distinct_observation_owners() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let (current, cumulative) = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let first = apply(&current, &source["traffic"], CONTEXT)?;
    let result = apply(&cumulative, &source["traffic"], &first)?;
    let value: Value = serde_json::from_str(&result)?;
    assert_eq!(value["network"]["bytes"], 12);
    assert_eq!(
        value["event"]["ecspect"]["cumulative_traffic_observation"][0]["network"]["bytes"],
        12
    );
    assert_eq!(
        value["event"]["reference"],
        "/event/ecspect/traffic_observation/0"
    );
    assert_eq!(
        value["ecspect"]["target"]["event"]["cumulative_traffic_ref"],
        "/event/ecspect/cumulative_traffic_observation/0"
    );
    Ok(())
}

#[test]
fn equal_independently_owned_cumulative_records_keep_their_indices() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let (_, cumulative) = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let prior = expected["event"]["ecspect"]["cumulative_traffic_observation"][0].clone();
    let mut context: Value = serde_json::from_str(CONTEXT)?;
    context["event"]["ecspect"] = json!({
        "cumulative_traffic_observation":[prior.clone()],
        "related_event":[{"cumulative_traffic_ref":"/event/ecspect/cumulative_traffic_observation/0"}],
    });
    let result = apply(
        &cumulative,
        &source["cumulative_traffic"],
        &serde_json::to_string(&context)?,
    )?;
    let value: Value = serde_json::from_str(&result)?;
    assert_eq!(
        value["event"]["ecspect"]["cumulative_traffic_observation"],
        json!([prior.clone(), prior])
    );
    assert_eq!(
        value["ecspect"]["target"]["event"]["cumulative_traffic_ref"],
        "/event/ecspect/cumulative_traffic_observation/1"
    );
    assert_eq!(
        value["event"]["ecspect"]["related_event"],
        context["event"]["ecspect"]["related_event"]
    );
    assert_eq!(
        apply(&cumulative, &source["cumulative_traffic"], &result)?,
        result
    );
    Ok(())
}

#[test]
fn unowned_cumulative_records_are_refused_even_when_values_match() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let (_, cumulative) = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let mut context: Value = serde_json::from_str(CONTEXT)?;
    context["event"]["ecspect"] = json!({"cumulative_traffic_observation":expected["event"]["ecspect"]["cumulative_traffic_observation"].clone()});
    let bytes = serde_json::to_vec(&source["cumulative_traffic"])?;
    let raw = RawDocument::parse(&bytes)?;
    for pointer in [
        None,
        Some("/event/ecspect/cumulative_traffic_observation/99"),
        Some("/event/ecspect/traffic_observation/0"),
    ] {
        let mut bad = context.clone();
        if let Some(pointer) = pointer {
            bad["event"]["ecspect"]["related_event"] = json!([{"cumulative_traffic_ref":pointer}]);
        }
        let encoded = serde_json::to_vec(&bad)?;
        let original = RawDocument::parse(&encoded)?;
        let before = original.write_compact()?;
        assert!(cumulative.project(raw.root(), &original).is_err());
        assert_eq!(original.write_compact()?, before);
    }
    Ok(())
}

#[test]
fn missing_cumulative_totals_are_not_computed_from_directional_counts() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let (current, cumulative) = plans(&catalogue, &native)?;
    let mut source: Value = serde_json::from_str(SOURCE)?;
    let totals = source["cumulative_traffic"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("source object".into()))?;
    totals.remove("bytes");
    totals.remove("packets");
    let first = apply(&current, &source["traffic"], CONTEXT)?;
    let result = apply(&cumulative, &source["cumulative_traffic"], &first)?;
    let value: Value = serde_json::from_str(&result)?;
    let observation = &value["event"]["ecspect"]["cumulative_traffic_observation"][0];
    assert!(observation.get("network").is_none());
    assert_eq!(observation["source"]["bytes"], 9007199254740993i64);
    assert_eq!(observation["destination"]["bytes"], 1);
    assert_eq!(value["network"], json!({"bytes":12,"packets":4}));
    Ok(())
}

#[test]
fn invalid_cumulative_numbers_refuse_without_mutating_the_current_observation() -> Result<(), Error>
{
    let (catalogue, native) = setup()?;
    let (current, cumulative) = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let first = apply(&current, &source["traffic"], CONTEXT)?;
    let context = RawDocument::parse(first.as_bytes())?;
    let original = context.write_compact()?;
    let mut count = 0;
    for field in [
        "bytes",
        "bytes_out",
        "bytes_in",
        "packets",
        "packets_out",
        "packets_in",
    ] {
        for value in [
            json!(-1),
            json!(0.5),
            json!(true),
            Value::Null,
            json!("12"),
            json!(9223372036854775808u64),
        ] {
            let mut bad = source["cumulative_traffic"].clone();
            bad[field] = value;
            let bytes = serde_json::to_vec(&bad)?;
            let raw = RawDocument::parse(&bytes)?;
            assert!(cumulative.project(raw.root(), &context).is_err(), "{field}");
            assert_eq!(context.write_compact()?, original);
            count += 1;
        }
    }
    assert_eq!(count, 36);
    Ok(())
}

#[test]
fn cumulative_reference_cannot_claim_the_current_observation() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let (current, cumulative) = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let first = apply(&current, &source["traffic"], CONTEXT)?;
    let mut context: Value = serde_json::from_str(&first)?;
    context["ecspect"] = json!({"target":{"event":{"cumulative_traffic_ref":"/event/ecspect/traffic_observation/0"}}});
    assert!(
        apply(
            &cumulative,
            &source["cumulative_traffic"],
            &serde_json::to_string(&context)?
        )
        .is_err()
    );
    Ok(())
}
