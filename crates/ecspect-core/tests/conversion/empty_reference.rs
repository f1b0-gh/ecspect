//! Reference ancestors retain their identity when optional descendants are empty.
use super::*;

#[test]
fn empty_uid_children_do_not_waive_parent_reference_identity() -> Result<(), Error> {
    let (f, mut spec) = reference_fixture()?;
    spec["rules"][0]["witnesses"] = json!([]);
    let plan = f.compile(&spec)?;
    let mut source: Value = serde_json::from_slice(&source_pair()?)?;
    source["metadata"]["extensions"] = json!([]);
    let mut context = reference_context();
    context["event"]["ecspect"]["source_schema"]["extensions"] = json!([]);
    let bytes = serde_json::to_vec(&context)?;
    let raw = serde_json::to_vec(&source)?;
    let result = plan.project_with_associations(&raw, &bytes, &associations(&raw, &bytes, &[]))?;
    assert_eq!(
        result.candidate.as_deref(),
        std::str::from_utf8(&bytes).ok(),
        "{:?}",
        result.report
    );
    eprintln!("empty children with valid parent identity accepted");
    for identity in [
        None,
        Some(Value::Null),
        Some(json!(42)),
        Some(json!([])),
        Some(json!("")),
    ] {
        let mut malformed = source.clone();
        let parent = malformed["metadata"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("source parent missing".into()))?;
        if let Some(value) = identity {
            parent.insert("version".into(), value);
        } else {
            parent.remove("version");
        }
        let raw = serde_json::to_vec(&malformed)?;
        let result =
            plan.project_with_associations(&raw, &bytes, &associations(&raw, &bytes, &[]))?;
        assert!(
            result.candidate.is_none(),
            "empty child domain waived parent identity: {malformed}"
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
    }
    Ok(())
}
