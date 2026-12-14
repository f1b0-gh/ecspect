//! Render a reported fingerprint against the shared OCSF enum declarations.
use crate::conversion::{RawFingerprintRule, Refusal};
use serde_json::{Value, json};

pub(super) type ReportedComponent<'a> = (Option<u64>, Option<&'a str>);

pub(super) fn observe(
    rule: &RawFingerprintRule,
    [algorithm, encoding, serialization]: [ReportedComponent<'_>; 3],
    value_ref: &str,
    budget: &mut usize,
) -> Result<Value, Refusal> {
    let labels = [
        (
            "algorithm",
            "algorithm_label",
            "unmapped_algorithm_code",
            algorithm,
        ),
        (
            "encoding",
            "encoding_label",
            "unmapped_encoding_code",
            encoding,
        ),
        (
            "serialization",
            "serialization_label",
            "unmapped_serialization_code",
            serialization,
        ),
    ];
    charge(budget, value_ref.len() + 64)?;
    let mut observation = json!({"value_ref":value_ref});
    for ((field, label_field, reserved_field, (code, label)), (_, _, dictionary)) in
        labels.into_iter().zip(rule.components())
    {
        if let Some(code) = code {
            if matches!(code, 0 | 99) {
                charge(budget, reserved_field.len() + 32)?;
                observation[reserved_field] = json!(code);
            } else {
                let value = dictionary
                    .known_values
                    .iter()
                    .find(|entry| entry.source_id == code)
                    .ok_or(Refusal::SourceValue)?;
                charge(budget, field.len() + value.target_value.len() + 32)?;
                observation[field] = json!(value.target_value);
            }
        }
        if let Some(label) = label {
            charge(budget, label_field.len() + label.len() + 32)?;
            observation[label_field] = json!(label);
        }
    }
    Ok(observation)
}

fn charge(available: &mut usize, amount: usize) -> Result<(), Refusal> {
    *available = available.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}
