use super::*;
mod process_parent_inline_reference;
use crate::{
    conversion::object_integer::typed_owner,
    raw_document::RawNode,
    validation::{NativeLinkedRecord, NativeRecordLinkGroups, NativeRecordLinkIndex},
};

pub(in crate::conversion::anchored_records) struct Construction<'declaration, 'document> {
    original: RawNode<'document>,
    staged: RawNode<'document>,
    inline_replay: Option<(
        &'declaration ValidationPlan,
        &'document RawDocument<'document>,
    )>,
    bindings: BTreeMap<&'declaration str, Binding<'declaration, 'document>>,
    pools: BTreeMap<&'declaration str, Pool>,
    urls: super::super::urls::Pool<'document>,
    value_references: BTreeMap<&'declaration str, Vec<(String, String)>>,
    scalar: Option<(&'declaration str, String)>,
    wrap_scalar_pools: bool,
    edits: Vec<AddField<'declaration>>,
    reused: BTreeMap<String, BTreeMap<&'declaration str, String>>,
    pending_associations: BTreeMap<String, String>,
    array_targets: BTreeSet<String>,
    pub(in crate::conversion::anchored_records) references: Vec<RecordPair>,
}

struct Binding<'declaration, 'document> {
    declaration: &'declaration AnchoredLinkedRecord,
    index: LinkIndex<'document>,
    expected: Vec<ExpectedLink>,
    source_presence: BTreeMap<String, bool>,
}

enum LinkIndex<'a> {
    FreshOnly,
    One(NativeRecordLinkIndex<'a>),
    Many(NativeRecordLinkGroups<'a>),
}
impl<'a> LinkIndex<'a> {
    fn contains_owner(&self, owner: &str) -> bool {
        match self {
            Self::FreshOnly => false,
            Self::One(index) => index.contains_owner(owner),
            Self::Many(index) => index.contains_owner(owner),
        }
    }
    fn resolve(&self, owner: &str) -> Result<&[NativeLinkedRecord<'a>], Error> {
        match self {
            Self::FreshOnly => Ok(&[]),
            Self::One(index) => Ok(index
                .resolve(owner)?
                .map(std::slice::from_ref)
                .unwrap_or(&[])),
            Self::Many(index) => index.resolve(owner),
        }
    }
}

struct Occurrence<'pointer, 'source, 'target> {
    record: RawNode<'source>,
    source: &'pointer str,
    owner: &'pointer str,
    existing: Option<(String, String, RawNode<'target>)>,
    repeated_owner: bool,
    linked_index: Option<usize>,
}

struct ExpectedLink {
    owner: String,
    target: String,
    row: String,
}

#[derive(Default)]
struct Pool {
    original_count: usize,
    wrapped_scalar: bool,
    items: Vec<String>,
}

struct AddField<'declaration> {
    owner: String,
    path: &'declaration str,
    value: String,
}

impl<'declaration, 'document> Construction<'declaration, 'document> {
    pub(in crate::conversion::anchored_records) fn new(
        declarations: Vec<&'declaration AnchoredLinkedRecord>,
        plan: &'declaration ValidationPlan,
        original: &'document RawDocument<'document>,
        staged: &'document RawDocument<'_>,
    ) -> Result<Self, Refusal> {
        let mut bindings = BTreeMap::new();
        let mut inline_replay = None;
        for declaration in declarations {
            if declaration
                .inline_reference
                .as_ref()
                .is_some_and(InlineRecordReference::replays_original)
            {
                inline_replay = Some((plan, original));
            }
            let index = declaration.index(plan, original)?;
            bindings.insert(
                declaration.binding.as_str(),
                Binding {
                    declaration,
                    index,
                    expected: Vec::new(),
                    source_presence: BTreeMap::new(),
                },
            );
        }
        Ok(Self {
            original: original.root(),
            staged: staged.root(),
            inline_replay,
            bindings,
            pools: BTreeMap::new(),
            urls: super::super::urls::Pool::new(staged.root()),
            value_references: BTreeMap::new(),
            scalar: None,
            wrap_scalar_pools: false,
            edits: Vec::new(),
            reused: BTreeMap::new(),
            pending_associations: BTreeMap::new(),
            array_targets: BTreeSet::new(),
            references: Vec::new(),
        })
    }

    pub(in crate::conversion::anchored_records) fn new_fresh(
        declarations: Vec<&'declaration AnchoredLinkedRecord>,
        plan: &'declaration ValidationPlan,
        original: &'document RawDocument<'document>,
        staged: &'document RawDocument<'_>,
    ) -> Result<Self, Refusal> {
        let mut construction = Self::new(declarations, plan, original, staged)?;
        construction.wrap_scalar_pools = true;
        Ok(construction)
    }

    pub(in crate::conversion::anchored_records) fn set_associations(
        &mut self,
        proof: &crate::conversion::AssociationDeclaration,
        source: RawNode<'_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        if proof.pairs.len() > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let mut rows = BTreeSet::new();
        for pair in &proof.pairs {
            charge(
                budget,
                pair.source
                    .len()
                    .saturating_add(pair.target.len())
                    .saturating_add(192),
            )?;
            if resolve_pointer(source, &pair.source).is_none_or(|n| n.kind() != Kind::Object)
                || resolve_pointer(self.original, &pair.target)
                    .is_none_or(|n| n.kind() != Kind::Object)
                || !rows.insert(pair.target.as_str())
                || self
                    .pending_associations
                    .insert(pair.source.clone(), pair.target.clone())
                    .is_some()
            {
                return Err(Refusal::Association);
            }
        }
        Ok(())
    }

    fn existing(
        &self,
        g: &AnchoredLinkedRecord,
        owner: &str,
        source_present: bool,
    ) -> Result<&[NativeLinkedRecord<'document>], Refusal> {
        let binding = self
            .bindings
            .get(g.binding.as_str())
            .ok_or(Refusal::Representation)?;
        if (g.inline_reference.is_some() || g.grouped_target_refs)
            && resolve_pointer(self.original, owner).is_some()
        {
            return Err(Refusal::Association);
        }
        if resolve_pointer(self.original, owner).is_none()
            || !source_present && !binding.index.contains_owner(owner)
        {
            return Ok(&[]);
        }
        binding
            .index
            .resolve(owner)
            .map_err(|_| Refusal::Association)
    }

    fn append_pool(&mut self, path: &'declaration str) -> Result<&mut Pool, Refusal> {
        match self.pools.entry(path) {
            std::collections::btree_map::Entry::Occupied(pool) => Ok(pool.into_mut()),
            std::collections::btree_map::Entry::Vacant(slot) => {
                let seen = observe(self.staged, &path.split('.').collect::<Vec<_>>());
                let (original_count, wrapped_scalar) = match seen.observation.state {
                    ObservationState::Absent => (0, false),
                    ObservationState::Present => {
                        let node = seen.node.ok_or(Refusal::ContextShape)?;
                        if self.wrap_scalar_pools && node.kind() == Kind::Object {
                            (1, true)
                        } else {
                            (node.items().ok_or(Refusal::ContextShape)?.len(), false)
                        }
                    }
                    _ => return Err(Refusal::ContextShape),
                };
                Ok(slot.insert(Pool {
                    original_count,
                    wrapped_scalar,
                    items: Vec::new(),
                }))
            }
        }
    }

    pub(in crate::conversion::anchored_records) fn next_pointer(
        &mut self,
        path: &'declaration str,
    ) -> Result<String, Refusal> {
        let pool = self.append_pool(path)?;
        let index = pool.original_count + pool.items.len();
        if index >= 4096 {
            return Err(Refusal::OutputLimit);
        }
        Ok(format!("/{}/{index}", path.replace('.', "/")))
    }

    pub(in crate::conversion::anchored_records) fn append(
        &mut self,
        path: &'declaration str,
        encoded: String,
    ) -> Result<(), Refusal> {
        self.append_pool(path)?.items.push(encoded);
        Ok(())
    }

    pub(in crate::conversion::anchored_records) fn construct_empty_collection(
        &mut self,
        path: &'declaration str,
    ) -> Result<(), Refusal> {
        let parts: Vec<_> = path.split('.').collect();
        if [self.original, self.staged].iter().all(|document| {
            observe(*document, &parts).observation.state == ObservationState::Absent
        }) {
            self.construct_scalar(path, "[]".into())?;
        }
        Ok(())
    }

    pub(in crate::conversion::anchored_records) fn construct_scalar(
        &mut self,
        path: &'declaration str,
        encoded: String,
    ) -> Result<(), Refusal> {
        let parts: Vec<_> = path.split('.').collect();
        if self.scalar.is_some()
            || [self.original, self.staged].iter().any(|document| {
                observe(*document, &parts).observation.state != ObservationState::Absent
            })
        {
            return Err(Refusal::TargetConflict);
        }
        self.scalar = Some((path, encoded));
        Ok(())
    }

    pub(in crate::conversion::anchored_records) fn extend_implicit_scalar(
        &mut self,
        path: &'declaration str,
        fields: &'declaration [RecordField],
        selectors: &[String],
        values: &Map<String, Value>,
        budget: &mut usize,
    ) -> Result<bool, Refusal> {
        let owner_path: Vec<_> = path.split('.').collect();
        let original = observe(self.original, &owner_path);
        let staged = observe(self.staged, &owner_path);
        if [original.observation.state, staged.observation.state] == [ObservationState::Absent; 2] {
            return Ok(false);
        }
        if [original.node, staged.node]
            .into_iter()
            .any(|node| node.is_none_or(|value| value.kind() != Kind::Object))
        {
            return Err(Refusal::TargetConflict);
        }
        // The implicit owner is shared. Every declared slot must be unclaimed
        // and the layout must be untagged, even if a source member is absent.
        for field in fields
            .iter()
            .map(|field| field.target.as_str())
            .chain(selectors.iter().map(String::as_str))
        {
            let parts: Vec<_> = owner_path.iter().copied().chain(field.split('.')).collect();
            if [self.original, self.staged]
                .into_iter()
                .any(|root| observe(root, &parts).observation.state != ObservationState::Absent)
            {
                return Err(Refusal::TargetConflict);
            }
        }
        let owner = original.observation.pointer;
        for (path, value) in values {
            let field = fields
                .iter()
                .find(|field| field.target == *path)
                .filter(|_| value.is_string())
                .ok_or(Refusal::Representation)?;
            self.insert_constructed_link(true, &owner, &field.target, value, budget)?;
        }
        Ok(true)
    }

    pub(in crate::conversion::anchored_records) fn insert_inline(
        &mut self,
        owner: &str,
        leaf: &str,
        references: &(impl serde::Serialize + ?Sized),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        // Only a freshly constructed owner can receive this association.
        let scalar = self.scalar.as_mut().and_then(|(path, encoded)| {
            process_parent_inline_reference::scalar_inline_scope(path, owner)
                .map(|child| (encoded, child))
        });
        let (encoded, child) = if let Some(scope) = scalar {
            scope
        } else {
            let (parent, index) = owner.rsplit_once('/').ok_or(Refusal::Association)?;
            let pool = self
                .pools
                .iter_mut()
                .find_map(|(path, pool)| {
                    (format!("/{}", path.replace('.', "/")) == parent).then_some(pool)
                })
                .ok_or(Refusal::Association)?;
            let index = index.parse::<usize>().map_err(|_| Refusal::Association)?;
            let index = index
                .checked_sub(pool.original_count)
                .ok_or(Refusal::Association)?;
            (pool.items.get_mut(index).ok_or(Refusal::Association)?, None)
        };
        process_parent_inline_reference::write_inline_value(
            encoded, child, leaf, references, budget,
        )
    }

    pub(in crate::conversion::anchored_records) fn insert_constructed_link(
        &mut self,
        attach_to_existing: bool,
        owner: &str,
        leaf: &'declaration str,
        references: &(impl serde::Serialize + ?Sized),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        if attach_to_existing && let Some(original) = resolve_pointer(self.original, owner) {
            let staged = resolve_pointer(self.staged, owner).ok_or(Refusal::Association)?;
            if fields::lookup(original, leaf)?.is_some()
                || fields::lookup(staged, leaf)?.is_some()
                || self
                    .edits
                    .iter()
                    .any(|edit| edit.owner == owner && edit.path == leaf)
            {
                return Err(Refusal::TargetConflict);
            }
            let value = serde_json::to_string(references).map_err(|_| Refusal::Representation)?;
            charge(budget, owner.len() + leaf.len() + value.len() + 64)?;
            self.edits.push(AddField {
                owner: owner.to_owned(),
                path: leaf,
                value,
            });
            return Ok(());
        }
        self.insert_inline(owner, leaf, references, budget)
    }

    pub(in crate::conversion::anchored_records) fn build_url(
        &mut self,
        rule: &'declaration super::super::urls::AnchoredRecordUrl,
        index: usize,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let (values, pairs) = output;
        self.urls
            .add(rule, index, record, pointers, (values, pairs), budget)?;
        if let Some(value) = values.get(&rule.reference) {
            let pointer = value.as_str().ok_or(Refusal::Representation)?;
            let (source, target) = pointers;
            self.record_value_reference(
                &rule.binding,
                format!("{source}/{}", rule.source),
                format!("{target}/{}", rule.reference),
                pointer.to_owned(),
                budget,
            )?;
        }
        Ok(())
    }

    pub(in crate::conversion::anchored_records) fn record_value_reference(
        &mut self,
        binding: &'declaration str,
        source: String,
        reference: String,
        target: String,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        charge(
            budget,
            source.len() + reference.len() * 2 + target.len() + 128,
        )?;
        self.value_references
            .entry(binding)
            .or_default()
            .push((reference.clone(), target));
        self.references.push(RecordPair {
            source,
            target: reference,
        });
        Ok(())
    }

    pub(in crate::conversion::anchored_records) fn changed(&self) -> bool {
        self.scalar.is_some()
            || !self.edits.is_empty()
            || self.pools.values().any(|p| !p.items.is_empty())
            || self.urls.changed()
    }

    pub(in crate::conversion::anchored_records) fn context_relocations(
        &self,
        budget: &mut usize,
    ) -> Result<Vec<RecordPair>, Refusal> {
        let mut result = Vec::new();
        for (path, pool) in &self.pools {
            if pool.wrapped_scalar && !pool.items.is_empty() {
                charge(budget, path.len().saturating_mul(2).saturating_add(96))?;
                let source = format!("/{}", path.replace('.', "/"));
                let target = format!("{source}/0");
                result.push(RecordPair { source, target });
            }
        }
        Ok(result)
    }

    pub(in crate::conversion::anchored_records) fn publish(
        &self,
        plan: &ValidationPlan,
        candidate: String,
    ) -> Result<String, Refusal> {
        if !self.pending_associations.is_empty() {
            return Err(Refusal::Association);
        }
        if !self.changed()
            && self.value_references.is_empty()
            && self
                .bindings
                .values()
                .all(|binding| binding.expected.is_empty())
        {
            return Ok(candidate);
        }
        let rendered = if self.changed() {
            self.render(&candidate)?
        } else {
            candidate
        };
        let rendered = self.urls.publish(rendered)?;
        let result = parse(&rendered)?;
        for (binding, references) in &self.value_references {
            let expected: Vec<_> = references
                .iter()
                .map(|(reference, target)| (reference.as_str(), target.as_str()))
                .collect();
            plan.verify_constructed_inline_links(binding, &expected, &result)
                .map_err(|_| Refusal::Association)?;
        }
        for binding in self
            .bindings
            .values()
            .filter(|binding| !binding.expected.is_empty())
        {
            if binding.declaration.inline_reference.is_some() {
                let expected: Vec<_> = binding
                    .expected
                    .iter()
                    .map(|entry| (entry.row.as_str(), entry.target.as_str()))
                    .collect();
                plan.verify_constructed_inline_links(
                    &binding.declaration.binding,
                    &expected,
                    &result,
                )
                .map_err(|_| Refusal::Association)?;
                continue;
            }
            if binding.declaration.grouped_target_refs {
                for link in &binding.expected {
                    let (row, _) = link
                        .row
                        .rsplit_once('/')
                        .and_then(|(list, _)| list.rsplit_once('/'))
                        .ok_or(Refusal::Association)?;
                    let from = resolve_pointer(result.root(), row)
                        .and_then(|row| row.get(&binding.declaration.owner_endpoint))
                        .and_then(RawNode::string);
                    let to = resolve_pointer(result.root(), &link.row).and_then(RawNode::string);
                    if from != Some(&link.owner) || to != Some(&link.target) {
                        return Err(Refusal::Association);
                    }
                }
                continue;
            }
            let index = binding.declaration.index(plan, &result)?;
            for expected in &binding.expected {
                let linked = index
                    .resolve(&expected.owner)
                    .map_err(|_| Refusal::Association)?
                    .iter()
                    .find(|row| row.link_pointer == expected.row)
                    .ok_or(Refusal::Association)?;
                if linked.target_pointer != expected.target || linked.link_pointer != expected.row {
                    return Err(Refusal::Association);
                }
            }
        }
        Ok(rendered)
    }

    fn render(&self, candidate: &str) -> Result<String, Refusal> {
        let input = parse(candidate)?;
        let mut fields = self
            .edits
            .iter()
            .map(|edit| {
                let mut path =
                    typed_owner(input.root(), &edit.owner).map_err(|_| Refusal::ContextShape)?;
                path.extend(edit.path.split('.').map(Segment::Key));
                Ok((parse(&edit.value)?, path))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some((path, value)) = &self.scalar {
            fields.push((parse(value)?, path.split('.').map(Segment::Key).collect()));
        }
        let appends = self
            .pools
            .iter()
            .flat_map(|(path, pool)| pool.items.iter().map(move |value| (*path, value)))
            .map(|(path, value)| {
                Ok((
                    parse(value)?,
                    path.split('.').map(Segment::Key).collect::<Vec<_>>(),
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let field_edits: Vec<_> = fields.iter().map(located_edit).collect();
        let append_edits: Vec<_> = appends.iter().map(located_edit).collect();
        let scalar_pools: Vec<_> = self
            .pools
            .iter()
            .filter(|(_, pool)| pool.wrapped_scalar && !pool.items.is_empty())
            .map(|(path, _)| path.split('.').map(Segment::Key).collect::<Vec<_>>())
            .collect();
        let scalar_paths: Vec<_> = scalar_pools.iter().map(Vec::as_slice).collect();
        edit::render_at_and_append_objects_wrapping_scalars(
            input.root(),
            &field_edits,
            &append_edits,
            &scalar_paths,
        )
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)
    }
}

fn located_edit<'a, 'path>(
    (doc, path): &'a (RawDocument<'_>, Vec<Segment<'path>>),
) -> LocatedEdit<'a, 'a>
where
    'path: 'a,
{
    LocatedEdit {
        value: doc.root(),
        target: path,
    }
}

fn parse(text: &str) -> Result<RawDocument<'_>, Refusal> {
    RawDocument::parse(text.as_bytes()).map_err(|_| Refusal::OutputLimit)
}

impl AnchoredLinkedRecord {
    fn index<'document>(
        &self,
        plan: &ValidationPlan,
        document: &'document RawDocument<'_>,
    ) -> Result<LinkIndex<'document>, Refusal> {
        if self.inline_reference.is_some() || self.grouped_target_refs {
            Ok(LinkIndex::FreshOnly)
        } else if self.source_array {
            plan.record_link_groups(
                &self.binding,
                &self.owner_endpoint,
                &self.target_endpoint,
                document,
            )
            .map(LinkIndex::Many)
            .map_err(|_| Refusal::Association)
        } else {
            plan.record_link_index(
                &self.binding,
                &self.owner_endpoint,
                &self.target_endpoint,
                document,
            )
            .map(LinkIndex::One)
            .map_err(|_| Refusal::Association)
        }
    }

    fn accepts_existing(&self, pointer: &str, node: RawNode<'_>) -> bool {
        let path = format!("/{}", self.target_collection.replace('.', "/"));
        let in_pool = pointer == path
            || pointer
                .strip_prefix(&path)
                .and_then(|tail| tail.strip_prefix('/'))
                .is_some_and(|index| {
                    !index.is_empty() && index.bytes().all(|b| b.is_ascii_digit())
                });
        if !in_pool {
            return false;
        }
        let role = observe(node, &self.scope.0.split('.').collect::<Vec<_>>());
        match role.observation.state {
            // The original binding may also admit this pool's untagged records.
            // The managed-field edit adds the declared role if it is absent.
            ObservationState::Absent => true,
            ObservationState::Present => self
                .scope
                .1
                .as_deref()
                .is_some_and(|value| role.node.and_then(RawNode::string) == Some(value)),
            _ => false,
        }
    }
}

impl super::Prepared {
    pub(in crate::conversion::anchored_records) fn build<'a>(
        &'a self,
        g: &'a AnchoredLinkedRecord,
        source_owner: RawNode<'_>,
        pointers: (&str, &str),
        pairs: &mut Vec<RecordPair>,
        state: &mut children::Construction<'a, '_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let (source_parent, owner) = pointers;
        let record = if g.shared_source {
            g.value_sources()
                .any(|member| source_owner.get(member).is_some())
                .then_some(source_owner)
        } else {
            source_owner.get(&g.source)
        };
        let binding = state
            .linked
            .bindings
            .get_mut(g.binding.as_str())
            .ok_or(Refusal::Representation)?;
        if binding
            .source_presence
            .get(owner)
            .is_some_and(|present| *present != record.is_some())
        {
            return Err(Refusal::TargetWithoutSource);
        }
        let repeated_owner = binding
            .source_presence
            .insert(owner.to_owned(), record.is_some())
            .is_some();
        let persisted = match (&self.inline_member, state.linked.inline_replay) {
            (Some(member), Some((plan, original)))
                if g.inline_reference
                    .as_ref()
                    .is_some_and(|reference| reference.replay_original_list) =>
            {
                let count = record
                    .map(|node| {
                        node.items()
                            .map(|items| items.len())
                            .ok_or(Refusal::SourceValue)
                    })
                    .transpose()?;
                inline_replay::original_list(g, plan, original, owner, member, count, budget)?
            }
            (Some(member), Some((plan, original)))
                if g.inline_reference
                    .as_ref()
                    .is_some_and(|reference| reference.replay_original_scalar) =>
            {
                inline_replay::original_scalar(
                    g,
                    plan,
                    original,
                    owner,
                    member,
                    record.is_some(),
                    budget,
                )?
            }
            _ => None,
        };
        let existing = match &persisted {
            Some(records) => records.as_slice(),
            // The replay reader found no original reference. A declared backlink
            // allows a new child to attach to this already selected owner.
            None if inline_replay::can_attach_to_existing(g) => &[],
            None => state.linked.existing(g, owner, record.is_some())?,
        };
        if g.shared_source
            && record.is_some()
            && existing.is_empty()
            && crate::validation::resolve_pointer(state.linked.original, owner).is_some()
        {
            return Err(Refusal::Association);
        }
        let Some(record) = record else {
            return if !existing.is_empty() {
                Err(Refusal::TargetWithoutSource)
            } else {
                Ok(())
            };
        };
        charge(budget, source_parent.len() + g.source.len() + 64)?;
        let shared_source = g.shared_source;
        let source = if shared_source {
            source_parent.to_owned()
        } else {
            format!("{source_parent}/{}", g.source)
        };
        if g.source_array {
            let before = state.linked.bindings[g.binding.as_str()].expected.len();
            if repeated_owner {
                return Err(Refusal::Association);
            }
            let items = record.items().ok_or(Refusal::SourceValue)?;
            if items.len() > 4096 {
                return Err(Refusal::OutputLimit);
            }
            for (i, node) in items.enumerate() {
                charge(budget, source.len() + 96)?;
                let source = format!("{source}/{i}");
                let existing = if let Some(records) = &persisted {
                    let original = records.get(i).ok_or(Refusal::Association)?;
                    charge(
                        budget,
                        original.target_pointer.len() + original.link_pointer.len() + 64,
                    )?;
                    Some((
                        original.target_pointer.to_owned(),
                        original.link_pointer.clone(),
                        original.target,
                    ))
                } else if let Some(row) = state.linked.pending_associations.remove(&source) {
                    let original = state
                        .linked
                        .existing(g, owner, true)?
                        .iter()
                        .find(|r| r.link_pointer == row)
                        .ok_or(Refusal::Association)?;
                    charge(budget, original.target_pointer.len() + row.len() + 64)?;
                    Some((original.target_pointer.to_owned(), row, original.target))
                } else {
                    None
                };
                self.build_record(
                    g,
                    Occurrence {
                        record: node,
                        source: &source,
                        owner,
                        existing,
                        repeated_owner: false,
                        linked_index: (self.inline_member.is_some() || g.grouped_target_refs)
                            .then_some(i),
                    },
                    (pairs, None),
                    state,
                    budget,
                )?;
            }
            if persisted.is_some() {
                return Ok(());
            }
            let binding = state
                .linked
                .bindings
                .get(g.binding.as_str())
                .ok_or(Refusal::Representation)?;
            if g.grouped_target_refs {
                let mut targets = Vec::new();
                for entry in &binding.expected[before..] {
                    charge(budget, entry.target.len() + 32)?;
                    targets.push(Value::String(entry.target.clone()));
                }
                let row = Value::Object(Map::from_iter([
                    (g.owner_endpoint.clone(), Value::String(owner.to_owned())),
                    (g.target_endpoint.clone(), Value::Array(targets)),
                ]));
                let encoded =
                    super::super::super::reference_value_groups::bounded_json(&row, *budget)?;
                charge(budget, encoded.len())?;
                state.remaining_records = state
                    .remaining_records
                    .checked_sub(1)
                    .ok_or(Refusal::OutputLimit)?;
                if binding.expected.len() == before {
                    let row = state.linked.next_pointer(&g.binding)?;
                    let target = format!("{row}/{}", g.target_endpoint);
                    charge(budget, source.len() + target.len() + 64)?;
                    state.linked.references.push(RecordPair { source, target });
                }
                return state.linked.append(&g.binding, encoded);
            }
            if let Some(member) = &self.inline_member {
                let mut references = Vec::new();
                for entry in binding.expected.iter().filter(|entry| entry.owner == owner) {
                    charge(budget, entry.target.len() + 32)?;
                    references.push(entry.target.clone());
                }
                return state.linked.insert_constructed_link(
                    inline_replay::can_attach_to_existing(g),
                    owner,
                    member,
                    &references,
                    budget,
                );
            }
            let original = state.linked.existing(g, owner, true)?;
            charge(budget, original.len().saturating_mul(64))?;
            let covered: BTreeSet<_> = binding
                .expected
                .iter()
                .filter(|r| r.owner == owner)
                .map(|r| r.row.as_str())
                .collect();
            if original
                .iter()
                .any(|r| !covered.contains(r.link_pointer.as_str()))
            {
                return Err(Refusal::Association);
            }
            return Ok(());
        }
        let existing = existing.first().map(|r| {
            (
                r.target_pointer.to_owned(),
                r.link_pointer.clone(),
                r.target,
            )
        });
        self.build_record(
            g,
            Occurrence {
                record,
                source: &source,
                owner,
                existing,
                repeated_owner,
                linked_index: None,
            },
            (pairs, None),
            state,
            budget,
        )
    }

    pub(in crate::conversion::anchored_records) fn build_embedded<'a>(
        &'a self,
        g: &'a AnchoredLinkedRecord,
        source_owner: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        state: &mut children::Construction<'a, '_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let (owner_values, pairs) = output;
        if self.inline_member.is_none() {
            return self.build(g, source_owner, pointers, pairs, state, budget);
        }
        let Some(record) = source_owner.get(&g.source) else {
            return Ok(());
        };
        let (source_parent, owner) = pointers;
        if resolve_pointer(state.linked.original, owner).is_some() {
            return Err(Refusal::Association);
        }
        charge(budget, source_parent.len() + g.source.len() + 64)?;
        let source = format!("{source_parent}/{}", g.source);
        self.build_record(
            g,
            Occurrence {
                record,
                source: &source,
                owner,
                existing: None,
                repeated_owner: false,
                linked_index: None,
            },
            (pairs, Some(owner_values)),
            state,
            budget,
        )
    }

    fn build_record<'a>(
        &'a self,
        g: &'a AnchoredLinkedRecord,
        occurrence: Occurrence<'_, '_, '_>,
        output: (&mut Vec<RecordPair>, Option<&mut Map<String, Value>>),
        state: &mut children::Construction<'a, '_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let (pairs, inline_owner) = output;
        let Occurrence {
            record,
            source,
            owner,
            existing,
            repeated_owner,
            linked_index,
        } = occurrence;
        self.presence
            .validate(record)
            .map_err(|_| Refusal::SourceValue)?;
        state.remaining_records = state
            .remaining_records
            .checked_sub(if g.inline_reference.is_some() || g.grouped_target_refs {
                1
            } else {
                2
            })
            .ok_or(Refusal::OutputLimit)?;

        let (target, row) = if let Some((target, row, node)) = &existing {
            if !g.accepts_existing(target, *node) {
                return Err(Refusal::Association);
            }
            (target.clone(), row.clone())
        } else {
            if repeated_owner {
                return Err(Refusal::Association);
            }
            (
                state.linked.next_pointer(&g.target_collection)?,
                if let Some(member) = &self.inline_member {
                    let row = format!("{owner}/{}", member.replace('.', "/"));
                    match linked_index {
                        Some(index) => format!("{row}/{index}"),
                        None => row,
                    }
                } else {
                    let row = state.linked.next_pointer(&g.binding)?;
                    if g.grouped_target_refs {
                        let index = linked_index.ok_or(Refusal::Association)?;
                        format!("{row}/{}/{index}", g.target_endpoint)
                    } else {
                        row
                    }
                },
            )
        };
        if g.source_array {
            charge(budget, target.len() + 64)?;
            if !state.linked.array_targets.insert(target.clone()) {
                return Err(Refusal::Association);
            }
        }
        charge(
            budget,
            source.len() * 2 + target.len() * 2 + row.len() * 2 + owner.len() + 256,
        )?;
        pairs.push(RecordPair {
            source: source.to_owned(),
            target: target.clone(),
        });
        state.linked.references.push(RecordPair {
            source: source.to_owned(),
            target: row.clone(),
        });
        let binding = state
            .linked
            .bindings
            .get_mut(g.binding.as_str())
            .ok_or(Refusal::Representation)?;
        binding.expected.push(ExpectedLink {
            owner: owner.to_owned(),
            target: target.clone(),
            row,
        });

        let mut numeric = self.values_into(
            g,
            record,
            (source, &target),
            pairs,
            &mut state.source_advisories,
            budget,
        )?;
        if let Some(backlink) = g
            .inline_reference
            .as_ref()
            .and_then(|reference| reference.target_backlink.as_deref())
        {
            if existing.is_some()
                && !g
                    .inline_reference
                    .as_ref()
                    .is_some_and(InlineRecordReference::replays_original)
            {
                return Err(Refusal::Association);
            }
            charge(budget, backlink.len() + owner.len() * 2 + 64)?;
            numeric.insert(
                backlink,
                serde_json::to_string(owner).map_err(|_| Refusal::Representation)?,
            );
            state.linked.references.push(RecordPair {
                source: source.to_owned(),
                target: format!("{target}/{}", backlink.replace('.', "/")),
            });
        }
        if !g.urls.is_empty() {
            if existing.is_some() {
                return Err(Refusal::Association);
            }
            let mut url_values = Map::new();
            for (index, rule) in g.urls.iter().enumerate() {
                state.linked.build_url(
                    rule,
                    index,
                    record,
                    (source, &target),
                    (&mut url_values, pairs),
                    budget,
                )?;
                let Some(value) = url_values.remove(&rule.reference) else {
                    continue;
                };
                let encoded =
                    super::super::super::reference_value_groups::bounded_json(&value, *budget)?;
                charge(budget, rule.reference.len() + encoded.len() + 48)?;
                numeric.insert(&rule.reference, encoded);
            }
        }
        if let Some(rule) = &g.installation_path
            && let Some(value) = record.get(&rule.source)
        {
            if existing.is_some() {
                return Err(Refusal::Association);
            }
            let text = value.string().ok_or(Refusal::SourceValue)?;
            charge(budget, text.len() + 128)?;
            let value = super::super::super::reference_value_groups::bounded_json(
                &Value::String(text.to_owned()),
                *budget,
            )?;
            charge(budget, value.len() + 128)?;
            state.remaining_records = state
                .remaining_records
                .checked_sub(1)
                .ok_or(Refusal::OutputLimit)?;
            let file = state.linked.next_pointer("file")?;
            let file_path = format!("{file}/path");
            state.linked.append(
                "file",
                format!(
                    r#"{{"path":{value},"ecspect":{{"context":{{"role":"observable_file"}}}}}}"#
                ),
            )?;
            let source_path = format!("{source}/{}", rule.source);
            charge(budget, source_path.len() + file_path.len() + 64)?;
            pairs.push(RecordPair {
                source: source_path.clone(),
                target: file_path.clone(),
            });
            for (reference, binding, pointer) in [
                (
                    &rule.installation_reference,
                    &rule.installation_binding,
                    file,
                ),
                (&rule.path_reference, &rule.path_binding, file_path),
            ] {
                state.linked.record_value_reference(
                    binding,
                    source_path.clone(),
                    format!("{target}/{reference}"),
                    pointer.clone(),
                    budget,
                )?;
                let value = serde_json::to_string(&pointer).map_err(|_| Refusal::Representation)?;
                charge(budget, reference.len() + value.len() + 64)?;
                numeric.insert(reference, value);
            }
        }
        if !g.children.is_empty() {
            if existing.is_some() {
                return Err(Refusal::Association);
            }
            let mut values = Map::new();
            for (child, prepared) in g.children.iter().zip(&self.embedded) {
                prepared.build(
                    child,
                    record,
                    (source, &target),
                    (&mut values, pairs),
                    state,
                    budget,
                )?;
            }
            for field in g
                .children
                .iter()
                .flat_map(super::super::children::AnchoredChildCollection::targets)
            {
                if let Some(value) = values.remove(field) {
                    let encoded =
                        super::super::super::reference_value_groups::bounded_json(&value, *budget)?;
                    charge(budget, field.len() + encoded.len() + 48)?;
                    numeric.insert(field, encoded);
                }
            }
            if !values.is_empty() {
                return Err(Refusal::Representation);
            }
        }
        if let Some((_, _, node)) = existing {
            if let Some(previous) = state.linked.reused.get(&target) {
                if previous.len() != numeric.len() {
                    return Err(Refusal::TargetWithoutSource);
                }
                for (path, value) in &numeric {
                    let prior = previous.get(path).ok_or(Refusal::TargetWithoutSource)?;
                    if prior != value && !parse(prior)?.root().same_value(parse(value)?.root()) {
                        return Err(Refusal::TargetConflict);
                    }
                }
            } else {
                let replays_original = g
                    .inline_reference
                    .as_ref()
                    .is_some_and(InlineRecordReference::replays_original);
                let edits = (linked_index.is_none() && !replays_original && !g.shared_source)
                    .then_some(&mut state.linked);
                Self::reuse(g, &numeric, node, &target, edits, budget)?;
                state.linked.reused.insert(target.clone(), numeric);
            }
        } else {
            let leaves = numeric
                .iter()
                .map(|(path, text)| {
                    Ok((
                        parse(text)?,
                        path.split('.').map(Segment::Key).collect::<Vec<_>>(),
                    ))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let encoded = edit::render_at(
                parse("{}")?.root(),
                &leaves.iter().map(located_edit).collect::<Vec<_>>(),
            )
            .map_err(|_| Refusal::Representation)?
            .ok_or(Refusal::OutputLimit)?;
            charge(budget, encoded.len())?;
            state.linked.append(&g.target_collection, encoded)?;
            if let Some(member) = &self.inline_member {
                if let Some(values) = inline_owner {
                    charge(budget, member.len() + target.len() + 48)?;
                    if values
                        .insert(member.clone(), Value::String(target.clone()))
                        .is_some()
                    {
                        return Err(Refusal::TargetConflict);
                    }
                } else if linked_index.is_none() {
                    state.linked.insert_constructed_link(
                        inline_replay::can_attach_to_existing(g),
                        owner,
                        member,
                        &target,
                        budget,
                    )?;
                }
            } else if !g.grouped_target_refs {
                let row = Value::Object(Map::from_iter([
                    (g.owner_endpoint.clone(), Value::String(owner.to_owned())),
                    (g.target_endpoint.clone(), Value::String(target.clone())),
                ]));
                let encoded =
                    super::super::super::reference_value_groups::bounded_json(&row, *budget)?;
                charge(budget, encoded.len())?;
                state.linked.append(&g.binding, encoded)?;
            }
        }

        for (child, prepared) in g.linked_records.iter().zip(&self.children) {
            prepared.build(child, record, (source, &target), pairs, state, budget)?;
        }
        if g.shared_source {
            return Ok(());
        }
        fields::unconverted_members(
            &g.members().collect::<Vec<_>>(),
            record,
            "",
            source,
            &mut state.unconverted,
            budget,
        )
    }

    fn values_into<'a>(
        &self,
        g: &'a AnchoredLinkedRecord,
        record: RawNode<'_>,
        pointers: (&str, &str),
        pairs: &mut Vec<RecordPair>,
        advisories: &mut Vec<SourceAdvisory>,
        budget: &mut usize,
    ) -> Result<BTreeMap<&'a str, String>, Refusal> {
        let mut values = Map::new();
        self.fields
            .build_fields(&g.fields, record, pointers, (&mut values, pairs), budget)?;
        if let Some(value) = &g.scope.1 {
            values.insert(g.scope.0.clone(), Value::String(value.clone()));
        }
        for boolean in &g.booleans {
            if let Some(value) = fields::lookup(record, &boolean.source)? {
                values.insert(
                    boolean.target.clone(),
                    Value::Bool(value.boolean().ok_or(Refusal::SourceValue)?),
                );
                add_pair(&boolean.source, &boolean.target, pointers, pairs, budget)?;
            }
        }
        for (enumeration, prepared) in g.enumerations.iter().zip(&self.enumerations) {
            if let Some(code) =
                prepared.build(enumeration, record, pointers, (&mut values, pairs), budget)?
            {
                advisories.push(SourceAdvisory::enum_label_difference(
                    &g.source_record,
                    &enumeration.source,
                    &enumeration.source_label,
                    code,
                    pointers.0,
                    budget,
                )?);
            }
        }
        for (pair, prepared) in g.timestamps.iter().zip(&self.timestamps) {
            // Temporal validation bounds text to 64 bytes before copying it.
            // Reserve both leaf values before any conversion-owned allocation.
            charge(
                budget,
                pair.target_millis.len() + pair.target_datetime.len() + 256,
            )?;
            let supplied = prepared.supplied(record)?;
            for ((source, target), value) in
                pair.sources().into_iter().zip(pair.targets()).zip(supplied)
            {
                if let Some(value) = value {
                    values.insert(target.to_owned(), value);
                    add_pair(source, target, pointers, pairs, budget)?;
                }
            }
        }
        for (pair, prepared) in g.date_pairs.iter().zip(&self.date_pairs) {
            pair.write(prepared, record, pointers, (&mut values, pairs), budget)?;
        }
        for constant in &g.presence_constants {
            if record.get(&constant.source).is_some() {
                values.insert(constant.target.clone(), constant.value.clone());
                add_pair(&constant.source, &constant.target, pointers, pairs, budget)?;
            }
        }
        let numeric = super::identity::write(
            g.identity.as_ref(),
            (
                self.uid_required,
                self.numeric_required,
                self.alternate_required,
            ),
            record,
            pointers,
            (&mut values, pairs),
            budget,
        )?;
        let mut leaves = BTreeMap::new();
        for integer in &g.integers {
            if let Some(branch) = &integer.selection
                && let Some(value) = fields::lookup(record, &integer.source)?
            {
                let target = if values.get(&branch.discriminator).and_then(Value::as_str)
                    == Some(branch.equals.as_str())
                {
                    &integer.target
                } else {
                    &branch.otherwise
                };
                let number = value
                    .number()
                    .and_then(|number| number.as_i64())
                    .ok_or(Refusal::SourceValue)?;
                charge(budget, target.len() + 20 + 48)?;
                leaves.insert(target.as_str(), number.to_string());
                add_pair(&integer.source, target, pointers, pairs, budget)?;
            }
        }
        for path in g.managed_targets() {
            if let Some(value) = values.remove(path) {
                let text =
                    super::super::super::reference_value_groups::bounded_json(&value, *budget)?;
                charge(budget, path.len() + text.len() + 48)?;
                leaves.insert(path, text);
            }
        }
        for integer in g
            .integers
            .iter()
            .filter(|integer| integer.selection.is_none())
        {
            if let Some(value) = fields::lookup(record, &integer.source)? {
                let number = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                let (target, text) = if let Some(number) = number.as_i64() {
                    // A JSON integer token keeps the exact signed value for downstream readers.
                    charge(budget, integer.target.len() + 20 + 48)?;
                    (&integer.target, number.to_string())
                } else {
                    let decimal = integer.decimal.as_ref().ok_or(Refusal::SourceValue)?;
                    let text = number
                        .integer_text(decimal.max_bytes.min(*budget))
                        .ok_or(Refusal::OutputLimit)?;
                    let text = super::super::super::reference_value_groups::bounded_json(
                        &Value::String(text),
                        *budget,
                    )?;
                    charge(budget, decimal.target.len() + text.len() + 48)?;
                    (&decimal.target, text)
                };
                leaves.insert(target.as_str(), text);
                add_pair(&integer.source, target, pointers, pairs, budget)?;
            }
        }
        for (rule, prepared) in g.geographics.iter().zip(&self.geographics) {
            prepared.build(rule, record, pointers, (&mut leaves, pairs), budget)?;
        }
        if let Some((path, token)) = numeric {
            charge(budget, path.len() + token.len() + 48)?;
            leaves.insert(path, token.to_owned());
        }
        Ok(leaves)
    }

    fn reuse<'a>(
        g: &'a AnchoredLinkedRecord,
        expected: &BTreeMap<&'a str, String>,
        current: RawNode<'_>,
        target: &str,
        mut state: Option<&mut Construction<'a, '_>>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        for path in g.managed_targets() {
            if state.is_none()
                && g.linked_records.iter().any(|child| {
                    child
                        .inline_reference
                        .as_ref()
                        .and_then(|reference| reference.member(&g.target_collection))
                        == Some(path)
                })
            {
                continue;
            }
            let observed = observe(current, &path.split('.').collect::<Vec<_>>());
            let wanted = expected.get(path);
            match (observed.observation.state, wanted) {
                (ObservationState::Absent, None) => {}
                (ObservationState::Absent, Some(value)) => {
                    let state = state.as_deref_mut().ok_or(Refusal::TargetConflict)?;
                    charge(budget, target.len() + path.len() + 64)?;
                    state.edits.push(AddField {
                        owner: target.to_owned(),
                        path,
                        value: value.clone(),
                    });
                }
                (ObservationState::Present, None) => return Err(Refusal::TargetWithoutSource),
                (ObservationState::Present, Some(value)) => {
                    let wanted = parse(value)?;
                    if observed.node.is_none_or(|node| {
                        !super::geography::equivalent(g, path, wanted.root(), node)
                            .unwrap_or_else(|| node.same_value(wanted.root()))
                    }) {
                        return Err(Refusal::TargetConflict);
                    }
                }
                _ => return Err(Refusal::ContextShape),
            }
        }
        Ok(())
    }
}

pub(in crate::conversion::anchored_records) fn add_pair(
    source: &str,
    target: &str,
    pointers: (&str, &str),
    pairs: &mut Vec<RecordPair>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    let (sp, tp) = pointers;
    charge(
        budget,
        sp.len() + tp.len() + source.len() + target.len() * 2 + 64,
    )?;
    pairs.push(RecordPair {
        source: format!("{sp}/{}", source.replace('.', "/")),
        target: format!("{tp}/{}", target.replace('.', "/")),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rule_declaration() -> Result<AnchoredLinkedRecord, Error> {
        Ok(serde_json::from_value(json!({
            "source": "rule",
            "source_record": "rule",
            "target_collection": "rule",
            "scope": ["ecspect.analytic.context", "generating_rule"],
            "binding": "ecspect.target.email_discovery_rule_link",
            "owner_endpoint": "discovery_ref",
            "target_endpoint": "rule_ref",
            "fields": [{"source": "name", "target": "name"}]
        }))?)
    }

    #[test]
    fn linked_native_date_keeps_supplied_representations_and_refuses_conflicts() -> Result<(), Error>
    {
        let mut declaration = rule_declaration()?;
        declaration.fields.clear();
        declaration.date_pairs = serde_json::from_value(json!([{
            "source_millis":"last_used_time",
            "source_datetime":"last_used_time_dt",
            "target":"lifecycle.last_activity"
        }]))?;
        let reference = json!({"objects":{
            "source_owner":{"attributes":{
                "rule":{"type":"object_t","object_type":"rule","requirement":"optional"}
            }},
            "rule":{"attributes":{
                "last_used_time":{"type":"timestamp_t","requirement":"optional","caption":"Last use","description":"Last use"},
                "last_used_time_dt":{"type":"datetime_t","requirement":"optional","caption":"Last use","description":"Last use","profiles":["datetime"]}
            }}
        }});
        let prepared = Prepared::compile(
            &declaration,
            ("source_owner", "source"),
            "owner",
            &reference,
            "test_class",
            &[],
        )?;
        for (input, expected, sources) in [
            ("{}", None, 0),
            (r#"{"last_used_time":-1}"#, Some("-1"), 1),
            (
                r#"{"last_used_time_dt":"1970-01-01T01:00:00+01:00"}"#,
                Some(r#""1970-01-01T01:00:00+01:00""#),
                1,
            ),
            (
                r#"{"last_used_time":0,"last_used_time_dt":"1970-01-01T01:00:00+01:00"}"#,
                Some(r#"[0,"1970-01-01T01:00:00+01:00"]"#),
                2,
            ),
        ] {
            let doc = RawDocument::parse(input.as_bytes())?;
            let mut trace = Vec::new();
            let mut budget = BUDGET;
            let values = prepared
                .values_into(
                    &declaration,
                    doc.root(),
                    ("/source/rule", "/rule/0"),
                    &mut trace,
                    &mut Vec::new(),
                    &mut budget,
                )
                .map_err(|e| invalid(format!("linked date projection refused: {e:?}")))?;
            assert_eq!(
                values.get("lifecycle.last_activity").map(String::as_str),
                expected
            );
            assert_eq!(trace.len(), sources);
            assert!(
                trace
                    .iter()
                    .all(|row| row.target == "/rule/0/lifecycle/last_activity")
            );
        }
        let conflict = RawDocument::parse(
            br#"{"last_used_time":1,"last_used_time_dt":"1970-01-01T00:00:00Z"}"#,
        )?;
        let mut budget = BUDGET;
        assert!(matches!(
            prepared.values_into(
                &declaration,
                conflict.root(),
                ("/source/rule", "/rule/0"),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut budget
            ),
            Err(Refusal::SourceTimeConflict)
        ));
        Ok(())
    }

    #[test]
    fn linked_presence_constant_projects_json_null_and_rejects_null_text_array() -> Result<(), Error>
    {
        let mut declaration = rule_declaration()?;
        declaration.fields = serde_json::from_value(json!([
            {"source":"data","target":"data_json",
                "source_encoding":{"kind":"json_value","max_bytes":256}},
            {"source":"labels","target":"labels","source_encoding":{"kind":"text_array"}}
        ]))?;
        declaration.presence_constants = serde_json::from_value(json!([
            {"source":"data","target":"data_presence","value":"reported"},
            {"source":"labels","target":"label_presence","value":"reported"}
        ]))?;
        let reference = json!({
            "classes":{"test_class":{"uid":4009,"attributes":{
                "source":{"type":"object_t","object_type":"source_owner","requirement":"required"}
            }}},
            "objects":{
                "source_owner":{"attributes":{
                    "rule":{"type":"object_t","object_type":"rule","requirement":"optional"}
                }},
                "rule":{"attributes":{
                    "data":{"type":"json_t","requirement":"optional"},
                    "labels":{"type":"string_t","is_array":true,"requirement":"optional"}
                }}
            }
        });
        let prepared = Prepared::compile(
            &declaration,
            ("source_owner", "source"),
            "owner",
            &reference,
            "test_class",
            &[],
        )?;
        let project = |input: &str| -> Result<_, Error> {
            let record = RawDocument::parse(input.as_bytes())?;
            let mut budget = BUDGET;
            Ok(prepared.values_into(
                &declaration,
                record.root(),
                ("/source/rule", "/rule/0"),
                &mut Vec::new(),
                &mut Vec::new(),
                &mut budget,
            ))
        };
        let scope = ("ecspect.analytic.context", r#""generating_rule""#);
        for (input, expected) in [
            ("{}", vec![scope]),
            (
                r#"{"data":null}"#,
                vec![
                    scope,
                    ("data_json", r#""null""#),
                    ("data_presence", r#""reported""#),
                ],
            ),
            (
                r#"{"labels":[]}"#,
                vec![scope, ("labels", "[]"), ("label_presence", r#""reported""#)],
            ),
        ] {
            let values = project(input)?.map_err(|_| invalid("linked projection refused"))?;
            let actual: BTreeMap<_, _> = values
                .iter()
                .map(|(field, value)| (*field, value.as_str()))
                .collect();
            assert_eq!(actual, BTreeMap::from_iter(expected), "{input}");
        }
        assert!(matches!(
            project(r#"{"labels":null}"#)?,
            Err(Refusal::SourceValue)
        ));
        Ok(())
    }

    #[test]
    fn same_pool_linked_record_can_fill_missing_role() -> Result<(), Error> {
        let declaration = rule_declaration()?;
        let untagged = RawDocument::parse(br#"{"name":"producer rule"}"#)?;
        assert!(declaration.accepts_existing("/rule/0", untagged.root()));
        Ok(())
    }

    #[test]
    fn linked_record_scope_still_rejects_conflicts_and_other_pools() -> Result<(), Error> {
        let declaration = rule_declaration()?;
        let matching = RawDocument::parse(
            br#"{"name":"producer rule","ecspect":{"analytic":{"context":"generating_rule"}}}"#,
        )?;
        assert!(declaration.accepts_existing("/rule/0", matching.root()));
        assert!(!declaration.accepts_existing("/entity/target/0", matching.root()));
        let conflicting = RawDocument::parse(
            br#"{"name":"producer policy","ecspect":{"analytic":{"context":"generating_policy"}}}"#,
        )?;
        assert!(!declaration.accepts_existing("/rule/0", conflicting.root()));
        Ok(())
    }
}

#[cfg(test)]
mod nested_inline_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fresh_inline_array_keeps_order_and_distinct_equal_id_targets() -> Result<(), Error> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let catalogue = crate::catalogue::Catalogue::load(&root)?;
        let native = ValidationPlan::compile(
            &catalogue,
            &crate::validation::Selection::Event {
                definition: "events/findings/finding".into(),
                activity: "open".into(),
                profiles: Vec::new(),
            },
        )?;
        let mut context = json!({
            "@timestamp":"2026-11-20T12:00:00Z",
            "ecspect":{"activity":"open","class":"finding"},
            "event":{"category":["intrusion_detection"],"dataset":"qualification.finding",
                "ecspect":{"finding_context":{"source_family":"primary"}},"kind":"event"},
            "related":{"user":["assigned"]},
            "entity":{"id":"independent-finding","sub_type":"detection_finding",
                "target":[{"id":"shared","ecspect":{"context":{"role":"credential"}}}]}
        });
        let original_text = serde_json::to_string(&context)?;
        let original = parse(&original_text).map_err(|e| invalid(format!("{e:?}")))?;
        context["event"]["ecspect"]["user_relationships"]["assignee_ref"] =
            json!("/event/ecspect/user_source_observation/0");
        let staged_text = serde_json::to_string(&context)?;
        let staged = parse(&staged_text).map_err(|e| invalid(format!("{e:?}")))?;
        let owner = "event.ecspect.user_source_observation";
        let record = serde_json::from_value(json!({
            "source":"programmatic_credentials","source_record":"programmatic_credential",
            "source_array":true,"target_collection":"entity.target",
            "scope":["ecspect.context.role","credential"],
            "binding":"source_process_user_programmatic_credential_refs",
            "inline_reference":{"source":format!("{owner}.user.programmatic_credential_refs"),"replay_original_list":true},
            "fields":[{"source":"uid","target":"id"},{"source":"type","target":"sub_type"}],
            "date_pairs":[{"source_millis":"last_used_time","source_datetime":"last_used_time_dt","target":"lifecycle.last_activity"}]
        }))?;
        let reference = json!({
            "dictionary":{"types":{"attributes":{"datetime_t":{"type":"string_t"}}}},
            "classes":{"detection_finding":{"uid":2004,"attributes":{
            "assignee":{"type":"object_t","object_type":"user","requirement":"optional"}
        }}},"objects":{
            "user":{"attributes":{"uid":{"type":"string_t","requirement":"optional"},
              "credential_uid":{"type":"string_t","requirement":"optional"},"programmatic_credentials":{
                "type":"object_t","object_type":"programmatic_credential","is_array":true,"requirement":"optional"
            }}},
            "programmatic_credential":{"attributes":{
                "uid":{"type":"string_t","requirement":"required"},
                "type":{"type":"string_t","requirement":"recommended"},
                "last_used_time":{"type":"timestamp_t","requirement":"optional","caption":"Last use","description":"Last use"},
                "last_used_time_dt":{"type":"datetime_t","requirement":"optional","caption":"Last use","description":"Last use","profiles":["datetime"]}
            }}
        }});
        let prepared = Prepared::compile(
            &record,
            ("user", "assignee"),
            owner,
            &reference,
            "detection_finding",
            std::slice::from_ref(&native),
        )?;
        for (input, expected) in [
            (
                r#"{"programmatic_credentials":[{"uid":"shared","type":"A","last_used_time":0,"last_used_time_dt":"1970-01-01T01:00:00+01:00"},{"uid":"shared","type":"B"}]}"#,
                json!(["/entity/target/1", "/entity/target/2"]),
            ),
            (r#"{"programmatic_credentials":[]}"#, json!([])),
            ("{}", Value::Null),
        ] {
            let source = RawDocument::parse(input.as_bytes())?;
            let linked = Construction::new_fresh(vec![&record], &native, &original, &staged)
                .map_err(|e| invalid(format!("Initialize credential binding: {e:?}")))?;
            let mut work = children::Construction::new(linked);
            work.linked.append(owner, json!({
                "context":"finding_assignee","parent_ref":"/event/ecspect/user_relationships",
                "user":{"binding":"observed_identifiers","uid_ref":"/related/user/0"}
            }).to_string()).map_err(|e| invalid(format!("Append assignee: {e:?}")))?;
            let mut pairs = Vec::new();
            let mut budget = BUDGET;
            prepared
                .build(
                    &record,
                    source.root(),
                    ("/assignee", "/event/ecspect/user_source_observation/0"),
                    &mut pairs,
                    &mut work,
                    &mut budget,
                )
                .map_err(|e| invalid(format!("Build credential references: {e:?}")))?;
            let result = work
                .linked
                .publish(&native, staged_text.clone())
                .map_err(|e| invalid(format!("Publish credential references: {e:?}")))?;
            assert!(native.validate_raw(result.as_bytes())?.structure_valid());
            let published = parse(&result).map_err(|e| invalid(format!("{e:?}")))?;
            let replay = |source: &RawDocument<'_>| {
                let linked =
                    Construction::new_fresh(vec![&record], &native, &published, &published)?;
                let mut work = children::Construction::new(linked);
                let mut budget = BUDGET;
                prepared.build(
                    &record,
                    source.root(),
                    ("/assignee", "/event/ecspect/user_source_observation/0"),
                    &mut Vec::new(),
                    &mut work,
                    &mut budget,
                )?;
                work.linked.publish(&native, result.clone())
            };
            assert_eq!(
                replay(&source).map_err(|e| invalid(format!("Credential replay: {e:?}")))?,
                result
            );
            if expected.as_array().is_some_and(|refs| !refs.is_empty()) {
                let swapped = RawDocument::parse(br#"{"programmatic_credentials":[{"uid":"shared","type":"B"},{"uid":"shared","type":"A","last_used_time":0,"last_used_time_dt":"1970-01-01T01:00:00+01:00"}]}"#)?;
                assert!(matches!(
                    replay(&swapped),
                    Err(Refusal::TargetConflict | Refusal::TargetWithoutSource)
                ));
                let absent = RawDocument::parse(b"{}")?;
                assert!(matches!(replay(&absent), Err(Refusal::TargetWithoutSource)));
            }
            let result: Value = serde_json::from_str(&result)?;
            let user = &result["event"]["ecspect"]["user_source_observation"][0]["user"];
            assert_eq!(user["programmatic_credential_refs"], expected);
            assert_eq!(
                result["entity"]["target"][0],
                context["entity"]["target"][0]
            );
            if expected.as_array().is_some_and(|refs| !refs.is_empty()) {
                assert_eq!(result["entity"]["target"][1]["sub_type"], "A");
                assert_eq!(
                    result["entity"]["target"][1]["lifecycle"]["last_activity"],
                    json!([0, "1970-01-01T01:00:00+01:00"])
                );
                assert_eq!(result["entity"]["target"][2]["sub_type"], "B");
                assert_eq!(
                    work.linked
                        .references
                        .iter()
                        .map(|pair| pair.target.as_str())
                        .collect::<Vec<_>>(),
                    [
                        "/event/ecspect/user_source_observation/0/user/programmatic_credential_refs/0",
                        "/event/ecspect/user_source_observation/0/user/programmatic_credential_refs/1"
                    ]
                );
            }
        }
        let declaration = json!({
            "id":"assignee_attachment_fixture","source_object":"user","source_array":false,
            "target_collection":owner,"event_reference":"event.ecspect.user_relationships.assignee_ref",
            "event_binding":"source_user_root_assignee_ref","companions":[],"children":[],
            "fields":[{"source":"uid","target":"user.uid_ref","encoding":"text",
                "carrier":"related.user","binding":"source_process_user_observed_identifiers_uid_ref"}],
            "constants":[{"target":"context","value":"finding_assignee"},
                {"target":"parent_ref","value":"/event/ecspect/user_relationships"},
                {"target":"user.binding","value":"observed_identifiers"}],
            "linked_records":[record],
            "scalar_attachments":[{
                "source":"credential_uid","target_collection":"entity.target","identity":"id",
                "scope":["ecspect.context.role","credential"],
                "reference":"event.ecspect.user_source_observation.user.credential_uid_ref",
                "binding":"source_process_user_credential_uid_ref"
            }]
        });
        let owned = crate::conversion::source_owned::Prepared::compile_in_route(
            &declaration,
            &reference,
            &native,
            None,
            Some(("detection_finding", "assignee")),
            None,
        )?;
        let source = RawDocument::parse(
            br#"{"uid":"assigned","credential_uid":"shared","programmatic_credentials":[{"uid":"shared","type":"A"}]}"#,
        )?;
        let first = owned
            .project(source.root(), &original, &native)
            .map_err(|e| invalid(format!("Owned credential construction: {e:?}")))?;
        let result: Value = serde_json::from_str(&first.candidate)?;
        assert_eq!(result["entity"]["target"].as_array().map(Vec::len), Some(3));
        assert_eq!(
            result["event"]["ecspect"]["user_source_observation"][0]["user"]["credential_uid_ref"],
            "/entity/target/2"
        );
        assert_eq!(
            result["event"]["ecspect"]["user_source_observation"][0]["user"]["programmatic_credential_refs"],
            json!(["/entity/target/1"])
        );
        let persisted = parse(&first.candidate).map_err(|e| invalid(format!("{e:?}")))?;
        let retry = owned
            .project(source.root(), &persisted, &native)
            .map_err(|e| invalid(format!("Owned credential replay: {e:?}")))?;
        assert_eq!(retry.candidate, first.candidate);
        let mut competing = result;
        competing["event"]["ecspect"]["user_source_observation"][0]["user"]["credential_uid_ref"] =
            json!("/entity/target/1");
        let changed = serde_json::to_vec(&competing)?;
        let changed = RawDocument::parse(&changed)?;
        assert!(matches!(
            owned.project(source.root(), &changed, &native),
            Err(Refusal::Association)
        ));
        Ok(())
    }

    #[test]
    fn owned_organization_replays_both_sides_of_its_original_link() -> Result<(), Error> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let catalogue = crate::catalogue::Catalogue::load(&root)?;
        let native = ValidationPlan::compile(
            &catalogue,
            &crate::validation::Selection::Event {
                definition: "events/findings/finding".into(),
                activity: "open".into(),
                profiles: Vec::new(),
            },
        )?;
        let owner = "event.ecspect.user_source_observation";
        let declaration = json!({
            "id":"assignee_organization_fixture","source_object":"user","source_array":false,
            "target_collection":owner,
            "event_reference":"event.ecspect.user_relationships.assignee_ref",
            "event_binding":"source_user_root_assignee_ref","companions":[],"children":[],
            "fields":[{"source":"uid","target":"user.uid_ref","encoding":"text",
                "carrier":"related.user","binding":"source_process_user_observed_identifiers_uid_ref"}],
            "constants":[{"target":"context","value":"finding_assignee"},
                {"target":"parent_ref","value":"/event/ecspect/user_relationships"},
                {"target":"user.binding","value":"observed_identifiers"}],
            "linked_records":[{
                "source":"org","source_record":"organization","target_collection":"organization",
                "scope":["ecspect.context.role","associated_organization"],
                "binding":"source_process_user_organization",
                "inline_reference":{"source":format!("{owner}.user.organization_ref"),
                    "replay_original_scalar":true},
                "fields":[{"source":"name","target":"name"}],
                "identity":{"kind":"tuple","target":"id","layout":"ecspect.structure.identity_layout",
                    "tags":{"producer_numeric":"producer_numeric"}},
                "linked_records":[{
                    "source":"unit","source_record":"organization","shared_source":true,
                    "target_collection":"organization","scope":["ecspect.context.role","organizational_unit"],
                    "binding":"ecspect.target.organization_unit_link",
                    "owner_endpoint":"organization_ref","target_endpoint":"unit_ref",
                    "fields":[{"source":"ou_name","target":"name"},{"source":"ou_uid","target":"id"}]
                }]
            }]
        });
        let reference = json!({
            "classes":{"detection_finding":{"uid":2004,"attributes":{
                "assignee":{"type":"object_t","object_type":"user","requirement":"optional"}
            }}},
            "objects":{
                "user":{"attributes":{"uid":{"type":"string_t","requirement":"optional"},
                    "org":{"type":"object_t","object_type":"organization","requirement":"optional"}}},
                "organization":{"constraints":{"at_least_one":["name","uid"]},
                    "attributes":{
                        "name":{"type":"string_t","requirement":"recommended"},
                        "uid":{"type":"string_t","requirement":"recommended"},
                        "uid_numeric":{"type":"long_t","requirement":"optional"},
                        "ou_name":{"type":"string_t","requirement":"recommended"},
                        "ou_uid":{"type":"string_t","requirement":"optional"}
                    }}
            }
        });
        let owned = crate::conversion::source_owned::Prepared::compile_in_route(
            &declaration,
            &reference,
            &native,
            None,
            Some(("detection_finding", "assignee")),
            None,
        )?;
        let context = json!({
            "@timestamp":"2026-11-20T12:00:00Z",
            "ecspect":{"activity":"open","class":"finding"},
            "event":{"category":["intrusion_detection"],"dataset":"qualification.finding",
                "ecspect":{"finding_context":{"source_family":"primary"}},"kind":"event"},
            "entity":{"id":"independent-finding","sub_type":"detection_finding"},
            "organization":[{"name":"Shared","ecspect":{"context":{"role":"associated_organization"}}}]
        });
        let context = serde_json::to_vec(&context)?;
        let original = RawDocument::parse(&context)?;
        let source = RawDocument::parse(br#"{"uid":"assigned","org":{"name":"Shared","uid":"same","uid_numeric":9007199254740993,"ou_name":"Shared","ou_uid":"same"}}"#)?;
        let first = owned
            .project(source.root(), &original, &native)
            .map_err(|e| invalid(format!("Owned organization construction: {e:?}")))?;
        let persisted = RawDocument::parse(first.candidate.as_bytes())?;
        let retry = owned
            .project(source.root(), &persisted, &native)
            .map_err(|e| invalid(format!("Owned organization replay: {e:?}")))?;
        assert_eq!(retry.candidate, first.candidate);
        let mut candidate: Value = serde_json::from_str(&first.candidate)?;
        assert_eq!(
            candidate["event"]["ecspect"]["user_source_observation"][0]["user"]["organization_ref"],
            "/organization/1"
        );
        assert_eq!(
            candidate["organization"][1]["id"],
            json!(["same", "9007199254740993"])
        );
        assert_eq!(candidate["organization"][2]["id"], json!("same"));
        assert_eq!(
            candidate["ecspect"]["target"]["organization_unit_link"],
            json!([{"organization_ref":"/organization/1","unit_ref":"/organization/2"}])
        );
        let mut removed_link = candidate.clone();
        removed_link["ecspect"]["target"] = json!({});
        let removed_link = serde_json::to_vec(&removed_link)?;
        let removed_link = RawDocument::parse(&removed_link)?;
        assert!(matches!(
            owned.project(source.root(), &removed_link, &native),
            Err(Refusal::Association)
        ));
        candidate["organization"][2]["name"] = json!("Changed");
        let candidate = serde_json::to_vec(&candidate)?;
        let candidate = RawDocument::parse(&candidate)?;
        assert!(matches!(
            owned.project(source.root(), &candidate, &native),
            Err(Refusal::TargetConflict)
        ));
        let missing = RawDocument::parse(br#"{"uid":"assigned"}"#)?;
        assert!(matches!(
            owned.project(missing.root(), &persisted, &native),
            Err(Refusal::TargetWithoutSource)
        ));
        Ok(())
    }

    #[test]
    fn nested_inline_insertion_preserves_owner_and_rejects_conflicting_prefixes()
    -> Result<(), Error> {
        let document = RawDocument::parse(b"{}")?;
        let mut work = Construction {
            original: document.root(),
            staged: document.root(),
            inline_replay: None,
            bindings: BTreeMap::new(),
            pools: BTreeMap::from([(
                "rule",
                Pool {
                    original_count: 1,
                    wrapped_scalar: true,
                    items: vec![r#"{"name":"p","ecspect":{"definition":{"type":"t"}}}"#.into()],
                },
            )]),
            scalar: None,
            wrap_scalar_pools: true,
            edits: vec![],
            reused: BTreeMap::new(),
            pending_associations: BTreeMap::new(),
            array_targets: BTreeSet::new(),
            references: vec![],
            urls: crate::conversion::anchored_records::urls::Pool::new(document.root()),
            value_references: BTreeMap::new(),
        };
        let mut budget = 4096;
        assert!(
            work.insert_inline(
                "/rule/0",
                "ecspect.definition.group_ref",
                "/group/0",
                &mut budget
            )
            .is_err()
        );
        assert!(
            work.insert_inline(
                "/ruler/1",
                "ecspect.definition.group_ref",
                "/group/0",
                &mut budget
            )
            .is_err()
        );
        work.insert_inline(
            "/rule/1",
            "ecspect.definition.group_ref",
            "/group/0",
            &mut budget,
        )
        .map_err(|e| invalid(format!("nested insertion: {e:?}")))?;
        let encoded = &work.pools["rule"].items[0];
        assert_eq!(
            serde_json::from_str::<Value>(encoded)?,
            json!({
                "name":"p","ecspect":{"definition":{"type":"t","group_ref":"/group/0"}}
            })
        );
        let before = encoded.clone();
        assert!(
            work.insert_inline(
                "/rule/1",
                "ecspect.definition.group_ref",
                "/group/1",
                &mut budget
            )
            .is_err()
        );
        assert_eq!(work.pools["rule"].items[0], before);
        for invalid_owner in [
            r#"{"ecspect":null}"#,
            r#"{"ecspect":{"definition":[]}}"#,
            r#"{"ecspect":{"definition":{"group_ref":null}}}"#,
        ] {
            work.pools
                .get_mut("rule")
                .ok_or_else(|| invalid("test pool missing"))?
                .items[0] = invalid_owner.into();
            assert!(
                work.insert_inline(
                    "/rule/1",
                    "ecspect.definition.group_ref",
                    "/group/0",
                    &mut budget
                )
                .is_err()
            );
            assert_eq!(work.pools["rule"].items[0], invalid_owner);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "scalar_inline_test.rs"]
mod scalar_inline_test;
