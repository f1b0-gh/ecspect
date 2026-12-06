//! Source and destination occurrences over role-specific ECS carriers.
use super::{AssociationDeclaration, Refusal, SourceObjectSelector, invalid};
#[path = "download_source_peer.rs"]
mod download_source;
#[path = "peer_endpoint_manager_chain.rs"]
mod manager_chain;
#[path = "nested_evidence_peers.rs"]
mod nested_evidence;
#[path = "peer_endpoint_owner_directory.rs"]
mod owner_directory;
#[path = "peer_endpoint_reported_container.rs"]
mod reported_container;
#[path = "peer_reported_endpoint_details.rs"]
mod reported_details;
#[path = "peer_endpoint_reported_hardware.rs"]
mod reported_hardware;
#[path = "peer_endpoint_reported_location.rs"]
mod reported_location;
#[path = "peer_endpoint_reported_owner.rs"]
mod reported_owner;
use crate::{
    Error,
    model::relations::ValueType,
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{Kind, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Map, Value, json, value::RawValue};

#[derive(serde::Serialize)]
struct EncodedObservation<'a> {
    #[serde(flatten)]
    fields: &'a Map<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reported_details: Option<&'a RawValue>,
}
use std::{
    collections::{BTreeMap, BTreeSet},
    net::IpAddr,
};

const POOL: &str = "ecspect.target.endpoint_observation";
const POOL_POINTER: &str = "/ecspect/target/endpoint_observation";
const POOL_PATH: [Segment<'_>; 3] = [
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("endpoint_observation"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Domain {
    Ip(IpAddr),
    Host,
    Port(u16),
}

impl Domain {
    fn read(field: &str, node: RawNode<'_>) -> Option<Self> {
        match field {
            "ip" => Some(Self::Ip(node.string()?.parse().ok()?)),
            "hostname" => node
                .string()
                .filter(|s| !s.trim().is_empty())
                .map(|_| Self::Host),
            "port" => Some(Self::Port(u16::try_from(node.number()?.as_u64()?).ok()?)),
            _ => None,
        }
    }
}

struct Member {
    source: &'static str,
    carrier: &'static str,
    reference: &'static str,
    source_kind: &'static str,
    ecs_kind: &'static str,
    value_type: ValueType,
}

const MEMBERS: [Member; 3] = [
    Member {
        source: "ip",
        carrier: "ip",
        reference: "ip_ref",
        source_kind: "ip_t",
        ecs_kind: "ip",
        value_type: ValueType::String,
    },
    Member {
        source: "hostname",
        carrier: "domain",
        reference: "hostname_ref",
        source_kind: "hostname_t",
        ecs_kind: "keyword",
        value_type: ValueType::String,
    },
    Member {
        source: "port",
        carrier: "port",
        reference: "port_ref",
        source_kind: "port_t",
        ecs_kind: "long",
        value_type: ValueType::Number,
    },
];

struct Peer {
    source: SourceObjectSelector,
    field: String,
    role: &'static str,
    event_field: String,
    event_binding: &'static str,
}

struct AdmittedPeer<'a> {
    node: RawNode<'a>,
    fields: Vec<(&'static Member, RawNode<'a>, Domain)>,
}

impl Peer {
    fn admit<'a>(&self, source: &'a RawDocument<'_>) -> Result<Option<AdmittedPeer<'a>>, Refusal> {
        let selection = self
            .source
            .select(source)
            .map_err(|_| Refusal::SourceValue)?;
        let node = match selection.occurrences.as_slice() {
            [] => return Ok(None),
            [one] => one.value,
            _ => return Err(Refusal::SourceValue),
        };
        admit_members(node).map(Some)
    }
}

fn admit_members(node: RawNode<'_>) -> Result<AdmittedPeer<'_>, Refusal> {
    let mut fields = Vec::new();
    for member in &MEMBERS {
        if let Some(value) = node.get(member.source) {
            let domain = Domain::read(member.source, value).ok_or(Refusal::SourceValue)?;
            fields.push((member, value, domain));
        }
    }
    if !fields.iter().any(|(member, _, _)| member.source != "port") {
        return Err(Refusal::SourceValue);
    }
    Ok(AdmittedPeer { node, fields })
}

pub(super) struct Prepared {
    peers: Vec<Peer>,
    observation_endpoint: Option<SourceObjectSelector>,
    nested_evidence: Option<nested_evidence::Prepared>,
    download_source: Option<download_source::Prepared>,
    reported_details: Option<reported_details::Prepared>,
    known_members: BTreeSet<String>,
}

pub(super) struct Projection {
    pub candidate: String,
    pub pairs: Vec<(String, String)>,
    pub unconverted: Vec<String>,
    pub unrecognized_members: usize,
}

fn object(node: Option<RawNode<'_>>) -> Result<Option<RawNode<'_>>, Refusal> {
    match node {
        Some(node) if node.kind() != Kind::Object => Err(Refusal::ContextShape),
        other => Ok(other),
    }
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        fields: &[&str],
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        if fields.is_empty() || fields.len() > 2 {
            return Err(invalid(
                "peer projection requires distinct singleton roles and an array pool",
            ));
        }
        if fields == [PeerRecordGroup::DOWNLOAD_SOURCE] {
            return Ok(Self {
                peers: Vec::new(),
                observation_endpoint: None,
                nested_evidence: None,
                download_source: Some(download_source::Prepared::compile(
                    reference, class, native,
                )?),
                reported_details: None,
                known_members: BTreeSet::new(),
            });
        }
        if fields
            .iter()
            .all(|field| PeerRecordGroup::is_evidence_field(field))
        {
            return Ok(Self {
                peers: Vec::new(),
                observation_endpoint: None,
                download_source: None,
                nested_evidence: Some(nested_evidence::Prepared::compile(
                    reference, class, fields, native,
                )?),
                reported_details: None,
                known_members: BTreeSet::new(),
            });
        }
        let attrs = reference["objects"]["network_endpoint"]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("network endpoint source vocabulary missing"))?;
        for member in &MEMBERS {
            let field = attrs
                .get(member.source)
                .ok_or_else(|| invalid("peer source member missing"))?;
            if field["type"] != member.source_kind
                || !matches!(field.get("is_array"), None | Some(Value::Bool(false)))
                || field.get("enum").is_some()
            {
                return Err(invalid("peer source member type differs"));
            }
        }
        if fields == [PeerRecordGroup::OBSERVATION_SOURCE] {
            let field = PeerRecordGroup::OBSERVATION_SOURCE;
            let target = PeerRecordGroup::OBSERVATION_TARGET;
            let position = &reference["classes"][class]["attributes"]["observation_point_id"];
            let selector = SourceObjectSelector::from_reference(reference, class, &[field])?;
            if !selector.is_singleton()
                || selector.object_type() != "network_endpoint"
                || position["type"] != "integer_t"
                || !matches!(position.get("is_array"), None | Some(Value::Bool(false)))
                || position["enum"]["3"]["caption"] != "Neither"
                || !native.object_selector(target)?.is_singleton()
                || !MEMBERS.iter().all(|member| {
                    native.context_witness_scalar(
                        &format!("{target}.{}", member.source),
                        member.ecs_kind,
                    )
                })
            {
                return Err(invalid("invalid third-party observation endpoint route"));
            }
            return Ok(Self {
                peers: Vec::new(),
                observation_endpoint: Some(selector),
                download_source: None,
                nested_evidence: None,
                reported_details: None,
                known_members: attrs.keys().cloned().collect(),
            });
        }
        if !native.object_selector(POOL)?.admits_root_array() {
            return Err(invalid("peer projection requires an array pool"));
        }
        let mut peers = Vec::new();
        for &field in fields {
            let (role, binding) = match field {
                "src_endpoint" => ("source", "event_src_endpoint"),
                "dst_endpoint" => ("destination", "event_dst_endpoint"),
                _ => return Err(invalid("unsupported peer role")),
            };
            if peers.iter().any(|peer: &Peer| peer.role == role) {
                return Err(invalid("duplicate peer role"));
            }
            let source = SourceObjectSelector::from_reference(reference, class, &[field])?;
            if !source.is_singleton()
                || source.object_type() != "network_endpoint"
                || !native.object_selector(role)?.admits_scalar_path()
            {
                return Err(invalid(
                    "peer role requires the exact singleton source and scalar ECS owner",
                ));
            }
            let event_field = format!("{field}_ref");
            let event_path = format!("ecspect.target.event.{event_field}");
            if !native.occurrence_scalar(&event_path, true) {
                return Err(invalid("peer event pointer must be scalar text"));
            }
            native.check_reference_binding(binding, &event_path, POOL, None)?;
            native.check_reference_binding(
                &format!("endpoint_{role}_owner"),
                &format!("{POOL}.native_ref"),
                role,
                None,
            )?;
            for member in &MEMBERS {
                let carrier = format!("{role}.{}", member.carrier);
                if !native.context_witness_scalar(&carrier, member.ecs_kind) {
                    return Err(invalid("peer carrier lacks a scalar native domain"));
                }
                native.check_primitive_reference_alternative(
                    &format!("endpoint_{}", member.reference),
                    &format!("{POOL}.{}", member.reference),
                    &carrier,
                    member.value_type,
                )?;
            }
            peers.push(Peer {
                source,
                field: field.into(),
                role,
                event_field,
                event_binding: binding,
            });
        }
        Ok(Self {
            peers,
            observation_endpoint: None,
            nested_evidence: None,
            download_source: None,
            reported_details: None,
            known_members: attrs.keys().cloned().collect(),
        })
    }

    pub(super) fn with_reported_details(
        mut self,
        enabled: bool,
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        if enabled {
            self.reported_details = Some(reported_details::compile(
                reference,
                self.peers.iter().map(|peer| peer.role),
                native,
            )?);
        }
        Ok(self)
    }

    fn project_observation_endpoint(
        &self,
        selector: &SourceObjectSelector,
        source: &RawDocument<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
    ) -> Result<Projection, Refusal> {
        let root = object(Some(context.root()))?.ok_or(Refusal::ContextShape)?;
        let position_path = "/event/ecspect/network_observation";
        let position = object(resolve_pointer(root, position_path))?;
        let endpoint = position.and_then(|point| point.get("endpoint"));
        let selection = selector.select(source).map_err(|_| Refusal::SourceValue)?;
        let mut edits = Vec::new();
        let mut pairs = Vec::new();
        let mut unconverted = Vec::new();
        let mut unrecognized_members = 0;
        match selection.occurrences.as_slice() {
            [] if endpoint.is_some() => return Err(Refusal::TargetWithoutSource),
            [] => {}
            [occurrence] => {
                let code = source
                    .root()
                    .get("observation_point_id")
                    .and_then(RawNode::number)
                    .and_then(|number| number.as_u64());
                if code != Some(3) {
                    return Err(Refusal::SourceValue);
                }
                if position
                    .and_then(|point| point.get("point"))
                    .and_then(RawNode::string)
                    != Some("neither")
                {
                    return Err(Refusal::TargetConflict);
                }
                let admitted = admit_members(occurrence.value)?;
                if let Some(existing) = endpoint {
                    if existing.members().ok_or(Refusal::TargetConflict)?.count()
                        != admitted.fields.len()
                    {
                        return Err(Refusal::TargetConflict);
                    }
                    for (member, value, domain) in &admitted.fields {
                        let present = existing.get(member.source).ok_or(Refusal::TargetConflict)?;
                        if Domain::read(member.source, present) != Some(*domain)
                            || *domain == Domain::Host && present.string() != value.string()
                        {
                            return Err(Refusal::TargetConflict);
                        }
                    }
                }
                pairs.push((
                    occurrence.pointer.clone(),
                    format!("{position_path}/endpoint"),
                ));
                for (member, value, _) in admitted.fields {
                    if endpoint.is_none() {
                        edits.push((
                            value,
                            [
                                Segment::Key("event"),
                                Segment::Key("ecspect"),
                                Segment::Key("network_observation"),
                                Segment::Key("endpoint"),
                                Segment::Key(member.source),
                            ],
                        ));
                    }
                    pairs.push((
                        format!("{}/{}", occurrence.pointer, member.source),
                        format!("{position_path}/endpoint/{}", member.source),
                    ));
                }
                for (key, _) in admitted.node.members().ok_or(Refusal::SourceValue)? {
                    if !MEMBERS.iter().any(|member| member.source == key) {
                        if self.known_members.contains(key) {
                            unconverted.push(format!("{}/{}", occurrence.pointer, key));
                        } else {
                            unrecognized_members += 1;
                        }
                    }
                }
            }
            _ => return Err(Refusal::SourceValue),
        }
        let located: Vec<_> = edits
            .iter()
            .map(|(value, target)| LocatedEdit {
                value: *value,
                target,
            })
            .collect();
        let candidate = edit::render_at(root, &located)
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
        let output = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&output).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        Ok(Projection {
            candidate,
            pairs,
            unconverted,
            unrecognized_members,
        })
    }

    pub(super) fn project_bound(
        &self,
        source: &RawDocument<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
        originals: (&[u8], &[u8]),
        association: Option<&AssociationDeclaration>,
    ) -> Result<Projection, Refusal> {
        if let Some(download) = &self.download_source {
            download.project(source, context, native, originals, association)
        } else if let Some(nested) = &self.nested_evidence {
            nested.project(source, context, native, originals, association)
        } else {
            self.project(source, context, native)
        }
    }

    pub(super) fn project(
        &self,
        source: &RawDocument<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
    ) -> Result<Projection, Refusal> {
        if let Some(selector) = &self.observation_endpoint {
            return self.project_observation_endpoint(selector, source, context, native);
        }
        let root = object(Some(context.root()))?.ok_or(Refusal::ContextShape)?;
        let ecspect = object(root.get("ecspect"))?;
        let target = object(ecspect.and_then(|node| node.get("target")))?;
        let event = object(target.and_then(|node| node.get("event")))?;
        let pool = target.and_then(|node| node.get("endpoint_observation"));
        let count = match pool {
            Some(node) => node.items().ok_or(Refusal::ContextShape)?.len(),
            None => 0,
        };
        if count > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let mut edits = Vec::new();
        let mut additions = Vec::new();
        let mut pointer_edits = Vec::new();
        let mut pairs = Vec::new();
        let mut unconverted = Vec::new();
        let mut unrecognized_members = 0usize;
        let mut bindings: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        let admitted = self
            .peers
            .iter()
            .map(|peer| peer.admit(source))
            .collect::<Result<Vec<_>, _>>()?;
        for (peer, input) in self.peers.iter().zip(admitted) {
            let Some(AdmittedPeer {
                node,
                fields: input_fields,
            }) = input
            else {
                let previous = event
                    .and_then(|node| node.get(&peer.event_field))
                    .and_then(RawNode::string)
                    .and_then(|pointer| resolve_pointer(root, pointer));
                if previous
                    .and_then(|row| row.get("source_kind"))
                    .and_then(RawNode::string)
                    == Some("network_endpoint")
                {
                    return Err(Refusal::TargetWithoutSource);
                }
                continue;
            };
            let owner = object(root.get(peer.role))?;
            let owner_pointer = format!("/{}", peer.role);
            let mut observation = Map::from_iter([
                ("native_ref".into(), json!(owner_pointer)),
                ("native_scope".into(), json!(peer.role)),
                ("source_kind".into(), json!("network_endpoint")),
            ]);
            let mut fields = Vec::new();
            let mut found_anchor = false;
            let before = edits.len();
            for (member, value, incoming) in input_fields {
                let carrier_pointer = format!("{owner_pointer}/{}", member.carrier);
                if let Some(present) = owner.and_then(|native| native.get(member.carrier)) {
                    let existing =
                        Domain::read(member.source, present).ok_or(Refusal::TargetConflict)?;
                    if existing != incoming
                        || incoming == Domain::Host && present.string() != value.string()
                    {
                        return Err(Refusal::TargetConflict);
                    }
                    found_anchor |= member.source != "port";
                } else {
                    edits.push((
                        value,
                        [Segment::Key(peer.role), Segment::Key(member.carrier)],
                    ));
                }
                fields.push((
                    format!("/{}/{}", peer.field, member.source),
                    carrier_pointer.clone(),
                ));
                observation.insert(member.reference.into(), Value::String(carrier_pointer));
            }
            if owner
                .and_then(RawNode::members)
                .is_some_and(|mut fields| fields.next().is_some())
                && !found_anchor
            {
                return Err(Refusal::TargetConflict);
            }
            let details = self
                .reported_details
                .as_ref()
                .map(|prepared| reported_details::collect(node, prepared))
                .transpose()?;
            let mut reported_pairs = Vec::new();
            let mut nested_pairs = Vec::new();
            let encoded_details = if let Some(details) = details {
                let encoded = details.encoded()?;
                reported_pairs = details.pairs;
                nested_pairs = details.nested_pairs;
                unconverted.extend(
                    details
                        .unconverted_paths
                        .into_iter()
                        .map(|path| format!("/{}/{path}", peer.field)),
                );
                encoded
            } else {
                None
            };
            for (key, _) in node.members().ok_or(Refusal::SourceValue)? {
                if !MEMBERS.iter().any(|member| member.source == key)
                    && !(self.reported_details.is_some() && reported_details::carries(key))
                {
                    if self.known_members.contains(key) {
                        unconverted.push(format!("/{}/{key}", peer.field));
                    } else {
                        unrecognized_members += 1;
                    }
                }
            }
            let pointer = match event.and_then(|record| record.get(&peer.event_field)) {
                Some(pointer) => {
                    if edits.len() != before {
                        return Err(Refusal::TargetConflict);
                    }
                    let pointer = pointer.string().ok_or(Refusal::TargetConflict)?;
                    let index = pointer
                        .strip_prefix(POOL_POINTER)
                        .and_then(|path| path.strip_prefix('/'))
                        .and_then(|part| part.parse::<usize>().ok())
                        .ok_or(Refusal::TargetConflict)?;
                    if pointer != format!("{POOL_POINTER}/{index}") || index >= count {
                        return Err(Refusal::TargetConflict);
                    }
                    let record = resolve_pointer(root, pointer).ok_or(Refusal::TargetConflict)?;
                    if observation.iter().any(|(field, value)| {
                        record.get(field).and_then(RawNode::string) != value.as_str()
                    }) {
                        return Err(Refusal::TargetConflict);
                    }
                    if self.reported_details.is_some() {
                        match (
                            record.get(reported_details::OWNER),
                            encoded_details.as_deref(),
                        ) {
                            (None, None) => {}
                            (Some(existing), Some(proposed)) => {
                                let expected = RawDocument::parse(proposed.get().as_bytes())
                                    .map_err(|_| Refusal::Representation)?;
                                if !existing.same_value(expected.root()) {
                                    return Err(Refusal::TargetConflict);
                                }
                            }
                            _ => return Err(Refusal::TargetConflict),
                        }
                    }
                    pointer.to_owned()
                }
                None => {
                    if pool.and_then(RawNode::items).is_some_and(|mut items| {
                        items.any(|record| {
                            record.get("native_ref").and_then(RawNode::string)
                                == Some(owner_pointer.as_str())
                                && record.get("source_kind").and_then(RawNode::string)
                                    == Some("network_endpoint")
                        })
                    }) {
                        return Err(Refusal::TargetConflict);
                    }
                    let index = count + additions.len();
                    if index >= 4096 {
                        return Err(Refusal::OutputLimit);
                    }
                    let pointer = format!("{POOL_POINTER}/{index}");
                    let record = EncodedObservation {
                        fields: &observation,
                        reported_details: encoded_details.as_deref(),
                    };
                    additions
                        .push(serde_json::to_vec(&record).map_err(|_| Refusal::Representation)?);
                    pointer_edits.push((
                        json!(pointer),
                        [
                            Segment::Key("ecspect"),
                            Segment::Key("target"),
                            Segment::Key("event"),
                            Segment::Key(&peer.event_field),
                        ],
                    ));
                    pointer
                }
            };
            bindings
                .entry(peer.event_binding.into())
                .or_default()
                .push((
                    format!("/ecspect/target/event/{}", peer.event_field),
                    pointer.clone(),
                ));
            bindings
                .entry(format!("endpoint_{}_owner", peer.role))
                .or_default()
                .push((format!("{pointer}/native_ref"), owner_pointer));
            for member in &MEMBERS {
                if let Some(target) = observation.get(member.reference).and_then(Value::as_str) {
                    bindings
                        .entry(format!("endpoint_{}", member.reference))
                        .or_default()
                        .push((format!("{pointer}/{}", member.reference), target.into()));
                }
            }
            pairs.extend(reported_pairs.into_iter().map(|(source, target)| {
                (
                    format!("/{}/{}", peer.field, source.replace('.', "/")),
                    format!(
                        "{pointer}/{}/{}",
                        reported_details::OWNER,
                        target.replace('.', "/")
                    ),
                )
            }));
            pairs.extend(nested_pairs.into_iter().map(|(source, target)| {
                (
                    format!("/{}/{source}", peer.field),
                    format!("{pointer}/{}/{target}", reported_details::OWNER),
                )
            }));
            pairs.push((format!("/{}", peer.field), pointer));
            pairs.extend(fields);
        }
        let encode = |value| serde_json::to_vec(value).map_err(|_| Refusal::Representation);

        let pointers = pointer_edits
            .iter()
            .map(|(v, _)| encode(v))
            .collect::<Result<Vec<_>, _>>()?;
        let rows = additions
            .iter()
            .map(|bytes| RawDocument::parse(bytes))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::Representation)?;
        let pointers = pointers
            .iter()
            .map(|bytes| RawDocument::parse(bytes))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::Representation)?;
        let edits = edits
            .iter()
            .map(|(value, target)| LocatedEdit {
                value: *value,
                target,
            })
            .chain(
                pointers
                    .iter()
                    .zip(&pointer_edits)
                    .map(|(doc, (_, target))| LocatedEdit {
                        value: doc.root(),
                        target,
                    }),
            )
            .collect::<Vec<_>>();
        let appends = rows
            .iter()
            .map(|doc| LocatedEdit {
                value: doc.root(),
                target: &POOL_PATH,
            })
            .collect::<Vec<_>>();
        let candidate = edit::render_at_and_append_objects(root, &edits, &appends)
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
        let output = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        let report = native.validate(&output);
        if !report.structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        for (binding, links) in bindings {
            let expected = links
                .iter()
                .map(|(source, target)| (source.as_str(), target.as_str()))
                .collect::<Vec<_>>();
            native
                .verify_constructed_inline_links(&binding, &expected, &output)
                .map_err(|_| Refusal::TargetInvalid)?;
        }
        Ok(Projection {
            candidate,
            pairs,
            unconverted,
            unrecognized_members,
        })
    }
}

#[cfg(test)]
#[path = "peer_records_tests.rs"]
mod tests;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct PeerRecordGroup {
    pub id: String,
    pub fields: Vec<String>,
    pub meaning: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reported_details: bool,
}

impl PeerRecordGroup {
    pub(crate) const DOWNLOAD_SOURCE: &str = "file.download_info.src_endpoint";
    pub(crate) const OBSERVATION_SOURCE: &str = "network_observation_point";
    pub(crate) const OBSERVATION_TARGET: &str = "event.ecspect.network_observation.endpoint";

    pub(crate) fn is_evidence_field(field: &str) -> bool {
        matches!(field, "evidences.src_endpoint" | "evidences.dst_endpoint")
    }

    pub(super) fn association_id(&self) -> Option<&str> {
        (self.evidence_endpoints() || self.download_endpoint()).then_some(self.id.as_str())
    }

    fn evidence_endpoints(&self) -> bool {
        self.fields
            .iter()
            .all(|field| Self::is_evidence_field(field))
    }

    fn download_endpoint(&self) -> bool {
        self.fields.len() == 1 && self.fields[0] == Self::DOWNLOAD_SOURCE
    }

    fn observation_endpoint(&self) -> bool {
        self.fields.len() == 1 && self.fields[0] == Self::OBSERVATION_SOURCE
    }

    pub(super) fn check(&self) -> Result<(), Error> {
        if !super::contract::name(&self.id)
            || self.fields.is_empty()
            || self.fields.len() > 2
            || (!self.observation_endpoint()
                && !self.evidence_endpoints()
                && !self.download_endpoint()
                && self
                    .fields
                    .iter()
                    .any(|field| !matches!(field.as_str(), "src_endpoint" | "dst_endpoint")))
            || self.reported_details
                && (self.observation_endpoint()
                    || self.evidence_endpoints()
                    || self.download_endpoint())
            || self.fields.windows(2).any(|fields| fields[0] == fields[1])
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
        {
            return Err(invalid("invalid peer record group"));
        }
        Ok(())
    }

    pub(super) fn owned_paths(&self) -> impl Iterator<Item = String> + '_ {
        let owner = if self.observation_endpoint() {
            Self::OBSERVATION_TARGET
        } else {
            POOL
        };
        let evidence = self.evidence_endpoints();
        let download = self.download_endpoint();
        let nested = evidence || download;
        std::iter::once(owner.to_owned())
            .chain(evidence.then(|| "ecspect.target.finding_evidence".into()))
            .chain(download.then(|| "file".into()))
            .chain(
                self.fields
                    .iter()
                    .filter(|field| field.as_str() != Self::OBSERVATION_SOURCE)
                    .flat_map(move |field| {
                        let role = if matches!(
                            field.as_str(),
                            "src_endpoint" | "evidences.src_endpoint" | Self::DOWNLOAD_SOURCE
                        ) {
                            "source"
                        } else {
                            "destination"
                        };
                        let reference_or_array = if nested {
                            role.to_owned()
                        } else {
                            format!("ecspect.target.event.{field}_ref")
                        };
                        std::iter::once(reference_or_array).chain(
                            MEMBERS
                                .iter()
                                .filter(move |_| !nested)
                                .map(move |member| format!("{role}.{}", member.carrier)),
                        )
                    }),
            )
    }
}

pub(super) fn optional_group<'de, D>(deserializer: D) -> Result<Option<PeerRecordGroup>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde::Deserialize::deserialize(deserializer).map(Some)
}

#[derive(Debug, serde::Serialize)]
pub struct PeerRecordResult {
    pub pairs: Vec<(String, String)>,
    pub unconverted: Vec<String>,
    pub unrecognized_members: usize,
}

impl PeerRecordGroup {
    pub(crate) fn roles(&self) -> impl Iterator<Item = (&str, &str)> {
        self.fields.iter().map(|field| {
            (
                field.as_str(),
                match field.as_str() {
                    "src_endpoint" | "evidences.src_endpoint" | Self::DOWNLOAD_SOURCE => "source",
                    Self::OBSERVATION_SOURCE => "third_party",
                    _ => "destination",
                },
            )
        })
    }

    pub(crate) fn detail_members(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        reported_details::placements().filter(|_| self.reported_details)
    }

    pub(crate) fn members() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
        MEMBERS
            .iter()
            .map(|member| (member.source, member.carrier, member.reference))
    }
}
