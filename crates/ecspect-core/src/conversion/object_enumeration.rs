//! Finite enum projection inside explicitly associated owners; no positional inference.
use super::{
    ConversionPlan, Effect, EnumerationLabelPolicy, Error, ObjectAssociationPlan,
    ObjectEnumerationRule, OccurrenceResult, ProjectionReport, Refusal, Rule, RuleResult,
    SourceAdvisory, SourceObjectSelector, enumeration, invalid, object_integer,
};
use crate::{
    ecs::EcsReference,
    model::definitions::ObjectDef,
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{self, LocatedEdit, Segment},
    },
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Map, Value};

pub(super) fn attributes<'a>(
    r: &ObjectEnumerationRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Map<String, Value>, Error> {
    let source = SourceObjectSelector::from_reference(
        reference,
        class,
        &r.object_path().collect::<Vec<_>>(),
    )?;
    if source.object_type() != r.source_object {
        return Err(invalid("object enumeration source owner differs"));
    }
    reference["objects"][&r.source_object]["attributes"]
        .as_object()
        .ok_or_else(|| invalid("object enumeration attributes missing"))
}

pub(super) struct Prepared {
    pair: enumeration::Prepared,
    label_required: bool,
}
impl Prepared {
    pub(super) fn compile(
        r: &ObjectEnumerationRule,
        reference: &Value,
        class: &str,
        owner: &ObjectDef,
        ecs: &EcsReference,
    ) -> Result<Self, Error> {
        let attrs = attributes(r, reference, class)?;
        for member in [&r.source_id_field, &r.source_label_field] {
            let attr = attrs
                .get(member)
                .ok_or_else(|| invalid("unknown object enumeration source member"))?;
            if !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "object enumeration requires scalar siblings with explicit presence",
                ));
            }
        }
        Ok(Self {
            pair: enumeration::Prepared::compile_object(&r.scalar_spec(), attrs, owner, ecs)?,
            label_required: attrs
                .get(&r.source_label_field)
                .is_some_and(|attr| attr["requirement"] == "required"),
        })
    }
}

pub(super) fn check_target_leaves(
    r: &ObjectEnumerationRule,
    plan: &ValidationPlan,
) -> Result<(), Error> {
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("enumeration owner missing"))?;
    for (field, text) in [
        (&r.target_path, true),
        (&r.target_label_path, true),
        (&r.target_unmapped_path, false),
    ] {
        if !field
            .strip_prefix(owner)
            .is_some_and(|s| s.starts_with('.'))
            || !plan.occurrence_scalar(field, text)
        {
            return Err(invalid(
                "enumeration requires current scalar typed leaves within one associated owner",
            ));
        }
    }
    Ok(())
}

pub(super) fn compile_association(
    r: &ObjectEnumerationRule,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<ObjectAssociationPlan, Error> {
    let path = r.object_path().collect::<Vec<_>>();
    let source = SourceObjectSelector::from_reference(reference, class, &path)?;
    check_target_leaves(r, plan)?;
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("enumeration owner missing"))?;
    let target = plan.object_selector(owner)?;
    for witness in &r.witnesses {
        let end = path
            .len()
            .checked_sub(witness.source_depth)
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid("enum witness ancestor missing"))?;
        let ancestor = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
        let attr =
            &reference["objects"][ancestor.object_type()]["attributes"][&witness.source_field];
        if attr["type"] != "string_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid("enum witness requires declared scalar source text"));
        }
        let field = target.child_path(witness.target_depth, &witness.target_field)?;
        if !plan.occurrence_scalar(&field, true) {
            return Err(invalid("enum witness requires current scalar native text"));
        }
        object_integer::independent(&field, rules)?;
    }
    if r.target_wrapper_per_source {
        ObjectAssociationPlan::new_target_wrapper_per_source(source, target, r.witnesses.clone())
    } else {
        ObjectAssociationPlan::new(source, target, r.witnesses.clone())
    }
}

fn refuse(report: &mut ProjectionReport<'_>, index: usize, reason: Refusal) {
    report.refusal = Some(reason);
    report.refused_rule = Some(index);
}
fn same(left: RawNode<'_>, right: RawNode<'_>) -> bool {
    left.string().is_some_and(|v| right.string() == Some(v))
        || left
            .number()
            .is_some_and(|v| right.number().is_some_and(|other| v == other))
}

pub(super) fn project<'p>(
    plan: &'p ConversionPlan,
    route_index: usize,
    input: &RawDocument<'_>,
    base: &RawDocument<'_>,
    staged: &RawDocument<'_>,
    report: &mut ProjectionReport<'p>,
) -> Result<Option<String>, Error> {
    let mut insertions = Vec::new();
    let mut retained_bytes = report.object_occurrences.iter().fold(0_usize, |n, r| {
        n.saturating_add(r.source_pointer.len())
            .saturating_add(r.target_pointer.len())
    });
    for a in 0..report.object_associations.len() {
        let index = report.object_associations[a].rule_index;
        let Rule::ObjectPairedEnumeration(r) = &plan.rules[index] else {
            continue;
        };
        let prepared = plan.object_enumerations[index]
            .as_ref()
            .ok_or_else(|| invalid("missing enum preparation"))?;
        let (owner, _) = r
            .target_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("enum owner missing"))?;
        let mut changed = false;
        let mut existing = false;
        if let Some(reference) = &r.constructed_anchor_reference
            && report.object_associations[a].verification.pairs.is_empty()
            && observe(
                base.root(),
                &reference.source.split('.').collect::<Vec<_>>(),
            )
            .observation
            .state
                != ObservationState::Absent
        {
            refuse(report, index, Refusal::TargetWithoutSource);
            return Ok(None);
        }
        for p in 0..report.object_associations[a].verification.pairs.len() {
            let pair = &report.object_associations[a].verification.pairs[p];
            let source = resolve_pointer(input.root(), &pair.source)
                .ok_or_else(|| invalid("verified enum source missing"))?;
            let target = resolve_pointer(base.root(), &pair.target)
                .ok_or_else(|| invalid("verified enum target missing"))?;
            let id_node = source.get(&r.source_id_field);
            let label_node = source.get(&r.source_label_field);
            let id = id_node.and_then(|n| n.number()).and_then(|v| v.as_u64());
            let label = label_node.and_then(|n| n.string());
            let checked_pair = match r.label_policy {
                EnumerationLabelPolicy::RequireCaption => {
                    prepared.pair.check_pair(id, label).map(|()| false)
                }
                EnumerationLabelPolicy::PreserveReported
                    if id.is_none() && r.allow_label_without_id =>
                {
                    prepared.pair.check_pair(None, None).map(|()| false)
                }
                EnumerationLabelPolicy::PreserveReported => {
                    prepared.pair.check_reported_pair(id, label)
                }
            };
            if id_node.is_some() && id.is_none()
                || label_node.is_some() && label.is_none()
                || prepared.label_required && label.is_none()
                || checked_pair.is_err()
            {
                refuse(report, index, Refusal::SourceValue);
                return Ok(None);
            }
            if let (Ok(true), Some(code)) = (checked_pair, id) {
                retained_bytes = retained_bytes.saturating_add(
                    pair.source
                        .len()
                        .saturating_add(r.source_object.len())
                        .saturating_add(r.source_id_field.len())
                        .saturating_add(r.source_label_field.len())
                        .saturating_mul(6)
                        .saturating_add(1024),
                );
                if retained_bytes > Limits::default().max_bytes
                    || report.source_advisories.len() >= 4096
                {
                    refuse(report, index, Refusal::OutputLimit);
                    return Ok(None);
                }
                report.source_advisories.push(SourceAdvisory {
                    id: "enum_label_differs_from_caption".into(),
                    severity: "warning",
                    meaning: "The reported sibling differs from the pinned caption; the numeric code determines normalized meaning.".into(),
                    source_object: r.source_object.clone(),
                    source_reference: format!("/objects/{}/attributes/{}/enum/{code}", r.source_object, r.source_id_field),
                    source_pointer: format!("{}/{}", pair.source, r.source_label_field),
                    related_fields: vec![r.source_id_field.clone(), r.source_label_field.clone()],
                });
            }
            if let Some(reference) = &r.constructed_anchor_reference {
                let parts = reference.source.split('.').collect::<Vec<_>>();
                let observed = observe(base.root(), &parts);
                let effect = match observed.observation.state {
                    ObservationState::Absent => {
                        changed = true;
                        Effect::Project
                    }
                    ObservationState::Present
                        if observed.node.and_then(|node| node.string())
                            == Some(pair.target.as_str()) =>
                    {
                        existing = true;
                        Effect::AlreadyPresent
                    }
                    _ => {
                        refuse(report, index, Refusal::TargetConflict);
                        return Ok(None);
                    }
                };
                let value = serde_json::to_string(&pair.target)?;
                let pointer = format!("/{}", parts.join("/"));
                retained_bytes = retained_bytes
                    .saturating_add(value.len())
                    .saturating_add(pointer.len())
                    .saturating_add(pair.source.len());
                if retained_bytes > Limits::default().max_bytes || insertions.len() >= 4096 {
                    refuse(report, index, Refusal::OutputLimit);
                    return Ok(None);
                }
                if matches!(effect, Effect::Project) {
                    insertions.push((value, parts.into_iter().map(Segment::Key).collect()));
                }
                report.object_occurrences.push(OccurrenceResult {
                    rule_index: index,
                    source_pointer: pair.source.clone(),
                    target_pointer: pointer,
                    effect,
                });
            }
            let known = id.and_then(|id| r.known_values.iter().find(|v| v.source_id == id));
            let values = [
                known
                    .map(|v| serde_json::to_string(&v.target_value))
                    .transpose()?,
                label.map(serde_json::to_string).transpose()?,
                if known.is_none() && id.is_some_and(|v| matches!(v, 0 | 99)) {
                    id_node.map(RawNode::write_compact).transpose()?
                } else {
                    None
                },
            ];
            let fields = [
                (&r.target_path, &r.source_id_field),
                (&r.target_label_path, &r.source_label_field),
                (&r.target_unmapped_path, &r.source_id_field),
            ];
            for ((path, source_field), value) in fields.into_iter().zip(values) {
                let relative = path
                    .strip_prefix(owner)
                    .and_then(|s| s.strip_prefix('.'))
                    .ok_or_else(|| invalid("enum leaf outside owner"))?;
                let parts = relative.split('.').collect::<Vec<_>>();
                let observed = observe(target, &parts);
                if !matches!(
                    observed.observation.state,
                    ObservationState::Present | ObservationState::Absent
                ) {
                    refuse(report, index, Refusal::TargetConflict);
                    return Ok(None);
                }
                let desired = value
                    .as_ref()
                    .map(|s| RawDocument::parse(s.as_bytes()))
                    .transpose()?;
                let effect = match (desired.as_ref(), observed.node) {
                    (None, None) => Effect::Absent,
                    (None, Some(_)) => {
                        refuse(report, index, Refusal::TargetWithoutSource);
                        return Ok(None);
                    }
                    (Some(want), Some(current)) if same(want.root(), current) => {
                        existing = true;
                        Effect::AlreadyPresent
                    }
                    (Some(_), Some(_)) => {
                        refuse(report, index, Refusal::TargetConflict);
                        return Ok(None);
                    }
                    (Some(_), None) => {
                        changed = true;
                        Effect::Project
                    }
                };
                let source_pointer = format!("{}/{}", pair.source, source_field);
                let target_pointer = format!("{}/{}", pair.target, parts.join("/"));
                retained_bytes = retained_bytes
                    .saturating_add(source_pointer.len())
                    .saturating_add(target_pointer.len())
                    .saturating_add(value.as_ref().map_or(0, String::len));
                if retained_bytes > Limits::default().max_bytes || insertions.len() >= 4096 {
                    refuse(report, index, Refusal::OutputLimit);
                    return Ok(None);
                }
                if observed.node.is_none()
                    && let Some(value) = value
                {
                    let mut location = object_integer::typed_owner(staged.root(), &pair.target)?;
                    location.extend(parts.into_iter().map(Segment::Key));
                    insertions.push((value, location));
                }
                report.object_occurrences.push(OccurrenceResult {
                    rule_index: index,
                    source_pointer,
                    target_pointer,
                    effect,
                });
            }
        }
        report.rules.push(RuleResult {
            rule: &plan.rules[index],
            effect: if changed {
                Effect::Project
            } else if existing {
                Effect::AlreadyPresent
            } else {
                Effect::Absent
            },
            targets: Vec::new(),
        });
    }
    let documents = insertions
        .iter()
        .map(|(value, _)| RawDocument::parse(value.as_bytes()))
        .collect::<Result<Vec<_>, _>>()?;
    let edits = insertions
        .iter()
        .zip(&documents)
        .map(|((_, path), doc)| LocatedEdit {
            value: doc.root(),
            target: path,
        })
        .collect::<Vec<_>>();
    let candidate = edit::render_at(staged.root(), &edits)?;
    let Some(candidate) = candidate else {
        report.refusal = Some(Refusal::OutputLimit);
        return Ok(None);
    };
    let document = RawDocument::parse(candidate.as_bytes())?;
    for association in &report.object_associations {
        let index = association.rule_index;
        if matches!(&plan.rules[index], Rule::ObjectPairedEnumeration(rule) if rule.constructed_anchor_reference.is_some())
        {
            let prepared = plan
                .object_plans
                .get(route_index)
                .and_then(|rules| rules.get(index))
                .and_then(Option::as_ref)
                .ok_or_else(|| invalid("constructed reference plan missing"))?;
            for pair in &association.verification.pairs {
                if prepared
                    .verify_output_anchor(&document, &pair.target)
                    .is_err()
                {
                    refuse(report, index, Refusal::TargetInvalid);
                    return Ok(None);
                }
            }
        }
    }
    report
        .rules
        .sort_by_key(|r| plan.rules.iter().position(|p| std::ptr::eq(p, r.rule)));
    Ok(Some(candidate))
}
