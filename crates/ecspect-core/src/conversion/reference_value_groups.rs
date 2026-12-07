//! Coordinated primitive carriers and ordered native role references.
//! Identity is read only from original context; publication still validates the event.
use super::{Error, Refusal, SourceObjectSelector, invalid};
use crate::{
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{self, LocatedEdit, Segment},
    },
    raw_document::{RawDocument, RawNode},
    validation::{NativeObjectSelector, NativeReferenceChain, NativeReferenceLink, ValidationPlan},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const BUDGET: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ValueEncoding {
    Scalar,
    Array,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceValueMember {
    pub source: String,
    pub source_encoding: ValueEncoding,
    pub target_field: String,
    pub target_encoding: ValueEncoding,
    pub reference: String,
    pub binding: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ValueMembership {
    pub member: String,
    pub collection: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceValuePoolKind {
    NativeIp,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceValuePool {
    pub owner: String,
    pub kind: ReferenceValuePoolKind,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceValueGroup {
    pub id: String,
    pub meaning: String,
    pub source_path: String,
    pub source_object: String,
    pub source_identity: String,
    pub anchor: String,
    pub identity_link: NativeReferenceLink,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_pool: Option<ReferenceValuePool>,
    pub members: Vec<ReferenceValueMember>,
    #[serde(default)]
    pub memberships: Vec<ValueMembership>,
}

fn name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn path(s: &str) -> bool {
    s.len() <= 1024 && s.split('.').count() <= 16 && s.split('.').all(name)
}
impl ReferenceValueGroup {
    pub(crate) fn carrier_owner(&self) -> &str {
        self.shared_pool
            .as_ref()
            .map_or(&self.identity_link.owner, |p| &p.owner)
    }
    pub(super) fn check(&self) -> Result<(), Error> {
        if !name(&self.id)
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
            || !path(&self.source_path)
            || !name(&self.source_object)
            || !name(&self.source_identity)
            || !path(&self.anchor)
            || !path(&self.identity_link.owner)
            || !name(&self.identity_link.reference)
            || self.identity_link.field.as_deref().is_none_or(|s| !name(s))
            || self.members.is_empty()
            || self.members.len() > 16
            || self.memberships.len() > 8
        {
            return Err(invalid("invalid reference value group or bounds"));
        }
        if self.shared_pool.as_ref().is_some_and(|p| !path(&p.owner))
            || self.shared_pool.is_some()
                && self
                    .members
                    .iter()
                    .any(|m| m.target_encoding != ValueEncoding::Array)
        {
            return Err(invalid(
                "shared pool requires a native owner and array carriers",
            ));
        }
        let mut sources = BTreeMap::new();
        let mut references = BTreeSet::from([self.identity_link.reference.as_str()]);
        let mut carriers = BTreeMap::new();
        for m in &self.members {
            if !name(&m.source)
                || m.source == self.source_identity
                || !path(&m.target_field)
                || !name(&m.reference)
                || !name(&m.binding)
                || !references.insert(&m.reference)
                || sources.insert(&m.source, m.source_encoding).is_some()
                || (m.source_encoding == ValueEncoding::Array
                    && m.target_encoding == ValueEncoding::Scalar)
                || self
                    .identity_link
                    .field
                    .as_deref()
                    .is_some_and(|p| super::record_groups::overlaps(p, &m.target_field))
            {
                return Err(invalid(
                    "duplicate, overlapping or invalid reference value member",
                ));
            }
            if let Some(previous) = carriers.insert(&m.target_field, m.target_encoding)
                && (previous != m.target_encoding || previous == ValueEncoding::Scalar)
            {
                return Err(invalid("shared carrier requires one array encoding"));
            }
        }
        if carriers.len() > 8 {
            return Err(invalid("reference value carrier limit"));
        }
        let fields: Vec<_> = carriers.keys().collect();
        for (i, a) in fields.iter().enumerate() {
            if fields[i + 1..]
                .iter()
                .any(|b| super::record_groups::overlaps(a, b))
            {
                return Err(invalid("overlapping reference value carriers"));
            }
        }
        let mut membership = BTreeSet::new();
        for pair in &self.memberships {
            if sources.get(&pair.member) != Some(&ValueEncoding::Scalar)
                || sources.get(&pair.collection) != Some(&ValueEncoding::Array)
                || !membership.insert((&pair.member, &pair.collection))
            {
                return Err(invalid(
                    "membership requires distinct declared scalar and collection",
                ));
            }
        }
        Ok(())
    }
    pub(super) fn owned_paths(&self) -> Vec<String> {
        self.members
            .iter()
            .flat_map(|m| {
                [
                    format!("{}.{}", self.carrier_owner(), m.target_field),
                    format!("{}.{}", self.anchor, m.reference),
                ]
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    pub(super) fn source_paths(&self) -> Vec<String> {
        self.members
            .iter()
            .map(|m| format!("{}.{}", self.source_path, m.source))
            .collect()
    }
}

pub(super) struct Prepared {
    source: SourceObjectSelector,
    presence: super::source_presence::Plan,
    routes: Vec<Native>,
}
struct Native {
    anchor: NativeObjectSelector,
    owner: NativeObjectSelector,
    identity: NativeReferenceChain,
    references: Vec<crate::validation::ReferenceInsertionPlan>,
}

impl Prepared {
    pub(super) fn compile(
        group: &ReferenceValueGroup,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
        writers: &[String],
    ) -> Result<Self, Error> {
        group.check()?;
        let source = SourceObjectSelector::from_reference(
            reference,
            class,
            &group.source_path.split('.').collect::<Vec<_>>(),
        )?;
        if !source.is_singleton() || source.object_type() != group.source_object {
            return Err(invalid(
                "reference value group requires the exact singleton source owner",
            ));
        }
        let attrs = &reference["objects"][&group.source_object]["attributes"];
        let identity = &attrs[&group.source_identity];
        if !super::source_text::text_type(reference, identity)
            || identity["is_array"] == true
            || identity.get("enum").is_some()
        {
            return Err(invalid(
                "reference value identity requires independent scalar source text",
            ));
        }
        for m in &group.members {
            if group.shared_pool.is_some()
                && !super::source_text::ip_type(reference, &attrs[&m.source])
            {
                return Err(invalid("native IP pool requires a pinned IP source type"));
            }
            let encoding = match m.source_encoding {
                ValueEncoding::Scalar => super::ObjectTextSourceEncoding::Text,
                ValueEncoding::Array => super::ObjectTextSourceEncoding::TextArray,
            };
            super::object_text::check_source_field(
                &group.source_path.split('.').collect::<Vec<_>>(),
                &group.source_object,
                &m.source,
                encoding,
                reference,
                class,
            )?;
        }
        let presence = super::source_presence::Plan::compile_with_text_collections(
            reference,
            &group.source_object,
        )?;
        let mut routes = Vec::new();
        for plan in plans {
            let anchor = plan.object_selector(&group.anchor)?;
            if !anchor.is_singleton() {
                return Err(invalid("reference value anchor must be singleton"));
            }
            let identity = NativeReferenceChain::compile(
                plan,
                &group.anchor,
                std::slice::from_ref(&group.identity_link),
            )?;
            let mut protected = identity.source_condition_fields();
            protected.extend(plan.reference_insertion_conditions(
                &group.identity_link.binding,
                &format!("{}.{}", group.anchor, group.identity_link.reference),
                &format!(
                        "{}.{}",
                        group.identity_link.owner,
                        group
                            .identity_link
                            .field
                            .as_deref()
                            .ok_or_else(|| invalid("identity terminal missing"))?
                    ),
            )?);
            if let Some((field, _)) = &group.identity_link.scope {
                protected.push(format!("{}.{}", group.identity_link.owner, field));
            }
            protected.push(format!(
                "{}.{}",
                group.anchor, group.identity_link.reference
            ));
            if let Some(field) = &group.identity_link.field {
                protected.push(format!("{}.{}", group.identity_link.owner, field));
            }
            let mut references = Vec::new();
            for m in &group.members {
                let carrier = format!("{}.{}", group.carrier_owner(), m.target_field);
                let reference_path = format!("{}.{}", group.anchor, m.reference);
                let admitted = |p: &str, e: ValueEncoding| match e {
                    ValueEncoding::Scalar => plan.occurrence_scalar(p, true),
                    ValueEncoding::Array => plan.occurrence_text_array(p),
                };
                let carrier_admitted = if group.shared_pool.is_some() {
                    plan.native_ip_array(&carrier)
                } else {
                    admitted(&carrier, m.target_encoding)
                };
                if !carrier_admitted || !admitted(&reference_path, m.source_encoding) {
                    return Err(invalid(
                        "reference value carrier or reference encoding differs",
                    ));
                }
                references.push(plan.reference_insertion(&m.binding, &reference_path, &carrier)?);
                protected.extend(plan.reference_insertion_conditions(
                    &m.binding,
                    &reference_path,
                    &carrier,
                )?);
            }
            if protected
                .iter()
                .any(|p| writers.iter().any(|w| super::record_groups::overlaps(p, w)))
            {
                return Err(invalid(
                    "reference value writer overlaps original identity or applicability",
                ));
            }
            routes.push(Native {
                anchor,
                identity,
                references,
                owner: plan.object_selector(group.carrier_owner())?,
            });
        }
        Ok(Self {
            source,
            presence,
            routes,
        })
    }

    pub(super) fn project(
        &self,
        group: &ReferenceValueGroup,
        route: usize,
        source: &RawDocument<'_>,
        original: &RawDocument<'_>,
        staged: &RawDocument<'_>,
    ) -> Result<(String, ReferenceValueGroupResult), Refusal> {
        let native = self.routes.get(route).ok_or(Refusal::Representation)?;
        let selected = self
            .source
            .select(source)
            .map_err(|_| Refusal::SourceValue)?;
        let [source] = selected.occurrences.as_slice() else {
            return Err(Refusal::SourceValue);
        };
        self.presence
            .validate(source.value)
            .map_err(|_| Refusal::SourceValue)?;
        let anchors = native
            .anchor
            .select(original)
            .map_err(|_| Refusal::Association)?;
        let [anchor] = anchors.occurrences.as_slice() else {
            return Err(Refusal::Association);
        };
        if group.shared_pool.is_some()
            && group
                .members
                .iter()
                .all(|m| source.value.get(&m.source).is_none())
        {
            let mut budget = BUDGET;
            let mut fields = Vec::new();
            for m in &group.members {
                let observed = observe(anchor.value, &[&m.reference]);
                match observed.observation.state {
                    ObservationState::Absent => {}
                    ObservationState::Present => return Err(Refusal::TargetWithoutSource),
                    _ => return Err(Refusal::ContextShape),
                }
                fields.push(field_effect(
                    &anchor.pointer,
                    &m.reference,
                    ReferenceValueEffect::Absent,
                    &mut budget,
                )?);
            }
            let candidate = edit::render_at(staged.root(), &[])
                .map_err(|_| Refusal::ContextShape)?
                .ok_or(Refusal::OutputLimit)?;
            return Ok((
                candidate,
                ReferenceValueGroupResult {
                    group: group.id.clone(),
                    source: source.pointer.clone(),
                    owner: None,
                    anchor: anchor.pointer.clone(),
                    roles: Vec::new(),
                    inserted_fields: 0,
                    identity: None,
                    fields,
                    skipped: true,
                },
            ));
        }
        let id = source
            .value
            .get(&group.source_identity)
            .and_then(|v| v.string())
            .filter(|s| !s.trim().is_empty())
            .ok_or(Refusal::SourceContextIdentity)?;
        let resolved = native
            .identity
            .resolve_optional(original, &anchor.pointer)
            .map_err(|_| Refusal::SourceContextIdentity)?
            .ok_or(Refusal::SourceContextIdentity)?;
        if resolved.value.and_then(|v| v.string()) != Some(id) {
            return Err(Refusal::SourceContextIdentity);
        }
        let suffix = format!(
            "/{}",
            group
                .identity_link
                .field
                .as_deref()
                .ok_or(Refusal::Representation)?
        );
        let owner_pointer = resolved
            .pointer
            .strip_suffix(&suffix)
            .ok_or(Refusal::Association)?;
        let owners = native
            .owner
            .select(original)
            .map_err(|_| Refusal::Association)?;
        let mut budget = BUDGET;
        let owner = if group.shared_pool.is_some() {
            charge(
                &mut budget,
                owners
                    .occurrences
                    .len()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )?;
            let mut eligible: Vec<_> = owners.occurrences.iter().collect();
            for (member, authority) in group.members.iter().zip(&native.references) {
                if source.value.get(&member.source).is_none() {
                    continue;
                }
                let targets = authority
                    .allowed_targets(
                        original,
                        &format!("{}/{}", anchor.pointer, member.reference),
                        &mut budget,
                    )
                    .map_err(|_| Refusal::OutputLimit)?;
                let field = member.target_field.replace('.', "/");
                eligible.retain(|owner| targets.contains(&format!("{}/{field}", owner.pointer)));
                if eligible.is_empty() {
                    return Err(Refusal::Association);
                }
            }
            let [owner] = eligible.as_slice() else {
                return Err(Refusal::Association);
            };
            *owner
        } else {
            owners
                .occurrences
                .iter()
                .find(|o| o.pointer == owner_pointer)
                .ok_or(Refusal::Association)?
        };
        charge(
            &mut budget,
            source
                .pointer
                .len()
                .saturating_add(owner.pointer.len())
                .saturating_add(anchor.pointer.len())
                .saturating_add(group.id.len()),
        )?;
        charge(
            &mut budget,
            source
                .pointer
                .len()
                .saturating_add(group.source_identity.len())
                .saturating_add(resolved.pointer.len())
                .saturating_add(anchor.pointer.len())
                .saturating_add(group.identity_link.reference.len())
                .saturating_add(group.identity_link.binding.len())
                .saturating_add(64),
        )?;
        let identity = ReferenceValueIdentity {
            source: format!("{}/{}", source.pointer, group.source_identity),
            target: resolved.pointer.clone(),
            reference: format!("{}/{}", anchor.pointer, group.identity_link.reference),
            binding: group.identity_link.binding.clone(),
        };
        for (member, authority) in group.members.iter().zip(&native.references) {
            if group.shared_pool.is_none()
                && source.value.get(&member.source).is_some()
                && !authority.allows(
                    original,
                    &format!("{}/{}", anchor.pointer, member.reference),
                    &format!(
                        "{}/{}",
                        owner.pointer,
                        member.target_field.replace('.', "/")
                    ),
                )
            {
                return Err(Refusal::Association);
            }
        }
        let mut values = BTreeMap::<&str, Vec<&str>>::new();
        for m in &group.members {
            let Some(node) = source.value.get(&m.source) else {
                continue;
            };
            let mut texts = Vec::new();
            match m.source_encoding {
                ValueEncoding::Scalar => {
                    let text = node.string().ok_or(Refusal::SourceValue)?;
                    charge(&mut budget, text.len().saturating_add(32))?;
                    texts.push(text);
                }
                ValueEncoding::Array => {
                    for item in node.items().ok_or(Refusal::SourceValue)? {
                        let text = item.string().ok_or(Refusal::SourceValue)?;
                        charge(&mut budget, text.len().saturating_add(32))?;
                        texts.push(text);
                    }
                }
            }
            values.insert(&m.source, texts);
        }
        for pair in &group.memberships {
            if let (Some(member), Some(collection)) = (
                values.get(pair.member.as_str()),
                values.get(pair.collection.as_str()),
            ) && member.iter().any(|m| !collection.contains(m))
            {
                return Err(Refusal::SourceValue);
            }
        }
        let mut carriers = BTreeMap::<&str, Vec<&str>>::new();
        let mut indexes = BTreeMap::<&str, BTreeMap<&str, usize>>::new();
        if group.shared_pool.is_some() {
            for m in &group.members {
                if !values.contains_key(m.source.as_str())
                    || carriers.contains_key(m.target_field.as_str())
                {
                    continue;
                }
                let observed = observe(owner.value, &m.target_field.split('.').collect::<Vec<_>>());
                let carrier = carriers.entry(&m.target_field).or_default();
                let index = indexes.entry(&m.target_field).or_default();
                match (observed.observation.state, observed.node) {
                    (ObservationState::Absent, _) => {}
                    (ObservationState::Present, Some(node)) => {
                        for item in node.items().ok_or(Refusal::ContextShape)? {
                            let text = item.string().ok_or(Refusal::ContextShape)?;
                            charge(&mut budget, text.len().saturating_add(32))?;
                            index.entry(text).or_insert(carrier.len());
                            carrier.push(text);
                        }
                    }
                    _ => return Err(Refusal::ContextShape),
                }
            }
        }
        let mut references = BTreeMap::<&str, Value>::new();
        let mut roles = Vec::new();
        for m in &group.members {
            let Some(texts) = values.get(m.source.as_str()) else {
                continue;
            };
            let carrier = carriers.entry(&m.target_field).or_default();
            let index = indexes.entry(&m.target_field).or_default();
            let mut refs = Vec::new();
            for text in texts {
                let next = carrier.len();
                let position = *index.entry(text).or_insert_with(|| {
                    carrier.push(text);
                    next
                });
                let length = owner
                    .pointer
                    .len()
                    .saturating_add(m.target_field.len())
                    .saturating_add(32);
                charge(&mut budget, length.saturating_mul(2))?;
                let pointer = format!(
                    "{}/{}{}",
                    owner.pointer,
                    m.target_field.replace('.', "/"),
                    if m.target_encoding == ValueEncoding::Array {
                        format!("/{position}")
                    } else {
                        String::new()
                    }
                );
                refs.push(Value::String(pointer));
            }
            let value = if m.source_encoding == ValueEncoding::Array {
                Value::Array(refs)
            } else {
                refs.pop().ok_or(Refusal::Representation)?
            };
            references.insert(&m.reference, value);
            charge(
                &mut budget,
                source
                    .pointer
                    .len()
                    .saturating_add(m.source.len())
                    .saturating_add(anchor.pointer.len())
                    .saturating_add(m.reference.len())
                    .saturating_add(2),
            )?;
            roles.push(ReferenceValueRoleResult {
                source: format!("{}/{}", source.pointer, m.source),
                reference: format!("{}/{}", anchor.pointer, m.reference),
                values: texts.len(),
            });
        }
        let mut writes = Vec::<(String, String, String)>::new();
        let mut appended = BTreeSet::new();
        let mut handled = BTreeSet::new();
        let mut fields = Vec::new();
        for m in &group.members {
            let effect = check_write(
                anchor.value,
                &m.reference,
                references.get(m.reference.as_str()),
                &anchor.pointer,
                &mut writes,
                &mut budget,
            )?;
            fields.push(field_effect(
                &anchor.pointer,
                &m.reference,
                effect,
                &mut budget,
            )?);
            if !handled.insert(&m.target_field) {
                continue;
            }
            let proposed =
                carriers
                    .get(m.target_field.as_str())
                    .map(|items| match m.target_encoding {
                        ValueEncoding::Array => {
                            Value::Array(items.iter().map(|s| Value::String((*s).into())).collect())
                        }
                        ValueEncoding::Scalar => {
                            Value::String(items.first().copied().unwrap_or_default().into())
                        }
                    });
            let before = writes.len();
            let effect = if group.shared_pool.is_some() {
                check_pool_write(
                    owner.value,
                    &m.target_field,
                    proposed.as_ref(),
                    &owner.pointer,
                    &mut writes,
                    &mut budget,
                )?
            } else {
                check_write(
                    owner.value,
                    &m.target_field,
                    proposed.as_ref(),
                    &owner.pointer,
                    &mut writes,
                    &mut budget,
                )?
            };
            if effect == ReferenceValueEffect::Appended {
                appended.insert(before);
            }
            fields.push(field_effect(
                &owner.pointer,
                &m.target_field,
                effect,
                &mut budget,
            )?);
        }
        let documents = writes
            .iter()
            .map(|(_, _, s)| RawDocument::parse(s.as_bytes()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::OutputLimit)?;
        let paths = writes
            .iter()
            .map(|(owner, field, _)| {
                let mut path = super::object_integer::typed_owner(staged.root(), owner)?;
                path.extend(field.split('.').map(Segment::Key));
                Ok(path)
            })
            .collect::<Result<Vec<_>, Error>>()
            .map_err(|_| Refusal::ContextShape)?;
        let (append_edits, insert_edits): (Vec<_>, Vec<_>) = documents
            .iter()
            .zip(&paths)
            .enumerate()
            .map(|(i, (value, path))| {
                (
                    i,
                    LocatedEdit {
                        value: value.root(),
                        target: path,
                    },
                )
            })
            .partition(|(i, _)| appended.contains(i));
        let append_edits: Vec<_> = append_edits.into_iter().map(|(_, e)| e).collect();
        let insert_edits: Vec<_> = insert_edits.into_iter().map(|(_, e)| e).collect();
        let rendered;
        let document;
        let insert_root = if append_edits.is_empty() {
            staged.root()
        } else {
            rendered = edit::render_text_appends_at(staged.root(), &append_edits)
                .map_err(|_| Refusal::ContextShape)?
                .ok_or(Refusal::OutputLimit)?;
            document = RawDocument::parse(rendered.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            document.root()
        };
        let candidate = edit::render_at(insert_root, &insert_edits)
            .map_err(|_| Refusal::ContextShape)?
            .ok_or(Refusal::OutputLimit)?;
        Ok((
            candidate,
            ReferenceValueGroupResult {
                group: group.id.clone(),
                source: source.pointer.clone(),
                owner: Some(owner.pointer.clone()),
                anchor: anchor.pointer.clone(),
                roles,
                inserted_fields: writes.len() - appended.len(),
                identity: Some(identity),
                skipped: false,
                fields,
            },
        ))
    }
}

fn charge(remaining: &mut usize, amount: usize) -> Result<(), Refusal> {
    *remaining = remaining.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}
pub(super) fn bounded_json(value: &Value, limit: usize) -> Result<String, Refusal> {
    struct Output {
        bytes: Vec<u8>,
        limit: usize,
    }
    impl std::io::Write for Output {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
                return Err(std::io::Error::other("reference value output limit"));
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut output = Output {
        bytes: Vec::new(),
        limit,
    };
    serde_json::to_writer(&mut output, value).map_err(|_| Refusal::OutputLimit)?;
    String::from_utf8(output.bytes).map_err(|_| Refusal::Representation)
}
fn equal_text_value(node: RawNode<'_>, expected: &Value) -> bool {
    match expected {
        Value::String(text) => node.string() == Some(text.as_str()),
        Value::Array(texts) => {
            let Some(mut items) = node.items() else {
                return false;
            };
            for text in texts {
                if !matches!(text, Value::String(_))
                    || items.next().and_then(|n| n.string()) != text.as_str()
                {
                    return false;
                }
            }
            items.next().is_none()
        }
        _ => false,
    }
}
fn check_write(
    node: RawNode<'_>,
    field: &str,
    wanted: Option<&Value>,
    pointer: &str,
    writes: &mut Vec<(String, String, String)>,
    budget: &mut usize,
) -> Result<ReferenceValueEffect, Refusal> {
    let observed = observe(node, &field.split('.').collect::<Vec<_>>());
    let encoded = wanted.map(|v| bounded_json(v, *budget)).transpose()?;
    if let Some(text) = &encoded {
        charge(
            budget,
            text.len()
                .saturating_add(pointer.len())
                .saturating_add(field.len()),
        )?;
    }
    match (observed.observation.state, observed.node, wanted) {
        (ObservationState::Absent, _, None) => Ok(ReferenceValueEffect::Absent),
        (ObservationState::Absent, _, Some(_)) => {
            writes.push((
                pointer.into(),
                field.into(),
                encoded.ok_or(Refusal::Representation)?,
            ));
            Ok(ReferenceValueEffect::Created)
        }
        (ObservationState::Present, Some(node), Some(value)) => {
            if equal_text_value(node, value) {
                Ok(ReferenceValueEffect::Confirmed)
            } else {
                Err(Refusal::TargetConflict)
            }
        }
        (ObservationState::Present, _, None) => Err(Refusal::TargetWithoutSource),
        _ => Err(Refusal::ContextShape),
    }
}

fn check_pool_write(
    node: RawNode<'_>,
    field: &str,
    wanted: Option<&Value>,
    pointer: &str,
    writes: &mut Vec<(String, String, String)>,
    budget: &mut usize,
) -> Result<ReferenceValueEffect, Refusal> {
    let observed = observe(node, &field.split('.').collect::<Vec<_>>());
    if wanted.is_none() {
        return match observed.observation.state {
            ObservationState::Absent => Ok(ReferenceValueEffect::Absent),
            ObservationState::Present => Ok(ReferenceValueEffect::Preserved),
            _ => Err(Refusal::ContextShape),
        };
    }
    if let (ObservationState::Present, Some(original), Some(value)) =
        (observed.observation.state, observed.node, wanted)
    {
        if equal_text_value(original, value) {
            return check_write(node, field, wanted, pointer, writes, budget);
        }
        let mut old = original.items().ok_or(Refusal::ContextShape)?;
        let items = value.as_array().ok_or(Refusal::Representation)?;
        let mut count = 0;
        for item in &mut old {
            if item.string().is_none() || item.string() != items.get(count).and_then(Value::as_str)
            {
                return Err(Refusal::TargetConflict);
            }
            count += 1;
        }
        if count >= items.len() {
            return Err(Refusal::TargetConflict);
        }
        let encoded = bounded_json(value, *budget)?;
        charge(
            budget,
            encoded
                .len()
                .saturating_add(pointer.len())
                .saturating_add(field.len()),
        )?;
        writes.push((pointer.into(), field.into(), encoded));
        return Ok(ReferenceValueEffect::Appended);
    }
    check_write(node, field, wanted, pointer, writes, budget)
}

fn field_effect(
    pointer: &str,
    field: &str,
    effect: ReferenceValueEffect,
    budget: &mut usize,
) -> Result<ReferenceValueFieldResult, Refusal> {
    charge(
        budget,
        pointer.len().saturating_add(field.len()).saturating_add(32),
    )?;
    Ok(ReferenceValueFieldResult {
        target: format!("{}/{}", pointer, field.replace('.', "/")),
        effect,
    })
}

/// The comparison is against original context, without rewriting its identity.
#[derive(Debug, Serialize)]
pub struct ReferenceValueIdentity {
    pub source: String,
    pub target: String,
    pub reference: String,
    pub binding: String,
}
/// Effects describe the staged candidate; final validation still gates publication.
#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceValueEffect {
    Created,
    Confirmed,
    Absent,
    Appended,
    Preserved,
}
#[derive(Debug, Serialize)]
pub struct ReferenceValueFieldResult {
    pub target: String,
    pub effect: ReferenceValueEffect,
}

#[derive(Debug, Serialize)]
pub struct ReferenceValueRoleResult {
    pub source: String,
    pub reference: String,
    pub values: usize,
}
#[derive(Debug, Serialize)]
pub struct ReferenceValueGroupResult {
    pub group: String,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    pub anchor: String,
    pub roles: Vec<ReferenceValueRoleResult>,
    pub inserted_fields: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<ReferenceValueIdentity>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub skipped: bool,
    pub fields: Vec<ReferenceValueFieldResult>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn group_fixture() -> Result<Value, Error> {
        let value: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-addresses/declaration.json"
        ))?;
        Ok(value["reference_value_groups"][0].clone())
    }
    #[test]
    fn coordinated_declaration_rejects_collisions_shape_drift_and_unbounded_members()
    -> Result<(), Error> {
        let fixture = group_fixture()?;
        serde_json::from_value::<ReferenceValueGroup>(fixture.clone())?.check()?;
        for (path, value) in [
            ("/members/1/source", json!("from")),
            ("/members/1/reference", json!("from_ref")),
            ("/members/0/target_field", json!("message_id")),
            ("/members/1/target_encoding", json!("scalar")),
            ("/members/2/target_field", json!("from.address.child")),
            ("/members/0/binding", json!("")),
            ("/memberships/0/member", json!("from_list")),
            ("/memberships/0/collection", json!("from")),
            ("/source_path", json!("nested.".repeat(300))),
            (
                "/members",
                json!(std::iter::repeat_n(fixture["members"][0].clone(), 17).collect::<Vec<_>>()),
            ),
        ] {
            let mut changed = fixture.clone();
            *changed
                .pointer_mut(path)
                .ok_or_else(|| invalid("fixture path"))? = value;
            assert!(
                serde_json::from_value::<ReferenceValueGroup>(changed)?
                    .check()
                    .is_err(),
                "{path}"
            );
        }
        Ok(())
    }
    #[test]
    fn coordinated_source_compilation_requires_the_pinned_singleton_and_shapes() -> Result<(), Error>
    {
        let group: ReferenceValueGroup = serde_json::from_value(group_fixture()?)?;
        let mut source = json!({"classes":{"example":{"uid":1,"attributes":{
            "email":{"type":"object_t","object_type":"email","requirement":"required"}
        }}},"objects":{"email":{"attributes":{
            "message_uid":{"type":"string_t","requirement":"recommended","description":"Message identifier"}
        },"constraints":{"at_least_one":["from","to"]}}}});
        for m in &group.members {
            source["objects"]["email"]["attributes"][&m.source] = json!({
                "type":"string_t","is_array":m.source_encoding==ValueEncoding::Array,
                "description":"Reported address","requirement":"optional"
            });
        }
        // No native routes in this isolated source-schema test; native authority
        // and full-event admission remain covered by the integration matrix.
        Prepared::compile(&group, &source, "example", &[], &[])?;
        for (path, value) in [
            ("/classes/example/attributes/email/is_array", json!(true)),
            (
                "/classes/example/attributes/email/object_type",
                json!("other"),
            ),
            ("/objects/email/attributes/from/type", json!("integer_t")),
            ("/objects/email/attributes/from/is_array", json!(true)),
            ("/objects/email/attributes/to/is_array", json!(false)),
            (
                "/objects/email/attributes/message_uid/is_array",
                json!(true),
            ),
            (
                "/objects/email/attributes/message_uid/enum",
                json!({"1":{"caption":"one"}}),
            ),
        ] {
            let mut changed = source.clone();
            let (parent, key) = path
                .rsplit_once('/')
                .ok_or_else(|| invalid("fixture parent"))?;
            changed
                .pointer_mut(parent)
                .ok_or_else(|| invalid("fixture path"))?[key] = value;
            assert!(
                Prepared::compile(&group, &changed, "example", &[], &[]).is_err(),
                "{path}"
            );
        }
        Ok(())
    }
    #[test]
    fn coordinated_native_compilation_rejects_binding_cardinality_and_identity_drift()
    -> Result<(), Error> {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let start = std::time::Instant::now();
        let plan = super::super::ConversionPlan::load(
            &crate::catalogue::Catalogue::load(&root)?,
            "ocsf.email_activity.addresses",
        )?;
        let source = super::super::evaluate_verified(
            &std::fs::read(root.join("reference/ocsf/1.9.0.ncl"))?,
            super::super::SOURCE_SHA,
        )?;
        let fixture = group_fixture()?;
        let group: ReferenceValueGroup = serde_json::from_value(fixture.clone())?;
        Prepared::compile(
            &group,
            &source,
            "email_activity",
            &plan.plans,
            &group.owned_paths(),
        )?;
        println!(
            "native_group_preparation_seconds={:.6}",
            start.elapsed().as_secs_f64()
        );
        let start = std::time::Instant::now();
        for (path, value) in [
            ("/members/0/binding", json!("email_source_to")),
            ("/members/7/target_encoding", json!("array")),
            ("/members/0/reference", json!("raw_header")),
            ("/members/0/target_field", json!("missing_field")),
            ("/identity_link/binding", json!("email_source_from")),
            ("/identity_link/field", json!("subject")),
        ] {
            let mut changed = fixture.clone();
            *changed
                .pointer_mut(path)
                .ok_or_else(|| invalid("fixture native path"))? = value;
            let changed: ReferenceValueGroup = serde_json::from_value(changed)?;
            assert!(
                Prepared::compile(
                    &changed,
                    &source,
                    "email_activity",
                    &plan.plans,
                    &changed.owned_paths()
                )
                .is_err(),
                "{path}"
            );
        }
        for protected in [
            "email.message_id",
            "ecspect.target.email_source.message_uid_ref",
        ] {
            let mut writers = group.owned_paths();
            writers.push(protected.into());
            assert!(
                Prepared::compile(&group, &source, "email_activity", &plan.plans, &writers)
                    .is_err(),
                "{protected}"
            );
        }
        let pool_fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-originating-ip/declaration.json"
        ))?;
        let pool_value = pool_fixture["reference_value_groups"][0].clone();
        let pool: ReferenceValueGroup = serde_json::from_value(pool_value.clone())?;
        Prepared::compile(
            &pool,
            &source,
            "email_activity",
            &plan.plans,
            &pool.owned_paths(),
        )?;
        for (path, value) in [
            ("/shared_pool/owner", json!("email")),
            ("/members/0/target_field", json!("user")),
            ("/members/0/binding", json!("email_source_from")),
        ] {
            let mut wrong = pool_value.clone();
            *wrong
                .pointer_mut(path)
                .ok_or_else(|| invalid("pool fixture path"))? = value;
            let wrong: ReferenceValueGroup = serde_json::from_value(wrong)?;
            assert!(
                Prepared::compile(
                    &wrong,
                    &source,
                    "email_activity",
                    &plan.plans,
                    &wrong.owned_paths()
                )
                .is_err(),
                "{path}"
            );
        }
        let mut wrong_source = source.clone();
        wrong_source["objects"]["email"]["attributes"]["x_originating_ip"]["type"] =
            json!("string_t");
        assert!(
            Prepared::compile(
                &pool,
                &wrong_source,
                "email_activity",
                &plan.plans,
                &pool.owned_paths()
            )
            .is_err()
        );
        println!(
            "native_group_assertions_seconds={:.6}",
            start.elapsed().as_secs_f64()
        );
        Ok(())
    }
    #[test]
    fn field_effect_paths_are_bounded_even_for_absent_values() {
        for effect in [
            ReferenceValueEffect::Created,
            ReferenceValueEffect::Confirmed,
            ReferenceValueEffect::Absent,
        ] {
            let mut budget = 49;
            assert!(matches!(
                field_effect("/email/1", "to.address", effect, &mut budget),
                Err(Refusal::OutputLimit)
            ));
            let mut budget = 50;
            let result = field_effect("/email/1", "to.address", effect, &mut budget);
            assert_eq!(
                result.as_ref().ok().map(|r| r.target.as_str()),
                Some("/email/1/to/address")
            );
            assert_eq!(result.as_ref().ok().map(|r| r.effect), Some(effect));
            assert_eq!(budget, 0);
        }
    }
    #[test]
    fn created_and_confirmed_values_have_the_same_encoded_budget() -> Result<(), Error> {
        let wanted = json!("\u{0}".repeat(20));
        let empty = RawDocument::parse(b"{}")?;
        let text = serde_json::to_vec(&json!({"value":wanted.clone()}))?;
        let present = RawDocument::parse(&text)?;
        for document in [&empty, &present] {
            let mut writes = Vec::new();
            let mut limit = 126;
            assert!(matches!(
                check_write(
                    document.root(),
                    "value",
                    Some(&wanted),
                    "",
                    &mut writes,
                    &mut limit
                ),
                Err(Refusal::OutputLimit)
            ));
            assert!(writes.is_empty());
            let mut limit = 127;
            assert!(
                check_write(
                    document.root(),
                    "value",
                    Some(&wanted),
                    "",
                    &mut writes,
                    &mut limit
                )
                .is_ok()
            );
            assert_eq!(limit, 0);
        }
        Ok(())
    }

    #[test]
    fn encoded_budget_counts_escaping_and_rejects_before_extending() {
        let value = json!(["\u{0}"]);
        assert_eq!(
            bounded_json(&value, 10).ok().as_deref(),
            Some("[\"\\u0000\"]")
        );
        assert!(matches!(bounded_json(&value, 9), Err(Refusal::OutputLimit)));
        assert!(matches!(
            bounded_json(&json!(""), 1),
            Err(Refusal::OutputLimit)
        ));
        assert_eq!(bounded_json(&json!([]), 2).ok().as_deref(), Some("[]"));
    }

    #[test]
    fn existing_values_compare_decoded_text_order_and_multiplicity() -> Result<(), Error> {
        let original = RawDocument::parse(br#"["\u0061","b","a"]"#)?;
        assert!(equal_text_value(original.root(), &json!(["a", "b", "a"])));
        assert!(!equal_text_value(original.root(), &json!(["a", "b"])));
        assert!(!equal_text_value(original.root(), &json!(["a", "a", "b"])));
        assert!(!equal_text_value(original.root(), &json!("a")));
        let numeric = RawDocument::parse(b"9007199254740993")?;
        assert!(!equal_text_value(
            numeric.root(),
            &json!("9007199254740993")
        ));
        let empty = RawDocument::parse(b"[]")?;
        assert!(equal_text_value(empty.root(), &json!([])));
        Ok(())
    }
    #[test]
    fn shared_pool_declaration_and_appending_effects_are_explicit_and_bounded() -> Result<(), Error>
    {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-originating-ip/declaration.json"
        ))?;
        let value = fixture["reference_value_groups"][0].clone();
        let group: ReferenceValueGroup = serde_json::from_value(value.clone())?;
        group.check()?;
        assert_eq!(group.carrier_owner(), "related");
        assert!(group.owned_paths().contains(&"related.ip".to_string()));
        assert!(!group.owned_paths().contains(&"email.ip".to_string()));
        for (path, v) in [
            ("/shared_pool/owner", json!("bad.")),
            ("/members/0/target_encoding", json!("scalar")),
        ] {
            let mut wrong = value.clone();
            *wrong
                .pointer_mut(path)
                .ok_or_else(|| invalid("fixture path"))? = v;
            assert!(
                serde_json::from_value::<ReferenceValueGroup>(wrong)?
                    .check()
                    .is_err()
            );
        }
        let original = RawDocument::parse(br#"{"ip":["a","a","b"]}"#)?;
        let mut writes = Vec::new();
        let mut budget = BUDGET;
        let desired = json!(["a", "a", "b", "c"]);
        assert_eq!(
            check_pool_write(
                original.root(),
                "ip",
                Some(&desired),
                "/related",
                &mut writes,
                &mut budget
            )
            .ok(),
            Some(ReferenceValueEffect::Appended)
        );
        assert_eq!(writes.len(), 1);
        for wanted in [
            json!(["a", "b", "c"]),
            json!(["a", "a"]),
            json!(["wrong", "a", "b", "c"]),
        ] {
            let mut budget = BUDGET;
            assert!(matches!(
                check_pool_write(
                    original.root(),
                    "ip",
                    Some(&wanted),
                    "/related",
                    &mut Vec::new(),
                    &mut budget
                ),
                Err(Refusal::TargetConflict)
            ));
        }
        let mut zero = 0;
        let mut writes = Vec::new();
        assert!(matches!(
            check_pool_write(
                original.root(),
                "ip",
                Some(&desired),
                "/related",
                &mut writes,
                &mut zero
            ),
            Err(Refusal::OutputLimit)
        ));
        assert!(writes.is_empty());
        Ok(())
    }
}
