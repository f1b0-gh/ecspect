//! Primitive mechanics; maintained native selections and array associations are separate gates.
use super::*;

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let fields = json!({"event.ecspect.schema_test":{"cardinality":"scalar","fields":{
        "identifier":{"cardinality":"scalar"},"numeric_identifier":{"cardinality":"scalar"},
        "version":{"cardinality":"scalar"}
    }}});
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"schema_test","instantiated_as":"schema_test","roles":["target"],
            "fields":[
                {"path":"event.ecspect.schema_test.identifier","type":"keyword"},
                {"path":"event.ecspect.schema_test.numeric_identifier","type":"long"},
                {"path":"event.ecspect.schema_test.version","type":"keyword"}
            ]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"schema_test","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},
            "schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    let mut spec = f.spec()?;
    spec["id"] = json!("ocsf.authentication.extension_uid_pair");
    spec["rules"] = json!([{
        "operation":"singleton_uid_pair","source_field":"metadata","source_descend":["extension"],
        "source_object":"extension","target_path":"event.ecspect.schema_test.identifier",
        "target_numeric_path":"event.ecspect.schema_test.numeric_identifier",
        "target_object":"objects/flags",
        "meaning":"Preserve the producer-reported UID and signed numeric companion independently; no decimal equivalence asserted."
    }]);
    Ok((f, spec))
}
fn raw(activity: u64, owner: Value) -> Value {
    json!({"class_uid":3002,"activity_id":activity,"metadata":{
        "version":"1.9.0","product":{"name":"fixture"},"extension":owner
    }})
}
fn refusal(plan: &ConversionPlan, input: &[u8], base: &[u8], reason: &str) -> Result<(), Error> {
    let result = plan.project(input, base)?;
    assert!(result.candidate.is_none(), "{:?}", result.report);
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, input);
    assert_eq!(result.context, base);
    Ok(())
}

#[test]
fn uid_pairs_preserve_signed_limits_text_and_original_number_tokens() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        for number in [
            "-9223372036854775808",
            "9223372036854775807",
            "9007199254740993",
            "-9007199254740993",
            "-1",
            "0",
            "1e3",
            "-0",
        ] {
            let source = format!(
                r#"{{"class_uid":3002,"activity_id":{activity},"metadata":{{"version":"1.9.0","extension":{{"version":"1","uid":"000x-é","uid_numeric":{number}}}}}}}"#
            );
            let base = serde_json::to_vec(&context(activity))?;
            let result = plan.project(source.as_bytes(), &base)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            let mut expected = context(activity);
            expected["event"]["ecspect"]["schema_test"] = json!({"identifier":"000x-é","numeric_identifier":serde_json::from_str::<Value>(number)?});
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert!(candidate.contains(&format!("\"numeric_identifier\":{number}")));
            assert_eq!(result.original, source.as_bytes());
            assert!(!result.report.complete_source_conversion);
            assert!(
                result
                    .report
                    .unconverted_source_attributes
                    .iter()
                    .any(|v| v == "metadata")
            );
            assert_eq!(
                plan.project(source.as_bytes(), candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
        }
    }
    Ok(())
}

#[test]
fn uid_pair_absence_does_not_create_a_value_or_require_an_optional_uid() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    for source in [
        json!({"class_uid":3002,"activity_id":1,"metadata":{"version":"1.9.0"}}),
        raw(1, json!({"version":"","name":"only-name"})),
    ] {
        let bytes = serde_json::to_vec(&source)?;
        let result = plan.project(&bytes, &base)?;
        assert_eq!(result.candidate.as_deref(), std::str::from_utf8(&base).ok());
    }
    for uid in ["", " ", "00042", "resource:host"] {
        let bytes = serde_json::to_vec(&raw(1, json!({"uid":uid,"version":""})))?;
        let result = plan.project(&bytes, &base)?;
        let value = serde_json::from_str::<Value>(
            result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?,
        )?;
        assert_eq!(
            value["event"]["ecspect"]["schema_test"],
            json!({"identifier":uid})
        );
    }
    Ok(())
}

#[test]
fn uid_pair_wrong_types_missing_companions_and_owner_requirements_refuse() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    for numeric in [
        "null",
        "true",
        "1.5",
        "9223372036854775808",
        "-9223372036854775809",
        "\"12\"",
        "[]",
        "{}",
    ] {
        let bytes = format!(
            r#"{{"class_uid":3002,"activity_id":1,"metadata":{{"extension":{{"uid":"x","version":"1","uid_numeric":{numeric}}}}}}}"#
        );
        refusal(&plan, bytes.as_bytes(), &base, "source_value")?;
    }
    for owner in [
        json!({"uid_numeric":12,"version":"1"}),
        json!({"uid":null,"uid_numeric":12,"version":"1"}),
        json!({"uid":"x","uid_numeric":12}),
        json!({"uid":"x","version":null}),
        json!({"version":"1"}),
        json!([]),
        json!(null),
        json!([{"uid":"x","version":"1"}]),
    ] {
        refusal(
            &plan,
            &serde_json::to_vec(&raw(1, owner))?,
            &base,
            "source_value",
        )?;
    }
    Ok(())
}

#[test]
fn uid_pair_existing_facts_require_the_independently_matching_text_uid() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let input = serde_json::to_vec(&raw(
        1,
        json!({"uid":"000x","uid_numeric":-42,"version":"1"}),
    ))?;
    for owner in [
        json!({"identifier":"000x","version":"1"}),
        json!({"numeric_identifier":-42}),
        json!({}),
    ] {
        let mut base = context(1);
        base["event"]["ecspect"]["schema_test"] = owner;
        let bytes = serde_json::to_vec(&base)?;
        let result = plan.project(&input, &bytes)?;
        assert!(result.candidate.is_some(), "{:?}", result.report);
    }
    for (owner, reason) in [
        (json!({"identifier":"other"}), "target_conflict"),
        (json!({"numeric_identifier":-43}), "target_conflict"),
        (json!({"version":"1"}), "context_requirement"),
        (
            json!({"numeric_identifier":-42,"version":"1"}),
            "context_requirement",
        ),
        (
            json!({"identifier":"other","version":"1"}),
            "target_conflict",
        ),
    ] {
        let mut base = context(1);
        base["event"]["ecspect"]["schema_test"] = owner;
        refusal(&plan, &input, &serde_json::to_vec(&base)?, reason)?;
    }
    let mut base = context(1);
    base["event"]["ecspect"]["schema_test"] = json!({"numeric_identifier":-42});
    refusal(
        &plan,
        &serde_json::to_vec(&raw(1, json!({"uid":"000x","version":"1"})))?,
        &serde_json::to_vec(&base)?,
        "target_without_source",
    )?;
    Ok(())
}

#[test]
fn uid_pair_admission_rejects_arrays_overlaps_and_wrong_typed_destinations() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for (key, value) in [
        ("source_descend", json!(["extensions"])),
        ("source_object", json!("service")),
        (
            "target_numeric_path",
            json!("event.ecspect.schema_test.identifier"),
        ),
        (
            "target_numeric_path",
            json!("event.ecspect.schema_test.version"),
        ),
        (
            "target_numeric_path",
            json!("event.ecspect.foreign.numeric_identifier"),
        ),
    ] {
        let mut bad = spec.clone();
        bad["rules"][0][key] = value;
        assert!(f.compile(&bad).is_err(), "{key}");
    }
    for path in ["catalogue/flags.ncl", "catalogue/raw.ncl"] {
        let original = fs::read_to_string(f.0.join(path))?;
        fs::write(
            f.0.join(path),
            original.replacen("\"cardinality\"=\"scalar\"", "\"cardinality\"=\"array\"", 1),
        )?;
        assert!(f.compile(&spec).is_err());
        fs::write(f.0.join(path), original)?;
    }
    Ok(())
}

#[test]
fn uid_pair_late_native_validation_failure_never_exposes_either_write() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let path = f.0.join("catalogue/flags.ncl");
    let original = fs::read_to_string(&path)?;
    fs::write(
        path,
        original.replace(
            "\"numeric_identifier\"={\"cardinality\"=\"scalar\"}",
            "\"numeric_identifier\"={\"cardinality\"=\"scalar\",\"minimum\"=0}",
        ),
    )?;
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    refusal(
        &plan,
        &serde_json::to_vec(&raw(1, json!({"uid":"x","uid_numeric":-1,"version":"1"})))?,
        &base,
        "target_invalid",
    )?;
    Ok(())
}

#[path = "uid_companion_integration_tests.rs"]
mod companions;
