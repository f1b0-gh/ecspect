//! Allocate endpoint fingerprints and hashes for one reported proxy relay.
use super::{Refusal, fingerprint};
use crate::{Error, conversion::RawFingerprintRule, raw_document::RawNode};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) struct Fingerprints {
    parser: fingerprint::Prepared,
    known: [BTreeMap<u64, String>; 3],
}

#[derive(Debug, PartialEq)]
pub(super) struct Projected {
    pub hashes: Vec<Value>,
    pub references: Vec<Value>,
    pub observations: Vec<Value>,
}

impl Fingerprints {
    pub(super) fn compile(source: &Value, rule: &RawFingerprintRule) -> Result<Self, Error> {
        let occurrence = &source["objects"]["network_proxy"]["attributes"]["fingerprints"];
        if occurrence["type"] != "object_t"
            || occurrence["is_array"] != true
            || occurrence["object_type"] != "fingerprint"
            || occurrence["requirement"] != "optional"
        {
            return Err(Error::Invalid("Unexpected Proxy fingerprint array".into()));
        }
        Ok(Self {
            parser: fingerprint::Prepared::compile_reported_members(rule, source)?,
            known: rule.components().map(|(_, _, component)| {
                component
                    .known_values
                    .iter()
                    .map(|case| (case.source_id, case.target_value.clone()))
                    .collect()
            }),
        })
    }

    fn project_member(
        &self,
        member: RawNode<'_>,
        value_ref: String,
    ) -> Result<(Value, Value), Refusal> {
        const FIELDS: [(&str, &str, &str); 3] = [
            ("algorithm", "algorithm_label", "unmapped_algorithm_code"),
            ("encoding", "encoding_label", "unmapped_encoding_code"),
            (
                "serialization",
                "serialization_label",
                "unmapped_serialization_code",
            ),
        ];
        let reported = self
            .parser
            .read(Some(member))
            .map_err(|_| Refusal::SourceValue)?
            .ok_or(Refusal::SourceValue)?;
        let value = reported.value.string().ok_or(Refusal::SourceValue)?;
        let mut observed = json!({"value_ref":value_ref});
        for (((normalized, label, unmapped), known), pair) in
            FIELDS.into_iter().zip(&self.known).zip(reported.pairs)
        {
            if let Some(code) = pair.code {
                if matches!(code, 0 | 99) {
                    observed[unmapped] = json!(code);
                } else {
                    observed[normalized] = json!(known.get(&code).ok_or(Refusal::SourceValue)?);
                }
            }
            if let Some(text) = pair.label.and_then(RawNode::string) {
                observed[label] = json!(text);
            }
        }
        Ok((json!(value), observed))
    }

    pub(super) fn stage_container(
        &self,
        proxy: RawNode<'_>,
        relay: usize,
        hash_index: usize,
    ) -> Result<Option<(Value, Value)>, Refusal> {
        let Some(hash) = proxy
            .get("container")
            .and_then(|container| container.get("hash"))
        else {
            return Ok(None);
        };
        let (value, mut observed) =
            self.project_member(hash, format!("/related/{relay}/hash/{hash_index}"))?;
        observed["source_context"] = json!("proxy");
        Ok(Some((value, observed)))
    }

    pub(super) fn stage(
        &self,
        proxy: RawNode<'_>,
        relay: usize,
        first: usize,
    ) -> Result<Option<Projected>, Refusal> {
        const MAX_FINGERPRINTS: usize = 4096;
        let Some(array) = proxy.get("fingerprints") else {
            return Ok(None);
        };
        let members = array.items().ok_or(Refusal::SourceValue)?;
        let count = members.len();
        if count > MAX_FINGERPRINTS || first.checked_add(count).is_none() {
            return Err(Refusal::OutputLimit);
        }
        let mut result = Projected {
            hashes: Vec::with_capacity(count),
            references: Vec::with_capacity(count),
            observations: Vec::with_capacity(count),
        };
        let owner = format!("/related/{relay}");
        for (index, member) in members.enumerate() {
            let (value, mut observed) =
                self.project_member(member, format!("{owner}/hash/{index}"))?;
            observed["source_context"] = json!("proxy");
            observed["proxy_ref"] = json!(owner);
            result.hashes.push(value);
            let index = first + index;
            result.references.push(json!(format!(
                "/ecspect/target/endpoint_fingerprint/{index}"
            )));
            result.observations.push(observed);
        }
        Ok(Some(result))
    }
}
