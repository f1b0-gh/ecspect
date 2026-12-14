use super::*;

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut schema: Value = ecspect_core::evaluate(&f.0.join("catalogue/auth.ncl"), None)?;
    schema["schema"]["fields"]["http.request.method"] =
        json!({"cardinality":"scalar","allowed_values":["GET","POST"]});
    schema["schema"]["fields"]["network.protocol"] = json!({"cardinality":"scalar"});
    schema["schema"]["fields"]["process.pid"] = json!({"cardinality":"scalar"});
    fs::write(f.0.join("catalogue/auth.ncl"), nickel(&schema)?)?;
    let mut spec = f.spec()?;
    spec["routes"][0]["context"] = json!([
        {"predicate":"text_equals","path":"http.request.method","value":"GET"},
        {"predicate":"nonempty_text","path":"network.protocol"}
    ]);
    Ok((f, spec))
}
#[test]
fn route_context_requires_independent_scalar_text_without_inventing_it() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let source = br#"{"class_uid":3002,"activity_id":1}"#;
    let mut good = context(1);
    good["http"]["request"]["method"] = json!("GET");
    good["network"]["protocol"] = json!("http");
    let bytes = serde_json::to_vec(&good)?;
    let result = plan.project(source, &bytes)?;
    let candidate = result.candidate.ok_or_else(|| {
        Error::Invalid(format!(
            "missing valid guarded candidate: {:?}",
            result.report
        ))
    })?;
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, good);
    for path in ["method", "protocol"] {
        for value in [
            Value::Null,
            json!("POST"),
            json!(""),
            json!("  "),
            json!(["GET"]),
            json!({"value":"GET"}),
            json!(42),
        ] {
            if path == "protocol" && value == "POST" {
                continue;
            }
            let mut bad = good.clone();
            if path == "method" {
                bad["http"]["request"]["method"] = value;
            } else {
                bad["network"]["protocol"] = value;
            }
            let bytes = serde_json::to_vec(&bad)?;
            let result = plan.project(source, &bytes)?;
            assert!(result.candidate.is_none(), "{path}");
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                "context_requirement"
            );
        }
    }
    let absent = serde_json::to_vec(&context(1))?;
    let result = plan.project(source, &absent)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "context_requirement"
    );
    // Guards belong to their route, not to every activity of the source class.
    let bytes = serde_json::to_vec(&context(2))?;
    assert!(
        plan.project(br#"{"class_uid":3002,"activity_id":2}"#, &bytes)?
            .candidate
            .is_some()
    );
    Ok(())
}
#[test]
fn route_context_rejects_uncovered_numeric_or_inadmissible_conditions() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for guard in [
        json!({"predicate":"text_equals","path":"http.request.method","value":"DELETE"}),
        json!({"predicate":"nonempty_text","path":"process.pid"}),
        json!({"predicate":"nonempty_text","path":"file.name"}),
        json!({"predicate":"nonempty_text","path":"event.ecspect.authentication.is_new_logon"}),
        json!({"predicate":"text_equals","path":"http.request.method","value":""}),
        json!({"predicate":"text_equals","path":"http.request.method","value":"a\nb"}),
        json!({"predicate":"nonempty_text","path":"http..method"}),
    ] {
        let mut bad = spec.clone();
        bad["routes"][0]["context"] = json!([guard]);
        assert!(f.compile(&bad).is_err());
    }
    let mut duplicate = spec.clone();
    let guard = spec["routes"][0]["context"][0].clone();
    duplicate["routes"][0]["context"] = json!([guard, guard]);
    assert!(f.compile(&duplicate).is_err());
    let mut excessive = spec.clone();
    excessive["routes"][0]["context"] = json!(
        (0..17)
            .map(|i| json!({"predicate":"nonempty_text","path":format!("event.field_{i}")}))
            .collect::<Vec<_>>()
    );
    assert!(f.compile(&excessive).is_err());
    Ok(())
}

#[test]
fn route_context_cannot_contradict_state_action_or_overlap_projection() -> Result<(), Error> {
    let (f, mut spec) = super::byte_count::state_fixture("inventory_info", 5001, &[1, 2])?;
    spec["routes"][0]["context"] =
        json!([{"predicate":"text_equals","path":"event.action","value":"collect"}]);
    assert!(
        f.compile(&spec).is_err(),
        "mutually exclusive independent context guards accepted"
    );
    spec["routes"][0]["context"][0]["value"] = json!("log");
    f.compile(&spec)?;
    for path in [
        "event",
        "event.ecspect.original.size",
        "event.ecspect.original.size.child",
    ] {
        spec["routes"][0]["context"] = json!([{"predicate":"nonempty_text","path":path}]);
        let error = f
            .compile(&spec)
            .err()
            .ok_or_else(|| Error::Invalid("overlapping context accepted".into()))?;
        assert!(error.to_string().contains("independent context"), "{error}");
    }
    Ok(())
}

#[path = "native_context_guards.rs"]
mod native;
