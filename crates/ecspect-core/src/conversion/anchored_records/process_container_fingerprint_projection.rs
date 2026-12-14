//! Decode both reported Container fingerprints and preserve their related-hash occurrences.
use super::{linked::identity::add_pair, *};
use crate::{
    conversion::{RawFingerprintRule, fingerprint},
    model::relations::ValueType,
    raw_document::RawNode,
};

mod process_container_fingerprint_facts;
mod process_container_fingerprint_pool;
use process_container_fingerprint_pool::Edit;

pub(super) const SOURCE: &str = "hash";
pub(super) const NATIVE_VALUES: &str = "related.hash";
const BINDING: &str = "container_fingerprint";
const OBSERVATION: &str = "ecspect.target.container_observation.fingerprint";

pub(super) struct Prepared {
    parser: fingerprint::Prepared,
}

pub(super) struct PreparedContext {
    pub(super) context: String,
    pub(super) reports: [Option<Observation>; 2],
}

pub(super) struct Observation {
    value: Value,
    pointer: String,
}

impl Prepared {
    pub(super) fn compile(
        rule: &RawFingerprintRule,
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let attr = fields::attribute(reference, "container", SOURCE)?;
        if attr["type"] != "object_t"
            || attr["object_type"] != "fingerprint"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid(
                "Container hash requires the declared singleton Fingerprint",
            ));
        }
        native.check_exact_primitive_reference(
            BINDING,
            &format!("{OBSERVATION}.value_ref"),
            NATIVE_VALUES,
            ValueType::String,
        )?;
        Ok(Self {
            parser: fingerprint::Prepared::compile_reported_members(rule, reference)?,
        })
    }

    pub(super) fn prepare(
        &self,
        rule: &RawFingerprintRule,
        process: RawNode<'_>,
        context: RawNode<'_>,
        budget: &mut usize,
    ) -> Result<Option<PreparedContext>, Refusal> {
        let [primary, parent] = [Some(process), process.get("parent_process")].map(|owner| {
            let hash = owner
                .and_then(|owner| owner.get("container"))
                .and_then(|container| container.get(SOURCE));
            if let Some(hash) = hash {
                self.parser
                    .read(Some(hash))
                    .map_err(|_| Refusal::SourceValue)
            } else {
                Ok(None)
            }
        });
        let reports = [primary?, parent?];
        let hashes = reports
            .each_ref()
            .map(|report| report.as_ref().and_then(|report| report.value.string()));
        let Some(batch) = process_container_fingerprint_pool::prepare(context, hashes, budget)?
        else {
            return Ok(None);
        };
        let [primary_pointer, parent_pointer] = batch.pointers;
        let [primary, parent] = reports;
        let reports = [
            Self::observe(rule, primary, primary_pointer, budget)?,
            Self::observe(rule, parent, parent_pointer, budget)?,
        ];
        Ok(Some(PreparedContext {
            context: render(context, batch.edit, &batch.payload, budget)?,
            reports,
        }))
    }

    fn observe(
        rule: &RawFingerprintRule,
        reported: Option<fingerprint::Reported<'_>>,
        pointer: Option<String>,
        budget: &mut usize,
    ) -> Result<Option<Observation>, Refusal> {
        match (reported, pointer) {
            (None, None) => Ok(None),
            (Some(reported), Some(pointer)) => {
                let pairs = reported
                    .pairs
                    .map(|pair| (pair.code, pair.label.and_then(RawNode::string)));
                let value =
                    process_container_fingerprint_facts::observe(rule, pairs, &pointer, budget)?;
                Ok(Some(Observation { value, pointer }))
            }
            _ => Err(Refusal::Association),
        }
    }
}

fn render(
    context: RawNode<'_>,
    mode: Edit,
    payload: &Value,
    budget: &mut usize,
) -> Result<String, Refusal> {
    let encoded = crate::conversion::reference_value_groups::bounded_json(payload, *budget)?;
    charge(budget, encoded.len())?;
    let payload = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::Representation)?;
    let owner = [Segment::Key("related")];
    let leaves = [Segment::Key("related"), Segment::Key("hash")];
    let target: &[_] = match mode {
        Edit::InsertRelated | Edit::AppendRelated => &owner,
        Edit::InsertHashes | Edit::AppendHashes => &leaves,
    };
    let edits = [LocatedEdit {
        value: payload.root(),
        target,
    }];
    let rendered = match mode {
        Edit::InsertRelated | Edit::InsertHashes => edit::render_at(context, &edits),
        Edit::AppendHashes => edit::render_text_appends_at(context, &edits),
        Edit::AppendRelated => edit::render_at_and_append_objects(context, &[], &edits),
    }
    .map_err(|_| Refusal::ContextShape)?
    .ok_or(Refusal::OutputLimit)?;
    charge(budget, rendered.len())?;
    Ok(rendered)
}

impl Observation {
    pub(super) fn attach<'decl>(
        self,
        (source, observation): (&str, &str),
        target: &mut Value,
        fields: &mut Vec<RecordPair>,
        work: &mut children::Construction<'decl, '_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let input = format!("{source}/{SOURCE}");
        let recipient = format!("{observation}/fingerprint");
        let value = format!("{input}/value");
        work.linked.record_value_reference(
            BINDING,
            value.clone(),
            format!("{recipient}/value_ref"),
            self.pointer.clone(),
            budget,
        )?;
        charge(
            budget,
            input.len() + recipient.len() + value.len() + self.pointer.len() + 128,
        )?;
        fields.push(RecordPair {
            source: value,
            target: self.pointer,
        });
        for (member, normalized, reserved, label) in [
            (
                "algorithm",
                "algorithm",
                "unmapped_algorithm_code",
                "algorithm_label",
            ),
            (
                "encoding",
                "encoding",
                "unmapped_encoding_code",
                "encoding_label",
            ),
            (
                "serialization",
                "serialization",
                "unmapped_serialization_code",
                "serialization_label",
            ),
        ] {
            for field in [normalized, reserved] {
                if self.value.get(field).is_some() {
                    add_pair(
                        &format!("{member}_id"),
                        field,
                        (&input, &recipient),
                        fields,
                        budget,
                    )?;
                }
            }
            if self.value.get(label).is_some() {
                add_pair(member, label, (&input, &recipient), fields, budget)?;
            }
        }
        fields.push(RecordPair {
            source: input,
            target: recipient,
        });
        target
            .as_object_mut()
            .ok_or(Refusal::Representation)?
            .insert("fingerprint".into(), self.value);
        Ok(())
    }
}
