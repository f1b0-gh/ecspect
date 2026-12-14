//! Inline references on a fresh scalar and its separately admitted direct Process parent.
use super::*;

pub(super) fn scalar_inline_scope(path: &str, owner: &str) -> Option<Option<&'static str>> {
    if path == "process" && owner == "/process/parent" {
        return Some(Some("parent"));
    }
    (format!("/{}", path.replace('.', "/")) == owner).then_some(None)
}

pub(super) fn write_inline_value(
    encoded: &mut String,
    child: Option<&str>,
    leaf: &str,
    references: &(impl serde::Serialize + ?Sized),
    budget: &mut usize,
) -> Result<(), Refusal> {
    let original = parse(encoded)?;
    let root = original.root();
    let owner = if let Some(child) = child {
        root.get(child)
            .filter(|value| value.kind() == Kind::Object)
            .ok_or(Refusal::Association)?
    } else {
        root
    };
    if fields::lookup(owner, leaf)?.is_some() {
        return Err(Refusal::TargetConflict);
    }
    let reference = serde_json::to_string(references).map_err(|_| Refusal::Representation)?;
    let value = parse(&reference)?;
    let path: Vec<_> = child
        .into_iter()
        .chain(leaf.split('.'))
        .map(Segment::Key)
        .collect();
    let updated = edit::render_at(
        root,
        &[LocatedEdit {
            value: value.root(),
            target: &path,
        }],
    )
    .map_err(|_| Refusal::Representation)?
    .ok_or(Refusal::OutputLimit)?;
    charge(budget, updated.len())?;
    *encoded = updated;
    Ok(())
}
