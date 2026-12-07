//! Source-owned collections. Never infer correspondence to existing occurrences.
use super::{
    Effect, Error, ObjectTextSourceEncoding, Refusal, SourceObjectSelector, invalid, object_text,
};
use crate::{
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{self, Edit},
    },
    raw_document::{Limits, RawDocument},
    validation::ValidationPlan,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
mod singletons;
pub(in crate::conversion) mod timestamps;
pub use singletons::RecordSingleton;
pub use timestamps::RecordTimestamp;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordField {
    pub source: String,
    pub target: String,
    #[serde(default, skip_serializing_if = "ObjectTextSourceEncoding::is_text")]
    pub source_encoding: ObjectTextSourceEncoding,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordPartition {
    pub source_path: String,
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_tag: Option<String>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordParent {
    pub target_owner: String,
    pub discriminator: String,
    pub references: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub singletons: Vec<RecordSingleton>,
}
/// Owns complete output collections and their references. Existing collections
/// must equal the source-derived result; enrichment uses explicit associations.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordGroup {
    pub id: String,
    pub meaning: String,
    pub source_object: String,
    pub target_owner: String,
    pub target_discriminator: String,
    pub fields: Vec<RecordField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timestamps: Vec<RecordTimestamp>,
    pub partitions: Vec<RecordPartition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<RecordParent>,
}
fn name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn path(s: &str) -> bool {
    s.len() <= 1024 && s.split('.').count() <= 32 && s.split('.').all(name)
}
pub(super) fn overlaps(a: &str, b: &str) -> bool {
    a == b
        || a.strip_prefix(b).is_some_and(|v| v.starts_with('.'))
        || b.strip_prefix(a).is_some_and(|v| v.starts_with('.'))
}
fn bounded_text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 4096 && !s.chars().any(char::is_control)
}
impl RecordGroup {
    pub fn owned_paths(&self) -> Vec<&str> {
        std::iter::once(self.target_owner.as_str())
            .chain(self.parent.iter().map(|p| p.target_owner.as_str()))
            .chain(
                self.parent
                    .iter()
                    .flat_map(|p| p.singletons.iter().map(|c| c.target_owner.as_str())),
            )
            .chain(
                self.partitions
                    .iter()
                    .filter_map(|p| p.event_reference.as_deref()),
            )
            .collect()
    }
    pub fn source_paths(&self) -> Vec<String> {
        let mut result = Vec::new();
        for p in &self.partitions {
            result.extend(
                self.fields
                    .iter()
                    .map(|f| format!("{}.{}", p.source_path, f.source)),
            );
            result.extend(
                self.timestamps
                    .iter()
                    .flat_map(|t| t.sources())
                    .map(|f| format!("{}.{}", p.source_path, f)),
            );
            if p.parent_tag.is_some()
                && let Some(parent) = &self.parent
            {
                let source_parent = p.source_path.split('.').next().unwrap_or_default();
                for child in &parent.singletons {
                    result.extend(
                        child
                            .source_fields()
                            .map(|f| format!("{source_parent}.{}.{f}", child.source_field)),
                    );
                }
            }
        }
        result
    }
    pub(super) fn check(&self) -> Result<(), Error> {
        if !name(&self.id)
            || !name(&self.source_object)
            || !bounded_text(&self.meaning)
            || !path(&self.target_owner)
            || !name(&self.target_discriminator)
            || self.fields.is_empty()
            || self.timestamps.len() > 8
            || self
                .fields
                .len()
                .saturating_add(self.timestamps.len().saturating_mul(2))
                > 32
            || self.partitions.is_empty()
            || self.partitions.len() > 16
        {
            return Err(invalid("invalid source-owned group or bounds"));
        }
        let mut sources = BTreeSet::new();
        let mut targets = BTreeSet::from([self.target_discriminator.as_str()]);
        for f in &self.fields {
            if !name(&f.source)
                || !name(&f.target)
                || !f.source_encoding.valid()
                || matches!(
                    f.source_encoding,
                    ObjectTextSourceEncoding::JsonValue { .. }
                        | ObjectTextSourceEncoding::TextArray
                )
                || !sources.insert(f.source.as_str())
                || !targets.insert(&f.target)
            {
                return Err(invalid("invalid or duplicate source-owned field"));
            }
        }
        for pair in &self.timestamps {
            for field in pair.sources() {
                if !name(field) || !sources.insert(field) {
                    return Err(invalid(
                        "invalid or duplicate source-owned timestamp source",
                    ));
                }
            }
            for field in pair.targets() {
                if !name(field) || !targets.insert(field) {
                    return Err(invalid(
                        "invalid or duplicate source-owned timestamp target",
                    ));
                }
            }
        }
        if let Some(p) = &self.parent
            && (!path(&p.target_owner)
                || !name(&p.discriminator)
                || !name(&p.references)
                || p.discriminator == p.references)
        {
            return Err(invalid("invalid source-owned parent"));
        }
        if let Some(parent) = &self.parent {
            if parent.singletons.len() > 4 {
                return Err(invalid("owned singleton count exceeds four"));
            }
            let mut sources = BTreeSet::new();
            let mut references =
                BTreeSet::from([parent.discriminator.as_str(), parent.references.as_str()]);
            for child in &parent.singletons {
                child.check()?;
                if !sources.insert(&child.source_field) || !references.insert(&child.reference) {
                    return Err(invalid(
                        "overlapping owned singleton source or parent reference",
                    ));
                }
                if self
                    .partitions
                    .iter()
                    .filter(|p| p.parent_tag.is_some())
                    .any(|p| p.source_path.rsplit('.').next() == Some(child.source_field.as_str()))
                {
                    return Err(invalid("singleton source overlaps record collection"));
                }
            }
        }
        let mut paths: Vec<&str> = Vec::new();
        let mut tags = BTreeSet::new();
        let mut parents = BTreeSet::new();
        for p in &self.partitions {
            if !path(&p.source_path)
                || p.event_reference
                    .as_deref()
                    .is_some_and(|reference| !path(reference))
                || !bounded_text(&p.tag)
                || !tags.insert(&p.tag)
                || paths.iter().any(|s| overlaps(s, &p.source_path))
                || match &p.parent_tag {
                    Some(tag) => {
                        self.parent.is_none()
                            || p.event_reference.is_none()
                            || p.source_path.split('.').count() != 2
                            || !bounded_text(tag)
                            || !parents.insert(tag)
                    }
                    None => p.source_path.split('.').count() != 1,
                }
            {
                return Err(invalid(
                    "invalid, overlapping or ambiguous source-owned partition",
                ));
            }
            paths.push(&p.source_path);
        }
        if self.parent.is_some() && parents.is_empty() {
            return Err(invalid("unused source-owned parent"));
        }
        let mut owned: Vec<&str> = Vec::new();
        for p in self.owned_paths() {
            if owned.iter().any(|prior| overlaps(prior, p)) {
                return Err(invalid("overlapping source-owned targets"));
            }
            owned.push(p);
        }
        Ok(())
    }
}
struct Partition {
    fields: Vec<object_text::Prepared>,
    timestamps: Vec<timestamps::Prepared>,
    selector: SourceObjectSelector,
    singletons: Vec<singletons::Prepared>,
}
pub(super) struct Prepared {
    partitions: Vec<Partition>,
}
fn array_target(plan: &ValidationPlan, owner: &str) -> Result<(), Error> {
    let selector = plan.object_selector(owner)?;
    if selector.ancestor_count() != 0 {
        return Err(invalid(
            "source-owned target cannot have declared object ancestors",
        ));
    }
    // Compile-time shape probe uses only an empty generated array; never data.
    let mut probe = Value::Array(Vec::new());
    for name in owner.split('.').rev() {
        probe = Value::Object(Map::from_iter([(name.into(), probe)]));
    }
    let bytes = serde_json::to_vec(&probe)?;
    selector.select(&RawDocument::parse(&bytes)?)?;
    Ok(())
}
fn discriminator(plan: &ValidationPlan, field: &str) -> Result<(), Error> {
    // Global scalar admission forbids array ancestors. These constants live on
    // occurrences, like ObjectText target scopes. Prove current text here; full
    // publication validation still checks every enum, variant and relation.
    if !plan.occurrence_scalar(field, true) {
        return Err(invalid(
            "source-owned discriminator requires current unconditional scalar text",
        ));
    }
    Ok(())
}

impl Prepared {
    pub(super) fn compile(g: &RecordGroup, source: &Value, class: &str) -> Result<Self, Error> {
        let mut partitions = Vec::new();
        for p in &g.partitions {
            let path: Vec<_> = p.source_path.split('.').collect();
            let selector = SourceObjectSelector::from_reference(source, class, &path)?;
            if selector.object_type() != g.source_object {
                return Err(invalid("source-owned record vocabulary differs"));
            }
            let mut attrs = &source["classes"][class]["attributes"];
            for (index, key) in path.iter().enumerate() {
                let attr = &attrs[*key];
                let array = index + 1 == path.len();
                if (array && attr["is_array"] != true)
                    || (!array && !matches!(attr.get("is_array"), None | Some(Value::Bool(false))))
                {
                    return Err(invalid(
                        "source-owned records require arrays under scalar parents",
                    ));
                }
                let owner = attr["object_type"]
                    .as_str()
                    .ok_or_else(|| invalid("missing source-owned object"))?;
                attrs = &source["objects"][owner]["attributes"];
            }
            let fields = g
                .fields
                .iter()
                .map(|f| {
                    object_text::Prepared::compile_field(
                        &path,
                        &g.source_object,
                        &f.source,
                        f.source_encoding,
                        source,
                        class,
                    )
                })
                .collect::<Result<_, _>>()?;
            let timestamps = g
                .timestamps
                .iter()
                .map(|pair| timestamps::Prepared::compile(pair, source, &g.source_object))
                .collect::<Result<_, _>>()?;
            partitions.push(Partition {
                fields,
                timestamps,
                selector,
                singletons: Vec::new(),
            });
        }
        Ok(Self { partitions })
    }
    pub(super) fn prepare_singletons(
        &mut self,
        g: &RecordGroup,
        source: &Value,
        class: &str,
        catalogue: &crate::catalogue::Catalogue,
        ecs: &crate::ecs::EcsReference,
    ) -> Result<(), Error> {
        if let Some(parent) = &g.parent {
            for (part, prepared) in g.partitions.iter().zip(&mut self.partitions) {
                if part.parent_tag.is_some() {
                    let source_parent = part
                        .source_path
                        .split('.')
                        .next()
                        .ok_or_else(|| invalid("source parent missing"))?;
                    prepared.singletons = parent
                        .singletons
                        .iter()
                        .map(|c| {
                            singletons::Prepared::compile(
                                c,
                                source_parent,
                                source,
                                class,
                                catalogue,
                                ecs,
                            )
                        })
                        .collect::<Result<_, _>>()?;
                }
            }
        }
        Ok(())
    }
    pub(super) fn check_target(g: &RecordGroup, plan: &ValidationPlan) -> Result<(), Error> {
        array_target(plan, &g.target_owner)?;
        for f in &g.fields {
            if !plan.occurrence_scalar(&format!("{}.{}", g.target_owner, f.target), true) {
                return Err(invalid(
                    "source-owned output requires current unconditional scalar text",
                ));
            }
        }
        for pair in &g.timestamps {
            if !plan.occurrence_scalar(&format!("{}.{}", g.target_owner, pair.target_millis), false)
                || !plan.occurrence_scalar(
                    &format!("{}.{}", g.target_owner, pair.target_datetime),
                    true,
                )
            {
                return Err(invalid(
                    "source-owned timestamps require current scalar integer and text destinations",
                ));
            }
        }
        if let Some(p) = &g.parent {
            array_target(plan, &p.target_owner)?;
            for child in &p.singletons {
                singletons::Prepared::check_target(child, p, plan)?;
            }
            if !plan.occurrence_text_array(&format!("{}.{}", p.target_owner, p.references)) {
                return Err(invalid(
                    "source-owned parent requires current reference array",
                ));
            }
        }
        for part in &g.partitions {
            discriminator(
                plan,
                &format!("{}.{}", g.target_owner, g.target_discriminator),
            )?;
            if part.parent_tag.is_some() {
                let p = g
                    .parent
                    .as_ref()
                    .ok_or_else(|| invalid("missing source-owned parent"))?;
                discriminator(plan, &format!("{}.{}", p.target_owner, p.discriminator))?;
                let reference = part
                    .event_reference
                    .as_deref()
                    .ok_or_else(|| invalid("source-owned parent requires an event reference"))?;
                if !plan.singleton_scalar(reference, true) {
                    return Err(invalid(
                        "source-owned parent event reference requires scalar text",
                    ));
                }
            } else if part
                .event_reference
                .as_deref()
                .is_some_and(|reference| !plan.singleton_text_array(reference))
            {
                return Err(invalid(
                    "source-owned record event references require a text array under scalar ancestors",
                ));
            }
        }
        Ok(())
    }
}
#[derive(Debug, Serialize)]
pub struct RecordFieldResult {
    pub source_pointer: String,
    pub target_pointer: String,
    pub effect: Effect,
}
#[derive(Debug, Serialize)]
pub struct CreatedRecord {
    pub source_pointer: String,
    pub target_pointer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_pointer: Option<String>,
    pub fields: Vec<RecordFieldResult>,
}
#[derive(Debug, Serialize)]
pub struct CreatedParent {
    pub source_pointer: String,
    pub target_pointer: String,
    pub reference_pointer: String,
    pub effect: Effect,
}
#[derive(Debug, Serialize)]
pub struct RecordGroupResult {
    pub group_id: String,
    pub effect: Effect,
    pub records: Vec<CreatedRecord>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub singletons: Vec<CreatedRecord>,
    pub parents: Vec<CreatedParent>,
    pub targets: Vec<RecordTargetResult>,
    pub source_absent: Vec<String>,
    pub source_empty_collections: Vec<String>,
    pub unconverted_source_paths: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct RecordTargetResult {
    pub path: String,
    pub effect: Effect,
}
fn pointer(path: &str) -> String {
    format!("/{}", path.replace('.', "/"))
}
struct Built {
    outputs: Vec<(String, Option<Value>)>,
    report: RecordGroupResult,
}
impl Prepared {
    fn build(&self, g: &RecordGroup, source: &RawDocument<'_>) -> Result<Built, Refusal> {
        let mut records = Vec::new();
        let mut singleton_values: Vec<Vec<Value>> = g
            .parent
            .iter()
            .flat_map(|p| p.singletons.iter().map(|_| Vec::new()))
            .collect();
        let mut parents = Vec::new();
        let mut present = false;
        let mut parent_present = false;
        let mut outputs = Vec::new();
        let mut report = RecordGroupResult {
            group_id: g.id.clone(),
            effect: Effect::Absent,
            records: Vec::new(),
            singletons: Vec::new(),
            parents: Vec::new(),
            targets: Vec::new(),
            source_absent: Vec::new(),
            source_empty_collections: Vec::new(),
            unconverted_source_paths: Vec::new(),
        };
        let mut budget = 0usize;
        for (part, prepared) in g.partitions.iter().zip(&self.partitions) {
            for field in &prepared.fields {
                field
                    .validate(source.root())
                    .map_err(|_| Refusal::SourceValue)?;
            }
            let selected = prepared
                .selector
                .select(source)
                .map_err(|_| Refusal::SourceValue)?;
            report.source_absent.extend(selected.absent);
            report
                .source_empty_collections
                .extend(selected.empty_collections);
            let path: Vec<_> = part.source_path.split('.').collect();
            let observation = observe(source.root(), &path);
            if observation.observation.state == ObservationState::Absent {
                if let Some(reference) = &part.event_reference {
                    outputs.push((reference.clone(), None));
                }
                continue;
            }
            if observation.observation.state != ObservationState::Present {
                return Err(Refusal::SourceValue);
            }
            present = true;
            let parent_index = parents.len();
            let parent_pointer = g
                .parent
                .as_ref()
                .map(|p| format!("{}/{}", pointer(&p.target_owner), parent_index));
            let mut references = Vec::new();
            for occurrence in selected.occurrences {
                if records.len() >= 4096 {
                    return Err(Refusal::OutputLimit);
                }
                let target_pointer = format!("{}/{}", pointer(&g.target_owner), records.len());
                let reference_pointer = match (&part.parent_tag, &g.parent, &parent_pointer) {
                    (Some(_), Some(p), Some(ptr)) => {
                        Some(format!("{ptr}/{}/{}", p.references, references.len()))
                    }
                    _ => part
                        .event_reference
                        .as_deref()
                        .map(|reference| format!("{}/{}", pointer(reference), references.len())),
                };
                budget = budget.saturating_add(
                    occurrence.pointer.len()
                        + target_pointer.len()
                        + reference_pointer.as_ref().map_or(0, String::len),
                );
                let mut item = Map::from_iter([(
                    g.target_discriminator.clone(),
                    Value::String(part.tag.clone()),
                )]);
                budget = budget.saturating_add(g.target_discriminator.len() + part.tag.len());
                let mut fields = Vec::new();
                for f in &g.fields {
                    let value = occurrence.value.get(&f.source);
                    let mut effect = Effect::Absent;
                    if let Some(value) = value {
                        let text = match f.source_encoding {
                            ObjectTextSourceEncoding::JsonValue { .. }
                            | ObjectTextSourceEncoding::TextArray => {
                                return Err(Refusal::SourceValue);
                            }
                            ObjectTextSourceEncoding::Text => {
                                value.string().ok_or(Refusal::SourceValue)?.to_owned()
                            }
                            ObjectTextSourceEncoding::IntegerDecimal { max_bytes } => value
                                .number()
                                .and_then(|n| n.integer_text(max_bytes))
                                .ok_or(Refusal::SourceValue)?,
                        };
                        budget = budget.saturating_add(text.len() + f.target.len());
                        effect = if f.source_encoding.is_text() {
                            Effect::Copy
                        } else {
                            Effect::Map
                        };
                        item.insert(f.target.clone(), Value::String(text));
                    }
                    let source_pointer = format!("{}/{}", occurrence.pointer, f.source);
                    let target_field = format!("{target_pointer}/{}", f.target);
                    budget = budget.saturating_add(source_pointer.len() + target_field.len());
                    fields.push(RecordFieldResult {
                        source_pointer,
                        target_pointer: target_field,
                        effect,
                    });
                }
                for (pair, prepared) in g.timestamps.iter().zip(&prepared.timestamps) {
                    for ((source_field, target_field), value) in pair
                        .sources()
                        .into_iter()
                        .zip(pair.targets())
                        .zip(prepared.values(pair, occurrence.value)?)
                    {
                        let effect = if let Some(value) = value {
                            budget = budget.saturating_add(
                                value.as_str().map_or(20, str::len) + target_field.len(),
                            );
                            item.insert(target_field.to_owned(), value);
                            Effect::Copy
                        } else {
                            Effect::Absent
                        };
                        let source_pointer = format!("{}/{}", occurrence.pointer, source_field);
                        let target_pointer = format!("{target_pointer}/{target_field}");
                        budget = budget.saturating_add(source_pointer.len() + target_pointer.len());
                        fields.push(RecordFieldResult {
                            source_pointer,
                            target_pointer,
                            effect,
                        });
                    }
                }
                if let Some(members) = occurrence.value.members() {
                    for (key, _) in members {
                        if !g.fields.iter().any(|f| f.source == key)
                            && !g.timestamps.iter().any(|t| t.sources().contains(&key))
                        {
                            let extra = format!(
                                "{}/{}",
                                occurrence.pointer,
                                key.replace('~', "~0").replace('/', "~1")
                            );
                            budget = budget.saturating_add(extra.len());
                            report.unconverted_source_paths.push(extra);
                        }
                    }
                }
                if budget > Limits::default().max_bytes {
                    return Err(Refusal::OutputLimit);
                }
                if reference_pointer.is_some() {
                    references.push(Value::String(target_pointer.clone()));
                }
                records.push(Value::Object(item));
                report.records.push(CreatedRecord {
                    source_pointer: occurrence.pointer,
                    target_pointer,
                    reference_pointer,
                    fields,
                });
            }
            if let Some(tag) = &part.parent_tag {
                parent_present = true;
                let parent = g.parent.as_ref().ok_or(Refusal::Representation)?;
                let source_parent = source.root().get(path[0]).ok_or(Refusal::SourceValue)?;
                if let Some(members) = source_parent.members() {
                    for (key, _) in members {
                        if key != path[1]
                            && !parent.singletons.iter().any(|c| c.source_field == key)
                        {
                            let extra = format!(
                                "/{}/{}",
                                path[0],
                                key.replace('~', "~0").replace('/', "~1")
                            );
                            budget = budget.saturating_add(extra.len());
                            report.unconverted_source_paths.push(extra);
                        }
                    }
                }
                let parent_pointer = parent_pointer.ok_or(Refusal::Representation)?;
                let mut parent_value = Map::from_iter([
                    (parent.discriminator.clone(), Value::String(tag.clone())),
                    (parent.references.clone(), Value::Array(references)),
                ]);
                if prepared.singletons.len() != parent.singletons.len() {
                    return Err(Refusal::Representation);
                }
                for ((child, compiled), values) in parent
                    .singletons
                    .iter()
                    .zip(&prepared.singletons)
                    .zip(&mut singleton_values)
                {
                    if values.len() >= 4096 {
                        return Err(Refusal::OutputLimit);
                    }
                    let target = format!("{}/{}", pointer(&child.target_owner), values.len());
                    let reference = format!("{parent_pointer}/{}", child.reference);
                    if let Some(value) =
                        compiled.build(child, source, &target, reference, &mut report)?
                    {
                        budget = budget.saturating_add(
                            serde_json::to_vec(&value)
                                .map_err(|_| Refusal::Representation)?
                                .len(),
                        );
                        if budget > Limits::default().max_bytes {
                            return Err(Refusal::OutputLimit);
                        }
                        values.push(value);
                        parent_value.insert(child.reference.clone(), Value::String(target));
                    }
                }
                parents.push(Value::Object(parent_value));
                let source_pointer = pointer(path[0]);
                let event_reference = part
                    .event_reference
                    .as_deref()
                    .ok_or(Refusal::Representation)?;
                let reference_pointer = pointer(event_reference);
                budget = budget.saturating_add(
                    source_pointer.len() + parent_pointer.len() + reference_pointer.len(),
                );
                report.parents.push(CreatedParent {
                    source_pointer,
                    target_pointer: parent_pointer.clone(),
                    reference_pointer,
                    effect: Effect::Project,
                });
                outputs.push((
                    event_reference.to_owned(),
                    Some(Value::String(parent_pointer)),
                ));
            } else if let Some(reference) = &part.event_reference {
                outputs.push((reference.clone(), Some(Value::Array(references))));
            }
            if budget > Limits::default().max_bytes {
                return Err(Refusal::OutputLimit);
            }
        }
        outputs.push((
            g.target_owner.clone(),
            present.then_some(Value::Array(records)),
        ));
        if let Some(parent) = &g.parent {
            for (child, values) in parent.singletons.iter().zip(singleton_values) {
                outputs.push((
                    child.target_owner.clone(),
                    (!values.is_empty()).then_some(Value::Array(values)),
                ));
            }
            outputs.push((
                parent.target_owner.clone(),
                parent_present.then_some(Value::Array(parents)),
            ));
        }
        if serde_json::to_vec(&report)
            .map_err(|_| Refusal::Representation)?
            .len()
            > Limits::default().max_bytes
        {
            return Err(Refusal::OutputLimit);
        }
        Ok(Built { outputs, report })
    }
    pub(super) fn project(
        &self,
        group: &RecordGroup,
        source: &RawDocument<'_>,
        context: &RawDocument<'_>,
    ) -> Result<(String, RecordGroupResult), Refusal> {
        let mut built = self.build(group, source)?;
        // Generated values contain authored/copied strings and explicitly checked i64
        // epochs. Arbitrary input numbers never pass through serde_json::Value.
        let buffers = built
            .outputs
            .iter()
            .map(|(_, value)| value.as_ref().map(serde_json::to_vec).transpose())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::Representation)?;
        if buffers.iter().flatten().map(Vec::len).sum::<usize>() > Limits::default().max_bytes {
            return Err(Refusal::OutputLimit);
        }
        let documents = buffers
            .iter()
            .map(|b| b.as_ref().map(|b| RawDocument::parse(b)).transpose())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Refusal::OutputLimit)?;
        let paths: Vec<Vec<_>> = built
            .outputs
            .iter()
            .map(|(p, _)| p.split('.').collect())
            .collect();
        let mut edits = Vec::new();
        let mut record_replay = false;
        let mut singleton_replays = BTreeSet::new();
        let mut any_present = false;
        for (((path, _), parts), expected) in built.outputs.iter().zip(&paths).zip(&documents) {
            let current = observe(context.root(), parts);
            let effect = match (current.observation.state, current.node, expected) {
                (ObservationState::Absent, _, None) => Effect::Absent,
                (ObservationState::Absent, _, Some(expected)) => {
                    edits.push(Edit {
                        value: expected.root(),
                        source: &[],
                        target: parts,
                        create: true,
                        remove: false,
                    });
                    Effect::Project
                }
                (ObservationState::Present, Some(actual), Some(expected)) => {
                    if actual
                        .write_compact()
                        .map_err(|_| Refusal::Representation)?
                        != expected
                            .write_compact()
                            .map_err(|_| Refusal::Representation)?
                    {
                        return Err(Refusal::TargetConflict);
                    }
                    if group
                        .parent
                        .iter()
                        .flat_map(|p| &p.singletons)
                        .any(|c| &c.target_owner == path)
                    {
                        singleton_replays.insert(pointer(path));
                    }
                    if path == &group.target_owner {
                        record_replay = true;
                    }
                    if group
                        .parent
                        .as_ref()
                        .is_some_and(|p| &p.target_owner == path)
                    {
                        for parent in &mut built.report.parents {
                            parent.effect = Effect::AlreadyPresent;
                        }
                    }
                    Effect::AlreadyPresent
                }
                (ObservationState::Present, _, None) => return Err(Refusal::TargetWithoutSource),
                _ => return Err(Refusal::TargetConflict),
            };
            any_present |= expected.is_some();
            built.report.targets.push(RecordTargetResult {
                path: path.clone(),
                effect,
            });
        }
        for singleton in &mut built.report.singletons {
            if singleton_replays.iter().any(|p| {
                singleton
                    .target_pointer
                    .strip_prefix(p)
                    .is_some_and(|s| s.starts_with('/'))
            }) {
                for field in &mut singleton.fields {
                    if !matches!(field.effect, Effect::Absent) {
                        field.effect = Effect::AlreadyPresent;
                    }
                }
            }
        }
        if record_replay {
            for record in &mut built.report.records {
                for field in &mut record.fields {
                    if !matches!(field.effect, Effect::Absent) {
                        field.effect = Effect::AlreadyPresent;
                    }
                }
            }
        }
        built.report.effect = if !any_present {
            Effect::Absent
        } else if edits.is_empty() {
            Effect::AlreadyPresent
        } else {
            Effect::Project
        };
        let candidate = edit::render(context.root(), &edits)
            .map_err(|_| Refusal::OutputLimit)?
            .ok_or(Refusal::OutputLimit)?;
        Ok((candidate, built.report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn declaration() -> Value {
        json!({"id":"records","meaning":"Preserve source records without using value equality as identity.",
            "source_object":"record","target_owner":"ecspect.target.records","target_discriminator":"section",
            "fields":[{"source":"rdata","target":"data"},{"source":"ttl","target":"ttl_decimal","source_encoding":{"kind":"integer_decimal","max_bytes":32}}],
            "partitions":[{"source_path":"authority","tag":"authority","event_reference":"event.ecspect.authority_refs"}]})
    }
    fn reference() -> Value {
        json!({"classes":{"test":{"uid":4003,"attributes":{"authority":{"type":"object_t","object_type":"record","is_array":true,"requirement":"optional"}}}},
            "objects":{"record":{"attributes":{"rdata":{"type":"string_t","requirement":"required"},"ttl":{"type":"integer_t","requirement":"recommended"}}}}})
    }
    fn fixture() -> Result<(RecordGroup, Prepared), Error> {
        let group: RecordGroup = serde_json::from_value(declaration())?;
        group.check()?;
        let prepared = Prepared::compile(&group, &reference(), "test")?;
        Ok((group, prepared))
    }
    #[test]
    fn declaration_refuses_duplicate_fields_partitions_and_overlapping_owned_targets()
    -> Result<(), Error> {
        fixture()?;
        let mut cases = Vec::new();
        let mut d = declaration();
        d["fields"][1]["target"] = json!("data");
        cases.push(d);
        let mut d = declaration();
        d["fields"][1]["source"] = json!("rdata");
        cases.push(d);
        let mut d = declaration();
        d["target_discriminator"] = json!("data");
        cases.push(d);
        let mut d = declaration();
        d["partitions"][0]["event_reference"] = json!("ecspect.target.records.child");
        cases.push(d);
        let mut d = declaration();
        d["partitions"] = json!([d["partitions"][0].clone(), d["partitions"][0].clone()]);
        cases.push(d);
        let mut d = declaration();
        d["fields"][1]["source_encoding"]["max_bytes"] = json!(0);
        cases.push(d);
        let mut d = declaration();
        d["partitions"][0]["source_path"] = json!("parent.records");
        cases.push(d);
        for d in cases {
            assert!(serde_json::from_value::<RecordGroup>(d)?.check().is_err());
        }
        Ok(())
    }
    #[test]
    fn contract_rejects_competing_writers_and_duplicate_group_identities() -> Result<(), Error> {
        let spec = json!({"format_version":1,"id":"test","source":{"version":"1.9.0","nickel_sha256":super::super::SOURCE_SHA,"class":"test","class_uid":4003},
            "rules":[],"record_groups":[declaration()],"routes":[{"source_activities":[0,99],"target":{"kind":"record","definition":"records/unclassified"}}]});
        serde_json::from_value::<super::super::contract::Spec>(spec.clone())?.check()?;
        let mut duplicate = spec.clone();
        duplicate["record_groups"] = json!([declaration(), declaration()]);
        assert!(
            serde_json::from_value::<super::super::contract::Spec>(duplicate)?
                .check()
                .is_err()
        );
        for (source, target) in [
            ("source_name", "ecspect.target.records.data"),
            ("authority", "ecspect.target.other.name"),
        ] {
            let mut competing = spec.clone();
            competing["rules"] = json!([{"operation":"identity_string","source_field":source,"target_path":target,"target_object":"objects/native/other","meaning":"Copy an independent name."}]);
            assert!(
                serde_json::from_value::<super::super::contract::Spec>(competing)?
                    .check()
                    .is_err()
            );
        }
        Ok(())
    }
    #[test]
    fn compiled_source_rejects_wrong_cardinality_owner_encoding_or_missing_presence()
    -> Result<(), Error> {
        let (group, _) = fixture()?;
        for (pointer, value) in [
            ("/classes/test/attributes/authority/is_array", json!(false)),
            ("/objects/record/attributes/rdata/type", json!("integer_t")),
            ("/objects/record/attributes/rdata/requirement", Value::Null),
            ("/objects/record/attributes/ttl/type", json!("float_t")),
        ] {
            let mut source = reference();
            *source
                .pointer_mut(pointer)
                .ok_or_else(|| invalid("fixture member"))? = value;
            assert!(Prepared::compile(&group, &source, "test").is_err());
        }
        Ok(())
    }
    #[test]
    fn insertion_preserves_unrelated_exact_numbers_and_replay_and_refuses_conflicts()
    -> Result<(), Error> {
        let (g, p) = fixture()?;
        let source = RawDocument::parse(br#"{"class_uid":4003,"authority":[{"rdata":"same","ttl":-9223372036854775809},{"rdata":"same"}]}"#)?;
        let context = RawDocument::parse(br#"{"metric":18446744073709551617}"#)?;
        let (candidate, report) = p
            .project(&g, &source, &context)
            .map_err(|r| invalid(format!("{r:?}")))?;
        let doc = RawDocument::parse(candidate.as_bytes())?;
        assert_eq!(
            doc.root().get("metric").and_then(|v| v.number_token()),
            Some("18446744073709551617")
        );
        let records = doc
            .root()
            .get("ecspect")
            .and_then(|v| v.get("target"))
            .and_then(|v| v.get("records"))
            .ok_or_else(|| invalid("records"))?;
        assert_eq!(records.items().ok_or_else(|| invalid("array"))?.len(), 2);
        assert_eq!(
            records
                .at(0)
                .and_then(|v| v.get("ttl_decimal"))
                .and_then(|v| v.string()),
            Some("-9223372036854775809")
        );
        assert!(matches!(report.records[0].fields[1].effect, Effect::Map));
        let (same, report) = p
            .project(&g, &source, &doc)
            .map_err(|r| invalid(format!("{r:?}")))?;
        assert_eq!(same, candidate);
        assert!(matches!(report.effect, Effect::AlreadyPresent));
        assert!(matches!(
            report.records[0].fields[1].effect,
            Effect::AlreadyPresent
        ));
        for context in [
            r#"{"ecspect":{"target":{"records":[]}}}"#,
            r#"{"ecspect":{"target":null}}"#,
            r#"{"event":{"ecspect":{"authority_refs":["/elsewhere"]}}}"#,
        ] {
            assert!(matches!(
                p.project(&g, &source, &RawDocument::parse(context.as_bytes())?),
                Err(Refusal::TargetConflict)
            ));
        }
        Ok(())
    }
    #[test]
    fn absent_empty_and_null_are_distinct_and_output_is_bounded() -> Result<(), Error> {
        let (g, p) = fixture()?;
        let context = RawDocument::parse(b"{}")?;
        let absent = RawDocument::parse(br#"{"class_uid":4003}"#)?;
        assert_eq!(
            p.project(&g, &absent, &context)
                .map_err(|r| invalid(format!("{r:?}")))?
                .0,
            "{}"
        );
        let empty = RawDocument::parse(br#"{"class_uid":4003,"authority":[]}"#)?;
        let (out, report) = p
            .project(&g, &empty, &context)
            .map_err(|r| invalid(format!("{r:?}")))?;
        assert_eq!(
            serde_json::from_str::<Value>(&out)?,
            json!({"ecspect":{"target":{"records":[]}},"event":{"ecspect":{"authority_refs":[]}}})
        );
        assert_eq!(report.source_empty_collections, ["/authority"]);
        for raw in [
            br#"{"class_uid":4003,"authority":null}"#.as_slice(),
            br#"{"class_uid":4003,"authority":[{}]}"#,
            br#"{"class_uid":4003,"authority":[{"rdata":"a","ttl":1e100000000}]}"#,
        ] {
            assert!(matches!(
                p.project(&g, &RawDocument::parse(raw)?, &context),
                Err(Refusal::SourceValue)
            ));
        }
        let too_many = serde_json::to_vec(
            &json!({"class_uid":4003,"authority":vec![json!({"rdata":"a"});4097]}),
        )?;
        assert!(
            p.project(&g, &RawDocument::parse(&too_many)?, &context)
                .is_err()
        );
        // JSON escaping expands output even when source text and report fit.
        let large = serde_json::to_vec(
            &json!({"class_uid":4003,"authority":[{"rdata":"a".repeat(700_000)}]}),
        )?;
        let base = serde_json::to_vec(&json!({"unrelated":"b".repeat(700_000)}))?;
        assert!(matches!(
            p.project(
                &g,
                &RawDocument::parse(&large)?,
                &RawDocument::parse(&base)?
            ),
            Err(Refusal::OutputLimit)
        ));
        Ok(())
    }

    #[test]
    fn reference_free_records_preserve_order_duplicates_reports_and_conflicts() -> Result<(), Error>
    {
        let mut declaration = declaration();
        declaration["partitions"][0]
            .as_object_mut()
            .ok_or_else(|| invalid("partition"))?
            .remove("event_reference");
        let group: RecordGroup = serde_json::from_value(declaration)?;
        group.check()?;
        assert_eq!(group.owned_paths(), vec!["ecspect.target.records"]);
        let prepared = Prepared::compile(&group, &reference(), "test")?;
        let source = RawDocument::parse(
            br#"{"class_uid":4003,"authority":[{"rdata":"same","extra":42},{"rdata":"same"}]}"#,
        )?;
        let context = RawDocument::parse(br#"{"exact":18446744073709551617}"#)?;
        let (candidate, report) = prepared
            .project(&group, &source, &context)
            .map_err(|v| invalid(format!("{v:?}")))?;
        let doc = RawDocument::parse(candidate.as_bytes())?;
        assert_eq!(
            doc.root().get("exact").and_then(|v| v.number_token()),
            Some("18446744073709551617")
        );
        assert_eq!(report.records.len(), 2);
        let result = serde_json::to_value(&report)?;
        assert!(result["records"][0].get("reference_pointer").is_none());
        assert_eq!(result["records"][0]["source_pointer"], "/authority/0");
        assert_eq!(
            result["records"][1]["target_pointer"],
            "/ecspect/target/records/1"
        );
        assert_eq!(report.unconverted_source_paths, vec!["/authority/0/extra"]);
        assert!(doc.root().get("event").is_none());
        assert_eq!(
            prepared
                .project(&group, &source, &doc)
                .map_err(|v| invalid(format!("{v:?}")))?
                .0,
            candidate
        );
        let conflict = RawDocument::parse(br#"{"ecspect":{"target":{"records":[]}}}"#)?;
        assert!(matches!(
            prepared.project(&group, &source, &conflict),
            Err(Refusal::TargetConflict)
        ));
        for raw in [
            br#"{"class_uid":4003,"authority":null}"#.as_slice(),
            br#"{"class_uid":4003,"authority":[{}]}"#,
        ] {
            assert!(matches!(
                prepared.project(&group, &RawDocument::parse(raw)?, &context),
                Err(Refusal::SourceValue)
            ));
        }
        Ok(())
    }

    #[test]
    fn optional_reference_does_not_allow_invalid_paths_or_unreachable_parents() -> Result<(), Error>
    {
        for value in [
            json!(""),
            json!("invalid..path"),
            json!("ecspect.target.records.child"),
        ] {
            let mut d = declaration();
            d["partitions"][0]["event_reference"] = value;
            assert!(serde_json::from_value::<RecordGroup>(d)?.check().is_err());
        }
        let mut d = declaration();
        d["partitions"][0] =
            json!({"source_path":"parent.records","tag":"records","parent_tag":"parent"});
        d["parent"] = json!({"target_owner":"ecspect.target.parents","discriminator":"side","references":"record_refs"});
        assert!(serde_json::from_value::<RecordGroup>(d)?.check().is_err());
        Ok(())
    }
    #[test]
    fn owned_time_values_stay_with_their_occurrence_and_late_refusals_are_atomic()
    -> Result<(), Error> {
        let mut declaration = declaration();
        declaration["partitions"][0]
            .as_object_mut()
            .ok_or_else(|| invalid("partition fixture"))?
            .remove("event_reference");
        declaration["timestamps"] = json!([{"source_field":"created_time","source_datetime_field":"created_time_dt",
            "target_millis":"created_time_millis","target_datetime":"created_time_dt"}]);
        let group: RecordGroup = serde_json::from_value(declaration)?;
        group.check()?;
        let mut reference = reference();
        reference["objects"]["record"]["attributes"]["created_time"] = json!({"type":"timestamp_t","requirement":"recommended","description":"Creation time","caption":"Created"});
        reference["objects"]["record"]["attributes"]["created_time_dt"] = json!({"type":"datetime_t","requirement":"optional","description":"Creation time","caption":"Created","profiles":["datetime"]});
        let prepared = Prepared::compile(&group, &reference, "test")?;
        let source = json!({"class_uid":4003,"authority":[
            {"rdata":"same","created_time":1},
            {"rdata":"same","created_time_dt":"1970-01-01T00:00:00.002Z"},
            {"rdata":"same","created_time":3,"created_time_dt":"1970-01-01T01:00:00.003+01:00"}]});
        let bytes = serde_json::to_vec(&source)?;
        let raw = RawDocument::parse(&bytes)?;
        let (candidate, report) = prepared
            .project(&group, &raw, &RawDocument::parse(b"{}")?)
            .map_err(|r| invalid(format!("{r:?}")))?;
        assert_eq!(
            serde_json::from_str::<Value>(&candidate)?,
            json!({"ecspect":{"target":{"records":[
            {"section":"authority","data":"same","created_time_millis":1},
            {"section":"authority","data":"same","created_time_dt":"1970-01-01T00:00:00.002Z"},
            {"section":"authority","data":"same","created_time_millis":3,"created_time_dt":"1970-01-01T01:00:00.003+01:00"}]}}})
        );
        assert_eq!(report.records.len(), 3);
        assert!(
            report
                .records
                .iter()
                .all(|record| record.reference_pointer.is_none())
        );
        assert!(report.unconverted_source_paths.is_empty());
        let (replayed, _) = prepared
            .project(&group, &raw, &RawDocument::parse(candidate.as_bytes())?)
            .map_err(|r| invalid(format!("{r:?}")))?;
        assert_eq!(replayed, candidate);
        let mut swapped: Value = serde_json::from_str(&candidate)?;
        swapped["ecspect"]["target"]["records"]
            .as_array_mut()
            .ok_or_else(|| invalid("record fixture"))?
            .swap(0, 1);
        assert!(matches!(
            prepared.project(
                &group,
                &raw,
                &RawDocument::parse(&serde_json::to_vec(&swapped)?)?
            ),
            Err(Refusal::TargetConflict)
        ));
        let mut bad = source;
        bad["authority"][2]["created_time_dt"] = json!("1970-01-01T00:00:00.004Z");
        assert!(
            prepared
                .project(
                    &group,
                    &RawDocument::parse(&serde_json::to_vec(&bad)?)?,
                    &RawDocument::parse(b"{}")?
                )
                .is_err()
        );
        Ok(())
    }
}
