//! Explicit nonblocking source recommendations; never infer or rewrite facts.
use super::{Error, Refusal, charge, invalid, name};
use crate::raw_document::RawNode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    id: String,
    meaning: String,
    source_note: String,
    condition: Condition,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Condition {
    MultipleFieldsEnum {
        fields: Vec<String>,
        enum_field: String,
        code: u64,
    },
    EnumRequiresFields {
        fields: Vec<String>,
        enum_field: String,
        code: u64,
    },
}
impl Condition {
    fn parts(&self) -> (&[String], &str, u64) {
        match self {
            Self::MultipleFieldsEnum {
                fields,
                enum_field,
                code,
            }
            | Self::EnumRequiresFields {
                fields,
                enum_field,
                code,
            } => (fields, enum_field, *code),
        }
    }
}

/// A source recommendation, without observed values or an inferred correction.
#[derive(Debug, Serialize)]
pub struct SourceAdvisory {
    pub id: String,
    pub severity: &'static str,
    pub meaning: String,
    pub source_object: String,
    pub source_reference: String,
    pub source_pointer: String,
    pub related_fields: Vec<String>,
}

impl SourceAdvisory {
    /// Reserve conservative JSON expansion and owned metadata before allocation.
    pub(crate) fn enum_label_difference(
        object: &str,
        field: &str,
        label: &str,
        code: u64,
        pointer: &str,
        budget: &mut usize,
    ) -> Result<Self, Refusal> {
        let bytes = [object.len(), field.len(), label.len(), pointer.len()]
            .into_iter()
            .fold(0usize, usize::saturating_add)
            .saturating_mul(12)
            .saturating_add(1024);
        charge(budget, bytes)?;
        Ok(Self {
            id: "enum_label_differs_from_caption".into(),
            severity: "warning",
            meaning: "The reported sibling differs from the pinned caption; the numeric code determines normalized meaning.".into(),
            source_object: object.to_owned(),
            source_reference: format!("{}/attributes/{field}/enum/{code}", object_reference(object)),
            source_pointer: format!("{pointer}/{label}"),
            related_fields: vec![field.to_owned(), label.to_owned()],
        })
    }

    /// Combine independently bounded groups without multiplying the report budget.
    /// Failure leaves the retained warnings untouched and drops the incoming batch.
    pub(crate) fn append_bounded(
        target: &mut Vec<Self>,
        incoming: Vec<Self>,
    ) -> Result<(), Refusal> {
        // A strict/default group has no new diagnostics: preserve legacy behavior.
        if incoming.is_empty() {
            return Ok(());
        }
        if target.len().saturating_add(incoming.len()) > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let bytes = target.iter().chain(&incoming).fold(0usize, |bytes, item| {
            let text = [
                &item.id,
                item.severity,
                &item.meaning,
                &item.source_object,
                &item.source_reference,
                &item.source_pointer,
            ]
            .into_iter()
            .chain(item.related_fields.iter().map(String::as_str))
            .fold(0usize, |sum, s| {
                sum.saturating_add(s.len()).saturating_add(4)
            });
            bytes.saturating_add(text.saturating_mul(6).saturating_add(512))
        });
        if bytes > 1024 * 1024 {
            return Err(Refusal::OutputLimit);
        }
        target.extend(incoming);
        Ok(())
    }
}

pub(super) struct Prepared {
    rule: Rule,
    owner: String,
    reference: String,
}

pub(super) fn compile(
    rules: Vec<Rule>,
    owner: &str,
    source: &Value,
    projected: &BTreeSet<String>,
) -> Result<Vec<Prepared>, Error> {
    if rules.len() > 16 {
        return Err(invalid("source advisory count exceeded"));
    }
    let definition = &source["objects"][owner];
    let attrs = &definition["attributes"];
    let mut ids = BTreeSet::new();
    let mut output = Vec::new();
    for rule in rules {
        let (fields, selector, code) = rule.condition.parts();
        let minimum = if matches!(rule.condition, Condition::MultipleFieldsEnum { .. }) {
            2
        } else {
            1
        };
        if !name(&rule.id)
            || !ids.insert(rule.id.clone())
            || rule.meaning.trim().is_empty()
            || rule.meaning.len() > 4096
            || fields.len() < minimum
            || fields.len() > 16
            || !name(selector)
            || !projected.contains(selector)
            || !matches!(
                attrs[selector]["type"].as_str(),
                Some("integer_t" | "long_t")
            )
            || attrs[selector]["is_array"] == true
            || !attrs[selector]["enum"]
                .get(code.to_string())
                .is_some_and(Value::is_object)
        {
            return Err(invalid(
                "invalid source advisory identity, fields or enumeration",
            ));
        }
        let mut unique = BTreeSet::new();
        for field in fields {
            if !name(field)
                || field == selector
                || !unique.insert(field)
                || !projected.contains(field)
                || !attrs[field].is_object()
                || attrs[field]["is_array"] == true
                || attrs[field]["type"] == "object_t"
            {
                return Err(invalid(
                    "source advisory fields must be distinct projected scalars",
                ));
            }
        }
        let enum_note = format!("/attributes/{selector}/enum/{code}/description");
        if (rule.source_note != "/description" && rule.source_note != enum_note)
            || definition
                .pointer(&rule.source_note)
                .and_then(Value::as_str)
                .is_none_or(|note| note.trim().is_empty())
        {
            return Err(invalid(
                "source advisory note must resolve in its source object",
            ));
        }
        let reference = format!("{}{}", object_reference(owner), rule.source_note);
        output.push(Prepared {
            rule,
            owner: owner.to_owned(),
            reference,
        });
    }
    Ok(output)
}

pub(super) fn object_reference(object: &str) -> String {
    format!("/objects/{}", object.replace('~', "~0").replace('/', "~1"))
}

impl Prepared {
    pub(super) fn evaluate(
        &self,
        source: RawNode<'_>,
        pointer: &str,
        budget: &mut usize,
        output: &mut Vec<SourceAdvisory>,
    ) -> Result<(), Refusal> {
        let (fields, selector, expected) = self.rule.condition.parts();
        let Some(code) = source
            .get(selector)
            .and_then(|v| v.number())
            .and_then(|v| v.as_u64())
        else {
            return Ok(());
        };
        let related: Vec<&str> = match self.rule.condition {
            Condition::MultipleFieldsEnum { .. } if code != expected => {
                let mut present: Vec<_> = fields
                    .iter()
                    .filter(|f| source.get(f).is_some())
                    .map(String::as_str)
                    .collect();
                if present.len() < 2 {
                    return Ok(());
                }
                present.push(selector);
                present
            }
            Condition::EnumRequiresFields { .. } if code == expected => fields
                .iter()
                .filter(|f| source.get(f).is_none())
                .map(String::as_str)
                .collect(),
            _ => return Ok(()),
        };
        if related.is_empty() {
            return Ok(());
        }
        let bytes = self
            .rule
            .id
            .len()
            .saturating_add(self.rule.meaning.len())
            .saturating_add(self.owner.len())
            .saturating_add(self.reference.len())
            .saturating_add(pointer.len())
            .saturating_add(related.iter().map(|s| s.len()).sum::<usize>());
        charge(budget, bytes.saturating_mul(6).saturating_add(512))?;
        output.push(SourceAdvisory {
            id: self.rule.id.clone(),
            severity: "warning",
            meaning: self.rule.meaning.clone(),
            source_object: self.owner.clone(),
            source_reference: self.reference.clone(),
            source_pointer: pointer.to_owned(),
            related_fields: related.into_iter().map(str::to_owned).collect(),
        });
        Ok(())
    }
}

#[cfg(test)]
#[path = "advisory_budget_tests.rs"]
mod advisory_budget_tests;
