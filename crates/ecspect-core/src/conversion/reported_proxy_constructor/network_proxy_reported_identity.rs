//! Stage the reported identity records and reciprocal links for one proxy hop.
use super::{Refusal, uid_pair};
use crate::raw_document::RawNode;
use serde_json::{Map, Value, json};

pub(super) struct ReportedIdentities {
    pub refs: Map<String, Value>,
    pub targets: Vec<Value>,
}

fn reported_text<'a>(owner: RawNode<'a>, key: &str) -> Result<Option<&'a str>, Refusal> {
    owner
        .get(key)
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()
}

impl ReportedIdentities {
    pub(super) fn stage(
        owner: RawNode<'_>,
        related_index: usize,
        first_target_index: usize,
    ) -> Result<Self, Refusal> {
        let [uid, uid_numeric] = uid_pair::checked_values(owner, false, false)?;
        let roles = [
            (
                "proxy_reported_endpoint",
                "reported_endpoint_ref",
                uid.and_then(|node| node.string()),
                None,
            ),
            (
                "proxy_reported_service",
                "reported_service_ref",
                None,
                reported_text(owner, "svc_name")?,
            ),
            (
                "proxy_reported_instance",
                "reported_instance_ref",
                reported_text(owner, "instance_uid")?,
                None,
            ),
            (
                "proxy_reported_interface",
                "reported_interface_ref",
                reported_text(owner, "interface_uid")?,
                reported_text(owner, "interface_name")?,
            ),
        ];
        let mut refs = Map::new();
        let mut targets = Vec::new();
        let parent_ref = format!("/related/{related_index}");
        for (role, field, id, name) in roles {
            if id.is_none() && name.is_none() {
                continue;
            }
            let index = first_target_index
                .checked_add(targets.len())
                .ok_or(Refusal::OutputLimit)?;
            let mut target = Map::new();
            let mut context = json!({"role": role, "proxy_parent_ref": parent_ref});
            if role == "proxy_reported_endpoint"
                && let Some(number) = uid_numeric
                    .and_then(|node| node.number())
                    .and_then(|number| number.as_i64())
            {
                context["proxy_uid_numeric_decimal"] = json!(number.to_string());
            }
            if let Some(id) = id {
                target.insert("id".into(), json!(id));
            }
            if let Some(name) = name {
                target.insert("name".into(), json!(name));
            }
            target.insert("ecspect".into(), json!({"context": context}));
            refs.insert(field.into(), json!(format!("/entity/target/{index}")));
            targets.push(Value::Object(target));
        }
        Ok(Self { refs, targets })
    }
}
