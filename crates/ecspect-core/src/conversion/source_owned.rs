//! Complete source-owned records, with shared primitive pools and explicit links.
//! Existing records require their original owner references; equality is not identity.
//! Distinct owners may append to a pool whose original records have valid native links.
use super::{
    Error, Refusal,
    anchored_records::{
        AnchoredLinkedRecord, AnchoredRecordInteger, AnchoredRecordUrl, RecordPair,
        owned_attachments, owned_scalar, urls,
    },
    source_presence, source_text,
};
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{Kind, RawDocument, RawNode},
    validation::{NativeObjectSelector, ReferenceInsertionPlan, ValidationPlan, resolve_pointer},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
mod advisories;
mod enumerations;
mod geographic;
mod manager_chain;
pub use advisories::SourceAdvisory;
mod integers;
mod timestamps;
const BUDGET: usize = 1024 * 1024;
const SOURCE_OWNED_DECLARATION_LIMIT: usize = 8192;
fn invalid(s: &str) -> Error {
    Error::Invalid(s.into())
}
fn name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn object_name(s: &str) -> bool {
    s.split_once('/').map_or_else(
        || name(s),
        |(extension, object)| name(extension) && name(object),
    )
}
fn path(s: &str) -> bool {
    s.len() <= 1024 && s.split('.').count() <= 32 && s.split('.').all(name)
}
fn charge(budget: &mut usize, amount: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dependency {
    owner: String,
    companion: String,
    primary: String,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Encoding {
    Text,
    TextArray,
    Ip,
    Port,
    Boolean,
    PinnedEnumCode,
    PinnedEnumArray,
    PinnedEnumText,
    ExactJson,
    ExactNumber,
    LongDecimal,
    NonnegativeLong,
    Url,
}
#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum CarrierShape {
    #[default]
    Array,
    Scalar,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    #[serde(default)]
    carrier_shape: CarrierShape,
    source: String,
    target: String,
    encoding: Encoding,
    carrier: Option<String>,
    binding: Option<String>,
    url_policy: Option<urls::Policy>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Constant {
    target: String,
    value: String,
    when_present: Option<String>,
}
struct Body {
    directory_manager: bool,
    source_omissions: Vec<String>,
    geographic: Option<geographic::Rule>,
    linked_members: Vec<(String, String)>,
    advisories: Vec<advisories::Rule>,
    integers: Vec<AnchoredRecordInteger>,
    timestamps: Vec<super::RecordTimestamp>,
    fields: Vec<Field>,
    children: Vec<Child>,
    constants: Vec<Constant>,
    enumerations: Vec<super::EnumerationRule>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Child {
    #[serde(default)]
    geographic: Option<geographic::Rule>,
    #[serde(default)]
    advisories: Vec<advisories::Rule>,
    #[serde(default)]
    integers: Vec<AnchoredRecordInteger>,
    #[serde(default)]
    timestamps: Vec<super::RecordTimestamp>,
    source: String,
    target: String,
    source_object: String,
    #[serde(default)]
    source_omissions: Vec<String>,
    array: bool,
    /// Place child fields relative to the owning record, retaining target as its presence anchor.
    #[serde(default)]
    flatten: bool,
    fields: Vec<Field>,
    children: Vec<Child>,
    #[serde(default)]
    constants: Vec<Constant>,
    #[serde(default)]
    enumerations: Vec<super::EnumerationRule>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    #[serde(default)]
    directory_manager: bool,
    #[serde(default)]
    linked_records: Vec<AnchoredLinkedRecord>,
    #[serde(default)]
    scalar_attachments: Vec<owned_scalar::Rule>,
    #[serde(default)]
    advisories: Vec<advisories::Rule>,
    #[serde(default)]
    integers: Vec<AnchoredRecordInteger>,
    #[serde(default)]
    timestamps: Vec<super::RecordTimestamp>,
    id: String,
    #[serde(default = "source_array_default")]
    source_array: bool,
    target_collection: String,
    event_reference: String,
    event_binding: String,
    source_object: String,
    #[serde(default)]
    source_omissions: Vec<String>,
    companions: Vec<Dependency>,
    fields: Vec<Field>,
    children: Vec<Child>,
    #[serde(default)]
    constants: Vec<Constant>,
    #[serde(default)]
    enumerations: Vec<super::EnumerationRule>,
}
fn projection_omissions(
    owner: &str,
    members: &[String],
    children: &[Child],
    scopes: &mut BTreeMap<String, BTreeSet<String>>,
) -> Result<(), Error> {
    let set = members.iter().cloned().collect::<BTreeSet<_>>();
    if members.len() != set.len() || set.len() > 16 || set.iter().any(|field| !name(field)) {
        return Err(invalid("invalid source-owned omission set"));
    }
    if let Some(previous) = scopes.get(owner) {
        if previous != &set {
            return Err(invalid(
                "source-owned object omissions differ by occurrence",
            ));
        }
    } else {
        scopes.insert(owner.to_owned(), set);
    }
    for child in children {
        projection_omissions(
            &child.source_object,
            &child.source_omissions,
            &child.children,
            scopes,
        )?;
    }
    Ok(())
}

fn source_array_default() -> bool {
    true
}
struct PreparedField {
    field: Field,
    reference: Option<usize>,
}
struct Node {
    omissions: Option<(String, Vec<String>)>,
    geographic: Option<geographic::Prepared>,
    advisories: Vec<advisories::Prepared>,
    integers: Vec<AnchoredRecordInteger>,
    timestamps: Vec<timestamps::Prepared>,
    enumerations: Vec<enumerations::Prepared>,
    constants: Vec<Constant>,
    fields: Vec<PreparedField>,
    children: Vec<PreparedChild>,
    targets: BTreeSet<String>,
}
struct PreparedChild {
    source: String,
    target: String,
    array: bool,
    flatten: bool,
    node: Node,
}
pub struct SourceOwnedRecordPlan<'a> {
    native: &'a ValidationPlan,
    prepared: Prepared,
}
pub(super) struct Prepared {
    directory_manager: bool,
    manager_attachments: Option<owned_attachments::Plan>,
    source: source_presence::Plan,
    source_array: bool,
    collection: String,
    event_reference: String,
    owner: Option<Owner>,
    root: Node,
    references: Vec<ReferenceInsertionPlan>,
    attachments: Option<owned_attachments::Plan>,
    attachment_members: Vec<String>,
}
struct Owner {
    selector: NativeObjectSelector,
    relative_reference: String,
}
#[derive(Debug, Serialize)]
pub struct SourceOwnedRecordResult {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub advisories: Vec<SourceAdvisory>,
    pub candidate: String,
    pub fields: Vec<RecordPair>,
}
pub(super) fn declaration_budget(
    value: &Value,
    depth: usize,
    budget: &mut usize,
) -> Result<(), Error> {
    if depth > 32 {
        return Err(invalid("record declaration depth exceeded"));
    }
    *budget = budget
        .checked_sub(1)
        .ok_or_else(|| invalid("record declaration node budget exceeded"))?;
    match value {
        Value::String(s) if s.len() > 4096 => {
            return Err(invalid("record declaration text budget exceeded"));
        }
        Value::Array(items) => {
            for item in items {
                declaration_budget(item, depth + 1, budget)?;
            }
        }
        Value::Object(members) => {
            for (name, value) in members {
                if name.len() > 128 {
                    return Err(invalid("record declaration key budget exceeded"));
                }
                declaration_budget(value, depth + 1, budget)?;
            }
        }
        _ => {}
    }
    Ok(())
}
impl<'a> SourceOwnedRecordPlan<'a> {
    pub fn compile(
        declaration: &Value,
        reference: &Value,
        native: &'a ValidationPlan,
    ) -> Result<Self, Error> {
        Ok(Self {
            native,
            prepared: Prepared::compile(declaration, reference, native)?,
        })
    }
    /// Prepare enum bodies with actual catalogue field metadata. The supplied source
    /// reference is still caller-owned; registered conversion authenticates it separately.
    pub fn compile_with_catalogue(
        declaration: &Value,
        reference: &Value,
        catalogue: &crate::catalogue::Catalogue,
        native: &'a ValidationPlan,
    ) -> Result<Self, Error> {
        Ok(Self {
            native,
            prepared: Prepared::compile_with_catalogue(
                declaration,
                reference,
                native,
                Some(catalogue),
            )?,
        })
    }
    /// Prepare an original native owner for explicit occurrence-based projection.
    /// This checks location and binding authority; the caller must independently
    /// establish source/native identity before supplying an owner pointer.
    pub fn compile_for_owner(
        declaration: &Value,
        reference: &Value,
        native: &'a ValidationPlan,
        owner: &str,
    ) -> Result<Self, Error> {
        Ok(Self {
            native,
            prepared: Prepared::compile(declaration, reference, native)?
                .with_owner(native, owner)?,
        })
    }
    /// Project through one canonical, originally present native owner occurrence.
    /// The pointer is explicit association input, never an inferred array position.
    pub fn project_for_owner(
        &self,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
        owner: &str,
    ) -> Result<SourceOwnedRecordResult, Refusal> {
        self.prepared
            .project_at(source, context, self.native, Some(owner))
    }
    pub fn project(
        &self,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
    ) -> Result<SourceOwnedRecordResult, Refusal> {
        self.prepared.project(source, context, self.native)
    }
}
pub(super) fn check_declaration(value: &Value) -> Result<(), Error> {
    let mut remaining = SOURCE_OWNED_DECLARATION_LIMIT;
    declaration_budget(value, 0, &mut remaining)?;
    let _: Spec = Spec::deserialize(value)?;
    Ok(())
}
impl Prepared {
    /// Prepare exact authored fields and named native bindings. No source identity is fabricated.
    pub fn compile(
        declaration: &Value,
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        Self::compile_with_catalogue(declaration, reference, native, None)
    }
    pub(super) fn compile_with_catalogue(
        declaration: &Value,
        reference: &Value,
        native: &ValidationPlan,
        catalogue: Option<&crate::catalogue::Catalogue>,
    ) -> Result<Self, Error> {
        Self::compile_in_route(declaration, reference, native, catalogue, None, None)
    }

    pub(super) fn compile_in_route(
        declaration: &Value,
        reference: &Value,
        native: &ValidationPlan,
        catalogue: Option<&crate::catalogue::Catalogue>,
        route: Option<(&str, &str)>,
        verified_release: Option<super::OcsfRelease>,
    ) -> Result<Self, Error> {
        let mut remaining = SOURCE_OWNED_DECLARATION_LIMIT;
        declaration_budget(declaration, 0, &mut remaining)?;
        let spec = Spec::deserialize(declaration)?;
        if spec.id.is_empty()
            || !path(&spec.target_collection)
            || !path(&spec.event_reference)
            || !name(&spec.event_binding)
            || !object_name(&spec.source_object)
            || super::record_groups::overlaps(&spec.target_collection, &spec.event_reference)
        {
            return Err(invalid("invalid owned record roots"));
        }
        let selector = native.object_selector(&spec.target_collection)?;
        let reference_cardinality = if spec.source_array {
            native.occurrence_text_array(&spec.event_reference)
        } else {
            native.occurrence_scalar(&spec.event_reference, true)
        };
        if !selector.admits_root_array() || !reference_cardinality {
            return Err(invalid(
                "owned records require a root pool and a reference matching source cardinality",
            ));
        }
        native.check_reference_binding(
            &spec.event_binding,
            &spec.event_reference,
            &spec.target_collection,
            None,
        )?;
        if spec.directory_manager {
            if spec.source_array
                || spec.source_object != "user"
                || !spec.constants.iter().any(|entry| {
                    entry.target == "context"
                        && entry.when_present.is_none()
                        && (entry.value == "finding_assignee"
                            || entry.value == "target_user"
                                && spec.event_binding == "source_reported_target_user_ref")
                })
            {
                return Err(invalid(
                    "directory manager chain requires one bound assignee or target user",
                ));
            }
            native.check_inline_record_construction(
                "source_user_related_manager",
                &format!("{}.related_manager_ref", spec.target_collection),
                &spec.target_collection,
                false,
            )?;
        }
        let companions: Vec<_> = spec
            .companions
            .iter()
            .map(|d| (d.owner.as_str(), d.companion.as_str(), d.primary.as_str()))
            .collect();
        let mut omissions = BTreeMap::new();
        projection_omissions(
            &spec.source_object,
            &spec.source_omissions,
            &spec.children,
            &mut omissions,
        )?;
        if spec.directory_manager && omissions.values().any(|fields| !fields.is_empty()) {
            return Err(invalid(
                "directory manager records cannot omit source members",
            ));
        }
        let source = source_presence::Plan::compile_projection_omitting(
            reference,
            &spec.source_object,
            &companions,
            &omissions,
            verified_release,
        )?;
        let mut linked_members = spec
            .linked_records
            .iter()
            .map(|record| {
                let member = owned_attachments::member(record, &spec.target_collection)
                    .ok_or_else(|| invalid("owned attachment must write below its root"))?;
                Ok((record.source.clone(), member.to_owned()))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        for scalar in &spec.scalar_attachments {
            let member = scalar
                .member(&spec.target_collection)
                .ok_or_else(|| invalid("owned scalar attachment must write below its root"))?;
            linked_members.push((scalar.source.clone(), member.to_owned()));
        }
        let attachment_members = linked_members
            .iter()
            .map(|(_, target)| target.clone())
            .collect();
        let mut attachment_pools = owned_attachments::pools(&spec.linked_records);
        attachment_pools.extend(
            spec.scalar_attachments
                .iter()
                .map(|rule| rule.target_collection.clone()),
        );
        let manager_attachments = if spec.directory_manager
            && (!spec.linked_records.is_empty() || !spec.scalar_attachments.is_empty())
        {
            let (class, source_path) = route.ok_or_else(|| {
                invalid("directory manager attachments require a pinned class route")
            })?;
            let mut declarations: Vec<AnchoredLinkedRecord> =
                match declaration.get("linked_records") {
                    Some(value) => serde_json::from_value(value.clone())?,
                    None => Vec::new(),
                };
            for attachment in &mut declarations {
                if matches!(
                    attachment.binding.as_str(),
                    "source_user_finding_assignee_member_groups"
                        | "source_user_target_member_groups"
                ) {
                    attachment.binding = "source_user_related_manager_member_groups".into();
                    attachment.scope.1 = Some("related_manager_member_group".into());
                }
            }
            let scalars = match declaration.get("scalar_attachments") {
                Some(value) => serde_json::from_value(value.clone())?,
                None => Vec::new(),
            };
            let selectors = spec
                .constants
                .iter()
                .filter(|constant| constant.when_present.is_none())
                .map(|constant| {
                    (
                        constant.target.as_str(),
                        Some(if constant.target == "context" {
                            "related_manager"
                        } else {
                            constant.value.as_str()
                        }),
                    )
                })
                .collect::<Vec<_>>();
            Some(owned_attachments::Plan::compile(
                declarations,
                scalars,
                (&spec.source_object, source_path, class),
                (&spec.target_collection, &selectors),
                reference,
                native,
            )?)
        } else {
            None
        };
        let attachments = if spec.linked_records.is_empty() && spec.scalar_attachments.is_empty() {
            None
        } else {
            let (class, source_path) =
                route.ok_or_else(|| invalid("owned attachments require a pinned class route"))?;
            let selectors = spec
                .constants
                .iter()
                .filter(|constant| constant.when_present.is_none())
                .map(|constant| (constant.target.as_str(), Some(constant.value.as_str())))
                .collect::<Vec<_>>();
            Some(owned_attachments::Plan::compile(
                spec.linked_records,
                spec.scalar_attachments,
                (&spec.source_object, source_path, class),
                (&spec.target_collection, &selectors),
                reference,
                native,
            )?)
        };
        let mut references = Vec::new();
        let root = Node::compile(
            Body {
                directory_manager: spec.directory_manager,
                source_omissions: spec.source_omissions,
                geographic: None,
                linked_members,
                advisories: spec.advisories,
                integers: spec.integers,
                timestamps: spec.timestamps,
                fields: spec.fields,
                children: spec.children,
                constants: spec.constants,
                enumerations: spec.enumerations,
            },
            &spec.source_object,
            &spec.target_collection,
            reference,
            native,
            &mut references,
            catalogue,
        )?;
        for pool in root.carriers() {
            if super::record_groups::overlaps(pool, &spec.target_collection)
                || super::record_groups::overlaps(pool, &spec.event_reference)
            {
                return Err(invalid("record carrier overlaps owned roots"));
            }
            if attachment_pools
                .iter()
                .any(|target| super::record_groups::overlaps(target, pool))
            {
                return Err(invalid("record carrier overlaps linked pool"));
            }
        }
        if attachment_pools
            .iter()
            .any(|target| super::record_groups::overlaps(target, &spec.event_reference))
        {
            return Err(invalid("linked pool overlaps root reference"));
        }
        Ok(Self {
            directory_manager: spec.directory_manager,
            manager_attachments,
            source,
            source_array: spec.source_array,
            collection: spec.target_collection,
            event_reference: spec.event_reference,
            owner: None,
            root,
            references,
            attachments,
            attachment_members,
        })
    }
    pub(super) fn with_owner(
        mut self,
        native: &ValidationPlan,
        owner: &str,
    ) -> Result<Self, Error> {
        if self.directory_manager
            || !path(owner)
            || super::record_groups::overlaps(owner, &self.collection)
            || self
                .root
                .carriers()
                .into_iter()
                .any(|p| super::record_groups::overlaps(owner, p))
        {
            return Err(invalid(
                "native record owner must be independent of constructed pools",
            ));
        }
        let relative = self
            .event_reference
            .strip_prefix(owner)
            .and_then(|s| s.strip_prefix('.'))
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("reference must be a descendant of its declared owner"))?;
        let selector = native.object_selector(owner)?;
        self.owner = Some(Owner {
            selector,
            relative_reference: relative.into(),
        });
        Ok(self)
    }
    /// Build locally, verify references and the complete native/ECS event, then return it.
    /// Any error returns no candidate and leaves both borrowed inputs unchanged.
    pub fn project(
        &self,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
    ) -> Result<SourceOwnedRecordResult, Refusal> {
        self.project_at(source, context, native, None)
    }
    pub(super) fn project_at(
        &self,
        source: RawNode<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
        owner_pointer: Option<&str>,
    ) -> Result<SourceOwnedRecordResult, Refusal> {
        let items = if self.source_array {
            Some(source.items().ok_or(Refusal::SourceValue)?)
        } else {
            if source.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            None
        };
        let count = items.as_ref().map_or(1, ExactSizeIterator::len);
        if count > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let mut candidate = compact(context.root())?;
        let existing = lookup(context.root(), &self.collection)?;
        let (owner, reference_path) = match (&self.owner, owner_pointer) {
            (None, None) => (
                lookup(context.root(), &self.event_reference)?,
                self.event_reference
                    .split('.')
                    .map(Segment::Key)
                    .collect::<Vec<_>>(),
            ),
            (Some(binding), Some(pointer)) => {
                let selected = binding
                    .selector
                    .select(context)
                    .map_err(|_| Refusal::ContextShape)?;
                let original = selected
                    .occurrences
                    .iter()
                    .find(|value| value.pointer == pointer)
                    .ok_or(Refusal::Association)?;
                let value = lookup(original.value, &binding.relative_reference)?;
                let mut target = original_owner_path(context.root(), pointer)?;
                target.extend(binding.relative_reference.split('.').map(Segment::Key));
                (value, target)
            }
            _ => return Err(Refusal::Association),
        };
        if existing.is_none() && owner.is_some() {
            return Err(Refusal::Association);
        }
        let original_count = existing
            .map(|value| {
                value
                    .items()
                    .map(|items| items.len())
                    .ok_or(Refusal::TargetConflict)
            })
            .transpose()?
            .unwrap_or_default();
        if original_count > 4096 || owner.is_none() && original_count.saturating_add(count) > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let prefix = format!("/{}/", self.collection.replace('.', "/"));
        if existing.is_some() {
            let referenced = native
                .referenced_collection_objects(context.root(), &self.collection)
                .ok_or(Refusal::Association)?;
            if (0..original_count).any(|index| !referenced.contains(&format!("{prefix}{index}"))) {
                return Err(Refusal::Association);
            }
        }
        let indices = if let Some(owner) = owner {
            let refs = if self.source_array {
                Some(owner.items().ok_or(Refusal::Association)?)
            } else {
                None
            };
            if refs.as_ref().map_or(1, ExactSizeIterator::len) != count {
                return Err(Refusal::Association);
            }
            let mut seen = BTreeSet::new();
            refs.into_iter()
                .flatten()
                .chain((!self.source_array).then_some(owner))
                .map(|reference| {
                    let text = reference.string().ok_or(Refusal::Association)?;
                    let index = text
                        .strip_prefix(&prefix)
                        .and_then(|suffix| suffix.parse::<usize>().ok())
                        .filter(|index| *index < original_count)
                        .ok_or(Refusal::Association)?;
                    if text != format!("{prefix}{index}") || !seen.insert(index) {
                        return Err(Refusal::Association);
                    }
                    Ok(index)
                })
                .collect::<Result<Vec<_>, Refusal>>()?
        } else {
            (original_count..original_count + count).collect()
        };
        let mut work = Construction {
            exact_fields: Vec::new(),
            advisories: Vec::new(),
            original: context.root(),
            pools: BTreeMap::new(),
            scalars: BTreeMap::new(),
            urls: urls::Pool::new(context.root()),
            fields: Vec::new(),
            references: Vec::new(),
            budget: BUDGET,
            records: 0,
        };
        let mut values = Vec::new();
        let mut owner_refs = Vec::new();
        let mut linked = self
            .attachments
            .as_ref()
            .map(|plan| plan.transaction(native, context, self.manager_attachments.as_ref(), false))
            .transpose()?;
        for (i, item) in items
            .into_iter()
            .flatten()
            .chain((!self.source_array).then_some(source))
            .enumerate()
        {
            self.source
                .validate(item)
                .map_err(|_| Refusal::SourceValue)?;
            let index = *indices.get(i).ok_or(Refusal::Association)?;
            let source_pointer = if self.source_array {
                format!("/{i}")
            } else {
                String::new()
            };
            let chain = if self.directory_manager {
                let root = if owner.is_some() {
                    manager_chain::Root::Replay(index)
                } else {
                    manager_chain::Root::Append
                };
                Some(manager_chain::plan(
                    item,
                    existing,
                    prefix.trim_end_matches('/'),
                    root,
                    4096,
                )?)
            } else {
                None
            };
            let single = (!self.directory_manager).then_some(manager_chain::Occurrence {
                source: item,
                source_pointer,
                index,
                parent: None,
                manager: None,
            });
            for occurrence in chain.into_iter().flatten().chain(single) {
                let item = occurrence.source;
                let source_pointer = occurrence.source_pointer;
                let index = occurrence.index;
                let target = format!("{prefix}{index}");
                let prior = owner.and(existing).and_then(|p| p.at(index));
                let mut value =
                    self.root
                        .project(item, prior, &source_pointer, &target, &mut work)?;
                let object = value.as_object_mut().ok_or(Refusal::Representation)?;
                if let Some(parent) = occurrence.parent {
                    object.insert("context".into(), Value::String("related_manager".into()));
                    object.insert(
                        "parent_ref".into(),
                        Value::String(format!("{prefix}{parent}")),
                    );
                }
                if let Some(manager) = occurrence.manager {
                    insert_member(
                        object,
                        "related_manager_ref",
                        Value::String(format!("{prefix}{manager}")),
                    )?;
                }
                if let Some(prior) = prior {
                    for member in &self.attachment_members {
                        if let Some(reference) = lookup(prior, member)? {
                            let encoded = compact(reference)?;
                            let data = serde_json::from_str(&encoded)
                                .map_err(|_| Refusal::Representation)?;
                            insert_member(
                                value.as_object_mut().ok_or(Refusal::Representation)?,
                                member,
                                data,
                            )?;
                        }
                    }
                    let encoded = geographic::encode_record(&value, &target, &work.exact_fields)?;
                    let projected =
                        RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
                    // Compare exact JSON facts, including integer enums. Numeric token spelling
                    // is not identity; original tokens are retained in the untouched candidate.
                    if !prior.same_value(projected.root()) {
                        return Err(Refusal::TargetConflict);
                    }
                }
                if let Some(linked) = &mut linked {
                    if prior.is_none() {
                        linked.append_owner(
                            &self.collection,
                            geographic::encode_record(&value, &target, &work.exact_fields)?,
                        )?;
                    }
                    linked.project(
                        item,
                        (&source_pointer, &target),
                        occurrence.parent.is_some(),
                        &mut work.fields,
                        &mut work.budget,
                    )?;
                } else {
                    let encoded = geographic::encode_record(&value, &target, &work.exact_fields)?;
                    values.push(
                        serde_json::value::RawValue::from_string(encoded)
                            .map_err(|_| Refusal::Representation)?,
                    );
                }
                work.exact_fields.clear();
                if occurrence.parent.is_none() {
                    owner_refs.push(Value::String(target.clone()));
                }
                charge(&mut work.budget, source_pointer.len() + target.len() + 96)?;
                work.fields.push(RecordPair {
                    source: source_pointer,
                    target,
                });
            }
        }
        let records = serde_json::to_string(&values).map_err(|_| Refusal::Representation)?;
        let reference_value = if self.source_array {
            Value::Array(owner_refs)
        } else {
            owner_refs
                .into_iter()
                .next()
                .ok_or(Refusal::Representation)?
        };
        let refs = serde_json::to_string(&reference_value).map_err(|_| Refusal::Representation)?;
        if owner.is_none() {
            if linked.is_none() || count == 0 {
                candidate = if existing.is_some() {
                    append_records(&candidate, &self.collection, &records)?
                } else {
                    insert(&candidate, &self.collection, &records, false)?
                };
            }
            candidate = insert_at(&candidate, &reference_path, &refs, false)?;
        }
        for (path, pool) in &work.pools {
            if pool.values.len() != pool.original_count {
                let encoded =
                    serde_json::to_string(&pool.values).map_err(|_| Refusal::Representation)?;
                candidate = insert_pool(&candidate, path, &encoded, pool.present, pool.integer)?;
            }
        }
        for (path, (value, present)) in &work.scalars {
            if !present {
                let encoded = serde_json::to_string(value).map_err(|_| Refusal::Representation)?;
                candidate = insert(&candidate, path, &encoded, false)?;
            }
        }
        candidate = work.urls.publish(candidate)?;
        if let Some(linked) = linked {
            let (document, advisories) = linked.publish(native, candidate)?;
            candidate = document;
            SourceAdvisory::append_bounded(&mut work.advisories, advisories)?;
        }
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        for (index, source, target) in &work.references {
            if !self
                .references
                .get(*index)
                .is_some_and(|r| r.allows(&document, source, target))
            {
                return Err(Refusal::Association);
            }
        }
        if !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        Ok(SourceOwnedRecordResult {
            advisories: work.advisories,
            candidate,
            fields: work.fields,
        })
    }
}
impl Node {
    fn carriers(&self) -> Vec<&str> {
        self.fields
            .iter()
            .filter_map(|f| match f.field.encoding {
                Encoding::Url => Some("url"),
                _ => f.field.carrier.as_deref(),
            })
            .chain(self.children.iter().flat_map(|child| child.node.carriers()))
            .collect()
    }
    fn compile(
        body: Body,
        owner: &str,
        target: &str,
        source: &Value,
        native: &ValidationPlan,
        references: &mut Vec<ReferenceInsertionPlan>,
        catalogue: Option<&crate::catalogue::Catalogue>,
    ) -> Result<Self, Error> {
        let attrs = source["objects"][owner]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("record source owner missing"))?;
        let mut sources = BTreeSet::new();
        let mut targets = BTreeSet::new();
        for (source, target) in body.linked_members {
            if !name(&source)
                || !path(&target)
                || !sources.insert(source)
                || !reserve(&mut targets, &target)
            {
                return Err(invalid("invalid or overlapping owned attachment"));
            }
        }
        let mut prepared = Vec::new();
        for field in body.fields {
            let inline_domain = match field.encoding {
                Encoding::Boolean => Some(crate::validation::LinkedRecordValue::Boolean),
                Encoding::PinnedEnumCode | Encoding::Port => {
                    Some(crate::validation::LinkedRecordValue::Integer)
                }
                Encoding::ExactJson | Encoding::ExactNumber | Encoding::PinnedEnumText => {
                    Some(crate::validation::LinkedRecordValue::Text)
                }
                Encoding::Ip => Some(crate::validation::LinkedRecordValue::Ip),
                _ => None,
            };
            if !name(&field.source)
                || !path(&field.target)
                || !sources.insert(field.source.clone())
                || !reserve(&mut targets, &field.target)
                || field.url_policy.is_some() && !matches!(field.encoding, Encoding::Url)
                || inline_domain.is_some() && (field.carrier.is_some() || field.binding.is_some())
                || matches!(field.encoding, Encoding::PinnedEnumArray)
                    && (field.carrier.is_some() || field.binding.is_some())
                || field.carrier_shape == CarrierShape::Scalar
                    && (field.carrier.is_none()
                        || !matches!(field.encoding, Encoding::NonnegativeLong))
            {
                return Err(invalid("invalid or duplicate owned field"));
            }
            let attr = attrs
                .get(&field.source)
                .ok_or_else(|| invalid("owned field source absent"))?;
            let cardinality = if matches!(
                field.encoding,
                Encoding::TextArray | Encoding::PinnedEnumArray
            ) {
                attr.get("is_array") == Some(&Value::Bool(true))
            } else {
                matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            };
            let domain = match field.encoding {
                Encoding::Text | Encoding::TextArray => source_text::text_type(source, attr),
                Encoding::PinnedEnumText => {
                    source_text::text_type(source, attr) && attr.get("enum").is_some()
                }
                Encoding::Boolean => attr["type"] == "boolean_t",
                Encoding::Ip => source_text::ip_type(source, attr),
                Encoding::Port => attr["type"] == "port_t",
                Encoding::ExactNumber => attr["type"] == "float_t",
                Encoding::ExactJson => {
                    attr["type"] == "json_t"
                        && native.covers_exact_json_value(&format!("{target}.{}", field.target))
                }
                Encoding::PinnedEnumCode | Encoding::PinnedEnumArray => {
                    attr["type"] == "integer_t" && attr.get("enum").is_some()
                }
                Encoding::LongDecimal | Encoding::NonnegativeLong => attr["type"] == "long_t",
                Encoding::Url => attr["type"] == "url_t",
            };
            let destination = format!("{target}.{}", field.target);
            let target_shape = if let Some(domain) = inline_domain {
                let selectors = body
                    .constants
                    .iter()
                    .filter(|constant| constant.when_present.is_none())
                    .map(|constant| (constant.target.as_str(), Some(constant.value.as_str())))
                    .collect::<Vec<_>>();
                native.linked_record_value(target, &field.target, &selectors, domain)
            } else if matches!(field.encoding, Encoding::TextArray) {
                native.occurrence_text_array(&destination)
            } else if matches!(field.encoding, Encoding::PinnedEnumArray) {
                native.occurrence_integer_array(&destination)
            } else {
                native.occurrence_scalar(
                    &destination,
                    field.carrier.is_some() || !matches!(field.encoding, Encoding::NonnegativeLong),
                )
            };
            if !cardinality
                || attr.get("enum").is_some()
                    && !matches!(
                        field.encoding,
                        Encoding::PinnedEnumCode
                            | Encoding::PinnedEnumArray
                            | Encoding::PinnedEnumText
                    )
                || !domain
                || !target_shape
            {
                return Err(invalid("owned field domain or target differs"));
            }
            let reference = match (&field.carrier, &field.binding) {
                (Some(carrier), Some(binding)) if path(carrier) && name(binding) => {
                    if matches!(field.encoding, Encoding::Url) {
                        if carrier != "url.original"
                            || !native.object_selector("url")?.admits_array_leaf()
                        {
                            return Err(invalid("owned URL carrier differs"));
                        }
                    } else {
                        let compatible = if matches!(field.encoding, Encoding::NonnegativeLong) {
                            if field.carrier_shape == CarrierShape::Scalar {
                                native.context_witness_scalar(carrier, "long")
                            } else {
                                native.occurrence_integer_array(carrier)
                            }
                        } else {
                            native.occurrence_text_array(carrier)
                        };
                        if !compatible {
                            return Err(invalid("owned primitive carrier array domain differs"));
                        }
                    }
                    let index = references.len();
                    references.push(if matches!(field.encoding, Encoding::NonnegativeLong) {
                        native.integer_reference_insertion(binding, &destination, carrier)?
                    } else {
                        native.reference_insertion(binding, &destination, carrier)?
                    });
                    Some(index)
                }
                (None, None) if !matches!(field.encoding, Encoding::Url) => None,
                _ => return Err(invalid("owned reference requires carrier and binding")),
            };
            prepared.push(PreparedField { field, reference });
        }
        let mut nested = Vec::new();
        for child in body.children {
            if !name(&child.source)
                || !path(&child.target)
                || !sources.insert(child.source.clone())
                || !reserve(&mut targets, &child.target)
                || child.flatten && child.array
            {
                return Err(invalid("invalid or duplicate owned child"));
            }
            let attr = attrs
                .get(&child.source)
                .ok_or_else(|| invalid("owned child source absent"))?;
            if attr["type"] != "object_t"
                || attr["object_type"] != child.source_object
                || ((attr["is_array"] == true) != child.array)
            {
                return Err(invalid("owned child source vocabulary differs"));
            }
            let child_path = format!("{target}.{}", child.target);
            check_scalar_parents(native, target, &child.target)?;
            let selector = native.object_selector(&child_path)?;
            if selector.is_array_leaf() != child.array {
                return Err(invalid("owned child target cardinality differs"));
            }
            let node = Self::compile(
                Body {
                    directory_manager: body.directory_manager,
                    source_omissions: child.source_omissions,
                    geographic: child.geographic,
                    linked_members: Vec::new(),
                    advisories: child.advisories,
                    integers: child.integers,
                    timestamps: child.timestamps,
                    fields: child.fields,
                    children: child.children,
                    constants: child.constants,
                    enumerations: child.enumerations,
                },
                &child.source_object,
                if child.flatten { target } else { &child_path },
                source,
                native,
                references,
                catalogue,
            )?;
            if child.flatten {
                let prefix = format!("{}.", child.target);
                for member in &node.targets {
                    if !member.starts_with(&prefix) && !reserve(&mut targets, member) {
                        return Err(invalid("flattened child overlaps a managed owner field"));
                    }
                }
            }
            nested.push(PreparedChild {
                source: child.source,
                target: child.target,
                array: child.array,
                flatten: child.flatten,
                node,
            });
        }
        let timestamps = timestamps::compile(
            body.timestamps,
            owner,
            target,
            source,
            native,
            &mut sources,
            &mut targets,
        )?;
        let integers = integers::compile(
            body.integers,
            attrs,
            target,
            native,
            &mut sources,
            &mut targets,
        )?;
        let enumerations = enumerations::compile(
            body.enumerations,
            attrs,
            target,
            native,
            catalogue,
            &mut sources,
            &mut targets,
        )?;
        for constant in &body.constants {
            if !path(&constant.target)
                || constant.value.len() > 4096
                || !reserve(&mut targets, &constant.target)
                || constant
                    .when_present
                    .as_ref()
                    .is_some_and(|s| !sources.contains(s))
            {
                return Err(invalid("invalid, overlapping or unbound record constant"));
            }
            // Only constants emitted with this value may select native variants.
            // In particular a conditional selector cannot justify an unconditional field.
            let selectors: Vec<_> = body
                .constants
                .iter()
                .filter(|other| {
                    other.when_present.is_none() || other.when_present == constant.when_present
                })
                .map(|other| (other.target.as_str(), Some(other.value.as_str())))
                .collect();
            let bytes = serde_json::to_vec(&constant.value)?;
            let document = RawDocument::parse(&bytes)?;
            if !native.linked_record_value(
                target,
                &constant.target,
                &selectors,
                crate::validation::LinkedRecordValue::Constant(document.root()),
            ) {
                return Err(invalid(
                    "record constant differs from selected native domain",
                ));
            }
        }
        let geographic = body
            .geographic
            .map(|rule| {
                geographic::Prepared::compile(
                    rule,
                    crate::conversion::OcsfRelease::from_reference(source)?,
                    (owner, target),
                    attrs,
                    native,
                    (&mut sources, &mut targets),
                )
            })
            .transpose()?;
        if body.directory_manager && owner == "ldap_person" {
            let field = attrs
                .get("manager")
                .ok_or_else(|| invalid("LDAP manager source missing"))?;
            if field["type"] != "object_t"
                || field["object_type"] != "user"
                || !matches!(field.get("is_array"), None | Some(Value::Bool(false)))
                || !sources.insert("manager".into())
            {
                return Err(invalid(
                    "LDAP manager must be an unclaimed scalar user occurrence",
                ));
            }
        }
        let advisories = advisories::compile(body.advisories, owner, source, &sources)?;
        for omission in &body.source_omissions {
            if !sources.insert(omission.clone()) {
                return Err(invalid("source-owned omission overlaps a projected field"));
            }
        }
        if sources != attrs.keys().cloned().collect() {
            return Err(invalid(
                "owned declaration must account for every source member",
            ));
        }
        Ok(Self {
            omissions: (!body.source_omissions.is_empty())
                .then(|| (owner.to_owned(), body.source_omissions)),
            geographic,
            advisories,
            integers,
            timestamps,
            enumerations,
            constants: body.constants,
            fields: prepared,
            children: nested,
            targets,
        })
    }
    fn project(
        &self,
        source: RawNode<'_>,
        prior: Option<RawNode<'_>>,
        sp: &str,
        tp: &str,
        work: &mut Construction<'_>,
    ) -> Result<Value, Refusal> {
        work.records += 1;
        if work.records > 4096 {
            return Err(Refusal::OutputLimit);
        }
        charge(&mut work.budget, sp.len() + tp.len() + 128)?;
        if prior.is_some_and(|n| n.kind() != Kind::Object) {
            return Err(Refusal::TargetConflict);
        }
        for advisory in &self.advisories {
            advisory.evaluate(source, sp, &mut work.budget, &mut work.advisories)?;
        }
        if let Some((owner, fields)) = &self.omissions {
            for field in fields.iter().filter(|field| source.get(field).is_some()) {
                charge(
                    &mut work.budget,
                    (sp.len() + owner.len() + field.len()).saturating_mul(12) + 1024,
                )?;
                work.advisories.push(SourceAdvisory {
                    id: "unconverted_source_member".into(),
                    severity: "warning",
                    meaning: "The optional source member is retained in the original event and has no projection in this declaration.".into(),
                    source_object: owner.clone(),
                    source_reference: format!(
                        "{}/attributes/{field}",
                        advisories::object_reference(owner)
                    ),
                    source_pointer: format!("{sp}/{field}"),
                    related_fields: vec![field.clone()],
                });
            }
        }
        let mut output = Map::new();
        for constant in &self.constants {
            if constant
                .when_present
                .as_ref()
                .is_some_and(|s| source.get(s).is_none())
            {
                continue;
            }
            charge(
                &mut work.budget,
                constant.value.len().saturating_mul(6)
                    + constant.target.len() * 2
                    + sp.len()
                    + tp.len()
                    + 128,
            )?;
            insert_member(
                &mut output,
                &constant.target,
                Value::String(constant.value.clone()),
            )?;
            work.fields.push(RecordPair {
                source: constant
                    .when_present
                    .as_ref()
                    .map_or_else(|| sp.to_owned(), |s| format!("{sp}/{s}")),
                target: format!("{tp}/{}", constant.target.replace('.', "/")),
            });
        }
        for f in &self.fields {
            let Some(value) = source.get(&f.field.source) else {
                continue;
            };
            if matches!(f.field.encoding, Encoding::TextArray) {
                let values = f.project_text_array(value, prior, (sp, tp), work)?;
                insert_member(&mut output, &f.field.target, values)?;
                continue;
            }
            if matches!(f.field.encoding, Encoding::PinnedEnumArray) {
                let items = value.items().ok_or(Refusal::SourceValue)?;
                if items.len() > 4096 {
                    return Err(Refusal::OutputLimit);
                }
                let source = format!("{sp}/{}", f.field.source);
                let target = format!("{tp}/{}", f.field.target.replace('.', "/"));
                charge(
                    &mut work.budget,
                    items.len() * 32 + source.len() + target.len() + 128,
                )?;
                let values = items
                    .map(|item| {
                        item.number()
                            .and_then(|n| n.as_i64())
                            .map(Value::from)
                            .ok_or(Refusal::SourceValue)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                insert_member(&mut output, &f.field.target, Value::Array(values))?;
                work.fields.push(RecordPair { source, target });
                continue;
            }
            let primitive = match f.field.encoding {
                Encoding::TextArray | Encoding::PinnedEnumArray => {
                    return Err(Refusal::Representation);
                }
                Encoding::Boolean => {
                    PrimitiveValue::Boolean(value.boolean().ok_or(Refusal::SourceValue)?)
                }
                Encoding::Port => PrimitiveValue::Integer(
                    value
                        .number()
                        .and_then(|n| n.as_u64())
                        .and_then(|n| u16::try_from(n).ok())
                        .map(i64::from)
                        .ok_or(Refusal::SourceValue)?,
                ),
                Encoding::PinnedEnumCode => PrimitiveValue::Integer(
                    value
                        .number()
                        .and_then(|number| number.as_i64())
                        .ok_or(Refusal::SourceValue)?,
                ),
                Encoding::ExactNumber => {
                    let token = value.number_token().ok_or(Refusal::SourceValue)?;
                    if token.len() > 32_766 {
                        return Err(Refusal::OutputLimit);
                    }
                    PrimitiveValue::Text(token.to_owned())
                }
                Encoding::ExactJson => PrimitiveValue::Text(
                    super::projection::compact_json(value, 65_536)
                        .map_err(|_| Refusal::Representation)?
                        .ok_or(Refusal::OutputLimit)?,
                ),
                Encoding::LongDecimal => PrimitiveValue::Text(
                    value
                        .number()
                        .and_then(|n| n.as_i64())
                        .ok_or(Refusal::SourceValue)?
                        .to_string(),
                ),
                Encoding::NonnegativeLong => PrimitiveValue::Integer(
                    value
                        .number()
                        .and_then(|n| n.as_i64())
                        .filter(|n| *n >= 0)
                        .ok_or(Refusal::SourceValue)?,
                ),
                Encoding::Text | Encoding::PinnedEnumText | Encoding::Url | Encoding::Ip => {
                    let text = value.string().ok_or(Refusal::SourceValue)?;
                    if matches!(f.field.encoding, Encoding::Ip)
                        && text.parse::<std::net::IpAddr>().is_err()
                    {
                        return Err(Refusal::SourceValue);
                    }
                    // Callers may have parsed with larger RawDocument limits.
                    // Charge the borrowed text before allocating its owned copy.
                    charge(&mut work.budget, text.len())?;
                    PrimitiveValue::Text(text.to_owned())
                }
            };
            charge(
                &mut work.budget,
                serde_json::to_string(&primitive)
                    .map_err(|_| Refusal::Representation)?
                    .len()
                    + 128,
            )?;
            let source_path = format!("{sp}/{}", f.field.source);
            let target_path = format!("{tp}/{}", f.field.target.replace('.', "/"));
            let projected = if let Some(index) = f.reference {
                let old = prior
                    .map(|p| lookup(p, &f.field.target))
                    .transpose()?
                    .flatten();
                let pointer = if let Some(old) = old {
                    let pointer = old.string().ok_or(Refusal::TargetConflict)?;
                    if f.field.carrier_shape == CarrierShape::Scalar {
                        let carrier = f.field.carrier.as_deref().ok_or(Refusal::Representation)?;
                        // Replay must use the same literal scalar address as fresh
                        // construction, even if native references also admit arrays.
                        let expected = work.scalar(carrier, &primitive)?;
                        if pointer != expected {
                            return Err(Refusal::TargetConflict);
                        }
                    }
                    if !resolve_pointer(work.original, pointer)
                        .is_some_and(|value| primitive.matches(value))
                    {
                        return Err(Refusal::TargetConflict);
                    }
                    pointer.to_owned()
                } else if matches!(f.field.encoding, Encoding::Url) {
                    let rule = AnchoredRecordUrl {
                        source: f.field.source.clone(),
                        reference: f.field.target.clone(),
                        binding: f.field.binding.clone().ok_or(Refusal::Representation)?,
                    };
                    let mut url_pairs = Vec::new();
                    let mut url_values = Map::new();
                    work.urls.add_with_policy(
                        (&rule, f.field.url_policy.unwrap_or_default()),
                        index,
                        source,
                        (sp, tp),
                        (&mut url_values, &mut url_pairs),
                        &mut work.budget,
                    )?;
                    url_values
                        .get(&f.field.target)
                        .and_then(Value::as_str)
                        .ok_or(Refusal::Representation)?
                        .to_owned()
                } else if f.field.carrier_shape == CarrierShape::Scalar {
                    work.scalar(
                        f.field.carrier.as_deref().ok_or(Refusal::Representation)?,
                        &primitive,
                    )?
                } else {
                    work.primitive(
                        f.field.carrier.as_deref().ok_or(Refusal::Representation)?,
                        &primitive,
                    )?
                };
                charge(
                    &mut work.budget,
                    source_path.len() + target_path.len() + pointer.len() * 3 + 128,
                )?;
                // Text insertion authority selects its array field; numeric and URL
                // routes select the actual value in the completed candidate.
                let authority_target =
                    if matches!(f.field.encoding, Encoding::Url | Encoding::NonnegativeLong) {
                        pointer.clone()
                    } else {
                        format!(
                            "/{}",
                            f.field
                                .carrier
                                .as_deref()
                                .ok_or(Refusal::Representation)?
                                .replace('.', "/")
                        )
                    };
                work.references
                    .push((index, target_path.clone(), authority_target));
                work.fields.push(RecordPair {
                    source: source_path.clone(),
                    target: pointer.clone(),
                });
                Value::String(pointer)
            } else {
                serde_json::to_value(primitive).map_err(|_| Refusal::Representation)?
            };
            insert_member(&mut output, &f.field.target, projected)?;
            work.fields.push(RecordPair {
                source: source_path,
                target: target_path,
            });
        }
        for rule in &self.integers {
            if let Some((target, value)) = super::anchored_records::integers::project(
                rule,
                source,
                (sp, tp),
                &mut work.fields,
                &mut work.budget,
            )? {
                insert_member(&mut output, target, value)?;
            }
        }
        for pair in &self.timestamps {
            pair.project(source, sp, tp, work, &mut output)?;
        }
        for enumeration in &self.enumerations {
            enumeration.project(source, sp, tp, work, &mut output)?;
        }
        if let Some(geo) = &self.geographic {
            geo.project(source, prior, (sp, tp), work)?;
        }
        for declaration in &self.children {
            let PreparedChild {
                source: source_name,
                target: target_name,
                array,
                flatten,
                node,
            } = declaration;
            let Some(child) = source.get(source_name) else {
                continue;
            };
            let sp = format!("{sp}/{source_name}");
            let anchor = format!("/{}", target_name.replace('.', "/"));
            if *flatten {
                let value = node.project(child, prior, &sp, tp, work)?;
                let missing_anchor = value.pointer(&anchor).is_none();
                let Value::Object(mut record) = value else {
                    return Err(Refusal::Representation);
                };
                if missing_anchor {
                    insert_member(&mut record, target_name, Value::Object(Map::new()))?;
                }
                merge_owned_fields(&mut output, record)?;
                charge(&mut work.budget, sp.len() + tp.len() + anchor.len() + 96)?;
                work.fields.push(RecordPair {
                    source: sp,
                    target: format!("{tp}{anchor}"),
                });
                continue;
            }
            let old = prior.map(|p| lookup(p, target_name)).transpose()?.flatten();
            let tp = format!("{tp}{anchor}");
            let value = if *array {
                let items = child.items().ok_or(Refusal::SourceValue)?;
                if items.len() > 4096 {
                    return Err(Refusal::OutputLimit);
                }
                let mut values = Vec::new();
                for (i, item) in items.enumerate() {
                    values.push(node.project(
                        item,
                        old.and_then(|p| p.at(i)),
                        &format!("{sp}/{i}"),
                        &format!("{tp}/{i}"),
                        work,
                    )?);
                }
                Value::Array(values)
            } else {
                node.project(child, old, &sp, &tp, work)?
            };
            insert_member(&mut output, target_name, value)?;
            work.fields.push(RecordPair {
                source: sp,
                target: tp,
            });
        }
        Ok(Value::Object(output))
    }
}
fn merge_owned_fields(
    target: &mut Map<String, Value>,
    fields: Map<String, Value>,
) -> Result<(), Refusal> {
    for (key, value) in fields {
        if let Some(current) = target.get_mut(&key) {
            match (current, value) {
                (Value::Object(current), Value::Object(fields)) => {
                    merge_owned_fields(current, fields)?
                }
                _ => return Err(Refusal::TargetConflict),
            }
        } else {
            target.insert(key, value);
        }
    }
    Ok(())
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(untagged)]
enum PrimitiveValue {
    Text(String),
    Integer(i64),
    Boolean(bool),
}
impl PrimitiveValue {
    fn matches(&self, value: RawNode<'_>) -> bool {
        match self {
            Self::Text(text) => value.string() == Some(text.as_str()),
            Self::Integer(integer) => value.number().and_then(|n| n.as_i64()) == Some(*integer),
            Self::Boolean(boolean) => value.boolean() == Some(*boolean),
        }
    }
    fn integer(&self) -> bool {
        matches!(self, Self::Integer(_))
    }
    fn charge(&self) -> usize {
        match self {
            Self::Text(text) => text.len().saturating_mul(2).saturating_add(64),
            Self::Integer(_) | Self::Boolean(_) => 96,
        }
    }
}
impl PreparedField {
    fn project_text_array(
        &self,
        value: RawNode<'_>,
        prior: Option<RawNode<'_>>,
        pointers: (&str, &str),
        work: &mut Construction<'_>,
    ) -> Result<Value, Refusal> {
        let items = value.items().ok_or(Refusal::SourceValue)?;
        if items.len() > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let source = format!("{}/{}", pointers.0, self.field.source);
        let target = format!("{}/{}", pointers.1, self.field.target.replace('.', "/"));
        charge(&mut work.budget, source.len() + target.len() + 128)?;
        let mut values = Vec::new();
        if let Some(binding) = self.reference {
            let carrier = self
                .field
                .carrier
                .as_deref()
                .ok_or(Refusal::Representation)?;
            let carrier_pointer = format!("/{}", carrier.replace('.', "/"));
            let old = prior
                .map(|node| lookup(node, &self.field.target))
                .transpose()?
                .flatten();
            if old.is_some_and(|node| node.items().is_none_or(|old| old.len() != items.len())) {
                return Err(Refusal::TargetConflict);
            }
            for (position, item) in items.enumerate() {
                let text = item.string().ok_or(Refusal::SourceValue)?;
                charge(&mut work.budget, text.len().saturating_mul(6) + 64)?;
                let pointer = if let Some(old) = old {
                    let pointer = old
                        .at(position)
                        .and_then(|node| node.string())
                        .ok_or(Refusal::TargetConflict)?;
                    if !resolve_pointer(work.original, pointer)
                        .is_some_and(|value| value.string() == Some(text))
                    {
                        return Err(Refusal::TargetConflict);
                    }
                    pointer.to_owned()
                } else {
                    work.primitive(carrier, &PrimitiveValue::Text(text.to_owned()))?
                };
                charge(
                    &mut work.budget,
                    source.len() + pointer.len().saturating_mul(3) + 96,
                )?;
                work.fields.push(RecordPair {
                    source: format!("{source}/{position}"),
                    target: pointer.clone(),
                });
                values.push(Value::String(pointer));
            }
            if !values.is_empty() {
                charge(&mut work.budget, target.len() + carrier_pointer.len() + 96)?;
                work.references
                    .push((binding, target.clone(), carrier_pointer));
            }
        } else {
            for item in items {
                let text = item.string().ok_or(Refusal::SourceValue)?;
                charge(&mut work.budget, text.len().saturating_mul(6) + 64)?;
                values.push(Value::String(text.into()));
            }
        }
        work.fields.push(RecordPair { source, target });
        Ok(Value::Array(values))
    }
}

struct PrimitivePool {
    present: bool,
    integer: bool,
    original_count: usize,
    values: Vec<PrimitiveValue>,
    index: BTreeMap<PrimitiveValue, usize>,
}
struct Construction<'a> {
    exact_fields: Vec<(String, String)>,
    advisories: Vec<SourceAdvisory>,
    original: RawNode<'a>,
    pools: BTreeMap<String, PrimitivePool>,
    scalars: BTreeMap<String, (PrimitiveValue, bool)>,
    urls: urls::Pool<'a>,
    fields: Vec<RecordPair>,
    references: Vec<(usize, String, String)>,
    budget: usize,
    records: usize,
}
impl Construction<'_> {
    fn scalar(&mut self, path: &str, value: &PrimitiveValue) -> Result<String, Refusal> {
        // This mode addresses one scalar through literal object ancestors. An array
        // ancestor is refused; no first occurrence or matching value is selected.
        if self.pools.contains_key(path) {
            return Err(Refusal::ContextShape);
        }
        if let Some((previous, _)) = self.scalars.get(path) {
            if previous != value {
                return Err(Refusal::TargetConflict);
            }
        } else {
            let original = lookup(self.original, path)?;
            if original.is_some_and(|node| !value.matches(node)) {
                return Err(Refusal::TargetConflict);
            }
            charge(&mut self.budget, path.len() + value.charge() + 64)?;
            self.scalars
                .insert(path.into(), (value.clone(), original.is_some()));
        }
        Ok(format!("/{}", path.replace('.', "/")))
    }

    fn primitive(&mut self, path: &str, value: &PrimitiveValue) -> Result<String, Refusal> {
        if self.scalars.contains_key(path) {
            return Err(Refusal::ContextShape);
        }
        if !self.pools.contains_key(path) {
            let previous = lookup(self.original, path)?;
            let mut values = Vec::new();
            let mut index = BTreeMap::new();
            if let Some(previous) = previous {
                let items = previous.items().ok_or(Refusal::ContextShape)?;
                if items.len() > 4096 {
                    return Err(Refusal::OutputLimit);
                }
                for (i, item) in items.enumerate() {
                    let item = if value.integer() {
                        PrimitiveValue::Integer(
                            item.number()
                                .and_then(|n| n.as_i64())
                                .ok_or(Refusal::ContextShape)?,
                        )
                    } else {
                        let text = item.string().ok_or(Refusal::ContextShape)?;
                        charge(&mut self.budget, text.len())?;
                        PrimitiveValue::Text(text.into())
                    };
                    charge(&mut self.budget, item.charge())?;
                    values.push(item.clone());
                    index.entry(item).or_insert(i);
                }
            }
            self.pools.insert(
                path.into(),
                PrimitivePool {
                    present: previous.is_some(),
                    integer: value.integer(),
                    original_count: values.len(),
                    values,
                    index,
                },
            );
        }
        let pool = self.pools.get_mut(path).ok_or(Refusal::Representation)?;
        if pool.integer != value.integer() {
            return Err(Refusal::ContextShape);
        }
        let index = if let Some(index) = pool.index.get(value) {
            *index
        } else {
            if pool.values.len() >= 4096 {
                return Err(Refusal::OutputLimit);
            }
            charge(&mut self.budget, value.charge())?;
            let i = pool.values.len();
            pool.values.push(value.clone());
            pool.index.insert(value.clone(), i);
            i
        };
        Ok(format!("/{}/{index}", path.replace('.', "/")))
    }
}
fn lookup<'a>(mut value: RawNode<'a>, path: &str) -> Result<Option<RawNode<'a>>, Refusal> {
    for key in path.split('.') {
        if value.kind() != Kind::Object {
            return Err(Refusal::ContextShape);
        }
        let Some(next) = value.get(key) else {
            return Ok(None);
        };
        value = next;
    }
    Ok(Some(value))
}
/// Called only with a canonical pointer returned by the compiled native selector.
/// Owner paths use validated native names, so JSON Pointer escaping is not needed.
fn original_owner_path<'a>(
    mut value: RawNode<'_>,
    pointer: &'a str,
) -> Result<Vec<Segment<'a>>, Refusal> {
    let mut out = Vec::new();
    let suffix = pointer.strip_prefix('/').ok_or(Refusal::Association)?;
    for part in suffix.split('/') {
        value = match value.kind() {
            Kind::Object => {
                out.push(Segment::Key(part));
                value.get(part).ok_or(Refusal::Association)?
            }
            Kind::Array => {
                let index = part.parse::<usize>().map_err(|_| Refusal::Association)?;
                out.push(Segment::Index(index));
                value.at(index).ok_or(Refusal::Association)?
            }
            _ => return Err(Refusal::Association),
        };
    }
    Ok(out)
}
fn insert_pool(
    candidate: &str,
    path: &str,
    value: &str,
    append: bool,
    integer: bool,
) -> Result<String, Refusal> {
    if !integer || !append {
        return insert(candidate, path, value, append);
    }
    let current = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let value = RawDocument::parse(value.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let target: Vec<_> = path.split('.').map(Segment::Key).collect();
    edit::render_integer_appends_at(
        current.root(),
        &[LocatedEdit {
            value: value.root(),
            target: &target,
        }],
    )
    .map_err(|_| Refusal::ContextShape)?
    .ok_or(Refusal::OutputLimit)
}
fn insert(candidate: &str, path: &str, value: &str, append: bool) -> Result<String, Refusal> {
    let target: Vec<_> = path.split('.').map(Segment::Key).collect();
    insert_at(candidate, &target, value, append)
}
fn insert_at(
    candidate: &str,
    target: &[Segment<'_>],
    value: &str,
    append: bool,
) -> Result<String, Refusal> {
    let current = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let value = RawDocument::parse(value.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let edits = [LocatedEdit {
        value: value.root(),
        target,
    }];
    (if append {
        edit::render_text_appends_at(current.root(), &edits)
    } else {
        edit::render_at(current.root(), &edits)
    })
    .map_err(|_| Refusal::ContextShape)?
    .ok_or(Refusal::OutputLimit)
}

fn compact(value: RawNode<'_>) -> Result<String, Refusal> {
    super::projection::compact_json(value, BUDGET)
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)
}

fn append_records(candidate: &str, path: &str, values: &str) -> Result<String, Refusal> {
    let current = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let values = RawDocument::parse(values.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let target: Vec<_> = path.split('.').map(Segment::Key).collect();
    let appends: Vec<_> = values
        .root()
        .items()
        .ok_or(Refusal::Representation)?
        .map(|value| LocatedEdit {
            value,
            target: &target,
        })
        .collect();
    edit::render_at_and_append_objects(current.root(), &[], &appends)
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)
}

fn check_scalar_parents(native: &ValidationPlan, root: &str, path: &str) -> Result<(), Error> {
    for (offset, _) in path.match_indices('.') {
        let parent = format!("{root}.{}", &path[..offset]);
        if native.object_selector(&parent)?.is_array_leaf() {
            return Err(invalid("owned target requires scalar intermediate objects"));
        }
    }
    Ok(())
}

fn reserve(targets: &mut BTreeSet<String>, path: &str) -> bool {
    if targets
        .iter()
        .any(|p| super::record_groups::overlaps(p, path))
    {
        return false;
    }
    targets.insert(path.to_owned())
}
fn insert_member(values: &mut Map<String, Value>, path: &str, value: Value) -> Result<(), Refusal> {
    let mut parts = path.split('.').peekable();
    let mut current = values;
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            if current.insert(part.into(), value).is_some() {
                return Err(Refusal::Representation);
            }
            return Ok(());
        }
        current = current
            .entry(part.to_owned())
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or(Refusal::Representation)?;
    }
    Err(Refusal::Representation)
}

#[cfg(test)]
mod numeric_tests;

pub mod proxy_directory_fields;

pub(super) mod proxy_directory_managers;

mod proxy_manager_attachments;

pub use proxy_manager_attachments::ProxyManagerAttachments;
