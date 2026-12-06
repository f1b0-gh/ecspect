//! Authored ownership proofs read original inputs before shared-pool construction.
use super::*;
use crate::{
    conversion::{ObjectAssociationPlan, SourceObjectSelector, TargetParentReference, TextWitness},
    validation::{
        NativeObjectSelector, NativeReferenceChain, NativeReferenceLink, resolve_pointer,
    },
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceOwnedOwner {
    pub id: String,
    pub association_id: String,
    pub source_path: Vec<String>,
    pub source_object: String,
    pub source_field: String,
    pub target_owner: String,
    pub source_identity: String,
    pub target_identity: String,
    pub target_identity_array: bool,
    pub reference_owner: bool,
    pub event_reference: String,
    pub event_binding: String,
    pub parent: Option<SourceOwnedParent>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceOwnedParent {
    pub membership: TargetParentReference,
    pub source_identity: String,
    pub anchor: String,
    pub links: Vec<NativeReferenceLink>,
    pub target_identity: String,
}
fn path(value: &str) -> bool {
    value.len() <= 1024
        && value.split('.').count() <= 16
        && value.split('.').all(super::super::contract::name)
}
fn pointer(value: &str) -> String {
    format!("/{}", value.replace('.', "/"))
}
fn independent(read: &str, writers: &[String]) -> Result<(), Error> {
    if writers
        .iter()
        .any(|w| super::super::record_groups::overlaps(read, w))
    {
        return Err(invalid(
            "source-owned identity or parent proof overlaps a projection writer",
        ));
    }
    Ok(())
}
fn source_text(reference: &Value, owner: &str, field: &str) -> Result<(), Error> {
    let attr = &reference["objects"][owner]["attributes"][field];
    if !super::super::source_text::text_type(reference, attr)
        || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        || attr.get("enum").is_some()
    {
        return Err(invalid(
            "source-owned identity requires declared scalar source text",
        ));
    }
    Ok(())
}
impl SourceOwnedOwner {
    pub(super) fn source_path(&self) -> String {
        format!("{}.{}", self.source_path.join("."), self.source_field)
    }
    pub(super) fn check(&self) -> Result<(), Error> {
        if [
            &self.id,
            &self.association_id,
            &self.source_object,
            &self.source_field,
            &self.source_identity,
            &self.target_identity,
            &self.event_binding,
        ]
        .into_iter()
        .any(|s| !super::super::contract::name(s))
            || self.source_path.is_empty()
            || self.source_path.len() > 16
            || self
                .source_path
                .iter()
                .any(|s| !super::super::contract::name(s))
            || !path(&self.target_owner)
            || !path(&self.event_reference)
        {
            return Err(invalid("bounded source-owned owner declaration required"));
        }
        if let Some(parent) = &self.parent
            && (!super::super::contract::name(&parent.source_identity)
                || !super::super::contract::name(&parent.target_identity)
                || !path(&parent.anchor)
                || parent.links.is_empty()
                || parent.links.len() > 8)
        {
            return Err(invalid("bounded source-owned parent identity required"));
        }
        Ok(())
    }
}
pub(super) struct PreparedOwner {
    pub records: source_owned::Prepared,
    association: ObjectAssociationPlan,
    fixed_owner: Option<String>,
    parent: Option<PreparedParent>,
}
struct PreparedParent {
    source: SourceObjectSelector,
    source_identity: String,
    anchor: NativeObjectSelector,
    chain: NativeReferenceChain,
}
#[derive(Debug, Serialize)]
pub struct OwnerIdentityProof {
    pub source: String,
    pub target: String,
    pub references: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct SourceOwnedOwnerResult {
    pub id: String,
    pub association_id: String,
    pub verification: super::super::AssociationVerification,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_identity: Option<OwnerIdentityProof>,
    /// Exact projected collections, including explicitly empty arrays.
    pub source_collections: Vec<String>,
}
impl PreparedOwner {
    pub(super) fn compile(
        decl: &SourceOwnedOwner,
        group: &SourceOwnedGroup,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
        writers: &[String],
        catalogue: Option<&crate::catalogue::Catalogue>,
    ) -> Result<Self, Error> {
        decl.check()?;
        let path = decl
            .source_path
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let source = SourceObjectSelector::from_reference(reference, class, &path)?;
        if source.object_type() != decl.source_object {
            return Err(invalid(
                "source-owned owner object differs from source selector",
            ));
        }
        super::collection(
            &reference["objects"][&decl.source_object]["attributes"][&decl.source_field],
            &group.records,
        )?;
        source_text(reference, &decl.source_object, &decl.source_identity)?;
        let target = native.object_selector(&decl.target_owner)?;
        let identity = format!("{}.{}", decl.target_owner, decl.target_identity);
        if !(if decl.target_identity_array {
            native.occurrence_text_array(&identity)
        } else {
            native.occurrence_scalar(&identity, true)
        }) {
            return Err(invalid(
                "source-owned native identity type or cardinality differs",
            ));
        }
        independent(&identity, writers)?;
        let fixed_owner = if decl.reference_owner {
            None
        } else {
            if !source.is_singleton() || !target.admits_scalar_path() {
                return Err(invalid(
                    "fixed source-owned reference requires scalar source and native owner",
                ));
            }
            Some(pointer(&decl.target_owner))
        };
        let witnesses = vec![TextWitness {
            source_depth: 0,
            source_field: decl.source_identity.clone(),
            target_depth: 0,
            target_field: decl.target_identity.clone(),
        }];
        let (association, parent) = if let Some(parent) = &decl.parent {
            let parent_path = path
                .get(..path.len().saturating_sub(1))
                .filter(|p| !p.is_empty())
                .ok_or_else(|| invalid("source-owned parent path required"))?;
            let source_parent =
                SourceObjectSelector::from_reference(reference, class, parent_path)?;
            source_text(
                reference,
                source_parent.object_type(),
                &parent.source_identity,
            )?;
            let target_parent = native.object_selector(&parent.membership.owner)?;
            let refs = format!(
                "{}.{}",
                parent.membership.owner, parent.membership.references
            );
            if !native.occurrence_text_array(&refs) {
                return Err(invalid(
                    "source-owned parent membership requires a native text array",
                ));
            }
            independent(&refs, writers)?;
            if let Some(scope) = &parent.membership.scope {
                let field = format!("{}.{}", parent.membership.owner, scope.field);
                if !native.occurrence_scalar(&field, true) {
                    return Err(invalid(
                        "source-owned parent scope requires native scalar text",
                    ));
                }
                independent(&field, writers)?;
            }
            let chain = NativeReferenceChain::compile_owner_field(
                native,
                &parent.anchor,
                &parent.links,
                &parent.target_identity,
            )?;
            let anchor = native.object_selector(&parent.anchor)?;
            if !anchor.is_singleton() {
                return Err(invalid(
                    "source-owned parent identity anchor must be singleton",
                ));
            }
            let mut current = parent.anchor.as_str();
            for link in &parent.links {
                independent(&format!("{current}.{}", link.reference), writers)?;
                if let Some((field, _)) = &link.scope {
                    independent(&format!("{}.{}", link.owner, field), writers)?;
                }
                current = &link.owner;
            }
            independent(&format!("{current}.{}", parent.target_identity), writers)?;
            for field in chain.source_condition_fields() {
                independent(&field, writers)?;
            }
            let association = ObjectAssociationPlan::new_with_target_parent_reference(
                source,
                target,
                witnesses,
                SourceObjectSelector::from_reference(reference, class, parent_path)?,
                target_parent,
                parent.membership.clone(),
            )?;
            (
                association,
                Some(PreparedParent {
                    source: source_parent,
                    source_identity: parent.source_identity.clone(),
                    anchor,
                    chain,
                }),
            )
        } else {
            (ObjectAssociationPlan::new(source, target, witnesses)?, None)
        };
        let association = association
            .with_unique_identifier_witness(0, decl.target_identity_array)?
            .with_preserved_target_owners()?
            .with_source_field_presence(decl.source_field.clone())?;
        let mut records = group.records.clone();
        records["event_reference"] = Value::String(decl.event_reference.clone());
        records["event_binding"] = Value::String(decl.event_binding.clone());
        let records =
            source_owned::Prepared::compile_with_catalogue(&records, reference, native, catalogue)?;
        let records = if decl.reference_owner {
            records.with_owner(native, &decl.target_owner)?
        } else {
            records
        };
        Ok(Self {
            records,
            association,
            fixed_owner,
            parent,
        })
    }
    pub(super) fn verify(
        &self,
        decl: &SourceOwnedOwner,
        originals: &Originals<'_, '_>,
        declarations: &BTreeMap<String, super::super::AssociationDeclaration>,
    ) -> Result<SourceOwnedOwnerResult, Refusal> {
        let source = originals.source;
        let context = originals.context;
        let supplied = declarations
            .get(&decl.association_id)
            .ok_or(Refusal::Association)?;
        let verification = self
            .association
            .verify(originals.source_bytes, originals.context_bytes, supplied)
            .map_err(|_| Refusal::Association)?;
        if let Some(fixed) = &self.fixed_owner
            && verification.pairs.iter().any(|pair| &pair.target != fixed)
        {
            return Err(Refusal::Association);
        }
        let parent_identity = if let Some(parent) = &self.parent {
            if verification.pairs.is_empty() {
                None
            } else {
                let selected = parent
                    .source
                    .select(source)
                    .map_err(|_| Refusal::Association)?;
                let anchors = parent
                    .anchor
                    .select(context)
                    .map_err(|_| Refusal::Association)?;
                let owner = selected
                    .occurrences
                    .first()
                    .filter(|_| selected.occurrences.len() == 1)
                    .ok_or(Refusal::Association)?;
                let anchor = anchors
                    .occurrences
                    .first()
                    .filter(|_| anchors.occurrences.len() == 1)
                    .ok_or(Refusal::Association)?;
                let identity = owner
                    .value
                    .get(&parent.source_identity)
                    .and_then(|n| n.string())
                    .filter(|s| !s.is_empty())
                    .ok_or(Refusal::Association)?;
                let resolved = parent
                    .chain
                    .resolve(context, &anchor.pointer)
                    .map_err(|_| Refusal::Association)?;
                if resolved.value.and_then(|n| n.string()) != Some(identity) {
                    return Err(Refusal::Association);
                }
                Some(OwnerIdentityProof {
                    source: format!("{}/{}", owner.pointer, parent.source_identity),
                    target: resolved.pointer,
                    references: resolved.references,
                })
            }
        } else {
            None
        };
        let source_collections = verification
            .pairs
            .iter()
            .map(|pair| format!("{}/{}", pair.source, decl.source_field))
            .collect();
        Ok(SourceOwnedOwnerResult {
            id: decl.id.clone(),
            association_id: decl.association_id.clone(),
            verification,
            parent_identity,
            source_collections,
        })
    }
    pub(super) fn project(
        &self,
        decl: &SourceOwnedOwner,
        source: crate::raw_document::RawNode<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
        owner: &str,
    ) -> Result<super::super::SourceOwnedRecordResult, Refusal> {
        if decl.reference_owner {
            self.records
                .project_at(source, context, native, Some(owner))
        } else {
            self.records.project(source, context, native)
        }
    }
}
pub(super) fn source_collection<'a>(
    source: crate::raw_document::RawNode<'a>,
    path: &str,
) -> Result<crate::raw_document::RawNode<'a>, Refusal> {
    resolve_pointer(source, path).ok_or(Refusal::SourceValue)
}
