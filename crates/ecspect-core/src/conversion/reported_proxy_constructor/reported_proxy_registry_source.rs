//! Select the exact OCSF Proxy root and ordered recursive relay occurrences.
use super::super::{Error, SourceObjectSelector, invalid, source_presence, uid_pair};
use crate::raw_document::{Kind, Limits, RawDocument, RawNode};
use serde_json::Value;

const ROOT: &str = "proxy";
const CHILD: &str = "proxy_endpoint";
const PROXY: &str = "network_proxy";

pub(super) struct Source {
    root: SourceObjectSelector,
    presence: source_presence::Plan,
}

pub(super) struct Occurrence<'a> {
    pub(super) pointer: String,
    pub(super) value: RawNode<'a>,
}

pub(super) struct Selection<'a> {
    pub(super) relay: Vec<Occurrence<'a>>,
    pub(super) absent: Vec<String>,
}

impl Source {
    pub(super) fn compile(reference: &Value, class: &str) -> Result<Self, Error> {
        let edge = |attribute: &Value| {
            attribute["type"] == "object_t"
                && attribute["object_type"] == PROXY
                && matches!(attribute.get("is_array"), None | Some(Value::Bool(false)))
                && matches!(
                    attribute["requirement"].as_str(),
                    Some("optional" | "recommended")
                )
        };
        if !edge(&reference["classes"][class]["attributes"][ROOT])
            || !edge(&reference["objects"][PROXY]["attributes"][CHILD])
            || !uid_pair::anchored_pair_attributes(
                reference,
                &reference["objects"][PROXY]["attributes"],
            )
        {
            return Err(invalid(
                "Proxy root and recursive child must be scalar network_proxy objects",
            ));
        }
        Ok(Self {
            root: SourceObjectSelector::from_reference(reference, class, &[ROOT])?,
            presence: source_presence::Plan::compile_with_record_domains(reference, PROXY)?,
        })
    }

    pub(super) fn select<'a>(&self, document: &'a RawDocument<'_>) -> Result<Selection<'a>, Error> {
        let selected = self.root.select(document)?;
        let mut relay = Vec::new();
        let mut pointer_bytes = 0usize;
        if let [root] = selected.occurrences.as_slice() {
            let mut value = root.value;
            let mut pointer = root.pointer.clone();
            loop {
                if value.kind() != Kind::Object {
                    return Err(invalid(format!(
                        "Proxy occurrence at {pointer} must be a scalar object"
                    )));
                }
                pointer_bytes = pointer_bytes.saturating_add(pointer.len());
                if relay.len() >= 32 || pointer_bytes > Limits::default().max_bytes {
                    return Err(invalid("Proxy occurrence depth or pointer budget exceeded"));
                }
                self.presence.validate(value)?;
                uid_pair::checked_values(value, false, false)
                    .map_err(|_| invalid("Inconsistent Proxy identifier pair"))?;
                relay.push(Occurrence {
                    pointer: pointer.clone(),
                    value,
                });
                let Some(child) = value.get(CHILD) else {
                    break;
                };
                pointer.push('/');
                pointer.push_str(CHILD);
                value = child;
            }
        } else if !selected.occurrences.is_empty() || !selected.empty_collections.is_empty() {
            return Err(invalid("Proxy source requires a scalar root"));
        }
        Ok(Selection {
            relay,
            absent: selected.absent,
        })
    }
}
