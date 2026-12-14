//! Encode independent reported identities in catalogue-declared native tuples.
use super::*;
use crate::{model::fields::KeywordKind, raw_document::RawNode};
use serde_json::json;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Layout {
    uid: Carrier,
    name: Carrier,
    account: Discriminator,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Carrier {
    field: String,
    discriminator: String,
    scalar: Slot,
    tuples: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Discriminator {
    discriminator: String,
    cases: Vec<Case>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Encoding {
    Text,
    LongDecimal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Slot {
    source: String,
    encoding: Encoding,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    layout: String,
    slots: Vec<Slot>,
}

pub(in crate::conversion) fn csv_placements(
    value: &Value,
    target: &str,
) -> Result<Vec<(String, String, Value)>, Error> {
    let layout: Layout = serde_json::from_value(value.clone())?;
    let mut result = Vec::new();
    for carrier in [&layout.uid, &layout.name] {
        let mut placements = BTreeMap::<&str, Vec<Value>>::new();
        placements.insert(
            &carrier.scalar.source,
            vec![json!({"layout":null,"value_pointer_suffix":"","encoding":"text"})],
        );
        for case in &carrier.tuples {
            for (index, slot) in case.slots.iter().enumerate() {
                let encoding = match slot.encoding {
                    Encoding::Text => "text",
                    Encoding::LongDecimal => "long_decimal",
                };
                placements.entry(&slot.source).or_default().push(json!({
                    "layout":case.layout,"value_pointer_suffix":format!("/{index}"),
                    "encoding":encoding,
                }));
            }
        }
        let path = format!("{target}.{}", carrier.field);
        let selector = format!("{target}.{}", carrier.discriminator);
        result.extend(placements.into_iter().map(|(source, placements)| {
            (
                source.to_owned(),
                path.clone(),
                json!({
                    "root_identity":{"layout_field":selector,"placements":placements},
                }),
            )
        }));
    }
    Ok(result)
}

impl Layout {
    pub(super) fn members(&self) -> Vec<(&str, fields::MemberEncoding)> {
        let mut members = BTreeMap::new();
        for carrier in [&self.uid, &self.name] {
            for slot in std::iter::once(&carrier.scalar)
                .chain(carrier.tuples.iter().flat_map(|case| &case.slots))
            {
                members.insert(
                    slot.source.as_str(),
                    match slot.encoding {
                        Encoding::Text => {
                            fields::MemberEncoding::Text(ObjectTextSourceEncoding::Text)
                        }
                        Encoding::LongDecimal => fields::MemberEncoding::Integer,
                    },
                );
            }
        }
        members.into_iter().collect()
    }

    pub(super) fn targets(&self) -> [&str; 5] {
        [
            &self.uid.field,
            &self.uid.discriminator,
            &self.name.field,
            &self.name.discriminator,
            &self.account.discriminator,
        ]
    }

    pub(super) fn check(
        &self,
        declaration: &Declaration,
        native: &ValidationPlan,
    ) -> Result<(), Error> {
        let mut types = BTreeMap::new();
        for carrier in [&self.uid, &self.name] {
            if carrier.scalar.encoding != Encoding::Text {
                return Err(invalid("identity carrier requires a text scalar source"));
            }
            if types.contains_key(carrier.scalar.source.as_str()) {
                return Err(invalid(
                    "identity carriers must have distinct source members",
                ));
            }
            let mut carrier_types =
                BTreeMap::from([(carrier.scalar.source.as_str(), carrier.scalar.encoding)]);
            check_cases(&carrier.tuples)?;
            for case in &carrier.tuples {
                for slot in &case.slots {
                    if types.contains_key(slot.source.as_str())
                        || carrier_types
                            .insert(slot.source.as_str(), slot.encoding)
                            .is_some_and(|prior| prior != slot.encoding)
                    {
                        return Err(invalid("identity member has conflicting codecs"));
                    }
                }
            }
            types.extend(carrier_types);
        }
        check_cases(&self.account.cases)?;
        for case in &self.account.cases {
            if case
                .slots
                .iter()
                .any(|slot| types.get(slot.source.as_str()) != Some(&slot.encoding))
            {
                return Err(invalid(
                    "account discriminator requires projected identity members",
                ));
            }
        }
        let sources: Vec<_> = types.keys().copied().collect();
        self.check_combinations(&sources, declaration, native)
    }

    fn check_combinations(
        &self,
        sources: &[&str],
        declaration: &Declaration,
        native: &ValidationPlan,
    ) -> Result<(), Error> {
        let markers = [
            self.uid.discriminator.as_str(),
            self.name.discriminator.as_str(),
            self.account.discriminator.as_str(),
        ];
        let owner = &declaration.target_collection;
        if sources.len() > 8
            || markers
                .iter()
                .any(|marker| !native.linked_record_optional_selector(owner, marker))
        {
            return Err(invalid(
                "identity tuples require bounded sources and optional native selectors",
            ));
        }
        let mut reachable = BTreeSet::new();
        for mask in 1..(1usize << sources.len()) {
            let present: BTreeSet<_> = sources
                .iter()
                .enumerate()
                .filter_map(|(index, field)| (mask & (1usize << index) != 0).then_some(*field))
                .collect();
            let Ok(cases) = self.select_cases(&present) else {
                // The same selection rejects unsupported source combinations at runtime.
                continue;
            };
            let mut selectors = declaration.selectors_for(None);
            selectors.extend(
                markers
                    .into_iter()
                    .zip(cases.map(|case| case.map(|case| case.layout.as_str()))),
            );
            for (marker, case) in markers.into_iter().zip(cases) {
                if let Some(case) = case {
                    let encoded = serde_json::to_vec(&case.layout)?;
                    let constant = RawDocument::parse(&encoded)?;
                    if !native.linked_record_value(
                        owner,
                        marker,
                        &selectors,
                        LinkedRecordValue::Constant(constant.root()),
                    ) {
                        return Err(invalid(format!(
                            "native identity selector {marker} excludes layout {}",
                            case.layout
                        )));
                    }
                    reachable.insert((marker, case.layout.as_str()));
                }
            }
            for (carrier, case) in [&self.uid, &self.name].into_iter().zip(cases) {
                let slots: Vec<_> = case
                    .iter()
                    .flat_map(|case| &case.slots)
                    .map(|slot| match slot.encoding {
                        Encoding::Text => KeywordKind::String,
                        Encoding::LongDecimal => KeywordKind::LongDecimal,
                    })
                    .collect();
                let admitted = if slots.is_empty() {
                    !present.contains(carrier.scalar.source.as_str())
                        || native.linked_record_value(
                            owner,
                            &carrier.field,
                            &selectors,
                            LinkedRecordValue::Text,
                        )
                } else {
                    native.linked_record_value(
                        owner,
                        &carrier.field,
                        &selectors,
                        LinkedRecordValue::Tuple(&slots),
                    )
                };
                if !admitted {
                    return Err(invalid(format!(
                        "native identity carrier {} excludes sources {present:?}",
                        carrier.field
                    )));
                }
            }
        }
        if reachable.len()
            != self.uid.tuples.len() + self.name.tuples.len() + self.account.cases.len()
        {
            return Err(invalid(
                "some declared identity cases can never be selected",
            ));
        }
        Ok(())
    }

    fn select_cases<'a>(
        &'a self,
        present: &BTreeSet<&str>,
    ) -> Result<[Option<&'a Case>; 3], Refusal> {
        Ok([
            select(&self.uid.tuples, present, Some(&self.uid.scalar.source))?,
            select(&self.name.tuples, present, Some(&self.name.scalar.source))?,
            select(&self.account.cases, present, None)?,
        ])
    }

    pub(super) fn write(
        &self,
        record: RawNode<'_>,
        pointers: (&str, &str),
        values: &mut Map<String, Value>,
        pairs: &mut Vec<RecordPair>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let inputs: BTreeMap<_, _> = self
            .members()
            .into_iter()
            .map(|(path, _)| fields::lookup(record, path).map(|node| (path, node)))
            .collect::<Result<_, _>>()?;
        let present = inputs
            .iter()
            .filter_map(|(path, value)| value.is_some().then_some(*path))
            .collect();
        let cases = self.select_cases(&present)?;
        for (carrier, case) in [&self.uid, &self.name].into_iter().zip(cases) {
            if let Some(case) = case {
                let mut values_in_order = Vec::new();
                for (index, slot) in case.slots.iter().enumerate() {
                    let node = inputs[slot.source.as_str()].ok_or(Refusal::SourceValue)?;
                    values_in_order.push(encode_slot(node, slot.encoding, budget)?);
                    linked::identity::add_pair(
                        &slot.source,
                        &format!("{}.{index}", carrier.field),
                        pointers,
                        pairs,
                        budget,
                    )?;
                }
                values.insert(carrier.field.clone(), Value::Array(values_in_order));
                values.insert(
                    carrier.discriminator.clone(),
                    Value::String(case.layout.clone()),
                );
            } else if let Some(node) = inputs[carrier.scalar.source.as_str()] {
                values.insert(
                    carrier.field.clone(),
                    encode_slot(node, Encoding::Text, budget)?,
                );
                linked::identity::add_pair(
                    &carrier.scalar.source,
                    &carrier.field,
                    pointers,
                    pairs,
                    budget,
                )?;
            }
        }
        if let [_, _, Some(case)] = cases {
            values.insert(
                self.account.discriminator.clone(),
                Value::String(case.layout.clone()),
            );
        }
        Ok(())
    }
}

fn check_cases(cases: &[Case]) -> Result<(), Error> {
    let mut layouts = BTreeSet::new();
    let mut signatures = BTreeSet::new();
    if !(1..=8).contains(&cases.len())
        || cases.iter().any(|case| {
            let sources: BTreeSet<_> = case.slots.iter().map(|slot| slot.source.as_str()).collect();
            !(1..=4).contains(&sources.len())
                || sources.len() != case.slots.len()
                || !name(&case.layout)
                || !layouts.insert(case.layout.as_str())
                || !signatures.insert(sources)
        })
    {
        return Err(invalid(
            "identity layouts require bounded distinct member and tag combinations",
        ));
    }
    Ok(())
}

fn select<'a>(
    cases: &'a [Case],
    supplied: &BTreeSet<&str>,
    scalar: Option<&str>,
) -> Result<Option<&'a Case>, Refusal> {
    let present: BTreeSet<_> = cases
        .iter()
        .flat_map(|case| &case.slots)
        .map(|slot| slot.source.as_str())
        .chain(scalar)
        .filter(|source| supplied.contains(source))
        .collect();
    if present.is_empty()
        || (present.len() == 1 && scalar.is_some_and(|path| present.contains(path)))
    {
        return Ok(None);
    }
    cases
        .iter()
        .find(|case| {
            case.slots.len() == present.len()
                && case
                    .slots
                    .iter()
                    .all(|slot| present.contains(slot.source.as_str()))
        })
        .map(Some)
        .ok_or(Refusal::SourceValue)
}

fn encode_slot(
    node: RawNode<'_>,
    encoding: Encoding,
    budget: &mut usize,
) -> Result<Value, Refusal> {
    let text = match encoding {
        Encoding::Text => node.string().ok_or(Refusal::SourceValue)?.to_owned(),
        Encoding::LongDecimal => node
            .number()
            .and_then(|value| value.as_i64())
            .ok_or(Refusal::SourceValue)?
            .to_string(),
    };
    charge(budget, text.len() + 64)?;
    Ok(Value::String(text))
}
