//! Write ordered ports inside a validated and independently identified Tunnel interface.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    hash, invalid,
    reference_value_groups::bounded_json,
};
use crate::{
    packages::transition::edit::{LocatedEdit, Segment, render_at},
    raw_document::{Limits, RawDocument},
    validation::{LinkedRecordValue, ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[path = "reported_tunnel_interface_owner.rs"]
mod owner;
use crate::conversion::reported_interface_port_projection as projection;

const KEY: &str = "reported_tunnel_interface_ports";
const CLASS: &str = "tunnel_activity";
pub(super) const SOURCE: &str = "tunnel_interface.open_ports";
pub(super) const INLINE: &str = "event.ecspect.tunnel.interface.open_ports";
pub(super) const LINKED: &str = "entity.target.ecspect.network_interface.open_ports";
const SOURCE_OWNER: &str = "tunnel_interface";
const INLINE_OWNER: &str = "/event/ecspect/tunnel/interface";

pub(crate) fn contract(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || value["source_owner"] != json!({"path":[SOURCE_OWNER],"object":"network_interface"})
        || value["target_owner"]
            != json!({
                "inline":"event.ecspect.tunnel.interface",
                "via_reference":{
                    "binding":"tunnel_interface","path":"event.ecspect.tunnel.interface_ref",
                    "collection":"entity.target","variant":"network_interface",
                    "descend":["ecspect.network_interface"],
                },
            })
        || value["collection"]["source"] != "open_ports"
        || value["collection"]["source_object"] != "port_info"
    {
        return Err(invalid("Unexpected Tunnel interface port declaration"));
    }
    Ok(Some(value))
}

pub(super) fn descriptions(
    declaration: &Value,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    super::tunnel_interface_port_correspondences::branches(declaration)?
        .into_iter()
        .map(|branch| {
            let member = branch
                .field
                .rsplit('.')
                .next()
                .ok_or_else(|| invalid("Missing Tunnel port member"))?;
            let object = if branch.field == SOURCE {
                "network_interface"
            } else {
                "port_info"
            };
            let definition = &reference["objects"][object]["attributes"][member];
            let description = definition["description"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| invalid(format!("Missing description for {}", branch.field)))?;
            Ok((branch.field, description.into()))
        })
        .collect()
}

pub(super) struct Prepared {
    selector: SourceObjectSelector,
    slots: projection::Slots,
}

impl Prepared {
    pub(super) fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(reference, class, &[SOURCE_OWNER])?;
        let ports =
            SourceObjectSelector::from_reference(reference, class, &[SOURCE_OWNER, "open_ports"])?;
        let attrs = &reference["objects"]["port_info"]["attributes"];
        if class != CLASS
            || selector.object_type() != "network_interface"
            || !selector.is_singleton()
            || ports.object_type() != "port_info"
            || ports.is_singleton()
            || attrs["port"]["type"] != "port_t"
            || attrs["port"]["requirement"] != "required"
            || attrs["protocol_name"]["type"] != "string_t"
            || attrs["protocol_num"]["type"] != "integer_t"
            || reference["dictionary"]["types"]["attributes"]["port_t"]["range"]
                != json!([0, 65535])
            || plans.is_empty()
        {
            return Err(invalid("Unexpected OCSF Tunnel port source domains"));
        }
        let fields = &declaration["collection"]["fields"];
        let slots = projection::Slots::compile(fields.clone())?;
        for plan in plans {
            plan.check_reference_binding(
                "tunnel_interface",
                "event.ecspect.tunnel.interface_ref",
                "entity.target",
                None,
            )?;
            if !plan.object_selector(INLINE)?.is_array_leaf() {
                return Err(invalid("Inline Tunnel ports require a native object array"));
            }
            let mut members = Vec::new();
            for (field, kind, text) in [
                (&fields["port"]["target"], LinkedRecordValue::Port, false),
                (
                    &fields["protocol_name"]["target"],
                    LinkedRecordValue::Text,
                    true,
                ),
                (
                    &fields["protocol_num"]["signed_long"],
                    LinkedRecordValue::Integer,
                    false,
                ),
                (
                    &fields["protocol_num"]["exact_decimal"],
                    LinkedRecordValue::IntegerDecimal { max_bytes: 32_766 },
                    true,
                ),
            ] {
                let name = field
                    .as_str()
                    .ok_or_else(|| invalid("Missing native port slot"))?;
                if !plan.occurrence_scalar(&format!("{INLINE}.{name}"), text) {
                    return Err(invalid(format!(
                        "Unexpected inline Tunnel port slot {name}"
                    )));
                }
                members.push((name, kind));
            }
            if !plan.linked_record_value(
                "entity.target",
                "ecspect.network_interface.open_ports",
                &[("ecspect.context.role", Some("network_interface"))],
                LinkedRecordValue::ObjectArray(&members),
            ) {
                return Err(invalid(
                    "The typed Tunnel interface must admit the exact port array",
                ));
            }
        }
        Ok(Self { selector, slots })
    }

    pub(super) fn project(
        &self,
        original: (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        let limits = Limits::default();
        if original.0.len().max(original.1.len()).max(staged.len()) > limits.max_bytes {
            return Err(Refusal::OutputLimit);
        }
        if hash(original.0) != proof.source_sha256 || hash(original.1) != proof.context_sha256 {
            return Err(Refusal::Association);
        }
        let source = RawDocument::parse(original.0).map_err(|_| Refusal::SourceValue)?;
        let selection = self
            .selector
            .select(&source)
            .map_err(|_| Refusal::SourceValue)?;
        let mut result = FreshLinkedRecordResult {
            candidate: String::new(),
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: String::new(),
            roots: Vec::new(),
            fields: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: Vec::new(),
            absent: selection.absent,
            empty_collections: Vec::new(),
        };
        let [interface] = selection.occurrences.as_slice() else {
            return if selection.occurrences.is_empty() {
                Ok(finish(result, staged.into()))
            } else {
                Err(Refusal::SourceValue)
            };
        };
        if interface.value.get("open_ports").is_none() {
            result
                .absent
                .push(format!("{}/open_ports", interface.pointer));
            return Ok(finish(result, staged.into()));
        }
        let before = RawDocument::parse(original.1).map_err(|_| Refusal::ContextShape)?;
        let current = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if ![&before, &current]
            .into_iter()
            .all(|doc| native.validate(doc).structure_valid())
        {
            return Err(Refusal::ContextShape);
        }
        let owner = owner::bind(interface.value, before.root(), current.root())?;
        let linked;
        let target = match owner {
            owner::Owner::Inline => INLINE_OWNER,
            owner::Owner::Linked(pointer) => {
                linked = format!("{pointer}/ecspect/network_interface");
                &linked
            }
        };
        let mut budget = limits.max_bytes;
        let output = self
            .slots
            .render(interface.value, &interface.pointer, target, &mut budget)?
            .ok_or(Refusal::SourceValue)?;
        if output.values.is_empty() {
            result
                .empty_collections
                .push(format!("{}/open_ports", interface.pointer));
        }
        let encoded = bounded_json(&json!(output.values), limits.max_bytes)?;
        let normalized =
            RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let target = format!("{target}/open_ports");
        let candidate = match (
            resolve_pointer(before.root(), &target),
            resolve_pointer(current.root(), &target),
        ) {
            (None, None) => {
                let path = target_segments(owner)?;
                render_at(
                    current.root(),
                    &[LocatedEdit {
                        target: &path,
                        value: normalized.root(),
                    }],
                )
                .map_err(|_| Refusal::TargetConflict)?
                .ok_or(Refusal::OutputLimit)?
            }
            (Some(before), Some(now))
                if before.same_value(now) && now.same_value(normalized.root()) =>
            {
                staged.into()
            }
            _ => return Err(Refusal::TargetConflict),
        };
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        result.fields = output
            .fields
            .into_iter()
            .map(|(source, target)| RecordPair { source, target })
            .collect();
        result.unconverted_source_paths = output.unconverted;
        Ok(finish(result, candidate))
    }
}

fn target_segments(owner: owner::Owner<'_>) -> Result<Vec<Segment<'static>>, Refusal> {
    let path: Vec<_> = match owner {
        owner::Owner::Inline => ["event", "ecspect", "tunnel", "interface", "open_ports"]
            .into_iter()
            .map(Segment::Key)
            .collect(),
        owner::Owner::Linked(pointer) => {
            let mut path = vec![Segment::Key("entity"), Segment::Key("target")];
            if let Some(index) = pointer.strip_prefix("/entity/target/") {
                path.push(Segment::Index(
                    index.parse().map_err(|_| Refusal::Association)?,
                ));
            }
            path.extend(
                ["ecspect", "network_interface", "open_ports"]
                    .into_iter()
                    .map(Segment::Key),
            );
            path
        }
    };
    Ok(path)
}

fn finish(mut result: FreshLinkedRecordResult, candidate: String) -> FreshLinkedRecordResult {
    result.candidate_sha256 = hash(candidate.as_bytes());
    result.candidate = candidate;
    result
}
