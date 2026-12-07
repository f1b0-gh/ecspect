//! Typed container facts scoped to an existing peer observation.
use super::super::source_presence;
use super::{Error, RawNode, Refusal, ValidationPlan, Value, invalid};
use crate::validation::LinkedRecordValue;
use serde_json::value::RawValue;

const POSITIONS: &[(&str, &str)] = &[
    ("container", "container"),
    ("container.hash", "container.hash"),
    ("container.hash.algorithm", "container.hash.algorithm"),
    ("container.hash.algorithm_id", "container.hash.algorithm_id"),
    ("container.hash.encoding", "container.hash.encoding"),
    ("container.hash.encoding_id", "container.hash.encoding_id"),
    (
        "container.hash.serialization",
        "container.hash.serialization",
    ),
    (
        "container.hash.serialization_id",
        "container.hash.serialization_id",
    ),
    ("container.hash.value", "container.hash.value"),
    ("container.image", "container.image"),
    ("container.image.labels", "container.image.labels"),
    ("container.image.name", "container.image.name"),
    ("container.image.path", "container.image.path"),
    ("container.image.tag", "container.image.tag"),
    ("container.image.tags", "container.image.tags"),
    ("container.image.tags[].name", "container.image.tags.name"),
    ("container.image.tags[].value", "container.image.tags.value"),
    (
        "container.image.tags[].values",
        "container.image.tags.values",
    ),
    ("container.image.uid", "container.image.uid"),
    ("container.image.uid_numeric", "container.image.uid_numeric"),
    ("container.labels", "container.labels"),
    ("container.name", "container.name"),
    ("container.network_driver", "container.network_driver"),
    ("container.orchestrator", "container.orchestrator"),
    ("container.pod_uuid", "container.pod_uuid"),
    ("container.runtime", "container.runtime"),
    ("container.size", "container.size"),
    ("container.tag", "container.tag"),
    ("container.tags", "container.tags"),
    ("container.tags[].name", "container.tags.name"),
    ("container.tags[].value", "container.tags.value"),
    ("container.tags[].values", "container.tags.values"),
    ("container.uid", "container.uid"),
];
const TAG_MEMBERS: &[(&str, LinkedRecordValue<'static>)] = &[
    ("name", LinkedRecordValue::Text),
    ("value", LinkedRecordValue::Text),
    ("values", LinkedRecordValue::TextArray),
];
const TAG_ARRAY: LinkedRecordValue<'static> = LinkedRecordValue::ObjectArray(TAG_MEMBERS);
const DOMAINS: &[(&str, LinkedRecordValue<'static>)] = &[
    ("container.hash.algorithm", LinkedRecordValue::Text),
    ("container.hash.algorithm_id", LinkedRecordValue::Integer),
    ("container.hash.encoding", LinkedRecordValue::Text),
    ("container.hash.encoding_id", LinkedRecordValue::Integer),
    ("container.hash.serialization", LinkedRecordValue::Text),
    (
        "container.hash.serialization_id",
        LinkedRecordValue::Integer,
    ),
    ("container.hash.value", LinkedRecordValue::Text),
    ("container.image.labels", LinkedRecordValue::TextArray),
    ("container.image.name", LinkedRecordValue::Text),
    ("container.image.path", LinkedRecordValue::Text),
    ("container.image.tag", LinkedRecordValue::Text),
    ("container.image.tags", TAG_ARRAY),
    ("container.image.uid", LinkedRecordValue::Text),
    ("container.image.uid_numeric", LinkedRecordValue::Integer),
    ("container.labels", LinkedRecordValue::TextArray),
    ("container.name", LinkedRecordValue::Text),
    ("container.network_driver", LinkedRecordValue::Text),
    ("container.orchestrator", LinkedRecordValue::Text),
    ("container.pod_uuid", LinkedRecordValue::Text),
    ("container.runtime", LinkedRecordValue::Text),
    ("container.size", LinkedRecordValue::Integer),
    ("container.tag", LinkedRecordValue::Text),
    ("container.tags", TAG_ARRAY),
    ("container.uid", LinkedRecordValue::Text),
];

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    POSITIONS.iter().copied()
}

pub(super) struct Plan(source_presence::Plan);

impl Plan {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let attr = &reference["objects"]["network_endpoint"]["attributes"]["container"];
        if attr["object_type"] != "container"
            || attr["type"] != "object_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid("reported peer container declaration differs"));
        }
        let source = source_presence::Plan::compile_projection(
            reference,
            "container",
            &[("image", "uid_numeric", "uid")],
        )?;
        Ok(Self(source))
    }

    pub(super) fn collect(
        &self,
        source: RawNode<'_>,
        paths: &mut Vec<String>,
    ) -> Result<Box<RawValue>, Refusal> {
        self.0.validate(source).map_err(|_| Refusal::SourceValue)?;
        let blank = |node: RawNode<'_>| node.string().is_some_and(|value| value.trim().is_empty());
        if ["uid", "name"]
            .iter()
            .any(|key| source.get(key).is_some_and(blank))
            || source
                .get("size")
                .is_some_and(|n| n.number().and_then(|n| n.as_u64()).is_none())
        {
            return Err(Refusal::SourceValue);
        }
        if let Some(image) = source.get("image") {
            let uid = image
                .get("uid")
                .and_then(RawNode::string)
                .filter(|value| !value.trim().is_empty())
                .ok_or(Refusal::SourceValue)?;
            if let Some(number) = image.get("uid_numeric")
                && number.number().and_then(|n| n.as_i64()) != uid.parse::<i64>().ok()
            {
                return Err(Refusal::SourceValue);
            }
        }
        collect_paths(source, "container", paths);
        let encoded = source.write_compact().map_err(|_| Refusal::OutputLimit)?;
        RawValue::from_string(encoded).map_err(|_| Refusal::Representation)
    }
}

fn collect_paths(value: RawNode<'_>, path: &str, paths: &mut Vec<String>) {
    paths.push(path.into());
    if let Some(members) = value.members() {
        for (field, child) in members {
            collect_paths(child, &format!("{path}/{field}"), paths);
        }
    } else if let Some(items) = value.items() {
        for (index, item) in items.enumerate() {
            if item.members().is_some() {
                collect_paths(item, &format!("{path}/{index}"), paths);
            }
        }
    }
}

pub(super) fn validate_native(
    native: &ValidationPlan,
    selectors: &[(&str, Option<&str>)],
) -> Result<(), Error> {
    if DOMAINS.iter().any(|(path, domain)| {
        !native.linked_record_value(
            super::POOL,
            &format!("{}.{path}", super::reported_details::OWNER),
            selectors,
            *domain,
        )
    }) {
        return Err(invalid(
            "reported peer container needs typed native authority",
        ));
    }
    Ok(())
}
