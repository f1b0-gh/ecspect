//! Allocate a native Orchestrator occurrence for the exact Process container.
use super::{OBSERVATION, append, *};

#[path = "process_container_orchestrator_facts.rs"]
pub(crate) mod process_container_orchestrator_facts;
use process_container_orchestrator_facts::{MEMBERS, POD_CASE, POOL, read};

pub(super) fn sources() -> impl Iterator<Item = &'static str> {
    MEMBERS.into_iter().map(|member| member.0)
}

pub(super) fn check(reference: &Value, plan: &ValidationPlan) -> Result<(), Error> {
    let pod = serde_json::to_vec(POD_CASE)?;
    let pod = RawDocument::parse(&pod)?;
    let scope = [("pod_binding", Some(POD_CASE))];
    if !plan.object_selector(POOL)?.admits_root_array()
        || !plan.linked_record_value(
            OBSERVATION,
            "pod_binding",
            &scope,
            LinkedRecordValue::Constant(pod.root()),
        )
    {
        return Err(invalid(
            "Process Container requires the native execution-unit context",
        ));
    }
    for (member, target, reference_field, binding) in MEMBERS {
        let attr = fields::attribute(reference, "container", member)?;
        let expected = if member == "pod_uuid" {
            "uuid_t"
        } else {
            "string_t"
        };
        if attr["type"] != expected
            || attr.get("enum").is_some()
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid(
                "Process Container orchestrator source domain changed",
            ));
        }
        plan.check_exact_primitive_reference(
            binding,
            &format!("{OBSERVATION}.{reference_field}"),
            &format!("{POOL}.{target}"),
            ValueType::String,
        )?;
    }
    Ok(())
}

pub(super) fn attach<'decl>(
    container: RawNode<'_>,
    (source, observation): (&str, &str),
    staged: &mut Map<String, Value>,
    fields: &mut Vec<RecordPair>,
    work: &mut children::Construction<'decl, '_>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    let Some(reported) = read(container)? else {
        return Ok(());
    };
    work.remaining_records = work
        .remaining_records
        .checked_sub(1)
        .ok_or(Refusal::OutputLimit)?;
    let pointer = work.linked.next_pointer(POOL)?;
    let output = reported.render(&pointer, budget)?;
    for (member, _, reference, binding) in MEMBERS {
        if let Some(target) = output.references.get(reference).and_then(Value::as_str) {
            charge(budget, source.len() + member.len() + target.len() + 64)?;
            let source = format!("{source}/{member}");
            work.linked.record_value_reference(
                binding,
                source.clone(),
                format!("{observation}/{reference}"),
                target.to_owned(),
                budget,
            )?;
            fields.push(RecordPair {
                source,
                target: target.to_owned(),
            });
        }
    }
    staged.extend(output.references);
    append(work, POOL, &output.native, budget)
}
