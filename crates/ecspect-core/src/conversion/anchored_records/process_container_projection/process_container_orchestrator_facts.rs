//! Preserve the reported orchestrator and execution unit on one native occurrence.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};

pub(crate) const POOL: &str = "orchestrator";
pub(crate) const POD_CASE: &str = "orchestrator_resource";
pub(crate) const MEMBERS: [(&str, &str, &str, &str); 2] = [
    (
        "orchestrator",
        "type",
        "orchestrator_ref",
        "container_orchestrator",
    ),
    (
        "pod_uuid",
        "resource.id",
        "pod_uid_ref",
        "container_targeted_execution_unit",
    ),
];

pub(super) struct Reported<'a> {
    kind: Option<&'a str>,
    unit: Option<&'a str>,
}

pub(super) struct Projection {
    pub(super) native: Value,
    pub(super) references: Map<String, Value>,
}

pub(super) fn read(container: RawNode<'_>) -> Result<Option<Reported<'_>>, Refusal> {
    let read = |key| {
        container
            .get(key)
            .map(|value| {
                value
                    .string()
                    .filter(|text| !text.trim().is_empty())
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()
    };
    let kind = read("orchestrator")?;
    let unit = read("pod_uuid")?;
    Ok((kind.is_some() || unit.is_some()).then_some(Reported { kind, unit }))
}

impl Reported<'_> {
    pub(super) fn render(self, pointer: &str, budget: &mut usize) -> Result<Projection, Refusal> {
        let mut native = Map::new();
        let mut references = Map::new();
        for ((_, target, field, _), reported) in MEMBERS.into_iter().zip([self.kind, self.unit]) {
            if let Some(value) = reported {
                *budget = budget
                    .checked_sub(value.len() + pointer.len() + target.len() + 128)
                    .ok_or(Refusal::OutputLimit)?;
                references.insert(
                    field.into(),
                    json!(format!("{pointer}/{}", target.replace('.', "/"))),
                );
                if target == "type" {
                    native.insert(target.into(), json!(value));
                } else {
                    native.insert("resource".into(), json!({"id":value}));
                    references.insert("pod_binding".into(), json!(POD_CASE));
                }
            }
        }
        Ok(Projection {
            native: Value::Object(native),
            references,
        })
    }
}
