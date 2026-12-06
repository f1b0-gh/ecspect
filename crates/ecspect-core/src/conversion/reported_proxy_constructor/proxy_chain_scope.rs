//! Preserve a proxy occurrence's reported network scope and enum provenance.
use super::{Error, RawNode, Value};
use serde_json::{Map, json};
use std::collections::BTreeMap;

pub(super) struct NetworkScope {
    captions: BTreeMap<u64, String>,
}

impl NetworkScope {
    pub(super) fn compile(attributes: &Value) -> Result<Self, Error> {
        let id = &attributes["network_scope_id"];
        let label = &attributes["network_scope"];
        if id["type"] != "integer_t"
            || id["sibling"] != "network_scope"
            || id["is_array"] == true
            || label["type"] != "string_t"
            || label["is_array"] == true
        {
            return Err(Error::Invalid(
                "expected the pinned scalar network scope pair".into(),
            ));
        }
        let enumeration = id["enum"]
            .as_object()
            .filter(|values| values.len() == 4)
            .ok_or_else(|| Error::Invalid("expected four source network scope codes".into()))?;
        let mut captions = BTreeMap::new();
        for code in [0_u64, 1, 2, 99] {
            let caption = enumeration
                .get(&code.to_string())
                .and_then(|entry| entry["caption"].as_str())
                .filter(|caption| !caption.is_empty())
                .ok_or_else(|| {
                    Error::Invalid(format!("missing network scope caption for {code}"))
                })?;
            captions.insert(code, caption.to_owned());
        }
        Ok(Self { captions })
    }

    pub(super) fn project(&self, node: RawNode<'_>) -> Result<Map<String, Value>, Error> {
        let mut fields = Map::new();
        let label = node
            .get("network_scope")
            .map(|value| {
                value
                    .string()
                    .filter(|text| !text.trim().is_empty())
                    .ok_or_else(|| {
                        Error::Invalid("network scope label must be nonempty text".into())
                    })
            })
            .transpose()?;
        if let Some(raw_id) = node.get("network_scope_id") {
            let code = raw_id
                .number()
                .and_then(|number| number.as_u64())
                .ok_or_else(|| Error::Invalid("network scope ID must be an integer".into()))?;
            let caption = self
                .captions
                .get(&code)
                .ok_or_else(|| Error::Invalid(format!("unknown network scope ID {code}")))?;
            if code == 99 && label.is_none() {
                return Err(Error::Invalid(
                    "Other network scope requires the reported label".into(),
                ));
            }
            if code != 99 && label.is_some_and(|text| text != caption) {
                return Err(Error::Invalid(format!(
                    "network scope label disagrees with code {code}"
                )));
            }
            match code {
                1 => fields.insert("network_scope".into(), json!("internal")),
                2 => fields.insert("network_scope".into(), json!("external")),
                _ => fields.insert("unmapped_network_scope_code".into(), json!(code)),
            };
        }
        if let Some(text) = label {
            fields.insert("network_scope_label".into(), json!(text));
        }
        Ok(fields)
    }
}
