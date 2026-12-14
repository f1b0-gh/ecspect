//! Stage bounded generated strings alongside borrowed exact input values.
use super::{
    ConversionPlan, Effect, Error, ProjectionReport, Refusal, Rule, RuleResult, TargetResult,
    invalid,
};
use crate::{
    packages::{ObservationState, retirement::observe, transition::edit},
    raw_document::{Kind, Limits, RawDocument, RawNode},
};

enum Value<'a> {
    Original(RawNode<'a>),
    Text(&'a str),
    EncodedJson(RawNode<'a>),
    DateText(String),
    GeneratedText(String),
    Integer(i64),
}
struct Desired<'a> {
    value: Option<Value<'a>>,
    source_present: bool,
    preserve_context: bool,
}
fn slot(value: Option<Value<'_>>, source_present: bool) -> Desired<'_> {
    Desired {
        value,
        source_present,
        preserve_context: false,
    }
}
struct Failure<'p> {
    reason: Refusal,
    source_path: Option<&'p str>,
}
impl From<Refusal> for Failure<'_> {
    fn from(reason: Refusal) -> Self {
        Self {
            reason,
            source_path: None,
        }
    }
}
fn desired<'p: 'a, 'a>(
    plan: &'p ConversionPlan,
    index: usize,
    root: RawNode<'a>,
    context: RawNode<'_>,
) -> Result<Vec<Desired<'a>>, Failure<'p>> {
    match &plan.rules[index] {
        Rule::RawDataFingerprint(rule) => {
            let reported = plan.fingerprints[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?
                .read(root.get(&rule.source_field))
                .map_err(|path| Failure {
                    reason: Refusal::SourceValue,
                    source_path: Some(path),
                })?;
            let Some(reported) = reported else {
                return Ok(plan.rules[index]
                    .targets()
                    .map(|_| slot(None, false))
                    .collect());
            };
            let mut slots = vec![slot(Some(Value::Original(reported.value)), true)];
            for ((_, _, component), pair) in rule.components().into_iter().zip(reported.pairs) {
                let known = pair
                    .code
                    .and_then(|id| component.known_values.iter().find(|v| v.source_id == id))
                    .map(|v| Value::Text(v.target_value.as_str()));
                let unmapped = if pair.code.is_some_and(|id| matches!(id, 0 | 99)) {
                    pair.original.map(Value::Original)
                } else {
                    None
                };
                slots.extend([
                    slot(known, pair.original.is_some()),
                    slot(pair.label.map(Value::Original), pair.label.is_some()),
                    slot(unmapped, pair.original.is_some()),
                ]);
            }
            Ok(slots)
        }
        Rule::ReportedHassh(rule) => {
            let Some(role) = root.get(&rule.source_field) else {
                return Ok(plan.rules[index]
                    .targets()
                    .map(|_| Desired {
                        value: None,
                        source_present: false,
                        preserve_context: true,
                    })
                    .collect());
            };
            if role.members().is_none_or(|mut fields| {
                fields.any(|(field, _)| !matches!(field, "algorithm" | "fingerprint"))
            }) {
                return Err(Failure {
                    reason: Refusal::SourceValue,
                    source_path: Some(&rule.source_field),
                });
            }
            let algorithms = role.get("algorithm");
            if algorithms.is_some_and(|node| node.string().is_none()) {
                return Err(Failure {
                    reason: Refusal::SourceValue,
                    source_path: Some(&rule.source_field),
                });
            }
            let hash = plan.fingerprints[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?
                .read(role.get("fingerprint"))
                .map_err(|path| Failure {
                    reason: Refusal::SourceValue,
                    source_path: Some(path),
                })?
                .ok_or(Refusal::SourceValue)?;
            let mut slots = vec![
                slot(algorithms.map(Value::Original), algorithms.is_some()),
                slot(Some(Value::Original(hash.value)), true),
            ];
            for ((_, _, component), pair) in
                rule.fingerprint.components().into_iter().zip(hash.pairs)
            {
                let known = pair
                    .code
                    .and_then(|id| {
                        component
                            .known_values
                            .iter()
                            .find(|value| value.source_id == id)
                    })
                    .map(|value| Value::Text(value.target_value.as_str()));
                let label = if known.is_none() {
                    pair.label.map(Value::Original)
                } else {
                    None
                };
                let unmapped = if pair.code.is_some_and(|code| matches!(code, 0 | 99)) {
                    pair.original.map(Value::Original)
                } else {
                    None
                };
                slots.extend([
                    slot(known, pair.original.is_some()),
                    slot(label, pair.label.is_some()),
                    slot(unmapped, pair.original.is_some()),
                ]);
            }
            Ok(slots)
        }
        Rule::PairedTimestampMillis(rule) => {
            let epoch = root.get(&rule.source_field);
            let text = root.get(&rule.source_datetime_field);
            let prepared = plan.timestamps[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?;
            prepared.check_presence(epoch.is_some())?;
            let value = super::temporal_values::timestamp_fields(epoch, text)
                .map_err(super::temporal::refusal)?;
            prepared.check_condition(root, epoch.is_some() || text.is_some())?;
            Ok(vec![slot(
                value.map(Value::DateText),
                epoch.is_some() || text.is_some(),
            )])
        }
        Rule::TimezoneOffsetMinutes(rule) => {
            let source = root.get(&rule.source_field);
            plan.timestamps[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?
                .check_presence(source.is_some())?;
            let value =
                super::timezone::offset_minutes(source).map_err(|_| Refusal::SourceValue)?;
            Ok(vec![slot(
                value.map(Value::GeneratedText),
                source.is_some(),
            )])
        }
        Rule::DurationMillisToNanos(rule) => {
            let source = root.get(&rule.source_field);
            let prepared = plan.timestamps[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?;
            prepared.check_presence(source.is_some())?;
            let value = source
                .map(super::temporal_values::duration_field)
                .transpose()
                .map_err(super::temporal::refusal)?;
            prepared.check_condition(root, source.is_some())?;
            Ok(vec![slot(value.map(Value::Integer), source.is_some())])
        }
        Rule::ObjectNonnegativeInteger(_)
        | Rule::ObjectGeographic(_)
        | Rule::SingletonGeographic(_)
        | Rule::ObjectString(_)
        | Rule::ObjectText(_)
        | Rule::ObjectPairedTimestampMillis(_)
        | Rule::ObjectPreservedTimestampPair(_)
        | Rule::ObjectBoolean(_)
        | Rule::ObjectSignedIntegerOrDecimal(_)
        | Rule::ObjectUidPair(_)
        | Rule::DnsResponseCode(_)
        | Rule::ObjectPairedEnumeration(_) => Ok(Vec::new()),
        Rule::SingletonUidPair(_) => {
            let pair = plan.uid_pairs[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?
                .values(root)?;
            Ok(pair
                .into_iter()
                .map(|value| slot(value.map(Value::Original), value.is_some()))
                .collect())
        }
        Rule::SingletonString(_) => {
            let original = plan.singleton_strings[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?
                .value(root)?;
            Ok(vec![slot(
                original.map(Value::Original),
                original.is_some(),
            )])
        }
        Rule::SingletonNonnegativeInteger(_) => {
            let original = plan.singletons[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?
                .value(root)?;
            Ok(vec![slot(
                original.map(Value::Original),
                original.is_some(),
            )])
        }
        Rule::ObjectToJsonText(rule) => {
            let original = root.get(&rule.source_field);
            if !rule.any_json_value && original.is_some_and(|v| v.kind() != Kind::Object)
                || original.is_none() && plan.required_scalars.contains(&rule.source_field)
            {
                return Err(Refusal::SourceValue.into());
            }
            Ok(vec![slot(
                original.map(Value::EncodedJson),
                original.is_some(),
            )])
        }
        Rule::GuardedSignedInteger(rule) => {
            let original = super::guarded_integer::value(
                rule,
                root,
                context,
                plan.required_scalars.contains(&rule.source_field),
            )?;
            Ok(vec![slot(
                original.map(Value::Original),
                original.is_some(),
            )])
        }
        Rule::SignedIntegerOrDecimal(rule) => {
            let original = root.get(&rule.source_field);
            let Some(original) = original else {
                if plan.required_scalars.contains(&rule.source_field) {
                    return Err(Refusal::SourceValue.into());
                }
                return Ok(vec![slot(None, false), slot(None, false)]);
            };
            let number = original
                .number()
                .filter(|n| n.is_integer())
                .ok_or(Refusal::SourceValue)?;
            if number.as_i64().is_some() {
                Ok(vec![
                    slot(Some(Value::Original(original)), true),
                    slot(None, true),
                ])
            } else {
                let text = number
                    .integer_text(rule.max_decimal_bytes)
                    .ok_or(Refusal::OutputLimit)?;
                Ok(vec![
                    slot(None, true),
                    slot(Some(Value::GeneratedText(text)), true),
                ])
            }
        }
        Rule::IdentityNonnegativeInteger(rule) if !rule.enum_codes.is_empty() => {
            let original = root.get(&rule.source_field);
            let valid_code = |node: RawNode<'_>| {
                node.number()
                    .and_then(|value| value.as_i64())
                    .is_some_and(|code| rule.enum_codes.binary_search(&code).is_ok())
            };
            let valid = |node: RawNode<'_>| {
                if rule.source_array {
                    node.items().is_some_and(|mut items| items.all(valid_code))
                } else {
                    valid_code(node)
                }
            };
            if original.is_some_and(|node| !valid(node))
                || original.is_none() && plan.required_scalars.contains(&rule.source_field)
            {
                return Err(Refusal::SourceValue.into());
            }
            Ok(vec![slot(
                original.map(Value::Original),
                original.is_some(),
            )])
        }
        rule @ (Rule::IdentityByteCount(_) | Rule::IdentityNonnegativeInteger(_)) => {
            let original = root.get(rule.source_field());
            let port = plan.port_scalars.contains(rule.source_field());
            let maximum = if port { i64::from(u16::MAX) } else { i64::MAX };
            let valid = |value: RawNode<'_>| {
                value
                    .number()
                    .and_then(|n| n.as_i64())
                    .is_some_and(|n| (0..=maximum).contains(&n))
            };
            if original.is_some_and(|value| !valid(value))
                || (port
                    && original.is_none()
                    && plan.required_scalars.contains(rule.source_field()))
            {
                return Err(Refusal::SourceValue.into());
            }
            Ok(vec![slot(
                original.map(Value::Original),
                original.is_some(),
            )])
        }
        rule @ (Rule::IdentityString(r) | Rule::LowercaseString(r)) => {
            let original = root.get(&r.source_field);
            let valid = |value: RawNode<'_>| {
                if r.source_array {
                    value
                        .items()
                        .is_some_and(|mut items| items.all(|item| item.string().is_some()))
                } else {
                    value.string().is_some()
                }
            };
            if original.is_some_and(|value| !valid(value))
                || original.is_none() && plan.required_scalars.contains(&r.source_field)
            {
                return Err(Refusal::SourceValue.into());
            }
            let value = if matches!(rule, Rule::LowercaseString(_)) {
                original
                    .map(|node| {
                        let text = node.string().ok_or(Refusal::SourceValue)?;
                        super::lowercase_text::normalize(text, Limits::default().max_bytes)
                            .map(Value::GeneratedText)
                            .ok_or(Refusal::OutputLimit)
                    })
                    .transpose()?
            } else {
                original.map(Value::Original)
            };
            Ok(vec![slot(value, original.is_some())])
        }
        Rule::IdentityBoolean(rule) => {
            let original = root.get(&rule.source_field);
            if original.is_some_and(|v| v.boolean().is_none()) {
                return Err(Refusal::SourceValue.into());
            }
            Ok(vec![slot(
                original.map(Value::Original),
                original.is_some(),
            )])
        }
        Rule::PairedIntegerEnumeration(rule) => {
            let code = root.get(&rule.source_field);
            let id = code
                .map(|value| {
                    value
                        .number()
                        .and_then(|number| number.as_u64())
                        .ok_or(Refusal::SourceValue)
                })
                .transpose()?;
            let label = root.get(&rule.source_label_field);
            let text = label
                .map(|value| value.string().ok_or(Refusal::SourceValue))
                .transpose()?;
            plan.enumerations[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?
                .check_pair(id, text)?;
            let alternate = id.is_some_and(|code| rule.fallback_contains(code));
            let mut writes = vec![
                slot(
                    code.filter(|_| !alternate).map(Value::Original),
                    code.is_some(),
                ),
                slot(label.map(Value::Original), label.is_some()),
            ];
            if rule.fallback.is_some() {
                writes.push(slot(
                    code.filter(|_| alternate).map(Value::Original),
                    code.is_some(),
                ));
            }
            Ok(writes)
        }
        Rule::PairedEnumeration(rule) => {
            let original = root.get(&rule.source_field);
            let id = original
                .map(|v| {
                    v.number()
                        .and_then(|n| n.as_u64())
                        .ok_or(Refusal::SourceValue)
                })
                .transpose()?;
            let label = root.get(&rule.source_label_field);
            let text = label
                .map(|v| v.string().ok_or(Refusal::SourceValue))
                .transpose()?;
            let prepared = plan.enumerations[index]
                .as_ref()
                .ok_or(Refusal::SourceValue)?;
            prepared.check_pair(id, text)?;
            let known = id
                .and_then(|id| rule.known_values.iter().find(|v| v.source_id == id))
                .map(|v| Value::Text(&v.target_value));
            let preserve_context = rule.native_detail.is_some() && known.is_none();
            let unmapped = if id.is_some_and(|id| rule.is_unmapped(id)) {
                original.map(Value::Original)
            } else {
                None
            };
            let mut slots = vec![
                Desired {
                    value: known,
                    source_present: original.is_some(),
                    preserve_context,
                },
                slot(label.map(Value::Original), label.is_some()),
                slot(unmapped, original.is_some()),
            ];
            if let Some(detail) = &rule.native_detail {
                let known = id
                    .and_then(|id| detail.known_values.iter().find(|v| v.source_id == id))
                    .map(|v| Value::Text(&v.target_value));
                slots.push(slot(known, original.is_some()));
            }
            Ok(slots)
        }
    }
}
fn same(left: RawNode<'_>, right: RawNode<'_>) -> bool {
    match (left.boolean(), left.string(), left.number()) {
        (Some(v), _, _) => right.boolean() == Some(v),
        (_, Some(v), _) => right.string() == Some(v),
        (_, _, Some(v)) => right.number().is_some_and(|other| v == other),
        _ => left.kind() == Kind::Array && left.same_value(right),
    }
}
fn refuse(report: &mut ProjectionReport<'_>, rule: usize, reason: Refusal) -> Option<String> {
    report.refusal = Some(reason);
    report.refused_rule = Some(rule);
    None
}
pub(super) fn candidate<'p>(
    plan: &'p ConversionPlan,
    input: &RawDocument<'_>,
    base: &RawDocument<'_>,
    report: &mut ProjectionReport<'p>,
) -> Result<Option<String>, Error> {
    let mut values = Vec::new();
    let mut failures = Vec::new();
    for index in 0..plan.rules.len() {
        match desired(plan, index, input.root(), base.root()) {
            Ok(slots) => {
                values.extend(slots);
                failures.push(None);
            }
            Err(reason) => {
                values.extend(plan.rules[index].targets().map(|_| slot(None, false)));
                failures.push(Some(reason));
            }
        }
    }
    let full: Vec<&'p str> = plan
        .rules
        .iter()
        .filter(|r| {
            !matches!(
                r,
                Rule::ObjectNonnegativeInteger(_)
                    | Rule::ObjectGeographic(_)
                    | Rule::SingletonGeographic(_)
                    | Rule::ObjectString(_)
                    | Rule::ObjectText(_)
                    | Rule::ObjectPairedTimestampMillis(_)
                    | Rule::ObjectPreservedTimestampPair(_)
                    | Rule::ObjectBoolean(_)
                    | Rule::ObjectSignedIntegerOrDecimal(_)
                    | Rule::ObjectUidPair(_)
                    | Rule::DnsResponseCode(_)
                    | Rule::ObjectPairedEnumeration(_)
            )
        })
        .flat_map(|r| r.targets().map(|(path, _)| path))
        .collect();
    if full.len() != values.len() {
        return Err(invalid("projection target count differs"));
    }
    let paths: Vec<Vec<_>> = full.iter().map(|p| p.split('.').collect()).collect();
    // Only absent destinations need generated bytes. Keeping each JSON string
    // separately avoids spending the event budget on internal array framing.
    let mut remaining = Limits::default().max_bytes;
    let mut generated = Vec::with_capacity(values.len());
    let mut offset = 0;
    for (index, rule) in plan.rules.iter().enumerate() {
        if matches!(
            rule,
            Rule::ObjectNonnegativeInteger(_)
                | Rule::ObjectGeographic(_)
                | Rule::SingletonGeographic(_)
                | Rule::ObjectString(_)
                | Rule::ObjectText(_)
                | Rule::ObjectPairedTimestampMillis(_)
                | Rule::ObjectPreservedTimestampPair(_)
                | Rule::ObjectBoolean(_)
                | Rule::ObjectSignedIntegerOrDecimal(_)
                | Rule::ObjectUidPair(_)
                | Rule::DnsResponseCode(_)
                | Rule::ObjectPairedEnumeration(_)
        ) {
            continue;
        }
        for _ in rule.targets() {
            let value = &values[offset].value;
            let needed = observe(base.root(), &paths[offset]).observation.state
                == ObservationState::Absent
                && matches!(
                    value,
                    Some(
                        Value::Text(_)
                            | Value::EncodedJson(_)
                            | Value::DateText(_)
                            | Value::GeneratedText(_)
                            | Value::Integer(_)
                    )
                );
            let bytes = if needed {
                match encode(
                    value
                        .as_ref()
                        .ok_or_else(|| invalid("missing generated value"))?,
                    remaining,
                )? {
                    Some(bytes) => {
                        remaining -= bytes.len();
                        Some(bytes)
                    }
                    None => {
                        if failures[index].is_none() {
                            failures[index] = Some(Refusal::OutputLimit.into());
                        }
                        None
                    }
                }
            } else {
                None
            };
            generated.push(bytes);
            offset += 1;
        }
    }
    let staged = generated
        .iter()
        .map(|bytes| bytes.as_deref().map(RawDocument::parse).transpose())
        .collect::<Result<Vec<_>, _>>()?;
    let mut edits = Vec::new();
    let mut offset = 0;
    for (index, rule) in plan.rules.iter().enumerate() {
        if matches!(
            rule,
            Rule::ObjectNonnegativeInteger(_)
                | Rule::ObjectGeographic(_)
                | Rule::SingletonGeographic(_)
                | Rule::ObjectString(_)
                | Rule::ObjectText(_)
                | Rule::ObjectPairedTimestampMillis(_)
                | Rule::ObjectPreservedTimestampPair(_)
                | Rule::ObjectBoolean(_)
                | Rule::ObjectSignedIntegerOrDecimal(_)
                | Rule::ObjectUidPair(_)
                | Rule::DnsResponseCode(_)
                | Rule::ObjectPairedEnumeration(_)
        ) {
            continue;
        }
        // Preserve rule order and the old boolean representation-before-value
        // refusal precedence, despite staging generated values in one document.
        for path in paths.iter().skip(offset).take(rule.targets().count()) {
            if !matches!(
                observe(base.root(), path).observation.state,
                ObservationState::Present | ObservationState::Absent
            ) {
                return Ok(refuse(report, index, Refusal::Representation));
            }
        }
        if let Some(failure) = failures[index].take() {
            report.refused_source_path = failure.source_path;
            return Ok(refuse(report, index, failure.reason));
        }
        if let Some(prepared) = &plan.uid_pairs[index]
            && let Err(reason) = prepared.check_owner(input.root(), base.root())
        {
            return Ok(refuse(report, index, reason));
        }
        if let Some(prepared) = &plan.singleton_strings[index]
            && let Err(reason) = prepared.check_owner(input.root(), base.root())
        {
            return Ok(refuse(report, index, reason));
        }
        let mut effects = Vec::new();
        for _ in rule.targets() {
            let wanted = &values[offset];
            let path = &paths[offset];
            let target = observe(base.root(), path);
            if !matches!(
                target.observation.state,
                ObservationState::Present | ObservationState::Absent
            ) {
                return Ok(refuse(report, index, Refusal::Representation));
            }
            let effect = match &wanted.value {
                None if wanted.preserve_context => {
                    if target.node.is_some() {
                        Effect::ContextPreserved
                    } else {
                        Effect::Absent
                    }
                }
                None => {
                    if target.node.is_some() {
                        return Ok(refuse(
                            report,
                            index,
                            if wanted.source_present {
                                Refusal::TargetConflict
                            } else {
                                Refusal::TargetWithoutSource
                            },
                        ));
                    }
                    Effect::Absent
                }
                Some(value) => {
                    let equal = target.node.is_some_and(|existing| match value {
                        Value::Original(node) => same(*node, existing),
                        Value::Text(text) => existing.string() == Some(*text),
                        Value::GeneratedText(wanted) => existing.string() == Some(wanted.as_str()),
                        Value::DateText(wanted) => {
                            let resolved = if existing.kind() == Kind::Number {
                                super::temporal_values::timestamp_fields(Some(existing), None)
                            } else {
                                super::temporal_values::timestamp_fields(None, Some(existing))
                            };
                            resolved.is_ok_and(|value| value.as_deref() == Some(wanted.as_str()))
                        }
                        Value::Integer(number) => {
                            existing.number().and_then(|v| v.as_i64()) == Some(*number)
                        }
                        Value::EncodedJson(node) => existing.string().is_some_and(|text| {
                            RawDocument::parse(text.as_bytes())
                                .is_ok_and(|doc| node.same_value(doc.root()))
                        }),
                    });
                    if target.node.is_some() {
                        if !equal {
                            return Ok(refuse(report, index, Refusal::TargetConflict));
                        }
                        Effect::AlreadyPresent
                    } else {
                        let (node, mapped) = match value {
                            Value::Original(node) => (*node, false),
                            Value::Text(_)
                            | Value::EncodedJson(_)
                            | Value::DateText(_)
                            | Value::GeneratedText(_)
                            | Value::Integer(_) => (
                                staged[offset]
                                    .as_ref()
                                    .ok_or_else(|| invalid("missing staged value"))?
                                    .root(),
                                true,
                            ),
                        };
                        edits.push(edit::Edit {
                            value: node,
                            source: &[],
                            target: path,
                            create: true,
                            remove: false,
                        });
                        if mapped { Effect::Map } else { Effect::Copy }
                    }
                }
            };
            effects.push(TargetResult {
                target_path: full[offset],
                effect,
            });
            offset += 1;
        }
        let scalar = matches!(
            rule,
            Rule::IdentityBoolean(_)
                | Rule::IdentityString(_)
                | Rule::LowercaseString(_)
                | Rule::SingletonString(_)
                | Rule::ObjectString(_)
                | Rule::ObjectText(_)
                | Rule::ObjectPairedTimestampMillis(_)
                | Rule::ObjectPreservedTimestampPair(_)
                | Rule::ObjectBoolean(_)
                | Rule::ObjectSignedIntegerOrDecimal(_)
                | Rule::IdentityByteCount(_)
                | Rule::IdentityNonnegativeInteger(_)
                | Rule::SingletonNonnegativeInteger(_)
                | Rule::ObjectToJsonText(_)
                | Rule::PairedTimestampMillis(_)
                | Rule::DurationMillisToNanos(_)
                | Rule::TimezoneOffsetMinutes(_)
        );
        let effect = if scalar {
            effects
                .first()
                .ok_or_else(|| invalid("missing scalar effect"))?
                .effect
        } else if effects
            .iter()
            .any(|r| matches!(r.effect, Effect::Copy | Effect::Map))
        {
            Effect::Project
        } else if effects
            .iter()
            .any(|r| matches!(r.effect, Effect::AlreadyPresent))
        {
            Effect::AlreadyPresent
        } else if effects
            .iter()
            .any(|r| matches!(r.effect, Effect::ContextPreserved))
        {
            Effect::ContextPreserved
        } else {
            Effect::Absent
        };
        report.rules.push(RuleResult {
            rule,
            effect,
            targets: if scalar { Vec::new() } else { effects },
        });
    }
    // Relate only the exact ECS paths managed by these temporal projections.
    // Native facts in other roles and unmanaged context are not a shared window.
    // Leaf/representation/target conflicts above keep their refusal precedence.
    let (mut start, mut end, mut duration) = (None, None, None);
    for (path, desired) in full.iter().zip(&values) {
        match (*path, &desired.value) {
            ("event.start", Some(Value::DateText(value))) => start = Some(value.as_str()),
            ("event.end", Some(Value::DateText(value))) => end = Some(value.as_str()),
            ("event.duration", Some(Value::Integer(value))) => duration = Some(*value),
            _ => {}
        }
    }
    // A guarded aggregate end is related to the primary source instant even
    // when another rule independently projects event.start. Neither relation
    // may hide the other; this check never materializes a missing boundary.
    let primary_start = if end.is_some()
        && plan.rules.iter().any(|rule| {
            matches!(rule,
            Rule::PairedTimestampMillis(r) if r.target_path == "event.end"
                && matches!(r.source_condition, Some(super::TemporalCondition::Aggregate)))
        }) {
        match super::temporal_values::timestamp_fields(
            input.root().get("time"),
            input.root().get("time_dt"),
        ) {
            Ok(Some(value)) => Some(value),
            Ok(None) => {
                report.refusal = Some(Refusal::SourceAggregationTimeMissing);
                report.refused_rule = None;
                return Ok(None);
            }
            Err(error) => {
                report.refusal = Some(super::temporal::refusal(error));
                report.refused_rule = None;
                return Ok(None);
            }
        }
    } else {
        None
    };
    let primary_window = if primary_start.is_some() {
        super::temporal_values::window_nanos(primary_start.as_deref(), end, duration)
    } else {
        Ok(())
    };
    if let Err(error) =
        primary_window.and_then(|()| super::temporal_values::window_nanos(start, end, duration))
    {
        report.refusal = Some(super::temporal::refusal(error));
        // This relation concerns multiple rules; do not blame one arbitrarily.
        report.refused_rule = None;
        return Ok(None);
    }
    let result = edit::render(base.root(), &edits)?;
    if result.is_none() {
        report.refusal = Some(Refusal::OutputLimit);
    }
    Ok(result)
}

// Both compact JSON and its string encoding are capped before allocation grows.
// A single budget also bounds the retained generated values across all rules.
struct BoundedOutput {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}
impl BoundedOutput {
    fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
            exceeded: false,
        }
    }
}
impl std::io::Write for BoundedOutput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
            self.exceeded = true;
            return Err(std::io::Error::other("generated JSON byte limit exceeded"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn encode(value: &Value<'_>, limit: usize) -> Result<Option<Vec<u8>>, Error> {
    let compact;
    let text = match value {
        Value::Text(text) => *text,
        Value::DateText(text) | Value::GeneratedText(text) => text.as_str(),
        Value::Integer(value) => {
            let mut out = BoundedOutput::new(limit);
            let result = serde_json::to_writer(&mut out, value);
            if out.exceeded {
                return Ok(None);
            }
            result?;
            return Ok(Some(out.bytes));
        }
        Value::EncodedJson(node) => {
            let Some(value) = compact_json(*node, limit)? else {
                return Ok(None);
            };
            compact = value;
            &compact
        }
        Value::Original(_) => {
            return Err(invalid("original scalar does not require generated text"));
        }
    };
    let mut out = BoundedOutput::new(limit);
    let result = serde_json::to_writer(&mut out, text);
    if out.exceeded {
        return Ok(None);
    }
    result?;
    Ok(Some(out.bytes))
}

/// Compact opaque JSON without allocating beyond the projection budget.
pub(super) fn compact_json(node: RawNode<'_>, limit: usize) -> Result<Option<String>, Error> {
    let mut out = BoundedOutput::new(limit);
    let result = node.write_compact_to(&mut out);
    if out.exceeded {
        return Ok(None);
    }
    result?;
    String::from_utf8(out.bytes)
        .map(Some)
        .map_err(|_| invalid("invalid compact JSON UTF-8"))
}

pub(super) fn encoded_text(text: &str, limit: usize) -> Result<Option<String>, Error> {
    let mut out = BoundedOutput::new(limit);
    let result = serde_json::to_writer(&mut out, text);
    if out.exceeded {
        return Ok(None);
    }
    result?;
    String::from_utf8(out.bytes)
        .map(Some)
        .map_err(|_| invalid("invalid encoded JSON UTF-8"))
}
