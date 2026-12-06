//! Event-origin cloud facts. Inventory cloud requires a separate resource binding.
use super::{Error, Refusal, SourceObjectSelector, invalid, source_text};
use crate::{
    packages::transition::edit::{LocatedEdit, Segment, render_at},
    raw_document::{Kind, RawDocument, RawNode},
    validation::ValidationPlan,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) const ROOT: &str = "cloud";
pub(super) const GROUP: &str = "event_origin_cloud";
pub(crate) const MEMBERS: [(&str, &[&str]); 4] = [
    ("provider", &["provider"]),
    ("region", &["region"]),
    ("zone", &["availability_zone"]),
    ("project_uid", &["project", "id"]),
];

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CloudOriginGroup {
    pub id: String,
    pub meaning: String,
}

pub(super) fn optional_group<'de, D>(deserializer: D) -> Result<Option<CloudOriginGroup>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    CloudOriginGroup::deserialize(deserializer).map(Some)
}

pub(crate) fn descriptions(
    group: Option<&CloudOriginGroup>,
    reference: &Value,
    class: &str,
) -> Result<std::collections::BTreeMap<String, String>, Error> {
    let Some(group) = group else {
        return Ok(std::collections::BTreeMap::new());
    };
    group.check()?;
    let root = &reference["classes"][class]["attributes"][ROOT]["description"];
    let mut result = std::collections::BTreeMap::new();
    for (path, description) in
        std::iter::once((ROOT.to_owned(), root)).chain(MEMBERS.iter().map(|(source, _)| {
            (
                format!("{ROOT}.{source}"),
                &reference["objects"][ROOT]["attributes"][source]["description"],
            )
        }))
    {
        let description = description
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| invalid("missing pinned Cloud source description"))?;
        result.insert(path, description.to_owned());
    }
    Ok(result)
}

impl CloudOriginGroup {
    pub(super) fn check(&self) -> Result<(), Error> {
        if self.id != GROUP
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
            || self.meaning.chars().any(char::is_control)
        {
            return Err(invalid("cloud origin requires bounded semantic provenance"));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct CloudOriginResult {
    pub fields: Vec<(&'static str, String)>,
    pub unconverted_source_paths: Vec<String>,
    pub unrecognized_members: usize,
}

pub(super) struct Prepared {
    source: SourceObjectSelector,
    declared_members: std::collections::BTreeSet<String>,
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let source = SourceObjectSelector::from_reference(reference, class, &[ROOT])?;
        let source_attr = &reference["classes"][class]["attributes"][ROOT];
        if source.object_type() != ROOT
            || !source.is_singleton()
            || source_attr["profiles"] != serde_json::json!(["cloud"])
            || source_attr["requirement"] != "required"
            || reference["profiles"]["cloud"]["name"] != "cloud"
        {
            return Err(invalid(
                "origin cloud requires the pinned source cloud profile",
            ));
        }
        let object = &reference["objects"][ROOT];
        let attrs = object["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing OCSF cloud members"))?;
        if object.get("constraints").is_some()
            || attrs
                .values()
                .filter(|row| row["requirement"] == "required")
                .count()
                != 1
            || attrs
                .get("provider")
                .is_none_or(|row| row["requirement"] != "required")
        {
            return Err(invalid("cloud source presence contract changed"));
        }
        for (member, target) in MEMBERS {
            let attr = attrs
                .get(member)
                .ok_or_else(|| invalid("missing cloud source member"))?;
            if !source_text::scalar(reference, attr) || attr.get("enum").is_some() {
                return Err(invalid("cloud source requires scalar keyword facts"));
            }
            let path = format!("{ROOT}.{}", target.join("."));
            for plan in plans {
                if !plan.object_selector(ROOT)?.is_singleton()
                    || !plan.context_witness_scalar(&path, "keyword")
                {
                    return Err(invalid("expected a declared event-origin cloud text field"));
                }
            }
        }
        Ok(Self {
            source,
            declared_members: attrs.keys().cloned().collect(),
        })
    }

    pub(super) fn project(
        &self,
        input: &RawDocument<'_>,
        context: &RawDocument<'_>,
    ) -> Result<Option<(String, CloudOriginResult)>, Refusal> {
        let selected = self
            .source
            .select(input)
            .map_err(|_| Refusal::SourceValue)?;
        let profile = has_cloud_profile(input.root())?;
        let occurrence = match selected.occurrences.as_slice() {
            [] if !profile => return Ok(None),
            [source] if source.pointer == "/cloud" => source.value,
            _ => return Err(Refusal::SourceValue),
        };
        let mut facts = Vec::new();
        for (name, target) in MEMBERS {
            if let Some(value) = occurrence.get(name) {
                if !value.string().is_some_and(|text| !text.trim().is_empty()) {
                    return Err(Refusal::SourceValue);
                }
                facts.push((name, target, value));
            } else if name == "provider" {
                return Err(Refusal::SourceValue);
            }
        }
        let root = context.root();
        let owner = root.get(ROOT);
        let replay = owner.is_some_and(|value| {
            value.members().is_some_and(|members| {
                members
                    .into_iter()
                    .any(|(key, _)| !matches!(key, "origin" | "target"))
            })
        });
        if owner.is_some_and(|node| node.kind() != Kind::Object) {
            return Err(Refusal::ContextShape);
        }
        if replay {
            let owner = owner.ok_or(Refusal::ContextShape)?;
            // Existing origin facts represent an independently observed context.
            // Accept a complete matching projection and leave that context intact.
            if !facts.iter().all(|(_, keys, value)| {
                keys.iter()
                    .try_fold(owner, |node, key| node.get(key))
                    .and_then(RawNode::string)
                    == value.string()
            }) {
                return Err(Refusal::TargetConflict);
            }
        }
        let mut unconverted_source_paths = Vec::new();
        let mut unrecognized_members = 0;
        for (name, _) in occurrence.members().ok_or(Refusal::SourceValue)? {
            if MEMBERS.iter().any(|(member, _)| *member == name) {
                continue;
            }
            if self.declared_members.contains(name) {
                unconverted_source_paths.push(format!("{ROOT}.{name}"));
            } else {
                unrecognized_members += 1;
            }
        }
        let fields = facts
            .iter()
            .map(|(name, keys, _)| (*name, format!("{ROOT}.{}", keys.join("."))))
            .collect();
        let candidate = if replay {
            context
                .write_compact()
                .map_err(|_| Refusal::Representation)?
        } else {
            let paths: Vec<Vec<_>> = facts
                .iter()
                .map(|(_, keys, _)| {
                    std::iter::once(Segment::Key(ROOT))
                        .chain(keys.iter().copied().map(Segment::Key))
                        .collect()
                })
                .collect();
            let edits = facts
                .iter()
                .zip(&paths)
                .map(|((_, _, value), path)| LocatedEdit {
                    value: *value,
                    target: path,
                })
                .collect::<Vec<_>>();
            render_at(root, &edits)
                .map_err(|_| Refusal::Representation)?
                .ok_or(Refusal::OutputLimit)?
        };
        Ok(Some((
            candidate,
            CloudOriginResult {
                fields,
                unconverted_source_paths,
                unrecognized_members,
            },
        )))
    }
}

fn has_cloud_profile(root: RawNode<'_>) -> Result<bool, Refusal> {
    let Some(metadata) = root.get("metadata") else {
        return Ok(false);
    };
    if metadata.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    let Some(profiles) = metadata.get("profiles") else {
        return Ok(false);
    };
    let entries = profiles.items().ok_or(Refusal::SourceValue)?;
    let mut cloud = false;
    for entry in entries {
        let profile = entry.string().ok_or(Refusal::SourceValue)?;
        cloud |= profile == "cloud";
    }
    Ok(cloud)
}
