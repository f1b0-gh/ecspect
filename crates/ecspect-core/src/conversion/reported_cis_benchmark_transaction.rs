//! Prepare and validate the guarded Config State benchmark transaction.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    hash, invalid,
};
use crate::{
    model::relations::ValueType,
    raw_document::{Limits, RawDocument},
    validation::ValidationPlan,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[path = "reported_cis_benchmark_allocation.rs"]
mod allocation;

const KEY: &str = "reported_cis_benchmark_result";
pub(super) const SOURCE: &str = "cis_benchmark_result";
pub(super) const TARGETS: [&str; 3] = [
    "ecspect.target.benchmark_result",
    "rule.ruleset",
    "ecspect.target.remediation",
];

pub(super) fn declared(group: &FreshRecordGroup) -> Result<bool, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(false);
    };
    let mut definition = value.clone();
    let crosswalk = definition
        .as_object_mut()
        .and_then(|members| members.remove("crosswalk"))
        .filter(Value::is_object);
    if crosswalk
        .as_ref()
        .is_none_or(|model| model["owner"] != value["owner"])
        || group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || definition
            != json!({
                "source_path":[SOURCE],"owner":{
                    "root":TARGETS[0],"description":{"source":"desc","target":"description"},
                    "name":{"source":"name","collection":"rule","field":"ruleset","reference":"ruleset_ref"},
                    "ruleset_only":{"binding":"benchmark_ruleset_only_ruleset","layout":"ruleset_only",
                        "requires_absent":"rule","rule_occurrence":"reported_ruleset"},
                    "with_rule":{"binding":"benchmark_with_rule_ruleset","layout":"with_rule","rule":{
                        "binding":"benchmark_reported_rule","reference":"rule_ref","role":"generating_rule",
                        "source":"rule","witnesses":{"name":"name","uid":"id"}}},
                    "remediation":{"binding":"benchmark_remediation","reference":"remediation_ref",
                        "root":TARGETS[2],"source":"remediation"},
                }
            })
    {
        return Err(invalid("Unexpected Config State benchmark ownership"));
    }
    Ok(true)
}

pub(super) fn descriptions(reference: &Value) -> Result<BTreeMap<String, String>, Error> {
    let mut result = BTreeMap::new();
    let mut insert = |path: String, attribute: &Value| {
        let text = attribute["description"]
            .as_str()
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| invalid("Missing OCSF benchmark field description"))?;
        result.insert(path, text.into());
        Ok::<(), Error>(())
    };
    insert(
        SOURCE.into(),
        &reference["classes"]["config_state"]["attributes"][SOURCE],
    )?;
    for (object, prefix, fields) in [
        (SOURCE, SOURCE, &["desc", "name", "remediation", "rule"][..]),
        (
            "rule",
            "cis_benchmark_result.rule",
            &["name", "uid", "uid_numeric"][..],
        ),
        (
            "remediation",
            "cis_benchmark_result.remediation",
            &["desc", "references", "kb_articles"][..],
        ),
    ] {
        for field in fields {
            insert(
                format!("{prefix}.{field}"),
                &reference["objects"][object]["attributes"][field],
            )?;
        }
    }
    Ok(result)
}

pub(super) struct Prepared;

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        if class != "config_state" || plans.is_empty() {
            return Err(invalid(
                "Config State benchmark requires a selected Config State route",
            ));
        }
        for (path, object) in [
            (&[SOURCE][..], SOURCE),
            (&[SOURCE, "rule"][..], "rule"),
            (&[SOURCE, "remediation"][..], "remediation"),
        ] {
            let source = SourceObjectSelector::from_reference(reference, class, path)?;
            if source.object_type() != object || !source.is_singleton() {
                return Err(invalid("Unexpected OCSF benchmark source object"));
            }
        }
        for plan in plans {
            for (id, field, target, kind) in [
                (
                    "benchmark_ruleset_only_ruleset",
                    "ruleset_ref",
                    TARGETS[1],
                    Some(ValueType::String),
                ),
                (
                    "benchmark_with_rule_ruleset",
                    "ruleset_ref",
                    TARGETS[1],
                    Some(ValueType::String),
                ),
                ("benchmark_reported_rule", "rule_ref", "rule", None),
                ("benchmark_remediation", "remediation_ref", TARGETS[2], None),
            ] {
                plan.check_reference_binding(id, &format!("{}.{field}", TARGETS[0]), target, kind)?;
            }
        }
        Ok(Self)
    }

    pub(super) fn project(
        &self,
        (source, original): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        plan: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        if source.len().max(original.len()).max(staged.len()) > Limits::default().max_bytes {
            return Err(Refusal::OutputLimit);
        }
        if hash(source) != proof.source_sha256 || hash(original) != proof.context_sha256 {
            return Err(Refusal::Association);
        }
        let source = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(original).map_err(|_| Refusal::ContextShape)?;
        let current = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if ![&original, &current]
            .into_iter()
            .all(|record| plan.validate(record).structure_valid())
        {
            return Err(Refusal::ContextShape);
        }
        let output = allocation::allocate(source.root(), original.root(), current.root())?;
        let candidate = output.candidate.unwrap_or_else(|| staged.into());
        let native = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !plan.validate(&native).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        let absent = if output.evidence.is_none() {
            vec![format!("/{SOURCE}")]
        } else {
            Vec::new()
        };
        let evidence = output.evidence.unwrap_or_default();
        let pairs = |entries: Vec<(&str, String)>| {
            entries
                .into_iter()
                .map(|(source, target)| RecordPair {
                    source: source.into(),
                    target,
                })
                .collect()
        };
        Ok(FreshLinkedRecordResult {
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            roots: pairs(evidence.roots),
            fields: pairs(evidence.fields),
            references: evidence
                .references
                .into_iter()
                .map(|(source, target)| RecordPair { source, target })
                .collect(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: output.unconverted,
            absent,
            empty_collections: evidence.empty_collections,
        })
    }
}
