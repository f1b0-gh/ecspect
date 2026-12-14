//! Explicit occurrence association, never inferred from value or position.
//! Coherent associations are a declared producer dependency, not semantic proof.
use super::{SourceObjectSelector, hash, invalid};
use crate::{
    Error,
    raw_document::{Limits, RawDocument, RawNode},
    validation::{NativeObjectOccurrence, NativeObjectSelector, resolve_pointer},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
mod parent_reference;
use parent_reference::ParentReferencePlan;
pub use parent_reference::{
    ParentReferenceOrder, ParentReferenceVerification, TargetParentReference,
};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OccurrencePair {
    pub source: String,
    pub target: String,
}
/// Exact input byte identities. These are not producer signatures.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AssociationDeclaration {
    pub source_sha256: String,
    pub context_sha256: String,
    pub pairs: Vec<OccurrencePair>,
}
/// Scalar text equality at an owner (depth 0) or declared ancestor (nearest = 1).
/// Source names are literal. Target names are direct native object children.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TextWitness {
    pub source_depth: usize,
    pub source_field: String,
    pub target_depth: usize,
    pub target_field: String,
}
/// Select one partition of native owners using independently supplied text.
/// All owners must carry a scalar discriminator; no value is written or inferred.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TargetTextScope {
    pub field: String,
    pub value: String,
}
fn child_field_name(field: &str) -> bool {
    !field.is_empty()
        && field.len() <= 128
        && field
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
impl TargetTextScope {
    fn check(&self) -> Result<(), Error> {
        if !child_field_name(&self.field)
            || self.value.is_empty()
            || self.value.len() > 1024
            || self.value.chars().any(char::is_control)
        {
            return Err(invalid("bounded direct-child target text scope required"));
        }
        Ok(())
    }
}
#[derive(Debug, Serialize)]
pub struct TargetScopeVerification {
    pub scope: TargetTextScope,
    /// Existing owners outside the selected partition remain unchanged.
    pub excluded: Vec<String>,
}
/// Whether a reference names an owner or an occurrence in its declared identity field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceTarget {
    #[default]
    Owner,
    Field,
}
impl ReferenceTarget {
    fn is_owner(&self) -> bool {
        matches!(self, Self::Owner)
    }
    fn field_suffix(self, field: &str) -> Option<String> {
        match self {
            Self::Owner => None,
            Self::Field => Some(field.split('.').fold(String::new(), |mut path, part| {
                path.push('/');
                path.push_str(&part.replace('~', "~0").replace('/', "~1"));
                path
            })),
        }
    }
}
fn reference_owner_pointer<'a>(
    pointer: &'a str,
    field_suffix: Option<&str>,
) -> Result<&'a str, Error> {
    match field_suffix {
        None => Ok(pointer),
        Some(suffix) => pointer
            .strip_suffix(suffix)
            .ok_or_else(|| invalid("reference does not name the declared field")),
    }
}
/// Identity equality reached through a canonical pointer in the target context.
/// The referenced owner is a declared native object selection, never a value search.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceWitness {
    pub source_depth: usize,
    pub source_field: String,
    pub target_depth: usize,
    pub target_field: String,
    pub referenced_owner: String,
    /// Direct member for owner mode; declared structural relative path for field mode.
    pub referenced_field: String,
    /// Omitted for the existing owner-pointer contract; field pointers require opt-in.
    #[serde(default, skip_serializing_if = "ReferenceTarget::is_owner")]
    pub reference_target: ReferenceTarget,
}
/// Exact evidence locations for a checked reference; not producer attestation.
#[derive(Debug, Serialize)]
pub struct ReferenceVerification {
    pub source: String,
    pub reference: String,
    pub target: String,
}
/// Location/witness verification only. No count, class or whole-source conversion
/// is certified, and full source/target value constraints still apply separately.
#[derive(Debug, Serialize)]
pub struct AssociationVerification {
    /// Owners omitted only because the explicitly selected source field is absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_field_presence: Option<SourceFieldPresenceVerification>,
    /// Reference-route associations retain the producer's explicit anchors.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reference_chains: Vec<super::reference_text::ReferenceChainVerification>,
    pub source_sha256: String,
    pub context_sha256: String,
    pub source_class: String,
    /// Present only when the surrounding compiler authenticated the upstream pin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_vocabulary_sha256: Option<&'static str>,
    pub pairs: Vec<OccurrencePair>,
    pub parents: Vec<OccurrencePair>,
    /// Explicit flat source owner to distinct target wrapper, when opted in.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub target_wrappers: Vec<OccurrencePair>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<ReferenceVerification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_scope: Option<TargetScopeVerification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_reference: Option<ParentReferenceVerification>,
    pub source_absent: Vec<String>,
    pub source_empty_collections: Vec<String>,
    pub target_absent: Vec<String>,
    pub target_empty_collections: Vec<String>,
    /// Existing selected native owners not paired with an active source projection.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub target_unmatched: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct SourceFieldPresenceVerification {
    pub field: String,
    pub excluded: Vec<String>,
}
pub struct ObjectAssociationPlan {
    source_field_presence: Option<String>,
    target_exhaustive: bool,
    unique_referenced_owner: bool,
    source: SourceObjectSelector,
    target: NativeObjectSelector,
    witnesses: Vec<TextWitness>,
    unique_identifiers: BTreeMap<usize, bool>,
    references: Vec<(ReferenceWitness, NativeObjectSelector)>,
    target_wrapper_per_source: bool,
    target_scope: Option<TargetTextScope>,
    parent_reference: Option<ParentReferencePlan>,
}
fn charge_identifier_index(budget: &mut usize, value: &str) -> Result<(), Error> {
    *budget = budget
        .checked_sub(value.len().saturating_add(128))
        .ok_or_else(|| invalid("identifier index budget exceeded"))?;
    Ok(())
}
fn budget(declaration: &AssociationDeclaration) -> Result<(), Error> {
    if declaration.pairs.len() > 4096
        || declaration.source_sha256.len() != 64
        || declaration.context_sha256.len() != 64
    {
        return Err(invalid("occurrence association count or digest budget"));
    }
    let mut bytes = 0_usize;
    for pair in &declaration.pairs {
        bytes = bytes
            .saturating_add(pair.source.len())
            .saturating_add(pair.target.len());
        if bytes > Limits::default().max_bytes {
            return Err(invalid("occurrence association pointer budget"));
        }
    }
    Ok(())
}
/// A transaction has one association budget even when every projected array is empty.
pub(super) fn declarations_budget(
    declarations: &BTreeMap<String, AssociationDeclaration>,
) -> Result<(), Error> {
    let mut pairs = 4096_usize;
    let mut bytes = Limits::default().max_bytes;
    for declaration in declarations.values() {
        budget(declaration)?;
        pairs = pairs
            .checked_sub(declaration.pairs.len())
            .ok_or_else(|| invalid("aggregate occurrence association count budget"))?;
        for pair in &declaration.pairs {
            bytes = bytes
                .checked_sub(pair.source.len().saturating_add(pair.target.len()))
                .ok_or_else(|| invalid("aggregate occurrence association pointer budget"))?;
        }
    }
    Ok(())
}
fn owner<'a>(
    root: RawNode<'a>,
    value: RawNode<'a>,
    parents: &[String],
    depth: usize,
) -> Result<RawNode<'a>, Error> {
    if depth == 0 {
        return Ok(value);
    }
    parents
        .len()
        .checked_sub(depth)
        .and_then(|index| parents.get(index))
        .and_then(|path| resolve_pointer(root, path))
        .ok_or_else(|| invalid("occurrence witness parent missing"))
}
fn referenced_owner_key<'a>(
    root: RawNode<'a>,
    target: &NativeObjectOccurrence<'a>,
    witness: &TextWitness,
    reference: &ReferenceWitness,
) -> Result<Option<(&'a str, &'a str)>, Error> {
    let identity = owner(root, target.value, &target.ancestors, witness.target_depth)?
        .get(&witness.target_field)
        .and_then(|value| value.string());
    let pointer = owner(
        root,
        target.value,
        &target.ancestors,
        reference.target_depth,
    )?
    .get(&reference.target_field)
    .and_then(|value| value.string());
    Ok(identity.zip(pointer))
}
fn link<'s, 't>(
    source: &'s str,
    target: &'t str,
    forward: &mut BTreeMap<&'s str, &'t str>,
    reverse: &mut BTreeMap<&'t str, &'s str>,
) -> Result<(), Error> {
    if forward.get(source).is_some_and(|prior| *prior != target)
        || reverse.get(target).is_some_and(|prior| *prior != source)
    {
        return Err(invalid("occurrence association splits or merges parents"));
    }
    forward.insert(source, target);
    reverse.insert(target, source);
    Ok(())
}
impl ObjectAssociationPlan {
    /// Combine compiled paths with authored equality witnesses. Declared object
    /// ancestors must have matching depths; each level preserves its own groups.
    /// This does not infer equality from positions or duplicate observed values.
    ///
    /// # Errors
    /// Refuses mismatched owner hierarchies, missing/duplicate/over-budget
    /// witnesses, non-child target fields and out-of-range ancestor depths.
    pub fn new(
        source: SourceObjectSelector,
        target: NativeObjectSelector,
        witnesses: Vec<TextWitness>,
    ) -> Result<Self, Error> {
        Self::build(source, target, witnesses, Vec::new(), false, None)
    }
    /// Internal UID admission: at least one direct or reference witness is required.
    /// References are checked before the plan can escape this constructor.
    pub(super) fn new_with_reference_witnesses(
        source: SourceObjectSelector,
        target: NativeObjectSelector,
        witnesses: Vec<TextWitness>,
        references: Vec<(ReferenceWitness, NativeObjectSelector)>,
    ) -> Result<Self, Error> {
        Self::build(source, target, witnesses, references, false, None)
    }
    /// Opt into a flat source owner mapped to one distinct target wrapper.
    /// Leaf associations and witnesses remain exhaustive and explicit. This does
    /// not infer a hierarchy for general nested sources or merge source owners.
    ///
    /// # Errors
    /// Requires zero source ancestors, exactly one target ancestor, and bounded
    /// valid witnesses. Verification refuses reuse of a wrapper by another source.
    pub fn new_target_wrapper_per_source(
        source: SourceObjectSelector,
        target: NativeObjectSelector,
        witnesses: Vec<TextWitness>,
    ) -> Result<Self, Error> {
        Self::build(source, target, witnesses, Vec::new(), true, None)
    }
    /// Preserve one scalar source parent through explicit native membership links.
    /// This does not relax ordinary hierarchy or infer a parent from equal values.
    pub fn new_with_target_parent_reference(
        source: SourceObjectSelector,
        target: NativeObjectSelector,
        witnesses: Vec<TextWitness>,
        source_parent: SourceObjectSelector,
        target_parent: NativeObjectSelector,
        declaration: TargetParentReference,
    ) -> Result<Self, Error> {
        if !source.has_immediate_parent(&source_parent) || target == target_parent {
            return Err(invalid(
                "source immediate parent or distinct native parent differs",
            ));
        }
        let parent = ParentReferencePlan::new(source_parent, target_parent, declaration)?;
        Self::build(source, target, witnesses, Vec::new(), false, Some(parent))
    }
    fn build(
        source: SourceObjectSelector,
        target: NativeObjectSelector,
        witnesses: Vec<TextWitness>,
        references: Vec<(ReferenceWitness, NativeObjectSelector)>,
        target_wrapper_per_source: bool,
        parent_reference: Option<ParentReferencePlan>,
    ) -> Result<Self, Error> {
        let hierarchy_matches = if parent_reference.is_some() {
            !target_wrapper_per_source
                && source.ancestor_count() == 1
                && target.ancestor_count() == 0
        } else if target_wrapper_per_source {
            source.ancestor_count() == 0 && target.ancestor_count() == 1
        } else {
            source.ancestor_count() == target.ancestor_count()
        };
        if !hierarchy_matches
            || (witnesses.is_empty() && references.is_empty())
            || witnesses.len().saturating_add(references.len()) > 32
        {
            return Err(invalid(
                "explicit compatible object hierarchy and bounded witnesses required",
            ));
        }
        let mut seen = BTreeSet::new();
        for witness in &witnesses {
            if witness.source_depth > source.ancestor_count()
                || witness.target_depth > target.ancestor_count()
                || [&witness.source_field, &witness.target_field]
                    .into_iter()
                    .any(|field| {
                        field.is_empty() || field.len() > 256 || field.chars().any(char::is_control)
                    })
                || witness.target_field.contains('.')
                || !seen.insert(witness)
            {
                return Err(invalid("invalid or duplicate occurrence witness"));
            }
        }
        let plan = Self {
            source_field_presence: None,
            target_exhaustive: true,
            unique_referenced_owner: false,
            source,
            target,
            witnesses,
            unique_identifiers: BTreeMap::new(),
            references: Vec::new(),
            target_wrapper_per_source,
            target_scope: None,
            parent_reference,
        };
        if references.is_empty() {
            Ok(plan)
        } else {
            plan.with_reference_witnesses(references)
        }
    }
    /// Strengthen a direct-owner text witness into a unique identifier check.
    /// Source identifiers are nonempty scalar text. `target_array` explicitly
    /// chooses an array of nonempty strings or a scalar string in original context.
    /// Identifiers must be unique across the selected owners, including within an
    /// identifier array. In preservation mode this applies to source IDs being
    /// projected, while unrelated native owners remain unclaimed. It never
    /// discovers pairs or changes the cardinality admitted by the native schema.
    ///
    /// # Errors
    /// Refuses an absent, repeated or ancestor witness. Runtime verification also
    /// refuses missing/ambiguous identifiers and a shared 1 MiB index budget excess.
    pub fn with_unique_identifier_witness(
        mut self,
        index: usize,
        target_array: bool,
    ) -> Result<Self, Error> {
        let witness = self
            .witnesses
            .get(index)
            .filter(|w| w.source_depth == 0 && w.target_depth == 0)
            .ok_or_else(|| invalid("unique identifier requires a direct owner witness"))?;
        if witness.source_field.is_empty()
            || self
                .unique_identifiers
                .insert(index, target_array)
                .is_some()
        {
            return Err(invalid("duplicate unique identifier witness"));
        }
        Ok(self)
    }
    /// Permit selected native owners without a source pair and report them unchanged.
    /// Source coverage and pair injectivity remain mandatory. Unique identifier
    /// witnesses still reject any duplicate of a projected source ID, including
    /// duplicates on unpaired native owners. They do not certify unrelated IDs.
    pub fn with_preserved_target_owners(mut self) -> Result<Self, Error> {
        self.target_exhaustive = false;
        Ok(self)
    }
    /// Preserve unrelated native records when one scalar source supplies both
    /// the original occurrence identity and the independent parent reference.
    pub(super) fn with_preserved_referenced_owners(mut self) -> Result<Self, Error> {
        if !self.source.is_singleton() || self.witnesses.len() != 1 || self.references.len() != 1 {
            return Err(invalid(
                "preserved referenced owners require two independent singleton identity witnesses",
            ));
        }
        self.unique_referenced_owner = true;
        self.with_preserved_target_owners()
    }
    /// Optional direct-child projection. Missing fields exclude their owner;
    /// malformed present values remain selected for the source value validator.
    pub(super) fn with_source_field_presence(mut self, field: String) -> Result<Self, Error> {
        if !child_field_name(&field) || self.source_field_presence.is_some() {
            return Err(invalid(
                "source field presence requires a bounded child field",
            ));
        }
        self.source_field_presence = Some(field);
        Ok(self)
    }
    /// Restrict the exhaustive target domain to an explicit text partition.
    /// The conversion compiler separately verifies native scalar field authority
    /// and independence from every projected field.
    pub fn with_target_text_scope(mut self, scope: TargetTextScope) -> Result<Self, Error> {
        scope.check()?;
        if self.target_scope.is_some() {
            return Err(invalid("bounded direct-child target text scope required"));
        }
        self.target_scope = Some(scope);
        Ok(self)
    }
    /// Attach bounded, compiled reference selections to an existing association.
    /// Field type/currentness admission remains the enclosing conversion compiler's job.
    ///
    /// # Errors
    /// Refuses empty, duplicate, mismatched, or over-budget reference witnesses.
    pub fn with_reference_witnesses(
        mut self,
        references: Vec<(ReferenceWitness, NativeObjectSelector)>,
    ) -> Result<Self, Error> {
        if references.is_empty()
            || !self.references.is_empty()
            || references.len().saturating_add(self.witnesses.len()) > 32
        {
            return Err(invalid("bounded nonempty reference witnesses required"));
        }
        let mut seen = BTreeSet::new();
        for (witness, selector) in &references {
            if witness.source_depth > self.source.ancestor_count()
                || witness.target_depth > self.target.ancestor_count()
                || [
                    &witness.source_field,
                    &witness.target_field,
                    &witness.referenced_field,
                ]
                .into_iter()
                .any(|field| {
                    field.is_empty() || field.len() > 256 || field.chars().any(char::is_control)
                })
                || witness.referenced_owner.is_empty()
                || witness.referenced_owner.len() > 1024
                || witness.referenced_owner.chars().any(char::is_control)
                || witness.target_field.contains('.')
                || (witness.reference_target == ReferenceTarget::Owner
                    && witness.referenced_field.contains('.'))
                || witness.referenced_field.split('.').count() > 32
                || witness.referenced_field.split('.').any(str::is_empty)
                || !seen.insert(witness)
                || selector.child_path(0, &witness.referenced_field)?
                    != format!("{}.{}", witness.referenced_owner, witness.referenced_field)
            {
                return Err(invalid("invalid or duplicate occurrence reference witness"));
            }
        }
        self.references = references;
        Ok(self)
    }
    /// Verify source-exhaustive, injective caller associations against exact input bytes.
    /// Native coverage is exhaustive unless preservation was explicitly selected.
    /// Leaf pairs are returned in source traversal order; no output event is made.
    ///
    /// # Errors
    /// Refuses stale digests, incomplete/duplicate/noncanonical pairs, source or
    /// target traversal errors, parent splitting/merging and missing/unequal text.
    pub fn verify(
        &self,
        source: &[u8],
        context: &[u8],
        declaration: &AssociationDeclaration,
    ) -> Result<AssociationVerification, Error> {
        self.verify_selected(source, context, declaration, None)
    }

    /// Check a subset selected by the conversion's compiled owner selectors.
    /// An excluded owner may omit its identity but cannot duplicate a selected one.
    pub(super) fn verify_selected(
        &self,
        source: &[u8],
        context: &[u8],
        declaration: &AssociationDeclaration,
        source_pointers: Option<&BTreeSet<&str>>,
    ) -> Result<AssociationVerification, Error> {
        if source_pointers.is_some()
            && (self.source_field_presence.is_some() || self.parent_reference.is_some())
        {
            return Err(invalid(
                "cannot combine explicit subset and parent or field selection",
            ));
        }
        budget(declaration)?;
        let input = RawDocument::parse(source)
            .map_err(|_| invalid("invalid or over-limit association source JSON"))?;
        let base = RawDocument::parse(context)
            .map_err(|_| invalid("invalid or over-limit association context JSON"))?;
        let source_sha256 = hash(source);
        let context_sha256 = hash(context);
        if declaration.source_sha256 != source_sha256
            || declaration.context_sha256 != context_sha256
        {
            return Err(invalid("occurrence association document identity differs"));
        }
        let mut selected = self.source.select(&input)?;
        let mut excluded = Vec::new();
        if let Some(pointers) = source_pointers {
            selected.occurrences.retain(|owner| {
                if pointers.contains(owner.pointer.as_str()) {
                    true
                } else {
                    excluded.push(owner.value);
                    false
                }
            });
        }
        // Optional projection must not renumber source positions used by an ordered
        // parent proof. Keep only projected positions; excluded owners retain their
        // separate absence evidence. Selection already bounded these pointer bytes.
        let original_positions = self
            .parent_reference
            .as_ref()
            .and(self.source_field_presence.as_ref())
            .map(|field| {
                selected
                    .occurrences
                    .iter()
                    .enumerate()
                    .filter(|(_, owner)| owner.value.get(field).is_some())
                    .map(|(index, owner)| (owner.pointer.clone(), index))
                    .collect::<BTreeMap<_, _>>()
            });
        let source_field_presence = self.source_field_presence.as_ref().map(|field| {
            let excluded = selected
                .occurrences
                .iter()
                .filter(|o| o.value.get(field).is_none())
                .map(|o| o.pointer.clone())
                .collect();
            selected
                .occurrences
                .retain(|o| o.value.get(field).is_some());
            SourceFieldPresenceVerification {
                field: field.clone(),
                excluded,
            }
        });
        let mut native = self.target.select(&base)?;
        let target_scope = if let Some(scope) = &self.target_scope {
            let mut excluded = Vec::new();
            for occurrence in &native.occurrences {
                let value = occurrence
                    .value
                    .get(&scope.field)
                    .and_then(|n| n.string())
                    .ok_or_else(|| {
                        invalid("target scope discriminator missing or not scalar text")
                    })?;
                if value != scope.value {
                    excluded.push(occurrence.pointer.clone());
                }
            }
            // Selection already bounded the full domain, including excluded owners.
            native.occurrences.retain(|occurrence| {
                occurrence.value.get(&scope.field).and_then(|n| n.string())
                    == Some(scope.value.as_str())
            });
            Some(TargetScopeVerification {
                scope: scope.clone(),
                excluded,
            })
        } else {
            None
        };
        if declaration.pairs.len() != selected.occurrences.len()
            || (self.target_exhaustive && declaration.pairs.len() != native.occurrences.len())
        {
            return Err(invalid(
                "occurrence association must cover every selected source and target",
            ));
        }
        let parent_reference = self
            .parent_reference
            .as_ref()
            .map(|plan| {
                plan.verify(
                    &input,
                    &base,
                    (&selected, original_positions.as_ref()),
                    &native,
                    declaration,
                    !self.target_exhaustive
                        && self.source_field_presence.is_some()
                        && selected.occurrences.is_empty(),
                )
            })
            .transpose()?;
        let sources = selected
            .occurrences
            .iter()
            .map(|o| (o.pointer.as_str(), o))
            .collect::<BTreeMap<_, _>>();
        let targets = native
            .occurrences
            .iter()
            .map(|o| (o.pointer.as_str(), o))
            .collect::<BTreeMap<_, _>>();
        // Index only original selected owners. Explicit pairs remain mandatory.
        let paired_targets = declaration
            .pairs
            .iter()
            .map(|p| p.target.as_str())
            .collect::<BTreeSet<_>>();
        let mut identity_budget = Limits::default().max_bytes;
        let mut identity_targets = BTreeMap::new();
        for (index, target_array) in &self.unique_identifiers {
            let witness = self
                .witnesses
                .get(*index)
                .ok_or_else(|| invalid("unique identifier witness missing"))?;
            let mut source_ids = BTreeSet::new();
            for source in sources.values() {
                let id = source
                    .value
                    .get(&witness.source_field)
                    .and_then(|n| n.string())
                    .filter(|id| !id.is_empty())
                    .ok_or_else(|| invalid("source identifier must be nonempty scalar text"))?;
                charge_identifier_index(&mut identity_budget, id)?;
                if !source_ids.insert(id) {
                    return Err(invalid("source identifier is ambiguous"));
                }
            }
            if excluded.iter().any(|owner| {
                owner
                    .get(&witness.source_field)
                    .and_then(|value| value.string())
                    .is_some_and(|id| source_ids.contains(id))
            }) {
                return Err(invalid(
                    "selected source identifier also occurs on an unrelated source owner",
                ));
            }
            let mut target_ids = BTreeMap::new();
            for (pointer, target) in &targets {
                // An empty optional projection establishes no target identity claim.
                if !self.target_exhaustive && source_ids.is_empty() {
                    break;
                }
                let value = match target.value.get(&witness.target_field) {
                    Some(value) => value,
                    None if !self.target_exhaustive && !paired_targets.contains(pointer) => {
                        continue;
                    }
                    None => return Err(invalid("target identifier missing")),
                };
                let mut add = |node: RawNode<'_>| -> Result<(), Error> {
                    let id = node
                        .string()
                        .filter(|id| !id.is_empty())
                        .ok_or_else(|| invalid("target identifier must be nonempty text"))?;
                    charge_identifier_index(&mut identity_budget, id)?;
                    // Bound all scanned identifiers, even those not retained in the index.
                    // Only IDs being projected assert uniqueness in preservation mode.
                    if (self.target_exhaustive || source_ids.contains(id))
                        && target_ids.insert(id.to_owned(), *pointer).is_some()
                    {
                        return Err(invalid("target identifier is ambiguous"));
                    }
                    Ok(())
                };
                if *target_array {
                    let values = value
                        .items()
                        .filter(|items| items.len() > 0)
                        .ok_or_else(|| invalid("nonempty target identifier array required"))?;
                    for value in values {
                        add(value)?;
                    }
                } else {
                    add(value)?;
                }
            }
            identity_targets.insert(*index, target_ids);
        }
        // Select each declared reference domain once, outside the pair loop.
        let referenced = self
            .references
            .iter()
            .map(|(_, selector)| selector.select(&base))
            .collect::<Result<Vec<_>, Error>>()?;
        let mut reference_count = 0_usize;
        let mut reference_bytes = 0_usize;
        let mut reference_indexes = Vec::new();
        for ((witness, _), selection) in self.references.iter().zip(&referenced) {
            let mut pointers = BTreeMap::new();
            let mut identities = BTreeMap::<&str, usize>::new();
            let mut array_values = BTreeMap::<String, &str>::new();
            // At most 32 bounded structural suffixes, allocated outside the pair loop.
            let suffix = witness
                .reference_target
                .field_suffix(&witness.referenced_field);
            for occurrence in &selection.occurrences {
                let value = match suffix.as_deref() {
                    Some(path) => resolve_pointer(occurrence.value, path),
                    None => occurrence.value.get(&witness.referenced_field),
                }
                .ok_or_else(|| invalid("referenced identity field absent"))?;
                if let Some(path) = suffix.as_deref()
                    && let Some(items) = value.items()
                {
                    // Each primitive occurrence consumes the shared reference budget.
                    for (index, item) in items.enumerate() {
                        reference_count = reference_count.saturating_add(1);
                        if reference_count > 4096 {
                            return Err(invalid("reference witness selection budget exceeded"));
                        }
                        let pointer = format!("{}{path}/{index}", occurrence.pointer);
                        reference_bytes = reference_bytes.saturating_add(pointer.len());
                        if reference_bytes > Limits::default().max_bytes {
                            return Err(invalid("reference witness selection budget exceeded"));
                        }
                        let identity =
                            item.string()
                                .filter(|text| !text.is_empty())
                                .ok_or_else(|| {
                                    invalid("referenced array identity must be nonempty text")
                                })?;
                        if array_values.insert(pointer, identity).is_some() {
                            return Err(invalid("duplicate reference occurrence"));
                        }
                        *identities.entry(identity).or_default() += 1;
                    }
                    continue;
                }
                reference_count = reference_count.saturating_add(1);
                reference_bytes = reference_bytes.saturating_add(occurrence.pointer.len());
                if reference_count > 4096 || reference_bytes > Limits::default().max_bytes {
                    return Err(invalid("reference witness selection budget exceeded"));
                }
                let identity = value
                    .string()
                    .filter(|text| !text.is_empty())
                    .ok_or_else(|| invalid("referenced identity must be nonempty text"))?;
                pointers.insert(occurrence.pointer.as_str(), occurrence);
                *identities.entry(identity).or_default() += 1;
            }
            reference_indexes.push((pointers, identities, suffix, array_values));
        }
        let mut references = Vec::new();
        let mut leaves = BTreeMap::new();
        let mut seen_targets = BTreeSet::new();
        let mut parents = BTreeMap::new();
        let mut reverse_parents = BTreeMap::new();
        if let Some((Some(pair), _)) = &parent_reference {
            link(
                &pair.source,
                &pair.target,
                &mut parents,
                &mut reverse_parents,
            )?;
        }
        for pair in &declaration.pairs {
            let source = sources
                .get(pair.source.as_str())
                .ok_or_else(|| invalid("association source is not a canonical selected owner"))?;
            let target = targets
                .get(pair.target.as_str())
                .ok_or_else(|| invalid("association target is not a canonical selected owner"))?;
            if leaves
                .insert(source.pointer.as_str(), target.pointer.as_str())
                .is_some()
                || !seen_targets.insert(target.pointer.as_str())
            {
                return Err(invalid("duplicate occurrence association source or target"));
            }
            if self.parent_reference.is_some() {
                // The entire selected parent/reference domain was checked above,
                // including empty source collections that have no leaf pairs.
            } else if self.target_wrapper_per_source {
                let wrapper = target
                    .ancestors
                    .first()
                    .ok_or_else(|| invalid("declared target wrapper missing"))?;
                link(&source.pointer, wrapper, &mut parents, &mut reverse_parents)?;
            } else {
                for (source, target) in source.ancestors.iter().zip(&target.ancestors) {
                    link(source, target, &mut parents, &mut reverse_parents)?;
                }
            }
            for (index, witness) in self.witnesses.iter().enumerate() {
                if let Some(identifiers) = identity_targets.get(&index) {
                    let id = source
                        .value
                        .get(&witness.source_field)
                        .and_then(|n| n.string())
                        .ok_or_else(|| invalid("source identifier missing"))?;
                    if identifiers.get(id).copied() != Some(target.pointer.as_str()) {
                        return Err(invalid("explicit occurrence identifier differs"));
                    }
                    continue;
                }
                let left = owner(
                    input.root(),
                    source.value,
                    &source.ancestors,
                    witness.source_depth,
                )?
                .get(&witness.source_field)
                .and_then(|n| n.string());
                let right = owner(
                    base.root(),
                    target.value,
                    &target.ancestors,
                    witness.target_depth,
                )?
                .get(&witness.target_field)
                .and_then(|n| n.string());
                let left = left
                    .filter(|text| self.source_field_presence.is_none() || !text.trim().is_empty());
                if left.is_none() || left != right {
                    return Err(invalid("occurrence text witness missing or different"));
                }
            }
            for ((witness, _), (pointers, identities, suffix, array_values)) in
                self.references.iter().zip(&reference_indexes)
            {
                let left = owner(
                    input.root(),
                    source.value,
                    &source.ancestors,
                    witness.source_depth,
                )?
                .get(&witness.source_field)
                .and_then(|value| value.string())
                .filter(|text| !text.is_empty())
                .ok_or_else(|| invalid("source reference identity missing"))?;
                let reference_owner = owner(
                    base.root(),
                    target.value,
                    &target.ancestors,
                    witness.target_depth,
                )?;
                let pointer = reference_owner
                    .get(&witness.target_field)
                    .and_then(|value| value.string())
                    .ok_or_else(|| invalid("target reference must be scalar text"))?;
                // Exact selected value pointers include canonical array indices.
                let (right, scalar_owner) = if let Some(identity) = array_values.get(pointer) {
                    (Some(*identity), None)
                } else {
                    let owner_pointer = reference_owner_pointer(pointer, suffix.as_deref())?;
                    let occurrence = pointers
                        .get(owner_pointer)
                        .ok_or_else(|| invalid("reference is not a canonical selected target"))?;
                    let value = match suffix.as_deref() {
                        Some(path) => resolve_pointer(occurrence.value, path),
                        None => occurrence.value.get(&witness.referenced_field),
                    };
                    (
                        value.and_then(|value| value.string()),
                        Some(occurrence.pointer.as_str()),
                    )
                };
                if right != Some(left) || identities.get(left) != Some(&1) {
                    return Err(invalid("referenced identity differs or is ambiguous"));
                }
                let source_owner = if witness.source_depth == 0 {
                    source.pointer.as_str()
                } else {
                    source
                        .ancestors
                        .len()
                        .checked_sub(witness.source_depth)
                        .and_then(|i| source.ancestors.get(i))
                        .ok_or_else(|| invalid("source reference ancestor missing"))?
                        .as_str()
                };
                let target_owner = if witness.target_depth == 0 {
                    target.pointer.as_str()
                } else {
                    target
                        .ancestors
                        .len()
                        .checked_sub(witness.target_depth)
                        .and_then(|i| target.ancestors.get(i))
                        .ok_or_else(|| invalid("target reference ancestor missing"))?
                        .as_str()
                };
                let child = |owner: &str, field: &str| {
                    format!("{owner}/{}", field.replace('~', "~0").replace('/', "~1"))
                };
                let evidence = ReferenceVerification {
                    source: child(source_owner, &witness.source_field),
                    reference: child(target_owner, &witness.target_field),
                    target: match scalar_owner {
                        Some(owner) => match suffix.as_deref() {
                            Some(path) => format!("{owner}{path}"),
                            None => child(owner, &witness.referenced_field),
                        },
                        None => pointer.into(),
                    },
                };
                reference_bytes = reference_bytes
                    .saturating_add(evidence.source.len())
                    .saturating_add(evidence.reference.len())
                    .saturating_add(evidence.target.len());
                if reference_bytes > Limits::default().max_bytes {
                    return Err(invalid("reference witness evidence budget exceeded"));
                }
                references.push(evidence);
            }
            if self.unique_referenced_owner {
                let ([witness], [(reference, _)]) =
                    (self.witnesses.as_slice(), self.references.as_slice())
                else {
                    return Err(invalid("missing preserved occurrence identity witnesses"));
                };
                let expected = referenced_owner_key(base.root(), target, witness, reference)?
                    .ok_or_else(|| invalid("native referenced occurrence identity missing"))?;
                for other in targets
                    .values()
                    .copied()
                    .filter(|other| other.pointer != target.pointer)
                {
                    if referenced_owner_key(base.root(), other, witness, reference)?
                        == Some(expected)
                    {
                        return Err(invalid(
                            "native occurrence is ambiguous under the original reference",
                        ));
                    }
                }
            }
        }
        let pairs = selected
            .occurrences
            .iter()
            .map(|o| {
                let target = leaves
                    .get(o.pointer.as_str())
                    .ok_or_else(|| invalid("missing verified occurrence"))?;
                Ok(OccurrencePair {
                    source: o.pointer.clone(),
                    target: (*target).into(),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let parents = parents
            .into_iter()
            .map(|(source, target)| OccurrencePair {
                source: source.into(),
                target: target.into(),
            })
            .collect::<Vec<_>>();
        let (parents, target_wrappers) = if self.target_wrapper_per_source {
            (Vec::new(), parents)
        } else {
            (parents, Vec::new())
        };
        Ok(AssociationVerification {
            source_field_presence,
            reference_chains: Vec::new(),
            source_sha256,
            context_sha256,
            source_class: self.source.class().into(),
            source_vocabulary_sha256: Some(self.source.source_sha256()),
            pairs,
            parents,
            target_wrappers,
            references,
            target_scope,
            parent_reference: parent_reference.map(|(_, evidence)| evidence),
            source_absent: selected.absent,
            source_empty_collections: selected.empty_collections,
            target_absent: native.absent,
            target_empty_collections: native.empty_collections,
            target_unmatched: native
                .occurrences
                .iter()
                .filter(|o| !seen_targets.contains(o.pointer.as_str()))
                .map(|o| o.pointer.clone())
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Error,
        conversion::{SourceObjectSelector, hash},
        raw_document::RawDocument,
        validation::SchemaCompiler,
    };
    use serde_json::{Value, json};
    const RAW: &[u8]=br#"{"class_uid":2004,"analyses":[{"parameter":"same","observations":[{"value":"curl","count":2},{"value":"curl","count":9007199254740993}]},{"parameter":"same","observations":[{"value":"curl","count":0},{"value":"curl"}]}]}"#;
    const CONTEXT:&[u8]=br#"{"process":[{"name":"same","parent":[{"name":"curl"},{"name":"curl"}]},{"name":"same","parent":[{"name":"curl"},{"name":"curl"}]}]}"#;
    fn selectors() -> Result<
        (
            SourceObjectSelector,
            crate::validation::NativeObjectSelector,
        ),
        Error,
    > {
        let reference = json!({"classes":{"finding":{"uid":2004,"attributes":{"analyses":{"type":"object_t","object_type":"analysis","is_array":true}}}},"objects":{
            "analysis":{"attributes":{"observations":{"type":"object_t","object_type":"observation","is_array":true}}},
            "observation":{"attributes":{"count":{"type":"integer_t"}}}
        }});
        let source = SourceObjectSelector::from_reference(
            &reference,
            "finding",
            &["analyses", "observations"],
        )?;
        let schema=SchemaCompiler::new(Default::default())?.compile(serde_json::from_value(json!({"format_version":1,"fields":{
            "process":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"parent":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}}}}
        }}))?)?;
        Ok((source, schema.object_selector("process.parent")?))
    }
    fn witnesses() -> Vec<TextWitness> {
        vec![
            TextWitness {
                source_depth: 0,
                source_field: "value".into(),
                target_depth: 0,
                target_field: "name".into(),
            },
            TextWitness {
                source_depth: 1,
                source_field: "parameter".into(),
                target_depth: 1,
                target_field: "name".into(),
            },
        ]
    }
    fn plan() -> Result<ObjectAssociationPlan, Error> {
        let (source, target) = selectors()?;
        ObjectAssociationPlan::new(source, target, witnesses())
    }
    fn declaration(raw: &[u8], context: &[u8]) -> AssociationDeclaration {
        AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(context),
            pairs: vec![
                OccurrencePair {
                    source: "/analyses/0/observations/0".into(),
                    target: "/process/0/parent/1".into(),
                },
                OccurrencePair {
                    source: "/analyses/0/observations/1".into(),
                    target: "/process/0/parent/0".into(),
                },
                OccurrencePair {
                    source: "/analyses/1/observations/0".into(),
                    target: "/process/1/parent/0".into(),
                },
                OccurrencePair {
                    source: "/analyses/1/observations/1".into(),
                    target: "/process/1/parent/1".into(),
                },
            ],
        }
    }
    #[test]
    fn duplicate_values_and_absent_counts_require_explicit_distinct_pairs() -> Result<(), Error> {
        let p = plan()?;
        let d = declaration(RAW, CONTEXT);
        let proof = p.verify(RAW, CONTEXT, &d)?;
        assert_eq!(proof.pairs.len(), 4);
        assert_eq!(proof.pairs[0].target, "/process/0/parent/1");
        assert_eq!(proof.pairs[1].target, "/process/0/parent/0");
        assert_eq!(
            proof.parents,
            vec![
                OccurrencePair {
                    source: "/analyses/0".into(),
                    target: "/process/0".into()
                },
                OccurrencePair {
                    source: "/analyses/1".into(),
                    target: "/process/1".into()
                }
            ]
        );
        assert_eq!(proof.source_sha256, hash(RAW));
        assert_eq!(proof.context_sha256, hash(CONTEXT));
        let doc = RawDocument::parse(RAW)?;
        assert_eq!(
            doc.root()
                .get("analyses")
                .and_then(|a| a.at(0))
                .and_then(|a| a.get("observations"))
                .and_then(|a| a.at(1))
                .and_then(|a| a.get("count"))
                .and_then(|v| v.number_token()),
            Some("9007199254740993")
        );
        Ok(())
    }
    #[test]
    fn stale_hashes_include_whitespace_and_neither_document_can_be_substituted() -> Result<(), Error>
    {
        let p = plan()?;
        let d = declaration(RAW, CONTEXT);
        let changed_raw = [RAW, b" "].concat();
        let changed_context = [
            CONTEXT, b"
",
        ]
        .concat();
        assert!(p.verify(&changed_raw, CONTEXT, &d).is_err());
        assert!(p.verify(RAW, &changed_context, &d).is_err());
        let mut stale = d.clone();
        stale.source_sha256 = "0".repeat(64);
        assert!(p.verify(RAW, CONTEXT, &stale).is_err());
        Ok(())
    }
    #[test]
    fn partial_duplicate_foreign_and_noncanonical_pairs_are_refused() -> Result<(), Error> {
        let p = plan()?;
        let base = declaration(RAW, CONTEXT);
        let mut partial = base.clone();
        partial.pairs.pop();
        assert!(p.verify(RAW, CONTEXT, &partial).is_err());
        for (source, target) in [
            ("/analyses/0/observations/1", "/process/0/parent/1"),
            ("/analyses/0/observations/0", "/process/0/parent/0"),
            ("/analyses/00/observations/0", "/process/0/parent/1"),
            ("/analyses/0/observations/0", "/process/00/parent/1"),
            ("/analyses/0/observations/9", "/process/0/parent/1"),
            ("/analyses/0/observations/0", "/process/0/parent/9"),
        ] {
            let mut d = base.clone();
            d.pairs[0] = OccurrencePair {
                source: source.into(),
                target: target.into(),
            };
            assert!(p.verify(RAW, CONTEXT, &d).is_err(), "{source} -> {target}");
        }
        Ok(())
    }
    #[test]
    fn whole_parent_permutations_are_explicit_but_splitting_or_merging_parents_is_refused()
    -> Result<(), Error> {
        let p = plan()?;
        let mut d = declaration(RAW, CONTEXT);
        d.pairs[0].target = "/process/1/parent/1".into();
        d.pairs[1].target = "/process/1/parent/0".into();
        d.pairs[2].target = "/process/0/parent/0".into();
        d.pairs[3].target = "/process/0/parent/1".into();
        let proof = p.verify(RAW, CONTEXT, &d)?;
        assert_eq!(proof.parents[0].target, "/process/1");
        let t = d.pairs[0].target.clone();
        d.pairs[0].target = d.pairs[2].target.clone();
        d.pairs[2].target = t;
        assert!(p.verify(RAW, CONTEXT, &d).is_err());
        let mut target: Value = serde_json::from_slice(CONTEXT)?;
        target["process"][0]["parent"] =
            json!([{"name":"curl"},{"name":"curl"},{"name":"curl"},{"name":"curl"}]);
        target["process"][1]["parent"] = json!([]);
        let bytes = serde_json::to_vec(&target)?;
        let mut merged = declaration(RAW, &bytes);
        for (i, pair) in merged.pairs.iter_mut().enumerate() {
            pair.target = format!("/process/0/parent/{i}");
        }
        assert!(p.verify(RAW, &bytes, &merged).is_err());
        Ok(())
    }
    #[test]
    fn missing_changed_or_nonscalar_witnesses_refuse_after_rebinding_hashes() -> Result<(), Error> {
        let p = plan()?;
        for value in [json!("different"), json!(null), json!(["curl"]), json!(42)] {
            let mut context: Value = serde_json::from_slice(CONTEXT)?;
            context["process"][1]["parent"][1]["name"] = value;
            let bytes = serde_json::to_vec(&context)?;
            let d = declaration(RAW, &bytes);
            assert!(p.verify(RAW, &bytes, &d).is_err());
        }
        let mut source: Value = serde_json::from_slice(RAW)?;
        source["analyses"][1]["parameter"] = json!("changed parent");
        let bytes = serde_json::to_vec(&source)?;
        assert!(
            p.verify(&bytes, CONTEXT, &declaration(&bytes, CONTEXT))
                .is_err()
        );
        source["analyses"][1]["parameter"] = json!("same");
        source["analyses"][1]["observations"][1]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("object required".into()))?
            .remove("value");
        let bytes = serde_json::to_vec(&source)?;
        assert!(
            p.verify(&bytes, CONTEXT, &declaration(&bytes, CONTEXT))
                .is_err()
        );
        Ok(())
    }
    #[test]
    fn empty_selections_are_not_an_exemption_for_wrong_shapes_or_excessive_input()
    -> Result<(), Error> {
        let p = plan()?;
        let raw = br#"{"class_uid":2004,"analyses":[]}"#;
        let context = b"{}";
        let d = AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(context),
            pairs: vec![],
        };
        assert!(p.verify(raw, context, &d)?.pairs.is_empty());
        let bad = br#"{"process":null}"#;
        let d = AssociationDeclaration {
            context_sha256: hash(bad),
            ..d
        };
        assert!(p.verify(raw, bad, &d).is_err());
        let mut d = declaration(RAW, CONTEXT);
        d.pairs = vec![d.pairs[0].clone(); 4097];
        assert!(p.verify(RAW, CONTEXT, &d).is_err());
        let mut d = declaration(RAW, CONTEXT);
        d.pairs[0].source = "x".repeat(1024 * 1024 + 1);
        assert!(p.verify(RAW, CONTEXT, &d).is_err());
        Ok(())
    }
    #[test]
    fn witness_configuration_is_bounded_and_requires_real_owner_depths() -> Result<(), Error> {
        for w in [
            vec![],
            vec![TextWitness {
                source_depth: 2,
                ..witnesses().remove(0)
            }],
            vec![TextWitness {
                target_depth: 2,
                ..witnesses().remove(0)
            }],
            vec![TextWitness {
                source_field: "".into(),
                ..witnesses().remove(0)
            }],
            vec![TextWitness {
                target_field: "name.child".into(),
                ..witnesses().remove(0)
            }],
            vec![witnesses().remove(0); 33],
        ] {
            let (source, target) = selectors()?;
            assert!(ObjectAssociationPlan::new(source, target, w).is_err());
        }
        Ok(())
    }
    #[test]
    fn target_scope_preserves_exhaustive_selected_domain_and_reports_exclusions()
    -> Result<(), Error> {
        let mut context: Value = serde_json::from_slice(CONTEXT)?;
        context["process"][0]["parent"]
            .as_array_mut()
            .ok_or_else(|| invalid("parent array"))?
            .push(json!({"name":"outside"}));
        let context = serde_json::to_vec(&context)?;
        let declaration = declaration(RAW, &context);
        assert!(plan()?.verify(RAW, &context, &declaration).is_err());
        let scoped = plan()?.with_target_text_scope(TargetTextScope {
            field: "name".into(),
            value: "curl".into(),
        })?;
        let verified = scoped.verify(RAW, &context, &declaration)?;
        assert_eq!(verified.pairs.len(), 4);
        let scope = verified
            .target_scope
            .ok_or_else(|| invalid("scope evidence missing"))?;
        assert_eq!(scope.excluded, vec!["/process/0/parent/2"]);
        assert_eq!(scope.scope.value, "curl");
        for kind in ["incomplete", "foreign", "duplicate", "extra"] {
            let mut changed = declaration.clone();
            match kind {
                "incomplete" => {
                    changed.pairs.pop();
                }
                "foreign" => changed.pairs[0].target = "/process/0/parent/2".into(),
                "duplicate" => changed.pairs[1].target = changed.pairs[0].target.clone(),
                _ => changed.pairs.push(changed.pairs[0].clone()),
            }
            assert!(scoped.verify(RAW, &context, &changed).is_err(), "{kind}");
        }
        Ok(())
    }

    #[test]
    fn target_scope_requires_scalar_discriminator_on_every_owner() -> Result<(), Error> {
        let scoped = plan()?.with_target_text_scope(TargetTextScope {
            field: "name".into(),
            value: "curl".into(),
        })?;
        for value in [
            Value::Null,
            json!(1),
            json!(["outside"]),
            json!({"value":"outside"}),
        ] {
            let mut context: Value = serde_json::from_slice(CONTEXT)?;
            context["process"][0]["parent"]
                .as_array_mut()
                .ok_or_else(|| invalid("parent array"))?
                .push(json!({"name":value}));
            let bytes = serde_json::to_vec(&context)?;
            assert!(
                scoped
                    .verify(RAW, &bytes, &declaration(RAW, &bytes))
                    .is_err()
            );
        }
        let mut context: Value = serde_json::from_slice(CONTEXT)?;
        context["process"][0]["parent"]
            .as_array_mut()
            .ok_or_else(|| invalid("parent array"))?
            .push(json!({}));
        let bytes = serde_json::to_vec(&context)?;
        assert!(
            scoped
                .verify(RAW, &bytes, &declaration(RAW, &bytes))
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn target_scope_is_bounded_direct_and_cannot_be_replaced() -> Result<(), Error> {
        for (field, value) in [
            ("".to_owned(), "curl".to_owned()),
            ("name.child".into(), "curl".into()),
            ("n".repeat(129), "curl".into()),
            ("name".into(), "".into()),
            ("name".into(), "x".repeat(1025)),
            ("name".into(), "bad\n".into()),
        ] {
            assert!(
                plan()?
                    .with_target_text_scope(TargetTextScope { field, value })
                    .is_err()
            );
        }
        let scope = TargetTextScope {
            field: "name".into(),
            value: "curl".into(),
        };
        assert!(
            plan()?
                .with_target_text_scope(scope.clone())?
                .with_target_text_scope(scope)
                .is_err()
        );
        let plain = plan()?.verify(RAW, CONTEXT, &declaration(RAW, CONTEXT))?;
        assert!(serde_json::to_value(plain)?.get("target_scope").is_none());
        Ok(())
    }

    #[test]
    fn target_scope_keeps_absence_empty_and_unmatched_owners_distinct() -> Result<(), Error> {
        let scoped = plan()?.with_target_text_scope(TargetTextScope {
            field: "name".into(),
            value: "curl".into(),
        })?;
        for raw in [
            br#"{"class_uid":2004}"#.as_slice(),
            br#"{"class_uid":2004,"analyses":[]}"#.as_slice(),
        ] {
            let context = br#"{"process":[{"name":"unrelated","parent":[{"name":"outside"}]}]}"#;
            let declaration = AssociationDeclaration {
                source_sha256: hash(raw),
                context_sha256: hash(context),
                pairs: vec![],
            };
            let verified = scoped.verify(raw, context, &declaration)?;
            assert_eq!(
                verified.source_absent.len(),
                usize::from(!raw.windows(2).any(|b| b == b"[]"))
            );
            assert_eq!(
                verified.source_empty_collections.len(),
                usize::from(raw.windows(2).any(|b| b == b"[]"))
            );
            assert_eq!(
                verified
                    .target_scope
                    .ok_or_else(|| invalid("scope"))?
                    .excluded,
                vec!["/process/0/parent/0"]
            );
        }
        Ok(())
    }
    #[test]
    fn optional_wrapper_presence_is_reported_and_does_not_hide_present_null() -> Result<(), Error> {
        let reference = json!({"classes":{"test":{"uid":7,"attributes":{"items":{"type":"object_t","object_type":"item","is_array":true}}}},"objects":{"item":{"attributes":{}}}});
        let compiler = SchemaCompiler::new(Default::default())?;
        let schema=compiler.compile(serde_json::from_value(json!({"format_version":1,"fields":{"process":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"parent":{"cardinality":"scalar","fields":{"name":{"cardinality":"scalar"}}}}}}}))?)?;
        let make = || {
            ObjectAssociationPlan::new_target_wrapper_per_source(
                SourceObjectSelector::from_reference(&reference, "test", &["items"])?,
                schema.object_selector("process.parent")?,
                vec![TextWitness {
                    source_depth: 0,
                    source_field: "id".into(),
                    target_depth: 1,
                    target_field: "name".into(),
                }],
            )
        };
        let raw = br#"{"class_uid":7,"items":[{"id":"x"},{"id":"y","values":[]}]}"#;
        let ctx = br#"{"process":[{"name":"y","parent":{"name":"kept"}}]}"#;
        let declare = |source: &[u8], context: &[u8]| AssociationDeclaration {
            source_sha256: hash(source),
            context_sha256: hash(context),
            pairs: vec![OccurrencePair {
                source: "/items/1".into(),
                target: "/process/0/parent".into(),
            }],
        };
        assert!(make()?.verify(raw, ctx, &declare(raw, ctx)).is_err());
        let plan = make()?.with_source_field_presence("values".into())?;
        let proof = plan.verify(raw, ctx, &declare(raw, ctx))?;
        let filtered = proof
            .source_field_presence
            .ok_or_else(|| invalid("presence evidence missing"))?;
        assert_eq!(filtered.field, "values");
        assert_eq!(filtered.excluded, vec!["/items/0"]);
        assert_eq!(proof.target_wrappers.len(), 1);
        // Association selects present null; the value plan must reject its shape.
        let null = br#"{"class_uid":7,"items":[{"id":"x"},{"id":"y","values":null}]}"#;
        assert_eq!(plan.verify(null, ctx, &declare(null, ctx))?.pairs.len(), 1);
        let blank = br#"{"class_uid":7,"items":[{"id":"x"},{"id":"  ","values":[]}]}"#;
        let blank_ctx = br#"{"process":[{"name":"  ","parent":{}}]}"#;
        assert!(
            plan.verify(blank, blank_ctx, &declare(blank, blank_ctx))
                .is_err()
        );
        let extra = br#"{"process":[{"name":"y","parent":{}},{"name":"x","parent":{}}]}"#;
        assert!(plan.verify(raw, extra, &declare(raw, extra)).is_err());
        Ok(())
    }
}

#[cfg(test)]
#[path = "association_field_reference_tests.rs"]
mod field_pointer_tests;

#[cfg(test)]
#[path = "associations/preserved_target_tests.rs"]
mod preserved_target_tests;
