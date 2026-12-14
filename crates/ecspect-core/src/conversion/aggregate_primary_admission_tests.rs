use super::*;
use serde_json::json;

#[test]
fn primary_time_guard_requires_reviewed_scalar_pairs() -> Result<(), Error> {
    let original = json!({
        "count":{"type":"integer_t"},
        "time":{"type":"timestamp_t","requirement":"required","description":"Primary source time","caption":"Event Time"},
        "time_dt":{"type":"datetime_t","profiles":["datetime"],"description":"Primary source time","caption":"Event Time"},
        "start_time":{"type":"timestamp_t","description":"Aggregate start","caption":"Start Time"},
        "start_time_dt":{"type":"datetime_t","profiles":["datetime"],"description":"Aggregate start","caption":"Start Time"}
    });
    let attrs = original
        .as_object()
        .ok_or_else(|| invalid("test attributes"))?;
    assert!(condition(Some(TemporalCondition::Aggregate), attrs).is_ok());
    for (field, key, value) in [
        ("time", "type", json!("string_t")),
        ("time", "requirement", json!("optional")),
        ("time", "is_array", json!(true)),
        ("time_dt", "profiles", json!([])),
        ("time_dt", "description", json!("Collection time")),
        ("start_time_dt", "type", json!("string_t")),
    ] {
        let mut changed = original.clone();
        changed[field][key] = value;
        let attrs = changed
            .as_object()
            .ok_or_else(|| invalid("test attributes"))?;
        assert!(
            condition(Some(TemporalCondition::Aggregate), attrs).is_err(),
            "admitted invalid {field}.{key}"
        );
        assert!(condition(None, attrs).is_ok());
    }
    for field in ["time", "time_dt", "start_time", "start_time_dt"] {
        let mut attrs = attrs.clone();
        attrs.remove(field);
        assert!(
            condition(Some(TemporalCondition::Aggregate), &attrs).is_err(),
            "missing {field}"
        );
    }
    Ok(())
}
