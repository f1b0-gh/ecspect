//! Pending UID-pair reference qualification; include as a child of uid_array.
use super::*;

fn reference_fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = fixture()?;
    let path = f.0.join("catalogue/object.ncl");
    let mut object = ecspect_core::evaluate(&path, None)?;
    object["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture object fields missing".into()))?
        .push(json!({"path":"event.ecspect.source_schema.extensions.parent_ref","type":"keyword"}));
    fs::write(path, nickel(&object)?)?;
    for name in ["flags.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(name);
        let mut definition = ecspect_core::evaluate(&path, None)?;
        definition["schema"]["fields"]["event.ecspect.source_schema"]["fields"]["extensions"]["fields"]
            ["parent_ref"] = json!({"cardinality":"scalar"});
        fs::write(path, nickel(&definition)?)?;
    }
    spec["rules"][0]["reference_witnesses"] = json!([{
        "source_depth":1,"source_field":"version","target_depth":0,
        "target_field":"parent_ref","referenced_owner":"event.ecspect.source_schema",
        "referenced_field":"version"
    }]);
    Ok((f, spec))
}

fn source_pair() -> Result<Vec<u8>, Error> {
    Ok(serde_json::to_vec(&raw(json!([
        {"uid":"000A","uid_numeric":-9223372036854775808i64,"version":"1"},
        {"uid":"B","uid_numeric":9007199254740993i64,"version":"1"}
    ])))?)
}

fn reference_context() -> Value {
    base(json!([
        {"identifier":"B","version":"1","parent_ref":"/event/ecspect/source_schema"},
        {"identifier":"000A","version":"1","parent_ref":"/event/ecspect/source_schema"}
    ]))
}

#[test]
fn uid_pair_references_preserve_exact_pairs_permutation_and_evidence() -> Result<(), Error> {
    let (f, spec) = reference_fixture()?;
    let plan = f.compile(&spec)?;
    let input = source_pair()?;
    let bytes = serde_json::to_vec(&reference_context())?;
    let result =
        plan.project_with_associations(&input, &bytes, &associations(&input, &bytes, &[1, 0]))?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    let mut expected = reference_context();
    expected["event"]["ecspect"]["source_schema"]["extensions"][0]["numeric_identifier"] =
        json!(9007199254740993i64);
    expected["event"]["ecspect"]["source_schema"]["extensions"][1]["numeric_identifier"] =
        json!(i64::MIN);
    assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
    assert!(candidate.contains("9007199254740993") && candidate.contains("-9223372036854775808"));
    let report = serde_json::to_value(&result.report)?;
    assert_eq!(
        report["object_associations"][0]["verification"]["references"],
        json!([
            {"source":"/metadata/version","reference":"/event/ecspect/source_schema/extensions/1/parent_ref","target":"/event/ecspect/source_schema/version"},
            {"source":"/metadata/version","reference":"/event/ecspect/source_schema/extensions/0/parent_ref","target":"/event/ecspect/source_schema/version"}
        ])
    );
    assert_eq!(result.original, input);
    assert_eq!(result.context, bytes);
    assert!(!result.report.complete_source_conversion);
    let replay = plan.project_with_associations(
        &input,
        candidate.as_bytes(),
        &associations(&input, candidate.as_bytes(), &[1, 0]),
    )?;
    assert_eq!(replay.candidate.as_deref(), Some(candidate));
    Ok(())
}

#[test]
fn uid_pair_reference_failure_never_publishes_an_earlier_pair() -> Result<(), Error> {
    let (f, spec) = reference_fixture()?;
    let plan = f.compile(&spec)?;
    let input = source_pair()?;
    for pointer in [
        Value::Null,
        json!(true),
        json!("/event/ecspect/source_schema/version"),
        json!("/missing"),
        json!("/event/ecspect/source_schema/"),
    ] {
        let mut context = reference_context();
        // The second source occurrence targets index zero, after a valid first pair.
        context["event"]["ecspect"]["source_schema"]["extensions"][0]["parent_ref"] = pointer;
        let bytes = serde_json::to_vec(&context)?;
        let result =
            plan.project_with_associations(&input, &bytes, &associations(&input, &bytes, &[1, 0]))?;
        assert!(result.candidate.is_none(), "{:?}", result.report);
        assert_eq!(result.original, input);
        assert_eq!(result.context, bytes);
    }
    let mut context = reference_context();
    context["event"]["ecspect"]["source_schema"]["version"] = json!("unrelated-parent");
    let bytes = serde_json::to_vec(&context)?;
    assert!(
        plan.project_with_associations(&input, &bytes, &associations(&input, &bytes, &[1, 0]))?
            .candidate
            .is_none()
    );
    Ok(())
}

#[test]
fn uid_pair_reference_admission_requires_independent_typed_current_fields() -> Result<(), Error> {
    let (f, original) = reference_fixture()?;
    // First require admission of the intended declaration, so a blanket refusal
    // cannot make the following negative cases pass.
    f.compile(&original)?;
    for (field, value) in [
        ("source_depth", json!(2)),
        ("source_field", json!("missing")),
        ("target_field", json!("numeric_identifier")),
        ("target_field", json!("identifier")),
        ("referenced_owner", json!("missing")),
        ("referenced_field", json!("missing")),
    ] {
        let mut spec = original.clone();
        spec["rules"][0]["reference_witnesses"][0][field] = value;
        assert!(f.compile(&spec).is_err(), "unexpectedly admitted: {spec}");
    }
    let mut duplicate = original.clone();
    let witness = duplicate["rules"][0]["reference_witnesses"][0].clone();
    duplicate["rules"][0]["reference_witnesses"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("reference witness list missing".into()))?
        .push(witness);
    assert!(f.compile(&duplicate).is_err());
    let mut circular = original.clone();
    circular["rules"][0]["reference_witnesses"][0]["source_depth"] = json!(0);
    circular["rules"][0]["reference_witnesses"][0]["source_field"] = json!("uid");
    assert!(f.compile(&circular).is_err());
    let path = f.0.join("catalogue/object.ncl");
    let mut object = ecspect_core::evaluate(&path, None)?;
    let pointer = object["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture fields missing".into()))?
        .iter_mut()
        .find(|field| field["path"] == "event.ecspect.source_schema.extensions.parent_ref")
        .ok_or_else(|| Error::Invalid("fixture pointer missing".into()))?;
    pointer["deprecated"] = json!(true);
    fs::write(path, nickel(&object)?)?;
    assert!(f.compile(&original).is_err());
    Ok(())
}

#[path = "reference_only.rs"]
mod reference_only;

#[path = "field_reference.rs"]
mod field_reference;

#[path = "array_field_reference.rs"]
mod array_field_reference;

#[path = "empty_reference.rs"]
mod empty_reference;
