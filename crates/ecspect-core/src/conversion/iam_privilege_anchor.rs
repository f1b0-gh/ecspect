//! Establish the original permission grant for one analyzed privilege.
use crate::{conversion::Refusal, raw_document::RawNode, validation::resolve_pointer};
use std::collections::BTreeMap;

const GRANT_PREFIX: &str = "/event/ecspect/analyzed_permissions/";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Binding<'a> {
    pub(super) role: &'a str,
    pub(super) owner: &'a str,
    pub(super) permission: &'a str,
}

struct Witness<'a> {
    binding: Binding<'a>,
    grant: &'a str,
    record: RawNode<'a>,
    owner: RawNode<'a>,
}

pub(super) struct Prepared<'a> {
    bindings: BTreeMap<&'a str, Binding<'a>>,
}

impl<'a> Prepared<'a> {
    pub(super) fn bind(&self, name: &str) -> Result<Binding<'a>, Refusal> {
        self.bindings
            .get(name)
            .copied()
            .ok_or(Refusal::SourceContextIdentity)
    }
}

/// Both records must already have passed the selected plan. That plan binds
/// the grant's variant and checks that its value belongs to the referenced owner.
pub(super) fn prepare<'a>(
    original: RawNode<'a>,
    staged: RawNode<'_>,
    analysis_index: usize,
) -> Result<Prepared<'a>, Refusal> {
    let before = grants(original, analysis_index)?;
    let after = grants(staged, analysis_index)?;
    let mut owners = BTreeMap::new();
    let mut bindings = BTreeMap::new();
    for (name, witness) in before {
        let (Some(before), Some(Some(after))) = (witness, after.get(name)) else {
            continue;
        };
        if before.binding == after.binding
            && before.grant == after.grant
            && before.record.same_value(after.record)
            && *owners
                .entry(before.binding.owner)
                .or_insert_with(|| before.owner.same_value(after.owner))
        {
            bindings.insert(name, before.binding);
        }
    }
    Ok(Prepared { bindings })
}

fn grants(root: RawNode<'_>, index: usize) -> Result<BTreeMap<&str, Option<Witness<'_>>>, Refusal> {
    let refs = root
        .get("event")
        .and_then(|event| event.get("ecspect"))
        .and_then(|event| event.get("permission_analysis"))
        .and_then(|analysis| analysis.at(index))
        .and_then(|row| row.get("grant_refs"))
        .ok_or(Refusal::SourceContextIdentity)?;
    let refs = refs.items().ok_or(Refusal::ContextShape)?;
    if refs.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    let mut values = BTreeMap::new();
    for grant in refs {
        let grant = grant.string().ok_or(Refusal::ContextShape)?;
        if !grant
            .strip_prefix(GRANT_PREFIX)
            .is_some_and(|suffix| !suffix.contains('/'))
        {
            return Err(Refusal::ContextShape);
        }
        let record = resolve_pointer(root, grant).ok_or(Refusal::ContextShape)?;
        let role = text(record, "binding")?;
        let owner = text(record, "owner_ref")?;
        let permission = text(record, "value_ref")?;
        if !permission
            .strip_prefix(owner)
            .is_some_and(|suffix| suffix.starts_with('/'))
        {
            return Err(Refusal::ContextShape);
        }
        let owner_record = resolve_pointer(root, owner).ok_or(Refusal::ContextShape)?;
        let value = resolve_pointer(root, permission)
            .and_then(RawNode::string)
            .ok_or(Refusal::ContextShape)?;
        values
            .entry(value)
            .and_modify(|entry| *entry = None)
            .or_insert(Some(Witness {
                binding: Binding {
                    role,
                    owner,
                    permission,
                },
                grant,
                record,
                owner: owner_record,
            }));
    }
    Ok(values)
}

fn text<'a>(record: RawNode<'a>, field: &str) -> Result<&'a str, Refusal> {
    record
        .get(field)
        .and_then(RawNode::string)
        .ok_or(Refusal::ContextShape)
}
