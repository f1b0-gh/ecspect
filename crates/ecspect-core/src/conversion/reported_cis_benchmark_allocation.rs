//! Allocate a benchmark result, its ruleset, and its remediation in one edit.
use crate::{
    conversion::Refusal,
    packages::transition::edit::{LocatedEdit, Segment, render_at_and_append_objects},
    raw_document::{Kind, Limits, RawDocument, RawNode},
};
use serde_json::{Map, json};

use crate::conversion::reported_analytic_sensor_anchor as anchor;
#[path = "reported_cis_benchmark_result.rs"]
mod facts;

const SOURCE: &str = "/cis_benchmark_result";
const RESULT: &[Segment<'_>] = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("benchmark_result"),
];
const REMEDIATION: &[Segment<'_>] = &[
    Segment::Key("ecspect"),
    Segment::Key("target"),
    Segment::Key("remediation"),
];
const RULES: &[Segment<'_>] = &[Segment::Key("rule")];
const REMEDIATION_POINTER: &str = "/ecspect/target/remediation";
const RESULT_POINTER: &str = "/ecspect/target/benchmark_result";

pub(super) struct Output {
    pub(super) candidate: Option<String>,
    pub(super) unconverted: Vec<String>,
    pub(super) evidence: Option<Evidence>,
}

#[derive(Default)]
pub(super) struct Evidence {
    pub(super) roots: Vec<(&'static str, String)>,
    pub(super) fields: Vec<(&'static str, String)>,
    pub(super) references: Vec<(String, String)>,
    pub(super) empty_collections: Vec<String>,
}

pub(super) fn allocate(
    source: RawNode<'_>,
    original: RawNode<'_>,
    staged: RawNode<'_>,
) -> Result<Output, Refusal> {
    let Some(facts) = facts::read(source)? else {
        return Ok(Output {
            candidate: None,
            unconverted: Vec::new(),
            evidence: None,
        });
    };
    let prior = match (
        target(original, "benchmark_result"),
        target(staged, "benchmark_result"),
    ) {
        (None, None) => None,
        (Some(before), Some(now)) if before.same_value(now) => Some(now),
        _ => return Err(Refusal::TargetConflict),
    };

    let mut result = Map::new();
    let mut rule_path = RULES.to_vec();
    let mut new_rule = None;
    let rule_index;
    let mut unconverted = Vec::new();
    let mut budget = Limits::default().max_bytes;
    let mut evidence = Evidence {
        roots: vec![(SOURCE, RESULT_POINTER.into())],
        ..Evidence::default()
    };
    let ruleset;
    add_unconverted(facts.unconverted(), SOURCE, &mut budget, &mut unconverted)?;
    if let Some(rule) = facts.rule {
        let binding = anchor::bind(rule, original, staged, "generating_rule", "definition")?;
        rule_index = binding.index;
        if let Some(index) = binding.index {
            rule_path.push(Segment::Index(index));
        }
        rule_path.push(Segment::Key("ruleset"));
        result.insert("layout".into(), json!("with_rule"));
        ruleset = format!("{}/ruleset", binding.pointer);
        result.insert("rule_ref".into(), json!(binding.pointer));
        evidence.references.push((
            "/cis_benchmark_result/rule".into(),
            format!("{RESULT_POINTER}/rule_ref"),
        ));
        evidence
            .references
            .extend(binding.witnesses.iter().map(|(from, to)| {
                (
                    format!("{SOURCE}/rule/{from}"),
                    format!("{}/{to}", binding.pointer),
                )
            }));
        let keys = existing_members(rule)?;
        add_unconverted(
            keys.filter(|key| !binding.witnesses.iter().any(|(source, _)| source == key)),
            "/cis_benchmark_result/rule",
            &mut budget,
            &mut unconverted,
        )?;
    } else {
        let index = if let Some(prior) = prior {
            let pointer = prior
                .get("ruleset_ref")
                .and_then(RawNode::string)
                .ok_or(Refusal::TargetConflict)?;
            pointer
                .strip_prefix("/rule/")
                .and_then(|path| path.strip_suffix("/ruleset"))
                .and_then(canonical_index)
                .ok_or(Refusal::TargetConflict)?
        } else {
            shared_array_length(original.get("rule"), staged.get("rule"))?.unwrap_or(0)
        };
        rule_index = Some(index);
        new_rule = Some(json!({"ruleset":facts.name}));
        result.insert("layout".into(), json!("ruleset_only"));
        ruleset = format!("/rule/{index}/ruleset");
    }
    result.insert("ruleset_ref".into(), json!(ruleset));
    evidence
        .fields
        .push(("/cis_benchmark_result/name", ruleset));
    evidence.references.push((
        "/cis_benchmark_result/name".into(),
        format!("{RESULT_POINTER}/ruleset_ref"),
    ));
    if let Some(value) = facts.description {
        result.insert("description".into(), json!(value));
        evidence.fields.push((
            "/cis_benchmark_result/desc",
            format!("{RESULT_POINTER}/description"),
        ));
    }

    let mut remediation = None;
    let mut remediation_index = None;
    if let Some(facts) = facts.remediation {
        remediation_index = if let Some(prior) = prior {
            let pointer = prior
                .get("remediation_ref")
                .and_then(RawNode::string)
                .ok_or(Refusal::TargetConflict)?;
            match pointer.strip_prefix(REMEDIATION_POINTER) {
                Some("") => None,
                Some(suffix) => Some(
                    suffix
                        .strip_prefix('/')
                        .and_then(canonical_index)
                        .ok_or(Refusal::TargetConflict)?,
                ),
                None => return Err(Refusal::TargetConflict),
            }
        } else {
            shared_array_length(
                target(original, "remediation"),
                target(staged, "remediation"),
            )?
        };
        let pointer = remediation_index.map_or_else(
            || REMEDIATION_POINTER.into(),
            |index| format!("{REMEDIATION_POINTER}/{index}"),
        );
        result.insert("remediation_ref".into(), json!(pointer));
        evidence
            .roots
            .push(("/cis_benchmark_result/remediation", pointer.clone()));
        evidence.references.push((
            "/cis_benchmark_result/remediation".into(),
            format!("{RESULT_POINTER}/remediation_ref"),
        ));
        evidence.fields.push((
            "/cis_benchmark_result/remediation/desc",
            format!("{pointer}/description"),
        ));
        let mut row = Map::from_iter([("description".into(), json!(facts.description))]);
        for (from, to, values) in [
            (
                "/cis_benchmark_result/remediation/references",
                "references",
                facts.references,
            ),
            (
                "/cis_benchmark_result/remediation/kb_articles",
                "reported_kb_article_values",
                facts.article_ids,
            ),
        ] {
            if let Some(values) = values {
                row.insert(to.into(), json!(values));
                evidence.fields.push((from, format!("{pointer}/{to}")));
                if values.is_empty() {
                    evidence.empty_collections.push(from.into());
                }
            }
        }
        remediation = Some(row);
        add_unconverted(
            existing_members(facts.node)?
                .filter(|key| !matches!(*key, "desc" | "references" | "kb_articles")),
            "/cis_benchmark_result/remediation",
            &mut budget,
            &mut unconverted,
        )?;
    }

    let patch =
        json!({"benchmark":result,"ruleset":facts.name,"rule":new_rule,"remediation":remediation});
    let encoded = serde_json::to_string(&patch).map_err(|_| Refusal::Representation)?;
    let patch = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    let values = patch.root();
    if let Some(prior) = prior {
        same_record(Some(prior), values.get("benchmark"))?;
        for context in [original, staged] {
            let rule = occurrence(context.get("rule"), rule_index);
            if new_rule.is_some() {
                same_record(rule, values.get("rule"))?;
            } else {
                same_record(
                    rule.and_then(|rule| rule.get("ruleset")),
                    values.get("ruleset"),
                )?;
            }
            if remediation.is_some() {
                let record = occurrence(target(context, "remediation"), remediation_index);
                same_record(record, values.get("remediation"))?;
            }
        }
        return Ok(Output {
            candidate: None,
            unconverted,
            evidence: Some(evidence),
        });
    }

    let mut edits = vec![edit(values, "benchmark", RESULT)?];
    let mut appends = Vec::new();
    if rule_path == RULES {
        appends.push(edit(values, "rule", RULES)?);
    } else {
        edits.push(edit(values, "ruleset", &rule_path)?);
    }
    if remediation.is_some() {
        let edit = edit(values, "remediation", REMEDIATION)?;
        if remediation_index.is_some() {
            appends.push(edit);
        } else {
            edits.push(edit);
        }
    }
    let candidate = render_at_and_append_objects(staged, &edits, &appends)
        .map_err(|_| Refusal::TargetConflict)?
        .ok_or(Refusal::OutputLimit)?;
    Ok(Output {
        candidate: Some(candidate),
        unconverted,
        evidence: Some(evidence),
    })
}

fn canonical_index(value: &str) -> Option<usize> {
    let index = value.parse::<usize>().ok()?;
    (index < 4096 && index.to_string() == value).then_some(index)
}

fn occurrence(node: Option<RawNode<'_>>, index: Option<usize>) -> Option<RawNode<'_>> {
    let node = node?;
    match index {
        Some(index) => node.at(index),
        None => (node.kind() == Kind::Object).then_some(node),
    }
}

fn same_record(before: Option<RawNode<'_>>, expected: Option<RawNode<'_>>) -> Result<(), Refusal> {
    match (before, expected) {
        (Some(before), Some(expected)) if before.same_value(expected) => Ok(()),
        _ => Err(Refusal::TargetConflict),
    }
}

fn target<'a>(record: RawNode<'a>, key: &str) -> Option<RawNode<'a>> {
    record.get("ecspect")?.get("target")?.get(key)
}

fn shared_array_length(
    original: Option<RawNode<'_>>,
    staged: Option<RawNode<'_>>,
) -> Result<Option<usize>, Refusal> {
    match (original, staged) {
        (None, None) => Ok(None),
        (Some(before), Some(now)) if before.same_value(now) && now.kind() == Kind::Array => {
            let count = now.items().ok_or(Refusal::ContextShape)?.len();
            if count >= 4096 {
                return Err(Refusal::OutputLimit);
            }
            Ok(Some(count))
        }
        _ => Err(Refusal::TargetConflict),
    }
}

fn existing_members<'a>(record: RawNode<'a>) -> Result<impl Iterator<Item = &'a str>, Refusal> {
    Ok(record
        .members()
        .ok_or(Refusal::SourceValue)?
        .map(|(key, _)| key))
}

fn add_unconverted<'a>(
    members: impl Iterator<Item = &'a str>,
    prefix: &str,
    budget: &mut usize,
    output: &mut Vec<String>,
) -> Result<(), Refusal> {
    for member in members {
        let escaped = member.replace('~', "~0").replace('/', "~1");
        *budget = budget
            .checked_sub(prefix.len() + escaped.len() + 1)
            .ok_or(Refusal::OutputLimit)?;
        output.push(format!("{prefix}/{escaped}"));
    }
    Ok(())
}

fn edit<'a, 'b>(
    values: RawNode<'a>,
    key: &str,
    target: &'b [Segment<'b>],
) -> Result<LocatedEdit<'a, 'b>, Refusal> {
    Ok(LocatedEdit {
        target,
        value: values.get(key).ok_or(Refusal::Representation)?,
    })
}
