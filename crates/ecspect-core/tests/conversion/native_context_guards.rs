//! Native guard fields must get their type and lifecycle from the selected catalogue.
use super::*;

const KEY: &str = "event.ecspect.authentication.source_family";

fn native_fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let path = f.0.join("catalogue/object.ncl");
    let mut object = ecspect_core::evaluate(&path, None)?;
    object["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture fields missing".into()))?
        .push(json!({"path":KEY,"type":"keyword"}));
    fs::write(path, nickel(&object)?)?;
    for name in ["flags.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(name);
        let mut value = ecspect_core::evaluate(&path, None)?;
        value["schema"]["fields"][KEY] =
            json!({"cardinality":"scalar","allowed_values":["primary","legacy"]});
        value["schema"]["fields"]["message"] = json!({"cardinality":"scalar"});
        fs::write(path, nickel(&value)?)?;
    }
    let mut spec = f.spec()?;
    for route in spec["routes"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture routes missing".into()))?
    {
        route["context"] = json!([{"predicate":"text_equals","path":KEY,"value":"primary"}]);
    }
    Ok((f, spec))
}

#[test]
fn native_scalar_text_guards_accept_only_independent_matching_context() -> Result<(), Error> {
    let (f, spec) = native_fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let raw = serde_json::to_vec(&json!({"class_uid":3002,"activity_id":activity}))?;
        let mut good = context(activity);
        good["event"]["ecspect"]["authentication"]["source_family"] = json!("primary");
        let bytes = serde_json::to_vec(&good)?;
        let result = plan.project(&raw, &bytes)?;
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{activity}: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, good);
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
        for value in [
            json!("legacy"),
            Value::Null,
            json!(true),
            json!(["primary"]),
        ] {
            let mut bad = good.clone();
            bad["event"]["ecspect"]["authentication"]["source_family"] = value;
            let bytes = serde_json::to_vec(&bad)?;
            let result = plan.project(&raw, &bytes)?;
            assert!(result.candidate.is_none());
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                "context_requirement"
            );
            assert_eq!(result.original, raw);
            assert_eq!(result.context, bytes);
        }
        assert!(
            plan.project(&raw, &serde_json::to_vec(&context(activity))?)?
                .candidate
                .is_none()
        );
    }
    Ok(())
}

#[test]
fn native_guard_admission_preserves_ecs_authority_shape_and_lifecycle() -> Result<(), Error> {
    let (f, spec) = native_fixture()?;
    f.compile(&spec)?;
    for path in ["message", "event.ecspect.authentication.missing"] {
        let mut invalid = spec.clone();
        invalid["routes"][0]["context"][0]["path"] = json!(path);
        assert!(f.compile(&invalid).is_err(), "{path}");
    }
    let profile = f.0.join("catalogue/flags.ncl");
    let original = ecspect_core::evaluate(&profile, None)?;
    let mut array = original.clone();
    array["schema"]["fields"][KEY]["cardinality"] = json!("array");
    fs::write(&profile, nickel(&array)?)?;
    assert!(f.compile(&spec).is_err());
    let mut conditional = original.clone();
    let field = conditional["schema"]["fields"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture schema fields missing".into()))?
        .remove(KEY)
        .ok_or_else(|| Error::Invalid("fixture native field missing".into()))?;
    conditional["schema"]["when_present"] = json!({"user.name":{"fields":{KEY:field}}});
    fs::write(&profile, nickel(&conditional)?)?;
    assert!(f.compile(&spec).is_err());
    fs::write(&profile, nickel(&original)?)?;
    let object_path = f.0.join("catalogue/object.ncl");
    let mut object = ecspect_core::evaluate(&object_path, None)?;
    object["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture fields missing".into()))?
        .iter_mut()
        .find(|f| f["path"] == KEY)
        .ok_or_else(|| Error::Invalid("fixture native field missing".into()))?["deprecated"] =
        json!(true);
    fs::write(object_path, nickel(&object)?)?;
    assert!(f.compile(&spec).is_err());
    Ok(())
}
