//! Bind each reported Process Container tag to its exact root label slot.
use super::{linked::identity::add_pair, process_container_projection::OBSERVATION, *};
use crate::{model::relations::DictionarySelection, raw_document::RawNode};
use serde_json::Value;

mod process_container_root_tags;

pub(super) const SOURCE: &str = "tags";
pub(super) const POOL: &str = "labels";
pub(super) const MEMBERS: [(&str, &str, &str); 3] = [
    ("name", "key_ref", "container_tag_key"),
    ("value", "value_ref", "container_tag_value_ref"),
    ("values", "values_refs", "container_tag_values_refs"),
];

pub(super) struct Edit {
    pub(super) context: Option<String>,
    pub(super) rows: [Option<Value>; 2],
}

pub(super) fn check(reference: &Value, plan: &ValidationPlan) -> Result<(), Error> {
    let attr = fields::attribute(reference, "container", SOURCE)?;
    if attr["type"] != "object_t"
        || attr["object_type"] != "key_value_object"
        || attr["is_array"] != true
        || reference["objects"]["key_value_object"]["constraints"]
            != serde_json::json!({"at_least_one":["value","values"]})
    {
        return Err(invalid(
            "Container tags require the ordered key-value source object",
        ));
    }
    for (member, reference_field, binding) in MEMBERS {
        let attr = fields::attribute(reference, "key_value_object", member)?;
        let array = member == "values";
        if attr["type"] != "string_t"
            || attr.get("enum").is_some()
            || (array && attr["is_array"] != true)
            || (!array && !matches!(attr.get("is_array"), None | Some(Value::Bool(false))))
            || (member == "name" && attr["requirement"] != "required")
        {
            return Err(invalid("Container tag member domain changed"));
        }
        let selection = if member == "name" {
            DictionarySelection::Keys
        } else {
            DictionarySelection::Values
        };
        plan.check_root_container_tag_reference(
            binding,
            &format!("{OBSERVATION}.{SOURCE}.{reference_field}"),
            selection,
        )?;
    }
    Ok(())
}

pub(super) fn prepare(
    enabled: [bool; 2],
    process: RawNode<'_>,
    context: RawNode<'_>,
    budget: &mut usize,
) -> Result<Option<Edit>, Refusal> {
    let owners = [Some(process), process.get("parent_process")];
    let tags = std::array::from_fn(|index| {
        owners[index]
            .filter(|_| enabled[index])
            .and_then(|owner| owner.get("container"))
            .and_then(|container| container.get(SOURCE))
    });
    let Some(batch) = process_container_root_tags::prepare(tags, context, budget)? else {
        return Ok(None);
    };
    Ok(Some(Edit {
        context: process_container_root_tags::render(context, &batch.entries, budget)?,
        rows: batch.rows,
    }))
}

pub(super) fn attach<'decl>(
    rows: &Value,
    pointers: (&str, &str),
    fields: &mut Vec<RecordPair>,
    work: &mut children::Construction<'decl, '_>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    add_pair(SOURCE, SOURCE, pointers, fields, budget)?;
    let (source, observation) = pointers;
    for (index, row) in rows
        .as_array()
        .ok_or(Refusal::Representation)?
        .iter()
        .enumerate()
    {
        let source = format!("{source}/{SOURCE}/{index}");
        let observation = format!("{observation}/{SOURCE}/{index}");
        charge(budget, source.len() + observation.len() + 64)?;
        fields.push(RecordPair {
            source: source.clone(),
            target: observation.clone(),
        });
        for (member, slot, binding) in MEMBERS {
            let Some(references) = row.get(slot) else {
                continue;
            };
            if member == "values" {
                for (offset, pointer) in references
                    .as_array()
                    .ok_or(Refusal::Representation)?
                    .iter()
                    .enumerate()
                {
                    record(
                        (
                            binding,
                            format!("{source}/{member}/{offset}"),
                            format!("{observation}/{slot}/{offset}"),
                        ),
                        pointer,
                        (fields, work),
                        budget,
                    )?;
                }
            } else {
                record(
                    (
                        binding,
                        format!("{source}/{member}"),
                        format!("{observation}/{slot}"),
                    ),
                    references,
                    (fields, work),
                    budget,
                )?;
            }
        }
    }
    Ok(())
}

fn record<'decl>(
    (binding, source, reference): (&'decl str, String, String),
    target: &Value,
    (fields, work): (&mut Vec<RecordPair>, &mut children::Construction<'decl, '_>),
    budget: &mut usize,
) -> Result<(), Refusal> {
    let target = target.as_str().ok_or(Refusal::Representation)?;
    charge(budget, source.len() + target.len() + 64)?;
    work.linked.record_value_reference(
        binding,
        source.clone(),
        reference,
        target.to_owned(),
        budget,
    )?;
    fields.push(RecordPair {
        source,
        target: target.to_owned(),
    });
    Ok(())
}
