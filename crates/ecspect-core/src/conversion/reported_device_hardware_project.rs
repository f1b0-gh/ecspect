//! Retain reported hardware facts on the already selected primary host.

#[path = "reported_processor_carriers.rs"]
pub(crate) mod processor_carriers;

#[path = "reported_device_hardware_uuid.rs"]
pub(crate) mod uuid;

use super::super::{
    EnumerationLabelPolicy, Refusal,
    anchored_records::{
        AnchoredLinkedEnumeration, PreparedLinkedEnumeration, RecordPair, integers,
    },
    invalid,
};
use crate::{
    Error,
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

pub(crate) const SOURCE: &str = "device_hw_info";
pub(crate) const TARGET: &str = "ecspect.target.host_observation.hardware";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextRule {
    pub(crate) source: String,
    pub(crate) target: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rules {
    pub(crate) fields: Vec<TextRule>,
    pub(crate) integers: Vec<integers::AnchoredRecordInteger>,
    pub(crate) architecture: Option<AnchoredLinkedEnumeration>,
    #[serde(default)]
    pub(crate) processor_carriers: bool,
    #[serde(default)]
    pub(crate) uuid_reference: bool,
    #[serde(default)]
    pub(crate) children: Vec<super::super::AnchoredChildCollection>,
    #[serde(skip)]
    child_plans: Option<super::super::anchored_records::hardware_child_plans::HardwareChildPlans>,
    #[serde(skip)]
    architecture_pair: Option<PreparedLinkedEnumeration>,
}

#[derive(Default)]
pub(super) struct Projection {
    pub(super) candidate: Option<String>,
    pub(super) fields: Vec<RecordPair>,
    pub(super) unconverted: Vec<String>,
}

impl Rules {
    pub(super) fn compile(
        declaration: &Value,
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let mut rules: Self = serde_json::from_value(declaration.clone())?;
        let owner = &reference["objects"]["device"]["attributes"]["hw_info"];
        if owner["type"] != "object_t"
            || owner["object_type"] != SOURCE
            || owner["is_array"] == true
            || rules.fields.len() + rules.integers.len() > 32
        {
            return Err(invalid(
                "Config State hardware requires a bounded singleton declaration",
            ));
        }
        let attrs = reference["objects"][SOURCE]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("The pinned hardware object is missing"))?;
        let (mut sources, mut targets) = (BTreeSet::new(), BTreeSet::new());
        for rule in &rules.fields {
            let attr = attrs
                .get(&rule.source)
                .ok_or_else(|| invalid("The pinned hardware text field is missing"))?;
            if attr["type"] != "string_t"
                || attr["is_array"] == true
                || attr.get("enum").is_some()
                || !sources.insert(&rule.source)
                || !targets.insert(&rule.target)
                || rule.target.is_empty()
                || !rule
                    .target
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || !native.occurrence_scalar(&format!("{TARGET}.{}", rule.target), true)
            {
                return Err(invalid(
                    "Config State hardware requires distinct scalar text fields",
                ));
            }
        }
        integers::check_rules(&rules.integers, &mut sources, &mut targets)?;
        integers::prepare_rules(&rules.integers, attrs)?;
        integers::check_target_rules(&rules.integers, TARGET, native)?;
        if let Some(rule) = &rules.architecture {
            rule.check()?;
            if !matches!(rule.label_policy, EnumerationLabelPolicy::RequireCaption)
                || rule.known_caption_as_enum
                || rule.native_detail.is_some()
                || !sources.insert(&rule.source)
                || !sources.insert(&rule.source_label)
                || rule.target_paths().any(|path| !targets.insert(path))
            {
                return Err(invalid(
                    "Hardware architecture requires a distinct strict enum pair",
                ));
            }
            rule.check_targets(native, TARGET, &[], &[])?;
            rules.architecture_pair = Some(PreparedLinkedEnumeration::compile(
                rule,
                &reference["objects"][SOURCE]["attributes"],
            )?);
        }
        if rules.uuid_reference {
            if sources.iter().any(|name| name.as_str() == "uuid")
                || targets.iter().any(|name| name.as_str() == "uuid_ref")
                || rules.children.iter().any(|group| {
                    group.source_collection == "uuid" || group.target_collection == "uuid_ref"
                })
            {
                return Err(invalid("Hardware UUID overlaps another field"));
            }
            uuid::compile(reference, native)?;
        }
        if rules.children.iter().any(|child| {
            !sources.insert(&child.source_collection) || !targets.insert(&child.target_collection)
        }) {
            return Err(invalid("hardware children overlap existing scalar rules"));
        }
        rules.child_plans = Some(
            super::super::anchored_records::hardware_child_plans::HardwareChildPlans::compile(
                std::mem::take(&mut rules.children),
                reference,
                native,
            )?,
        );
        if rules.processor_carriers {
            if processor_carriers::GROUPS.iter().any(|(source, target)| {
                !rules
                    .child_plans
                    .as_ref()
                    .is_some_and(|plans| plans.has_array(source, target))
            }) {
                return Err(invalid(
                    "Processor Device references require both reviewed arrays",
                ));
            }
            processor_carriers::compile(native, TARGET, reference)?;
        }
        Ok(rules)
    }

    pub(crate) fn members(&self) -> impl Iterator<Item = &str> {
        self.fields
            .iter()
            .map(|rule| rule.source.as_str())
            .chain(self.integers.iter().map(|rule| rule.source.as_str()))
            .chain(
                self.architecture
                    .iter()
                    .flat_map(|rule| [rule.source.as_str(), rule.source_label.as_str()]),
            )
    }

    pub(super) fn project(
        &self,
        device: RawNode<'_>,
        source: &str,
        original: &RawDocument<'_>,
        target: &str,
        native: &ValidationPlan,
        source_context: &RawDocument<'_>,
    ) -> Result<Projection, Refusal> {
        let Some(hardware) = device.get("hw_info") else {
            return Ok(Projection::default());
        };
        let members = hardware.members().ok_or(Refusal::SourceValue)?;
        let source = format!("{source}/hw_info");
        let target_path = format!("{target}/hardware");
        let mut budget = Limits::default().max_bytes;
        let mut result = Projection::default();
        let mut values = Map::new();
        for rule in &self.fields {
            if let Some(node) = hardware.get(&rule.source) {
                let text = node.string().ok_or(Refusal::SourceValue)?;
                budget = budget
                    .checked_sub(text.len() + source.len() + target_path.len() + 128)
                    .ok_or(Refusal::OutputLimit)?;
                values.insert(rule.target.clone(), Value::String(text.into()));
                result.fields.push(RecordPair {
                    source: format!("{source}/{}", rule.source),
                    target: format!("{target_path}/{}", rule.target),
                });
            }
        }
        let current = resolve_pointer(original.root(), &target_path);
        for rule in &self.integers {
            if let Some((leaf, value)) = integers::project(
                rule,
                hardware,
                (&source, &target_path),
                &mut result.fields,
                &mut budget,
            )? {
                if rule.targets().any(|other| {
                    other != leaf && current.and_then(|node| node.get(other)).is_some()
                }) {
                    return Err(Refusal::TargetConflict);
                }
                values.insert(leaf.into(), value);
            }
        }
        if let Some((rule, pair)) = self
            .architecture
            .as_ref()
            .zip(self.architecture_pair.as_ref())
        {
            pair.build(
                rule,
                hardware,
                (&source, &target_path),
                (&mut values, &mut result.fields),
                &mut budget,
            )?;
            for (incoming, contrary) in [
                (&rule.target, &rule.target_unmapped),
                (&rule.target_unmapped, &rule.target),
            ] {
                if values.contains_key(incoming)
                    && current.and_then(|node| node.get(contrary)).is_some()
                {
                    return Err(Refusal::TargetConflict);
                }
            }
        }
        if let Some(plans) = &self.child_plans {
            plans.write(
                hardware,
                (&source, &target_path),
                (native, original),
                (&mut values, &mut result.fields, &mut result.unconverted),
                &mut budget,
            )?;
        }
        let claimed: BTreeSet<_> = self
            .members()
            .chain(self.child_plans.iter().flat_map(
                super::super::anchored_records::hardware_child_plans::HardwareChildPlans::sources,
            ))
            .collect();
        let retained_uuid =
            self.uuid_reference && uuid::admits(hardware, device, source_context, original)?;
        if retained_uuid {
            budget = budget
                .checked_sub(source.len() + uuid::TARGET.len() + 128)
                .ok_or(Refusal::OutputLimit)?;
            values.insert("uuid_ref".into(), Value::String(uuid::TARGET.into()));
            result.fields.push(RecordPair {
                source: format!("{source}/uuid"),
                target: uuid::TARGET.into(),
            });
        }
        for (member, _) in members {
            if member == "uuid" && retained_uuid {
                continue;
            }
            if !claimed.contains(member) {
                let pointer = format!("{source}/{}", member.replace('~', "~0").replace('/', "~1"));
                budget = budget
                    .checked_sub(pointer.len())
                    .ok_or(Refusal::OutputLimit)?;
                result.unconverted.push(pointer);
            }
        }
        let carriers = if self.processor_carriers {
            processor_carriers::plan(
                processor_carriers::Inputs {
                    incoming: hardware,
                    prior_hardware: current,
                    original: original.root(),
                    source_path: &source,
                },
                &mut values,
                &mut result.fields,
                &mut result.unconverted,
                &mut budget,
            )?
        } else {
            Vec::new()
        };
        let bytes = serde_json::to_vec(&values).map_err(|_| Refusal::Representation)?;
        let raw = RawDocument::parse(&bytes).map_err(|_| Refusal::OutputLimit)?;
        let index = target
            .strip_prefix("/ecspect/target/host_observation/")
            .and_then(|index| index.parse().ok())
            .ok_or(Refusal::Association)?;
        let mut paths = Vec::new();
        let mut additions = Vec::new();
        for (leaf, value) in raw.root().members().ok_or(Refusal::Representation)? {
            let path = vec![
                Segment::Key("ecspect"),
                Segment::Key("target"),
                Segment::Key("host_observation"),
                Segment::Index(index),
                Segment::Key("hardware"),
                Segment::Key(leaf),
            ];
            if let Some(existing) = current.and_then(|node| node.get(leaf)) {
                if let (Some(projected), Some(_)) = (value.members(), existing.members()) {
                    for (member, value) in projected {
                        if let Some(prior) = existing.get(member) {
                            if !prior.same_value(value) {
                                return Err(Refusal::TargetConflict);
                            }
                        } else {
                            let mut nested = path.clone();
                            nested.push(Segment::Key(member));
                            paths.push(nested);
                            additions.push(value);
                        }
                    }
                    continue;
                }
                if existing.same_value(value) {
                    continue;
                }
                return Err(Refusal::TargetConflict);
            }
            paths.push(path);
            additions.push(value);
        }
        if !paths.is_empty() || !carriers.is_empty() {
            let edits = paths
                .iter()
                .zip(additions)
                .map(|(path, value)| LocatedEdit {
                    value,
                    target: path,
                })
                .collect::<Vec<_>>();
            let encoded = serde_json::to_vec(&carriers).map_err(|_| Refusal::Representation)?;
            let devices = RawDocument::parse(&encoded).map_err(|_| Refusal::OutputLimit)?;
            let device_path = [Segment::Key("device")];
            let appends = devices
                .root()
                .items()
                .ok_or(Refusal::Representation)?
                .map(|value| LocatedEdit {
                    value,
                    target: &device_path,
                })
                .collect::<Vec<_>>();
            let scalar_pool = (!appends.is_empty()
                && original
                    .root()
                    .get("device")
                    .is_some_and(|item| item.members().is_some()))
            .then_some(device_path.as_slice());
            result.candidate = Some(
                edit::render_at_and_append_objects_wrapping_scalars(
                    original.root(),
                    &edits,
                    &appends,
                    scalar_pool.as_slice(),
                )
                .map_err(|_| Refusal::Representation)?
                .ok_or(Refusal::OutputLimit)?,
            );
        }
        if retained_uuid {
            if let Some(candidate) = &result.candidate {
                let document = RawDocument::parse(candidate.as_bytes())
                    .map_err(|_| Refusal::Representation)?;
                uuid::verify(native, &document, &target_path)?;
            } else {
                uuid::verify(native, original, &target_path)?;
            }
        }
        Ok(result)
    }
}
