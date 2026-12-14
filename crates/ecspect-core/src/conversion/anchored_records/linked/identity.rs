//! Shared exact identity writing for linked records and fresh roots.
pub(in crate::conversion::anchored_records) use super::construction::add_pair;
use super::*;
use crate::raw_document::RawNode;

pub(in crate::conversion::anchored_records) fn write<'a, 'source>(
    identity: Option<&'a AnchoredLinkedIdentity>,
    required: (bool, bool, bool),
    record: RawNode<'source>,
    pointers: (&str, &str),
    output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
    budget: &mut usize,
) -> Result<Option<(&'a str, &'source str)>, Refusal> {
    let Some(identity) = identity else {
        return Ok(None);
    };
    let (values, pairs) = output;
    let [uid, numeric] = uid_pair::checked_values(record, required.0, required.1)?;
    let uid = uid.and_then(RawNode::string);
    match identity {
        AnchoredLinkedIdentity::Separate {
            target,
            numeric_target,
            ..
        } => {
            if let Some(uid) = uid {
                charge(budget, uid.len())?;
                values.insert(target.clone(), Value::String(uid.into()));
                add_pair("uid", target, pointers, pairs, budget)?;
            }
            if let Some(number) = numeric {
                let token = number.number_token().ok_or(Refusal::SourceValue)?;
                add_pair("uid_numeric", numeric_target, pointers, pairs, budget)?;
                return Ok(Some((numeric_target, token)));
            }
        }
        AnchoredLinkedIdentity::Tuple {
            target,
            layout,
            alternate,
            tags,
            ..
        } => {
            let alternate_value = alternate
                .as_ref()
                .and_then(|field| record.get(field))
                .map(|node| node.string().ok_or(Refusal::SourceValue))
                .transpose()?;
            if alternate_value.is_none() && required.2 {
                return Err(Refusal::SourceValue);
            }
            let representation = match (uid, alternate_value, numeric) {
                (None, None, None) => return Ok(None),
                (Some(uid), None, None) if alternate.is_none() => {
                    charge(budget, uid.len())?;
                    values.insert(target.clone(), Value::String(uid.into()));
                    add_pair("uid", target, pointers, pairs, budget)?;
                    return Ok(None);
                }
                (Some(_), None, None) => IdentityRepresentation::Producer,
                (None, Some(_), None) => IdentityRepresentation::Alternate,
                (Some(_), Some(_), None) => IdentityRepresentation::ProducerAlternate,
                (Some(_), None, Some(_)) => IdentityRepresentation::ProducerNumeric,
                (Some(_), Some(_), Some(_)) => IdentityRepresentation::ProducerAlternateNumeric,
                _ => return Err(Refusal::SourceValue),
            };
            let tag = tags.get(&representation).ok_or(Refusal::Representation)?;
            let decimal = numeric
                .map(|number| {
                    number
                        .number()
                        .and_then(|n| n.as_i64())
                        .ok_or(Refusal::SourceValue)
                })
                .transpose()?
                .map(|number| number.to_string());
            let tuple_inputs = [
                ("uid", uid),
                (alternate.as_deref().unwrap_or(""), alternate_value),
                ("uid_numeric", decimal.as_deref()),
            ];
            let mut tuple = Vec::new();
            for (source, value) in tuple_inputs
                .into_iter()
                .filter_map(|(source, value)| value.map(|value| (source, value)))
            {
                let slot = format!("{target}.{}", tuple.len());
                add_pair(source, &slot, pointers, pairs, budget)?;
                charge(budget, value.len() + 32)?;
                tuple.push(Value::String(value.into()));
            }
            values.insert(target.clone(), Value::Array(tuple));
            values.insert(layout.clone(), Value::String(tag.clone()));
        }
    }
    Ok(None)
}

/// Shared declaration checks keep fresh and linked identity codecs identical.
pub(in crate::conversion::anchored_records) fn check(
    identity: Option<&AnchoredLinkedIdentity>,
) -> Result<(), Error> {
    if let Some(AnchoredLinkedIdentity::Tuple {
        tags,
        alternate,
        alternate_uuid,
        ..
    }) = identity
    {
        let expected = if alternate.is_some() {
            IdentityRepresentation::ALL.as_slice()
        } else {
            &[IdentityRepresentation::ProducerNumeric]
        };
        if alternate.as_deref().is_some_and(|field| !name(field))
            || (*alternate_uuid && alternate.is_none())
        {
            return Err(invalid(
                "linked alternate UID requires a direct source member",
            ));
        }
        if tags.len() != expected.len()
            || expected.iter().any(|kind| !tags.contains_key(kind))
            || tags.values().any(|value| !label(value))
            || tags.values().collect::<BTreeSet<_>>().len() != tags.len()
        {
            return Err(invalid(
                "linked tuple identity requires distinct explicit native tags",
            ));
        }
    }
    Ok(())
}

pub(in crate::conversion::anchored_records) fn required(
    identity: Option<&AnchoredLinkedIdentity>,
    attrs: &Value,
    reference: &Value,
) -> Result<(bool, bool, bool), Error> {
    let alternate = identity.and_then(AnchoredLinkedIdentity::alternate);
    let alternate_type = match identity {
        Some(AnchoredLinkedIdentity::Tuple {
            alternate_uuid: true,
            ..
        }) => "uuid_t",
        _ => "string_t",
    };
    if identity.is_some()
        && (!uid_pair::anchored_pair_attributes(reference, attrs)
            || alternate.is_some_and(|field| !scalar_source(&attrs[field], alternate_type)))
    {
        return Err(invalid(
            "linked identity requires the declared UID pair and scalar alternate",
        ));
    }
    Ok((
        attrs["uid"]["requirement"] == "required",
        attrs["uid_numeric"]["requirement"] == "required",
        alternate.is_some_and(|field| attrs[field]["requirement"] == "required"),
    ))
}

pub(in crate::conversion::anchored_records) fn check_targets(
    identity: Option<&AnchoredLinkedIdentity>,
    plan: &ValidationPlan,
    owner: &str,
    scope: &[(&str, Option<&str>)],
) -> Result<(), Error> {
    match identity {
        Some(AnchoredLinkedIdentity::Separate {
            target,
            numeric_target,
            modeled_numeric,
        }) => {
            check_value(
                plan,
                owner,
                scope,
                target,
                LinkedRecordValue::TextOrRawKeyword,
            )?;
            check_value(
                plan,
                owner,
                scope,
                numeric_target,
                if *modeled_numeric {
                    LinkedRecordValue::Integer
                } else {
                    LinkedRecordValue::RawLong
                },
            )?;
        }
        Some(AnchoredLinkedIdentity::Tuple {
            target,
            layout,
            alternate,
            alternate_uuid,
            tags,
        }) => {
            if alternate.is_none() {
                let mut selectors = scope.to_vec();
                selectors.push((layout, None));
                check_value(plan, owner, &selectors, target, LinkedRecordValue::Text)?;
            }
            for (representation, label) in tags {
                let mut selectors = scope.to_vec();
                selectors.push((layout, Some(label)));
                let encoded = serde_json::to_vec(label)?;
                let raw = RawDocument::parse(&encoded)?;
                check_value(
                    plan,
                    owner,
                    &selectors,
                    layout,
                    LinkedRecordValue::Constant(raw.root()),
                )?;
                check_value(
                    plan,
                    owner,
                    &selectors,
                    target,
                    LinkedRecordValue::Tuple(representation.slots(*alternate_uuid)),
                )?;
            }
        }
        None => {}
    }
    Ok(())
}

fn check_value(
    plan: &ValidationPlan,
    owner: &str,
    selectors: &[(&str, Option<&str>)],
    target: &str,
    kind: LinkedRecordValue<'_>,
) -> Result<(), Error> {
    if plan.linked_record_value(owner, target, selectors, kind) {
        Ok(())
    } else {
        Err(invalid(format!(
            "identity target {owner}.{target} does not admit its declared value"
        )))
    }
}
