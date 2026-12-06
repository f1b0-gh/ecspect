//! Finite source ID/label pairs admitted by the compiled scoped native plan.
use super::*;
use crate::{
    conversion::{EnumValue, EnumerationLabelPolicy, enumeration},
    raw_document::RawNode,
};

/// Enumeration members relative to one linked source record and its native target.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredLinkedEnumeration {
    pub source: String,
    pub source_label: String,
    pub target: String,
    pub target_label: String,
    pub target_unmapped: String,
    pub known_values: Vec<EnumValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_detail: Option<LinkedEnumDetail>,
    /// Explicitly retained source codes without a justified native subtype.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preserved_codes: Vec<u64>,
    /// Pinned source codes that cannot be represented in the selected native scope.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejected_codes: Vec<u64>,
    #[serde(default)]
    pub require_other_label: bool,
    /// A verified caption for a mapped code uses its canonical native field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub known_caption_as_enum: bool,
    /// Strict captions by default; reported labels require explicit opt-in.
    #[serde(
        default,
        skip_serializing_if = "EnumerationLabelPolicy::requires_caption"
    )]
    pub label_policy: EnumerationLabelPolicy,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedEnumDetail {
    pub target_path: String,
    pub known_values: Vec<EnumValue>,
    /// Native discriminator required for every value in this detail branch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_value: Option<String>,
}

impl AnchoredLinkedEnumeration {
    pub(in crate::conversion) fn check(&self) -> Result<(), Error> {
        if !path(&self.source)
            || !path(&self.source_label)
            || self.known_values.is_empty()
            || self
                .known_branches()
                .map(|(_, values)| values.len())
                .sum::<usize>()
                > 256
            || self.native_detail.as_ref().is_some_and(|detail| {
                !path(&detail.target_path)
                    || detail.known_values.is_empty()
                    || detail.primary_value.as_ref().is_some_and(|value| {
                        !self
                            .known_values
                            .iter()
                            .any(|known| &known.target_value == value)
                    })
            })
        {
            return Err(invalid(
                "linked enumeration requires bounded direct source members",
            ));
        }
        if self.known_caption_as_enum && !self.label_policy.requires_caption() {
            return Err(invalid(
                "canonical linked labels require strict source captions",
            ));
        }
        let mut ids = BTreeSet::new();
        for (_, branch) in self.known_branches() {
            let mut values = BTreeSet::new();
            for value in branch {
                if value.source_id == 99
                    || !ids.insert(value.source_id)
                    || value.target_value.is_empty()
                    || value.target_value.len() > 128
                    || !value.target_value.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                    })
                    || !values.insert(&value.target_value)
                {
                    return Err(invalid("invalid linked enumeration table"));
                }
            }
        }
        if self.preserved_codes.len() > 256
            || self
                .preserved_codes
                .iter()
                .any(|id| matches!(*id, 0 | 99) || !ids.insert(*id))
        {
            return Err(invalid(
                "preserved enumeration codes must be distinct from known and default codes",
            ));
        }
        if self.rejected_codes.len() > 256 || self.rejected_codes.iter().any(|id| !ids.insert(*id))
        {
            return Err(invalid(
                "refused enumeration codes must be distinct from projected codes",
            ));
        }
        Ok(())
    }

    pub(crate) fn known_branches(&self) -> impl Iterator<Item = (&String, &[EnumValue])> {
        std::iter::once((&self.target, self.known_values.as_slice())).chain(
            self.native_detail
                .as_ref()
                .map(|detail| (&detail.target_path, detail.known_values.as_slice())),
        )
    }

    pub(in crate::conversion) fn target_paths(&self) -> impl Iterator<Item = &String> {
        self.known_branches()
            .map(|(target, _)| target)
            .chain([&self.target_label, &self.target_unmapped])
    }

    pub(in crate::conversion::anchored_records) fn targets(&self) -> impl Iterator<Item = &str> {
        self.target_paths().map(String::as_str)
    }

    pub(crate) fn unmapped_codes(&self) -> impl Iterator<Item = u64> + '_ {
        [0, 99]
            .into_iter()
            .filter(|id| {
                !self
                    .known_branches()
                    .any(|(_, values)| values.iter().any(|value| value.source_id == *id))
            })
            .chain(self.preserved_codes.iter().copied())
            .filter(|id| !self.rejected_codes.contains(id))
    }

    pub(in crate::conversion) fn check_targets(
        &self,
        plan: &ValidationPlan,
        owner: &str,
        id_selectors: &[(&str, Option<&str>)],
        label_selectors: &[(&str, Option<&str>)],
    ) -> Result<(), Error> {
        self.check_targets_with(id_selectors, label_selectors, |path, selectors, kind| {
            check_target(plan, owner, path, selectors, kind)
        })
    }

    pub(in crate::conversion) fn check_targets_with(
        &self,
        id_selectors: &[(&str, Option<&str>)],
        label_selectors: &[(&str, Option<&str>)],
        check: impl Fn(&str, &[(&str, Option<&str>)], LinkedRecordValue<'_>) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut label_scope = label_selectors.to_vec();
        if self.known_caption_as_enum {
            label_scope.extend(self.known_branches().map(|(path, _)| (path.as_str(), None)));
        }
        check(&self.target_label, &label_scope, LinkedRecordValue::Text)?;
        let primary = self
            .native_detail
            .as_ref()
            .and_then(|detail| detail.primary_value.as_deref());
        for (target, values) in self.known_branches() {
            for value in values {
                let direct = target == &self.target;
                let selector = if direct {
                    Some(value.target_value.as_str())
                } else {
                    primary
                };
                let mut selected = id_selectors.to_vec();
                selected.push((&self.target, selector));
                let text = serde_json::to_vec(&value.target_value)?;
                let raw = RawDocument::parse(&text)?;
                check(target, &selected, LinkedRecordValue::Constant(raw.root()))?;
            }
        }
        let mut absent = id_selectors.to_vec();
        absent.push((&self.target, None));
        for code in self.unmapped_codes() {
            let text = code.to_string();
            let raw = RawDocument::parse(text.as_bytes())?;
            check(
                &self.target_unmapped,
                &absent,
                LinkedRecordValue::LongConstant(raw.root()),
            )?;
        }
        Ok(())
    }
}

fn check_target(
    plan: &ValidationPlan,
    owner: &str,
    path: &str,
    selectors: &[(&str, Option<&str>)],
    kind: LinkedRecordValue<'_>,
) -> Result<(), Error> {
    if !plan.linked_record_value(owner, path, selectors, kind) {
        return Err(invalid(format!(
            "linked native target {owner}.{path} does not admit its declared value"
        )));
    }
    Ok(())
}

pub(in crate::conversion) struct Prepared {
    pair: enumeration::Prepared,
    label_required: bool,
    source: fields::SourcePair,
}
impl Prepared {
    pub(in crate::conversion) fn compile(
        rule: &AnchoredLinkedEnumeration,
        attributes: &Value,
    ) -> Result<Self, Error> {
        let source = fields::SourcePair::parse([&rule.source, &rule.source_label])?;
        if source.members() != [rule.source.as_str(), rule.source_label.as_str()] {
            return Err(invalid(
                "fresh root enumerations require direct source members",
            ));
        }
        Self::compile_pair(rule, attributes, source)
    }

    pub(in crate::conversion::anchored_records) fn compile_linked(
        rule: &AnchoredLinkedEnumeration,
        reference: &Value,
        record: &str,
    ) -> Result<Self, Error> {
        let source = fields::SourcePair::parse([&rule.source, &rule.source_label])?;
        let object = source.object(reference, record)?;
        Self::compile_pair(rule, &reference["objects"][object]["attributes"], source)
    }

    fn compile_pair(
        rule: &AnchoredLinkedEnumeration,
        attributes: &Value,
        source: fields::SourcePair,
    ) -> Result<Self, Error> {
        let [code_member, label_member] = source.members();
        let attrs = attributes
            .as_object()
            .ok_or_else(|| invalid("missing linked source attributes"))?;
        for member in [code_member, label_member] {
            let attr = attrs
                .get(member)
                .ok_or_else(|| invalid("missing linked enumeration source"))?;
            if !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "linked enumeration requires explicit scalar source presence",
                ));
            }
        }
        Ok(Self {
            pair: enumeration::Prepared::compile_pair(
                attrs,
                code_member,
                label_member,
                rule.known_branches()
                    .flat_map(|(_, values)| values)
                    .map(|v| v.source_id)
                    .chain(rule.unmapped_codes())
                    .chain(rule.rejected_codes.iter().copied())
                    .collect(),
                rule.require_other_label,
            )?,
            label_required: attrs[label_member]["requirement"] == "required",
            source,
        })
    }

    pub(in crate::conversion) fn build(
        &self,
        rule: &AnchoredLinkedEnumeration,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<Option<u64>, Refusal> {
        let (values, pairs) = output;
        let Some(record) = self.source.node(record)? else {
            return Ok(None);
        };
        let [code_member, label_member] = self.source.members();
        let id = record
            .get(code_member)
            .map(|v| {
                v.number()
                    .and_then(|n| n.as_u64())
                    .ok_or(Refusal::SourceValue)
            })
            .transpose()?;
        let label = record
            .get(label_member)
            .map(|v| v.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        if id.is_some_and(|id| rule.rejected_codes.contains(&id))
            || (self.label_required && label.is_none())
        {
            return Err(Refusal::SourceValue);
        }
        // Optional label-only observations retain their established semantics;
        // an ID must never be inferred from reported wording.
        let differs = match rule.label_policy {
            EnumerationLabelPolicy::PreserveReported if id.is_some() => {
                self.pair.check_reported_pair(id, label)?
            }
            _ => {
                self.pair.check_pair(id, label)?;
                false
            }
        };
        let mut label_target = &rule.target_label;
        if let Some(id) = id {
            let known = rule.known_branches().find_map(|(target, values)| {
                values
                    .iter()
                    .find(|value| value.source_id == id)
                    .map(|value| (target, value))
            });
            let (target, value) = if let Some((target, known)) = known {
                if rule.known_caption_as_enum {
                    label_target = target;
                }
                charge(budget, target.len() + known.target_value.len() + 64)?;
                (target, Value::String(known.target_value.clone()))
            } else {
                charge(budget, rule.target_unmapped.len() + 64)?;
                (&rule.target_unmapped, Value::from(id))
            };
            construction::add_pair(&rule.source, target, pointers, pairs, budget)?;
            values.insert(target.clone(), value);
            if let Some(value) = rule
                .native_detail
                .as_ref()
                .filter(|detail| &detail.target_path == target)
                .and_then(|detail| detail.primary_value.as_ref())
            {
                charge(budget, rule.target.len() + value.len() + 64)?;
                construction::add_pair(&rule.source, &rule.target, pointers, pairs, budget)?;
                values.insert(rule.target.clone(), Value::String(value.clone()));
            }
        }
        if let Some(label) = label {
            construction::add_pair(&rule.source_label, label_target, pointers, pairs, budget)?;
            if label_target == &rule.target_label {
                charge(budget, label_target.len() + label.len() + 64)?;
                values.insert(label_target.clone(), Value::String(label.to_owned()));
            }
        }
        Ok(id.filter(|_| differs))
    }
}

#[cfg(test)]
#[path = "enumeration_label_tests.rs"]
mod enumeration_label_tests;
