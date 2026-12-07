//! A scalar constructor needs an admitted scalar, not an exclusively scalar schema.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::Value;
use std::path::Path;
const DECLARATION: &str = include_str!("../network-traffic-complete/fixture/declaration.json");
const REFERENCE: &str = include_str!("../network-traffic-complete/fixture/reference.json");
const SOURCE: &str = include_str!("../network-traffic-complete/fixture/source.json");
const CONTEXT: &str = include_str!("../network-traffic-complete/fixture/context.json");
const EXPECTED: &str = include_str!("../network-traffic-complete/fixture/expected.json");
fn fixture(definition: &str) -> Result<(Catalogue, ValidationPlan), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/network_traffic/network-traffic-native-scalar-compat")
        .join("fixture");
    let c = Catalogue::load(&root)?;
    let native = ValidationPlan::compile(
        &c,
        &Selection::Record {
            definition: definition.into(),
        },
    )?;
    Ok((c, native))
}
#[test]
fn native_either_counter_fields_admit_scalar_values_and_refuse_array_values() -> Result<(), Error> {
    let (c, native) = fixture("records/either")?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    let plan =
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)?;
    let source = RawDocument::parse(SOURCE.as_bytes())?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let result = plan
        .project(source.root(), &context)
        .map_err(|e| Error::Invalid(format!("{e:?}")))?;
    assert_eq!(
        serde_json::from_str::<Value>(&result.candidate)?,
        serde_json::from_str::<Value>(EXPECTED)?
    );
    let candidate = RawDocument::parse(result.candidate.as_bytes())?;
    assert_eq!(
        plan.project(source.root(), &candidate)
            .map_err(|e| Error::Invalid(format!("{e:?}")))?
            .candidate,
        result.candidate
    );
    for (owner, leaf, value) in [
        ("network", "bytes", 9007199254740994_u64),
        ("source", "bytes", 9007199254740993_u64),
        ("destination", "packets", 1_u64),
    ] {
        let mut array_context: Value = serde_json::from_str(CONTEXT)?;
        array_context[owner][leaf] = serde_json::json!([value]);
        let bytes = serde_json::to_vec(&array_context)?;
        let doc = RawDocument::parse(&bytes)?;
        assert!(
            native.validate(&doc).structure_valid(),
            "array must be native-valid for this regression"
        );
        assert!(
            plan.project(source.root(), &doc).is_err(),
            "array carrier {owner}.{leaf} accepted"
        );
    }
    Ok(())
}
#[test]
fn array_only_counter_fields_do_not_admit_scalar_construction() -> Result<(), Error> {
    let (c, native) = fixture("records/array")?;
    let declaration: Value = serde_json::from_str(DECLARATION)?;
    let reference: Value = serde_json::from_str(REFERENCE)?;
    assert!(
        SourceOwnedRecordPlan::compile_with_catalogue(&declaration, &reference, &c, &native)
            .is_err()
    );
    Ok(())
}
