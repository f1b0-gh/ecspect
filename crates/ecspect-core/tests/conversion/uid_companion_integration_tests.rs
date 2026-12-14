use super::*;

fn message_fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = fixture()?;
    spec["rules"][0]["source_field"] = json!("message_context");
    spec["rules"][0]["source_descend"] = json!([]);
    spec["rules"][0]["source_object"] = json!("message_context");
    Ok((f, spec))
}

#[test]
fn message_uid_pair_checks_required_object_alternatives_without_copying_their_facts()
-> Result<(), Error> {
    let (f, spec) = message_fixture()?;
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    for owner in [
        json!({"uid":"conversation-1","uid_numeric":-9007199254740993i64,"service":{"uid":"service-1"}}),
        json!({"uid":"conversation-1","uid_numeric":-9007199254740993i64,"application":{"name":"assistant"}}),
    ] {
        let source =
            serde_json::to_vec(&json!({"class_uid":3002,"activity_id":1,"message_context":owner}))?;
        let result = plan.project(&source, &base)?;
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
        let mut expected = context(1);
        expected["event"]["ecspect"]["schema_test"] =
            json!({"identifier":"conversation-1","numeric_identifier":-9007199254740993i64});
        assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
        assert!(!result.report.complete_source_conversion);
        assert!(
            result
                .report
                .unconverted_source_attributes
                .iter()
                .any(|s| s == "message_context")
        );
    }
    for companion in [
        json!({}),
        json!({"service":{}}),
        json!({"service":null}),
        json!({"service":[]}),
        json!({"service":{"name":1}}),
        json!({"service":{"uid":"svc"},"application":{}}),
    ] {
        let mut owner = companion;
        owner["uid"] = json!("conversation-1");
        owner["uid_numeric"] = json!(42);
        let source =
            serde_json::to_vec(&json!({"class_uid":3002,"activity_id":1,"message_context":owner}))?;
        refusal(&plan, &source, &base, "source_value")?;
    }
    Ok(())
}

#[test]
fn optional_message_context_and_uid_absence_stay_optional_after_companion_validation()
-> Result<(), Error> {
    let (f, spec) = message_fixture()?;
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&context(1))?;
    for source in [
        json!({"class_uid":3002,"activity_id":1}),
        json!({"class_uid":3002,"activity_id":1,"message_context":{"service":{"name":"only-service"}}}),
    ] {
        let bytes = serde_json::to_vec(&source)?;
        let result = plan.project(&bytes, &base)?;
        assert_eq!(result.candidate.as_deref(), std::str::from_utf8(&base).ok());
    }
    let source = serde_json::to_vec(
        &json!({"class_uid":3002,"activity_id":1,"message_context":{"service":{"uid":"svc"},"uid_numeric":42}}),
    )?;
    refusal(&plan, &source, &base, "source_value")?;
    Ok(())
}
