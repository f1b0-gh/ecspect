//! Pair projection admission at explicitly associated native occurrences.
use super::{
    Error, ObjectAssociationPlan, ObjectUidPairRule, ReferenceTarget, Rule, SourceObjectSelector,
    invalid, object_integer, uid_pair,
};
use crate::validation::ValidationPlan;
use serde_json::Value;

pub(super) fn check_source<'a>(
    r: &ObjectUidPairRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    uid_pair::check_source_mode(&r.scalar_spec(), reference, class, false)
}
pub(super) fn compile(
    r: &ObjectUidPairRule,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<ObjectAssociationPlan, Error> {
    check_source(r, reference, class)?;
    let path = r.object_path().collect::<Vec<_>>();
    let source = SourceObjectSelector::from_reference(reference, class, &path)?;
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("UID owner missing"))?;
    let (numeric_owner, _) = r
        .target_numeric_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("numeric UID owner missing"))?;
    if owner != numeric_owner
        || !plan.occurrence_scalar(&r.target_path, true)
        || !plan.occurrence_scalar(&r.target_numeric_path, false)
    {
        return Err(invalid(
            "object UID pair requires two current scalar typed leaves at the same owner",
        ));
    }
    let target = plan.object_selector(owner)?;
    for witness in &r.witnesses {
        let end = path
            .len()
            .checked_sub(witness.source_depth)
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid("UID witness ancestor missing"))?;
        let ancestor = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
        let attr =
            &reference["objects"][ancestor.object_type()]["attributes"][&witness.source_field];
        if attr["type"] != "string_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid("UID witness requires declared scalar source text"));
        }
        let field = target.child_path(witness.target_depth, &witness.target_field)?;
        if !plan.occurrence_scalar(&field, true) {
            return Err(invalid("UID witness requires current scalar native text"));
        }
        object_integer::independent(&field, rules)?;
    }
    if r.reference_witnesses.is_empty() {
        return ObjectAssociationPlan::new(source, target, r.witnesses.clone());
    }
    if r.reference_witnesses
        .len()
        .saturating_add(r.witnesses.len())
        > 32
    {
        return Err(invalid("bounded UID reference witnesses required"));
    }
    let mut references = Vec::new();
    for witness in &r.reference_witnesses {
        let end = path
            .len()
            .checked_sub(witness.source_depth)
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid("UID reference witness ancestor missing"))?;
        let ancestor = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
        let attr =
            &reference["objects"][ancestor.object_type()]["attributes"][&witness.source_field];
        if attr["type"] != "string_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            || (witness.source_depth == 0 && witness.source_field == "uid")
        {
            return Err(invalid(
                "UID reference requires independent declared scalar source text",
            ));
        }
        let pointer = target.child_path(witness.target_depth, &witness.target_field)?;
        let referenced = plan.object_selector(&witness.referenced_owner)?;
        let identity = referenced.child_path(0, &witness.referenced_field)?;
        if !plan.occurrence_scalar(&pointer, true)
            || !(plan.occurrence_scalar(&identity, true)
                || (witness.reference_target == ReferenceTarget::Field
                    && plan.occurrence_text_array(&identity)))
        {
            return Err(invalid(
                "UID reference requires a current scalar pointer and declared text identity occurrences",
            ));
        }
        for field in [&pointer, &identity] {
            object_integer::independent(field, rules)?;
        }
        references.push((witness.clone(), referenced));
    }
    ObjectAssociationPlan::new_with_reference_witnesses(
        source,
        target,
        r.witnesses.clone(),
        references,
    )
}
