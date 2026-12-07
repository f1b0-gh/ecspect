//! Verify guarded Windows service names and retain their original ownership evidence.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    hash, invalid,
};
use crate::{
    raw_document::{Limits, RawDocument},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[path = "windows_service_name_evidence.rs"]
mod names;

const KEY: &str = "reported_windows_service_names";
const CLASS: &str = "win/windows_service_activity";
const OBJECT: &str = "win/win_service";
const RESERVED: &str = "records/windows_service_unclassified";
const CLASSIFICATION: &str = "/event/ecspect/source_schema/classification/schema_class";
const ANCHOR: &str = "event.ecspect.windows_service";
const POOL: &str = "ecspect.target.service_observation";
pub(super) const SOURCES: [&str; 2] = ["win_service", "prev_win_service"];
pub(super) const TARGETS: [&str; 2] = [ANCHOR, POOL];

pub(super) fn declared(group: &FreshRecordGroup) -> Result<bool, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(false);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || value["context"] != ANCHOR
        || value["collection"] != POOL
        || value["current"]["anchor_field"] != "current_ref"
        || value["previous"]["anchor_field"] != "previous_ref"
        || value["intended"]["anchor_field"] != "intended_ref"
        || value["current"]["source"]["field"] != SOURCES[0]
        || value["previous"]["source"]["field"] != SOURCES[1]
        || value["intended"]["source"]["field"] != SOURCES[0]
        || value["intended"]["source_activities"] != json!([2])
        || value["intended"]["source_status_ids"] != json!([0, 2])
        || value["guard_policy"]["infer_intention_from_status"] != false
    {
        return Err(invalid("Unexpected Windows service name declaration"));
    }
    Ok(true)
}

pub(super) fn descriptions(reference: &Value) -> Result<BTreeMap<String, String>, Error> {
    let description = |field: &Value| {
        field["description"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| invalid("Missing Windows service field description"))
    };
    let mut paths = BTreeMap::new();
    let name = description(&reference["objects"][OBJECT]["attributes"]["name"])?;
    for path in SOURCES {
        paths.insert(
            path.into(),
            description(&reference["classes"][CLASS]["attributes"][path])?,
        );
        paths.insert(format!("{path}.name"), name.clone());
    }
    Ok(paths)
}

pub(super) struct Prepared;

fn reserved(plan: &ValidationPlan) -> bool {
    plan.sources().any(|source| source.id == RESERVED)
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let name = &reference["objects"][OBJECT]["attributes"]["name"];
        if class != CLASS
            || plans.is_empty()
            || name["type"] != "string_t"
            || name["requirement"] != "required"
            || name["is_array"] == true
        {
            return Err(invalid(
                "Expected the pinned Windows service name authority",
            ));
        }
        for path in SOURCES {
            let owner = SourceObjectSelector::from_reference(reference, class, &[path])?;
            if owner.object_type() != OBJECT || !owner.is_singleton() {
                return Err(invalid("Expected a scalar Windows service observation"));
            }
        }
        for plan in plans {
            if !plan.object_selector(POOL)?.is_array_leaf() {
                return Err(invalid(
                    "Windows service observations must retain their array coordinates",
                ));
            }
            plan.check_reference_binding(
                "windows_service_current",
                "event.ecspect.windows_service.current_ref",
                POOL,
                None,
            )?;
            plan.check_reference_binding(
                "windows_service_previous",
                "event.ecspect.windows_service.previous_ref",
                POOL,
                None,
            )?;
            if !reserved(plan) {
                plan.check_reference_binding(
                    "windows_service_intended",
                    "event.ecspect.windows_service.intended_ref",
                    POOL,
                    None,
                )?;
                plan.check_reference_binding(
                    "windows_service_intent_event",
                    "ecspect.target.service_observation.event_ref",
                    ANCHOR,
                    None,
                )?;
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
        let limit = Limits::default().max_bytes;
        if source.len().max(original.len()).max(staged.len()) > limit {
            return Err(Refusal::OutputLimit);
        }
        if hash(source) != proof.source_sha256 || hash(original) != proof.context_sha256 {
            return Err(Refusal::Association);
        }
        let source = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(original).map_err(|_| Refusal::ContextShape)?;
        let current = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        for event in [&original, &current] {
            if reserved(plan)
                && resolve_pointer(event.root(), CLASSIFICATION).and_then(|value| value.string())
                    != Some(CLASS)
            {
                return Err(Refusal::ContextRequirement);
            }
            if !plan.validate(event).structure_valid() {
                return Err(Refusal::ContextShape);
            }
        }
        let evidence = names::select(source.root(), original.root(), current.root())?;
        let mut result = FreshLinkedRecordResult {
            candidate: staged.into(),
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: hash(staged.as_bytes()),
            roots: Vec::new(),
            fields: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: Vec::new(),
            absent: Vec::new(),
            empty_collections: Vec::new(),
        };
        let mut budget = limit;
        for fact in evidence {
            let owner = fact.source_owner;
            result.roots.push(RecordPair {
                source: format!("/{owner}"),
                target: fact.observation.into(),
            });
            result.fields.push(RecordPair {
                source: format!("/{owner}/name"),
                target: fact.target_name,
            });
            result.references.push(RecordPair {
                source: format!("/{owner}"),
                target: format!("/event/ecspect/windows_service/{}", fact.anchor),
            });
            let fields = source
                .root()
                .get(owner)
                .and_then(|node| node.members())
                .ok_or(Refusal::SourceValue)?;
            for (field, _) in fields.filter(|(field, _)| *field != "name") {
                let escaped = field.replace('~', "~0").replace('/', "~1");
                let path = format!("/{owner}/{escaped}");
                budget = budget.checked_sub(path.len()).ok_or(Refusal::OutputLimit)?;
                result.unconverted_source_paths.push(path);
            }
        }
        if source.root().get(SOURCES[1]).is_none() {
            result.absent.push("/prev_win_service".into());
        }
        Ok(result)
    }
}
