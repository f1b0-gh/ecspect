//! Private primitive contract: reported proxy direction, never inferred physical peers.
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
const EXPECTED: &str = include_str!("fixture/expected.json");
const PROXY_ONLY: &str = include_str!("fixture/proxy-only-expected.json");
const CONTEXT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/cumulative_traffic/fixture/context.json"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/cumulative_traffic/fixture/reference.json"
));
const CURRENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/cumulative_traffic/fixture/traffic-declaration.json"
));
const CUMULATIVE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/cumulative_traffic/fixture/cumulative-declaration.json"
));

fn setup() -> Result<(Catalogue, ValidationPlan), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/proxy_traffic/fixture");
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
) -> Result<Vec<SourceOwnedRecordPlan<'a>>, Error> {
    let reference: Value = serde_json::from_str(REFERENCE)?;
    [
        CURRENT.to_string(),
        CUMULATIVE.to_string(),
        CUMULATIVE.replace("cumulative", "proxy"),
    ]
    .iter()
    .map(|text| {
        SourceOwnedRecordPlan::compile_with_catalogue(
            &serde_json::from_str(text)?,
            &reference,
            catalogue,
            native,
        )
    })
    .collect()
}

fn apply(plan: &SourceOwnedRecordPlan<'_>, value: &Value, context: &str) -> Result<String, Error> {
    let bytes = serde_json::to_vec(value)?;
    let raw = RawDocument::parse(&bytes)?;
    let original = RawDocument::parse(context.as_bytes())?;
    Ok(plan
        .project(raw.root(), &original)
        .map_err(|error| Error::Invalid(format!("proxy primitive: {error:?}")))?
        .candidate)
}

#[test]
fn independent_triple_and_peerless_proxy_oracles_are_native_valid() -> Result<(), Error> {
    let (_, native) = setup()?;
    for text in [EXPECTED, PROXY_ONLY] {
        let raw = RawDocument::parse(text.as_bytes())?;
        let report = native.validate(&raw);
        assert!(report.structure_valid(), "{report:?}");
    }
    Ok(())
}

#[test]
fn all_six_orders_preserve_exact_values_windows_owners_and_replay() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let plans = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let names = ["traffic", "cumulative_traffic", "proxy_traffic"];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut candidate = CONTEXT.to_string();
        for index in order {
            candidate = apply(&plans[index], &source[names[index]], &candidate)?;
        }
        assert_eq!(
            serde_json::from_str::<Value>(&candidate)?,
            expected,
            "{order:?}"
        );
        for index in order {
            assert_eq!(
                apply(&plans[index], &source[names[index]], &candidate)?,
                candidate
            );
        }
    }
    Ok(())
}

#[test]
fn proxy_only_preserves_reported_directions_without_creating_native_peers_or_counters()
-> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let plans = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let expected: Value = serde_json::from_str(PROXY_ONLY)?;
    let result = apply(&plans[2], &source["proxy_traffic"], "{}")?;
    assert_eq!(serde_json::from_str::<Value>(&result)?, expected);
    for context in [
        json!({"source":{"ip":"203.0.113.30"}}),
        json!({"destination":{"ip":"203.0.113.40"}}),
        json!({"source":{"ip":"198.51.100.20"},"destination":{"ip":"192.0.2.10"}}),
    ] {
        let result = apply(
            &plans[2],
            &source["proxy_traffic"],
            &serde_json::to_string(&context)?,
        )?;
        let value: Value = serde_json::from_str(&result)?;
        assert_eq!(value["event"], expected["event"]);
        assert_eq!(value["ecspect"], expected["ecspect"]);
        for key in ["source", "destination", "network"] {
            assert_eq!(value.get(key), context.get(key));
        }
    }
    Ok(())
}

#[test]
fn equal_counters_keep_three_distinct_observations() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let plans = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let mut candidate = CONTEXT.to_string();
    for plan in &plans {
        candidate = apply(plan, &source["traffic"], &candidate)?;
    }
    let value: Value = serde_json::from_str(&candidate)?;
    assert_eq!(value["network"]["bytes"], 12);
    for kind in ["cumulative", "proxy"] {
        let observation = &value["event"]["ecspect"][format!("{kind}_traffic_observation")];
        assert_eq!(observation.as_array().map(Vec::len), Some(1));
        assert_eq!(observation[0]["network"]["bytes"], 12);
        assert_eq!(
            value["ecspect"]["target"]["event"][format!("{kind}_traffic_ref")],
            format!("/event/ecspect/{kind}_traffic_observation/0")
        );
    }
    assert_eq!(
        value["event"]["reference"],
        "/event/ecspect/traffic_observation/0"
    );
    Ok(())
}

#[test]
fn proxy_does_not_infer_totals_windows_or_other_observations() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let plans = plans(&catalogue, &native)?;
    let result = apply(
        &plans[2],
        &json!({"bytes_out":9007199254740995i64,"bytes_in":10}),
        "{}",
    )?;
    assert_eq!(
        serde_json::from_str::<Value>(&result)?,
        json!({
            "event":{"ecspect":{"proxy_traffic_observation":[{"source":{"bytes":9007199254740995i64},"destination":{"bytes":10}}]}},
            "ecspect":{"target":{"event":{"proxy_traffic_ref":"/event/ecspect/proxy_traffic_observation/0"}}}
        })
    );
    Ok(())
}

#[test]
fn invalid_proxy_counts_are_refused_atomically_after_other_observations() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let plans = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let current = apply(&plans[0], &source["traffic"], CONTEXT)?;
    let context = apply(&plans[1], &source["cumulative_traffic"], &current)?;
    let original = RawDocument::parse(context.as_bytes())?;
    let before = original.write_compact()?;
    let mut refused = 0;
    for field in [
        "bytes",
        "bytes_in",
        "bytes_out",
        "packets",
        "packets_in",
        "packets_out",
    ] {
        for bad in [
            json!(-1),
            json!(0.5),
            json!(true),
            Value::Null,
            json!("12"),
            json!(9223372036854775808u64),
        ] {
            let mut value = source["proxy_traffic"].clone();
            value[field] = bad;
            let bytes = serde_json::to_vec(&value)?;
            let raw = RawDocument::parse(&bytes)?;
            assert!(plans[2].project(raw.root(), &original).is_err(), "{field}");
            assert_eq!(original.write_compact()?, before);
            refused += 1;
        }
    }
    assert_eq!(refused, 36);
    for value in [Value::Null, json!([]), json!(true)] {
        assert!(apply(&plans[2], &value, &context).is_err());
    }
    Ok(())
}

#[test]
fn proxy_cannot_adopt_orphan_or_cross_scope_observations() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let plans = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let expected: Value = serde_json::from_str(PROXY_ONLY)?;
    for pointer in [
        None,
        Some("/event/ecspect/traffic_observation/0"),
        Some("/event/ecspect/cumulative_traffic_observation/0"),
        Some("/event/ecspect/proxy_traffic_observation/99"),
    ] {
        let mut context = expected.clone();
        if let Some(pointer) = pointer {
            context["ecspect"]["target"]["event"]["proxy_traffic_ref"] = json!(pointer);
        } else {
            context
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("context".into()))?
                .remove("ecspect");
        }
        let bytes = serde_json::to_vec(&context)?;
        let original = RawDocument::parse(&bytes)?;
        let before = original.write_compact()?;
        let source_bytes = serde_json::to_vec(&source["proxy_traffic"])?;
        let raw = RawDocument::parse(&source_bytes)?;
        assert!(
            plans[2].project(raw.root(), &original).is_err(),
            "{pointer:?}"
        );
        assert_eq!(original.write_compact()?, before);
    }
    Ok(())
}

#[test]
fn equal_independently_owned_proxy_measurements_do_not_merge() -> Result<(), Error> {
    let (catalogue, native) = setup()?;
    let plans = plans(&catalogue, &native)?;
    let source: Value = serde_json::from_str(SOURCE)?;
    let expected: Value = serde_json::from_str(PROXY_ONLY)?;
    let observation = expected["event"]["ecspect"]["proxy_traffic_observation"][0].clone();
    let context = json!({"event":{"ecspect":{
        "proxy_traffic_observation":[observation.clone()],
        "related_proxy_event":[{"proxy_traffic_ref":"/event/ecspect/proxy_traffic_observation/0"}]
    }}});
    let result = apply(
        &plans[2],
        &source["proxy_traffic"],
        &serde_json::to_string(&context)?,
    )?;
    let value: Value = serde_json::from_str(&result)?;
    assert_eq!(
        value["event"]["ecspect"]["proxy_traffic_observation"],
        json!([observation.clone(), observation])
    );
    assert_eq!(
        value["ecspect"]["target"]["event"]["proxy_traffic_ref"],
        "/event/ecspect/proxy_traffic_observation/1"
    );
    assert_eq!(
        value["event"]["ecspect"]["related_proxy_event"],
        context["event"]["ecspect"]["related_proxy_event"]
    );
    assert_eq!(apply(&plans[2], &source["proxy_traffic"], &result)?, result);
    Ok(())
}
