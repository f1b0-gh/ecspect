//! Allocate and publish a typed Network Interface and its role reference atomically.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    hash, invalid,
    reference_value_groups::bounded_json,
};
use crate::{
    packages::transition::edit::{
        LocatedEdit, Segment, render_at_and_append_objects_wrapping_scalars, render_text_appends_at,
    },
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[path = "reported_dhcp_relay_allocation.rs"]
mod allocation;
#[path = "reported_dhcp_relay_fields.rs"]
mod facts;

pub(super) const SOURCE: &str = "relay";
pub(super) const TARGET: &str = "event.ecspect.dhcp.relay_ref";
pub(super) const INTERFACE: &str = "entity.target";
const CLASS: &str = "dhcp_activity";
const KEY: &str = "reported_dhcp_relay";
const TARGET_POINTER: &str = "/event/ecspect/dhcp/relay_ref";
const ENTITY_PATH: &[Segment<'_>] = &[Segment::Key("entity"), Segment::Key("target")];
const RELAY_PATH: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("dhcp"),
    Segment::Key("relay_ref"),
];

#[derive(Clone, Copy)]
struct Role {
    key: &'static str,
    class: &'static str,
    source: &'static str,
    target: &'static str,
    binding: &'static str,
    pointer: &'static str,
    path: &'static [Segment<'static>],
    alternative: Option<&'static str>,
}

const DHCP: Role = Role {
    key: KEY,
    class: CLASS,
    source: SOURCE,
    target: TARGET,
    binding: "dhcp_relay",
    pointer: TARGET_POINTER,
    path: RELAY_PATH,
    alternative: None,
};

const TUNNEL: Role = Role {
    key: "reported_tunnel_interface",
    class: "tunnel_activity",
    source: "tunnel_interface",
    target: "event.ecspect.tunnel.interface_ref",
    binding: "tunnel_interface",
    pointer: "/event/ecspect/tunnel/interface_ref",
    path: &[
        Segment::Key("event"),
        Segment::Key("ecspect"),
        Segment::Key("tunnel"),
        Segment::Key("interface_ref"),
    ],
    alternative: Some("/event/ecspect/tunnel/interface"),
};

pub(crate) fn contract(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    role_contract(group, DHCP)
}

pub(crate) fn tunnel_contract(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    role_contract(group, TUNNEL)
}

fn role_contract(group: &FreshRecordGroup, role: Role) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(role.key) else {
        return Ok(None);
    };
    if group.id != role.key
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || value["source_owner"] != json!({"path":[role.source],"object":"network_interface"})
        || value["target_owner"]
            != json!({
                "reference":role.target,"native_binding":role.binding,
                "collection":INTERFACE,"variant":"network_interface",
            })
    {
        return Err(invalid("Unexpected Network Interface role declaration"));
    }
    Ok(Some(value))
}

pub(super) fn descriptions(
    declaration: &Value,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    describe_fields(declaration, reference, CLASS, SOURCE)
}

pub(super) fn tunnel_descriptions(
    declaration: &Value,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    describe_fields(declaration, reference, TUNNEL.class, TUNNEL.source)
}

fn describe_fields(
    declaration: &Value,
    reference: &Value,
    class: &str,
    source: &str,
) -> Result<BTreeMap<String, String>, Error> {
    super::dhcp_relay_correspondences::branches(declaration)?
        .into_iter()
        .map(|branch| {
            let member = branch
                .field
                .rsplit('.')
                .next()
                .ok_or_else(|| invalid("Missing relay member"))?;
            let definition = if branch.field == source {
                &reference["classes"][class]["attributes"][source]
            } else {
                let object = if branch
                    .field
                    .strip_prefix(source)
                    .is_some_and(|tail| tail.starts_with(".open_ports[]."))
                {
                    "port_info"
                } else {
                    "network_interface"
                };
                &reference["objects"][object]["attributes"][member]
            };
            let description = definition["description"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| invalid(format!("Missing description for {}", branch.field)))?;
            Ok((branch.field, description.into()))
        })
        .collect()
}

pub(super) struct Prepared {
    role: Role,
    selector: SourceObjectSelector,
    fields: facts::Fields,
}

impl Prepared {
    pub(super) fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        Self::compile_role(DHCP, declaration, reference, class, plans)
    }

    pub(super) fn compile_tunnel(
        declaration: &Value,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        Self::compile_role(TUNNEL, declaration, reference, class, plans)
    }

    fn compile_role(
        role: Role,
        declaration: &Value,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(reference, class, &[role.source])?;
        let ports =
            SourceObjectSelector::from_reference(reference, class, &[role.source, "open_ports"])?;
        let network = &reference["objects"]["network_interface"];
        if class != role.class
            || !selector.is_singleton()
            || selector.object_type() != "network_interface"
            || ports.is_singleton()
            || ports.object_type() != "port_info"
            || network["attributes"]["uid_numeric"]["type"] != "long_t"
            || network["attributes"]["subnet_prefix"]["type"] != "integer_t"
            || network["constraints"]["at_least_one"]
                != json!(["ip", "mac", "name", "hostname", "uid"])
            || plans.is_empty()
        {
            return Err(invalid("Unexpected pinned DHCP relay domains"));
        }
        for plan in plans {
            plan.check_reference_binding(role.binding, role.target, INTERFACE, None)?;
            if !plan.linked_record_value(
                INTERFACE,
                "raw.uid_numeric",
                &[("ecspect.context.role", Some("network_interface"))],
                crate::validation::LinkedRecordValue::RawLong,
            ) {
                return Err(invalid(
                    "The DHCP relay numeric UID needs the exact native raw long",
                ));
            }
            if !plan.object_selector(INTERFACE)?.admits_root_array() {
                return Err(invalid(
                    "The DHCP relay needs an appendable native interface collection",
                ));
            }
        }
        Ok(Self {
            role,
            selector,
            fields: facts::Fields::compile(declaration)?,
        })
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
        let [relay] = selection.occurrences.as_slice() else {
            return if selection.occurrences.is_empty() {
                Ok(finish(result, staged.into()))
            } else {
                Err(Refusal::SourceValue)
            };
        };
        let before = RawDocument::parse(original.1).map_err(|_| Refusal::ContextShape)?;
        let changed = (original.1 != staged.as_bytes())
            .then(|| RawDocument::parse(staged.as_bytes()))
            .transpose()
            .map_err(|_| Refusal::ContextShape)?;
        let now = changed.as_ref().unwrap_or(&before);
        let pending = self.role.alternative.map(|_| self.role.target);
        if !native
            .validate_fresh_context(&before, pending)
            .structure_valid()
            || changed.as_ref().is_some_and(|doc| {
                !native
                    .validate_fresh_context(doc, pending)
                    .structure_valid()
            })
        {
            return Err(Refusal::ContextShape);
        }
        if [before.root(), now.root()].into_iter().any(|root| {
            resolve_pointer(root, self.role.pointer).is_some()
                || self
                    .role
                    .alternative
                    .is_some_and(|path| resolve_pointer(root, path).is_some())
        }) || !same(before.root(), now.root(), "/entity/target")
            || !same(before.root(), now.root(), "/related")
        {
            return Err(Refusal::TargetConflict);
        }
        let (index, wrapped) = allocation::pool_slot(now.root())?;
        let target = format!("/entity/target/{index}");
        let addresses = self.fields.addresses(relay.value)?;
        let placements =
            allocation::address_edits(now.root(), addresses.ip.as_deref(), addresses.hostname)?;
        let mut budget = limits.max_bytes;
        let output = self.fields.render(
            relay.value,
            (&relay.pointer, &target),
            facts::AddressReferences {
                ip: placements.ip.as_deref(),
                hostname: placements.hostname.as_deref(),
            },
            &mut budget,
        )?;
        let candidate = install(
            now.root(),
            &target,
            wrapped,
            &placements,
            &output.interface,
            self.role.path,
        )?;
        let parsed = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&parsed).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        if output.empty_ports {
            result
                .empty_collections
                .push(format!("{}/open_ports", relay.pointer));
        }
        if wrapped {
            result.context_relocations.push(RecordPair {
                source: "/entity/target".into(),
                target: "/entity/target/0".into(),
            });
        }
        result.roots.push(RecordPair {
            source: relay.pointer.clone(),
            target,
        });
        result.references.push(RecordPair {
            source: relay.pointer.clone(),
            target: self.role.pointer.into(),
        });
        result.fields = output
            .fields
            .into_iter()
            .map(|(source, target)| RecordPair { source, target })
            .collect();
        result.unconverted_source_paths = output.unconverted;
        Ok(finish(result, candidate))
    }
}

fn same(before: RawNode<'_>, now: RawNode<'_>, path: &str) -> bool {
    match (resolve_pointer(before, path), resolve_pointer(now, path)) {
        (None, None) => true,
        (Some(before), Some(now)) => before.same_value(now),
        _ => false,
    }
}

fn install(
    root: RawNode<'_>,
    target: &str,
    wrap: bool,
    addresses: &allocation::AddressEdits,
    interface: &Value,
    role_path: &[Segment<'_>],
) -> Result<String, Refusal> {
    let insert: BTreeMap<_, _> = addresses
        .insert_fields
        .iter()
        .map(|(key, value)| (*key, value))
        .collect();
    let append: BTreeMap<_, _> = addresses
        .append_fields
        .iter()
        .map(|(key, value)| (*key, value))
        .collect();
    let payload = bounded_json(
        &json!({
            "interface":interface,"relay_ref":target,"related_owner":addresses.append_owner,
            "insert":insert,"append":append,
        }),
        Limits::default().max_bytes,
    )?;
    let patch = RawDocument::parse(payload.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let row = patch.root();
    let carrier_paths = [
        ("ip", [Segment::Key("related"), Segment::Key("ip")]),
        ("hosts", [Segment::Key("related"), Segment::Key("hosts")]),
    ];
    let edits = |kind| {
        carrier_paths
            .iter()
            .filter_map(|(name, path)| {
                row.get(kind)
                    .and_then(|values| values.get(name))
                    .map(|value| LocatedEdit {
                        value,
                        target: path.as_slice(),
                    })
            })
            .collect::<Vec<_>>()
    };
    let appended = edits("append");
    let expanded = if appended.is_empty() {
        None
    } else {
        Some(
            render_text_appends_at(root, &appended)
                .map_err(|_| Refusal::TargetConflict)?
                .ok_or(Refusal::OutputLimit)?,
        )
    };
    let parsed = expanded
        .as_ref()
        .map(|text| RawDocument::parse(text.as_bytes()))
        .transpose()
        .map_err(|_| Refusal::OutputLimit)?;
    let root = parsed.as_ref().map_or(root, RawDocument::root);
    let mut inserted = edits("insert");
    inserted.push(LocatedEdit {
        value: row.get("relay_ref").ok_or(Refusal::Representation)?,
        target: role_path,
    });
    let related = [Segment::Key("related")];
    let mut appends = vec![LocatedEdit {
        value: row.get("interface").ok_or(Refusal::Representation)?,
        target: ENTITY_PATH,
    }];
    if addresses.append_owner.is_some() {
        appends.push(LocatedEdit {
            value: row.get("related_owner").ok_or(Refusal::Representation)?,
            target: &related,
        });
    }
    let scalar = [ENTITY_PATH];
    render_at_and_append_objects_wrapping_scalars(
        root,
        &inserted,
        &appends,
        if wrap { &scalar } else { &[] },
    )
    .map_err(|_| Refusal::TargetConflict)?
    .ok_or(Refusal::OutputLimit)
}

fn finish(mut result: FreshLinkedRecordResult, candidate: String) -> FreshLinkedRecordResult {
    result.candidate_sha256 = hash(candidate.as_bytes());
    result.candidate = candidate;
    result
}
