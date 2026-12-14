//! Append reported analyses only to the independently identified Finding.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    finding_anomaly_pattern_projection, hash, invalid,
    reference_value_groups::bounded_json,
};
use crate::{
    packages::transition::edit::{LocatedEdit, Segment, render_at, render_at_and_append_objects},
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) const SOURCE: &str = "anomaly_analyses";
pub(crate) const TARGET: &str = "event.ecspect.anomaly_analysis";
const KEY: &str = "reported_finding_anomaly_analysis";
const SOURCE_POINTER: &str = "/anomaly_analyses";
const TARGET_POINTER: &str = "/event/ecspect/anomaly_analysis";
const OWNER: &str = "/entity";
const TARGET_PATH: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("anomaly_analysis"),
];

pub(crate) fn contract(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|record| record.len() != 1)
        || value["ownership"]
            != serde_json::json!({
                "source_identity":"finding_info.uid","native_identity":"entity.id",
                "native_role":"entity.sub_type","binding":"anomaly_analysis_finding",
                "native_reference":"event.ecspect.anomaly_analysis.finding_ref",
            })
    {
        return Err(invalid(
            "Unexpected Detection Finding anomaly analysis declaration",
        ));
    }
    Ok(Some(value))
}

pub(crate) fn descriptions(
    declaration: &Value,
    reference: &Value,
) -> Result<BTreeMap<String, String>, Error> {
    let rows = super::finding_anomaly_analysis_correspondences::branches(declaration)?;
    let descriptions = rows.into_iter().map(|row| {
        let member = row
            .field
            .rsplit('.')
            .next()
            .ok_or_else(|| invalid("Missing Finding analysis source member"))?;
        let authority = if let Some(object) = row.source_object {
            &reference["objects"][object]["attributes"][member]
        } else {
            &reference["classes"]["detection_finding"]["attributes"][SOURCE]
        };
        let description = authority["description"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                invalid(format!(
                    "Missing Finding analysis description for {}",
                    row.field
                ))
            })?;
        Ok((row.field, description.into()))
    });
    descriptions.collect()
}

pub(crate) struct Prepared {
    patterns: finding_anomaly_pattern_projection::Prepared,
}

impl Prepared {
    pub(crate) fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let analyses = SourceObjectSelector::from_reference(reference, class, &[SOURCE])?;
        let finding = SourceObjectSelector::from_reference(reference, class, &["finding_info"])?;
        if class != "detection_finding"
            || analyses.object_type() != "anomaly_analysis"
            || analyses.is_singleton()
            || finding.object_type() != "finding_info"
            || !finding.is_singleton()
            || reference["classes"][class]["attributes"]["finding_info"]["requirement"]
                != "required"
            || reference["objects"]["finding_info"]["attributes"]["uid"]["type"] != "string_t"
            || plans.is_empty()
        {
            return Err(invalid(
                "Unexpected source for Detection Finding anomaly analysis",
            ));
        }
        for plan in plans {
            plan.check_reference_binding(
                "anomaly_analysis_finding",
                "event.ecspect.anomaly_analysis.finding_ref",
                "entity",
                None,
            )?;
            if !plan.object_selector(TARGET)?.admits_root_array() {
                return Err(invalid(
                    "The native anomaly analysis collection cannot be appended",
                ));
            }
        }
        let patterns = finding_anomaly_pattern_projection::Prepared::compile(
            declaration["patterns"].clone(),
            declaration["timespan"].clone(),
        )?;
        Ok(Self { patterns })
    }

    pub(crate) fn project(
        &self,
        original: (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        let limits = Limits::default();
        if [original.0.len(), original.1.len(), staged.len()]
            .into_iter()
            .any(|length| length > limits.max_bytes)
        {
            return Err(Refusal::OutputLimit);
        }
        if hash(original.0) != proof.source_sha256 || hash(original.1) != proof.context_sha256 {
            return Err(Refusal::Association);
        }
        let original_source = RawDocument::parse(original.0).map_err(|_| Refusal::SourceValue)?;
        let original_context = RawDocument::parse(original.1).map_err(|_| Refusal::ContextShape)?;
        let target = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if !native.validate(&target).structure_valid() {
            return Err(Refusal::ContextShape);
        }
        let mut result = FreshLinkedRecordResult {
            candidate: String::new(),
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: String::new(),
            roots: Vec::new(),
            fields: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: Vec::new(),
            absent: Vec::new(),
            empty_collections: Vec::new(),
        };
        let Some(analyses) = original_source.root().get(SOURCE) else {
            result.absent.push(SOURCE_POINTER.into());
            return Ok(finish(result, staged.into()));
        };
        let uid = original_source
            .root()
            .get("finding_info")
            .and_then(|finding| finding.get("uid"))
            .and_then(RawNode::string)
            .ok_or(Refusal::SourceValue)?;
        if uid.is_empty()
            || ![original_context.root(), target.root()]
                .into_iter()
                .all(|root| finding_matches(root, uid))
        {
            return Err(Refusal::Association);
        }
        let rows = analyses.items().ok_or(Refusal::SourceValue)?;
        let existing = resolve_pointer(target.root(), TARGET_POINTER);
        let offset = existing
            .map(|value| value.items().ok_or(Refusal::ContextShape))
            .transpose()?
            .map_or(0, |items| items.len());
        if rows.len() == 0 {
            result.empty_collections.push(SOURCE_POINTER.into());
            if existing.is_some() {
                return Ok(finish(result, staged.into()));
            }
            let empty = RawDocument::parse(b"[]").map_err(|_| Refusal::Representation)?;
            let text = render_at(
                target.root(),
                &[LocatedEdit {
                    target: TARGET_PATH,
                    value: empty.root(),
                }],
            )
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
            return checked(result, text, native);
        }
        if offset.saturating_add(rows.len()) > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let mut budget = limits.max_bytes;
        let mut encoded = Vec::new();
        for (index, row) in rows.enumerate() {
            let source = format!("{SOURCE_POINTER}/{index}");
            let target = format!("{TARGET_POINTER}/{}", offset + index);
            let facts = self.patterns.project(row, OWNER, &mut budget)?;
            encoded.push(bounded_json(&facts.value, budget)?);
            for (from, to) in facts.fields {
                charge(
                    &mut budget,
                    source.len().saturating_add(target.len()).saturating_add(48),
                )?;
                result
                    .fields
                    .push(pair(format!("{source}{from}"), format!("{target}{to}")));
            }
            for path in facts.unconverted {
                charge(&mut budget, source.len().saturating_add(24))?;
                result
                    .unconverted_source_paths
                    .push(format!("{source}{path}"));
            }
            let document = encoded.last().ok_or(Refusal::Representation)?;
            charge(&mut budget, document.len().saturating_add(192))?;
            result
                .references
                .push(pair(format!("{target}/finding_ref"), OWNER.into()));
            result.roots.push(pair(source, target));
        }
        let rows = encoded
            .iter()
            .map(|text| RawDocument::parse(text.as_bytes()).map_err(|_| Refusal::OutputLimit))
            .collect::<Result<Vec<_>, _>>()?;
        let edits = rows
            .iter()
            .map(|row| LocatedEdit {
                target: TARGET_PATH,
                value: row.root(),
            })
            .collect::<Vec<_>>();
        let candidate = render_at_and_append_objects(target.root(), &[], &edits)
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
        checked(result, candidate, native)
    }
}

fn finding_matches(root: RawNode<'_>, uid: &str) -> bool {
    root.get("entity").is_some_and(|entity| {
        entity.get("id").and_then(RawNode::string) == Some(uid)
            && entity.get("sub_type").and_then(RawNode::string) == Some("detection_finding")
    })
}

fn checked(
    result: FreshLinkedRecordResult,
    candidate: String,
    native: &ValidationPlan,
) -> Result<FreshLinkedRecordResult, Refusal> {
    let document = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
    if !native.validate(&document).structure_valid() {
        return Err(Refusal::TargetInvalid);
    }
    Ok(finish(result, candidate))
}

fn finish(mut result: FreshLinkedRecordResult, candidate: String) -> FreshLinkedRecordResult {
    result.candidate_sha256 = hash(candidate.as_bytes());
    result.candidate = candidate;
    result
}

fn pair(source: String, target: String) -> RecordPair {
    RecordPair { source, target }
}

fn charge(budget: &mut usize, amount: usize) -> Result<(), Refusal> {
    *budget = budget.checked_sub(amount).ok_or(Refusal::OutputLimit)?;
    Ok(())
}
