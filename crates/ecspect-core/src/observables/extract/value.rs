//! Exact borrowed values and owned text projections; no floating-point bridge.
use crate::{
    model::observables::ValueType,
    raw_document::{Kind, RawNode},
    validation::geo::Geo,
};
use serde::{
    Serialize, Serializer,
    ser::{Error, SerializeMap, SerializeSeq},
};
use std::net::IpAddr;

#[derive(Clone)]
pub enum ExtractedAtom<'a> {
    Original(RawNode<'a>),
    Text(String),
}
impl std::fmt::Debug for ExtractedAtom<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Original(node) => f.debug_tuple("Original").field(&node.kind()).finish(),
            Self::Text(text) => f.debug_tuple("Text").field(text).finish(),
        }
    }
}
impl Serialize for ExtractedAtom<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self::Original(node) = self else {
            return serializer.serialize_str(
                self.string()
                    .ok_or_else(|| S::Error::custom("text projection missing"))?,
            );
        };
        match node.kind() {
            Kind::Null => serializer.serialize_none(),
            Kind::Bool => serializer.serialize_bool(
                node.boolean()
                    .ok_or_else(|| S::Error::custom("boolean missing"))?,
            ),
            Kind::String => serializer.serialize_str(
                node.string()
                    .ok_or_else(|| S::Error::custom("string missing"))?,
            ),
            Kind::Number => {
                let token = node
                    .number_token()
                    .ok_or_else(|| S::Error::custom("number token missing"))?;
                let raw: &serde_json::value::RawValue =
                    serde_json::from_str(token).map_err(S::Error::custom)?;
                raw.serialize(serializer)
            }
            Kind::Array => {
                let items = node
                    .items()
                    .ok_or_else(|| S::Error::custom("array missing"))?;
                let mut seq = serializer.serialize_seq(None)?;
                for item in items {
                    seq.serialize_element(&Self::Original(item))?;
                }
                seq.end()
            }
            Kind::Object => {
                let members = node
                    .members()
                    .ok_or_else(|| S::Error::custom("object missing"))?;
                let mut map = serializer.serialize_map(None)?;
                for (key, value) in members {
                    map.serialize_entry(key, &Self::Original(value))?;
                }
                map.end()
            }
        }
    }
}
impl ExtractedAtom<'_> {
    pub fn string(&self) -> Option<&str> {
        match self {
            Self::Original(node) => node.string(),
            Self::Text(text) => Some(text),
        }
    }
    pub fn number_token(&self) -> Option<&str> {
        match self {
            Self::Original(node) => node.number_token(),
            Self::Text(_) => None,
        }
    }
    pub(super) fn accepts(&self, kind: ValueType, geo: &Geo) -> bool {
        match kind {
            ValueType::String => self.string().is_some(),
            ValueType::Ip => self.string().is_some_and(|s| s.parse::<IpAddr>().is_ok()),
            ValueType::Cidr => self.string().is_some_and(|s| {
                let Some((address, prefix)) = s.split_once('/') else {
                    return false;
                };
                if prefix.is_empty() || !prefix.bytes().all(|b| b.is_ascii_digit()) {
                    return false;
                }
                let (Ok(address), Ok(prefix)) = (address.parse::<IpAddr>(), prefix.parse::<u8>())
                else {
                    return false;
                };
                prefix <= if address.is_ipv4() { 32 } else { 128 }
            }),
            ValueType::Port | ValueType::Integer => {
                let Self::Original(node) = self else {
                    return false;
                };
                node.number().is_some_and(|n| {
                    if kind == ValueType::Port {
                        n.as_u64().is_some_and(|p| p <= 65535)
                    } else {
                        n.as_i64().is_some()
                    }
                })
            }
            ValueType::GeoPoint => matches!(self,Self::Original(node) if geo.valid(*node)),
        }
    }
}
