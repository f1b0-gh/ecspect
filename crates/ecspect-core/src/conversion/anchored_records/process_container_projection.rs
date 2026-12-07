//! Attach a native container and its observation to the exact reported Process owner.
use super::{linked::identity::add_pair, *};
use crate::{model::relations::ValueType, raw_document::RawNode, validation::LinkedRecordValue};

mod process_container_facts;
mod process_container_image_facts;
pub(crate) mod process_container_image_path;
pub(crate) mod process_container_image_path_projection;
pub(crate) mod process_container_image_projection;
pub(crate) mod process_container_image_tag_projection;
mod process_container_image_tags;
pub(crate) mod process_container_orchestrator_projection;
use process_container_facts::{MEMBERS, NATIVE_TEXT};

pub(crate) const SOURCE: &str = "container";
pub(crate) const PRIVILEGED: &str = "is_privileged";
pub(crate) const SECURITY_CONTEXT: &str = "security_context.privileged";
pub(crate) const POOL: &str = "container";
pub(crate) const OBSERVATION: &str = "ecspect.target.container_observation";
pub(crate) const OWNER_REF: &str = "ecspect.details.container_ref";
pub(crate) const NATIVE_LINK: &str = "container_native";
pub(crate) const OBSERVATION_MEMBERS: [(&str, &str, &str); 3] = [
    ("network_driver", "network_driver", "exact_keyword_copy"),
    ("size", "image_size", "exact_nonnegative_long"),
    ("labels", "atomic_labels", "ordered_keyword_array"),
];

/// The owner-specific link is selected by the Nickel declaration.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rule {
    pub(crate) binding: String,
    #[serde(default)]
    pub(crate) privileged: bool,
    #[serde(default)]
    pub(crate) root_tags: bool,
    #[serde(default)]
    pub(crate) orchestrator_projection: bool,
    #[serde(default)]
    pub(crate) image_projection: bool,
    #[serde(default)]
    pub(crate) image_tags: bool,
    #[serde(default)]
    pub(crate) image_path: bool,
}

impl Rule {
    pub(super) fn fact_members(&self) -> impl Iterator<Item = &'static str> {
        MEMBERS
            .into_iter()
            .chain(self.privileged.then_some(PRIVILEGED))
    }

    pub(super) fn check(
        &self,
        reference: &Value,
        owner: &str,
        native: &ValidationPlan,
    ) -> Result<(), Error> {
        let attr = fields::attribute(reference, "process", SOURCE)?;
        let object = &reference["objects"][SOURCE];
        if attr["object_type"] != SOURCE
            || attr["type"] != "object_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            || object["constraints"] != serde_json::json!({"at_least_one":["uid","name"]})
            || !matches!(owner, "process" | "process.parent")
            || !native.object_selector(owner)?.is_scalar_leaf()
            || !native.object_selector(POOL)?.admits_root_array()
            || !native.object_selector(OBSERVATION)?.admits_root_array()
            || !native.linked_record_value(owner, OWNER_REF, &[], LinkedRecordValue::Text)
        {
            return Err(invalid(
                "Process container requires its exact source and native occurrence shapes",
            ));
        }
        if self.privileged {
            let flag = fields::attribute(reference, SOURCE, PRIVILEGED)?;
            if flag["type"] != "boolean_t"
                || flag["requirement"] != "optional"
                || flag.get("enum").is_some()
                || !matches!(flag.get("is_array"), None | Some(Value::Bool(false)))
                || !native.linked_record_value(
                    POOL,
                    SECURITY_CONTEXT,
                    &[],
                    LinkedRecordValue::Boolean,
                )
            {
                return Err(invalid(
                    "Container privilege requires an optional OCSF boolean and an ECS boolean on the same container",
                ));
            }
        }
        for member in MEMBERS {
            let attr = fields::attribute(reference, SOURCE, member)?;
            let kind = if member == "size" {
                "long_t"
            } else {
                "string_t"
            };
            let shape_matches = if member == "labels" {
                attr["is_array"] == true
            } else {
                matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            };
            if attr["type"] != kind || !shape_matches || attr.get("enum").is_some() {
                return Err(invalid("Process container member domain changed"));
            }
        }
        native.check_inline_record_construction(
            &self.binding,
            &format!("{owner}.{OWNER_REF}"),
            OBSERVATION,
            false,
        )?;
        native.check_inline_record_construction(
            NATIVE_LINK,
            &format!("{OBSERVATION}.native_ref"),
            POOL,
            false,
        )?;
        for (_, target, reference, binding) in references() {
            native.check_exact_primitive_reference(
                binding,
                &format!("{OBSERVATION}.{reference}"),
                &format!("{POOL}.{target}"),
                ValueType::String,
            )?;
        }
        if self.image_path {
            if !self.image_projection {
                return Err(invalid("Image paths require an admitted Image projection"));
            }
            process_container_image_path_projection::check(reference, native)?;
        }
        if self.image_tags {
            if !self.image_projection {
                return Err(invalid("Image tags require an admitted Image projection"));
            }
            process_container_image_tag_projection::check(reference, native)?;
        }
        if self.image_projection {
            process_container_image_projection::check(reference, native)?;
        }
        if self.orchestrator_projection {
            process_container_orchestrator_projection::check(reference, native)?;
        }
        if self.root_tags {
            process_container_root_tag_projection::check(reference, native)?;
        }
        for (pool, field, kind) in [
            (POOL, "image.tag", LinkedRecordValue::TextArray),
            (OBSERVATION, "network_driver", LinkedRecordValue::Text),
            (OBSERVATION, "image_size", LinkedRecordValue::Integer),
            (OBSERVATION, "atomic_labels", LinkedRecordValue::TextArray),
        ] {
            if !native.linked_record_value(pool, field, &[], kind) {
                return Err(invalid(
                    "Process container requires its exact native member domain",
                ));
            }
        }
        Ok(())
    }

    pub(super) fn write<'decl>(
        &'decl self,
        owner: RawNode<'_>,
        (fingerprint, tag_rows): (
            Option<process_container_fingerprint_projection::Observation>,
            Option<Value>,
        ),
        pointers: (&str, &str),
        fields: &mut Vec<RecordPair>,
        work: &mut children::Construction<'decl, '_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let Some(container) = owner.get(SOURCE) else {
            return Ok(());
        };
        work.remaining_records = work
            .remaining_records
            .checked_sub(2)
            .ok_or(Refusal::OutputLimit)?;
        let (source_owner, owner_ref) = pointers;
        let container_source = format!("{source_owner}/{SOURCE}");
        let native = work.linked.next_pointer(POOL)?;
        let observation = work.linked.next_pointer(OBSERVATION)?;
        let mut facts = process_container_facts::stage(container, &native, budget)?;
        if let Some(flag) = self.privileged.then(|| container.get(PRIVILEGED)).flatten() {
            let value = flag.boolean().ok_or(Refusal::SourceValue)?;
            add_pair(
                PRIVILEGED,
                SECURITY_CONTEXT,
                (&container_source, &native),
                fields,
                budget,
            )?;
            charge(budget, 64)?;
            facts
                .native
                .as_object_mut()
                .ok_or(Refusal::Representation)?
                .insert(
                    "security_context".into(),
                    serde_json::json!({"privileged": value}),
                );
        }
        if self.image_projection {
            process_container_image_projection::attach(
                (self.image_tags, self.image_path),
                container,
                (&container_source, &native, &observation),
                &mut facts,
                fields,
                work,
                budget,
            )?;
        }
        let has_fingerprint = fingerprint.is_some();
        if let Some(fingerprint) = fingerprint {
            fingerprint.attach(
                (&container_source, &observation),
                &mut facts.observation,
                fields,
                work,
                budget,
            )?;
        }
        let has_root_tags = tag_rows.is_some();
        if let Some(rows) = tag_rows {
            process_container_root_tag_projection::attach(
                &rows,
                (&container_source, &observation),
                fields,
                work,
                budget,
            )?;
            facts
                .observation
                .as_object_mut()
                .ok_or(Refusal::Representation)?
                .insert(process_container_root_tag_projection::SOURCE.into(), rows);
        }
        work.linked
            .insert_inline(owner_ref, OWNER_REF, &observation, budget)?;
        work.linked.record_value_reference(
            &self.binding,
            container_source.clone(),
            format!("{owner_ref}/{}", OWNER_REF.replace('.', "/")),
            observation.clone(),
            budget,
        )?;
        work.linked.record_value_reference(
            NATIVE_LINK,
            container_source.clone(),
            format!("{observation}/native_ref"),
            native.clone(),
            budget,
        )?;
        if self.orchestrator_projection {
            process_container_orchestrator_projection::attach(
                container,
                (&container_source, &observation),
                facts
                    .observation
                    .as_object_mut()
                    .ok_or(Refusal::Representation)?,
                fields,
                work,
                budget,
            )?;
        }
        record_members(
            container,
            &facts.observation,
            (&container_source, &observation),
            fields,
            work,
            budget,
        )?;
        let mut members = self
            .fact_members()
            .chain(self.image_projection.then_some("image"))
            .chain(has_fingerprint.then_some(process_container_fingerprint_projection::SOURCE))
            .collect::<Vec<_>>();
        if self.orchestrator_projection {
            members.extend(process_container_orchestrator_projection::sources());
        }
        if has_root_tags {
            members.push(process_container_root_tag_projection::SOURCE);
        }
        fields::unconverted_members(
            &members,
            container,
            "",
            &container_source,
            &mut work.unconverted,
            budget,
        )?;
        charge(budget, container_source.len() + observation.len() + 64)?;
        fields.push(RecordPair {
            source: container_source,
            target: observation,
        });
        append(work, POOL, &facts.native, budget)?;
        append(work, OBSERVATION, &facts.observation, budget)
    }
}

pub(crate) fn references()
-> impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)> {
    NATIVE_TEXT
        .into_iter()
        .chain([("tag", "image.tag", "tag_ref", "container_tag")])
}

fn record_members<'decl>(
    source: RawNode<'_>,
    facts: &Value,
    (source_pointer, observation_pointer): (&str, &str),
    fields: &mut Vec<RecordPair>,
    work: &mut children::Construction<'decl, '_>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    for (source_name, _, reference, binding) in references() {
        if let Some(target) = facts.get(reference).and_then(Value::as_str) {
            charge(
                budget,
                source_pointer.len() + source_name.len() + target.len() + 64,
            )?;
            let source = format!("{source_pointer}/{source_name}");
            work.linked.record_value_reference(
                binding,
                source.clone(),
                format!("{observation_pointer}/{reference}"),
                target.to_owned(),
                budget,
            )?;
            fields.push(RecordPair {
                source,
                target: target.to_owned(),
            });
        }
    }
    for (member, target, _) in OBSERVATION_MEMBERS {
        if source.get(member).is_some() {
            add_pair(
                member,
                target,
                (source_pointer, observation_pointer),
                fields,
                budget,
            )?;
        }
    }
    Ok(())
}

fn append<'decl>(
    work: &mut children::Construction<'decl, '_>,
    path: &'decl str,
    value: &Value,
    budget: &mut usize,
) -> Result<(), Refusal> {
    let encoded = crate::conversion::reference_value_groups::bounded_json(value, *budget)?;
    charge(budget, encoded.len())?;
    work.linked.append(path, encoded)
}
