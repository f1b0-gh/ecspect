//! Source captions are compiled from verified OCSF bytes, never inferred from names.
use super::{EnumerationRule, Error, IntegerEnumerationRule, Refusal, invalid};
use crate::{ecs::EcsReference, model::definitions::ObjectDef};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn check_route_values(
    rule: &EnumerationRule,
    plan: &crate::validation::ValidationPlan,
) -> Result<(), Error> {
    check_values(rule, plan, false)
}

pub(super) fn check_occurrence_values(
    rule: &EnumerationRule,
    plan: &crate::validation::ValidationPlan,
) -> Result<(), Error> {
    check_values(rule, plan, true)
}

fn check_values(
    rule: &EnumerationRule,
    plan: &crate::validation::ValidationPlan,
    occurrence: bool,
) -> Result<(), Error> {
    let check = |path: &str, bytes: &[u8]| -> Result<(), Error> {
        let document = crate::raw_document::RawDocument::parse(bytes)?;
        let admitted = if occurrence {
            plan.admits_projection_occurrence(path, document.root())
        } else if rule.target_validation.is_all_contexts() {
            plan.admits_projection_scalar(path, document.root())
        } else {
            plan.admits_unconditional_projection_scalar(path, document.root())
        };
        if !admitted {
            return Err(invalid(
                "every route must admit all declared finite projection values",
            ));
        }
        Ok(())
    };
    for (path, values) in rule.known_branches() {
        for value in values {
            check(path, &serde_json::to_vec(&value.target_value)?)?;
        }
    }
    for code in rule.unmapped_codes() {
        check(&rule.target_unmapped_path, &serde_json::to_vec(&code)?)?;
    }
    Ok(())
}

pub(super) fn check_integer_codes(rule: &IntegerEnumerationRule) -> Result<(), Error> {
    let count = rule.source_codes.len();
    if count == 0
        || count > 256
        || rule
            .source_codes
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .len()
            != count
        || rule
            .source_codes
            .iter()
            .any(|code| i64::try_from(*code).is_err())
    {
        return Err(invalid(
            "invalid, duplicate or unbounded integer enumeration table",
        ));
    }
    if let Some(fallback) = &rule.fallback {
        let codes: BTreeSet<_> = fallback.source_codes.iter().copied().collect();
        if codes.is_empty()
            || codes.len() >= count
            || codes.len() != fallback.source_codes.len()
            || codes.iter().any(|code| !rule.source_codes.contains(code))
        {
            return Err(invalid(
                "integer enumeration fallback must be a nonempty proper subset of the source codes",
            ));
        }
    }
    Ok(())
}

pub(super) fn check_integer_route_values(
    rule: &IntegerEnumerationRule,
    plan: &crate::validation::ValidationPlan,
) -> Result<(), Error> {
    for number in &rule.source_codes {
        let bytes = serde_json::to_vec(number)?;
        let value = crate::raw_document::RawDocument::parse(&bytes)?;
        if !plan.admits_projection_scalar(rule.code_target(*number), value.root()) {
            return Err(invalid(
                "every route must admit each declared integer enumeration value",
            ));
        }
    }
    Ok(())
}

pub(super) struct Prepared {
    captions: BTreeMap<u64, String>,
    require_other_label: bool,
    require_source_id: bool,
}
impl Prepared {
    pub(super) fn compile(
        rule: &EnumerationRule,
        attributes: &Map<String, Value>,
        owner: &ObjectDef,
        reference: &EcsReference,
    ) -> Result<Self, Error> {
        Self::compile_mode(rule, attributes, owner, reference, false)
    }
    pub(super) fn compile_object(
        rule: &EnumerationRule,
        attributes: &Map<String, Value>,
        owner: &ObjectDef,
        reference: &EcsReference,
    ) -> Result<Self, Error> {
        Self::compile_mode(rule, attributes, owner, reference, true)
    }
    fn compile_mode(
        rule: &EnumerationRule,
        attributes: &Map<String, Value>,
        owner: &ObjectDef,
        reference: &EcsReference,
        allow_open_ecs: bool,
    ) -> Result<Self, Error> {
        let prepared = Self::compile_pair(
            attributes,
            &rule.source_field,
            &rule.source_label_field,
            rule.values()
                .map(|v| v.source_id)
                .chain(rule.unmapped_codes())
                .collect(),
            rule.require_other_label,
        )?;
        if let Some(detail) = &rule.native_detail
            && (!reference.fields.contains_key(&rule.target_path)
                || reference.field_type(&detail.target_path).is_some())
        {
            return Err(invalid(
                "native detail requires an ECS main target and a non-ECS detail target",
            ));
        }
        for (path, known_values) in rule.known_branches() {
            let values: BTreeSet<_> = known_values
                .iter()
                .map(|v| v.target_value.as_str())
                .collect();
            // Direct declared fields only: multifields are mapping properties, not
            // independently writable input fields. Never redeclare ECS in an owner.
            if let Some(field) = reference.fields.get(path) {
                if field.kind != "keyword"
                    || field.many
                    || (!allow_open_ecs && field.values.is_empty())
                    || (!field.values.is_empty()
                        && values.iter().any(|value| {
                            !field
                                .values
                                .iter()
                                .any(|allowed| allowed.as_str() == *value)
                        }))
                {
                    return Err(invalid(
                        "ECS enumeration target requires a declared scalar keyword with an admitting closed vocabulary",
                    ));
                }
            } else {
                let native = owner
                    .fields
                    .iter()
                    .find(|f| f.path == path)
                    .ok_or_else(|| invalid("missing enumeration owner field"))?;
                // A shared native owner may admit values used by other source
                // families. This source table remains exhaustive above; every
                // emitted value must belong to the owner's closed vocabulary.
                if native.allowed_values.is_empty()
                    || values.iter().any(|value| {
                        !native
                            .allowed_values
                            .iter()
                            .any(|allowed| allowed.as_str() == *value)
                    })
                {
                    return Err(invalid(
                        "native enumeration target requires a closed vocabulary admitting every declared value",
                    ));
                }
            }
        }
        Ok(prepared)
    }

    /// Compile source vocabulary independently of how native targets are admitted.
    pub(super) fn compile_pair(
        attributes: &Map<String, Value>,
        source_field: &str,
        source_label_field: &str,
        expected: BTreeSet<u64>,
        require_other_label: bool,
    ) -> Result<Self, Error> {
        let id = attributes
            .get(source_field)
            .ok_or_else(|| invalid("unknown enumeration source"))?;
        let label = attributes
            .get(source_label_field)
            .ok_or_else(|| invalid("unknown enumeration label"))?;
        if id["type"] != "integer_t"
            || id["is_array"] == true
            || label["type"] != "string_t"
            || label["is_array"] == true
            || label.get("enum").is_some()
            || id["sibling"].as_str() != Some(source_label_field)
        {
            return Err(invalid(
                "paired enumeration requires the declared scalar OCSF ID/label siblings",
            ));
        }
        let source = id["enum"]
            .as_object()
            .ok_or_else(|| invalid("missing source enumeration"))?;
        let mut captions = BTreeMap::new();
        for (key, value) in source {
            let number = key
                .parse::<u64>()
                .map_err(|_| invalid("invalid source enumeration ID"))?;
            let caption = value["caption"]
                .as_str()
                .ok_or_else(|| invalid("missing source enumeration caption"))?;
            if key != &number.to_string() || captions.insert(number, caption.to_owned()).is_some() {
                return Err(invalid("ambiguous source enumeration ID"));
            }
        }
        if captions.keys().copied().collect::<BTreeSet<_>>() != expected {
            return Err(invalid(
                "enumeration table does not cover the pinned source vocabulary",
            ));
        }
        Ok(Self {
            captions,
            require_other_label,
            require_source_id: id["requirement"] == "required",
        })
    }
    /// Admit a reported sibling without interpreting its wording as a code.
    /// Returns true only when an admitted known code has a different caption.
    pub(super) fn check_reported_pair(
        &self,
        id: Option<u64>,
        label: Option<&str>,
    ) -> Result<bool, Refusal> {
        if id.is_none() && label.is_some() {
            return Err(Refusal::SourceValue);
        }
        // Reuse domain, required-ID and Other-label checks without requiring a
        // known-code caption. Keep the strict default check_pair unchanged.
        self.check_pair(id, if id == Some(99) { label } else { None })?;
        Ok(id.is_some_and(|id| {
            id != 99
                && label.is_some_and(|label| {
                    self.captions
                        .get(&id)
                        .is_some_and(|caption| caption != label)
                })
        }))
    }
    pub(super) fn check_pair(&self, id: Option<u64>, label: Option<&str>) -> Result<(), Refusal> {
        let Some(id) = id else {
            return if self.require_source_id {
                Err(Refusal::SourceValue)
            } else {
                Ok(())
            };
        };
        if !self.captions.contains_key(&id)
            || (id != 99 && label.is_some_and(|s| self.captions.get(&id).is_none_or(|v| v != s)))
            || (id == 99 && self.require_other_label && label.is_none_or(|s| s.trim().is_empty()))
        {
            return Err(Refusal::SourceValue);
        }
        Ok(())
    }
}
