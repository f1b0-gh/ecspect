//! Publish one observation row per reported Image tag.
use super::{process_container_image_facts::Facts, process_container_image_tags, *};
use crate::model::relations::DictionarySelection;
use serde_json::json;

const SOURCE: &str = "tags";
pub(crate) const KEY: &str = "container_image_tag_key";
pub(crate) const VALUE: &str = "container_image_tag_value_ref";
pub(crate) const VALUES: &str = "container_image_tag_values_refs";

pub(super) fn check(reference: &Value, plan: &ValidationPlan) -> Result<(), Error> {
    let source = fields::attribute(reference, "image", SOURCE)?;
    if source["type"] != "object_t"
        || source["object_type"] != "key_value_object"
        || source["is_array"] != true
        || reference["objects"]["key_value_object"]["constraints"]
            != json!({"at_least_one":["value","values"]})
    {
        return Err(invalid(
            "Image tags require an ordered key-value source list",
        ));
    }
    for member in ["name", "value", "values"] {
        let attr = fields::attribute(reference, "key_value_object", member)?;
        let array = if member == "values" {
            attr["is_array"] == true
        } else {
            matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        };
        if attr["type"] != "string_t"
            || !array
            || attr.get("enum").is_some()
            || member == "name" && attr["requirement"] != "required"
        {
            return Err(invalid("Image tag member domain changed"));
        }
    }
    for (binding, reference, dictionary) in [
        (KEY, "key_ref", DictionarySelection::Keys),
        (VALUE, "value_ref", DictionarySelection::Values),
        (VALUES, "values_refs", DictionarySelection::Values),
    ] {
        plan.check_image_tag_reference(
            binding,
            &format!("{OBSERVATION}.image.tags.{reference}"),
            dictionary,
        )?;
    }
    Ok(())
}

pub(super) fn attach<'decl>(
    image: RawNode<'_>,
    (source, native, observation): (&str, &str, &str),
    projected: &mut Facts,
    native_container: &mut Value,
    fields: &mut Vec<RecordPair>,
    work: &mut children::Construction<'decl, '_>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    let Some(tags) = image.get(SOURCE) else {
        return Ok(());
    };
    let (dictionary, rows) = process_container_image_tags::build(tags, native, budget)?;
    let source = format!("{source}/{SOURCE}");
    let observation = format!("{observation}/{SOURCE}");
    charge(budget, source.len() + observation.len() + 64)?;
    fields.push(RecordPair {
        source: source.clone(),
        target: observation.clone(),
    });
    for (ordinal, row) in rows
        .as_array()
        .ok_or(Refusal::Representation)?
        .iter()
        .enumerate()
    {
        let source = format!("{source}/{ordinal}");
        let target = format!("{observation}/{ordinal}");
        charge(budget, source.len() + target.len() + 64)?;
        fields.push(RecordPair {
            source: source.clone(),
            target: target.clone(),
        });
        for (binding, member, reference) in
            [(KEY, "name", "key_ref"), (VALUE, "value", "value_ref")]
        {
            if let Some(pointer) = row.get(reference).and_then(Value::as_str) {
                record_value(
                    (
                        binding,
                        &format!("{source}/{member}"),
                        &format!("{target}/{reference}"),
                    ),
                    pointer,
                    fields,
                    work,
                    budget,
                )?;
            }
        }
        if let Some(pointers) = row.get("values_refs") {
            for (index, pointer) in pointers
                .as_array()
                .ok_or(Refusal::Representation)?
                .iter()
                .enumerate()
            {
                record_value(
                    (
                        VALUES,
                        &format!("{source}/values/{index}"),
                        &format!("{target}/values_refs/{index}"),
                    ),
                    pointer.as_str().ok_or(Refusal::Representation)?,
                    fields,
                    work,
                    budget,
                )?;
            }
        }
    }
    if native_container
        .as_object_mut()
        .ok_or(Refusal::Representation)?
        .insert("labels".into(), dictionary)
        .is_some()
    {
        return Err(Refusal::TargetConflict);
    }
    projected
        .observation
        .as_object_mut()
        .ok_or(Refusal::Representation)?
        .insert(SOURCE.into(), rows);
    Ok(())
}

fn record_value<'decl>(
    (binding, source, reference): (&'decl str, &str, &str),
    target: &str,
    fields: &mut Vec<RecordPair>,
    work: &mut children::Construction<'decl, '_>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    charge(budget, source.len() + target.len() + 64)?;
    fields.push(RecordPair {
        source: source.to_owned(),
        target: target.to_owned(),
    });
    work.linked.record_value_reference(
        binding,
        source.to_owned(),
        reference.to_owned(),
        target.to_owned(),
        budget,
    )
}
