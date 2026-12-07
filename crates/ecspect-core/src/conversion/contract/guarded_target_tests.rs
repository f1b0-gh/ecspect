use super::*;
use serde_json::{Value, json};

fn declaration(operation: &str, mode: Option<Value>) -> Value {
    let mut value = json!({
        "format_version":1,"id":"protocol.test",
        "source":{"version":"1.9.0","nickel_sha256":"a".repeat(64),"class":"dns_activity","class_uid":4003},
        "routes":[{"source_activities":[0,99],"target":{"kind":"record","definition":"records/unclassified"},
            "context":[{"predicate":"text_equals","path":"network.protocol","value":"dns"}]}],
        "rules":[{"operation":operation,"source_field":"app_protocol_name","target_path":"network.protocol",
            "meaning":"Verify the reported protocol against independently supplied context."}]
    });
    if let Some(mode) = mode {
        value["rules"][0]["verify_guarded_target"] = mode;
    }
    value
}

fn parse(value: Value) -> Result<Spec, Error> {
    Ok(serde_json::from_value(value)?)
}

#[test]
fn guarded_target_requires_explicit_mode_and_false_is_not_exported() -> Result<(), Error> {
    for operation in ["identity_string", "lowercase_string"] {
        for mode in [None, Some(json!(false))] {
            let mut spec = parse(declaration(operation, mode))?;
            assert!(spec.check().is_err());
            spec.routes[0].context.clear();
            spec.check()?;
            assert!(
                serde_json::to_value(&spec.rules[0])?
                    .get("verify_guarded_target")
                    .is_none()
            );
        }
    }
    Ok(())
}

#[test]
fn explicit_mode_verifies_original_values_under_both_scalar_guard_predicates() -> Result<(), Error>
{
    for operation in ["identity_string", "lowercase_string"] {
        for guard in [
            json!({"predicate":"text_equals","path":"network.protocol","value":"dns"}),
            json!({"predicate":"nonempty_text","path":"network.protocol"}),
        ] {
            let mut value = declaration(operation, Some(json!(true)));
            value["routes"][0]["context"] = json!([guard.clone()]);
            let spec = parse(value)?;
            spec.check()?;
            assert_eq!(
                serde_json::to_value(&spec.rules[0])?["verify_guarded_target"],
                true
            );
            assert_eq!(serde_json::to_value(&spec.routes[0].context[0])?, guard);
            let mut disabled = declaration(operation, Some(json!(false)));
            disabled["routes"][0]["context"] = json!([guard]);
            assert!(parse(disabled)?.check().is_err());
        }
    }
    Ok(())
}

#[test]
fn verification_mode_cannot_relax_ancestor_or_descendant_ownership() -> Result<(), Error> {
    for guard in [
        json!({"predicate":"text_equals","path":"network","value":"dns"}),
        json!({"predicate":"text_equals","path":"network.protocol.child","value":"dns"}),
    ] {
        let mut value = declaration("lowercase_string", Some(json!(true)));
        value["routes"][0]["context"] = json!([guard]);
        // Decode successfully, then fail the semantic contract (not an unknown key).
        let spec = parse(value)?;
        assert!(spec.check().is_err());
    }
    Ok(())
}

#[test]
fn verification_mode_never_owns_the_independent_state_action() -> Result<(), Error> {
    let mut value = declaration("identity_string", Some(json!(true)));
    value["rules"][0]["target_path"] = json!("event.action");
    value["routes"][0]["source_activities"] = json!([1]);
    value["routes"][0]["target"] = json!({"kind":"state","definition":"states/example"});
    value["routes"][0]["context_action"] = json!("log");
    value["routes"][0]["context"] =
        json!([{"predicate":"text_equals","path":"event.action","value":"log"}]);
    assert!(parse(value)?.check().is_err());
    Ok(())
}

#[test]
fn verification_mode_requires_a_boolean_and_is_rejected_by_other_operations() -> Result<(), Error> {
    parse(declaration("lowercase_string", Some(json!(true))))?.check()?;
    for value in [json!(null), json!("true"), json!(1), json!([]), json!({})] {
        assert!(parse(declaration("lowercase_string", Some(value))).is_err());
    }
    let mut other = declaration("identity_boolean", Some(json!(true)));
    other["rules"][0]["target_object"] = json!("objects/example");
    assert!(parse(other).is_err());
    Ok(())
}
