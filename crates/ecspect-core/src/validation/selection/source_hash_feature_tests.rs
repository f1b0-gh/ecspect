use super::source_hash;
use crate::Error;
use serde_json::Value;

#[test]
fn nested_object_order_does_not_change_source_identity_or_mutate_input() -> Result<(), Error> {
    let first: Value = serde_json::from_str(
        r#"{"z":{"y":-7,"b":1.5},"a":[{"d":9007199254740993,"c":null},true]}"#,
    )?;
    let second: Value = serde_json::from_str(
        r#"{"a":[{"c":null,"d":9007199254740993},true],"z":{"b":1.5,"y":-7}}"#,
    )?;
    let before = serde_json::to_vec(&first)?;
    // Independent SHA-256 of the sorted literal above, not runtime serializer output.
    let expected = "8a201cc0c0ebc7ee856a23b3f6e71688d0477b27e535c373432bc8e36f2176ae";
    assert_eq!(source_hash(&first)?, expected);
    assert_eq!(source_hash(&second)?, expected);
    assert_eq!(serde_json::to_vec(&first)?, before);
    Ok(())
}

#[test]
fn array_order_and_exact_integer_values_remain_significant() -> Result<(), Error> {
    let a: Value = serde_json::from_str(r#"{"a":[9007199254740993,9007199254740992]}"#)?;
    let b: Value = serde_json::from_str(r#"{"a":[9007199254740992,9007199254740993]}"#)?;
    let c: Value = serde_json::from_str(r#"{"a":[9007199254740992,9007199254740992]}"#)?;
    assert_ne!(source_hash(&a)?, source_hash(&b)?);
    assert_ne!(source_hash(&a)?, source_hash(&c)?);
    Ok(())
}
