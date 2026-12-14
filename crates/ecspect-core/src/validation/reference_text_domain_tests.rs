use crate::{Error, validation::SchemaCompiler};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn primitive_text_references_admit_either_without_relaxing_direct_projection() -> Result<(), Error>
{
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    // Native scalar fields already admit either a scalar or an array. The
    // explicit scalar_or_array spelling is reserved for object schemas.
    for cardinality in ["scalar", "native", "array"] {
        let plan = compiler.compile(serde_json::from_value(json!({"format_version":1,
        "fields":{"url":{"cardinality":"array","fields":{
            "full":{"cardinality":cardinality},"port":{"cardinality":"scalar"}
        }}}}))?)?;
        assert_eq!(
            plan.reference_text_value("url.full"),
            Some(cardinality != "array")
        );
        assert_eq!(
            plan.occurrence_scalar("url.full", true),
            Some(cardinality == "scalar")
        );
        assert_eq!(plan.reference_text_value("url.port"), Some(false));
        assert_eq!(plan.reference_text_value("url.original"), None);
    }
    assert!(
        compiler
            .compile(serde_json::from_value(json!({"format_version":1,
            "fields":{"url":{"cardinality":"array","fields":{
                "full":{"cardinality":"scalar_or_array"}
            }}}}))?)
            .is_err()
    );
    Ok(())
}

#[test]
fn integer_owner_domain_admission_rejects_float_text_boolean_and_array_leaves() -> Result<(), Error>
{
    use super::OwnerValueKind;
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for cardinality in ["scalar", "native", "array"] {
        let plan = compiler.compile(serde_json::from_value(json!({"format_version":1,
        "fields":{
            "event":{"cardinality":"array","fields":{
                "duration":{"cardinality":cardinality},
                "risk_score":{"cardinality":"scalar"},
                "action":{"cardinality":"scalar"}}},
            "process":{"cardinality":"scalar","fields":{
                "interactive":{"cardinality":"scalar"}}}
        }}))?)?;
        assert_eq!(
            plan.reference_owner_value("event", "duration", None, OwnerValueKind::Integer),
            Some(cardinality != "array")
        );
        for field in ["risk_score", "action"] {
            assert_eq!(
                plan.reference_owner_value("event", field, None, OwnerValueKind::Integer),
                Some(false)
            );
        }
        assert_eq!(
            plan.reference_owner_value("process", "interactive", None, OwnerValueKind::Integer),
            Some(false)
        );
        assert_eq!(
            plan.reference_owner_value("event", "missing", None, OwnerValueKind::Integer),
            None
        );
    }
    Ok(())
}
