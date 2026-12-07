//! Native ECS numeric admission, independently of an OCSF projection.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    validation::{Selection, ValidationPlan},
};
use serde_json::json;
use std::{env, path::PathBuf};

#[test]
fn process_exit_code_obeys_the_exact_scalar_ecs_long_domain() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_PROCESS_EXIT_ROOT")
        .map(PathBuf::from)
        .or_else(|| option_env!("CARGO_MANIFEST_DIR").map(|p| PathBuf::from(p).join("../..")))
        .ok_or_else(|| Error::Invalid("explicit catalogue root required".into()))?;
    let activities = [
        "create",
        "terminate",
        "inject",
        "memory_read",
        "memory_write",
        "handle_open",
        "token_manipulate",
        "user_id_change",
    ];
    let selections = activities
        .iter()
        .map(|activity| {
            serde_json::from_value::<Selection>(json!({
                "kind":"event", "definition":"events/endpoint/process",
                "activity":activity, "profiles":[]
            }))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let plans = ValidationPlan::compile_many(&Catalogue::load(&root)?, &selections)?;
    // These are numeric-domain expectations, not producer-semantic assertions.
    // In particular this test does not authorize a projection on nontermination.
    let cases = [
        (None, true),
        (Some("0"), true),
        (Some("137"), true),
        (Some("-1"), true),
        (Some("9007199254740993"), true),
        (Some("9223372036854775807"), true),
        (Some("-9223372036854775808"), true),
        (Some("1e3"), true),
        (Some("137.0"), true),
        (Some("9223372036854775808"), false),
        (Some("-9223372036854775809"), false),
        (Some("9223372036854775807.1"), false),
        (Some("1.5"), false),
        (Some("null"), false),
        (Some("\"137\""), false),
        (Some("true"), false),
        (Some("[]"), false),
        (Some("[137]"), false),
        (Some("{}"), false),
    ];
    let mut mismatches = Vec::new();
    for (activity, plan) in activities.iter().zip(plans) {
        for (value, expected) in cases {
            let field = value
                .map(|value| format!(",\"exit_code\":{value}"))
                .unwrap_or_default();
            let raw = format!(
                r#"{{"@timestamp":"2026-11-24T10:00:00Z","event":{{"kind":"event","category":["process"],"dataset":"qualification.process_exit"}},"ecspect":{{"class":"process","activity":"{activity}"}},"process":{{"entity_id":"independent-process","pid":42{field}}}}}"#
            );
            let report = plan.validate_raw(raw.as_bytes())?;
            if report.structure_valid() != expected {
                mismatches.push(json!({"activity":activity,"value":value,
                    "expected":expected,"report":serde_json::to_value(report)?}));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "unexpected native admission: {mismatches:?}"
    );
    println!("152 native admission cases checked; producer semantics and conversion are separate");
    Ok(())
}
