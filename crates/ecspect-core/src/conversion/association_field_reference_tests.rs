//! Reference target mode and canonical field-token behavior.
use super::*;
use serde_json::{Value, json};

#[test]
fn reference_targets_preserve_owner_default_and_serialize_field_mode_explicitly()
-> Result<(), Error> {
    let owner = json!({"source_depth":1,"source_field":"uid","target_depth":1,
        "target_field":"parent_ref","referenced_owner":"entity","referenced_field":"id"});
    let parsed: ReferenceWitness = serde_json::from_value(owner.clone())?;
    assert_eq!(parsed.reference_target, ReferenceTarget::Owner);
    assert_eq!(serde_json::to_value(parsed)?, owner);
    let mut field = owner.clone();
    field["reference_target"] = json!("field");
    let parsed: ReferenceWitness = serde_json::from_value(field.clone())?;
    assert_eq!(parsed.reference_target, ReferenceTarget::Field);
    assert_eq!(serde_json::to_value(parsed)?, field);
    for mode in [json!("unknown"), json!(true), Value::Null] {
        let mut invalid = owner.clone();
        invalid["reference_target"] = mode;
        assert!(serde_json::from_value::<ReferenceWitness>(invalid).is_err());
    }
    Ok(())
}

#[test]
fn field_reference_tokens_preserve_canonical_json_pointer_escaping() -> Result<(), Error> {
    let suffix = ReferenceTarget::Field
        .field_suffix("identity/~id")
        .ok_or_else(|| invalid("field suffix missing"))?;
    assert_eq!(suffix, "/identity~1~0id");
    let pointer = "/roots/0/identity~1~0id";
    assert_eq!(reference_owner_pointer(pointer, Some(&suffix))?, "/roots/0");
    assert_eq!(reference_owner_pointer(pointer, None)?, pointer);
    assert!(ReferenceTarget::Owner.field_suffix("id").is_none());
    for pointer in [
        "/roots/0",
        "/roots/0/identity/~id",
        "/roots/0/identity~01~0id",
        "/roots/0/identity~1~0id/",
        "/roots/0/identity~1~0id-extra",
    ] {
        assert!(
            reference_owner_pointer(pointer, Some(&suffix)).is_err(),
            "{pointer}"
        );
    }
    Ok(())
}
