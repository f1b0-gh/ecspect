//! Reported network placement of one Proxy occurrence.
use super::{Refusal, source_text};
use crate::{Error, raw_document::RawNode};
use serde_json::{Map, Value};

const FIELDS: [(&str, &str); 3] = [
    ("zone", "network_zone"),
    ("subnet_uid", "virtual_subnet_id"),
    ("vpc_uid", "virtual_private_cloud_id"),
];

pub(super) fn check_source(reference: &Value) -> Result<(), Error> {
    let attributes = &reference["objects"]["network_proxy"]["attributes"];
    if FIELDS
        .iter()
        .all(|(source, _)| source_text::scalar(reference, &attributes[*source]))
    {
        return Ok(());
    }
    Err(Error::Invalid(
        "expected the pinned scalar Proxy network context".into(),
    ))
}

pub(super) fn handles(member: &str) -> bool {
    FIELDS.iter().any(|(source, _)| *source == member)
}

pub(super) fn project(proxy: RawNode<'_>) -> Result<Map<String, Value>, Refusal> {
    let mut fields = Map::new();
    for (source, target) in FIELDS {
        if let Some(value) = proxy.get(source) {
            let text = value
                .string()
                .filter(|text| !text.trim().is_empty())
                .ok_or(Refusal::SourceValue)?;
            fields.insert(target.into(), Value::String(text.into()));
        }
    }
    Ok(fields)
}
