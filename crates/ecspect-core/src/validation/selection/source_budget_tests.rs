use super::source_hash;
use crate::Error;
use serde_json::Value;

#[test]
fn maintained_definition_volume_keeps_serialized_hash() -> Result<(), Error> {
    // The largest measured retained source has 150,087 JSON nodes.
    let value = Value::Array(vec![Value::Null; 150_086]);
    // Independently computed from canonical JSON using Python hashlib.
    let expected = "c1b5f4b9bb5d93f63236d71aec6eb4b2be4dd2032f9995eeea1457624a022ecd";
    assert_eq!(source_hash(&value)?, expected);
    Ok(())
}

#[test]
fn two_hundred_thousand_nodes_are_inclusive() -> Result<(), Error> {
    let value = Value::Array(vec![Value::Null; 199_999]);
    assert_eq!(source_hash(&value)?.len(), 64);
    let excessive = Value::Array(vec![Value::Null; 200_000]);
    assert!(source_hash(&excessive).is_err());
    Ok(())
}

#[test]
fn depth_limit_remains_sixty_four() -> Result<(), Error> {
    let mut value = Value::Null;
    for _ in 0..64 {
        value = Value::Array(vec![value]);
    }
    assert_eq!(source_hash(&value)?.len(), 64);
    assert!(source_hash(&Value::Array(vec![value])).is_err());
    Ok(())
}

#[test]
fn source_key_budget_remains_four_kibibytes() -> Result<(), Error> {
    let accepted = Value::Object(serde_json::Map::from_iter([(
        "x".repeat(4096),
        Value::Null,
    )]));
    assert_eq!(source_hash(&accepted)?.len(), 64);
    let refused = Value::Object(serde_json::Map::from_iter([(
        "x".repeat(4097),
        Value::Null,
    )]));
    assert!(source_hash(&refused).is_err());
    Ok(())
}

#[test]
fn serialized_source_budget_remains_sixteen_mebibytes() -> Result<(), Error> {
    let limit = 16 * 1024 * 1024;
    let accepted = Value::String("x".repeat(limit - 2));
    assert_eq!(source_hash(&accepted)?.len(), 64);
    let refused = Value::String("x".repeat(limit - 1));
    assert!(source_hash(&refused).is_err());
    Ok(())
}
