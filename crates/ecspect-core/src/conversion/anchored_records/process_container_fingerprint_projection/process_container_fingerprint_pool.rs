//! Plan a bounded append to the shared related hash pool.
use super::super::process_audit_user_placement::AuditUserPlacement;
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Edit {
    InsertRelated,
    InsertHashes,
    AppendHashes,
    AppendRelated,
}

pub(super) struct Batch {
    pub(super) edit: Edit,
    pub(super) payload: Value,
    pub(super) pointers: [Option<String>; 2],
}

pub(super) fn prepare(
    context: RawNode<'_>,
    hashes: [Option<&str>; 2],
    budget: &mut usize,
) -> Result<Option<Batch>, Refusal> {
    let count = hashes.iter().flatten().count();
    if count == 0 {
        return Ok(None);
    }
    let placement = AuditUserPlacement::for_context(context, "related", "hash")?;
    let (edit, start) = match placement {
        AuditUserPlacement::NewRelatedObject => (Edit::InsertRelated, 0),
        AuditUserPlacement::NewUserArray => (Edit::InsertHashes, 0),
        AuditUserPlacement::AppendUser(index) => (Edit::AppendHashes, index),
        AuditUserPlacement::AppendRelatedObject(_) => (Edit::AppendRelated, 0),
    };
    let end = start.checked_add(count).ok_or(Refusal::OutputLimit)?;
    charge(budget, end * size_of::<&str>() + 96)?;
    let mut values = Vec::with_capacity(end);
    if edit == Edit::AppendHashes {
        let old = context
            .get("related")
            .and_then(|related| related.get("hash"))
            .and_then(|hash| hash.items())
            .ok_or(Refusal::ContextShape)?;
        for value in old {
            let hash = value.string().ok_or(Refusal::ContextShape)?;
            charge(budget, hash.len() + 16)?;
            values.push(hash);
        }
    }
    for hash in hashes.iter().flatten() {
        charge(budget, hash.len() + 16)?;
        values.push(*hash);
    }
    let pointer = placement.pointer("related", "hash");
    let (prefix, _) = pointer.rsplit_once('/').ok_or(Refusal::Representation)?;
    charge(budget, count * (prefix.len() + 48))?;
    let mut index = start..end;
    let pointers =
        hashes.map(|hash| hash.and_then(|_| index.next().map(|slot| format!("{prefix}/{slot}"))));
    let payload = if matches!(edit, Edit::InsertRelated | Edit::AppendRelated) {
        json!({"hash":values})
    } else {
        json!(values)
    };
    Ok(Some(Batch {
        edit,
        payload,
        pointers,
    }))
}

fn charge(available: &mut usize, amount: usize) -> Result<(), Refusal> {
    *available = available.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}
