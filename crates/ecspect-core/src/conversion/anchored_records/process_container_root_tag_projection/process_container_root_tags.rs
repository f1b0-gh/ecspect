//! Allocate root label values in source order without moving existing references.
use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};
use std::collections::{BTreeMap, btree_map::Entry};

pub(super) struct Batch<'a> {
    pub(super) entries: BTreeMap<&'a str, LabelValues<'a>>,
    pub(super) rows: [Option<Value>; 2],
}

pub(super) struct LabelValues<'a> {
    pub(super) prefix: Option<Vec<&'a str>>,
    pub(super) added: Vec<&'a str>,
}

struct Dictionary<'a> {
    original: Option<RawNode<'a>>,
    entries: BTreeMap<&'a str, LabelValues<'a>>,
}

pub(super) fn prepare<'a>(
    source: [Option<RawNode<'a>>; 2],
    context: RawNode<'a>,
    budget: &mut usize,
) -> Result<Option<Batch<'a>>, Refusal> {
    if source.iter().all(Option::is_none) {
        return Ok(None);
    }
    let original = context.get("labels");
    if original.is_some_and(|labels| labels.members().is_none()) {
        return Err(Refusal::ContextShape);
    }
    let mut dictionary = Dictionary {
        original,
        entries: BTreeMap::new(),
    };
    let [first, second] = source;
    let rows = [
        first
            .map(|tags| dictionary.tags(tags, budget))
            .transpose()?,
        second
            .map(|tags| dictionary.tags(tags, budget))
            .transpose()?,
    ];
    Ok(Some(Batch {
        entries: dictionary.entries,
        rows,
    }))
}

impl<'a> Dictionary<'a> {
    fn tags(&mut self, reported: RawNode<'a>, budget: &mut usize) -> Result<Value, Refusal> {
        let tags = reported.items().ok_or(Refusal::SourceValue)?;
        charge(budget, tags.len().saturating_mul(96).saturating_add(32))?;
        tags.map(|tag| self.tag(tag, budget))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array)
    }

    fn tag(&mut self, tag: RawNode<'a>, budget: &mut usize) -> Result<Value, Refusal> {
        if tag
            .members()
            .ok_or(Refusal::SourceValue)?
            .any(|(name, _)| !matches!(name, "name" | "value" | "values"))
        {
            return Err(Refusal::SourceValue);
        }
        let name = tag
            .get("name")
            .and_then(RawNode::string)
            .filter(|name| !name.is_empty())
            .ok_or(Refusal::SourceValue)?;
        let value = tag.get("value");
        let values = tag.get("values");
        if value.is_none() && values.is_none() {
            return Err(Refusal::SourceValue);
        }
        charge(budget, name.len().saturating_mul(4).saturating_add(96))?;
        let key = format!("/labels/{}", name.replace('~', "~0").replace('/', "~1"));
        let existing = self.original.and_then(|labels| labels.get(name));
        let mut row = json!({"key_ref": key});
        let mut put = |reported: RawNode<'a>, budget: &mut usize| {
            let reported = reported.string().ok_or(Refusal::SourceValue)?;
            if let Some(scalar) = existing.and_then(RawNode::string) {
                if scalar != reported {
                    return Err(Refusal::TargetConflict);
                }
                charge(budget, key.len().saturating_add(32))?;
                return Ok(key.clone());
            }
            let entry = self.entry(name, existing, budget)?;
            charge(
                budget,
                key.len().saturating_add(reported.len()).saturating_add(64),
            )?;
            let index = entry.prefix.as_ref().map_or(0, Vec::len) + entry.added.len();
            entry.added.push(reported);
            Ok(format!("{key}/{index}"))
        };
        if let Some(value) = value {
            row["value_ref"] = json!(put(value, budget)?);
        }
        if let Some(values) = values {
            let values = values.items().ok_or(Refusal::SourceValue)?;
            charge(budget, values.len().saturating_mul(32).saturating_add(32))?;
            row["values_refs"] = json!(
                values
                    .map(|value| put(value, budget))
                    .collect::<Result<Vec<_>, _>>()?
            );
        }
        if existing.and_then(RawNode::string).is_none() {
            self.entry(name, existing, budget)?;
        }
        Ok(row)
    }

    fn entry(
        &mut self,
        name: &'a str,
        existing: Option<RawNode<'a>>,
        budget: &mut usize,
    ) -> Result<&mut LabelValues<'a>, Refusal> {
        match self.entries.entry(name) {
            Entry::Occupied(entry) => Ok(entry.into_mut()),
            Entry::Vacant(slot) => {
                let prefix = existing
                    .map(|value| {
                        let items = value.items().ok_or(Refusal::ContextShape)?;
                        charge(budget, items.len().saturating_mul(32))?;
                        items
                            .map(|item| {
                                let text = item.string().ok_or(Refusal::ContextShape)?;
                                charge(budget, text.len())?;
                                Ok(text)
                            })
                            .collect::<Result<Vec<_>, _>>()
                    })
                    .transpose()?;
                charge(budget, name.len().saturating_add(96))?;
                Ok(slot.insert(LabelValues {
                    prefix,
                    added: Vec::new(),
                }))
            }
        }
    }
}

fn charge(budget: &mut usize, amount: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

#[path = "process_container_root_tag_context.rs"]
mod context;
pub(super) fn render(
    context: RawNode<'_>,
    entries: &BTreeMap<&str, LabelValues<'_>>,
    budget: &mut usize,
) -> Result<Option<String>, Refusal> {
    self::context::render(context, entries, budget)
}
