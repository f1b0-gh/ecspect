//! Exact geographic bounds, without converting event coordinates to f64.
use super::{Error, RawDocument, RawNode, decimal};
use crate::json_number::ExactDecimal;
use serde_json::{Number, Value};

pub(crate) struct Geo {
    west: ExactDecimal,
    east: ExactDecimal,
    south: ExactDecimal,
    north: ExactDecimal,
}
impl Geo {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self {
            west: decimal(&Number::from(-180))?,
            east: decimal(&Number::from(180))?,
            south: decimal(&Number::from(-90))?,
            north: decimal(&Number::from(90))?,
        })
    }
    pub(super) fn source_valid(&self, value: &Value) -> bool {
        // Declaration-only conversion. Runtime nodes and numeric tokens stay borrowed.
        serde_json::to_vec(value).is_ok_and(|raw| {
            RawDocument::parse(&raw).is_ok_and(|document| self.valid(document.root()))
        })
    }
    pub(crate) fn longitude(&self, node: RawNode<'_>) -> bool {
        bounded(node, &self.west, &self.east)
    }
    pub(crate) fn latitude(&self, node: RawNode<'_>) -> bool {
        bounded(node, &self.south, &self.north)
    }
    pub(crate) fn valid(&self, node: RawNode<'_>) -> bool {
        if let Some(text) = node.string() {
            return geohash(text);
        }
        if node.items().is_some() {
            return self.coordinates(node);
        }
        if let Some(members) = node.members()
            && members.count() == 2
        {
            return (node.get("lon").is_some_and(|n| self.longitude(n))
                && node.get("lat").is_some_and(|n| self.latitude(n)))
                || (node.get("type").and_then(RawNode::string) == Some("Point")
                    && node.get("coordinates").is_some_and(|n| self.coordinates(n)));
        }
        false
    }
    fn coordinates(&self, node: RawNode<'_>) -> bool {
        let Some(mut values) = node.items() else {
            return false;
        };
        let Some(lon) = values.next() else {
            return false;
        };
        let Some(lat) = values.next() else {
            return false;
        };
        self.longitude(lon)
            && self.latitude(lat)
            && values.next().is_none_or(|z| z.number().is_some())
            && values.next().is_none()
    }
}
fn bounded(node: RawNode<'_>, low: &ExactDecimal, high: &ExactDecimal) -> bool {
    node.number().is_some_and(|n| n >= low && n <= high)
}
pub(super) fn geohash(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b"0123456789bcdefghjkmnpqrstuvwxyz".contains(&b))
}
