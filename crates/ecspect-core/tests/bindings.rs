use ecspect_core::{Error, admission::check_binding_declarations};
use serde_json::json;

fn valid() -> (serde_json::Value, serde_json::Value, serde_json::Value) {
    (
        json!({"format_version":1,"ecs_version":"9.5.0",
        "native_object":{"id":"objects/native/user","name":"ecs_user","instantiated_as":"user"},
        "metadata_object":{"id":"objects/extensions/user_metadata","name":"user_metadata","instantiated_as":"user"},
        "approved_native_fields":{"actor":["user.id","user.name"]},
        "bindings":{"actor":{"metadata":"ecspect.actor.user","native_id":"user.id","native_name":"user.name","requires":[["user.id"],["user.name"]]}},
        "metadata_fields":{"ecspect.actor.user.phone_number":"keyword"}}),
        json!({"name":"ecs_user","instantiated_as":"user","roles":["actor"],"identity_fields":{"actor":"user.id"},"ecs_fields":{"actor":["user.id","user.name"]}}),
        json!({"name":"user_metadata","instantiated_as":"user","roles":["actor"],"fields":[{"path":"ecspect.actor.user.phone_number","type":"keyword"}]}),
    )
}

#[test]
fn admits_consistent_nickel_declarations_and_refuses_role_drift() -> Result<(), Error> {
    let (policy, native, metadata) = valid();
    check_binding_declarations(&policy, &native, &metadata)?;
    let mut wrong = native.clone();
    wrong["identity_fields"]["actor"] = json!("user.target.id");
    assert!(check_binding_declarations(&policy, &wrong, &metadata).is_err());
    let mut wrong = metadata.clone();
    wrong["fields"][0]["type"] = json!("long");
    assert!(check_binding_declarations(&policy, &native, &wrong).is_err());
    let mut wrong = policy.clone();
    wrong["approved_native_fields"]["actor"] = json!(["user.invented"]);
    assert!(check_binding_declarations(&wrong, &native, &metadata).is_err());
    Ok(())
}

#[test]
fn refuses_unbound_roles_and_metadata() -> Result<(), Error> {
    let (policy, native, metadata) = valid();
    let mut bad_native = native.clone();
    bad_native["roles"] = json!(["actor", "effective"]);
    assert!(check_binding_declarations(&policy, &bad_native, &metadata).is_err());
    let mut bad = policy.clone();
    bad["bindings"]["actor"]["metadata"] = json!("does.not.exist");
    assert!(check_binding_declarations(&bad, &native, &metadata).is_err());
    Ok(())
}

#[test]
fn identity_admission_preserves_container_and_custom_prerequisites() -> Result<(), Error> {
    let (mut policy, native, metadata) = valid();
    policy["bindings"]["actor"]["requires"] =
        json!([["user"], ["user.ecspect.account.identity_layout"]]);
    check_binding_declarations(&policy, &native, &metadata)
}
