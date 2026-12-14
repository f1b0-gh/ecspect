//! Decode an interface's reported label independently from its pinned type code.
use crate::{
    Error,
    conversion::Refusal,
    json_number::ExactDecimal,
    raw_document::{Kind as NodeKind, RawNode},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) enum Kind<'a> {
    Known(&'a str),
    Reserved(u64),
    Unrecognized(&'a ExactDecimal),
}

pub(super) struct Facts<'a> {
    pub(super) kind: Option<Kind<'a>>,
    pub(super) label: Option<&'a str>,
}

pub(super) struct Rule {
    known: BTreeMap<u64, String>,
    reserved: Vec<u64>,
}

impl Rule {
    pub(super) fn compile(values: &Value) -> Result<Self, Error> {
        let known: BTreeMap<u64, String> = serde_json::from_value(values["known"].clone())?;
        let reserved: Vec<u64> = serde_json::from_value(values["unresolved"]["values"].clone())?;
        if !known
            .iter()
            .map(|(code, label)| (*code, label.as_str()))
            .eq([(1, "wired"), (2, "wireless"), (3, "mobile"), (4, "tunnel")])
            || reserved != [0, 99]
            || values["unresolved"]["requires_label_for"] != json!([99])
        {
            return Err(Error::Invalid(
                "Unexpected Network Interface type domain".into(),
            ));
        }
        Ok(Self { known, reserved })
    }

    pub(super) fn read<'a>(&'a self, raw: RawNode<'a>) -> Result<Facts<'a>, Refusal> {
        if raw.kind() != NodeKind::Object {
            return Err(Refusal::SourceValue);
        }
        let label = raw
            .get("type")
            .map(|value| value.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        let kind = raw
            .get("type_id")
            .map(|value| {
                let number = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                let Some(code) = number.as_u64() else {
                    return Ok(Kind::Unrecognized(number));
                };
                Ok::<_, Refusal>(match self.known.get(&code) {
                    Some(label) => Kind::Known(label),
                    None if self.reserved.contains(&code) => Kind::Reserved(code),
                    None => Kind::Unrecognized(number),
                })
            })
            .transpose()?;
        Ok(Facts { kind, label })
    }
}

#[cfg(test)]
#[path = "reported_interface_type_tests.rs"]
mod tests;
