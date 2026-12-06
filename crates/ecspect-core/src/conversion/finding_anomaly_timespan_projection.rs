//! Preserve the reported slots of one observation timespan.
use super::super::temporal_values;
use super::{Occurrences, bounded_integer_text, charge};
use crate::{Error, conversion::Refusal, raw_document::RawNode};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const ENDPOINTS: [(&str, &str); 2] = [("start_time", "start_time_dt"), ("end_time", "end_time_dt")];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Duration {
    signed_long: String,
    exact_decimal: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes<T> {
    target: String,
    values: T,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Type {
    known: Codes<BTreeMap<u64, String>>,
    unresolved: Codes<Vec<u64>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Prepared {
    durations: BTreeMap<String, Duration>,
    interval: BTreeMap<String, String>,
    type_label: String,
    type_id: Type,
}

impl Prepared {
    pub(super) fn compile(value: Value) -> Result<Self, Error> {
        let rule: Self = serde_json::from_value(value)?;
        let units = [
            ("duration", "duration_millis"),
            ("duration_days", "duration_days"),
            ("duration_hours", "duration_hours"),
            ("duration_mins", "duration_minutes"),
            ("duration_months", "duration_months"),
            ("duration_secs", "duration_seconds"),
            ("duration_weeks", "duration_weeks"),
            ("duration_years", "duration_years"),
        ];
        let interval = [
            ("end_time", "end_time_millis"),
            ("end_time_dt", "end_time_dt"),
            ("start_time", "start_time_millis"),
            ("start_time_dt", "start_time_dt"),
        ];
        if !rule
            .durations
            .iter()
            .map(|(name, duration)| (name.as_str(), duration.signed_long.as_str()))
            .eq(units)
            || rule.durations.iter().any(|(name, duration)| {
                if name == "duration" {
                    duration.exact_decimal.is_some()
                } else {
                    duration.exact_decimal.as_deref()
                        != Some(format!("{}_decimal", duration.signed_long).as_str())
                }
            })
            || !rule
                .interval
                .iter()
                .map(|(source, target)| (source.as_str(), target.as_str()))
                .eq(interval)
            || rule.type_label != "type_label"
            || rule.type_id.known.target != "duration_type"
            || !rule.type_id.known.values.keys().copied().eq(1..=9)
            || rule.type_id.unresolved.target != "unmapped_type_code"
            || rule.type_id.unresolved.values != [0, 99]
        {
            return Err(Error::Invalid(
                "Unexpected Finding observation timespan declaration".into(),
            ));
        }
        Ok(rule)
    }

    pub(super) fn project(
        &self,
        source: RawNode<'_>,
        path: &str,
        work: &mut Occurrences<'_>,
    ) -> Result<Value, Refusal> {
        if !self
            .durations
            .keys()
            .any(|member| source.get(member).is_some())
            && !ENDPOINTS
                .iter()
                .any(|(epoch, _)| source.get(epoch).is_some())
        {
            return Err(Refusal::SourceValue);
        }
        let mut output = Map::new();
        for (member, slots) in &self.durations {
            if let Some(raw) = source.get(member) {
                let number = raw
                    .number()
                    .filter(|value| value.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                let (target, value) = if let Some(value) = number.as_i64() {
                    (&slots.signed_long, json!(value))
                } else {
                    let slot = slots
                        .exact_decimal
                        .as_ref()
                        .ok_or(Refusal::DurationOverflow)?;
                    let decimal = bounded_integer_text(number, (*work.budget).min(32766))?;
                    charge(work.budget, decimal.len())?;
                    (slot, json!(decimal))
                };
                work.field(path, member, target)?;
                output.insert(target.clone(), value);
            }
        }
        for (epoch, text) in ENDPOINTS {
            let raw_epoch = source.get(epoch);
            let raw_text = source.get(text);
            if raw_epoch.is_some() && raw_text.is_some() {
                temporal_values::timestamp_fields(raw_epoch, raw_text).map_err(|error| {
                    if error == temporal_values::Error::Conflict {
                        Refusal::SourceTimeConflict
                    } else {
                        Refusal::SourceValue
                    }
                })?;
            }
            if let Some(raw) = raw_epoch {
                let value = raw
                    .number()
                    .and_then(|value| value.as_i64())
                    .ok_or(Refusal::SourceValue)?;
                let target = &self.interval[epoch];
                work.field(path, epoch, target)?;
                output.insert(target.clone(), json!(value));
            }
            work.copy_text(source, path, text, &self.interval[text], false, &mut output)?;
        }
        work.copy_text(source, path, "type", &self.type_label, false, &mut output)?;
        if let Some(raw) = source.get("type_id") {
            let code = raw
                .number()
                .and_then(|value| value.as_u64())
                .ok_or(Refusal::SourceValue)?;
            let (target, value) = if let Some(value) = self.type_id.known.values.get(&code) {
                charge(work.budget, value.len())?;
                (&self.type_id.known.target, json!(value))
            } else if self.type_id.unresolved.values.contains(&code) {
                (&self.type_id.unresolved.target, json!(code))
            } else {
                return Err(Refusal::SourceValue);
            };
            work.field(path, "type_id", target)?;
            output.insert(target.clone(), value);
        }
        work.field(path, "", "")?;
        work.unknown(source, path, |member| {
            self.durations.contains_key(member)
                || self.interval.contains_key(member)
                || matches!(member, "type" | "type_id")
        })?;
        Ok(Value::Object(output))
    }
}
