//! Field pointers must be explicit and preserve typed selected-owner identity.
use super::*;

#[test]
fn uid_field_reference_preserves_exact_pairs_and_refuses_wrong_pointer_kinds() -> Result<(), Error>
{
    let (f, mut spec) = reference_fixture()?;
    spec["rules"][0]["witnesses"] = json!([]);
    let raw = source_pair()?;
    let owner_context = reference_context();
    let owner_bytes = serde_json::to_vec(&owner_context)?;
    let owner_plan = f.compile(&spec)?;
    let owner_result = owner_plan.project_with_associations(
        &raw,
        &owner_bytes,
        &associations(&raw, &owner_bytes, &[1, 0]),
    )?;
    assert!(
        owner_result.candidate.is_some(),
        "{:?}",
        owner_result.report
    );
    assert_eq!(owner_result.original, raw);
    assert_eq!(owner_result.context, owner_bytes);
    eprintln!("owner-reference positive control passed");

    spec["rules"][0]["reference_witnesses"][0]["reference_target"] = json!("field");
    let plan = f
        .compile(&spec)
        .map_err(|error| Error::Invalid(format!("field-pointer admission: {error}")))?;
    let mut context = owner_context.clone();
    for owner in context["event"]["ecspect"]["source_schema"]["extensions"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture extensions missing".into()))?
    {
        owner["parent_ref"] = json!("/event/ecspect/source_schema/version");
    }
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
    assert_eq!(
        serde_json::to_value(&result.report)?["object_associations"][0]["verification"]["references"],
        json!([
            {"source":"/metadata/version","reference":"/event/ecspect/source_schema/extensions/1/parent_ref","target":"/event/ecspect/source_schema/version"},
            {"source":"/metadata/version","reference":"/event/ecspect/source_schema/extensions/0/parent_ref","target":"/event/ecspect/source_schema/version"}
        ])
    );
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
    // Default owner mode must not silently reinterpret a pointer to a field.
    assert!(
        owner_plan
            .project_with_associations(&raw, &bytes, &associations(&raw, &bytes, &[1, 0]))?
            .candidate
            .is_none()
    );
    // Conversely, field mode must not accept the containing object pointer.
    assert!(
        plan.project_with_associations(
            &raw,
            &owner_bytes,
            &associations(&raw, &owner_bytes, &[1, 0])
        )?
        .candidate
        .is_none()
    );
    for case in ["wrong_leaf", "noncanonical", "wrong_parent", "stale"] {
        let mut target = context.clone();
        match case {
            "wrong_leaf" => {
                target["event"]["ecspect"]["source_schema"]["extensions"][0]["parent_ref"] =
                    json!("/event/ecspect/source_schema/other")
            }
            "noncanonical" => {
                target["event"]["ecspect"]["source_schema"]["extensions"][0]["parent_ref"] =
                    json!("/event/ecspect/source_schema/version/")
            }
            "wrong_parent" => {
                target["event"]["ecspect"]["source_schema"]["version"] = json!("foreign")
            }
            _ => {}
        }
        let bytes = serde_json::to_vec(&target)?;
        let mut declared = associations(&raw, &bytes, &[1, 0]);
        if case == "stale" {
            declared
                .get_mut("extensions")
                .ok_or_else(|| Error::Invalid("association missing".into()))?
                .context_sha256 = "0".repeat(64);
        }
        let result = plan.project_with_associations(&raw, &bytes, &declared)?;
        assert!(result.candidate.is_none(), "{case}: {:?}", result.report);
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
    }
    for invalid in [json!("unknown"), json!(true)] {
        let mut bad = spec.clone();
        bad["rules"][0]["reference_witnesses"][0]["reference_target"] = invalid;
        assert!(f.compile(&bad).is_err());
    }
    Ok(())
}
