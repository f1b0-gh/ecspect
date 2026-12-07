//! Compile the exact OCSF Device vocabulary and preserve its reported label.

use super::{Refusal, enumeration, invalid};
use crate::{Error, raw_document::RawNode};
use serde_json::Value;
use std::collections::BTreeSet;

const NAMED: [&str; 15] = [
    "server",
    "desktop",
    "laptop",
    "tablet",
    "mobile",
    "virtual",
    "iot",
    "browser",
    "firewall",
    "switch",
    "hub",
    "router",
    "ids",
    "ips",
    "load_balancer",
];

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DeviceType {
    Named(&'static str),
    Unmapped(u64),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ReportedType<'a> {
    pub(crate) kind: DeviceType,
    pub(crate) label: Option<&'a str>,
}

pub(crate) struct DeviceTypePlan {
    source: enumeration::Prepared,
}

impl DeviceTypePlan {
    pub(crate) fn compile(source: &Value, allowed: &[Value]) -> Result<Self, Error> {
        let attributes = source["objects"]["device"]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing Device source contract"))?;
        let native = allowed
            .iter()
            .filter_map(Value::as_str)
            .collect::<BTreeSet<_>>();
        if allowed.len() != NAMED.len()
            || native != NAMED.into_iter().collect()
            || attributes["type_id"]["requirement"] != "required"
            || [(0, "Unknown"), (99, "Other")]
                .into_iter()
                .any(|(code, caption)| {
                    attributes["type_id"]["enum"][code.to_string()]["caption"] != caption
                })
        {
            return Err(invalid("Device source and native type vocabularies differ"));
        }
        for (index, name) in NAMED.into_iter().enumerate() {
            let caption = attributes["type_id"]["enum"][(index + 1).to_string()]["caption"]
                .as_str()
                .ok_or_else(|| invalid("missing Device type caption"))?;
            if caption.to_ascii_lowercase().replace(' ', "_") != name {
                return Err(invalid("Device type meaning changed"));
            }
        }
        Ok(Self {
            source: enumeration::Prepared::compile_pair(
                attributes,
                "type_id",
                "type",
                (0..=15).chain([99]).collect(),
                true,
            )?,
        })
    }

    pub(crate) fn admit<'a>(&self, device: RawNode<'a>) -> Result<ReportedType<'a>, Refusal> {
        let id = device
            .get("type_id")
            .and_then(RawNode::number)
            .and_then(|number| number.as_u64())
            .ok_or(Refusal::SourceValue)?;
        let label = device
            .get("type")
            .map(|node| {
                node.string()
                    .filter(|value| !value.trim().is_empty())
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()?;
        self.source.check_reported_pair(Some(id), label)?;
        let kind = match id {
            0 | 99 => DeviceType::Unmapped(id),
            1..=15 => DeviceType::Named(NAMED[id as usize - 1]),
            _ => return Err(Refusal::SourceValue),
        };
        Ok(ReportedType { kind, label })
    }
}
