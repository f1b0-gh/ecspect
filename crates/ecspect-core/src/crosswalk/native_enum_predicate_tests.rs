//! Predicates used by the CSV exporter must not classify a known zero as unmapped.
use super::*;

fn scalar() -> Result<crate::conversion::EnumerationRule, Error> {
    Ok(serde_json::from_value(json!({
        "source_field":"risk_level_id", "source_label_field":"risk_level",
        "target_path":"event.ecspect.risk.level", "target_label_path":"event.ecspect.risk.label",
        "target_unmapped_path":"event.ecspect.risk.code", "target_object":"objects/risk",
        "known_values":[{"source_id":0,"target_value":"info"},{"source_id":1,"target_value":"low"}],
        "meaning":"Preserve source risk levels; Info is a known zero."
    }))?)
}

fn fallback(branches: &[EnumBranch<'_>]) -> Result<Value, Error> {
    branches
        .iter()
        .find(|b| b.2 == "long")
        .and_then(|b| b.3.as_ref())
        .map(|p| p["in"].clone())
        .ok_or_else(|| invalid("missing exported fallback predicate"))
}

#[test]
fn scalar_known_zero_is_not_exported_as_unmapped() -> Result<(), Error> {
    let r = scalar()?;
    let branches = scalar_enum_branches(&r, true);
    assert_eq!(
        branches[0].3.as_ref().map(|p| p["in"].clone()),
        Some(json!([0, 1]))
    );
    assert_eq!(fallback(&branches)?, json!([99]));
    Ok(())
}

#[test]
fn scalar_unknown_zero_keeps_fallback_unless_native_detail_defines_it() -> Result<(), Error> {
    let mut r = scalar()?;
    r.known_values.remove(0);
    assert_eq!(fallback(&scalar_enum_branches(&r, false))?, json!([0, 99]));
    r.native_detail = Some(serde_json::from_value(json!({
        "target_path":"event.ecspect.risk.detail",
        "known_values":[{"source_id":0,"target_value":"info"}]
    }))?);
    let branches = scalar_enum_branches(&r, false);
    assert_eq!(fallback(&branches)?, json!([99]));
    assert_eq!(
        branches[3].3.as_ref().map(|p| p["in"].clone()),
        Some(json!([0]))
    );
    Ok(())
}

#[test]
fn object_known_and_unknown_zero_export_distinct_fallback_predicates() -> Result<(), Error> {
    let scalar = scalar()?;
    let mut r: crate::conversion::ObjectEnumerationRule = serde_json::from_value(json!({
        "association_id":"user_risk", "source_field":"user", "source_descend":[],
        "source_object":"user", "source_id_field":"risk_level_id", "source_label_field":"risk_level",
        "target_path":scalar.target_path,"target_label_path":scalar.target_label_path,
        "target_unmapped_path":scalar.target_unmapped_path,"target_object":scalar.target_object,
        "known_values":scalar.known_values, "require_other_label":true,
        "target_validation":"supplied_context", "witnesses":[{
            "source_depth":0,"source_field":"uid","target_depth":0,"target_field":"uid"
        }], "meaning":scalar.meaning
    }))?;
    let paths = [r.source_path("risk_level_id"), r.source_path("risk_level")];
    let attrs = json!({"risk_level":{"requirement":"optional"}});
    let branches = object_enum_branches(&r, &paths, &attrs);
    assert_eq!(branches[0].0, "user.risk_level_id");
    assert_eq!(fallback(&branches)?, json!([99]));
    r.known_values.remove(0);
    assert_eq!(
        fallback(&object_enum_branches(&r, &paths, &attrs))?,
        json!([0, 99])
    );
    Ok(())
}
