//! Preserve the DNS response reported by the class on its referenced event header.
use super::{
    ConversionPlan, DnsResponseCodeRule, Effect, Error, ProjectionReport, Refusal, Rule,
    RuleResult, TargetResult, invalid, object_integer,
};
use crate::{
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{self, LocatedEdit, Segment},
    },
    raw_document::{RawDocument, RawNode},
    validation::{NativeAnchorReference, ValidationPlan, resolve_pointer},
};
use std::collections::BTreeSet;

pub(super) fn check(rule: &DnsResponseCodeRule) -> Result<(), Error> {
    let ids = rule.codes().collect::<BTreeSet<_>>();
    let known_values: BTreeSet<_> = rule
        .known_values
        .iter()
        .map(|value| &value.target_value)
        .collect();
    if rule.source_field != "rcode_id"
        || rule.source_label_field != "rcode"
        || rule.target_path != "dns.response_code"
        || rule.target_label_path != "dns.ecspect.header.response_code_label"
        || rule.target_group_path != "dns.ecspect.header.response_code_group"
        || rule.target_unmapped_path != "dns.ecspect.header.unmapped_response_code"
        || rule.target_object != "objects/extensions/dns_header"
        || rule.anchor_reference != "dns_event_header_ref"
        || rule.anchor_source != "event.ecspect.dns.header_ref"
        || rule.anchor_target != "dns.ecspect.header"
        || rule.unmapped_codes != [99]
        || rule
            .grouped_values
            .iter()
            .map(|value| (value.source_id, value.target_value.as_str()))
            .ne([(24, "unassigned"), (25, "reserved")])
        || rule.known_values.len() != 20
        || known_values.len() != rule.known_values.len()
        || ids.len() != rule.known_values.len() + 3
        || rule.known_values.iter().any(|value| {
            value.target_value.is_empty()
                || value.target_value.len() > 32
                || !value
                    .target_value
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
        })
    {
        return Err(invalid(
            "invalid DNS response code owner, reference or domain",
        ));
    }
    Ok(())
}

pub(super) fn check_target(rule: &DnsResponseCodeRule, plan: &ValidationPlan) -> Result<(), Error> {
    NativeAnchorReference::compile(
        plan,
        &rule.anchor_reference,
        &rule.anchor_source,
        &rule.anchor_target,
    )?;
    if !plan.replacement_is_current_base_field(&rule.target_path)
        || !plan.occurrence_scalar(&rule.target_label_path, true)
        || !plan.occurrence_scalar(&rule.target_group_path, true)
        || !plan.occurrence_scalar(&rule.target_unmapped_path, false)
    {
        return Err(invalid(
            "DNS response rule requires a scalar DNS response and three header leaves",
        ));
    }
    for (path, values) in [
        (&rule.target_path, &rule.known_values),
        (&rule.target_group_path, &rule.grouped_values),
    ] {
        for value in values {
            let bytes = serde_json::to_vec(&value.target_value)?;
            let document = RawDocument::parse(&bytes)?;
            let admitted = if path == &rule.target_path {
                plan.admits_unconditional_projection_scalar(path, document.root())
            } else {
                plan.admits_contextual_projection_occurrence(path, document.root())
            };
            if !admitted {
                return Err(invalid("DNS response branch is outside the target schema"));
            }
        }
    }
    let raw = RawDocument::parse(b"99")?;
    if !plan.admits_contextual_projection_occurrence(&rule.target_unmapped_path, raw.root()) {
        return Err(invalid("DNS header does not admit the source Other code"));
    }
    Ok(())
}

fn same(left: RawNode<'_>, right: RawNode<'_>) -> bool {
    if let Some(text) = left.string() {
        right.string() == Some(text)
    } else {
        left.number()
            .zip(right.number())
            .is_some_and(|(a, b)| a.as_u64() == b.as_u64())
    }
}

fn leaf_effect(value: Option<RawNode<'_>>, target: Option<RawNode<'_>>) -> Result<Effect, Refusal> {
    match (value, target) {
        (None, None) => Ok(Effect::Absent),
        (None, Some(_)) => Err(Refusal::TargetWithoutSource),
        (Some(wanted), Some(observed)) if same(wanted, observed) => Ok(Effect::AlreadyPresent),
        (Some(_), Some(_)) => Err(Refusal::TargetConflict),
        (Some(_), None) => Ok(Effect::Project),
    }
}

pub(super) fn project<'p>(
    plan: &'p ConversionPlan,
    index: usize,
    rule_index: usize,
    input: &RawDocument<'_>,
    base: &RawDocument<'_>,
    staged: &RawDocument<'_>,
    report: &mut ProjectionReport<'p>,
) -> Result<Option<String>, Error> {
    let stored = &plan.rules[rule_index];
    let Rule::DnsResponseCode(rule) = stored else {
        return Err(invalid("missing prepared DNS response rule"));
    };
    let refuse = |report: &mut ProjectionReport<'_>, reason| {
        report.refusal = Some(reason);
        report.refused_rule = Some(rule_index);
        Ok(None)
    };
    let source = input.root();
    let code = source.get(&rule.source_field);
    let id = code
        .and_then(|node| node.number())
        .and_then(|number| number.as_u64());
    let label = source.get(&rule.source_label_field);
    let caption = label.and_then(|node| node.string());
    let prepared = plan.enumerations[rule_index]
        .as_ref()
        .ok_or_else(|| invalid("missing DNS source vocabulary"))?;
    if code.is_some() && id.is_none()
        || label.is_some() && (caption.is_none() || id.is_none())
        || prepared.check_pair(id, caption).is_err()
    {
        return refuse(report, Refusal::SourceValue);
    }
    let reference = NativeAnchorReference::compile(
        &plan.plans[index],
        &rule.anchor_reference,
        &rule.anchor_source,
        &rule.anchor_target,
    )?;
    let target_ref = observe(base.root(), &["event", "ecspect", "dns", "header_ref"]);
    if code.is_none() && label.is_none() && target_ref.observation.state == ObservationState::Absent
    {
        if observe(base.root(), &["dns", "response_code"])
            .observation
            .state
            != ObservationState::Absent
        {
            return refuse(report, Refusal::TargetWithoutSource);
        }
        report.rules.push(RuleResult {
            rule: stored,
            effect: Effect::Absent,
            targets: Vec::new(),
        });
        return edit::render_at(staged.root(), &[]);
    }
    let pointer = match reference.resolve(base) {
        Ok(value) => value,
        Err(_) => return refuse(report, Refusal::Association),
    };
    let Some(original_header) = resolve_pointer(base.root(), pointer) else {
        return refuse(report, Refusal::Association);
    };
    if !matches!(
        original_header
            .get("layout")
            .and_then(|value| value.string()),
        Some("event" | "event_flags")
    ) {
        return refuse(report, Refusal::Association);
    }
    let header = object_integer::typed_owner(staged.root(), pointer)?;
    let known = id
        .and_then(|code| {
            rule.known_values
                .iter()
                .find(|value| value.source_id == code)
        })
        .map(|value| serde_json::to_vec(&value.target_value))
        .transpose()?;
    let group = id
        .and_then(|code| {
            rule.grouped_values
                .iter()
                .find(|value| value.source_id == code)
        })
        .map(|value| serde_json::to_vec(&value.target_value))
        .transpose()?;
    let known = known
        .as_ref()
        .map(|bytes| RawDocument::parse(bytes))
        .transpose()?;
    let group = group
        .as_ref()
        .map(|bytes| RawDocument::parse(bytes))
        .transpose()?;
    let unmapped = if id == Some(99) { code } else { None };
    let mut label_path = header.clone();
    label_path.push(Segment::Key("response_code_label"));
    let mut group_path = header.clone();
    group_path.push(Segment::Key("response_code_group"));
    let mut unmapped_path = header;
    unmapped_path.push(Segment::Key("unmapped_response_code"));
    let response_path = [Segment::Key("dns"), Segment::Key("response_code")];
    let mut edits = Vec::new();
    let mut targets = Vec::new();
    for (name, location, original, value) in [
        (
            rule.target_path.as_str(),
            response_path.as_slice(),
            observe(base.root(), &["dns", "response_code"]).node,
            known.as_ref().map(RawDocument::root),
        ),
        (
            rule.target_label_path.as_str(),
            label_path.as_slice(),
            original_header.get("response_code_label"),
            label,
        ),
        (
            rule.target_group_path.as_str(),
            group_path.as_slice(),
            original_header.get("response_code_group"),
            group.as_ref().map(RawDocument::root),
        ),
        (
            rule.target_unmapped_path.as_str(),
            unmapped_path.as_slice(),
            original_header.get("unmapped_response_code"),
            unmapped,
        ),
    ] {
        let effect = match leaf_effect(value, original) {
            Ok(effect) => effect,
            Err(reason) => return refuse(report, reason),
        };
        if let (Effect::Project, Some(value)) = (effect, value) {
            edits.push(LocatedEdit {
                value,
                target: location,
            });
        }
        targets.push(TargetResult {
            target_path: name,
            effect,
        });
    }
    let effect = if !edits.is_empty() {
        Effect::Project
    } else if targets
        .iter()
        .any(|target| matches!(target.effect, Effect::AlreadyPresent))
    {
        Effect::AlreadyPresent
    } else {
        Effect::Absent
    };
    let Some(candidate) = edit::render_at(staged.root(), &edits)? else {
        return refuse(report, Refusal::OutputLimit);
    };
    report.rules.push(RuleResult {
        rule: stored,
        effect,
        targets,
    });
    Ok(Some(candidate))
}
