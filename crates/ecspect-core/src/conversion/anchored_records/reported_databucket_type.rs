//! Project the OCSF bucket type and references relative to the selected occurrence.
use crate::{Error, conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::net::IpAddr;

pub(super) const KIND_REF: &str = "ecspect.resource.type_kind_ref";
pub(super) const LABEL_REF: &str = "ecspect.resource.type_label_ref";
pub(super) const UNMAPPED_CODE: &str = "ecspect.resource.unmapped_type_code";
pub(super) const ADDRESS_REF: &str = "ecspect.resource.address_ref";
pub(super) const HOSTNAME_REF: &str = "ecspect.resource.hostname_ref";
pub(super) const IP_REF: &str = "ecspect.resource.ip_ref";

pub(super) struct ReportedAddress<'a> {
    pub(super) hostname: Option<&'a str>,
    pub(super) ip: Option<&'a str>,
}

impl<'a> ReportedAddress<'a> {
    pub(super) fn read(record: RawNode<'a>) -> Result<Option<Self>, Refusal> {
        let text = |field| {
            record
                .get(field)
                .map(|value| {
                    value
                        .string()
                        .filter(|text| !text.trim().is_empty())
                        .ok_or(Refusal::SourceValue)
                })
                .transpose()
        };
        let hostname = text("hostname")?;
        let ip = text("ip")?;
        if ip.is_some_and(|value| value.parse::<IpAddr>().is_err()) {
            return Err(Refusal::SourceValue);
        }
        Ok((hostname.is_some() || ip.is_some()).then_some(Self { hostname, ip }))
    }
}

pub(super) struct DatabucketType {
    known: BTreeMap<u64, String>,
}

pub(super) struct ProjectedType {
    pub(super) fields: Map<String, Value>,
    pub(super) unconverted_label: bool,
}

impl DatabucketType {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let fields = &reference["objects"]["databucket"]["attributes"];
        let code = &fields["type_id"];
        let label = &fields["type"];
        let invalid = || Error::Invalid("Unsupported pinned databucket type vocabulary".into());
        let values = code["enum"].as_object().ok_or_else(invalid)?;
        if code["requirement"] != "required"
            || code["type"] != "integer_t"
            || code["sibling"] != "type"
            || label["type"] != "string_t"
            || !matches!(code.get("is_array"), None | Some(Value::Bool(false)))
            || !matches!(label.get("is_array"), None | Some(Value::Bool(false)))
            || values.len() != 5
            || code["enum"]["0"]["caption"] != "Unknown"
            || code["enum"]["99"]["caption"] != "Other"
        {
            return Err(invalid());
        }
        let mut known = BTreeMap::new();
        for id in [1, 2, 3] {
            let caption = values
                .get(&id.to_string())
                .and_then(|value| value["caption"].as_str())
                .filter(|value| !value.trim().is_empty() && value.len() <= 64)
                .ok_or_else(invalid)?;
            known.insert(id, caption.to_owned());
        }
        Ok(Self { known })
    }

    pub(super) fn project(
        &self,
        source: RawNode<'_>,
        occurrence: &str,
    ) -> Result<ProjectedType, Refusal> {
        let index = occurrence
            .strip_prefix("/entity/target/")
            .ok_or(Refusal::Association)?;
        if index.is_empty()
            || index.len() > 5
            || (index.len() > 1 && index.starts_with('0'))
            || !index.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(Refusal::Association);
        }
        let code = source
            .get("type_id")
            .and_then(RawNode::number)
            .and_then(|value| value.as_u64())
            .ok_or(Refusal::SourceValue)?;
        let reported = source
            .get("type")
            .map(|value| value.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        let mut fields = Map::new();
        let mut unconverted_label = false;
        if let Some(known) = self.known.get(&code) {
            fields.insert("sub_type".into(), json!(known));
            fields.insert(KIND_REF.into(), json!(format!("{occurrence}/sub_type")));
            if reported == Some(known.as_str()) {
                fields.insert(LABEL_REF.into(), json!(format!("{occurrence}/sub_type")));
            } else {
                unconverted_label = reported.is_some();
            }
        } else if matches!(code, 0 | 99) {
            if code == 99 && reported.is_none_or(|value| value.trim().is_empty()) {
                return Err(Refusal::SourceValue);
            }
            fields.insert(UNMAPPED_CODE.into(), json!(code));
            if let Some(label) = reported {
                fields.insert("sub_type".into(), json!(label));
                fields.insert(LABEL_REF.into(), json!(format!("{occurrence}/sub_type")));
            }
        } else {
            return Err(Refusal::SourceValue);
        }
        Ok(ProjectedType {
            fields,
            unconverted_label,
        })
    }
}
