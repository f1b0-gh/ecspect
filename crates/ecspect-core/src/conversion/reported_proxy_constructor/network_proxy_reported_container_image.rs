//! Preserve reported Image facts on the same native Container occurrence.
use super::{
    network_proxy_reported_container_image_path, network_proxy_reported_container_image_tags,
};
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Map, Value, json};

pub(super) struct Image {
    pub(super) native: Value,
    pub(super) observation: Value,
    pub(super) labels: Option<Value>,
    pub(super) file: Option<Value>,
}

pub(super) fn stage(
    image: RawNode<'_>,
    container_index: usize,
    legacy_tag: Option<&str>,
    file_index: usize,
    observation_index: usize,
) -> Result<Image, Refusal> {
    let mut members = image.members().ok_or(Refusal::SourceValue)?;
    if members.any(|(name, _)| {
        !matches!(
            name,
            "uid" | "uid_numeric" | "name" | "tag" | "labels" | "tags" | "path"
        )
    }) {
        return Err(Refusal::Representation);
    }
    let uid = image
        .get("uid")
        .and_then(RawNode::string)
        .filter(|value| !value.trim().is_empty())
        .ok_or(Refusal::SourceValue)?;
    let owner = format!("/container/{container_index}/image");
    let mut native = Map::from_iter([("id".into(), json!(uid))]);
    let mut observation = Map::from_iter([("uid_ref".into(), json!(format!("{owner}/id")))]);
    if let Some(number) = image.get("uid_numeric") {
        let exact = number
            .number()
            .and_then(|value| value.as_i64())
            .ok_or(Refusal::SourceValue)?;
        if exact.to_string() != uid {
            return Err(Refusal::Representation);
        }
        observation.insert("uid_numeric_ref".into(), json!(format!("{owner}/id")));
    }
    if let Some(name) = image.get("name") {
        native.insert(
            "name".into(),
            json!(name.string().ok_or(Refusal::SourceValue)?),
        );
        observation.insert("name_ref".into(), json!(format!("{owner}/name")));
    }

    let mut tags: Vec<&str> = legacy_tag.into_iter().collect();
    if let Some(tag) = image.get("tag") {
        let index = tags.len();
        tags.push(tag.string().ok_or(Refusal::SourceValue)?);
        observation.insert("tag_ref".into(), json!(format!("{owner}/tag/{index}")));
    }
    if !tags.is_empty() {
        native.insert("tag".into(), json!(tags));
    }
    if let Some(labels) = image.get("labels") {
        let labels = labels
            .items()
            .ok_or(Refusal::SourceValue)?
            .map(|value| value.string().ok_or(Refusal::SourceValue))
            .collect::<Result<Vec<_>, _>>()?;
        observation.insert("atomic_labels".into(), json!(labels));
    }
    let labels = if let Some(tags) = image.get("tags") {
        let (labels, tags) =
            network_proxy_reported_container_image_tags::stage(tags, container_index)?;
        observation.insert("tags".into(), tags);
        Some(labels)
    } else {
        None
    };
    let file = if let Some(path) = image.get("path") {
        let path = network_proxy_reported_container_image_path::stage(
            path,
            file_index,
            observation_index,
        )?;
        observation.insert("proxy_file_ref".into(), json!(path.file_ref));
        observation.insert("proxy_path_ref".into(), json!(path.path_ref));
        Some(path.native)
    } else {
        None
    };
    Ok(Image {
        native: Value::Object(native),
        observation: Value::Object(observation),
        labels,
        file,
    })
}
