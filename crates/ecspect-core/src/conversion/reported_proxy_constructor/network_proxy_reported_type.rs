//! Reported type and VLAN evidence from one Proxy occurrence.
use super::{Refusal, enumeration, source_text};
use crate::{Error, raw_document::RawNode};
use serde_json::{Map, Value};

pub(super) struct ReportedType {
    kind: enumeration::Prepared,
}

impl ReportedType {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let attributes = &reference["objects"]["network_proxy"]["attributes"];
        let members = attributes
            .as_object()
            .ok_or_else(|| Error::Invalid("Missing Proxy attribute contract".into()))?;
        if attributes["type_id"]["requirement"] != "recommended"
            || attributes["type"]["requirement"] != "optional"
            || attributes["vlan_uid"]["requirement"] != "optional"
            || !source_text::scalar(reference, &attributes["vlan_uid"])
        {
            return Err(Error::Invalid(
                "Unexpected Proxy type or VLAN contract".into(),
            ));
        }
        Ok(Self {
            kind: enumeration::Prepared::compile_pair(
                members,
                "type_id",
                "type",
                (0..=15).chain([99]).collect(),
                true,
            )?,
        })
    }

    pub(super) fn project(&self, proxy: RawNode<'_>) -> Result<Map<String, Value>, Refusal> {
        let text = |name| {
            proxy
                .get(name)
                .map(|field| {
                    field
                        .string()
                        .filter(|value| !value.trim().is_empty())
                        .ok_or(Refusal::SourceValue)
                })
                .transpose()
        };
        let label = text("type")?;
        let vlan = text("vlan_uid")?;
        let mut fields = Map::new();
        if let Some(node) = proxy.get("type_id") {
            let code = node
                .number()
                .and_then(|value| value.as_u64())
                .ok_or(Refusal::SourceValue)?;
            self.kind.check_reported_pair(Some(code), label)?;
            fields.insert("reported_type_code".into(), Value::from(code));
        }
        for (field, value) in [("reported_type_label", label), ("reported_vlan_uid", vlan)] {
            if let Some(value) = value {
                fields.insert(field.into(), Value::String(value.into()));
            }
        }
        Ok(fields)
    }
}
