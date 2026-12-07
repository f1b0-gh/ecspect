//! Render source-owned Finding analysis facts before resolving publication references.
use crate::{Error, conversion::Refusal, json_number::ExactDecimal, raw_document::RawNode};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

#[path = "finding_anomaly_timespan_projection.rs"]
mod timespan;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Count {
    signed_long: String,
    exact_decimal: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    source_object: String,
    value: String,
    count: Count,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pattern {
    source_object: String,
    text: BTreeMap<String, String>,
    observations: Observation,
}

pub(super) struct Prepared {
    patterns: BTreeMap<String, Pattern>,
    timespan: timespan::Prepared,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    source: String,
    target: String,
    patterns: BTreeMap<String, Pattern>,
}

pub(super) struct Facts {
    pub(super) value: Value,
    pub(super) fields: Vec<(String, String)>,
    pub(super) unconverted: Vec<String>,
}

impl Prepared {
    pub(super) fn compile(source: Value, timespan: Value) -> Result<Self, Error> {
        let rule: Declaration = serde_json::from_value(source)?;
        if rule.source != "anomaly_analyses"
            || rule.target != "event.ecspect.anomaly_analysis"
            || rule.patterns.len() != 2
        {
            return Err(Error::Invalid(
                "Unexpected Finding analysis declaration".into(),
            ));
        }
        for (collection, expected) in [("anomalies", "anomaly"), ("baselines", "baseline")] {
            let pattern = rule.patterns.get(collection).ok_or_else(|| {
                Error::Invalid(format!("Missing Finding analysis collection {collection}"))
            })?;
            let count = &pattern.observations.count;
            if pattern.source_object != expected
                || !pattern
                    .text
                    .iter()
                    .map(|(from, to)| (from.as_str(), to.as_str()))
                    .eq([
                        ("observation_parameter", "parameter_label"),
                        ("observation_type", "analysis_method"),
                        ("observed_pattern", "pattern_label"),
                    ])
                || pattern.observations.source_object != "observation"
                || pattern.observations.value != "observed_value"
                || count.signed_long != "observation_count"
                || count.exact_decimal != "observation_count_decimal"
            {
                return Err(Error::Invalid(format!(
                    "Unexpected Finding pattern rule for {collection}"
                )));
            }
        }
        Ok(Self {
            patterns: rule.patterns,
            timespan: timespan::Prepared::compile(timespan)?,
        })
    }

    pub(super) fn project(
        &self,
        source: RawNode<'_>,
        finding: &str,
        budget: &mut usize,
    ) -> Result<Facts, Refusal> {
        charge(budget, finding.len().saturating_add(96))?;
        let mut output = Map::from_iter([("finding_ref".into(), json!(finding))]);
        let mut occurrences = Occurrences {
            budget,
            fields: Vec::new(),
            unconverted: Vec::new(),
        };
        let targets = source.get("analysis_targets").ok_or(Refusal::SourceValue)?;
        let targets = occurrences.array(targets, "/analysis_targets", |row, path, work| {
            let mut value = Map::from_iter([("binding".into(), json!("reported"))]);
            work.copy_text(row, path, "name", "reported_name", true, &mut value)?;
            work.copy_text(row, path, "type", "category_label", false, &mut value)?;
            work.unknown(row, path, |key| matches!(key, "name" | "type"))?;
            Ok(Value::Object(value))
        })?;
        output.insert("analysis_targets".into(), targets);
        for (collection, pattern) in &self.patterns {
            let Some(rows) = source.get(collection) else {
                if collection == "anomalies" {
                    return Err(Refusal::SourceValue);
                }
                continue;
            };
            let rows = occurrences.array(rows, &format!("/{collection}"), |row, path, work| {
                pattern.project(row, path, work, &self.timespan)
            })?;
            output.insert(collection.clone(), rows);
        }
        occurrences.unknown(source, "", |key| {
            key == "analysis_targets" || self.patterns.contains_key(key)
        })?;
        Ok(Facts {
            value: Value::Object(output),
            fields: occurrences.fields,
            unconverted: occurrences.unconverted,
        })
    }
}

impl Pattern {
    fn project(
        &self,
        source: RawNode<'_>,
        path: &str,
        work: &mut Occurrences<'_>,
        timespan: &timespan::Prepared,
    ) -> Result<Value, Refusal> {
        let mut output = Map::new();
        for (member, slot) in &self.text {
            work.copy_text(
                source,
                path,
                member,
                slot,
                member == "observation_parameter",
                &mut output,
            )?;
        }
        let observations = source.get("observations").ok_or(Refusal::SourceValue)?;
        let observations = work.array(
            observations,
            &format!("{path}/observations"),
            |row, path, work| self.observations.project(row, path, work, timespan),
        )?;
        output.insert("observations".into(), observations);
        work.unknown(source, path, |member| {
            member == "observations" || self.text.contains_key(member)
        })?;
        Ok(Value::Object(output))
    }
}

impl Observation {
    fn project(
        &self,
        source: RawNode<'_>,
        path: &str,
        work: &mut Occurrences<'_>,
        timespan: &timespan::Prepared,
    ) -> Result<Value, Refusal> {
        let mut output = Map::new();
        work.copy_text(source, path, "value", &self.value, true, &mut output)?;
        if let Some(raw) = source.get("count") {
            let number = raw
                .number()
                .filter(|value| value.is_integer())
                .ok_or(Refusal::SourceValue)?;
            let (field, value) = if let Some(count) = number.as_i64() {
                if count < 0 {
                    return Err(Refusal::SourceValue);
                }
                (&self.count.signed_long, json!(count))
            } else {
                let decimal = bounded_integer_text(number, (*work.budget).min(32766))?;
                if decimal.starts_with('-') {
                    return Err(Refusal::SourceValue);
                }
                charge(work.budget, decimal.len())?;
                (&self.count.exact_decimal, json!(decimal))
            };
            work.field(path, "count", field)?;
            output.insert(field.clone(), value);
        }
        if let Some(span) = source.get("timespan") {
            output.insert(
                "timespan".into(),
                timespan.project(span, &format!("{path}/timespan"), work)?,
            );
        }
        work.unknown(source, path, |member| {
            matches!(member, "value" | "count" | "timespan")
        })?;
        Ok(Value::Object(output))
    }
}

struct Occurrences<'a> {
    budget: &'a mut usize,
    fields: Vec<(String, String)>,
    unconverted: Vec<String>,
}

impl Occurrences<'_> {
    fn array(
        &mut self,
        source: RawNode<'_>,
        path: &str,
        mut render: impl FnMut(RawNode<'_>, &str, &mut Self) -> Result<Value, Refusal>,
    ) -> Result<Value, Refusal> {
        let rows = source.items().ok_or(Refusal::SourceValue)?;
        self.field(path, "", "")?;
        let mut output = Vec::new();
        for (index, row) in rows.enumerate() {
            let pointer = format!("{path}/{index}");
            self.field(&pointer, "", "")?;
            output.push(render(row, &pointer, self)?);
        }
        Ok(Value::Array(output))
    }

    fn copy_text(
        &mut self,
        input: RawNode<'_>,
        path: &str,
        source: &str,
        target: &str,
        required: bool,
        value: &mut Map<String, Value>,
    ) -> Result<(), Refusal> {
        if let Some(node) = input.get(source) {
            let text = node.string().ok_or(Refusal::SourceValue)?;
            charge(
                self.budget,
                text.len().saturating_add(target.len()).saturating_add(16),
            )?;
            self.field(path, source, target)?;
            value.insert(target.into(), json!(text));
        } else if required {
            return Err(Refusal::SourceValue);
        }
        Ok(())
    }

    fn field(&mut self, path: &str, source: &str, target: &str) -> Result<(), Refusal> {
        charge(
            self.budget,
            path.len()
                .saturating_mul(2)
                .saturating_add(source.len())
                .saturating_add(target.len())
                .saturating_add(80),
        )?;
        let pointer = |member: &str| {
            if member.is_empty() {
                path.to_owned()
            } else {
                format!("{path}/{member}")
            }
        };
        self.fields.push((pointer(source), pointer(target)));
        Ok(())
    }

    fn unknown(
        &mut self,
        source: RawNode<'_>,
        path: &str,
        known: impl Fn(&str) -> bool,
    ) -> Result<(), Refusal> {
        for (member, _) in source.members().ok_or(Refusal::SourceValue)? {
            if !known(member) {
                charge(
                    self.budget,
                    path.len()
                        .saturating_add(member.len().saturating_mul(2))
                        .saturating_add(32),
                )?;
                self.unconverted.push(format!(
                    "{path}/{}",
                    member.replace('~', "~0").replace('/', "~1")
                ));
            }
        }
        Ok(())
    }
}

fn charge(budget: &mut usize, amount: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}

fn bounded_integer_text(number: &ExactDecimal, limit: usize) -> Result<String, Refusal> {
    let token = number.canonical_token();
    let (digits, zeros) = match token.split_once('e') {
        Some((digits, exponent)) => (
            digits,
            exponent
                .parse::<usize>()
                .map_err(|_| Refusal::OutputLimit)?,
        ),
        None => (token.as_str(), 0),
    };
    let length = digits
        .len()
        .checked_add(zeros)
        .filter(|length| *length <= limit)
        .ok_or(Refusal::OutputLimit)?;
    let mut output = String::new();
    output
        .try_reserve_exact(length)
        .map_err(|_| Refusal::OutputLimit)?;
    output.push_str(digits);
    output.extend(std::iter::repeat_n('0', zeros));
    Ok(output)
}
