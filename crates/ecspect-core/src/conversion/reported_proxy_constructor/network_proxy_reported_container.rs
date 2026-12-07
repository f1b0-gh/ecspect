//! Stage a relay-local Container observation and independent ECS Container.
use super::network_proxy_reported_container_image;
use super::network_proxy_reported_container_image_tags;
use super::network_proxy_reported_container_orchestrator;
use super::network_proxy_reported_fingerprints::Fingerprints;
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};
use serde_json::{Map, Value, json};

const NATIVE_TEXT: [(&str, &str, &str); 3] = [
    ("uid", "id", "uid_ref"),
    ("name", "name", "name_ref"),
    ("runtime", "runtime", "runtime_ref"),
];

pub(super) struct Container {
    pub(super) native: Value,
    pub(super) observation: Value,
    pub(super) reference: String,
    pub(super) file: Option<Value>,
}

fn text(value: RawNode<'_>) -> Result<&str, Refusal> {
    value.string().ok_or(Refusal::SourceValue)
}

pub(super) fn stage(
    relay: RawNode<'_>,
    relay_index: usize,
    native_index: usize,
    observation_index: usize,
    file_index: usize,
    fingerprint: Option<Value>,
    orchestrator_ref: Option<&str>,
) -> Result<Option<Container>, Refusal> {
    let Some(container) = relay.get("container") else {
        return Ok(None);
    };
    let mut members = container.members().ok_or(Refusal::SourceValue)?;
    if members.any(|(name, _)| {
        !matches!(
            name,
            "uid"
                | "name"
                | "runtime"
                | "network_driver"
                | "size"
                | "labels"
                | "tag"
                | "image"
                | "hash"
                | "orchestrator"
                | "pod_uuid"
                | "tags"
        )
    }) {
        return Err(Refusal::Representation);
    }

    if container.get("hash").is_some() != fingerprint.is_some() {
        return Err(Refusal::Association);
    }
    let reports_orchestrator =
        container.get("orchestrator").is_some() || container.get("pod_uuid").is_some();
    if reports_orchestrator != orchestrator_ref.is_some() {
        return Err(Refusal::Association);
    }
    let native_ref = format!("/container/{native_index}");
    let mut native = Map::new();
    let mut observation = Map::from_iter([
        ("native_ref".into(), json!(native_ref)),
        ("proxy_ref".into(), json!(format!("/related/{relay_index}"))),
    ]);
    for (source, target, reference) in NATIVE_TEXT {
        if let Some(value) = container.get(source) {
            let value = text(value)?;
            if matches!(source, "uid" | "name") && value.trim().is_empty() {
                return Err(Refusal::SourceValue);
            }
            native.insert(target.into(), json!(value));
            observation.insert(reference.into(), json!(format!("{native_ref}/{target}")));
        }
    }
    if !native.contains_key("id") && !native.contains_key("name") {
        return Err(Refusal::SourceValue);
    }
    if let Some(driver) = container.get("network_driver") {
        observation.insert("network_driver".into(), json!(text(driver)?));
    }
    if let Some(size) = container.get("size") {
        let size = size
            .number()
            .and_then(|value| value.as_i64())
            .filter(|value| *value >= 0)
            .ok_or(Refusal::SourceValue)?;
        observation.insert("image_size".into(), json!(size));
    }
    if let Some(labels) = container.get("labels") {
        let labels = labels
            .items()
            .filter(|_| labels.kind() == Kind::Array)
            .ok_or(Refusal::SourceValue)?
            .map(text)
            .collect::<Result<Vec<_>, _>>()?;
        observation.insert("atomic_labels".into(), json!(labels));
    }
    let legacy_tag = container.get("tag").map(text).transpose()?;
    if legacy_tag.is_some() {
        observation.insert("tag_ref".into(), json!(format!("{native_ref}/image/tag/0")));
    }
    let file = if let Some(image) = container.get("image") {
        let image = network_proxy_reported_container_image::stage(
            image,
            native_index,
            legacy_tag,
            file_index,
            observation_index,
        )?;
        native.insert("image".into(), image.native);
        observation.insert("image".into(), image.observation);
        if let Some(labels) = image.labels {
            native.insert("labels".into(), labels);
        }
        image.file
    } else {
        if let Some(tag) = legacy_tag {
            native.insert("image".into(), json!({"tag":[tag]}));
        }
        None
    };
    if let Some(tags) = container.get("tags") {
        let labels = match native.remove("labels") {
            None => Map::new(),
            Some(Value::Object(labels)) => labels,
            Some(_) => return Err(Refusal::ContextShape),
        };
        let (labels, references) =
            network_proxy_reported_container_image_tags::append(tags, native_index, labels)?;
        native.insert("labels".into(), labels);
        observation.insert("proxy_tags".into(), references);
    }
    if let Some(reference) = orchestrator_ref {
        observation.insert("proxy_orchestrator_ref".into(), json!(reference));
    }
    if let Some(fingerprint) = fingerprint {
        observation.insert("fingerprint".into(), fingerprint);
    }
    Ok(Some(Container {
        native: Value::Object(native),
        observation: Value::Object(observation),
        reference: format!("/ecspect/target/container_observation/{observation_index}"),
        file,
    }))
}

/// Append to a private candidate. The complete native selection must validate
/// the result before publication, including references to a promoted scalar.
pub(super) fn append_to_relay(
    mut candidate: Value,
    relay: RawNode<'_>,
    relay_index: usize,
    fingerprints: &Fingerprints,
) -> Result<Value, Refusal> {
    let Some(container_raw) = relay.get("container") else {
        return Ok(candidate);
    };

    let native_count = match candidate.get("container") {
        None => 0,
        Some(Value::Object(_)) => 1,
        Some(Value::Array(rows)) => rows.len(),
        Some(_) => return Err(Refusal::ContextShape),
    };
    let observation_path = "/ecspect/target/container_observation";
    let observation_count = match candidate.pointer(observation_path) {
        None => 0,
        Some(Value::Array(rows)) => rows.len(),
        Some(_) => return Err(Refusal::ContextShape),
    };
    let file_count = match candidate.get("file") {
        None => 0,
        Some(Value::Object(_)) => 1,
        Some(Value::Array(rows)) => rows.len(),
        Some(_) => return Err(Refusal::ContextShape),
    };
    let relay_path = format!("/related/{relay_index}");
    let hash_index = match candidate.pointer(&format!("{relay_path}/hash")) {
        None => 0,
        Some(Value::Array(hashes)) => hashes.len(),
        Some(_) => return Err(Refusal::ContextShape),
    };
    let (hash, fingerprint) = fingerprints
        .stage_container(relay, relay_index, hash_index)?
        .map_or((None, None), |(hash, fingerprint)| {
            (Some(hash), Some(fingerprint))
        });
    let orchestrator_count = match candidate.get("orchestrator") {
        None => 0,
        Some(Value::Object(_)) => 1,
        Some(Value::Array(rows)) => rows.len(),
        Some(_) => return Err(Refusal::ContextShape),
    };
    let orchestrator_observations =
        match candidate.pointer("/ecspect/target/proxy_orchestrator_observation") {
            None => 0,
            Some(Value::Array(rows)) => rows.len(),
            Some(_) => return Err(Refusal::ContextShape),
        };
    let orchestrator = network_proxy_reported_container_orchestrator::stage(
        container_raw,
        orchestrator_count,
        observation_count,
        orchestrator_observations,
    )?;
    let Some(staged) = stage(
        relay,
        relay_index,
        native_count,
        observation_count,
        file_count,
        fingerprint,
        orchestrator.as_ref().map(|value| value.reference.as_str()),
    )?
    else {
        return Ok(candidate);
    };
    let related = candidate
        .pointer_mut(&format!("/related/{relay_index}/ecspect/proxy"))
        .and_then(Value::as_object_mut)
        .ok_or(Refusal::Association)?;
    if related.get("context").and_then(Value::as_str) != Some("proxy_address")
        || related.contains_key("container_ref")
    {
        return Err(Refusal::TargetConflict);
    }
    related.insert("container_ref".into(), json!(staged.reference));
    if let Some(hash) = hash {
        candidate
            .pointer_mut(&relay_path)
            .and_then(Value::as_object_mut)
            .ok_or(Refusal::Association)?
            .entry("hash")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(Refusal::ContextShape)?
            .push(hash);
    }

    let root = candidate.as_object_mut().ok_or(Refusal::ContextShape)?;
    let pool = root.entry("container").or_insert_with(|| json!([]));
    if pool.is_object() {
        *pool = json!([std::mem::take(pool)]);
    }
    pool.as_array_mut()
        .ok_or(Refusal::ContextShape)?
        .push(staged.native);

    if let Some(file) = staged.file {
        let files = root.entry("file").or_insert_with(|| json!([]));
        if files.is_object() {
            *files = json!([std::mem::take(files)]);
        }
        files
            .as_array_mut()
            .ok_or(Refusal::ContextShape)?
            .push(file);
    }
    let orchestrator_observation = if let Some(value) = orchestrator {
        let records = root.entry("orchestrator").or_insert_with(|| json!([]));
        if records.is_object() {
            *records = json!([std::mem::take(records)]);
        }
        records
            .as_array_mut()
            .ok_or(Refusal::ContextShape)?
            .push(value.native);
        Some(value.observation)
    } else {
        None
    };
    let mut owner = root;
    for field in ["ecspect", "target"] {
        owner = owner
            .entry(field)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or(Refusal::ContextShape)?;
    }
    owner
        .entry("container_observation")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or(Refusal::ContextShape)?
        .push(staged.observation);
    if let Some(observation) = orchestrator_observation {
        owner
            .entry("proxy_orchestrator_observation")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(Refusal::ContextShape)?
            .push(observation);
    }
    Ok(candidate)
}
