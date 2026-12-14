//! Stage the orchestrator and execution unit reported by one Proxy container.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};

pub(super) struct Orchestrator {
    pub(super) native: Value,
    pub(super) observation: Value,
    pub(super) reference: String,
}

pub(super) fn stage(
    container: RawNode<'_>,
    orchestrator_index: usize,
    observation_index: usize,
    witness_index: usize,
) -> Result<Option<Orchestrator>, Refusal> {
    let source_type = container.get("orchestrator").map(nonempty).transpose()?;
    let unit = container.get("pod_uuid").map(nonempty).transpose()?;
    if source_type.is_none() && unit.is_none() {
        return Ok(None);
    }
    let pointer = format!("/orchestrator/{orchestrator_index}");
    let backlink = format!("/ecspect/target/container_observation/{observation_index}");
    let mut native = json!({});
    let mut observation = json!({"container_ref":backlink, "native_ref":pointer});
    if let Some(value) = source_type {
        native["type"] = json!(value);
        observation["type_ref"] = json!(format!("{pointer}/type"));
    }
    // A pod UUID can denote an equivalent non-Kubernetes execution unit.
    if let Some(value) = unit {
        native["resource"] = json!({"id":value});
        observation["execution_unit_ref"] = json!(format!("{pointer}/resource/id"));
    }
    Ok(Some(Orchestrator {
        native,
        observation,
        reference: format!("/ecspect/target/proxy_orchestrator_observation/{witness_index}"),
    }))
}

fn nonempty(value: RawNode<'_>) -> Result<&str, Refusal> {
    value
        .string()
        .filter(|value| !value.trim().is_empty())
        .ok_or(Refusal::SourceValue)
}
