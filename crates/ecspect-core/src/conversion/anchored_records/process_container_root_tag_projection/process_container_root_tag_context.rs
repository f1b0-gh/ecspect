//! Commit an ordered two-owner label plan using native insert and append edits.
use super::{LabelValues, charge};
use crate::conversion::Refusal;
use crate::packages::transition::edit::{self, LocatedEdit, Segment};
use crate::raw_document::{RawDocument, RawNode};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) fn render(
    context: RawNode<'_>,
    entries: &BTreeMap<&str, LabelValues<'_>>,
    budget: &mut usize,
) -> Result<Option<String>, Refusal> {
    let mut payload = serde_json::Map::new();
    let mut inserts = Vec::new();
    let mut appends = Vec::new();
    for (name, entry) in entries {
        let target = [Segment::Key("labels"), Segment::Key(name)];
        match &entry.prefix {
            None => inserts.push(target),
            Some(_) if entry.added.is_empty() => continue,
            Some(_) => appends.push(target),
        }
        payload.insert(
            (*name).into(),
            json!(
                entry
                    .prefix
                    .iter()
                    .flatten()
                    .chain(&entry.added)
                    .collect::<Vec<_>>()
            ),
        );
    }
    if inserts.is_empty() && appends.is_empty() {
        return Ok(None);
    }
    let encoded =
        crate::conversion::reference_value_groups::bounded_json(&Value::Object(payload), *budget)?;
    charge(budget, encoded.len())?;
    let document = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::Representation)?;
    let inserted = if inserts.is_empty() {
        None
    } else {
        let output = edit::render_at(context, &label_edits(&inserts, document.root())?)
            .map_err(|_| Refusal::ContextShape)?
            .ok_or(Refusal::OutputLimit)?;
        charge(budget, output.len())?;
        Some(output)
    };
    if appends.is_empty() {
        return Ok(inserted);
    }
    let staged = inserted
        .as_ref()
        .map(|text| RawDocument::parse(text.as_bytes()))
        .transpose()
        .map_err(|_| Refusal::Representation)?;
    let root = staged.as_ref().map(RawDocument::root).unwrap_or(context);
    let output = edit::render_text_appends_at(root, &label_edits(&appends, document.root())?)
        .map_err(|_| Refusal::ContextShape)?
        .ok_or(Refusal::OutputLimit)?;
    charge(budget, output.len())?;
    Ok(Some(output))
}

fn label_edits<'data, 'path>(
    paths: &'path [[Segment<'path>; 2]],
    payload: RawNode<'data>,
) -> Result<Vec<LocatedEdit<'data, 'path>>, Refusal> {
    paths
        .iter()
        .map(|path| {
            let [_, Segment::Key(key)] = path else {
                return Err(Refusal::Representation);
            };
            let value = payload.get(key).ok_or(Refusal::Representation)?;
            Ok(LocatedEdit {
                target: path.as_slice(),
                value,
            })
        })
        .collect()
}
