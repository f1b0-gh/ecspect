//! Explicit per-owner count conversion integrated with the normal publication gate.
use super::{
    AssociationDeclaration, AssociationVerification, ConversionPlan, Effect, Error,
    ObjectAssociationPlan, ObjectIntegerRule, ObjectTextSourceEncoding, ProjectionReport, Refusal,
    Rule, RuleResult, SourceObjectSelector, invalid,
};
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{Kind, Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize)]
pub struct AssociationResult {
    pub rule_index: usize,
    pub association_id: String,
    pub verification: AssociationVerification,
}
#[derive(Debug, Serialize)]
pub struct OccurrenceResult {
    pub rule_index: usize,
    pub source_pointer: String,
    pub target_pointer: String,
    pub effect: Effect,
}
pub(super) fn check_source<'a>(
    r: &ObjectIntegerRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let path = r.object_path().collect::<Vec<_>>();
    let selector = SourceObjectSelector::from_reference(reference, class, &path)?;
    if selector.object_type() != r.source_object {
        return Err(invalid("object integer source owner differs"));
    }
    let leaf = &reference["objects"][&r.source_object]["attributes"][&r.source_value_field];
    if !matches!(leaf["type"].as_str(), Some("integer_t" | "long_t"))
        || !matches!(leaf.get("is_array"), None | Some(Value::Bool(false)))
        || leaf.get("enum").is_some()
    {
        return Err(invalid(
            "object integer requires a scalar source integer without enum",
        ));
    }
    Ok(leaf)
}
pub(super) fn compile(
    r: &ObjectIntegerRule,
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
        .ok_or_else(|| invalid("native count owner missing"))?;
    let target = plan.object_selector(owner)?;
    if !plan.occurrence_scalar(&r.target_path, false) {
        return Err(invalid(
            "object count requires an unconditional native scalar integer",
        ));
    }
    if r.reference_witnesses.is_empty() {
        for w in &r.witnesses {
            let end = path
                .len()
                .checked_sub(w.source_depth)
                .filter(|n| *n > 0)
                .ok_or_else(|| invalid("source witness owner missing"))?;
            let ancestor = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
            let attr = &reference["objects"][ancestor.object_type()]["attributes"][&w.source_field];
            if attr["type"] != "string_t"
                || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            {
                return Err(invalid("source witness requires a declared scalar string"));
            }
            let target_path = target.child_path(w.target_depth, &w.target_field)?;
            if !plan.occurrence_scalar(&target_path, true) {
                return Err(invalid(
                    "native witness requires a current unconditional scalar string",
                ));
            }
            independent(&target_path, rules)?;
        }
    }
    for field in &r.forbidden_target_fields {
        let path = target.child_path(0, field)?;
        if !plan.replacement_is_current_base_field(&path) {
            return Err(invalid(
                "alternative target field must be currently declared and covered",
            ));
        }
        independent(&path, rules)?;
    }
    if r.reference_witnesses.is_empty() {
        return ObjectAssociationPlan::new(source, target, r.witnesses.clone());
    }
    let association = super::object_string::compile_witnesses(
        super::object_string::DirectWitnesses {
            source_path: &path,
            projected: &[&r.source_value_field],
            text: &r.witnesses,
            references: &r.reference_witnesses,
        },
        reference,
        class,
        plan,
        rules,
        (source, target),
    )?;
    if r.preserve_unmatched_targets {
        association.with_preserved_referenced_owners()
    } else {
        Ok(association)
    }
}
pub(super) fn independent(path: &str, rules: &[Rule]) -> Result<(), Error> {
    if rules.iter().flat_map(Rule::written_paths).any(|target| {
        target == path
            || target
                .strip_prefix(path)
                .is_some_and(|s| s.starts_with('.'))
            || path
                .strip_prefix(target)
                .is_some_and(|s| s.starts_with('.'))
    }) {
        return Err(invalid(
            "object witnesses and alternative fields require independent context",
        ));
    }
    Ok(())
}
fn refuse(report: &mut ProjectionReport<'_>, rule: Option<usize>, reason: Refusal) -> bool {
    report.refusal = Some(reason);
    report.refused_rule = rule;
    false
}
pub(super) fn verify(
    plan: &ConversionPlan,
    route: usize,
    source: &[u8],
    context: &[u8],
    declarations: &BTreeMap<String, AssociationDeclaration>,
    report: &mut ProjectionReport<'_>,
) -> bool {
    let expected = plan
        .rules
        .iter()
        .filter_map(Rule::association_id)
        .chain(
            plan.source_owned_groups
                .iter()
                .flat_map(|g| g.owners.iter().map(|o| o.association_id.as_str())),
        )
        .collect::<BTreeSet<_>>();
    let peer_association = plan
        .peer_records
        .as_ref()
        .and_then(super::PeerRecordGroup::association_id);
    let fresh_association = plan
        .fresh_records
        .as_ref()
        .and_then(super::FreshRecordGroup::association_id)
        .map(String::as_str);
    if !expected.iter().all(|key| declarations.contains_key(*key))
        || !declarations.keys().all(|key| {
            expected.contains(key.as_str())
                || peer_association == Some(key.as_str())
                || fresh_association == Some(key.as_str())
        })
    {
        return refuse(report, None, Refusal::Association);
    }
    if super::associations::declarations_budget(declarations).is_err() {
        return refuse(report, None, Refusal::Association);
    }
    let mut forward = BTreeMap::<String, String>::new();
    let mut reverse = BTreeMap::<String, String>::new();
    let mut retained_bytes = 0_usize;
    for (index, rule) in plan.rules.iter().enumerate() {
        let Some(association_id) = rule.association_id() else {
            continue;
        };
        let verification = plan.object_plans[route][index]
            .as_ref()
            .zip(declarations.get(association_id))
            .and_then(|(p, d)| p.verify(source, context, d).ok());
        let Some(verification) = verification else {
            return refuse(report, Some(index), Refusal::Association);
        };
        for p in verification.parents.iter().chain(&verification.pairs) {
            retained_bytes = retained_bytes
                .saturating_add(p.source.len())
                .saturating_add(p.target.len());
        }
        for p in verification
            .source_absent
            .iter()
            .chain(&verification.source_empty_collections)
            .chain(&verification.target_absent)
            .chain(&verification.target_empty_collections)
            .chain(&verification.target_unmatched)
        {
            retained_bytes = retained_bytes.saturating_add(p.len());
        }
        for reference in &verification.references {
            retained_bytes = retained_bytes
                .saturating_add(reference.source.len())
                .saturating_add(reference.reference.len())
                .saturating_add(reference.target.len());
            if forward
                .get(&reference.source)
                .is_some_and(|p| p != &reference.target)
                || reverse
                    .get(&reference.target)
                    .is_some_and(|p| p != &reference.source)
            {
                return refuse(report, Some(index), Refusal::Association);
            }
            forward.insert(reference.source.clone(), reference.target.clone());
            reverse.insert(reference.target.clone(), reference.source.clone());
        }
        let Some(retained) = retain_wrapper_evidence(
            retained_bytes,
            verification.source_field_presence.as_ref(),
            verification.target_scope.as_ref(),
            &verification.target_wrappers,
            Limits::default().max_bytes,
        ) else {
            return refuse(report, Some(index), Refusal::Association);
        };
        retained_bytes = retained;
        let Some(retained) = retain_reference_chains(
            retained_bytes,
            &verification.reference_chains,
            Limits::default().max_bytes,
        ) else {
            return refuse(report, Some(index), Refusal::Association);
        };
        retained_bytes = retained;
        // Parents shared by different rules must keep the same explicit mapping.
        for pair in &verification.parents {
            if forward.get(&pair.source).is_some_and(|p| p != &pair.target)
                || reverse.get(&pair.target).is_some_and(|p| p != &pair.source)
            {
                return refuse(report, Some(index), Refusal::Association);
            }
            forward.insert(pair.source.clone(), pair.target.clone());
            reverse.insert(pair.target.clone(), pair.source.clone());
        }
        report.object_associations.push(AssociationResult {
            rule_index: index,
            association_id: association_id.into(),
            verification,
        });
    }
    true
}
pub(super) fn typed_owner<'a>(
    mut node: RawNode<'a>,
    pointer: &str,
) -> Result<Vec<Segment<'a>>, Error> {
    let mut result = Vec::new();
    for part in pointer
        .strip_prefix('/')
        .ok_or_else(|| invalid("invalid verified pointer"))?
        .split('/')
    {
        match node.kind() {
            Kind::Object => {
                let decoded = part.replace("~1", "/").replace("~0", "~");
                let (key, child) = node
                    .members()
                    .and_then(|mut m| m.find(|(k, _)| *k == decoded))
                    .ok_or_else(|| invalid("verified object location disappeared"))?;
                result.push(Segment::Key(key));
                node = child;
            }
            Kind::Array => {
                let index = part
                    .parse::<usize>()
                    .map_err(|_| invalid("invalid verified index"))?;
                node = node
                    .items()
                    .and_then(|mut items| items.nth(index))
                    .ok_or_else(|| invalid("verified array location disappeared"))?;
                result.push(Segment::Index(index));
            }
            _ => return Err(invalid("verified path crosses non-container")),
        }
    }
    Ok(result)
}
fn child_pointer(owner: &str, field: &str) -> String {
    format!("{owner}/{}", field.replace('~', "~0").replace('/', "~1"))
}
enum ProjectionDomain {
    Timestamp,
    Boolean,
    Text,
    TextArray,
    TextArrayIdentity,
    NonnegativeInteger,
    SignedInteger,
    IntegerFallbackNumber,
    IntegerFallbackDecimal {
        max_bytes: usize,
    },
    IntegerDecimal {
        max_bytes: usize,
        array: bool,
    },
    JsonValue {
        max_bytes: usize,
        array: bool,
        object_only: bool,
    },
}
pub(super) fn project<'p>(
    plan: &'p ConversionPlan,
    input: &RawDocument<'_>,
    base: &RawDocument<'_>,
    staged: &RawDocument<'_>,
    report: &mut ProjectionReport<'p>,
) -> Result<Option<String>, Error> {
    let mut insertions = Vec::new();
    let mut destinations = BTreeMap::<String, (usize, Option<RawNode<'_>>)>::new();
    let mut generated_bytes = 0_usize;
    let mut report_bytes = 0_usize;
    for association_index in 0..report.object_associations.len() {
        let index = report.object_associations[association_index].rule_index;
        if matches!(
            &plan.rules[index],
            Rule::ObjectPairedEnumeration(_) | Rule::ObjectGeographic(_)
        ) {
            continue;
        }
        let fields: Vec<(&str, &str, &[String], ProjectionDomain)> = match &plan.rules[index] {
            Rule::ObjectNonnegativeInteger(r) => vec![(
                &r.source_value_field,
                &r.target_path,
                &r.forbidden_target_fields,
                ProjectionDomain::NonnegativeInteger,
            )],
            Rule::ObjectSignedIntegerOrDecimal(r) => vec![
                (
                    &r.source_value_field,
                    &r.target_path,
                    &[],
                    ProjectionDomain::IntegerFallbackNumber,
                ),
                (
                    &r.source_value_field,
                    &r.target_decimal_path,
                    &[],
                    ProjectionDomain::IntegerFallbackDecimal {
                        max_bytes: r.max_decimal_bytes,
                    },
                ),
            ],
            Rule::ObjectBoolean(r) => vec![(
                &r.source_value_field,
                &r.target_path,
                &[],
                ProjectionDomain::Boolean,
            )],
            Rule::ObjectPreservedTimestampPair(r) => vec![
                (
                    &r.source_value_field,
                    &r.target_path,
                    &[],
                    ProjectionDomain::SignedInteger,
                ),
                (
                    &r.source_datetime_field,
                    &r.target_datetime_path,
                    &[],
                    ProjectionDomain::Text,
                ),
            ],
            Rule::ObjectPairedTimestampMillis(r) => vec![(
                &r.source_value_field,
                &r.target_path,
                &[],
                ProjectionDomain::Timestamp,
            )],
            Rule::ObjectText(r) => vec![(
                &r.source_value_field,
                &r.target_path,
                &[],
                match r.source_encoding {
                    ObjectTextSourceEncoding::JsonValue {
                        max_bytes,
                        object_only,
                    } => ProjectionDomain::JsonValue {
                        max_bytes,
                        object_only,
                        array: r.target_encoding.is_array(),
                    },
                    ObjectTextSourceEncoding::IntegerDecimal { max_bytes } => {
                        ProjectionDomain::IntegerDecimal {
                            max_bytes,
                            array: r.target_encoding.is_array(),
                        }
                    }
                    ObjectTextSourceEncoding::Text if r.target_encoding.is_array() => {
                        ProjectionDomain::TextArray
                    }
                    ObjectTextSourceEncoding::Text => ProjectionDomain::Text,
                    ObjectTextSourceEncoding::TextArray => ProjectionDomain::TextArrayIdentity,
                },
            )],
            Rule::ObjectString(r) => vec![(
                &r.source_value_field,
                &r.target_path,
                &[],
                ProjectionDomain::Text,
            )],
            Rule::ObjectUidPair(r) => vec![
                ("uid", &r.target_path, &[], ProjectionDomain::Text),
                (
                    "uid_numeric",
                    &r.target_numeric_path,
                    &[],
                    ProjectionDomain::SignedInteger,
                ),
            ],
            _ => return Err(invalid("object rule differs")),
        };
        let mut changed = false;
        let mut existing = false;
        for (source_field, target_path, forbidden, domain) in fields {
            let text = matches!(domain, ProjectionDomain::Text | ProjectionDomain::TextArray);
            let array = matches!(
                domain,
                ProjectionDomain::TextArray
                    | ProjectionDomain::IntegerDecimal { array: true, .. }
                    | ProjectionDomain::JsonValue { array: true, .. }
            );
            let signed = matches!(
                domain,
                ProjectionDomain::SignedInteger | ProjectionDomain::IntegerFallbackNumber
            );
            let (_, leaf) = target_path
                .rsplit_once('.')
                .ok_or_else(|| invalid("object leaf missing"))?;

            for pair_index in 0..report.object_associations[association_index]
                .verification
                .pairs
                .len()
            {
                let pair = &report.object_associations[association_index]
                    .verification
                    .pairs[pair_index];
                let source = resolve_pointer(input.root(), &pair.source)
                    .ok_or_else(|| invalid("verified source missing"))?;
                let target = resolve_pointer(base.root(), &pair.target)
                    .ok_or_else(|| invalid("verified target missing"))?;
                if let Some(prepared) = &plan.uid_pairs[index]
                    && let Err(reason) = prepared.check_occurrence(source, target)
                {
                    refuse(report, Some(index), reason);
                    return Ok(None);
                }
                if let Some(prepared) = &plan.object_timestamp_pairs[index]
                    && let Err(reason) = prepared.validate(source)
                {
                    refuse(report, Some(index), reason);
                    return Ok(None);
                }
                let source_value = source.get(source_field);
                let datetime = match &plan.rules[index] {
                    Rule::ObjectPairedTimestampMillis(r) => source.get(&r.source_datetime_field),
                    _ => None,
                };
                let original = if matches!(domain, ProjectionDomain::Timestamp) {
                    source_value.or(datetime)
                } else if matches!(
                    domain,
                    ProjectionDomain::IntegerFallbackNumber
                        | ProjectionDomain::IntegerFallbackDecimal { .. }
                ) {
                    match source_value {
                        Some(value) => {
                            let Some(number) = value.number().filter(|n| n.is_integer()) else {
                                refuse(report, Some(index), Refusal::SourceValue);
                                return Ok(None);
                            };
                            let numeric = matches!(domain, ProjectionDomain::IntegerFallbackNumber);
                            (number.as_i64().is_some() == numeric).then_some(value)
                        }
                        None => None,
                    }
                } else {
                    source_value
                };
                let current = target.get(leaf);
                let canonical = if matches!(domain, ProjectionDomain::Timestamp) {
                    match super::temporal_values::timestamp_fields(source_value, datetime) {
                        Ok(value) => value,
                        Err(error) => {
                            refuse(report, Some(index), super::temporal::refusal(error));
                            return Ok(None);
                        }
                    }
                } else if let (
                    ProjectionDomain::IntegerDecimal { max_bytes, .. }
                    | ProjectionDomain::IntegerFallbackDecimal { max_bytes },
                    Some(node),
                ) = (&domain, original)
                {
                    let Some(number) = node.number().filter(|n| n.is_integer()) else {
                        refuse(report, Some(index), Refusal::SourceValue);
                        return Ok(None);
                    };
                    let Some(decimal) = number.integer_text(*max_bytes) else {
                        refuse(report, Some(index), Refusal::OutputLimit);
                        return Ok(None);
                    };
                    Some(decimal)
                } else if let (
                    ProjectionDomain::JsonValue {
                        max_bytes,
                        object_only,
                        ..
                    },
                    Some(node),
                ) = (&domain, original)
                {
                    if *object_only && node.kind() != Kind::Object {
                        refuse(report, Some(index), Refusal::SourceValue);
                        return Ok(None);
                    }
                    let limit = (*max_bytes)
                        .min(Limits::default().max_bytes.saturating_sub(generated_bytes));
                    let Some(compact) = super::projection::compact_json(node, limit)? else {
                        refuse(report, Some(index), Refusal::OutputLimit);
                        return Ok(None);
                    };
                    Some(compact)
                } else {
                    None
                };
                let expected_text = canonical
                    .as_deref()
                    .or_else(|| original.and_then(|n| n.string()));
                let matches_json = |node: RawNode<'_>| {
                    node.string().is_some_and(|text| {
                        RawDocument::parse(text.as_bytes()).is_ok_and(|document| {
                            original.is_some_and(|value| value.same_value(document.root()))
                        })
                    })
                };
                let reason = if original.is_some_and(|n| {
                    if matches!(
                        domain,
                        ProjectionDomain::IntegerDecimal { .. }
                            | ProjectionDomain::IntegerFallbackDecimal { .. }
                            | ProjectionDomain::JsonValue { .. }
                            | ProjectionDomain::Timestamp
                    ) {
                        false // The exact integer and bounded encoding were checked above.
                    } else if matches!(domain, ProjectionDomain::Boolean) {
                        n.boolean().is_none()
                    } else if matches!(domain, ProjectionDomain::TextArrayIdentity) {
                        !n.items()
                            .is_some_and(|mut items| items.all(|item| item.string().is_some()))
                    } else if text {
                        n.string().is_none()
                    } else {
                        !n.number()
                            .and_then(|v| v.as_i64())
                            .is_some_and(|v| signed || v >= 0)
                    }
                }) {
                    Some(Refusal::SourceValue)
                } else if forbidden.iter().any(|f| target.get(f).is_some()) {
                    Some(Refusal::TargetConflict)
                } else if original.is_none() && current.is_some() {
                    Some(if source_value.is_some() {
                        Refusal::TargetConflict
                    } else {
                        Refusal::TargetWithoutSource
                    })
                } else if current.is_some_and(|n| {
                    if matches!(domain, ProjectionDomain::Timestamp) {
                        let actual = if n.string().is_some() {
                            super::temporal_values::timestamp_fields(None, Some(n))
                        } else {
                            super::temporal_values::timestamp_fields(Some(n), None)
                        };
                        !actual.is_ok_and(|value| value.as_deref() == canonical.as_deref())
                    } else if matches!(domain, ProjectionDomain::TextArrayIdentity) {
                        !original.is_some_and(|value| value.same_value(n))
                    } else if array {
                        !n.items().is_some_and(|mut items| {
                            items.len() == 1
                                && if matches!(domain, ProjectionDomain::JsonValue { .. }) {
                                    items.next().is_some_and(matches_json)
                                } else {
                                    items.next().and_then(|v| v.string()) == expected_text
                                }
                        })
                    } else if matches!(domain, ProjectionDomain::JsonValue { .. }) {
                        !matches_json(n)
                    } else if matches!(domain, ProjectionDomain::Boolean) {
                        n.boolean() != original.and_then(|value| value.boolean())
                    } else if text
                        || matches!(
                            domain,
                            ProjectionDomain::IntegerDecimal { .. }
                                | ProjectionDomain::IntegerFallbackDecimal { .. }
                        )
                    {
                        n.string() != expected_text
                    } else {
                        n.number().and_then(|v| v.as_i64())
                            != original.and_then(|n| n.number()).and_then(|v| v.as_i64())
                    }
                }) {
                    Some(Refusal::TargetConflict)
                } else {
                    None
                };
                if let Some(reason) = reason {
                    refuse(report, Some(index), reason);
                    return Ok(None);
                }
                let destination = child_pointer(&pair.target, leaf);
                let shared = if let Some((prior_index, prior)) = destinations.get(&destination) {
                    if !super::reference_text::separate_routes(
                        &plan.rules[*prior_index],
                        &plan.rules[index],
                    ) || original.and_then(|node| node.string())
                        != prior.and_then(|node| node.string())
                    {
                        refuse(report, Some(index), Refusal::TargetConflict);
                        return Ok(None);
                    }
                    true
                } else {
                    destinations.insert(destination, (index, original));
                    false
                };
                let effect = match (original, current) {
                    (None, None) => Effect::Absent,
                    (Some(_), Some(_)) => {
                        existing = true;
                        Effect::AlreadyPresent
                    }
                    (Some(_), None) if shared => {
                        // One edit, but one source-to-destination trace for every role.
                        changed = true;
                        Effect::Copy
                    }
                    (Some(node), None) => {
                        let mut path = typed_owner(staged.root(), &pair.target)?;
                        path.push(Segment::Key(leaf));
                        generated_bytes = generated_bytes
                            .saturating_add(canonical.as_ref().map_or(0, String::len));
                        if generated_bytes > Limits::default().max_bytes {
                            refuse(report, Some(index), Refusal::OutputLimit);
                            return Ok(None);
                        }
                        let mapped = canonical.is_some();
                        insertions.push((node, path, array, canonical));
                        changed = true;
                        if mapped { Effect::Map } else { Effect::Copy }
                    }
                    _ => return Err(invalid("unhandled object count source absence")),
                };
                let trace_fields = match &plan.rules[index] {
                    Rule::ObjectPairedTimestampMillis(r) => {
                        vec![source_field, r.source_datetime_field.as_str()]
                    }
                    _ => vec![source_field],
                };
                for field in trace_fields {
                    let source_pointer = child_pointer(&pair.source, field);
                    let target_pointer = child_pointer(&pair.target, leaf);
                    report_bytes = report_bytes
                        .saturating_add(source_pointer.len())
                        .saturating_add(target_pointer.len());
                    if report_bytes > Limits::default().max_bytes {
                        refuse(report, Some(index), Refusal::OutputLimit);
                        return Ok(None);
                    }
                    report.object_occurrences.push(OccurrenceResult {
                        rule_index: index,
                        source_pointer,
                        target_pointer,
                        effect: if matches!(domain, ProjectionDomain::Timestamp)
                            && source.get(field).is_none()
                        {
                            Effect::Absent
                        } else {
                            effect
                        },
                    });
                }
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
    let mut encoded_bytes = 0_usize;
    let mut encodings = Vec::new();
    for (value, _, array, canonical) in &insertions {
        let encoded = if *array || canonical.is_some() {
            let text = match canonical {
                Some(text) => {
                    let limit = Limits::default()
                        .max_bytes
                        .saturating_sub(encoded_bytes)
                        .saturating_sub(if *array { 2 } else { 0 });
                    let Some(encoded) = super::projection::encoded_text(text, limit)? else {
                        refuse(report, None, Refusal::OutputLimit);
                        return Ok(None);
                    };
                    encoded
                }
                None => value.write_compact()?,
            };
            let text = if *array { format!("[{text}]") } else { text };
            encoded_bytes = encoded_bytes.saturating_add(text.len());
            if encoded_bytes > Limits::default().max_bytes {
                refuse(report, None, Refusal::OutputLimit);
                return Ok(None);
            }
            Some(text)
        } else {
            None
        };
        encodings.push(encoded);
    }
    let documents = encodings
        .iter()
        .map(|text| {
            text.as_ref()
                .map(|s| RawDocument::parse(s.as_bytes()))
                .transpose()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let edits = insertions
        .iter()
        .zip(&documents)
        .map(|((value, path, _, _), encoded)| LocatedEdit {
            value: encoded.as_ref().map_or(*value, RawDocument::root),
            target: path,
        })
        .collect::<Vec<_>>();
    let candidate = edit::render_at(staged.root(), &edits)?;
    if candidate.is_none() {
        refuse(report, None, Refusal::OutputLimit);
    }
    // Report rule order is the authored order even when scalar staging ran first.
    report
        .rules
        .sort_by_key(|r| plan.rules.iter().position(|p| std::ptr::eq(p, r.rule)));
    Ok(candidate)
}

fn retain_wrapper_evidence(
    mut bytes: usize,
    presence: Option<&super::SourceFieldPresenceVerification>,
    scope: Option<&super::TargetScopeVerification>,
    wrappers: &[super::OccurrencePair],
    limit: usize,
) -> Option<usize> {
    let values = presence
        .into_iter()
        .flat_map(|p| std::iter::once(&p.field).chain(&p.excluded))
        .chain(scope.into_iter().flat_map(|s| {
            [&s.scope.field, &s.scope.value]
                .into_iter()
                .chain(&s.excluded)
        }))
        .chain(wrappers.iter().flat_map(|p| [&p.source, &p.target]));
    for value in values {
        bytes = bytes.checked_add(value.len())?;
        if bytes > limit {
            return None;
        }
    }
    (bytes <= limit).then_some(bytes)
}

fn retain_reference_chains(
    bytes: usize,
    chains: &[super::reference_text::ReferenceChainVerification],
    limit: usize,
) -> Option<usize> {
    let mut bytes = bytes;
    for chain in chains {
        for value in std::iter::once(chain.source.as_str())
            .chain(std::iter::once(chain.anchor.as_str()))
            .chain(chain.references.iter().map(String::as_str))
            .chain(chain.target.as_deref())
        {
            bytes = bytes.checked_add(value.len())?;
            if bytes > limit {
                return None;
            }
        }
    }
    (bytes <= limit).then_some(bytes)
}
#[cfg(test)]
#[path = "association_chain_budget_tests.rs"]
mod association_chain_budget_tests;
