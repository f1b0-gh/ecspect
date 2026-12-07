//! Admission of source-owned values without redefining named ECS fields.
use super::*;
use crate::{
    evaluate_expression,
    model::{fields::RawType, relations::ValueType},
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Policy {
    format_version: u32,
    raw_children: BTreeMap<String, Vec<String>>,
    raw_slots: BTreeMap<String, String>,
}
impl Policy {
    pub(super) fn load() -> Result<Self, Error> {
        let policy: Self = serde_json::from_value(evaluate_expression(include_str!(
            "../../reference/field-policy.ncl"
        ))?)?;
        if policy.format_version != 1
            || policy
                .raw_slots
                .values()
                .chain(policy.raw_children.values().flatten())
                .any(|kind| !matches!(kind.as_str(), "long" | "keyword" | "object" | "json"))
        {
            return Err(invalid("field policy", "unsupported version or raw type"));
        }
        Ok(policy)
    }
}
impl SchemaCompiler {
    pub(super) fn source_kind(
        &self,
        path: &str,
        rule: &FieldRule,
    ) -> Result<Option<&'static str>, Error> {
        let declared =
            self.reference.fields.contains_key(path) || self.extensions.contains_key(path);
        if let Some(value_type) = rule.flattened_value {
            if value_type != ValueType::String
                || rule.raw_type.is_some()
                || rule.dictionary_values.is_some()
                || declared
                || !path.rsplit_once('.').is_some_and(|(parent, key)| {
                    !key.is_empty()
                        && self
                            .reference
                            .fields
                            .get(parent)
                            .is_some_and(|f| f.kind == "flattened")
                })
            {
                return Err(invalid(
                    path,
                    "flattened_value string requires an undeclared direct native flattened key",
                ));
            }
            return Ok(Some("keyword"));
        }
        let Some(raw) = &rule.raw_type else {
            return Ok(None);
        };
        let kind = match raw {
            RawType::Long => "long",
            RawType::Keyword => "keyword",
            RawType::Object => "object",
            RawType::Json => "json",
        };
        let permitted = self
            .field_policy
            .raw_slots
            .get(path)
            .is_some_and(|k| k == kind)
            || path.rsplit_once('.').is_some_and(|(parent, key)| {
                !key.is_empty()
                    && self
                        .field_policy
                        .raw_children
                        .get(parent)
                        .is_some_and(|kinds| kinds.iter().any(|k| k == kind))
            });
        if declared || !permitted || (kind == "json" && rule.cardinality != Cardinality::Scalar) {
            return Err(invalid(
                path,
                "raw_type requires an admitted undeclared source slot; JSON requires explicit scalar cardinality",
            ));
        }
        Ok(Some(kind))
    }
    pub(super) fn dictionary(
        &self,
        path: &str,
        kind: &str,
        many: bool,
        rule: &FieldRule,
    ) -> Result<bool, Error> {
        let Some(value_type) = rule.dictionary_values else {
            return Ok(false);
        };
        if value_type != ValueType::String
            || kind != "object"
            || many
            || !matches!(rule.cardinality, Cardinality::Native | Cardinality::Scalar)
            || !self
                .reference
                .fields
                .get(path)
                .is_some_and(|f| f.kind == "object" && f.object_type.as_deref() == Some("keyword"))
            || !rule.fields.is_empty()
            || !rule.forbidden.is_empty()
            || !rule.any_of.is_empty()
            || !rule.one_of.is_empty()
            || !rule.not_together.is_empty()
            || !rule.dependent_any_of.is_empty()
            || !rule.dependent_values.is_empty()
            || rule.variant.is_some()
            || !rule.value_variants.is_empty()
            || !rule.variant_counts.is_empty()
            || rule.presence.is_some()
        {
            return Err(invalid(
                path,
                "dictionary_values string requires an unstructured scalar native keyword dictionary",
            ));
        }
        Ok(true)
    }
}
