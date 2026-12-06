//! Literal expectations are supplied separately from the maintained bindings.
use super::*;

pub(super) fn load() -> Result<Vec<Value>, Error> {
    let path = env::var_os("ECSPECT_TIMEZONE_CASES")
        .ok_or_else(|| Error::Invalid("timezone cases required".into()))?;
    let document: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(document["format_version"], 1);
    assert_eq!(document["accepted_per_route"], 12);
    assert_eq!(document["refused_per_route"], 18);
    let cases = document["cases"]
        .as_array()
        .ok_or_else(|| Error::Invalid("timezone cases must be an array".into()))?;
    assert_eq!(cases.len(), 30);
    let mut names = std::collections::BTreeSet::new();
    for case in cases {
        let name = case["name"]
            .as_str()
            .ok_or_else(|| Error::Invalid("timezone case name required".into()))?;
        assert!(name.starts_with("tz_") && names.insert(name));
        assert!(case.get("refusal").is_some() != case.get("expected_set").is_some());
    }
    assert_eq!(
        cases.iter().filter(|c| c.get("refusal").is_some()).count(),
        18
    );
    Ok(cases.clone())
}

fn set(document: &mut Value, fields: &Value) -> Result<(), Error> {
    for (path, value) in fields
        .as_object()
        .ok_or_else(|| Error::Invalid("timezone edits must be an object".into()))?
    {
        let (object, key) = match path.as_str() {
            "@timestamp" => (document.as_object_mut(), "@timestamp"),
            "event.timezone" => (
                document.get_mut("event").and_then(Value::as_object_mut),
                "timezone",
            ),
            _ => return Err(Error::Invalid("unsupported timezone fixture edit".into())),
        };
        object
            .ok_or_else(|| Error::Invalid("timezone fixture parent must be an object".into()))?
            .insert(key.into(), value.clone());
    }
    Ok(())
}

pub(super) fn extend(
    plan: &ConversionPlan,
    base: &Value,
    uid: u64,
    activity: u64,
    cases: &[Value],
    witnesses: &mut Vec<Value>,
    refusals: &mut Vec<Value>,
) -> Result<(), Error> {
    assert!(base["event"].get("timezone").is_none());
    for case in cases {
        let name = case["name"]
            .as_str()
            .ok_or_else(|| Error::Invalid("timezone case name required".into()))?;
        let fields = case["fields"]
            .as_str()
            .ok_or_else(|| Error::Invalid("raw timezone fields required".into()))?;
        let source = format!(
            r#"{{"class_uid":{uid},"activity_id":{activity},{fields},"message":"not normalized","provider_extra":true}}"#
        );
        let mut context = base.clone();
        if let Some(remove) = case.get("context_remove") {
            for path in remove
                .as_array()
                .ok_or_else(|| Error::Invalid("timezone removals must be an array".into()))?
            {
                assert_eq!(path, "@timestamp");
                assert!(
                    context
                        .as_object_mut()
                        .ok_or_else(|| Error::Invalid("timezone context object required".into()))?
                        .remove("@timestamp")
                        .is_some()
                );
            }
        }
        if let Some(fields) = case.get("context_set") {
            set(&mut context, fields)?;
        }
        let bytes = serde_json::to_vec(&context)?;
        if let Some(reason) = case.get("refusal") {
            let reason = reason
                .as_str()
                .ok_or_else(|| Error::Invalid("timezone refusal required".into()))?;
            refuse(plan, &source, &bytes, reason)?;
            refusals
                .push(json!({"case":name,"source_json":source,"context":context,"reason":reason}));
            continue;
        }
        let mut expected = context.clone();
        set(&mut expected, &case["expected_set"])?;
        let result = plan.project(source.as_bytes(), &bytes)?;
        let output = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{name}: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(output)?, expected, "{name}");
        assert_eq!(result.original, source.as_bytes());
        assert_eq!(result.context, bytes);
        assert!(result.report.refusal.is_none());
        assert!(!result.report.complete_source_conversion);
        assert_eq!(result.report.unconverted_source_attributes, ["message"]);
        assert_eq!(result.report.unrecognized_source_key_count, 1);
        assert_eq!(
            plan.project(source.as_bytes(), output.as_bytes())?
                .candidate
                .as_deref(),
            Some(output)
        );
        witnesses.push(json!({"case":name,"source_json":source,"context":context,"expected":expected,
                              "candidate":output,"candidate_sha256":result.report.candidate_sha256}));
    }
    Ok(())
}
