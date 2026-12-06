//! Recover linked records only from the original owner's references.
use super::*;
use crate::validation::{NativeLinkedRecord, resolve_pointer};

pub(super) fn can_attach_to_existing(declaration: &AnchoredLinkedRecord) -> bool {
    declaration
        .inline_reference
        .as_ref()
        .is_some_and(|reference| {
            reference.target_backlink.is_some() && reference.replays_original()
        })
}

pub(super) fn original_scalar<'a>(
    declaration: &AnchoredLinkedRecord,
    plan: &ValidationPlan,
    document: &'a RawDocument<'_>,
    owner: &str,
    member: &str,
    source_present: bool,
    budget: &mut usize,
) -> Result<Option<Vec<NativeLinkedRecord<'a>>>, Refusal> {
    let Some(original) = resolve_pointer(document.root(), owner) else {
        return Ok(None);
    };
    if original.kind() != Kind::Object {
        return Err(Refusal::Association);
    }
    let reference = match (fields::lookup(original, member)?, source_present) {
        (Some(reference), true) => reference,
        (None, false) => return Ok(Some(Vec::new())),
        (Some(_), false) => return Err(Refusal::TargetWithoutSource),
        (None, true) if can_attach_to_existing(declaration) => return Ok(None),
        (None, true) => return Err(Refusal::Association),
    };
    let pointer = reference.string().ok_or(Refusal::Association)?;
    charge(
        budget,
        owner.len() + member.len() + pointer.len() + declaration.target_collection.len() + 128,
    )?;
    let source = format!("{owner}/{}", member.replace('.', "/"));
    let pool = format!("/{}/", declaration.target_collection.replace('.', "/"));
    let index = pointer.strip_prefix(&pool).ok_or(Refusal::Association)?;
    if index.is_empty() || !index.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Refusal::Association);
    }
    let target = resolve_pointer(document.root(), pointer)
        .filter(|target| target.kind() == Kind::Object)
        .ok_or(Refusal::Association)?;
    plan.verify_constructed_inline_links(&declaration.binding, &[(&source, pointer)], document)
        .map_err(|_| Refusal::Association)?;
    if plan.has_competing_inline_reference(document, &source, pointer) {
        return Err(Refusal::Association);
    }
    Ok(Some(vec![NativeLinkedRecord {
        link_pointer: source,
        target_pointer: pointer,
        target,
    }]))
}

pub(super) fn original_list<'a>(
    declaration: &AnchoredLinkedRecord,
    plan: &ValidationPlan,
    document: &'a RawDocument<'_>,
    owner: &str,
    member: &str,
    source_count: Option<usize>,
    budget: &mut usize,
) -> Result<Option<Vec<NativeLinkedRecord<'a>>>, Refusal> {
    let Some(original) = resolve_pointer(document.root(), owner) else {
        return Ok(None);
    };
    if original.kind() != Kind::Object {
        return Err(Refusal::Association);
    }
    let (reference, count) = match (fields::lookup(original, member)?, source_count) {
        (Some(reference), Some(count)) => (reference, count),
        (None, None) => return Ok(Some(Vec::new())),
        (Some(_), None) => return Err(Refusal::TargetWithoutSource),
        (None, Some(_)) if can_attach_to_existing(declaration) => return Ok(None),
        (None, Some(_)) => return Err(Refusal::Association),
    };
    let values = reference.items().ok_or(Refusal::Association)?;
    if values.len() != count {
        return Err(Refusal::Association);
    }
    if count > 4096 {
        return Err(Refusal::OutputLimit);
    }
    charge(
        budget,
        owner.len() + member.len() + declaration.target_collection.len() + 96,
    )?;
    let reference_root = format!("{owner}/{}", member.replace('.', "/"));
    let pool = format!("/{}/", declaration.target_collection.replace('.', "/"));
    let mut records = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, value) in values.enumerate() {
        let pointer = value.string().ok_or(Refusal::Association)?;
        charge(budget, reference_root.len() + pointer.len() + 128)?;
        let index_in_pool = pointer.strip_prefix(&pool).ok_or(Refusal::Association)?;
        if index_in_pool.is_empty()
            || !index_in_pool.bytes().all(|byte| byte.is_ascii_digit())
            || !seen.insert(pointer)
        {
            return Err(Refusal::Association);
        }
        let target = resolve_pointer(document.root(), pointer)
            .filter(|target| target.kind() == Kind::Object)
            .ok_or(Refusal::Association)?;
        records.push(NativeLinkedRecord {
            link_pointer: format!("{reference_root}/{index}"),
            target_pointer: pointer,
            target,
        });
    }
    if !records.is_empty() {
        let expected = records
            .iter()
            .map(|record| (record.link_pointer.as_str(), record.target_pointer))
            .collect::<Vec<_>>();
        plan.verify_constructed_inline_links(&declaration.binding, &expected, document)
            .map_err(|_| Refusal::Association)?;
    }
    Ok(Some(records))
}
