//! The branch generator actually consumed by the CSV/JSON export preserves text types.
use super::*;

#[test]
fn text_export_retains_declared_target_type_and_presence() -> Result<(), Error> {
    for kind in [None, Some("keyword"), Some("wildcard")] {
        let mut value = json!({"source_field":"risk_details", "target_path":"event.ecspect.risk.description",
            "target_object":"objects/risk", "meaning":"Preserve the explanation exactly."});
        if let Some(kind) = kind {
            value["target_kind"] = json!(kind);
        }
        let rule: crate::conversion::StringRule = serde_json::from_value(value)?;
        for required in [false, true] {
            let branches = scalar_text_branches(&rule, required, false);
            assert_eq!(branches.len(), 1);
            assert_eq!(
                (branches[0].0, branches[0].1, branches[0].2),
                (
                    "risk_details",
                    "event.ecspect.risk.description",
                    kind.unwrap_or("keyword")
                )
            );
            assert_eq!(
                branches[0].3,
                Some(json!({"field":"risk_details","type":"string",
                "missing":"absent_unless_required","required":required,"null":"refused","empty":"preserved",
                "transformation":"none","target_equivalence":"exact_text"}))
            );
        }
    }
    Ok(())
}

#[test]
fn text_export_keeps_lowercase_distinct_from_exact_copy_for_both_types() -> Result<(), Error> {
    for kind in ["keyword", "wildcard"] {
        let rule: crate::conversion::StringRule = serde_json::from_value(json!({
            "source_field":"name", "target_path":"event.ecspect.name", "target_kind":kind,
            "target_object":"objects/name", "meaning":"Explicit Unicode lowercase."}))?;
        let branches = scalar_text_branches(&rule, true, true);
        assert_eq!(branches[0].2, kind);
        assert_eq!(
            branches[0].3,
            Some(json!({"field":"name","type":"string",
            "missing":"absent_unless_required","required":true,"null":"refused","empty":"preserved",
            "transformation":"unicode_default_lowercase","target_equivalence":"exact_lowercase_result",
            "trim":false,"case_folding":false,"reversible":false,"expansion":"bounded_before_allocation",
            "unicode_tables":"pinned_rust_toolchain"}))
        );
    }
    Ok(())
}
