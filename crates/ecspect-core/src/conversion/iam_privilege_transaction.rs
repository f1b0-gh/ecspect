//! Validate the guarded IAM capability conversion at the public SDK boundary.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, SourceObjectSelector,
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    hash, iam_accessor_projection as accessors, iam_privilege_event, iam_privilege_values, invalid,
};
use crate::{
    raw_document::{Limits, RawDocument},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};

const KEY: &str = "reported_iam_privilege_info";
const CLASS: &str = "iam_analysis_finding";
const RESERVED: &str = "records/iam_privilege_unclassified";
const CONTEXT_CLASS: &str = "/event/ecspect/source_schema/classification/schema_class";
pub(super) const SOURCE: &str = "permission_analysis_results";
const PATH: [&str; 4] = [
    SOURCE,
    "service_privilege_analysis_list",
    "privilege_attack_info_list",
    "privilege_info_list",
];
const OBJECTS: [&str; 4] = [
    "permission_analysis_result",
    "service_privilege_analysis",
    "privilege_attack_info",
    "privilege_info",
];
const ANALYSIS: &str = "event.ecspect.permission_analysis";
const POOL: &str = "event.ecspect.analyzed_permissions";
const REFS: &str =
    "event.ecspect.permission_analysis.service_analysis.attack_capabilities.privilege_refs";
const CAPABILITIES: &str = "event.ecspect.permission_analysis.service_analysis.attack_capabilities";
const ATTACK: &str =
    "event.ecspect.permission_analysis.service_analysis.attack_capabilities.attack";
const ATTACK_PATH: [&str; 4] = [
    SOURCE,
    "service_privilege_analysis_list",
    "privilege_attack_info_list",
    "attack",
];
const TARGETS: [&str; 2] = [CAPABILITIES, POOL];

pub(super) fn paths(group: &FreshRecordGroup) -> (Vec<String>, Vec<String>) {
    let mut source = vec![SOURCE.into()];
    let mut targets = TARGETS.into_iter().map(String::from).collect::<Vec<_>>();
    if group.records[KEY]["accessors"] == true {
        source.push(accessors::SOURCE.into());
        targets.extend([accessors::TARGET.into(), accessors::POOL.into()]);
    }
    (source, targets)
}

pub(super) fn declared(group: &FreshRecordGroup) -> Result<Option<&Value>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != KEY
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
        || value.get("accessors").is_some_and(|flag| flag != true)
        || value["source_path"] != json!(PATH)
        || value["owner"]
            != json!({
                "analysis":ANALYSIS,"service_field":"service_analysis","capability_field":"attack_capabilities",
                "privilege_field":"privilege_refs","privilege_binding":"permission_capability_privileges","privilege_pool":POOL,
                "source_order":"preserved_within_each_capability","empty_collection":"explicit_empty_references",
            })
    {
        return Err(invalid("Unexpected IAM privilege ownership declaration"));
    }
    let identity = &value["analysis_identity"];
    if identity["source_results"] != SOURCE
        || identity["source_policy"]
            != json!({"field":"policy","witnesses":{"uid":"id","name":"name","uid_numeric":"raw.uid_numeric"}})
        || identity["source_grants"]
            != json!({
                "field":"granted_privileges","owning_refs":"grant_refs","compare":"ordered_exact_text",
                "requires_nonempty_without_policy":true,
            })
        || identity["native"]
            != json!({
                "result":ANALYSIS,"policy_link":"event.ecspect.permission_policy_link","policy_role":"iam_permission_policy",
                "result_reference":"permission_ref","policy_reference":"policy_ref","grant_binding":"permission_analysis_grants",
                "grant_pool":POOL,"grant_value_reference":"value_ref","selection":"unique_same_occurrence_original_and_staged",
            })
    {
        return Err(invalid("Unexpected IAM analysis identity declaration"));
    }
    Ok(Some(value))
}

pub(super) struct Prepared {
    privileges: iam_privilege_values::Prepared,
    accessors: bool,
}

impl Prepared {
    pub(super) fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        if class != CLASS || plans.is_empty() {
            return Err(invalid(
                "IAM privilege projection needs a registered IAM Finding route",
            ));
        }
        for (index, object) in OBJECTS.into_iter().enumerate() {
            let source = SourceObjectSelector::from_reference(reference, class, &PATH[..=index])?;
            if source.object_type() != object || source.is_singleton() {
                return Err(invalid("Unexpected IAM privilege source shape"));
            }
        }
        let attack = SourceObjectSelector::from_reference(reference, class, &ATTACK_PATH)?;
        let attribute = &reference["objects"]["privilege_attack_info"]["attributes"]["attack"];
        if attack.object_type() != "attack"
            || attribute["requirement"] != "required"
            || attribute["is_array"] == true
        {
            return Err(invalid("IAM capability requires its pinned scalar attack"));
        }
        let accessors = declaration["accessors"] == true;
        for plan in plans {
            if accessors {
                accessors::check(reference, class, plan)?;
            }
            if !plan.object_selector(ATTACK)?.is_scalar_leaf() {
                return Err(invalid(
                    "IAM capability attack requires a native scalar object",
                ));
            }
            plan.check_reference_binding("permission_capability_privileges", REFS, POOL, None)?;
            plan.check_reference_binding(
                "permission_analysis_grants",
                &format!("{ANALYSIS}.grant_refs"),
                POOL,
                None,
            )?;
        }
        Ok(Self {
            privileges: iam_privilege_values::Prepared::compile(declaration, reference)?,
            accessors,
        })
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
        if plan.sources().any(|source| source.id == RESERVED)
            && [&original, &current].into_iter().any(|record| {
                resolve_pointer(record.root(), CONTEXT_CLASS).and_then(|value| value.string())
                    != Some(CLASS)
            })
        {
            return Err(Refusal::SourceContextIdentity);
        }
        if ![&original, &current]
            .into_iter()
            .all(|record| plan.validate(record).structure_valid())
        {
            return Err(Refusal::ContextShape);
        }
        let output = iam_privilege_event::project(
            &self.privileges,
            source.root(),
            original.root(),
            current.root(),
        )?;
        let mut candidate = output.candidate.unwrap_or_else(|| staged.into());
        let accessor_projection = if self.accessors {
            let current =
                RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            accessors::project(source.root(), original.root(), current.root())?
        } else {
            accessors::Projection::default()
        };
        if let Some(accessor_candidate) = accessor_projection.candidate {
            candidate = accessor_candidate;
        }
        let checked = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !plan.validate(&checked).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        let mut result = FreshLinkedRecordResult {
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            roots: accessor_projection.roots,
            fields: accessor_projection.fields,
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: accessor_projection.unconverted,
            absent: Vec::new(),
            empty_collections: Vec::new(),
        };
        if self.accessors && source.root().get(accessors::SOURCE).is_none() {
            result.absent.push(format!("/{}", accessors::SOURCE));
        }
        if accessor_projection.empty {
            result
                .empty_collections
                .push(format!("/{}/accessors", accessors::SOURCE));
        }
        if output.present {
            result.unconverted_source_paths.push(format!("/{SOURCE}"));
        } else {
            result.absent.push(format!("/{SOURCE}"));
        }
        for ([analysis, service, capability], receipt) in output.capabilities {
            let prefix = format!(
                "/{SOURCE}/{analysis}/{}/{service}/{}/{capability}/{}",
                PATH[1], PATH[2], PATH[3]
            );
            if receipt.references.is_empty() {
                result.empty_collections.push(prefix.clone());
            }
            for (index, pointer) in receipt.references.into_iter().enumerate() {
                result.roots.push(RecordPair {
                    source: format!("{prefix}/{index}"),
                    target: pointer,
                });
            }
            let target = receipt.location;
            let source_attack = format!(
                "/{SOURCE}/{analysis}/{}/{service}/{}/{capability}/attack",
                PATH[1], PATH[2],
            );
            result.fields.push(RecordPair {
                source: source_attack.clone(),
                target: format!(
                    "/event/ecspect/permission_analysis/{}/service_analysis/{}/attack_capabilities/{}/attack",
                    target.analysis, target.service, target.capability,
                ),
            });
            result.unconverted_source_paths.extend(
                receipt
                    .attack_unconverted
                    .into_iter()
                    .map(|path| format!("{source_attack}{path}")),
            );
            result.references.push(RecordPair {source:prefix.clone(),target:format!(
                "/event/ecspect/permission_analysis/{}/service_analysis/{}/attack_capabilities/{}/privilege_refs",
                target.analysis,target.service,target.capability,
            )});
            result
                .unconverted_source_paths
                .extend(receipt.unconverted.into_iter().map(|(index, key)| {
                    let key = key.replace('~', "~0").replace('/', "~1");
                    format!("{prefix}/{index}/{key}")
                }));
        }
        Ok(result)
    }
}
