//! Admit the registered graph operation and retain its per-occurrence evidence.

use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    finding_attack_graph_projection::Prepared,
    hash, invalid,
};
use crate::{
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;
use std::collections::BTreeMap;

const KEY: &str = "reported_finding_attack_graph";
const CONTRACT_SHA256: &str = "d812ea36184a35eb14bedff1f690e38a0309abaaf5b9bf89dcc76015a846e265";
pub(crate) const SOURCE: &str = "finding_info.attack_graph";
pub(crate) const TARGET: &str = "event.ecspect.primary_finding_graph";
const SOURCE_POINTER: &str = "/finding_info/attack_graph";
const TARGET_POINTER: &str = "/event/ecspect/primary_finding_graph";

pub(crate) fn contract(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|record| record.len() != 1)
        || hash(&serde_json::to_vec(value)?) != CONTRACT_SHA256
    {
        return Err(invalid(
            "Unexpected reported Finding attack graph declaration",
        ));
    }
    Ok(Some(value))
}

pub(crate) fn fields(value: &Value) -> Result<impl Iterator<Item = &Value>, Error> {
    value["fields"]
        .as_array()
        .map(|rows| rows.iter())
        .ok_or_else(|| invalid("Missing graph correspondence fields"))
}

pub(crate) fn text<'a>(row: &'a Value, key: &str) -> Result<&'a str, Error> {
    row[key]
        .as_str()
        .ok_or_else(|| invalid("Missing graph correspondence member"))
}

pub(crate) fn descriptions(
    declaration: &Value,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    fields(declaration)?
        .map(|row| {
            let path = text(row, "source")?;
            let (family, leaf) = if path == SOURCE {
                ("finding_info", "attack_graph")
            } else {
                let member = path
                    .strip_prefix("finding_info.attack_graph.")
                    .ok_or_else(|| invalid("Graph correspondence is outside the graph source"))?;
                if let Some(name) = member.strip_prefix("nodes.") {
                    ("node", name)
                } else if let Some(name) = member.strip_prefix("edges.") {
                    ("edge", name)
                } else {
                    ("graph", member)
                }
            };
            let description = reference["objects"][family]["attributes"][leaf]["description"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| invalid("Missing pinned graph source description"))?;
            Ok((path.into(), description.into()))
        })
        .collect()
}

pub(crate) fn project(
    prepared: &Prepared,
    declaration: &Value,
    original: (&[u8], &[u8]),
    staged: &str,
    proof: &FreshRecordPreconditions,
    native: &ValidationPlan,
) -> Result<FreshLinkedRecordResult, Refusal> {
    let context = RawDocument::parse(original.1).map_err(|_| Refusal::ContextShape)?;
    let staged_document =
        RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
    if !context.root().same_value(staged_document.root()) {
        return Err(Refusal::ContextShape);
    }
    let candidate = prepared.project(original.0, original.1, proof, native)?;
    let mut result = FreshLinkedRecordResult {
        candidate: String::new(),
        source_sha256: proof.source_sha256.clone(),
        context_sha256: proof.context_sha256.clone(),
        candidate_sha256: String::new(),
        roots: Vec::new(),
        fields: Vec::new(),
        references: Vec::new(),
        source_advisories: Vec::new(),
        context_relocations: Vec::new(),
        unconverted_source_paths: Vec::new(),
        absent: Vec::new(),
        empty_collections: Vec::new(),
    };
    if let Some(candidate) = candidate {
        let source = RawDocument::parse(original.0).map_err(|_| Refusal::SourceValue)?;
        let target =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::TargetInvalid)?;
        let graph = resolve_pointer(source.root(), SOURCE_POINTER).ok_or(Refusal::SourceValue)?;
        let target =
            resolve_pointer(target.root(), TARGET_POINTER).ok_or(Refusal::TargetInvalid)?;
        result
            .roots
            .push(pair(SOURCE_POINTER.into(), TARGET_POINTER.into()));
        result.references.push(pair(
            format!("{TARGET_POINTER}/finding_ref"),
            "/entity".into(),
        ));
        record_fields(declaration, graph, target, &mut result)?;
        result.candidate = candidate;
    } else {
        result.absent.push(SOURCE_POINTER.into());
        result.candidate = staged.to_owned();
    }
    result.candidate_sha256 = hash(result.candidate.as_bytes());
    Ok(result)
}

fn record_fields(
    declaration: &Value,
    graph: RawNode<'_>,
    output: RawNode<'_>,
    result: &mut FreshLinkedRecordResult,
) -> Result<(), Refusal> {
    let mut budget = Limits::default().max_bytes;
    for row in fields(declaration).map_err(|_| Refusal::Representation)? {
        let source = text(row, "source").map_err(|_| Refusal::Representation)?;
        if source == SOURCE {
            continue;
        }
        let target = text(row, "target").map_err(|_| Refusal::Representation)?;
        let (source, target) = (
            source
                .strip_prefix("finding_info.attack_graph.")
                .ok_or(Refusal::Representation)?,
            target
                .strip_prefix("event.ecspect.primary_finding_graph.")
                .ok_or(Refusal::Representation)?,
        );
        if let Some((collection, member)) = source.split_once('.') {
            let Some(input) = graph.get(collection) else {
                continue;
            };
            let members = input.items().ok_or(Refusal::SourceValue)?;
            let (target_collection, target_member) =
                target.split_once('.').ok_or(Refusal::Representation)?;
            let output_collection = output
                .get(target_collection)
                .ok_or(Refusal::TargetInvalid)?;
            for (index, item) in members.enumerate() {
                if item.get(member).is_none() {
                    continue;
                }
                let value = output_collection
                    .at(index)
                    .and_then(|item| item.get(target_member))
                    .ok_or(Refusal::TargetInvalid)?;
                let pointer =
                    format!("{TARGET_POINTER}/{target_collection}/{index}/{target_member}");
                if row["encoding"] == "local_node_pointer" {
                    let endpoint = value.string().ok_or(Refusal::TargetInvalid)?;
                    charge(&mut budget, pointer.len() + endpoint.len())?;
                    result
                        .references
                        .push(pair(pointer.clone(), endpoint.into()));
                }
                let source = format!("{SOURCE_POINTER}/{collection}/{index}/{member}");
                charge(&mut budget, source.len() + pointer.len())?;
                result.fields.push(pair(source, pointer));
            }
        } else if let (Some(input), Some(_)) = (graph.get(source), output.get(target)) {
            let source = format!("{SOURCE_POINTER}/{source}");
            if input.items().is_some_and(|items| items.len() == 0) {
                charge(&mut budget, source.len())?;
                result.empty_collections.push(source.clone());
            }
            charge(
                &mut budget,
                source.len() + TARGET_POINTER.len() + target.len() + 1,
            )?;
            result
                .fields
                .push(pair(source, format!("{TARGET_POINTER}/{target}")));
        }
    }
    Ok(())
}

fn charge(budget: &mut usize, bytes: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(bytes + 64).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

fn pair(source: String, target: String) -> RecordPair {
    RecordPair { source, target }
}
