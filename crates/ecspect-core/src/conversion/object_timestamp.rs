//! Exact paired instants, with source presence and independent occurrence proofs.
use super::{
    Error, ObjectAssociationPlan, ObjectTimestampRule, Refusal, Rule, SourceObjectSelector,
    invalid, object_integer, source_presence, source_text, temporal, temporal_values,
};
use crate::{
    raw_document::{Kind, Limits, RawNode},
    validation::ValidationPlan,
};
use serde_json::{Map, Value};

pub(super) fn attributes<'a>(
    r: &ObjectTimestampRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Map<String, Value>, Error> {
    let selector = SourceObjectSelector::from_reference(
        reference,
        class,
        &r.object_path().collect::<Vec<_>>(),
    )?;
    if selector.object_type() != r.source_object {
        return Err(invalid("associated timestamp source owner differs"));
    }
    let attrs = reference["objects"][&r.source_object]["attributes"]
        .as_object()
        .ok_or_else(|| invalid("timestamp source attributes missing"))?;
    temporal::source_pair(attrs, &r.source_value_field, &r.source_datetime_field)?;
    for field in [&r.source_value_field, &r.source_datetime_field] {
        if !matches!(
            attrs[field]["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        ) {
            return Err(invalid("timestamp presence declaration missing"));
        }
    }
    Ok(attrs)
}

pub(super) fn compile_association(
    r: &ObjectTimestampRule,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<ObjectAssociationPlan, Error> {
    attributes(r, reference, class)?;
    let path = r.object_path().collect::<Vec<_>>();
    let source = SourceObjectSelector::from_reference(reference, class, &path)?;
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("timestamp target owner missing"))?;
    let target = plan.object_selector(owner)?;
    if !plan.occurrence_timestamp(&r.target_path) {
        return Err(invalid(
            "timestamp target requires current unconditional scalar date at each occurrence",
        ));
    }
    for witness in &r.witnesses {
        let end = path
            .len()
            .checked_sub(witness.source_depth)
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid("timestamp witness ancestor missing"))?;
        let ancestor = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
        let attr =
            &reference["objects"][ancestor.object_type()]["attributes"][&witness.source_field];
        if !source_text::text_type(reference, attr)
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            || (witness.source_depth == 0
                && [&r.source_value_field, &r.source_datetime_field]
                    .contains(&&witness.source_field))
        {
            return Err(invalid(
                "timestamp witness requires independent source text",
            ));
        }
        let path = target.child_path(witness.target_depth, &witness.target_field)?;
        if !plan.occurrence_scalar(&path, true) {
            return Err(invalid(
                "timestamp witness requires current unconditional native text",
            ));
        }
        object_integer::independent(&path, rules)?;
    }
    if r.target_wrapper_per_source {
        ObjectAssociationPlan::new_target_wrapper_per_source(source, target, r.witnesses.clone())
    } else {
        ObjectAssociationPlan::new(source, target, r.witnesses.clone())
    }
}

struct Step {
    field: String,
    array: bool,
    required: bool,
}
pub(super) struct Prepared {
    steps: Vec<Step>,
    epoch: String,
    text: String,
    required: bool,
    presence: source_presence::Plan,
}
impl Prepared {
    pub(super) fn compile(
        r: &ObjectTimestampRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        let attrs = attributes(r, reference, class)?;
        let required =
            temporal::source_pair(attrs, &r.source_value_field, &r.source_datetime_field)?;
        let presence = source_presence::Plan::compile_with_record_domains_excluding(
            reference,
            &r.source_object,
            &[&r.source_value_field, &r.source_datetime_field],
        )?;
        let mut attrs = &reference["classes"][class]["attributes"];
        let mut steps = Vec::new();
        for field in r.object_path() {
            let attr = &attrs[field];
            if !matches!(
                attr["requirement"].as_str(),
                Some("required" | "recommended" | "optional")
            ) {
                return Err(invalid("timestamp source owner presence missing"));
            }
            steps.push(Step {
                field: field.into(),
                array: attr["is_array"] == true,
                required: attr["requirement"] == "required",
            });
            let owner = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("timestamp source owner missing"))?;
            attrs = &reference["objects"][owner]["attributes"];
        }
        Ok(Self {
            steps,
            epoch: r.source_value_field.clone(),
            text: r.source_datetime_field.clone(),
            required,
            presence,
        })
    }
    pub(super) fn validate(&self, input: RawNode<'_>) -> Result<(), Refusal> {
        self.walk(input, 0, &mut 0)
    }
    fn walk(&self, node: RawNode<'_>, depth: usize, visited: &mut usize) -> Result<(), Refusal> {
        *visited += 1;
        if *visited > Limits::default().max_nodes || node.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let Some(step) = self.steps.get(depth) else {
            self.presence
                .validate(node)
                .map_err(|_| Refusal::SourceValue)?;
            let epoch = node.get(&self.epoch);
            if self.required && epoch.is_none() {
                return Err(Refusal::SourceValue);
            }
            temporal_values::timestamp_fields(epoch, node.get(&self.text))
                .map_err(temporal::refusal)?;
            return Ok(());
        };
        match node.get(&step.field) {
            None if !step.required => Ok(()),
            None => Err(Refusal::SourceValue),
            Some(value) if step.array => {
                for item in value.items().ok_or(Refusal::SourceValue)? {
                    self.walk(item, depth + 1, visited)?;
                }
                Ok(())
            }
            Some(value) => self.walk(value, depth + 1, visited),
        }
    }
}

/// Preserve both supplied fields on the same independently witnessed native occurrence.
pub(super) fn compile_preserved_association(
    rule: &super::ObjectTimestampPairRule,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<ObjectAssociationPlan, Error> {
    let path: Vec<_> = rule.object_path().collect();
    let source = SourceObjectSelector::from_reference(reference, class, &path)?;
    let (owner, _) = rule
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("preserved timestamp native owner missing"))?;
    let (datetime_owner, _) = rule
        .target_datetime_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("preserved datetime native owner missing"))?;
    if owner != datetime_owner
        || !plan.occurrence_scalar(&rule.target_path, false)
        || !plan.occurrence_scalar(&rule.target_datetime_path, true)
    {
        return Err(invalid(
            "preserved timestamps require one native owner with long and text leaves",
        ));
    }
    super::object_string::compile_witnesses(
        super::object_string::DirectWitnesses {
            source_path: &path,
            projected: &[&rule.source_value_field, &rule.source_datetime_field],
            text: &rule.witnesses,
            references: &rule.reference_witnesses,
        },
        reference,
        class,
        plan,
        rules,
        (source, plan.object_selector(owner)?),
    )
}

/// The shared record codec checks pair coherence and each independent requirement.
pub(super) struct PreservedPrepared {
    pair: super::record_groups::RecordTimestamp,
    values: super::record_groups::timestamps::Prepared,
}
impl PreservedPrepared {
    pub(super) fn compile(
        r: &super::ObjectTimestampPairRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(
            reference,
            class,
            &r.object_path().collect::<Vec<_>>(),
        )?;
        if selector.object_type() != r.source_object {
            return Err(invalid("preserved timestamp source owner differs"));
        }
        let pair = super::record_groups::RecordTimestamp {
            source_field: r.source_value_field.clone(),
            source_datetime_field: r.source_datetime_field.clone(),
            target_millis: r.target_path.clone(),
            target_datetime: r.target_datetime_path.clone(),
        };
        let values = super::record_groups::timestamps::Prepared::compile(
            &pair,
            reference,
            &r.source_object,
        )?;
        Ok(Self { pair, values })
    }
    pub(super) fn validate(&self, node: RawNode<'_>) -> Result<(), Refusal> {
        self.values.values(&self.pair, node).map(|_| ())
    }
}
