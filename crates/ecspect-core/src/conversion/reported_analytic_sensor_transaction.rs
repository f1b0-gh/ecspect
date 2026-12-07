//! Validate and publish the ordered sensor observations of one reported analytic.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::FreshLinkedRecordResult, hash, invalid,
};
use crate::{
    raw_document::{Kind, Limits, RawDocument},
    validation::ValidationPlan,
};
use serde_json::{Value, json};

#[path = "reported_analytic_sensor_allocation.rs"]
mod allocation;

pub(in crate::conversion) const SOURCE: &str = "analytic.sensor_info_list";
pub(in crate::conversion) const POOL: &str = "ecspect.target.analytic_sensor";
pub(in crate::conversion) const REFERENCES: &str = "rule.ecspect.analytic.sensor_refs";
const CLASS: &str = "security_finding";
const KEY: &str = "reported_analytic_sensor";

pub(in crate::conversion) fn contract(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || value["source_path"] != json!(["analytic", "sensor_info_list"])
        || value["owner"]
            != json!({
                "root":"rule","classified":"finding_analytic","reserved":"generating_analytic",
                "identity":{"uid":"id","name":"name"},
                "numeric_identity":{"layout":"producer_numeric","uid":"/id/0","uid_numeric":"/id/1"},
                "sensor_field":"ecspect.analytic.sensor_refs",
                "sensor_binding":"analytic_sensor_occurrences","collection":POOL,
                "backlink":"analytic_ref","backlink_binding":"analytic_sensor_owner",
            })
    {
        return Err(invalid("Unexpected reported analytic sensor ownership"));
    }
    Ok(Some(value))
}

pub(in crate::conversion) struct Prepared(allocation::Prepared);

impl Prepared {
    pub(in crate::conversion) fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let analytic = SourceObjectSelector::from_reference(reference, class, &["analytic"])?;
        let list = SourceObjectSelector::from_reference(
            reference,
            class,
            &["analytic", "sensor_info_list"],
        )?;
        if class != CLASS
            || plans.is_empty()
            || analytic.object_type() != "analytic"
            || !analytic.is_singleton()
            || list.object_type() != "sensor_info"
            || list.is_singleton()
        {
            return Err(invalid(
                "Unexpected Finding analytic and sensor source shapes",
            ));
        }
        for plan in plans {
            plan.check_reference_binding("analytic_sensor_occurrences", REFERENCES, POOL, None)?;
            plan.check_reference_binding(
                "analytic_sensor_owner",
                "ecspect.target.analytic_sensor.analytic_ref",
                "rule",
                None,
            )?;
            if !plan.object_selector(POOL)?.is_array_leaf() {
                return Err(invalid("Analytic sensor target must be an object array"));
            }
        }
        Ok(Self(allocation::Prepared::compile(
            &declaration["reported"],
            &reference["objects"]["sensor_info"]["attributes"],
        )?))
    }

    pub(in crate::conversion) fn project(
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
        if ![&original, &current]
            .into_iter()
            .all(|record| plan.validate(record).structure_valid())
        {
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
        let candidate = match source.root().get("analytic") {
            None => {
                result.absent.push("/analytic".into());
                staged.into()
            }
            Some(analytic) if analytic.kind() != Kind::Object => return Err(Refusal::SourceValue),
            Some(analytic) if analytic.get("sensor_info_list").is_none() => {
                result.absent.push("/analytic/sensor_info_list".into());
                staged.into()
            }
            Some(analytic) => {
                let role = if plan
                    .sources()
                    .any(|source| source.id == "records/unclassified")
                {
                    "generating_analytic"
                } else {
                    "finding_analytic"
                };
                let output = allocation::allocate(
                    &self.0,
                    analytic,
                    (original.root(), current.root()),
                    role,
                )?;
                let native = RawDocument::parse(output.candidate.as_bytes())
                    .map_err(|_| Refusal::OutputLimit)?;
                if !plan.validate(&native).structure_valid() {
                    return Err(Refusal::TargetInvalid);
                }
                result.roots = output.roots;
                result.fields = output.fields;
                result.references = output.references;
                result.unconverted_source_paths = output.unconverted;
                if output.empty {
                    result
                        .empty_collections
                        .push("/analytic/sensor_info_list".into());
                }
                output.candidate
            }
        };
        result.candidate_sha256 = hash(candidate.as_bytes());
        result.candidate = candidate;
        Ok(result)
    }
}
