//! A verified parent reference must not force an unrelated optional text witness.
use super::*;

fn reference_only_fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = reference_fixture()?;
    spec["rules"][0]["witnesses"] = json!([]);
    Ok((f, spec))
}

fn context_without_direct_witness() -> Result<Value, Error> {
    let mut context = reference_context();
    let owners = context["event"]["ecspect"]["source_schema"]["extensions"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture extensions missing".into()))?;
    for owner in owners {
        owner
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture extension missing".into()))?
            .remove("version");
    }
    Ok(context)
}

#[test]
fn reference_only_uid_pairs_preserve_identity_without_an_optional_direct_witness()
-> Result<(), Error> {
    let (f, spec) = reference_only_fixture()?;
    let plan = f.compile(&spec)?;
    let source = source_pair()?;
    let context = context_without_direct_witness()?;
    let bytes = serde_json::to_vec(&context)?;
    let result =
        plan.project_with_associations(&source, &bytes, &associations(&source, &bytes, &[1, 0]))?;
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
    assert_eq!(result.original, source);
    assert_eq!(result.context, bytes);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(
        serde_json::to_value(&result.report)?["object_associations"][0]["verification"]["references"],
        json!([
            {"source":"/metadata/version","reference":"/event/ecspect/source_schema/extensions/1/parent_ref","target":"/event/ecspect/source_schema/version"},
            {"source":"/metadata/version","reference":"/event/ecspect/source_schema/extensions/0/parent_ref","target":"/event/ecspect/source_schema/version"}
        ])
    );
    for mode in [
        "missing_reference",
        "wrong_parent",
        "foreign_uid",
        "stale_context",
    ] {
        let mut target = context.clone();
        match mode {
            "missing_reference" => {
                target["event"]["ecspect"]["source_schema"]["extensions"][0]["parent_ref"] =
                    Value::Null
            }
            "wrong_parent" => {
                target["event"]["ecspect"]["source_schema"]["version"] = json!("other")
            }
            "foreign_uid" => {
                target["event"]["ecspect"]["source_schema"]["extensions"][0]["identifier"] =
                    json!("foreign")
            }
            _ => {}
        }
        let bytes = serde_json::to_vec(&target)?;
        let mut declared = associations(&source, &bytes, &[1, 0]);
        if mode == "stale_context" {
            declared
                .get_mut("extensions")
                .ok_or_else(|| Error::Invalid("association missing".into()))?
                .context_sha256 = "0".repeat(64);
        }
        let refused = plan.project_with_associations(&source, &bytes, &declared)?;
        assert!(refused.candidate.is_none(), "{mode}: {:?}", refused.report);
        assert_eq!(refused.original, source);
        assert_eq!(refused.context, bytes);
    }
    let mut no_evidence = spec.clone();
    no_evidence["rules"][0]["reference_witnesses"] = json!([]);
    assert!(f.compile(&no_evidence).is_err());
    Ok(())
}
