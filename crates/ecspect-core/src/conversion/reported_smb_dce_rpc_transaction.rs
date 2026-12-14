//! Write the complete reported DCE/RPC record through a guarded native edit.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    hash, invalid,
    reference_value_groups::bounded_json,
};
use crate::{
    packages::transition::edit::{LocatedEdit, Segment, render_at},
    raw_document::{Limits, RawDocument},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};

#[path = "reported_smb_dce_rpc_projection.rs"]
mod projection;

const KEY: &str = "reported_smb_dce_rpc";
const CLASS: &str = "smb_activity";
pub(super) const SOURCE: &str = "dce_rpc";
pub(super) const TARGET: &str = "event.ecspect.dce_rpc";
const SOURCE_POINTER: &str = "/dce_rpc";
const TARGET_POINTER: &str = "/event/ecspect/dce_rpc";
const RESERVED: &str = "records/smb_dce_rpc_unclassified";
const CLASSIFICATION: &str = "/event/ecspect/source_schema/classification/schema_class";
const TARGET_SEGMENTS: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("dce_rpc"),
];

pub(super) fn contract(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || *value
            != json!({
                "source_path":[SOURCE],"target_path":TARGET,
                "fields":{
                    "command":{"target":"command"},
                    "command_response":{"target":"command_response"},
                    "flags":{"target":"flags","required":true,"representation":"OrderedTextArray"},
                    "opnum":{"signed_long":"opnum","exact_decimal":"opnum_decimal"},
                },
                "interface":{
                    "source":"rpc_interface","target":"interface",
                    "fields":{
                        "uuid":{"target":"uuid","required":true,"lexical":"uuid"},
                        "version":{"target":"version","required":true},
                        "ack_reason":{"signed_long":"ack_reason","exact_decimal":"ack_reason_decimal"},
                        "ack_result":{"signed_long":"ack_result","exact_decimal":"ack_result_decimal"},
                    },
                },
            })
    {
        return Err(invalid("Unexpected SMB DCE/RPC declaration"));
    }
    Ok(Some(value))
}

pub(in crate::conversion) struct Prepared;

impl Prepared {
    pub(super) fn compile(
        source: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let rpc = SourceObjectSelector::from_reference(source, class, &[SOURCE])?;
        let interface =
            SourceObjectSelector::from_reference(source, class, &[SOURCE, "rpc_interface"])?;
        if class != CLASS
            || plans.is_empty()
            || !rpc.is_singleton()
            || rpc.object_type() != SOURCE
            || !interface.is_singleton()
            || interface.object_type() != "rpc_interface"
        {
            return Err(invalid("Expected the pinned SMB DCE/RPC source owners"));
        }
        for plan in plans {
            if !plan.object_selector(TARGET)?.is_scalar_leaf()
                || !plan
                    .object_selector("event.ecspect.dce_rpc.interface")?
                    .is_scalar_leaf()
                || !plan.occurrence_text_array("event.ecspect.dce_rpc.flags")
            {
                return Err(invalid("Expected scalar DCE/RPC owners and ordered flags"));
            }
            for (field, text) in [
                ("command", true),
                ("command_response", true),
                ("opnum", false),
                ("opnum_decimal", true),
                ("interface.uuid", true),
                ("interface.version", true),
                ("interface.ack_reason", false),
                ("interface.ack_reason_decimal", true),
                ("interface.ack_result", false),
                ("interface.ack_result_decimal", true),
            ] {
                if !plan.occurrence_scalar(&format!("{TARGET}.{field}"), text) {
                    return Err(invalid("Unexpected compiled SMB DCE/RPC target field"));
                }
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
        if plan.sources().any(|source| source.id == RESERVED)
            && [&original, &current].into_iter().any(|record| {
                resolve_pointer(record.root(), CLASSIFICATION).and_then(|value| value.string())
                    != Some(CLASS)
            })
        {
            return Err(Refusal::ContextRequirement);
        }
        if ![&original, &current]
            .into_iter()
            .all(|record| plan.validate(record).structure_valid())
        {
            return Err(Refusal::ContextShape);
        }
        let existing = (
            resolve_pointer(original.root(), TARGET_POINTER),
            resolve_pointer(current.root(), TARGET_POINTER),
        );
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
        let candidate = if let Some(output) = projection::project(source.root(), limit)? {
            let encoded = bounded_json(&output.value, limit)?;
            let value = RawDocument::parse(encoded.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            let candidate = match existing {
                (None, None) => render_at(
                    current.root(),
                    &[LocatedEdit {
                        target: TARGET_SEGMENTS,
                        value: value.root(),
                    }],
                )
                .map_err(|_| Refusal::TargetConflict)?
                .ok_or(Refusal::OutputLimit)?,
                (Some(before), Some(now))
                    if before.same_value(now) && now.same_value(value.root()) =>
                {
                    staged.into()
                }
                _ => return Err(Refusal::TargetConflict),
            };
            let native =
                RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            if !plan.validate(&native).structure_valid() {
                return Err(Refusal::TargetInvalid);
            }
            result.roots.push(RecordPair {
                source: SOURCE_POINTER.into(),
                target: TARGET_POINTER.into(),
            });
            result.fields = output.fields;
            result.unconverted_source_paths = output.unconverted;
            if output.value["flags"].as_array().is_some_and(Vec::is_empty) {
                result.empty_collections.push("/dce_rpc/flags".into());
            }
            candidate
        } else {
            if !matches!(existing, (None, None)) {
                return Err(Refusal::TargetWithoutSource);
            }
            result.absent.push(SOURCE_POINTER.into());
            staged.into()
        };
        result.candidate_sha256 = hash(candidate.as_bytes());
        result.candidate = candidate;
        Ok(result)
    }
}
