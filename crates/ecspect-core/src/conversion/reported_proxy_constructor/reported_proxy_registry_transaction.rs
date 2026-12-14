//! Prepare and qualify the guarded Proxy append through the SDK.
use super::super::{
    AssociationDeclaration, Error, FreshRecordPreconditions, Refusal, hash, invalid,
};
use super::reported_proxy_registry_associations::Owners;
use super::reported_proxy_registry_source::{Selection, Source};
use crate::{
    conversion::anchored_records::{FreshLinkedRecordResult, RecordPair},
    raw_document::{Kind, Limits, RawDocument, RawNode},
    validation::{TreeConstruction, ValidationPlan, resolve_pointer},
};
use serde_json::Value;
use std::collections::BTreeMap;

const ROOT: &str = "/ecspect/target/network_proxy/primary_ref";

pub(super) struct Prepared {
    source: Source,
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        targets: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let source = Source::compile(reference, class)?;
        if targets.is_empty() {
            return Err(invalid("Proxy projection requires a native target route"));
        }
        let expected = TreeConstruction {
            tree: "proxy_addresses",
            root_reference: "ecspect.target.network_proxy.primary_ref",
            collection: "related",
            discriminator: "ecspect.proxy.context",
            variant: "proxy_address",
            child_reference: "ecspect.proxy.owned_next_ref",
        };
        for target in targets {
            target.check_tree_construction(&expected)?;
        }
        Ok(Self { source })
    }

    pub(super) fn project(
        &self,
        (raw, context): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        target: &ValidationPlan,
        associations: &BTreeMap<String, AssociationDeclaration>,
        construct: impl FnOnce(
            &RawDocument<'_>,
            &Selection<'_>,
            Owners<'_>,
        ) -> Result<FreshLinkedRecordResult, Refusal>,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        let limit = Limits::default().max_bytes;
        if raw.len().max(context.len()).max(staged.len()) > limit {
            return Err(Refusal::OutputLimit);
        }
        if proof.source_sha256 != hash(raw) || proof.context_sha256 != hash(context) {
            return Err(Refusal::Association);
        }
        let raw = RawDocument::parse(raw).map_err(|_| Refusal::SourceValue)?;
        let context = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if !context.root().same_value(staged.root()) || !target.validate(&context).structure_valid()
        {
            return Err(Refusal::ContextShape);
        }
        let selection = self.source.select(&raw).map_err(|_| Refusal::SourceValue)?;
        let owners = Owners::bind(&selection, context.root(), proof, associations)?;
        let mut result = FreshLinkedRecordResult {
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: String::new(),
            candidate: context
                .write_compact()
                .map_err(|_| Refusal::Representation)?,
            roots: Vec::new(),
            fields: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: Vec::new(),
            absent: selection.absent.clone(),
            empty_collections: Vec::new(),
        };
        if !selection.relay.is_empty() {
            if resolve_pointer(context.root(), ROOT).is_some() {
                return Err(Refusal::TargetConflict);
            }
            result = construct(&context, &selection, owners)?;
            let candidate = RawDocument::parse(result.candidate.as_bytes())
                .map_err(|_| Refusal::OutputLimit)?;
            result.roots = appended_relays(&selection, context.root(), candidate.root())?;
            if !target.validate(&candidate).structure_valid() {
                return Err(Refusal::TargetInvalid);
            }
            result.absent = selection.absent;
        }
        result.source_sha256.clone_from(&proof.source_sha256);
        result.context_sha256.clone_from(&proof.context_sha256);
        result.candidate_sha256 = hash(result.candidate.as_bytes());
        Ok(result)
    }
}

fn appended_relays(
    source: &Selection<'_>,
    original: RawNode<'_>,
    candidate: RawNode<'_>,
) -> Result<Vec<RecordPair>, Refusal> {
    let prior = original.get("related");
    let size = match prior {
        None => 0,
        Some(value) if value.kind() == Kind::Object => 1,
        Some(value) => value.items().ok_or(Refusal::ContextShape)?.len(),
    };
    let pool = candidate.get("related").ok_or(Refusal::TargetInvalid)?;
    let length = pool.items().ok_or(Refusal::TargetInvalid)?.len();
    if length != size.saturating_add(source.relay.len()) {
        return Err(Refusal::Association);
    }
    if let Some(prior) = prior {
        if prior.kind() == Kind::Object {
            if pool.at(0).is_none_or(|value| !value.same_value(prior)) {
                return Err(Refusal::TargetConflict);
            }
        } else if prior
            .items()
            .into_iter()
            .flatten()
            .enumerate()
            .any(|(i, before)| pool.at(i).is_none_or(|value| !value.same_value(before)))
        {
            return Err(Refusal::TargetConflict);
        }
    }
    let mut pointer = resolve_pointer(candidate, ROOT)
        .and_then(RawNode::string)
        .ok_or(Refusal::Association)?;
    let mut pairs = Vec::with_capacity(source.relay.len());
    for (offset, record) in source.relay.iter().enumerate() {
        let index = size + offset;
        let expected = format!("/related/{index}");
        if pointer != expected {
            return Err(Refusal::Association);
        }
        let proxy = pool
            .at(index)
            .and_then(|row| row.get("ecspect"))
            .and_then(|row| row.get("proxy"))
            .ok_or(Refusal::Association)?;
        if proxy.get("context").and_then(RawNode::string) != Some("proxy_address") {
            return Err(Refusal::Association);
        }
        let previous = proxy.get("previous_ref");
        if offset == 0 {
            if previous.is_some() {
                return Err(Refusal::Association);
            }
        } else if previous.and_then(RawNode::string)
            != Some(format!("/related/{}", index - 1).as_str())
        {
            return Err(Refusal::Association);
        }
        pairs.push(RecordPair {
            source: record.pointer.clone(),
            target: expected,
        });
        let child = proxy.get("owned_next_ref");
        if offset + 1 == source.relay.len() {
            if child.is_some() {
                return Err(Refusal::Association);
            }
        } else {
            pointer = child
                .and_then(RawNode::string)
                .ok_or(Refusal::Association)?;
        }
    }
    Ok(pairs)
}
