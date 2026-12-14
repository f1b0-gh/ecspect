//! Declared text arrays provide individually addressed reference identities.
use super::*;

fn array_reference_fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = reference_fixture()?;
    let path = f.0.join("catalogue/source_schema_metadata.ncl");
    let mut definition = ecspect_core::evaluate(&path, None)?;
    definition["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("parent fields missing".into()))?
        .push(json!({"path":"event.ecspect.source_schema.identifiers","type":"keyword"}));
    fs::write(path, nickel(&definition)?)?;
    for name in ["flags.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(name);
        let mut definition = ecspect_core::evaluate(&path, None)?;
        definition["schema"]["fields"]["event.ecspect.source_schema"]["fields"]["identifiers"] =
            json!({"cardinality":"array"});
        fs::write(path, nickel(&definition)?)?;
    }
    spec["rules"][0]["witnesses"] = json!([]);
    spec["rules"][0]["reference_witnesses"][0]["referenced_field"] = json!("identifiers");
    spec["rules"][0]["reference_witnesses"][0]["reference_target"] = json!("field");
    Ok((f, spec))
}
fn array_context(ids: Value) -> Result<Value, Error> {
    let mut context = reference_context();
    context["event"]["ecspect"]["source_schema"]["identifiers"] = ids;
    for owner in context["event"]["ecspect"]["source_schema"]["extensions"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("extensions missing".into()))?
    {
        owner["parent_ref"] = json!("/event/ecspect/source_schema/identifiers/1");
    }
    Ok(context)
}
#[test]
fn uid_array_field_reference_preserves_exact_element_and_refuses_ambiguous_or_noncanonical_values()
-> Result<(), Error> {
    let (f, spec) = array_reference_fixture()?;
    let plan = f
        .compile(&spec)
        .map_err(|e| Error::Invalid(format!("array-reference admission: {e}")))?;
    let raw = source_pair()?;
    let context = array_context(json!(["other", "1.9.0"]))?;
    let bytes = serde_json::to_vec(&context)?;
    let result =
        plan.project_with_associations(&raw, &bytes, &associations(&raw, &bytes, &[1, 0]))?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    let mut expected = context.clone();
    expected["event"]["ecspect"]["source_schema"]["extensions"][0]["numeric_identifier"] =
        json!(9007199254740993i64);
    expected["event"]["ecspect"]["source_schema"]["extensions"][1]["numeric_identifier"] =
        json!(i64::MIN);
    assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, bytes);
    let report = serde_json::to_value(&result.report)?;
    let references = report["object_associations"][0]["verification"]["references"]
        .as_array()
        .ok_or_else(|| Error::Invalid("references missing".into()))?;
    assert_eq!(references.len(), 2);
    for reference in references {
        assert_eq!(reference["source"], "/metadata/version");
        assert_eq!(
            reference["target"],
            "/event/ecspect/source_schema/identifiers/1"
        );
    }
    assert_eq!(
        plan.project_with_associations(
            &raw,
            candidate.as_bytes(),
            &associations(&raw, candidate.as_bytes(), &[1, 0])
        )?
        .candidate
        .as_deref(),
        Some(candidate)
    );
    for pointer in [
        "/event/ecspect/source_schema",
        "/event/ecspect/source_schema/identifiers",
        "/event/ecspect/source_schema/identifiers/0",
        "/event/ecspect/source_schema/identifiers/01",
        "/event/ecspect/source_schema/identifiers/+1",
        "/event/ecspect/source_schema/identifiers/-1",
        "/event/ecspect/source_schema/identifiers/1/",
        "/event/ecspect/source_schema/identifiers/2",
    ] {
        let mut target = context.clone();
        target["event"]["ecspect"]["source_schema"]["extensions"][0]["parent_ref"] = json!(pointer);
        let bytes = serde_json::to_vec(&target)?;
        let result =
            plan.project_with_associations(&raw, &bytes, &associations(&raw, &bytes, &[1, 0]))?;
        assert!(result.candidate.is_none(), "{pointer}: {:?}", result.report);
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
    }
    for ids in [
        Value::Null,
        json!("1.9.0"),
        json!([]),
        json!(["1.9.0", "1.9.0"]),
        json!(["other", null]),
        json!(["other", 42]),
        json!(["other", ["1.9.0"]]),
        json!(["other", ""]),
    ] {
        let target = array_context(ids)?;
        let bytes = serde_json::to_vec(&target)?;
        let result =
            plan.project_with_associations(&raw, &bytes, &associations(&raw, &bytes, &[1, 0]))?;
        assert!(result.candidate.is_none(), "{:?}", result.report);
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
    }
    let mut wrong = spec.clone();
    wrong["rules"][0]["reference_witnesses"][0]["reference_target"] = json!("owner");
    assert!(f.compile(&wrong).is_err());
    for field in [
        "relations..ids",
        ".relations.ids",
        "relations.ids.",
        "relations.missing",
    ] {
        let mut wrong = spec.clone();
        wrong["rules"][0]["reference_witnesses"][0]["referenced_field"] = json!(field);
        assert!(f.compile(&wrong).is_err(), "{field}");
    }
    Ok(())
}
#[test]
fn array_reference_elements_share_the_global_selection_budget() -> Result<(), Error> {
    let (f, spec) = array_reference_fixture()?;
    let plan = f.compile(&spec)?;
    let raw = source_pair()?;
    for count in [4096, 4097] {
        let mut ids: Vec<_> = (0..count).map(|i| json!(format!("id-{i}"))).collect();
        ids[1] = json!("1.9.0");
        let context = array_context(json!(ids))?;
        let bytes = serde_json::to_vec(&context)?;
        let result =
            plan.project_with_associations(&raw, &bytes, &associations(&raw, &bytes, &[1, 0]))?;
        assert_eq!(
            result.candidate.is_some(),
            count == 4096,
            "{count}: {:?}",
            result.report
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
    }
    Ok(())
}
