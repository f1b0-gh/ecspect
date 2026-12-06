//! Attach reported Image facts and verify their exact owner-scoped references.
use super::{process_container_facts::Facts, process_container_image_facts, *};

const SOURCE: &str = "image";
const MEMBERS: [&str; 5] = ["uid", "uid_numeric", "name", "tag", "labels"];
pub(crate) const REFERENCES: [(&str, &str, &str, &str); 4] = [
    ("uid", "uid_ref", "id", "container_image_uid_ref"),
    (
        "uid_numeric",
        "uid_numeric_ref",
        "id",
        "container_image_uid_numeric_ref",
    ),
    ("name", "name_ref", "name", "container_image_name_ref"),
    ("tag", "tag_ref", "tag", "container_image_tag_ref"),
];

pub(super) fn check(reference: &Value, plan: &ValidationPlan) -> Result<(), Error> {
    let source = fields::attribute(reference, "container", SOURCE)?;
    if source["type"] != "object_t"
        || source["object_type"] != SOURCE
        || !matches!(source.get("is_array"), None | Some(Value::Bool(false)))
        || fields::attribute(reference, SOURCE, "uid")?["requirement"] != "required"
    {
        return Err(invalid(
            "Container Image requires its declared singleton and UID",
        ));
    }
    for member in MEMBERS {
        let attr = fields::attribute(reference, SOURCE, member)?;
        let kind = if member == "uid_numeric" {
            "long_t"
        } else {
            "string_t"
        };
        let shape = if member == "labels" {
            attr["is_array"] == true
        } else {
            matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        };
        if attr["type"] != kind || !shape || attr.get("enum").is_some() {
            return Err(invalid("Reported Image member domain changed"));
        }
    }
    for (_, member, target, binding) in REFERENCES {
        plan.check_exact_primitive_reference(
            binding,
            &format!("{OBSERVATION}.{SOURCE}.{member}"),
            &format!("{POOL}.{SOURCE}.{target}"),
            ValueType::String,
        )?;
    }
    if !plan.linked_record_value(
        &format!("{OBSERVATION}.{SOURCE}"),
        "atomic_labels",
        &[],
        LinkedRecordValue::TextArray,
    ) {
        return Err(invalid(
            "Reported Image labels require the declared native array",
        ));
    }
    Ok(())
}

pub(super) fn attach<'decl>(
    (image_tags, image_path): (bool, bool),
    container: RawNode<'_>,
    pointers: (&str, &str, &str),
    facts: &mut Facts,
    fields: &mut Vec<RecordPair>,
    work: &mut children::Construction<'decl, '_>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    let Some(source_image) = container.get(SOURCE) else {
        return Ok(());
    };
    let (source, native, observation) = pointers;
    let input = format!("{source}/{SOURCE}");
    let target_owner = format!("{observation}/{SOURCE}");
    let mut projected = process_container_image_facts::stage(
        source_image,
        &format!("{native}/{SOURCE}"),
        container.get("tag").and_then(RawNode::string),
        budget,
    )?;
    if image_path {
        super::process_container_image_path_projection::attach(
            source_image,
            (&input, &target_owner),
            &mut projected,
            fields,
            work,
            budget,
        )?;
    }
    if image_tags {
        super::process_container_image_tag_projection::attach(
            source_image,
            (&input, native, &target_owner),
            &mut projected,
            &mut facts.native,
            fields,
            work,
            budget,
        )?;
    }
    for (member, reference, _, binding) in REFERENCES {
        if let Some(target) = projected.observation[reference].as_str() {
            charge(budget, input.len() + member.len() + target.len() + 64)?;
            let source = format!("{input}/{member}");
            work.linked.record_value_reference(
                binding,
                source.clone(),
                format!("{target_owner}/{reference}"),
                target.to_owned(),
                budget,
            )?;
            fields.push(RecordPair {
                source,
                target: target.to_owned(),
            });
        }
    }
    if source_image.get("labels").is_some() {
        add_pair(
            "labels",
            "atomic_labels",
            (&input, &target_owner),
            fields,
            budget,
        )?;
    }
    let members = MEMBERS
        .into_iter()
        .chain(image_tags.then_some("tags"))
        .chain(image_path.then_some("path"))
        .collect::<Vec<_>>();
    fields::unconverted_members(
        &members,
        source_image,
        "",
        &input,
        &mut work.unconverted,
        budget,
    )?;
    charge(budget, input.len() + target_owner.len() + 64)?;
    fields.push(RecordPair {
        source: input,
        target: target_owner,
    });
    facts
        .native
        .as_object_mut()
        .ok_or(Refusal::Representation)?
        .insert(SOURCE.into(), projected.native);
    facts
        .observation
        .as_object_mut()
        .ok_or(Refusal::Representation)?
        .insert(SOURCE.into(), projected.observation);
    Ok(())
}
