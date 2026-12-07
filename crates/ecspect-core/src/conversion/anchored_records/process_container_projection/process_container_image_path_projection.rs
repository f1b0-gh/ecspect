//! Allocate and verify one native File for the exact Image path occurrence.
use super::{process_container_image_facts::Facts, process_container_image_path, *};

pub(super) const POOL: &str = "file";
pub(crate) const BINDING: &str = "container_image_path";
const ROLE_FIELD: &str = "ecspect.context.role";
const PATH_REF: &str = "path_ref";

pub(super) fn check(reference: &Value, plan: &ValidationPlan) -> Result<(), Error> {
    let source = fields::attribute(reference, "image", "path")?;
    let role = serde_json::to_vec(process_container_image_path::ROLE)?;
    let role = RawDocument::parse(&role)?;
    let scope = [(ROLE_FIELD, Some(process_container_image_path::ROLE))];
    if source["type"] != "file_path_t"
        || !matches!(source.get("is_array"), None | Some(Value::Bool(false)))
        || source.get("enum").is_some()
        || !plan.object_selector(POOL)?.admits_root_array()
        || !plan.linked_record_value(POOL, "path", &scope, LinkedRecordValue::Text)
        || !plan.linked_record_value(
            POOL,
            ROLE_FIELD,
            &scope,
            LinkedRecordValue::Constant(role.root()),
        )
    {
        return Err(invalid(
            "Image paths require the declared path-only File role",
        ));
    }
    plan.check_exact_primitive_reference(
        BINDING,
        &format!("{OBSERVATION}.image.{PATH_REF}"),
        "file.path",
        ValueType::String,
    )
}

pub(super) fn attach<'decl>(
    image: RawNode<'_>,
    (source, observation): (&str, &str),
    projected: &mut Facts,
    fields: &mut Vec<RecordPair>,
    work: &mut children::Construction<'decl, '_>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    let Some(path) = image.get("path") else {
        return Ok(());
    };
    work.remaining_records = work
        .remaining_records
        .checked_sub(1)
        .ok_or(Refusal::OutputLimit)?;
    let file = work.linked.next_pointer(POOL)?;
    let facts = process_container_image_path::stage(path, &file, budget)?;
    let source = format!("{source}/path");
    let reference = format!("{observation}/{PATH_REF}");
    charge(budget, source.len() + facts.reference.len() + 64)?;
    work.linked.record_value_reference(
        BINDING,
        source.clone(),
        reference,
        facts.reference.clone(),
        budget,
    )?;
    let encoded = crate::conversion::reference_value_groups::bounded_json(&facts.file, *budget)?;
    charge(budget, encoded.len())?;
    work.linked.append(POOL, encoded)?;
    projected
        .observation
        .as_object_mut()
        .ok_or(Refusal::Representation)?
        .insert(PATH_REF.into(), Value::String(facts.reference.clone()));
    fields.push(RecordPair {
        source,
        target: facts.reference,
    });
    Ok(())
}
