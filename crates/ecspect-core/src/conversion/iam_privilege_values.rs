//! Decode the source leaves of a single IAM privilege capability occurrence.
use super::{Error, Refusal, enumeration, invalid, record_groups::timestamps};
use crate::raw_document::RawNode;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

const OBJECT: &str = "privilege_info";
const TIMES: [&str; 2] = ["last_used_time", "last_used_time_dt"];
const TARGET_TIMES: [&str; 2] = ["last_used_time_millis", "last_used_time_dt"];

pub(super) struct Prepared {
    pair: enumeration::Prepared,
    known: BTreeMap<u64, String>,
    timestamps: timestamps::Prepared,
}

pub(super) struct Privilege<'a> {
    pub(super) name: &'a str,
    pub(super) native: Map<String, Value>,
    pub(super) unconverted: Vec<&'a str>,
}

impl Prepared {
    pub(super) fn compile(declaration: &Value, reference: &Value) -> Result<Self, Error> {
        let attributes = &reference["objects"][OBJECT]["attributes"];
        let fields = attributes
            .as_object()
            .ok_or_else(|| invalid("Missing OCSF Privilege Info attributes"))?;
        let privilege = &declaration["privilege"];
        let classification = &privilege["classification"];
        if attributes["name"]["requirement"] != "required"
            || attributes["name"]["type"] != "string_t"
            || attributes["name"]["is_array"] == true
            || attributes["is_unused"]["type"] != "boolean_t"
            || attributes["is_unused"]["is_array"] == true
            || attributes["is_unused"]["requirement"] != "optional"
            || privilege["name"]["source"] != "name"
            || privilege["status"] != json!({"source":"is_unused","target":"is_unused"})
            || privilege["last_used"]
                != json!({
                    "epoch":{"source":TIMES[0],"target":TARGET_TIMES[0]},
                    "datetime":{"source":TIMES[1],"target":TARGET_TIMES[1]},
                    "encoding":"exact_millisecond_pair",
                })
            || classification["source"] != "type_id"
            || classification["label"] != json!({"source":"type","target":"type_label"})
            || classification["known_field"] != "operation_type"
            || classification["reserved_field"] != "unmapped_type_code"
            || classification["reserved"] != json!(["0", "99"])
        {
            return Err(invalid("Unexpected OCSF privilege projection shapes"));
        }
        let known: BTreeMap<u64, String> = serde_json::from_value(classification["known"].clone())?;
        if known.keys().copied().ne(1..=3)
            || known.iter().any(|(code, target)| {
                attributes["type_id"]["enum"][code.to_string()]["caption"]
                    .as_str()
                    .is_none_or(|caption| caption.to_ascii_lowercase() != *target)
            })
        {
            return Err(invalid("Privilege operation table differs from OCSF"));
        }
        let allowed: BTreeSet<_> = known.keys().copied().chain([0, 99]).collect();
        let pair = enumeration::Prepared::compile_pair(fields, "type_id", "type", allowed, false)?;
        let timestamps = timestamps::Prepared::compile_sources(TIMES, reference, OBJECT)?;
        Ok(Self {
            pair,
            known,
            timestamps,
        })
    }

    pub(super) fn read<'a>(&self, node: RawNode<'a>) -> Result<Privilege<'a>, Refusal> {
        let members = node.members().ok_or(Refusal::SourceValue)?;
        let name = node
            .get("name")
            .and_then(RawNode::string)
            .filter(|value| !value.trim().is_empty())
            .ok_or(Refusal::SourceValue)?;
        let code = node
            .get("type_id")
            .map(|field| {
                field
                    .number()
                    .and_then(|number| number.as_u64())
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()?;
        let label = node
            .get("type")
            .map(|field| field.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        self.pair.check_pair(code, label)?;
        let mut native = Map::new();
        if let Some(code) = code {
            if let Some(operation) = self.known.get(&code) {
                native.insert("operation_type".into(), Value::from(operation.as_str()));
            } else {
                native.insert("unmapped_type_code".into(), Value::from(code.to_string()));
            }
        }
        if let Some(label) = label {
            native.insert("type_label".into(), Value::from(label));
        }
        if let Some(value) = node.get("is_unused") {
            native.insert(
                "is_unused".into(),
                Value::from(value.boolean().ok_or(Refusal::SourceValue)?),
            );
        }
        for (target, value) in TARGET_TIMES
            .into_iter()
            .zip(self.timestamps.supplied(TIMES, node)?)
        {
            if let Some(value) = value {
                native.insert(target.into(), value);
            }
        }
        let unconverted = members
            .filter_map(|(key, _)| {
                (!matches!(
                    key,
                    "name"
                        | "type_id"
                        | "type"
                        | "is_unused"
                        | "last_used_time"
                        | "last_used_time_dt"
                ))
                .then_some(key)
            })
            .collect();
        Ok(Privilege {
            name,
            native,
            unconverted,
        })
    }
}
