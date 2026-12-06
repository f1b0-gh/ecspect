//! Ordered records beneath an independently identified existing object.
use super::{
    Error, RecordField, ReferenceAnchor, Refusal, SourceAdvisory, SourceObjectSelector, invalid,
};
use crate::{
    catalogue::Catalogue,
    ecs::EcsReference,
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{self, LocatedEdit, Segment},
    },
    raw_document::{Kind, RawDocument},
    validation::{
        NativeAnchorReference, NativeObjectSelector, NativeReferenceChain, NativeReferenceLink,
        ValidationPlan, resolve_pointer,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
pub(super) mod urls;
pub use urls::AnchoredRecordUrl;
pub(in crate::conversion) mod fresh;
pub(in crate::conversion) mod malware;
pub(in crate::conversion) mod osint_malware;
mod registry_value_full_path;
pub use fresh::{FreshLinkedRecordPlan, FreshLinkedRecordResult, FreshRecordPreconditions};
mod associated;
pub use associated::{AssociatedLinkedRecordPlan, AssociatedLinkedRecordResult};
mod children;
#[path = "anchored_records/reported_hardware_child_plans.rs"]
pub(super) mod hardware_child_plans;
pub use children::AnchoredChildCollection;
mod enumerations;
mod fields;
pub(in crate::conversion) mod integers;
pub(crate) mod process_ancestry_projection;
mod process_audit_user_placement;
mod process_container_fingerprint_projection;
pub(crate) mod process_container_projection;
mod process_container_root_tag_projection;
pub(crate) mod process_direct_parent_projection;
mod process_environment_binding;
pub(crate) mod process_environment_projection;
pub use integers::{AnchoredIntegerDecimal, AnchoredRecordInteger};
mod linked;
pub(super) mod owned_attachments;
pub(super) mod owned_scalar;
pub(super) use linked::MAX_DECLARATIONS as MAX_LINKED_DECLARATIONS;
pub(super) use linked::enumerations::Prepared as PreparedLinkedEnumeration;
pub use linked::{
    AnchoredLinkedBoolean, AnchoredLinkedConstant, AnchoredLinkedDatePair,
    AnchoredLinkedEnumeration, AnchoredLinkedGeographic, AnchoredLinkedIdentity,
    AnchoredLinkedInteger, AnchoredLinkedRecord, IdentityRepresentation,
};
const BUDGET: usize = 1024 * 1024;
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredRecordReference {
    pub binding: String,
    /// Relative to the independently identified owner.
    pub field: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredRecordSingleton {
    pub field: String,
    pub reference: AnchoredRecordReference,
}
/// Select the collection owner through the original event's named reference.
/// The UID witness may reside on a different owner linked from that collection owner.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredRecordContext {
    pub source_owner: String,
    pub source_reference: ReferenceAnchor,
    pub owner_link: NativeReferenceLink,
    pub owner_field: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredRecordGroup {
    pub id: String,
    pub meaning: String,
    pub source_path: String,
    pub source_object: String,
    pub source_identity: String,
    pub source_collection: String,
    pub source_record: String,
    pub anchor: String,
    pub identity_link: NativeReferenceLink,
    /// Read identity from a member of the referenced object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_owner_field: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_context: Option<AnchoredRecordContext>,
    /// Store the collection on the singleton carrying the identity reference.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub collection_on_anchor: bool,
    pub target_collection: String,
    pub fields: Vec<RecordField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<AnchoredChildCollection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked_records: Vec<AnchoredLinkedRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<AnchoredRecordUrl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enumerations: Vec<super::EnumerationRule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub integers: Vec<AnchoredRecordInteger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_singleton: Option<AnchoredRecordSingleton>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_reference: Option<AnchoredRecordReference>,
}
fn name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn path(s: &str) -> bool {
    s.len() <= 1024 && s.split('.').count() <= 16 && s.split('.').all(name)
}
impl AnchoredRecordGroup {
    fn writes_to_anchor(&self) -> bool {
        self.collection_on_anchor || self.original_context.is_some()
    }

    fn identity_field(&self) -> Option<&str> {
        self.identity_owner_field
            .as_deref()
            .or(self.identity_link.field.as_deref())
    }

    pub(crate) fn target_owner(&self) -> &str {
        if self.writes_to_anchor() {
            &self.anchor
        } else {
            &self.identity_link.owner
        }
    }
    pub fn target_path(&self) -> String {
        format!("{}.{}", self.target_owner(), self.target_collection)
    }
    pub fn source_path(&self) -> String {
        format!("{}.{}", self.source_path, self.source_collection)
    }
    pub(crate) fn source_paths(&self) -> Vec<String> {
        std::iter::once(self.source_path())
            .chain(
                self.source_singleton
                    .as_ref()
                    .map(|s| format!("{}.{}", self.source_path, s.field)),
            )
            .collect()
    }
    pub(crate) fn owned_paths(&self) -> Vec<String> {
        std::iter::once(self.target_path())
            .chain((!self.urls.is_empty()).then(|| "url".to_owned()))
            .chain(
                self.references()
                    .map(|r| format!("{}.{}", self.target_owner(), r.field)),
            )
            .chain(
                self.linked_declarations()
                    .into_iter()
                    .flat_map(|record| record.owned_paths()),
            )
            .collect()
    }
    fn linked_declarations(&self) -> Vec<&AnchoredLinkedRecord> {
        let mut records = Vec::new();
        for record in &self.linked_records {
            record.descendants(&mut records);
        }
        for child in &self.children {
            child.linked_declarations(&mut records);
        }
        records
    }
    pub(super) fn linked_declaration_count(&self) -> usize {
        self.linked_declarations().len()
    }
    fn references(&self) -> impl Iterator<Item = &AnchoredRecordReference> {
        self.collection_reference
            .iter()
            .chain(self.source_singleton.iter().map(|s| &s.reference))
    }
    fn source_members(&self) -> impl Iterator<Item = &str> {
        self.fields
            .iter()
            .map(|f| f.source.as_str())
            .chain(self.integers.iter().map(|r| r.source.as_str()))
            .chain(self.urls.iter().map(|r| r.source.as_str()))
            .chain(self.linked_records.iter().map(|r| r.source.as_str()))
            .chain(
                self.children
                    .iter()
                    .flat_map(AnchoredChildCollection::source_fields),
            )
            .chain(
                self.enumerations
                    .iter()
                    .flat_map(|e| [e.source_field.as_str(), e.source_label_field.as_str()]),
            )
    }
    fn enum_leaf<'a>(&self, target: &'a str) -> Result<&'a str, Error> {
        target
            .strip_prefix(&self.target_path())
            .and_then(|s| s.strip_prefix('.'))
            .filter(|s| path(s))
            .ok_or_else(|| invalid("anchored enum target must belong to its record"))
    }
    pub(super) fn check(&self) -> Result<(), Error> {
        if !name(&self.id)
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
            || !path(&self.source_path)
            || !name(&self.source_object)
            || !name(&self.source_identity)
            || !name(&self.source_collection)
            || !name(&self.source_record)
            || !path(&self.anchor)
            || !path(&self.identity_link.owner)
            || !name(&self.identity_link.reference)
            || self.identity_field().is_none_or(|s| !name(s))
            || (self.identity_owner_field.is_some()
                && (!self.writes_to_anchor() || self.identity_link.field.is_some()))
            || !path(&self.target_collection)
            || (self.fields.is_empty()
                && self.enumerations.is_empty()
                && self.integers.is_empty()
                && self.children.is_empty()
                && self.linked_records.is_empty()
                && self.urls.is_empty())
            || self.fields.len() > 32
            || self.enumerations.len() > 8
            || self.integers.len() > 16
            || self.fields.len()
                + self.enumerations.len() * 2
                + self.integers.len() * 2
                + self.children.len() * 3
                + self.linked_records.len()
                + self.urls.len()
                > 32
            || self.source_identity == self.source_collection
        {
            return Err(invalid("invalid anchored records declaration or bounds"));
        }
        if let Some(context) = &self.original_context
            && (self.collection_on_anchor
                || !path(&context.source_owner)
                || !name(&context.owner_field))
        {
            return Err(invalid(
                "invalid or redundant original context owner selection",
            ));
        }
        if let Some(singleton) = &self.source_singleton
            && (!name(&singleton.field)
                || singleton.field == self.source_collection
                || singleton.field == self.source_identity
                || self.collection_reference.is_none())
        {
            return Err(invalid(
                "anchored singleton requires distinct source forms and both references",
            ));
        }
        for reference in self.references() {
            if !name(&reference.binding) || !path(&reference.field) {
                return Err(invalid("invalid anchored origin reference"));
            }
        }
        let mut sources = BTreeSet::new();
        let mut targets = BTreeSet::new();
        for f in &self.fields {
            if !path(&f.source)
                || !name(&f.target)
                || !matches!(
                    f.source_encoding,
                    super::ObjectTextSourceEncoding::Text
                        | super::ObjectTextSourceEncoding::TextArray
                )
                || !sources.insert(&f.source)
                || !targets.insert(&f.target)
            {
                return Err(invalid(
                    "anchored records require unique text members with scalar object ancestry",
                ));
            }
        }
        urls::check(&self.urls, &mut sources, &mut targets)?;
        integers::check(self, &mut sources, &mut targets)?;
        enumerations::check(self, &mut sources, &mut targets)?;
        children::check(&self.children, &mut sources, &mut targets, 1, &mut 16)?;
        if self.children.iter().any(AnchoredChildCollection::uses_urls) {
            return Err(invalid(
                "embedded child URLs require one fresh record URL pool",
            ));
        }
        linked::check(&self.linked_records, &mut sources, 1, &mut {
            linked::MAX_DECLARATIONS
        })?;
        if self.linked_declaration_count() > linked::MAX_DECLARATIONS {
            return Err(invalid("anchored link declaration limit exceeds sixteen"));
        }
        let owned = self.owned_paths();
        for (index, target) in owned.iter().enumerate() {
            if owned[..index]
                .iter()
                .any(|p| super::record_groups::overlaps(p, target))
            {
                return Err(invalid(
                    "anchored collection, origins or linked writers overlap",
                ));
            }
        }
        for (index, target) in targets.iter().enumerate() {
            if targets
                .iter()
                .take(index)
                .any(|other| super::record_groups::overlaps(target, other))
            {
                return Err(invalid("anchored target members overlap"));
            }
        }
        let sources: Vec<_> = sources.into_iter().collect();
        for (index, source) in sources.iter().enumerate() {
            if sources[..index]
                .iter()
                .any(|other| super::record_groups::overlaps(source, other))
            {
                return Err(invalid("anchored source members overlap"));
            }
        }
        Ok(())
    }
}
struct Native {
    anchor: NativeObjectSelector,
    owner: NativeObjectSelector,
    identity: NativeReferenceChain,
    context: Option<ContextOwner>,
    eligibility: Option<crate::validation::ReferenceInsertionPlan>,
    origins: Vec<crate::validation::ReferenceInsertionPlan>,
}
struct ContextOwner {
    source: NativeAnchorReference,
    owner: NativeReferenceChain,
    suffix: String,
}
impl ContextOwner {
    fn select(&self, original: &RawDocument<'_>) -> Result<String, Refusal> {
        let source = self
            .source
            .resolve(original)
            .map_err(|_| Refusal::Association)?;
        let owner = self
            .owner
            .resolve(original, source)
            .map_err(|_| Refusal::Association)?;
        if owner.value.and_then(|value| value.string()).is_none() {
            return Err(Refusal::Association);
        }
        owner
            .pointer
            .strip_suffix(&self.suffix)
            .map(str::to_owned)
            .ok_or(Refusal::Association)
    }
}
impl Native {
    fn select_anchor(&self, original: &RawDocument<'_>) -> Result<String, Refusal> {
        if let Some(context) = &self.context {
            return context.select(original);
        }
        let anchors = self
            .anchor
            .select(original)
            .map_err(|_| Refusal::Association)?;
        let [anchor] = anchors.occurrences.as_slice() else {
            return Err(Refusal::Association);
        };
        Ok(anchor.pointer.clone())
    }

    fn refuse_source_less_target(
        &self,
        g: &AnchoredRecordGroup,
        original: &RawDocument<'_>,
    ) -> Result<(), Refusal> {
        if g.collection_on_anchor {
            let owners = self
                .anchor
                .select(original)
                .map_err(|_| Refusal::Association)?;
            for owner in owners.occurrences {
                reject_present_collection(g, owner.value)?;
            }
            return Ok(());
        }
        let anchor = self.select_anchor(original)?;
        if self.context.is_some() {
            let owner = resolve_pointer(original.root(), &anchor).ok_or(Refusal::Association)?;
            return reject_present_collection(g, owner);
        }
        let mut budget = BUDGET;
        let eligible = self
            .eligibility
            .as_ref()
            .ok_or(Refusal::Representation)?
            .allowed_targets(
                original,
                &format!("{anchor}/{}", g.identity_link.reference),
                &mut budget,
            )
            .map_err(|_| Refusal::OutputLimit)?;
        let owners = self
            .owner
            .select(original)
            .map_err(|_| Refusal::Association)?;
        let identity = g
            .identity_link
            .field
            .as_deref()
            .ok_or(Refusal::Representation)?;
        for owner in &owners.occurrences {
            if !eligible.contains(&format!("{}/{}", owner.pointer, identity)) {
                continue;
            }
            if let Some((field, value)) = &g.identity_link.scope
                && owner.value.get(field).and_then(|v| v.string()) != Some(value.as_str())
            {
                continue;
            }
            reject_present_collection(g, owner.value)?;
        }
        Ok(())
    }
}
fn reject_present_collection(
    group: &AnchoredRecordGroup,
    owner: crate::raw_document::RawNode<'_>,
) -> Result<(), Refusal> {
    for path in std::iter::once(group.target_collection.as_str())
        .chain(group.references().map(|r| r.field.as_str()))
    {
        match observe(owner, &path.split('.').collect::<Vec<_>>())
            .observation
            .state
        {
            ObservationState::Absent => {}
            ObservationState::Present => return Err(Refusal::TargetWithoutSource),
            _ => return Err(Refusal::ContextShape),
        }
    }
    Ok(())
}
pub(super) struct Prepared {
    source: SourceObjectSelector,
    parent_presence: super::source_presence::Plan,
    record_presence: super::source_presence::Plan,
    fields: fields::Prepared,
    children: Vec<children::Prepared>,
    linked_records: Vec<linked::Prepared>,
    urls: urls::Prepared,
    enumerations: Vec<enumerations::Prepared>,
    routes: Vec<Native>,
}
impl Prepared {
    pub(super) fn compile(
        g: &AnchoredRecordGroup,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
        writers: &[String],
        catalogue: &Catalogue,
        ecs: &EcsReference,
    ) -> Result<Self, Error> {
        g.check()?;
        let source = SourceObjectSelector::from_reference(
            reference,
            class,
            &g.source_path.split('.').collect::<Vec<_>>(),
        )?;
        if !source.is_singleton() || source.object_type() != g.source_object {
            return Err(invalid(
                "anchored records require the exact singleton source parent",
            ));
        }
        let attrs = &reference["objects"][&g.source_object]["attributes"];
        let id = &attrs[&g.source_identity];
        if !super::source_text::text_type(reference, id)
            || !matches!(id.get("is_array"), None | Some(Value::Bool(false)))
            || id.get("enum").is_some()
        {
            return Err(invalid(
                "anchored records require independent scalar text identity",
            ));
        }
        let collection = &attrs[&g.source_collection];
        if collection["type"] != "object_t"
            || collection["object_type"] != g.source_record
            || collection["is_array"] != true
        {
            return Err(invalid("anchored records source object or array differs"));
        }
        if let Some(singleton) = &g.source_singleton {
            let attr = &attrs[&singleton.field];
            if attr["type"] != "object_t"
                || attr["object_type"] != g.source_record
                || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || attr.get("enum").is_some()
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "anchored singleton source type or cardinality differs",
                ));
            }
        }
        let record_attrs = reference["objects"][&g.source_record]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing anchored record attributes"))?;
        integers::prepare(g, record_attrs)?;
        let fields = fields::Prepared::compile(g, reference, class)?;
        let parent_presence = super::source_presence::Plan::compile_with_text_collections(
            reference,
            &g.source_object,
        )?;
        let record_presence =
            super::source_presence::Plan::compile_with_record_domains(reference, &g.source_record)?;
        let enumerations = enumerations::prepare(g, record_attrs, catalogue, ecs)?;
        let children = g
            .children
            .iter()
            .map(|child| {
                children::Prepared::compile(
                    child,
                    &g.source_record,
                    &g.source_path(),
                    &g.target_path(),
                    reference,
                    class,
                    plans,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;

        let linked_records = g
            .linked_records
            .iter()
            .map(|record| {
                linked::Prepared::compile(
                    record,
                    (&g.source_record, &g.source_path()),
                    &g.target_path(),
                    reference,
                    class,
                    plans,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let urls = urls::Prepared::compile(g, reference, plans)?;
        let mut routes = Vec::new();
        for plan in plans {
            let anchor = plan.object_selector(&g.anchor)?;
            if !anchor.is_singleton() && g.original_context.is_none() {
                return Err(invalid(
                    "anchored records require a singleton reference anchor",
                ));
            }
            let links = std::slice::from_ref(&g.identity_link);
            let identity = if let Some(field) = &g.identity_owner_field {
                NativeReferenceChain::compile_owner_field(plan, &g.anchor, links, field)?
            } else {
                NativeReferenceChain::compile(plan, &g.anchor, links)?
            };
            let mut protected = identity.source_condition_fields();
            let context = if let Some(context) = &g.original_context {
                if context.owner_link.owner != g.anchor {
                    return Err(invalid(
                        "original context link must select the collection owner",
                    ));
                }
                let source = NativeAnchorReference::compile(
                    plan,
                    &context.source_reference.binding,
                    &context.source_reference.source,
                    &context.source_owner,
                )?;
                let owner = NativeReferenceChain::compile_owner_field(
                    plan,
                    &context.source_owner,
                    std::slice::from_ref(&context.owner_link),
                    &context.owner_field,
                )?;
                protected.extend(owner.source_condition_fields());
                protected.push(context.source_reference.source.clone());
                protected.push(format!(
                    "{}.{}",
                    context.source_owner, context.owner_link.reference
                ));
                protected.push(format!("{}.{}", g.anchor, context.owner_field));
                if let Some((field, _)) = &context.owner_link.scope {
                    protected.push(format!("{}.{}", g.anchor, field));
                }
                Some(ContextOwner {
                    source,
                    owner,
                    suffix: format!("/{}", context.owner_field),
                })
            } else {
                None
            };
            let identity_path = format!(
                "{}.{}",
                g.identity_link.owner,
                g.identity_field()
                    .ok_or_else(|| invalid("identity field missing"))?
            );
            let eligibility = if !g.writes_to_anchor() {
                let reference_path = format!("{}.{}", g.anchor, g.identity_link.reference);
                protected.extend(plan.reference_insertion_conditions(
                    &g.identity_link.binding,
                    &reference_path,
                    &identity_path,
                )?);
                Some(plan.reference_insertion(
                    &g.identity_link.binding,
                    &reference_path,
                    &identity_path,
                )?)
            } else {
                None
            };
            let constructed_prefix = format!("{}.", g.target_path());
            protected.extend(
                children
                    .iter()
                    .flat_map(|child| &child.conditions)
                    .filter(|p| !p.starts_with(&constructed_prefix))
                    .cloned(),
            );
            protected.push(identity_path);
            protected.push(format!("{}.{}", g.anchor, g.identity_link.reference));
            if let Some((field, _)) = &g.identity_link.scope {
                protected.push(format!("{}.{}", g.identity_link.owner, field));
            }
            let target = g.target_path();
            if !plan.object_selector(&target)?.admits_array_leaf() {
                return Err(invalid("anchored record target must admit an object array"));
            }
            for f in &g.fields {
                let path = format!("{target}.{}", f.target);
                let admitted = if matches!(
                    f.source_encoding,
                    super::ObjectTextSourceEncoding::TextArray
                ) {
                    plan.occurrence_text_array(&path)
                } else {
                    plan.occurrence_scalar(&path, true)
                };
                if !admitted {
                    return Err(invalid(
                        "anchored record target requires current text with the declared cardinality",
                    ));
                }
            }
            integers::check_targets(g, plan)?;
            for rule in &g.enumerations {
                enumerations::check_target(rule, plan)?;
            }
            let mut origins = Vec::new();
            for (reference, scalar) in g
                .collection_reference
                .iter()
                .map(|r| (r, false))
                .chain(g.source_singleton.iter().map(|s| (&s.reference, true)))
            {
                let source = format!("{}.{}", g.target_owner(), reference.field);
                if !(if scalar {
                    plan.occurrence_scalar(&source, true)
                } else {
                    plan.occurrence_text_array(&source)
                }) {
                    return Err(invalid("anchored origin reference cardinality differs"));
                }
                let (conditions, origin) = plan.record_origin_insertion(
                    &reference.binding,
                    &source,
                    &target,
                    g.target_owner(),
                )?;
                protected.extend(conditions);
                origins.push(origin);
            }
            protected.extend(urls.conditions.iter().cloned());
            if protected
                .iter()
                .any(|p| writers.iter().any(|w| super::record_groups::overlaps(p, w)))
            {
                return Err(invalid(
                    "anchored records writer overlaps identity or applicability",
                ));
            }
            routes.push(Native {
                anchor,
                owner: plan.object_selector(g.target_owner())?,
                identity,
                context,
                eligibility,
                origins,
            });
        }
        Ok(Self {
            source,
            parent_presence,
            record_presence,
            fields,
            children,
            linked_records,
            urls,
            enumerations,
            routes,
        })
    }
    pub(super) fn project(
        &self,
        g: &AnchoredRecordGroup,
        route: (usize, &ValidationPlan),
        input: &RawDocument<'_>,
        original: &RawDocument<'_>,
        staged: &RawDocument<'_>,
    ) -> Result<(String, AnchoredRecordResult), Refusal> {
        let (route, plan) = route;
        let native = self.routes.get(route).ok_or(Refusal::Representation)?;
        let selected = self
            .source
            .select(input)
            .map_err(|_| Refusal::SourceValue)?;
        let [source] = selected.occurrences.as_slice() else {
            return Err(Refusal::SourceValue);
        };
        self.parent_presence
            .validate(source.value)
            .map_err(|_| Refusal::SourceValue)?;
        let source_pointer = format!("{}/{}", source.pointer, g.source_collection);
        let mut report = AnchoredRecordResult {
            group: g.id.clone(),
            source: source_pointer,
            target: None,
            identity: None,
            effect: RecordEffect::Absent,
            records: Vec::new(),
            unconverted_source_paths: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
        };
        let collection = source.value.get(&g.source_collection);
        let singleton = g
            .source_singleton
            .as_ref()
            .and_then(|s| source.value.get(&s.field));
        let linked = linked::Construction::new(g.linked_declarations(), plan, original, staged)?;
        if collection.is_none() && singleton.is_none() {
            native.refuse_source_less_target(g, original)?;
            let candidate = edit::render_at(staged.root(), &[])
                .map_err(|_| Refusal::ContextShape)?
                .ok_or(Refusal::OutputLimit)?;
            return Ok((candidate, report));
        }
        let items = collection
            .map(|v| v.items().ok_or(Refusal::SourceValue))
            .transpose()?;
        if singleton.is_some_and(|v| v.kind() != Kind::Object) {
            return Err(Refusal::SourceValue);
        }
        if items.as_ref().map_or(0, |items| items.len()) + usize::from(singleton.is_some()) > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let id = source
            .value
            .get(&g.source_identity)
            .and_then(|v| v.string())
            .filter(|s| !s.trim().is_empty())
            .ok_or(Refusal::SourceContextIdentity)?;
        let anchor = native.select_anchor(original)?;
        let resolved = native
            .identity
            .resolve_optional(original, &anchor)
            .map_err(|_| Refusal::SourceContextIdentity)?
            .ok_or(Refusal::SourceContextIdentity)?;
        if resolved.value.and_then(|v| v.string()) != Some(id) {
            return Err(Refusal::SourceContextIdentity);
        }
        let owner_pointer = if g.writes_to_anchor() {
            &anchor
        } else {
            let suffix = format!("/{}", g.identity_field().ok_or(Refusal::Representation)?);
            resolved
                .pointer
                .strip_suffix(&suffix)
                .ok_or(Refusal::Association)?
        };
        let owners = native
            .owner
            .select(original)
            .map_err(|_| Refusal::Association)?;
        if !owners
            .occurrences
            .iter()
            .any(|o| o.pointer == owner_pointer)
        {
            return Err(Refusal::Association);
        }
        let origin_sources = g
            .collection_reference
            .iter()
            .map(|_| collection.is_some())
            .chain(g.source_singleton.iter().map(|_| singleton.is_some()));
        for (origin, present) in native.origins.iter().zip(origin_sources) {
            if present && !origin.allows(original, owner_pointer, owner_pointer) {
                return Err(Refusal::Association);
            }
        }
        let owner = resolve_pointer(staged.root(), owner_pointer).ok_or(Refusal::ContextShape)?;
        let target = format!(
            "{}/{}",
            owner_pointer,
            g.target_collection.replace('.', "/")
        );
        let mut budget = BUDGET;
        charge(
            &mut budget,
            target.len() + resolved.pointer.len() + report.source.len() + report.group.len(),
        )?;
        let mut construction = children::Construction::new(linked);
        let mut url_pool = urls::Pool::new(staged.root());
        let mut output = String::from("[");
        charge(&mut budget, 2)?;
        let singleton_pointer = g
            .source_singleton
            .as_ref()
            .map(|s| format!("{}/{}", source.pointer, s.field));
        let records = singleton
            .into_iter()
            .map(|value| (value, singleton_pointer.clone()))
            .chain(
                items
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .map(|(index, value)| (value, Some(format!("{}/{index}", report.source)))),
            );
        for (index, (record, source_pointer)) in records.enumerate() {
            construction.remaining_records = construction
                .remaining_records
                .checked_sub(1)
                .ok_or(Refusal::OutputLimit)?;

            if record.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            self.record_presence
                .validate(record)
                .map_err(|_| Refusal::SourceValue)?;
            let mut values = Map::new();
            let mut fields = Vec::new();
            let sp = source_pointer.ok_or(Refusal::Representation)?;
            let tp = format!("{target}/{index}");
            charge(&mut budget, sp.len() + tp.len() + 64)?;
            self.fields.build(
                g,
                record,
                (&sp, &tp),
                (&mut values, &mut fields),
                &mut budget,
            )?;
            for rule in &g.integers {
                integers::build(
                    rule,
                    record,
                    (&sp, &tp),
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            for (rule, prepared) in g.enumerations.iter().zip(&self.enumerations) {
                prepared.build(
                    g,
                    rule,
                    record,
                    (&sp, &tp),
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            for (i, rule) in g.urls.iter().enumerate() {
                url_pool.add(
                    rule,
                    i,
                    record,
                    (&sp, &tp),
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            for (child, prepared) in g.children.iter().zip(&self.children) {
                prepared.build(
                    child,
                    record,
                    (&sp, &tp),
                    (&mut values, &mut fields),
                    &mut construction,
                    &mut budget,
                )?;
            }
            for (linked, prepared) in g.linked_records.iter().zip(&self.linked_records) {
                prepared.build(
                    linked,
                    record,
                    (&sp, &tp),
                    &mut fields,
                    &mut construction,
                    &mut budget,
                )?;
            }
            report
                .unconverted_source_paths
                .append(&mut construction.unconverted);
            fields::unconverted(
                g,
                record,
                "",
                &sp,
                &mut report.unconverted_source_paths,
                &mut budget,
            )?;
            let encoded =
                super::reference_value_groups::bounded_json(&Value::Object(values), budget)?;
            charge(&mut budget, encoded.len() + 1)?;
            if index != 0 {
                output.push(',');
            }
            output.push_str(&encoded);
            report.records.push(RecordPairGroup {
                source: sp,
                target: tp,
                fields,
            });
        }
        output.push(']');
        let mut outputs = vec![(g.target_collection.as_str(), Some(output))];
        if let Some(reference) = &g.collection_reference {
            let value = if collection.is_some() {
                let first = usize::from(singleton.is_some());
                let mut pointers = Vec::new();
                for index in first..report.records.len() {
                    charge(&mut budget, target.len() + 32)?;
                    pointers.push(Value::String(format!("{target}/{index}")));
                }
                Some(super::reference_value_groups::bounded_json(
                    &Value::Array(pointers),
                    budget,
                )?)
            } else {
                None
            };
            if value.is_some() {
                charge(
                    &mut budget,
                    report.source.len() + owner_pointer.len() + reference.field.len() + 64,
                )?;
                report.references.push(RecordPair {
                    source: report.source.clone(),
                    target: format!("{}/{}", owner_pointer, reference.field.replace('.', "/")),
                });
            }
            outputs.push((&reference.field, value));
        }
        if let Some(single) = &g.source_singleton {
            let value = if singleton.is_some() {
                Some(
                    serde_json::to_string(&format!("{target}/0"))
                        .map_err(|_| Refusal::OutputLimit)?,
                )
            } else {
                None
            };
            if value.is_some() {
                charge(
                    &mut budget,
                    source.pointer.len()
                        + single.field.len()
                        + owner_pointer.len()
                        + single.reference.field.len()
                        + 64,
                )?;
                report.references.push(RecordPair {
                    source: singleton_pointer.ok_or(Refusal::Representation)?,
                    target: format!(
                        "{}/{}",
                        owner_pointer,
                        single.reference.field.replace('.', "/")
                    ),
                });
            }
            outputs.push((&single.reference.field, value));
        }
        let mut changes = Vec::new();
        for (index, (path, value)) in outputs.iter().enumerate() {
            let observed = observe(owner, &path.split('.').collect::<Vec<_>>());
            let Some(value) = value else {
                match observed.observation.state {
                    ObservationState::Absent => continue,
                    ObservationState::Present => return Err(Refusal::TargetWithoutSource),
                    _ => return Err(Refusal::ContextShape),
                }
            };
            if index != 0 {
                charge(&mut budget, path.len() + value.len())?;
            }
            let generated =
                RawDocument::parse(value.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            match observed.observation.state {
                ObservationState::Absent => {
                    let mut typed =
                        super::object_integer::typed_owner(staged.root(), owner_pointer)
                            .map_err(|_| Refusal::ContextShape)?;
                    typed.extend(path.split('.').map(Segment::Key));
                    changes.push((generated, typed));
                }
                ObservationState::Present
                    if observed
                        .node
                        .is_some_and(|n| n.same_value(generated.root())) => {}
                ObservationState::Present => return Err(Refusal::TargetConflict),
                _ => return Err(Refusal::ContextShape),
            }
        }
        report.effect =
            if changes.is_empty() && !url_pool.changed() && !construction.linked.changed() {
                RecordEffect::AlreadyEqual
            } else {
                RecordEffect::Created
            };
        let edits = changes
            .iter()
            .map(|(doc, path)| LocatedEdit {
                value: doc.root(),
                target: path,
            })
            .collect::<Vec<_>>();
        report.target = Some(target);
        report.identity = Some(resolved.pointer);
        let candidate = edit::render_at(staged.root(), &edits)
            .map_err(|_| Refusal::ContextShape)?
            .ok_or(Refusal::OutputLimit)?;
        let candidate = url_pool.publish(candidate)?;
        self.urls.validate(route, &url_pool, &candidate)?;
        let candidate = construction.linked.publish(plan, candidate)?;
        construction.validate(route, &candidate)?;
        report
            .references
            .append(&mut construction.linked.references);
        report.source_advisories = construction.source_advisories;
        Ok((candidate, report))
    }
}
fn charge(remaining: &mut usize, amount: usize) -> Result<(), Refusal> {
    *remaining = remaining.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordEffect {
    Absent,
    Created,
    AlreadyEqual,
}
#[derive(Debug, Serialize)]
pub struct RecordPair {
    pub source: String,
    pub target: String,
}
#[derive(Debug, Serialize)]
pub struct RecordPairGroup {
    pub source: String,
    pub target: String,
    pub fields: Vec<RecordPair>,
}
#[derive(Debug, Serialize)]
pub struct AnchoredRecordResult {
    pub group: String,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    pub effect: RecordEffect,
    pub records: Vec<RecordPairGroup>,
    pub unconverted_source_paths: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<RecordPair>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_advisories: Vec<SourceAdvisory>,
}
pub(crate) fn descriptions(
    groups: &[AnchoredRecordGroup],
    source: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    let mut result = BTreeMap::new();
    for g in groups {
        for source_path in g.source_paths() {
            let field = source_path
                .rsplit('.')
                .next()
                .ok_or_else(|| invalid("missing collection field"))?;
            let meaning = source["objects"][&g.source_object]["attributes"][field]["description"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| invalid("anchored collection source meaning missing"))?;
            result.insert(source_path.clone(), meaning.into());
            for member in g.source_members() {
                let meaning = fields::attribute(source, &g.source_record, member)?["description"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| invalid("anchored record source meaning missing"))?;
                result.insert(format!("{source_path}.{member}"), meaning.into());
            }
            linked::descriptions(
                &g.linked_records,
                &g.source_record,
                &source_path,
                source,
                &mut result,
            )?;
            children::descriptions(
                &g.children,
                &g.source_record,
                &source_path,
                source,
                &mut result,
            )?;
        }
    }
    Ok(result)
}

#[cfg(test)]
#[path = "anchored_records/linked_tests.rs"]
mod linked_tests;
