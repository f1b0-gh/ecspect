//! Render a reported Image path on a native File occurrence without guessing a name.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};

pub(crate) const ROLE: &str = "container_image_file";

pub(super) struct PathFacts {
    pub(super) file: Value,
    pub(super) reference: String,
}

pub(super) fn stage(
    reported: RawNode<'_>,
    pointer: &str,
    budget: &mut usize,
) -> Result<PathFacts, Refusal> {
    let path = reported
        .string()
        .filter(|text| !text.is_empty() && !text.contains('\0'))
        .ok_or(Refusal::SourceValue)?;
    *budget = budget
        .checked_sub(path.len() + pointer.len() + 96)
        .ok_or(Refusal::OutputLimit)?;
    Ok(PathFacts {
        file: json!({"path":path,"ecspect":{"context":{"role":ROLE}}}),
        reference: format!("{pointer}/path"),
    })
}
