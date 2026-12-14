//! Typed descendants of a constructed record, never joins between owner occurrences.
use super::*;
use crate::{conversion::RecordTimestamp, raw_document::RawNode, validation::LinkedRecordValue};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredChildCollection {
    pub source_collection: String,
    pub source_record: String,
    pub target_collection: String,
    /// A direct scalar source object is retained as one scalar native object.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scalar: bool,
    pub fields: Vec<RecordField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub booleans: Vec<AnchoredLinkedBoolean>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timestamps: Vec<RecordTimestamp>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub empty_objects: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub integers: Vec<AnchoredRecordInteger>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enumerations: Vec<AnchoredLinkedEnumeration>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<AnchoredRecordUrl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<AnchoredChildCollection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked_records: Vec<AnchoredLinkedRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_singleton: Option<AnchoredRecordSingleton>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_reference: Option<AnchoredRecordReference>,
}
impl AnchoredChildCollection {
    pub(crate) fn source_fields(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_collection.as_str())
            .chain(self.source_singleton.iter().map(|s| s.field.as_str()))
    }
    pub(super) fn targets(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.target_collection.as_str())
            .chain(self.collection_reference.iter().map(|r| r.field.as_str()))
            .chain(
                self.source_singleton
                    .iter()
                    .map(|s| s.reference.field.as_str()),
            )
    }

    fn native_value<'a>(
        &self,
        members: &'a [(&'a str, LinkedRecordValue<'a>)],
    ) -> LinkedRecordValue<'a> {
        if self.scalar {
            LinkedRecordValue::ObjectScalar(members)
        } else {
            LinkedRecordValue::ObjectArray(members)
        }
    }

    pub(super) fn uses_urls(&self) -> bool {
        !self.urls.is_empty() || self.children.iter().any(Self::uses_urls)
    }

    pub(super) fn linked_declarations<'a>(&'a self, output: &mut Vec<&'a AnchoredLinkedRecord>) {
        for record in &self.linked_records {
            record.descendants(output);
        }
        for child in &self.children {
            child.linked_declarations(output);
        }
    }
    fn members(&self) -> Vec<&str> {
        self.fields
            .iter()
            .map(|f| f.source.as_str())
            .chain(self.integers.iter().map(|i| i.source.as_str()))
            .chain(self.booleans.iter().map(|flag| flag.source.as_str()))
            .chain(self.timestamps.iter().flat_map(RecordTimestamp::sources))
            .chain(
                self.enumerations
                    .iter()
                    .flat_map(|rule| [rule.source.as_str(), rule.source_label.as_str()]),
            )
            .chain(self.urls.iter().map(|rule| rule.source.as_str()))
            .chain(self.children.iter().flat_map(Self::source_fields))
            .chain(self.linked_records.iter().map(|r| r.source.as_str()))
            .collect()
    }
}
fn insert_target<'a>(targets: &mut BTreeSet<&'a String>, field: &'a String) -> bool {
    !targets
        .iter()
        .any(|existing| super::super::record_groups::overlaps(existing, field))
        && targets.insert(field)
}

pub(super) fn check<'a>(
    groups: &'a [AnchoredChildCollection],
    sources: &mut BTreeSet<&'a String>,
    targets: &mut BTreeSet<&'a String>,
    depth: usize,
    remaining: &mut usize,
) -> Result<(), Error> {
    check_collections(groups, sources, targets, depth, remaining, false)
}

pub(super) fn check_fresh(groups: &[AnchoredChildCollection]) -> Result<(), Error> {
    check_collections(
        groups,
        &mut BTreeSet::new(),
        &mut BTreeSet::new(),
        1,
        &mut 24,
        true,
    )
}

fn check_collections<'a>(
    groups: &'a [AnchoredChildCollection],
    sources: &mut BTreeSet<&'a String>,
    targets: &mut BTreeSet<&'a String>,
    depth: usize,
    remaining: &mut usize,
    allow_nested_source: bool,
) -> Result<(), Error> {
    if !groups.is_empty() && depth > 4 {
        return Err(invalid("child record depth exceeds four"));
    }
    let member_path: fn(&str) -> bool = if allow_nested_source { path } else { name };
    let member_limit = if allow_nested_source { 256 } else { 32 };
    for g in groups {
        *remaining = remaining
            .checked_sub(1)
            .ok_or_else(|| invalid("child declarations exceed the bounded limit"))?;
        let nested = allow_nested_source
            && g.source_singleton.is_none()
            && g.collection_reference.is_none()
            && path(&g.source_collection);
        if !(name(&g.source_collection) || nested)
            || !name(&g.source_record)
            || !path(&g.target_collection)
            || !sources.insert(&g.source_collection)
            || !insert_target(targets, &g.target_collection)
            || g.scalar && (g.source_singleton.is_some() || g.collection_reference.is_some())
            || g.fields.len()
                + g.booleans.len()
                + g.timestamps.len() * 2
                + g.integers.len() * 2
                + g.enumerations.len() * 3
                + g.urls.len() * 2
                + g.children.len() * 3
                + g.linked_records.len()
                > member_limit
            || g.timestamps.len() > 8
            || (allow_nested_source
                && depth > 1
                && (g.source_singleton.is_some()
                    || g.collection_reference.is_some()
                    || !g.linked_records.is_empty()
                    || !g.timestamps.is_empty()
                    || !g.empty_objects.is_empty()
                    || !g.urls.is_empty()))
            || g.empty_objects.len() > 8
            || (!allow_nested_source && !g.empty_objects.is_empty())
            || (!allow_nested_source && !g.timestamps.is_empty())
            || g.fields.is_empty()
                && g.booleans.is_empty()
                && g.timestamps.is_empty()
                && g.integers.is_empty()
                && g.enumerations.is_empty()
                && g.urls.is_empty()
                && g.children.is_empty()
                && g.linked_records.is_empty()
        {
            return Err(invalid("invalid or overlapping child collection"));
        }
        if let Some(single) = &g.source_singleton
            && (!name(&single.field)
                || !sources.insert(&single.field)
                || g.collection_reference.is_none())
        {
            return Err(invalid(
                "child singleton needs distinct source forms and both origins",
            ));
        }
        for r in g
            .collection_reference
            .iter()
            .chain(g.source_singleton.iter().map(|s| &s.reference))
        {
            if !path(&r.field) || !name(&r.binding) || !insert_target(targets, &r.field) {
                return Err(invalid("child origins need distinct reference paths"));
            }
        }
        let mut fields = BTreeSet::new();
        let mut output = BTreeSet::new();
        for f in &g.fields {
            use super::super::ObjectTextSourceEncoding::{JsonValue, Text, TextArray};
            let typed_field = matches!(f.source_encoding, Text | TextArray)
                || (allow_nested_source
                    && matches!(
                        f.source_encoding,
                        JsonValue {
                            object_only: false,
                            ..
                        }
                    ));
            if !path(&f.source)
                || !member_path(&f.target)
                || !fields.insert(&f.source)
                || !output.insert(&f.target)
                || !typed_field
            {
                return Err(invalid(
                    "child record fields must be distinct typed members",
                ));
            }
        }
        for flag in &g.booleans {
            if !member_path(&flag.source)
                || !member_path(&flag.target)
                || !fields.insert(&flag.source)
                || !output.insert(&flag.target)
            {
                return Err(invalid("child booleans require distinct direct members"));
            }
        }
        for pair in &g.timestamps {
            for source in [&pair.source_field, &pair.source_datetime_field] {
                if !member_path(source) || !fields.insert(source) {
                    return Err(invalid(
                        "child timestamps need distinct scalar source members",
                    ));
                }
            }
            for target in [&pair.target_millis, &pair.target_datetime] {
                if !member_path(target) || !output.insert(target) {
                    return Err(invalid(
                        "child timestamps need distinct scalar target members",
                    ));
                }
            }
        }
        for rule in &g.enumerations {
            rule.check()?;
            if !name(&rule.source)
                || !name(&rule.source_label)
                || !fields.insert(&rule.source)
                || !fields.insert(&rule.source_label)
                || rule
                    .target_paths()
                    .any(|target| !path(target) || !output.insert(target))
            {
                return Err(invalid("child enumeration members overlap or differ"));
            }
        }
        super::urls::check(&g.urls, &mut fields, &mut output)?;
        integers::check_rules_with_paths(&g.integers, &mut fields, &mut output, member_path)?;
        check_collections(
            &g.children,
            &mut fields,
            &mut output,
            depth + 1,
            remaining,
            allow_nested_source,
        )?;
        linked::check(&g.linked_records, &mut fields, depth + 1, &mut {
            linked::MAX_DECLARATIONS
        })?;
        let mut inline_members = BTreeSet::new();
        for link in &g.linked_records {
            if let Some(reference) = &link.inline_reference {
                let member = reference.source.rsplit('.').next().ok_or_else(|| {
                    invalid("embedded inline reference must declare a direct member")
                })?;
                if link.source_array
                    || link.shared_source
                    || reference.replays_original()
                    || !name(member)
                    || !inline_members.insert(member)
                    || output
                        .iter()
                        .any(|path| super::super::record_groups::overlaps(path, member))
                {
                    return Err(invalid(
                        "embedded inline references require distinct fresh scalar members",
                    ));
                }
            }
        }
        for set in [&fields, &output] {
            for (i, p) in set.iter().enumerate() {
                if set
                    .iter()
                    .take(i)
                    .any(|other| super::super::record_groups::overlaps(p, other))
                {
                    return Err(invalid("child record members overlap"));
                }
            }
        }
    }
    Ok(())
}
struct Origins {
    list: Option<crate::validation::ReferenceInsertionPlan>,
    single: Option<crate::validation::ReferenceInsertionPlan>,
}
pub(super) struct Prepared {
    presence: super::super::source_presence::Plan,
    fields: fields::Prepared,
    enumerations: Vec<linked::enumerations::Prepared>,
    timestamps: Vec<fields::ScopedTimestamp>,
    children: Vec<Prepared>,
    linked_records: Vec<linked::Prepared>,
    origins: Vec<Origins>,
    pub(super) conditions: Vec<String>,
}
pub(super) struct Construction<'a, 'doc> {
    pub(super) remaining_records: usize,
    pub(super) unconverted: Vec<String>,
    pub(super) source_advisories: Vec<SourceAdvisory>,
    pub(super) linked: linked::Construction<'a, 'doc>,
    pending: Vec<OriginCheck<'a>>,
}
struct OriginCheck<'a> {
    prepared: &'a Prepared,
    single: bool,
    owner: String,
}
impl<'a, 'doc> Construction<'a, 'doc> {
    pub(super) fn new(linked: linked::Construction<'a, 'doc>) -> Self {
        Self {
            remaining_records: 4096,
            unconverted: Vec::new(),
            source_advisories: Vec::new(),
            linked,
            pending: Vec::new(),
        }
    }
    pub(super) fn validate(&self, route: usize, text: &str) -> Result<(), Refusal> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let candidate = RawDocument::parse(text.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        for request in &self.pending {
            let native = request
                .prepared
                .origins
                .get(route)
                .ok_or(Refusal::Representation)?;
            let plan = if request.single {
                &native.single
            } else {
                &native.list
            };
            if !plan
                .as_ref()
                .is_some_and(|plan| plan.allows(&candidate, &request.owner, &request.owner))
            {
                return Err(Refusal::Association);
            }
        }
        Ok(())
    }
}
type Selectors<'a> = &'a [(&'a str, Option<&'a str>)];

#[derive(Clone, Copy)]
enum TargetScope<'a> {
    Unconditional,
    FreshRoot(Selectors<'a>),
    // The fresh root has checked the entire native subtree with its selector.
    FreshDescendant(&'a str, Selectors<'a>),
}

impl TargetScope<'_> {
    fn covers_exact_json_value(self, plan: &ValidationPlan, parent: &str, target: &str) -> bool {
        if plan.covers_exact_json_value(target) {
            return true;
        }
        let (owner, selectors) = match self {
            Self::Unconditional => return false,
            Self::FreshRoot(selectors) => (parent, selectors),
            Self::FreshDescendant(owner, selectors) => (owner, selectors),
        };
        target
            .strip_prefix(owner)
            .and_then(|member| member.strip_prefix('.'))
            .is_some_and(|member| {
                plan.covers_exact_owner_subtree_json_value(owner, member, selectors)
            })
    }
}

fn check_fresh_members(
    child: &AnchoredChildCollection,
    owner: &str,
    selectors: Selectors<'_>,
    plan: &ValidationPlan,
) -> Result<(), Error> {
    let check = |member: &str, kind: LinkedRecordValue<'_>| {
        if plan.linked_record_value(
            owner,
            &child.target_collection,
            selectors,
            child.native_value(&[(member, kind)]),
        ) {
            Ok(())
        } else {
            Err(invalid(format!(
                "fresh child member {owner}.{}.{member} must admit the declared native value",
                child.target_collection
            )))
        }
    };
    check_fresh_child_values(child, &check)
}

fn check_fresh_child_values(
    child: &AnchoredChildCollection,
    check: &dyn Fn(&str, LinkedRecordValue<'_>) -> Result<(), Error>,
) -> Result<(), Error> {
    for field in &child.fields {
        let kind = match field.source_encoding {
            super::super::ObjectTextSourceEncoding::TextArray => LinkedRecordValue::TextArray,
            _ => LinkedRecordValue::Text,
        };
        check(&field.target, kind)?;
    }
    if !child.empty_objects.is_empty() {
        let empty = RawDocument::parse(b"{}")?;
        for destination in child.empty_objects.values() {
            check(destination, LinkedRecordValue::EmptyObject(empty.root()))?;
        }
    }
    for flag in &child.booleans {
        check(&flag.target, LinkedRecordValue::Boolean)?;
    }
    for rule in &child.integers {
        check(
            &rule.target,
            if rule.port_t {
                LinkedRecordValue::Port
            } else {
                LinkedRecordValue::Integer
            },
        )?;
        if let Some(decimal) = &rule.decimal {
            check(
                &decimal.target,
                LinkedRecordValue::IntegerDecimal {
                    max_bytes: decimal.max_bytes,
                },
            )?;
        }
    }
    for pair in &child.timestamps {
        check(&pair.target_millis, LinkedRecordValue::Integer)?;
        check(&pair.target_datetime, LinkedRecordValue::Text)?;
    }
    for rule in &child.enumerations {
        rule.check_targets_with(&[], &[], |member, _, kind| check(member, kind))?;
    }
    for nested in &child.children {
        check_fresh_child_values(nested, &|member, kind| {
            check(
                &nested.target_collection,
                nested.native_value(&[(member, kind)]),
            )
        })?;
    }
    Ok(())
}

impl Prepared {
    pub(super) fn compile(
        g: &AnchoredChildCollection,
        parent_record: &str,
        source_parent: &str,
        target_parent: &str,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        Self::compile_scoped(
            g,
            (parent_record, source_parent),
            target_parent,
            TargetScope::Unconditional,
            reference,
            class,
            plans,
        )
    }

    pub(super) fn compile_fresh(
        g: &AnchoredChildCollection,
        source: (&str, &str),
        target_parent: &str,
        selectors: Selectors<'_>,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        Self::compile_scoped(
            g,
            source,
            target_parent,
            TargetScope::FreshRoot(selectors),
            reference,
            class,
            plans,
        )
    }

    fn compile_scoped(
        g: &AnchoredChildCollection,
        (parent_record, source_parent): (&str, &str),
        target_parent: &str,
        scope: TargetScope<'_>,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        for (name, array) in std::iter::once((&g.source_collection, !g.scalar))
            .chain(g.source_singleton.iter().map(|s| (&s.field, false)))
        {
            let a = fields::attribute(reference, parent_record, name)?;
            if a["type"] != "object_t"
                || a["object_type"] != g.source_record
                || if array {
                    a["is_array"] != true
                } else {
                    !matches!(a.get("is_array"), None | Some(Value::Bool(false)))
                }
                || a.get("enum").is_some()
                || !matches!(
                    a["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "child collection source type, cardinality or presence differs",
                ));
            }
        }
        let mut empty_targets = BTreeSet::new();
        for (from, to) in &g.empty_objects {
            let attr = fields::attribute(reference, &g.source_record, from)?;
            let child = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("empty child source owner missing"))?;
            let object = &reference["objects"][child];
            let has_required = object["attributes"].as_object().is_none_or(|attrs| {
                attrs
                    .values()
                    .any(|value| value["requirement"] == "required")
            });
            if !path(from)
                || !path(to)
                || !empty_targets.insert(to)
                || attr["type"] != "object_t"
                || attr["is_array"] == true
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("optional" | "recommended")
                )
                || !object["constraints"].is_null()
                    && object["constraints"]
                        .as_object()
                        .is_none_or(|constraints| !constraints.is_empty())
                || has_required
                || !g
                    .fields
                    .iter()
                    .map(|field| (&field.source, &field.target))
                    .chain(
                        g.integers
                            .iter()
                            .map(|field| (&field.source, &field.target)),
                    )
                    .any(|(source, target)| {
                        source
                            .strip_prefix(from)
                            .is_some_and(|s| s.starts_with('.'))
                            && target.strip_prefix(to).is_some_and(|s| s.starts_with('.'))
                    })
            {
                return Err(invalid(
                    "empty child object requires an unconstrained optional scalar owner",
                ));
            }
        }
        let source = format!("{source_parent}.{}", g.source_collection);
        let target = format!("{target_parent}.{}", g.target_collection);
        for rule in &g.integers {
            let attribute = fields::attribute(reference, &g.source_record, &rule.source)?;
            integers::prepare_field(rule, attribute)?;
        }
        for rule in &g.urls {
            let attribute = fields::attribute(reference, &g.source_record, &rule.source)?;
            if attribute["type"] != "url_t"
                || !super::super::source_text::scalar(reference, attribute)
            {
                return Err(invalid("child URL requires a declared scalar url_t source"));
            }
        }
        let enumerations = g
            .enumerations
            .iter()
            .map(|rule| {
                linked::enumerations::Prepared::compile(
                    rule,
                    &reference["objects"][&g.source_record]["attributes"],
                )
            })
            .collect::<Result<_, _>>()?;
        let timestamps = g
            .timestamps
            .iter()
            .map(|pair| fields::ScopedTimestamp::compile(pair, reference, &g.source_record))
            .collect::<Result<Vec<_>, _>>()?;
        let flags = g
            .booleans
            .iter()
            .map(|flag| (flag.source.as_str(), fields::MemberEncoding::Boolean))
            .chain(
                g.integers
                    .iter()
                    .map(AnchoredRecordInteger::member_encoding),
            )
            .chain(g.timestamps.iter().flat_map(|pair| {
                [
                    (
                        pair.source_field.as_str(),
                        fields::MemberEncoding::Timestamp,
                    ),
                    (
                        pair.source_datetime_field.as_str(),
                        fields::MemberEncoding::Datetime,
                    ),
                ]
            }))
            .collect::<Vec<_>>();
        let fields = fields::Prepared::compile_members_and_scalars(
            &g.fields,
            &flags,
            &g.source_record,
            &source,
            (&g.members(), fields::PresenceCoverage::ProjectAll),
            reference,
            class,
        )?;
        let presence = super::super::source_presence::Plan::compile_with_record_domains(
            reference,
            &g.source_record,
        )?;
        let mut conditions = Vec::new();
        let mut origins = Vec::new();
        for plan in plans {
            for field in &g.fields {
                if matches!(
                    field.source_encoding,
                    super::super::ObjectTextSourceEncoding::JsonValue { .. }
                ) && !scope.covers_exact_json_value(
                    plan,
                    target_parent,
                    &format!("{target}.{}", field.target),
                ) {
                    return Err(invalid(format!(
                        "child JSON value at {target}.{} requires an exact native binding",
                        field.target,
                    )));
                }
            }
            if let TargetScope::FreshRoot(selectors) = scope {
                check_fresh_members(g, target_parent, selectors, plan)?;
            } else if matches!(scope, TargetScope::Unconditional) {
                let selected = plan.object_selector(&target)?;
                if if g.scalar {
                    !selected.is_scalar_leaf()
                } else {
                    !selected.is_array_leaf()
                } {
                    return Err(invalid(
                        "child target requires the declared native object shape",
                    ));
                }
                for f in &g.fields {
                    let path = format!("{target}.{}", f.target);
                    let admitted = if matches!(
                        f.source_encoding,
                        super::super::ObjectTextSourceEncoding::TextArray
                    ) {
                        plan.occurrence_text_array(&path)
                    } else {
                        plan.occurrence_scalar(&path, true)
                    };
                    if !admitted {
                        return Err(invalid("child target member domain or cardinality differs"));
                    }
                }
                for flag in &g.booleans {
                    if !plan.linked_record_value(
                        &target,
                        &flag.target,
                        &[],
                        LinkedRecordValue::Boolean,
                    ) {
                        return Err(invalid(
                            "child boolean requires a current scalar boolean target",
                        ));
                    }
                }
                integers::check_target_rules(&g.integers, &target, plan)?;
                for rule in &g.enumerations {
                    rule.check_targets(plan, &target, &[], &[])?;
                }
            }
            for rule in &g.urls {
                let reference = format!("{target}.{}", rule.reference);
                if !plan.object_selector("url")?.admits_array_leaf()
                    || !plan.occurrence_scalar("url.original", true)
                    || !plan.occurrence_scalar("url.ecspect.context.role", true)
                    || !plan.occurrence_scalar(&reference, true)
                {
                    return Err(invalid(
                        "child URL requires scalar references and an observed URL pool",
                    ));
                }
                plan.check_inline_text_construction(&rule.binding, &reference, "url.original")?;
            }
            let mut compile_origin = |r: &AnchoredRecordReference,
                                      single: bool|
             -> Result<
                crate::validation::ReferenceInsertionPlan,
                Error,
            > {
                let source = format!("{target_parent}.{}", r.field);
                let admitted = match scope {
                    TargetScope::FreshRoot(selectors) => plan.linked_record_value(
                        target_parent,
                        &r.field,
                        selectors,
                        if single {
                            LinkedRecordValue::Text
                        } else {
                            LinkedRecordValue::TextArray
                        },
                    ),
                    TargetScope::Unconditional if single => plan.occurrence_scalar(&source, true),
                    TargetScope::Unconditional => plan.occurrence_text_array(&source),
                    TargetScope::FreshDescendant(..) => {
                        return Err(invalid(
                            "nested fresh child cannot declare an origin reference",
                        ));
                    }
                };
                if !admitted {
                    return Err(invalid("child origin reference cardinality differs"));
                }
                let (guard, p) =
                    plan.constructed_record_origin(&r.binding, &source, &target, target_parent)?;
                conditions.extend(guard);
                Ok(p)
            };
            origins.push(Origins {
                list: g
                    .collection_reference
                    .as_ref()
                    .map(|r| compile_origin(r, false))
                    .transpose()?,
                single: g
                    .source_singleton
                    .as_ref()
                    .map(|s| compile_origin(&s.reference, true))
                    .transpose()?,
            });
        }
        let nested_scope = match scope {
            TargetScope::FreshRoot(selectors) => {
                TargetScope::FreshDescendant(target_parent, selectors)
            }
            _ => scope,
        };
        let children = g
            .children
            .iter()
            .map(|c| {
                Self::compile_scoped(
                    c,
                    (&g.source_record, &source),
                    &target,
                    nested_scope,
                    reference,
                    class,
                    plans,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        for child in &children {
            conditions.extend(child.conditions.iter().cloned());
        }
        let linked_records = g
            .linked_records
            .iter()
            .map(|record| {
                if let Some(inline) = &record.inline_reference
                    && !inline.member(&target).is_some_and(name)
                {
                    return Err(invalid(
                        "embedded inline reference must select a direct member of its owner",
                    ));
                }
                linked::Prepared::compile(
                    record,
                    (&g.source_record, &source),
                    &target,
                    reference,
                    class,
                    plans,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            presence,
            fields,
            enumerations,
            timestamps,
            children,
            linked_records,
            origins,
            conditions,
        })
    }
    pub(super) fn build<'a>(
        &'a self,
        g: &'a AnchoredChildCollection,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        state: &mut Construction<'a, '_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let value = fields::lookup(record, &g.source_collection)?;
        let (list, single) = if g.scalar {
            (None, value)
        } else {
            (
                value,
                g.source_singleton
                    .as_ref()
                    .and_then(|s| record.get(&s.field)),
            )
        };
        if list.is_none() && single.is_none() {
            return Ok(());
        }
        if single.is_some_and(|v| v.kind() != Kind::Object) {
            return Err(Refusal::SourceValue);
        }
        let items = list
            .map(|v| v.items().ok_or(Refusal::SourceValue))
            .transpose()?;
        let count = items.as_ref().map_or(0, |v| v.len()) + usize::from(single.is_some());
        state.remaining_records = state
            .remaining_records
            .checked_sub(count)
            .ok_or(Refusal::OutputLimit)?;
        let (sp, tp) = pointers;
        let (values, pairs) = output;
        charge(
            budget,
            sp.len() + tp.len() + g.source_collection.len() + g.target_collection.len() + 128,
        )?;
        let source = format!("{sp}/{}", g.source_collection.replace('.', "/"));
        let target = format!("{tp}/{}", g.target_collection.replace('.', "/"));
        let mut result = Vec::new();
        let members = g.members();
        let records = single.into_iter().map(|v| (None, v)).chain(
            items
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(i, v)| (Some(i), v)),
        );
        for (index, (source_index, value)) in records.enumerate() {
            if value.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            self.presence
                .validate(value)
                .map_err(|_| Refusal::SourceValue)?;
            let source_leaf = g
                .source_singleton
                .as_ref()
                .map_or(g.source_collection.len(), |s| {
                    s.field.len().max(g.source_collection.len())
                });
            charge(
                budget,
                (sp.len() + source_leaf + target.len() + 64) * 2 + 128,
            )?;
            let src = if g.scalar {
                source.clone()
            } else if let Some(i) = source_index {
                format!("{source}/{i}")
            } else {
                let field = &g
                    .source_singleton
                    .as_ref()
                    .ok_or(Refusal::Representation)?
                    .field;
                format!("{sp}/{field}")
            };
            let dst = if g.scalar {
                target.clone()
            } else {
                format!("{target}/{index}")
            };
            let mut child = Map::new();
            pairs.push(RecordPair {
                source: src.clone(),
                target: dst.clone(),
            });
            self.fields.build_fields(
                &g.fields,
                value,
                (&src, &dst),
                (&mut child, pairs),
                budget,
            )?;
            for flag in &g.booleans {
                fields::write_boolean(flag, value, (&src, &dst), (&mut child, pairs), budget)?;
            }
            for r in &g.integers {
                integers::build(r, value, (&src, &dst), (&mut child, pairs), budget)?;
            }
            for (pair, prepared) in g.timestamps.iter().zip(&self.timestamps) {
                prepared.write(pair, value, (&src, &dst), (&mut child, pairs), budget)?;
            }
            for (rule, prepared) in g.enumerations.iter().zip(&self.enumerations) {
                if let Some(code) =
                    prepared.build(rule, value, (&src, &dst), (&mut child, pairs), budget)?
                {
                    state
                        .source_advisories
                        .push(SourceAdvisory::enum_label_difference(
                            &g.source_record,
                            &rule.source,
                            &rule.source_label,
                            code,
                            &src,
                            budget,
                        )?);
                }
            }
            for (index, rule) in g.urls.iter().enumerate() {
                state.linked.build_url(
                    rule,
                    index,
                    value,
                    (&src, &dst),
                    (&mut child, pairs),
                    budget,
                )?;
            }
            for (c, p) in g.children.iter().zip(&self.children) {
                p.build(c, value, (&src, &dst), (&mut child, pairs), state, budget)?;
            }
            for (linked, prepared) in g.linked_records.iter().zip(&self.linked_records) {
                prepared.build_embedded(
                    linked,
                    value,
                    (&src, &dst),
                    (&mut child, pairs),
                    state,
                    budget,
                )?;
            }
            for (from, to) in g.empty_objects.iter().rev() {
                if let Some(object) = fields::lookup(value, from)? {
                    if object.kind() != Kind::Object {
                        return Err(Refusal::SourceValue);
                    }
                    if !child
                        .keys()
                        .any(|field| field.strip_prefix(to).is_some_and(|s| s.starts_with('.')))
                    {
                        child.insert(to.clone(), Value::Object(Map::new()));
                    }
                    linked::identity::add_pair(from, to, (&src, &dst), pairs, budget)?;
                }
            }
            fields::unconverted_members(&members, value, "", &src, &mut state.unconverted, budget)?;
            if child.keys().any(|path| path.contains('.')) {
                let encoded = super::fresh::encode(&child, None, budget)?;
                result.push(serde_json::from_str(&encoded).map_err(|_| Refusal::Representation)?);
            } else {
                result.push(Value::Object(child));
            }
        }
        if list.is_some() {
            charge(budget, source.len() + target.len() + 64)?;
            pairs.push(RecordPair {
                source: source.clone(),
                target: target.clone(),
            });
        }
        for (reference, singleton, present) in g
            .collection_reference
            .iter()
            .map(|r| (r, false, list.is_some()))
            .chain(
                g.source_singleton
                    .iter()
                    .map(|s| (&s.reference, true, single.is_some())),
            )
        {
            if !present {
                continue;
            }
            charge(
                budget,
                tp.len() * 2 + reference.field.len() + source.len() + 128,
            )?;
            let value = if singleton {
                charge(budget, target.len() + 32)?;
                Value::String(format!("{target}/0"))
            } else {
                let mut refs = Vec::new();
                for i in usize::from(single.is_some())..result.len() {
                    charge(budget, target.len() + 64)?;
                    refs.push(Value::String(format!("{target}/{i}")));
                }
                Value::Array(refs)
            };
            values.insert(reference.field.clone(), value);
            let origin = if singleton {
                format!(
                    "{sp}/{}",
                    g.source_singleton
                        .as_ref()
                        .ok_or(Refusal::Representation)?
                        .field
                )
            } else {
                source.clone()
            };
            pairs.push(RecordPair {
                source: origin,
                target: format!("{tp}/{}", reference.field.replace('.', "/")),
            });
            state.pending.push(OriginCheck {
                prepared: self,
                single: singleton,
                owner: tp.to_owned(),
            });
        }
        let value = if g.scalar {
            result.pop().ok_or(Refusal::Representation)?
        } else {
            Value::Array(result)
        };
        values.insert(g.target_collection.clone(), value);
        Ok(())
    }
}

pub(super) fn descriptions(
    groups: &[AnchoredChildCollection],
    parent: &str,
    source_path: &str,
    reference: &Value,
    result: &mut BTreeMap<String, String>,
) -> Result<(), Error> {
    for g in groups {
        for field in g.source_fields() {
            let path = format!("{source_path}.{field}");
            let meaning = fields::attribute(reference, parent, field)?["description"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| invalid("child collection meaning missing"))?;
            result.insert(path.clone(), meaning.into());
            for member in g.members() {
                linked::describe(
                    reference,
                    &g.source_record,
                    member,
                    format!("{path}.{member}"),
                    result,
                )?;
            }
            linked::descriptions(
                &g.linked_records,
                &g.source_record,
                &path,
                reference,
                result,
            )?;
            descriptions(&g.children, &g.source_record, &path, reference, result)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn admit(value: Value) -> Result<(), Error> {
        let groups: Vec<AnchoredChildCollection> = serde_json::from_value(value)?;
        check(
            &groups,
            &mut BTreeSet::new(),
            &mut BTreeSet::new(),
            1,
            &mut 16,
        )
    }
    #[test]
    fn child_declarations_bound_depth_members_and_origin_writers() -> Result<(), Error> {
        let value: Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/conversion/email-classification/children.json"
        ))?;
        admit(value.clone())?;
        for (pointer, replacement) in [
            ("/0/target_collection", json!("outside..records")),
            ("/0/source_collection", json!("outside.records")),
            ("/0/fields/0/target", json!("count")),
            ("/0/fields/0/source", json!("count")),
            ("/0/integers/0/decimal/target", json!("value")),
            ("/0/children/0/source_singleton/field", json!("occurrences")),
            ("/0/children/0/collection_reference", Value::Null),
            (
                "/0/children/0/collection_reference/field",
                json!("occurrences"),
            ),
            (
                "/0/children/0/collection_reference/field",
                json!("occurrence_ref"),
            ),
            (
                "/0/children/0/collection_reference/binding",
                json!("bad.binding"),
            ),
        ] {
            let mut bad = value.clone();
            *bad.pointer_mut(pointer)
                .ok_or_else(|| invalid("child test path"))? = replacement;
            assert!(admit(bad).is_err(), "{pointer}");
        }
        let mut nested = value[0]["children"][0].clone();
        for _ in 0..4 {
            let mut parent = value[0].clone();
            parent["children"] = json!([nested]);
            nested = parent;
        }
        assert!(admit(json!([nested])).is_err());
        let mut group: AnchoredChildCollection = serde_json::from_value(value[0].clone())?;
        group.children.clear();
        let mut targets = BTreeSet::new();
        let source_name = String::from("discovery_details");
        let mut sources = BTreeSet::from([&source_name]);
        assert!(check(&[group], &mut sources, &mut targets, 1, &mut 16).is_err());
        Ok(())
    }
}
