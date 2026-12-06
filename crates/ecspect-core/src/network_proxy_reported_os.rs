//! Project OS facts for a relay that has no separate native host identity.
use crate::{Error, conversion::Refusal, raw_document::RawNode};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReportedOs {
    text: BTreeMap<String, String>,
    integers: BTreeMap<String, String>,
    codes: BTreeSet<i64>,
}

impl ReportedOs {
    pub(crate) fn compile(declaration: Value, reference: &Value) -> Result<Self, Error> {
        let plan: Self = serde_json::from_value(declaration)?;
        let attachment = &reference["objects"]["network_proxy"]["attributes"]["os"];
        let attributes = reference["objects"]["os"]["attributes"]
            .as_object()
            .ok_or_else(|| Error::Invalid("Missing OCSF OS attributes".into()))?;
        let source_codes = attributes
            .get("type_id")
            .and_then(|rule| rule["enum"].as_object())
            .ok_or_else(|| Error::Invalid("Missing reported OS type codes".into()))?
            .keys()
            .map(|code| code.parse::<i64>())
            .collect::<Result<BTreeSet<_>, _>>()
            .map_err(|_| Error::Invalid("Invalid reported OS type code".into()))?;
        let member_matches = |name: &str, kind: &str| {
            attributes.get(name).is_some_and(|field| {
                field["type"] == kind
                    && matches!(field.get("is_array"), None | Some(Value::Bool(false)))
            })
        };
        let source_members = plan.text.keys().chain(plan.integers.keys());
        let targets = plan.text.values().chain(plan.integers.values());
        if attachment["type"] != "object_t"
            || attachment["object_type"] != "os"
            || !matches!(attachment.get("is_array"), None | Some(Value::Bool(false)))
            || !member_matches("type_id", "integer_t")
            || plan.codes != source_codes
            || plan.text.get("name").map(String::as_str) != Some("name")
            || plan
                .text
                .keys()
                .any(|name| !member_matches(name, "string_t"))
            || plan
                .integers
                .keys()
                .any(|name| !member_matches(name, "integer_t"))
            || source_members.collect::<BTreeSet<_>>().len() + 1 != attributes.len()
            || targets.collect::<BTreeSet<_>>().len() != attributes.len() - 1
        {
            return Err(Error::Invalid(
                "The Proxy OS mapping differs from the pinned contract".into(),
            ));
        }
        Ok(plan)
    }

    pub(crate) fn attach(&self, relay: RawNode<'_>, related: &mut Value) -> Result<(), Refusal> {
        let Some(source) = relay.get("os") else {
            return Ok(());
        };
        let mut fields = Map::new();
        for (member, value) in source.members().ok_or(Refusal::SourceValue)? {
            if member == "type_id" {
                let code = value
                    .number()
                    .and_then(|number| number.as_i64())
                    .filter(|code| self.codes.contains(code))
                    .ok_or(Refusal::SourceValue)?;
                fields.insert("type_code".into(), Value::from(code));
            } else if let Some(target) = self.text.get(member) {
                let text = value.string().ok_or(Refusal::SourceValue)?;
                fields.insert(target.clone(), Value::from(text));
            } else if let Some(target) = self.integers.get(member) {
                let value = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                let (field, encoded) = match value.as_i64() {
                    Some(value) => (target.clone(), Value::from(value)),
                    None => {
                        let decimal = value.integer_text(32_766).ok_or(Refusal::OutputLimit)?;
                        (format!("{target}_decimal"), Value::String(decimal))
                    }
                };
                fields.insert(field, encoded);
            } else {
                return Err(Refusal::Representation);
            }
        }
        if !fields.contains_key("name") || !fields.contains_key("type_code") {
            return Err(Refusal::SourceValue);
        }
        let extensions = related
            .get_mut("ecspect")
            .and_then(Value::as_object_mut)
            .ok_or(Refusal::Association)?;
        if extensions
            .get("proxy")
            .and_then(|proxy| proxy.get("context"))
            .and_then(Value::as_str)
            != Some("proxy_address")
        {
            return Err(Refusal::Association);
        }
        if let Some(existing) = extensions.get("proxy_os") {
            return if existing.as_object() == Some(&fields) {
                Ok(())
            } else {
                Err(Refusal::TargetConflict)
            };
        }
        extensions.insert("proxy_os".into(), Value::Object(fields));
        Ok(())
    }
}
