use super::{address_edits, pool_slot};
use crate::{Error, conversion::Refusal, raw_document::RawDocument};
use serde_json::json;

#[test]
fn allocates_after_the_original_typed_interfaces() -> Result<(), Error> {
    let input = RawDocument::parse(br#"{"entity":{"target":[{"name":"old"}]}}"#)?;
    let (index, wrapped) = pool_slot(input.root()).map_err(refusal)?;
    assert_eq!((index, wrapped), (1, false));
    let input = RawDocument::parse(br#"{"entity":{"target":{"name":"old"}}}"#)?;
    assert_eq!(pool_slot(input.root()).map_err(refusal)?, (1, true));
    let input = RawDocument::parse(br"{}")?;
    assert_eq!(pool_slot(input.root()).map_err(refusal)?, (0, false));
    Ok(())
}

#[test]
fn binds_related_addresses_without_reusing_existing_positions() -> Result<(), Error> {
    let input = RawDocument::parse(br#"{"related":{"ip":["192.0.2.1"],"hash":["old"]}}"#)?;
    let plan = address_edits(input.root(), Some("192.0.2.1"), Some("relay")).map_err(refusal)?;
    assert_eq!(plan.ip.as_deref(), Some("/related/ip/1"));
    assert_eq!(plan.hostname.as_deref(), Some("/related/hosts/0"));
    assert_eq!(plan.append_fields[0].0, "ip");
    assert_eq!(plan.append_fields[0].1, json!(["192.0.2.1", "192.0.2.1"]));
    assert_eq!(plan.insert_fields[0].1, json!(["relay"]));
    let input = RawDocument::parse(br#"{"related":[{"hosts":["existing"]}]}"#)?;
    let plan = address_edits(input.root(), None, Some("relay")).map_err(refusal)?;
    assert_eq!(plan.hostname.as_deref(), Some("/related/1/hosts/0"));
    assert_eq!(plan.append_owner, Some(json!({"hosts":["relay"]})));
    assert!(plan.insert_fields.is_empty());
    Ok(())
}

fn refusal(error: Refusal) -> Error {
    Error::Invalid(format!("{error:?}"))
}
