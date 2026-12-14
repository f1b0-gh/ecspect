//! Reuse exact bounded integer/decimal construction without unit conversion.
use super::{Error, check_scalar_parents, invalid, path, reserve};
use crate::{
    conversion::anchored_records::{AnchoredRecordInteger, integers},
    validation::ValidationPlan,
};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

pub(super) fn compile(
    rules: Vec<AnchoredRecordInteger>,
    attrs: &Map<String, Value>,
    target: &str,
    native: &ValidationPlan,
    sources: &mut BTreeSet<String>,
    targets: &mut BTreeSet<String>,
) -> Result<Vec<AnchoredRecordInteger>, Error> {
    if rules.len() > 64 {
        return Err(invalid("source-owned integer rule limit exceeded"));
    }
    for rule in &rules {
        integers::check_source_rule(rule)?;
        if !sources.insert(rule.source.clone()) {
            return Err(invalid(
                "source-owned integer source overlaps another projection",
            ));
        }
        for member in rule.targets() {
            if !path(member) || !reserve(targets, member) {
                return Err(invalid(
                    "source-owned integer target overlaps another projection",
                ));
            }
            check_scalar_parents(native, target, member)?;
        }
    }
    integers::prepare_rules(&rules, attrs)?;
    integers::check_target_rules(&rules, target, native)?;
    Ok(rules)
}
