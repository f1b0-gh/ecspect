//! Nested evidence endpoints append carriers only after checking explicit parent identities.
use super::{
    Domain, MEMBERS, POOL, POOL_PATH, POOL_POINTER, Projection, Refusal, admit_members, invalid,
    resolve_pointer,
};
use crate::{
    Error,
    conversion::{
        AssociationDeclaration, ObjectAssociationPlan, SourceObjectSelector, TextWitness,
        source_text,
    },
    packages::transition::edit::{LocatedEdit, Segment, render_at_and_append_objects},
    raw_document::{RawDocument, RawNode},
    validation::ValidationPlan,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const EVIDENCE: &str = "ecspect.target.finding_evidence";
const EVIDENCE_POINTER: &str = "/ecspect/target/finding_evidence/";

struct Role {
    field: &'static str,
    native: &'static str,
    pointer: &'static str,
    binding: &'static str,
}

const ROLES: [Role; 2] = [
    Role {
        field: "src_endpoint",
        native: "source",
        pointer: "src_endpoint_ref",
        binding: "finding_evidence_src_endpoint",
    },
    Role {
        field: "dst_endpoint",
        native: "destination",
        pointer: "dst_endpoint_ref",
        binding: "finding_evidence_dst_endpoint",
    },
];

struct Pending {
    carrier: Vec<u8>,
    observation: Vec<u8>,
    pointer: Vec<u8>,
    role: &'static Role,
    target_index: usize,
}

pub(super) struct Prepared {
    association: ObjectAssociationPlan,
    roles: Vec<(&'static Role, SourceObjectSelector)>,
    attributes: BTreeSet<String>,
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        fields: &[&str],
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let invalid = || invalid("invalid nested Finding endpoint route");
        let selector = SourceObjectSelector::from_reference(reference, class, &["evidences"])?;
        let owners = native.object_selector(EVIDENCE)?;
        if selector.object_type() != "evidences"
            || !owners.admits_root_array()
            || !native.object_selector(POOL)?.admits_root_array()
            || !source_text::scalar(
                reference,
                &reference["objects"]["evidences"]["attributes"]["uid"],
            )
            || !native.occurrence_scalar(&format!("{EVIDENCE}.identifier"), true)
        {
            return Err(invalid());
        }
        let association = ObjectAssociationPlan::new(
            selector,
            owners,
            vec![TextWitness {
                source_depth: 0,
                source_field: "uid".into(),
                target_depth: 0,
                target_field: "identifier".into(),
            }],
        )?
        .with_unique_identifier_witness(0, false)?
        .with_preserved_target_owners()?;
        let attributes = reference["objects"]["network_endpoint"]["attributes"]
            .as_object()
            .ok_or_else(invalid)?;
        if MEMBERS.iter().any(|member| {
            attributes.get(member.source).is_none_or(|field| {
                field["type"] != member.source_kind
                    || !matches!(field.get("is_array"), None | Some(Value::Bool(false)))
                    || field.get("enum").is_some()
            })
        }) {
            return Err(invalid());
        }
        let mut roles = Vec::new();
        for role in ROLES.iter().filter(|role| {
            fields
                .iter()
                .any(|field| field.strip_prefix("evidences.") == Some(role.field))
        }) {
            let selector =
                SourceObjectSelector::from_reference(reference, class, &["evidences", role.field])?;
            if selector.object_type() != "network_endpoint"
                || !native.object_selector(role.native)?.admits_root_array()
            {
                return Err(invalid());
            }
            native.check_reference_binding(
                role.binding,
                &format!("{EVIDENCE}.{}", role.pointer),
                POOL,
                None,
            )?;
            native.check_reference_binding(
                &format!("endpoint_{}_owner", role.native),
                &format!("{POOL}.native_ref"),
                role.native,
                None,
            )?;
            for member in &MEMBERS {
                let carrier = format!("{}.{}", role.native, member.carrier);
                if !native.context_witness_scalar(&carrier, member.ecs_kind) {
                    return Err(invalid());
                }
                native.check_primitive_reference_alternative(
                    &format!("endpoint_{}", member.reference),
                    &format!("{POOL}.{}", member.reference),
                    &carrier,
                    member.value_type,
                )?;
            }
            roles.push((role, selector));
        }
        if roles.len() != fields.len() {
            return Err(invalid());
        }
        Ok(Self {
            association,
            roles,
            attributes: attributes.keys().cloned().collect(),
        })
    }

    pub(super) fn project(
        &self,
        input: &RawDocument<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
        originals: (&[u8], &[u8]),
        proof: Option<&AssociationDeclaration>,
    ) -> Result<Projection, Refusal> {
        let selected = self
            .roles
            .iter()
            .map(|(role, selector)| {
                selector
                    .select(input)
                    .map(|selection| (*role, selection))
                    .map_err(|_| Refusal::SourceValue)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let root = context.root();
        let pool = resolve_pointer(root, POOL_POINTER);
        let pool_count = array_count(pool)?;
        let owner_uses = reference_counts(pool, &["native_ref"])?;
        let parent_uses = reference_counts(
            resolve_pointer(root, EVIDENCE_POINTER.trim_end_matches('/')),
            &["src_endpoint_ref", "dst_endpoint_ref"],
        )?;
        let mut active_owners = BTreeSet::new();
        for (_, selection) in &selected {
            for occurrence in &selection.occurrences {
                let [parent] = occurrence.ancestors.as_slice() else {
                    return Err(Refusal::Association);
                };
                active_owners.insert(parent.as_str());
            }
        }
        // A retained native reference on an owner with the same source identity
        // must be covered even when its last endpoint is missing on this input.
        // This only requests proof; it never selects or writes a target owner.
        let native_evidence = resolve_pointer(root, EVIDENCE_POINTER.trim_end_matches('/'));
        let retained_ids: BTreeSet<_> = native_evidence
            .and_then(RawNode::items)
            .into_iter()
            .flatten()
            .filter(|owner| {
                self.roles
                    .iter()
                    .any(|(role, _)| owner.get(role.pointer).is_some())
            })
            .filter_map(|owner| owner.get("identifier").and_then(RawNode::string))
            .filter(|id| !id.is_empty())
            .collect();
        let retained_parents: Vec<_> = input
            .root()
            .get("evidences")
            .and_then(RawNode::items)
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, owner)| {
                owner
                    .get("uid")
                    .and_then(RawNode::string)
                    .is_some_and(|id| retained_ids.contains(id))
            })
            .map(|(index, _)| format!("/evidences/{index}"))
            .collect();
        active_owners.extend(retained_parents.iter().map(String::as_str));
        let Some(proof) = proof else {
            if !active_owners.is_empty() {
                return Err(Refusal::Association);
            }
            if !native.validate(context).structure_valid() {
                return Err(Refusal::TargetInvalid);
            }
            return Ok(Projection {
                candidate: context
                    .write_compact()
                    .map_err(|_| Refusal::Representation)?,
                pairs: Vec::new(),
                unconverted: Vec::new(),
                unrecognized_members: 0,
            });
        };
        active_owners.extend(proof.pairs.iter().map(|p| p.source.as_str()));
        let approved = self
            .association
            .verify_selected(originals.0, originals.1, proof, Some(&active_owners))
            .map_err(|_| Refusal::Association)?;
        let parents: BTreeMap<_, _> = approved
            .pairs
            .iter()
            .map(|pair| (pair.source.as_str(), pair.target.as_str()))
            .collect();
        for pair in &approved.pairs {
            let source = resolve_pointer(input.root(), &pair.source).ok_or(Refusal::Association)?;
            let target = resolve_pointer(root, &pair.target).ok_or(Refusal::Association)?;
            for (role, _) in &self.roles {
                if source.get(role.field).is_none() && target.get(role.pointer).is_some() {
                    return Err(Refusal::TargetWithoutSource);
                }
            }
        }
        let mut pending = Vec::new();
        let mut pairs = Vec::new();
        let mut unconverted = Vec::new();
        let mut unrecognized_members = 0;
        let mut links: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for (role, endpoints) in selected {
            let endpoint_binding = format!("endpoint_{}_owner", role.native);
            let mut new_carriers = 0;
            if pending.len().saturating_add(endpoints.occurrences.len()) > 4096 / 3 {
                return Err(Refusal::OutputLimit);
            }
            for endpoint in endpoints.occurrences {
                let [parent] = endpoint.ancestors.as_slice() else {
                    return Err(Refusal::Association);
                };
                let target = parents.get(parent.as_str()).ok_or(Refusal::Association)?;
                let index = target
                    .strip_prefix(EVIDENCE_POINTER)
                    .and_then(|value| value.parse().ok())
                    .ok_or(Refusal::Association)?;
                let owner = resolve_pointer(root, target).ok_or(Refusal::Association)?;
                let (carrier, pointer, reused) = if let Some(existing) = owner.get(role.pointer) {
                    let pointer = existing.string().ok_or(Refusal::TargetConflict)?;
                    if parent_uses.get(pointer) != Some(&1)
                        || !pointer.starts_with(&format!("{POOL_POINTER}/"))
                    {
                        return Err(Refusal::TargetConflict);
                    }
                    let row = resolve_pointer(root, pointer).ok_or(Refusal::TargetConflict)?;
                    let carrier = row
                        .get("native_ref")
                        .and_then(RawNode::string)
                        .ok_or(Refusal::TargetConflict)?;
                    if row.get("native_scope").and_then(RawNode::string) != Some(role.native)
                        || row.get("source_kind").and_then(RawNode::string)
                            != Some("network_endpoint")
                        || owner_uses.get(carrier) != Some(&1)
                    {
                        return Err(Refusal::TargetConflict);
                    }
                    (carrier.to_owned(), pointer.to_owned(), Some(row))
                } else {
                    let index = array_count(root.get(role.native))? + new_carriers;
                    let pool_index = pool_count + pending.len();
                    if index >= 4096 || pool_index >= 4096 {
                        return Err(Refusal::OutputLimit);
                    }
                    new_carriers += 1;
                    (
                        format!("/{}/{index}", role.native),
                        format!("{POOL_POINTER}/{pool_index}"),
                        None,
                    )
                };
                let admitted = admit_members(endpoint.value)?;
                if reused.is_some_and(|row| {
                    MEMBERS.iter().any(|member| {
                        row.get(member.reference).is_some()
                            != admitted
                                .fields
                                .iter()
                                .any(|(supplied, _, _)| supplied.source == member.source)
                    })
                }) {
                    return Err(Refusal::TargetWithoutSource);
                }
                let mut row = json!({"source_kind":"network_endpoint","native_scope":role.native,
                                 "native_ref":carrier});
                let mut fields = Vec::new();
                pairs.push((endpoint.pointer.clone(), pointer.clone()));
                links
                    .entry(role.binding.into())
                    .or_default()
                    .push((format!("{target}/{}", role.pointer), pointer.clone()));
                links
                    .entry(endpoint_binding.clone())
                    .or_default()
                    .push((format!("{pointer}/native_ref"), carrier.clone()));
                for (member, value, domain) in admitted.fields {
                    let carrier_member = format!("{carrier}/{}", member.carrier);
                    if let Some(previous) = reused {
                        let existing = resolve_pointer(root, &carrier_member)
                            .ok_or(Refusal::TargetConflict)?;
                        if previous.get(member.reference).and_then(RawNode::string)
                            != Some(carrier_member.as_str())
                            || Domain::read(member.source, existing) != Some(domain)
                            || domain == Domain::Host && existing.string() != value.string()
                        {
                            return Err(Refusal::TargetConflict);
                        }
                    } else {
                        fields.push(format!(
                            "\"{}\":{}",
                            member.carrier,
                            value.write_compact().map_err(|_| Refusal::Representation)?
                        ));
                    }
                    row[member.reference] = json!(carrier_member);
                    links
                        .entry(format!("endpoint_{}", member.reference))
                        .or_default()
                        .push((
                            format!("{pointer}/{}", member.reference),
                            carrier_member.clone(),
                        ));
                    pairs.push((
                        format!("{}/{}", endpoint.pointer, member.source),
                        carrier_member,
                    ));
                }
                for (key, _) in admitted.node.members().ok_or(Refusal::SourceValue)? {
                    if !MEMBERS.iter().any(|member| member.source == key) {
                        if self.attributes.contains(key) {
                            unconverted.push(format!("{}/{key}", endpoint.pointer));
                        } else {
                            unrecognized_members += 1;
                        }
                    }
                }
                if reused.is_none() {
                    pending.push(Pending {
                        carrier: format!("{{{}}}", fields.join(",")).into_bytes(),
                        observation: serde_json::to_vec(&row)
                            .map_err(|_| Refusal::Representation)?,
                        pointer: serde_json::to_vec(&pointer)
                            .map_err(|_| Refusal::Representation)?,
                        role,
                        target_index: index,
                    });
                }
            }
        }
        let mut documents = Vec::with_capacity(pending.len());
        let mut carrier_paths = Vec::with_capacity(pending.len());
        let mut pointer_paths = Vec::with_capacity(pending.len());
        for entry in &pending {
            documents.push([
                RawDocument::parse(&entry.carrier).map_err(|_| Refusal::Representation)?,
                RawDocument::parse(&entry.observation).map_err(|_| Refusal::Representation)?,
                RawDocument::parse(&entry.pointer).map_err(|_| Refusal::Representation)?,
            ]);
            carrier_paths.push([Segment::Key(entry.role.native)]);
            pointer_paths.push([
                Segment::Key("ecspect"),
                Segment::Key("target"),
                Segment::Key("finding_evidence"),
                Segment::Index(entry.target_index),
                Segment::Key(entry.role.pointer),
            ]);
        }
        let appends = documents
            .iter()
            .zip(&carrier_paths)
            .flat_map(|(doc, carrier)| {
                [
                    LocatedEdit {
                        value: doc[0].root(),
                        target: carrier,
                    },
                    LocatedEdit {
                        value: doc[1].root(),
                        target: &POOL_PATH,
                    },
                ]
            })
            .collect::<Vec<_>>();
        let edits = documents
            .iter()
            .zip(&pointer_paths)
            .map(|(doc, path)| LocatedEdit {
                value: doc[2].root(),
                target: path,
            })
            .collect::<Vec<_>>();
        let candidate = render_at_and_append_objects(root, &edits, &appends)
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
        let output = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&output).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        for (name, bindings) in links {
            let expected = bindings
                .iter()
                .map(|(left, right)| (left.as_str(), right.as_str()))
                .collect::<Vec<_>>();
            native
                .verify_constructed_inline_links(&name, &expected, &output)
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

fn reference_counts<'a>(
    node: Option<RawNode<'a>>,
    fields: &[&str],
) -> Result<BTreeMap<&'a str, usize>, Refusal> {
    let mut counts = BTreeMap::new();
    if let Some(array) = node {
        let items = array.items().ok_or(Refusal::TargetConflict)?;
        for row in items {
            for field in fields {
                if let Some(pointer) = row.get(field).and_then(RawNode::string) {
                    *counts.entry(pointer).or_insert(0) += 1;
                }
            }
        }
    }
    Ok(counts)
}

fn array_count(node: Option<RawNode<'_>>) -> Result<usize, Refusal> {
    node.map(|value| {
        value
            .items()
            .map(|items| items.len())
            .ok_or(Refusal::TargetConflict)
    })
    .transpose()
    .map(|count| count.unwrap_or(0))
}
