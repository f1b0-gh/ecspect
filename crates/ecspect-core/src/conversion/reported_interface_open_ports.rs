//! Read ordered OCSF port facts from an already selected interface owner.
use crate::{
    conversion::Refusal,
    json_number::ExactDecimal,
    raw_document::{Kind, RawNode},
};

#[derive(Clone, Copy)]
pub(super) enum ProtocolNumber<'a> {
    Signed(i64),
    Exact(&'a ExactDecimal),
}

pub(super) struct ReportedPort<'a> {
    pub(super) port: u16,
    pub(super) protocol_name: Option<&'a str>,
    pub(super) protocol_num: Option<ProtocolNumber<'a>>,
    source: RawNode<'a>,
}

impl<'a> ReportedPort<'a> {
    pub(super) fn unconverted(&self) -> impl Iterator<Item = &'a str> {
        self.source
            .members()
            .into_iter()
            .flatten()
            .filter_map(|(name, _)| {
                (!matches!(name, "port" | "protocol_name" | "protocol_num")).then_some(name)
            })
    }

    fn parse(source: RawNode<'a>) -> Result<Self, Refusal> {
        let port = source
            .get("port")
            .and_then(RawNode::number)
            .and_then(ExactDecimal::as_u64)
            .and_then(|value| u16::try_from(value).ok())
            .ok_or(Refusal::SourceValue)?;
        let protocol_name = source
            .get("protocol_name")
            .map(|value| value.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        let protocol_num = source
            .get("protocol_num")
            .map(|value| {
                let integer = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                Ok::<_, Refusal>(match integer.as_i64() {
                    Some(value) => ProtocolNumber::Signed(value),
                    None => ProtocolNumber::Exact(integer),
                })
            })
            .transpose()?;
        Ok(Self {
            port,
            protocol_name,
            protocol_num,
            source,
        })
    }
}

pub(super) fn read<'a>(
    owner: RawNode<'a>,
) -> Result<Option<impl Iterator<Item = Result<ReportedPort<'a>, Refusal>>>, Refusal> {
    if owner.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    owner
        .get("open_ports")
        .map(|value| {
            value
                .items()
                .map(|items| items.map(ReportedPort::parse))
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}

#[cfg(test)]
#[path = "reported_interface_open_ports_tests.rs"]
mod tests;
