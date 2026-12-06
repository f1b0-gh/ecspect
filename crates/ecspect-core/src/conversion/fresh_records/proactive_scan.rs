//! Construct the reported scan's identity and trigger in one guarded projection.
use super::super::{
    Error, FreshRecordPreconditions, Refusal, SourceObjectSelector, enumeration, hash, invalid,
    source_presence, uid_pair,
};
use crate::{
    conversion::anchored_records::{FreshLinkedRecordResult, RecordPair},
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{LocatedEdit, Segment, render_at_and_append_objects_wrapping_scalars},
    },
    raw_document::{Kind, RawDocument, RawNode},
    validation::{LinkedRecordValue, ValidationPlan},
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub(crate) const ROOT: &str = "scan";
pub(crate) const IDENTITY: &str = "entity";
pub(crate) const REMEDIATION_OWNER: &str = "entity.target";
pub(crate) const REMEDIATION_ROLE: &str = "proactive_scan";
pub(crate) const ROLE_FIELD: &str = "ecspect.context.role";
pub(crate) const NATIVE_REF: &str = "ecspect.target.scan.native_ref";
pub(crate) const REMEDIATION_BINDING: &str = "remediation_proactive_scan";
pub(crate) const TRIGGER: &str = "ecspect.target.scan";
pub(crate) const LAYOUT: &str = "ecspect.target.scan.identity_layout";
pub(crate) const CLASSIFICATION: &str = "event.ecspect.source_schema.classification.schema_class";
pub(crate) const KIND: &str = "ecspect.target.scan.trigger_type";
pub(crate) const CODE: &str = "ecspect.target.scan.trigger_type_unmapped_code";
pub(crate) const LABEL: &str = "ecspect.target.scan.trigger_type_label";
pub(crate) const UID: &str = "entity.id";
pub(crate) const NAME: &str = "entity.name";
pub(crate) const KNOWN: [(u64, &str); 7] = [
    (1, "manual"),
    (2, "scheduled"),
    (3, "content_update"),
    (4, "quarantined_items"),
    (5, "attached_media"),
    (6, "user_logon"),
    (7, "early_launch_antimalware"),
];
const CLASS: &str = "scan_activity";
const FALLBACK: &str = "records/scan_source_roots";
const MAX_BYTES: usize = 1024 * 1024;
const REFERENCE_POINTER: &str = "/ecspect/target/scan/native_ref";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    Primary,
    Remediation,
}

impl Placement {
    pub(crate) fn owner(self) -> &'static str {
        match self {
            Self::Primary => IDENTITY,
            Self::Remediation => REMEDIATION_OWNER,
        }
    }

    fn class_and_requirement(self, class: &str) -> Option<&'static str> {
        match self {
            Self::Primary if class == CLASS => Some("required"),
            Self::Remediation
                if matches!(
                    class,
                    "remediation_activity"
                        | "file_remediation_activity"
                        | "network_remediation_activity"
                        | "process_remediation_activity"
                ) =>
            {
                Some("optional")
            }
            _ => None,
        }
    }
}

pub(in crate::conversion) struct Prepared {
    placement: Placement,
    selector: SourceObjectSelector,
    presence: source_presence::Plan,
    trigger: enumeration::Prepared,
}

pub(super) fn descriptions(
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    std::iter::once((
        ROOT.into(),
        &reference["classes"][class]["attributes"][ROOT],
    ))
    .chain(
        ["uid", "uid_numeric", "name", "type_id", "type"]
            .into_iter()
            .map(|member| {
                (
                    format!("{ROOT}.{member}"),
                    &reference["objects"][ROOT]["attributes"][member],
                )
            }),
    )
    .map(|(path, field)| {
        let description = field["description"]
            .as_str()
            .filter(|text| !text.is_empty())
            .ok_or_else(|| invalid("missing pinned proactive scan description"))?;
        Ok((path, description.into()))
    })
    .collect()
}

fn fallback(plan: &ValidationPlan) -> bool {
    plan.sources().any(|source| source.id == FALLBACK)
}

fn remediation_position(
    original: RawNode<'_>,
    staged: RawNode<'_>,
) -> Result<(usize, bool), Refusal> {
    let path = ["entity", "target"];
    let old = observe(original, &path);
    let current = observe(staged, &path);
    match (old.observation.state, current.observation.state) {
        (ObservationState::Absent, ObservationState::Absent) => Ok((0, false)),
        (ObservationState::Present, ObservationState::Present) => {
            let (Some(old), Some(current)) = (old.node, current.node) else {
                return Err(Refusal::TargetConflict);
            };
            if !old.same_value(current) {
                return Err(Refusal::TargetConflict);
            }
            let owns_scan = |value: RawNode<'_>| {
                observe(value, &["ecspect", "context", "role"])
                    .node
                    .and_then(|node| node.string())
                    == Some(REMEDIATION_ROLE)
            };
            match old.kind() {
                Kind::Object if !owns_scan(old) => Ok((1, true)),
                Kind::Array => {
                    let mut items = old.items().ok_or(Refusal::ContextShape)?;
                    let count = items.len();
                    if count >= 4096 {
                        return Err(Refusal::OutputLimit);
                    }
                    if items.any(owns_scan) {
                        return Err(Refusal::TargetConflict);
                    }
                    Ok((count, false))
                }
                Kind::Object => Err(Refusal::TargetConflict),
                _ => Err(Refusal::ContextShape),
            }
        }
        _ => Err(Refusal::TargetConflict),
    }
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
        placement: Placement,
    ) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(reference, class, &[ROOT])?;
        let object = &reference["objects"][ROOT];
        let attributes = object["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing proactive scan attributes"))?;
        let requirement = placement.class_and_requirement(class).ok_or_else(|| {
            invalid("the proactive scan placement is unavailable for this source class")
        })?;
        if reference["classes"][class]["attributes"][ROOT]["requirement"] != requirement
            || !selector.is_singleton()
            || selector.object_type() != ROOT
            || object["constraints"] != json!({"at_least_one":["name","uid"]})
            || !uid_pair::pair_attributes(&object["attributes"])
            || attributes["name"]["type"] != "string_t"
            || attributes["name"]["is_array"] == true
            || attributes["type_id"]["requirement"] != "required"
        {
            return Err(invalid(
                "proactive scan source ownership or required fields changed",
            ));
        }
        let trigger = enumeration::Prepared::compile_pair(
            attributes,
            "type_id",
            "type",
            KNOWN.iter().map(|(code, _)| *code).chain([0, 99]).collect(),
            true,
        )?;
        for plan in plans {
            let remediation = placement == Placement::Remediation;
            let owner = placement.owner();
            let target = plan.object_selector(owner)?;
            let related_scope = [(ROLE_FIELD, Some(REMEDIATION_ROLE))];
            let scope: &[(&str, Option<&str>)] = if remediation { &related_scope } else { &[] };
            let targets_admitted = if remediation {
                plan.sources().any(|source| {
                    matches!(
                        source.id.as_str(),
                        "events/response/remediation" | "records/unclassified"
                    )
                }) && target.admits_root_array()
                    && plan.singleton_scalar(NATIVE_REF, true)
                    && ["id", "name"].into_iter().all(|field| {
                        plan.linked_record_value(owner, field, scope, LinkedRecordValue::Text)
                    })
            } else {
                plan.sources()
                    .any(|source| matches!(source.id.as_str(), FALLBACK | "events/findings/scan"))
                    && target.is_singleton()
                    && [UID, NAME, LAYOUT]
                        .into_iter()
                        .all(|path| plan.singleton_scalar(path, true))
            };
            if !targets_admitted
                || !plan.linked_record_value(
                    owner,
                    "raw.uid_numeric",
                    scope,
                    LinkedRecordValue::RawLong,
                )
                || ![KIND, LABEL]
                    .into_iter()
                    .all(|path| plan.singleton_scalar(path, true))
                || !plan.singleton_scalar(CODE, false)
            {
                return Err(invalid(
                    "proactive scan target identity and trigger must be admitted",
                ));
            }
            if remediation {
                plan.check_inline_record_construction(
                    REMEDIATION_BINDING,
                    NATIVE_REF,
                    owner,
                    false,
                )?;
            }
            if !remediation && fallback(plan) {
                let classification = RawDocument::parse(br#""scan_activity""#)?;
                if !plan.linked_record_value(
                    "",
                    CLASSIFICATION,
                    &[(LAYOUT, Some("reported"))],
                    LinkedRecordValue::Constant(classification.root()),
                ) {
                    return Err(invalid(
                        "proactive scan source class must be admitted in the reported variant",
                    ));
                }
            }
            for (path, value) in KNOWN
                .into_iter()
                .map(|(_, value)| (KIND, json!(value)))
                .chain([(CODE, json!(0)), (CODE, json!(99))])
                .chain((!remediation).then(|| (LAYOUT, json!("reported"))))
                .chain((!remediation && fallback(plan)).then(|| (CLASSIFICATION, json!(CLASS))))
            {
                let bytes = serde_json::to_vec(&value)?;
                if !plan.admits_projection_scalar(path, RawDocument::parse(&bytes)?.root()) {
                    return Err(invalid(
                        "proactive scan target must admit every pinned trigger value",
                    ));
                }
            }
        }
        Ok(Self {
            placement,
            selector,
            trigger,
            presence: source_presence::Plan::compile_with_record_domains(reference, ROOT)?,
        })
    }

    pub(super) fn project(
        &self,
        (source, context): (&[u8], &[u8]),
        staged_text: &str,
        proof: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        if source.len().max(context.len()).max(staged_text.len()) > MAX_BYTES {
            return Err(Refusal::OutputLimit);
        }
        if proof.source_sha256 != hash(source) || proof.context_sha256 != hash(context) {
            return Err(Refusal::Association);
        }
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged =
            RawDocument::parse(staged_text.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        let selected = self
            .selector
            .select(&input)
            .map_err(|_| Refusal::SourceValue)?;
        let remediation = self.placement == Placement::Remediation;
        let occurrence = match selected.occurrences.as_slice() {
            [occurrence] => occurrence,
            [] if remediation && input.root().get(ROOT).is_none() => {
                if !native.validate(&original).structure_valid()
                    || !native.validate(&staged).structure_valid()
                {
                    return Err(Refusal::ContextShape);
                }
                return Ok(FreshLinkedRecordResult {
                    source_sha256: proof.source_sha256.clone(),
                    context_sha256: proof.context_sha256.clone(),
                    candidate_sha256: hash(staged_text.as_bytes()),
                    candidate: staged_text.into(),
                    roots: Vec::new(),
                    fields: Vec::new(),
                    references: Vec::new(),
                    source_advisories: Vec::new(),
                    context_relocations: Vec::new(),
                    unconverted_source_paths: Vec::new(),
                    absent: vec!["/scan".into()],
                    empty_collections: Vec::new(),
                });
            }
            _ => return Err(Refusal::SourceValue),
        };
        let scan = occurrence.value;
        self.presence
            .validate(scan)
            .map_err(|_| Refusal::SourceValue)?;
        let [uid, numeric] = uid_pair::checked_values(scan, false, false)?;
        let name = scan
            .get("name")
            .map(|v| v.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        let label = scan
            .get("type")
            .map(|v| v.string().ok_or(Refusal::SourceValue))
            .transpose()?;
        let code = scan
            .get("type_id")
            .and_then(|v| v.number())
            .and_then(|v| v.as_u64())
            .ok_or(Refusal::SourceValue)?;
        self.trigger.check_pair(Some(code), label)?;
        let fallback = !remediation && fallback(native);
        let identity_path = ["entity"];
        let trigger_path = ["ecspect", "target", "scan"];
        let classification_path = [
            "event",
            "ecspect",
            "source_schema",
            "classification",
            "schema_class",
        ];
        for document in [&original, &staged] {
            if observe(document.root(), &trigger_path).observation.state != ObservationState::Absent
                || (!remediation
                    && observe(document.root(), &identity_path).observation.state
                        != ObservationState::Absent)
            {
                return Err(Refusal::TargetConflict);
            }
        }
        let add_classification = if fallback {
            let original_value = observe(original.root(), &classification_path);
            let staged_value = observe(staged.root(), &classification_path);
            match (
                original_value.observation.state,
                staged_value.observation.state,
            ) {
                (ObservationState::Absent, ObservationState::Absent) => true,
                (ObservationState::Present, ObservationState::Present)
                    if [original_value.node, staged_value.node]
                        .into_iter()
                        .all(|node| node.and_then(|node| node.string()) == Some(CLASS)) =>
                {
                    false
                }
                _ => return Err(Refusal::TargetConflict),
            }
        } else {
            false
        };
        if native
            .validate_fresh_context(&original, (!remediation).then_some(IDENTITY))
            .diagnostics
            .iter()
            .any(|problem| {
                let issue = &problem.diagnostic;
                !((!remediation && issue.code == "required" && issue.path == "/entity")
                    || (fallback
                        && issue.code == "variant"
                        && issue.path == "/ecspect/target/scan/identity_layout"))
            })
        {
            return Err(Refusal::ContextShape);
        }
        let mut entity = Map::new();
        if let Some(value) = uid.and_then(|v| v.string()) {
            entity.insert("id".into(), json!(value));
        }
        if let Some(value) = numeric.and_then(|v| v.number()).and_then(|v| v.as_i64()) {
            entity.insert("raw".into(), json!({"uid_numeric":value}));
        }
        if let Some(value) = name {
            entity.insert("name".into(), json!(value));
        }
        let (target_pointer, wrapped) = if remediation {
            let (index, wrapped) = remediation_position(original.root(), staged.root())?;
            entity.insert(
                "ecspect".into(),
                json!({"context":{"role":REMEDIATION_ROLE}}),
            );
            (format!("/entity/target/{index}"), wrapped)
        } else {
            ("/entity".into(), false)
        };
        let mut trigger = if remediation {
            Map::from_iter([("native_ref".into(), json!(target_pointer))])
        } else {
            Map::from_iter([("identity_layout".into(), json!("reported"))])
        };
        let kind = KNOWN
            .into_iter()
            .find_map(|(id, value)| (id == code).then_some(value));
        if let Some(kind) = kind {
            trigger.insert("trigger_type".into(), json!(kind));
        } else {
            trigger.insert("trigger_type_unmapped_code".into(), json!(code));
        }
        if let Some(label) = label {
            trigger.insert("trigger_type_label".into(), json!(label));
        }
        let bytes = serde_json::to_vec(&json!({"entity":entity,"trigger":trigger,"class":CLASS}))
            .map_err(|_| Refusal::Representation)?;
        let patch = RawDocument::parse(&bytes).map_err(|_| Refusal::Representation)?;
        let mut edits = Vec::new();
        let mut appends = Vec::new();
        let identity = identity_path.map(Segment::Key);
        let pool = ["entity", "target"].map(Segment::Key);
        let trigger = trigger_path.map(Segment::Key);
        let classification = classification_path.map(Segment::Key);
        let entity = patch.root().get("entity").ok_or(Refusal::Representation)?;
        if remediation {
            appends.push(LocatedEdit {
                value: entity,
                target: &pool,
            });
        } else {
            edits.push(LocatedEdit {
                value: entity,
                target: &identity,
            });
        }
        for (name, target) in std::iter::once(("trigger", &trigger[..]))
            .chain(add_classification.then_some(("class", &classification[..])))
        {
            edits.push(LocatedEdit {
                value: patch.root().get(name).ok_or(Refusal::Representation)?,
                target,
            });
        }
        let scalar_pool = [&pool[..]];
        let candidate = render_at_and_append_objects_wrapping_scalars(
            staged.root(),
            &edits,
            &appends,
            if wrapped { &scalar_pool } else { &[] },
        )
        .map_err(|_| Refusal::Representation)?
        .filter(|candidate| candidate.len() <= MAX_BYTES)
        .ok_or(Refusal::OutputLimit)?;
        let candidate_document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&candidate_document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        let mut references = Vec::new();
        if remediation {
            native
                .verify_constructed_inline_links(
                    REMEDIATION_BINDING,
                    &[(REFERENCE_POINTER, target_pointer.as_str())],
                    &candidate_document,
                )
                .map_err(|_| Refusal::Association)?;
            references.push(RecordPair {
                source: REFERENCE_POINTER.into(),
                target: target_pointer.clone(),
            });
        }
        let fields = [
            ("uid", format!("{target_pointer}/id")),
            ("uid_numeric", format!("{target_pointer}/raw/uid_numeric")),
            ("name", format!("{target_pointer}/name")),
            (
                "type_id",
                format!(
                    "/{}",
                    if kind.is_some() { KIND } else { CODE }.replace('.', "/")
                ),
            ),
            ("type", "/ecspect/target/scan/trigger_type_label".into()),
        ];
        let report_fields = fields
            .iter()
            .filter(|(name, _)| scan.get(name).is_some())
            .map(|(name, path)| RecordPair {
                source: format!("/scan/{name}"),
                target: path.clone(),
            })
            .collect();
        let mut remaining = MAX_BYTES;
        let mut unconverted = Vec::new();
        for (name, _) in scan.members().ok_or(Refusal::SourceValue)? {
            if !fields.iter().any(|(field, _)| name == *field) {
                let pointer = format!("/scan/{}", name.replace('~', "~0").replace('/', "~1"));
                remaining = remaining
                    .checked_sub(pointer.len() + 32)
                    .ok_or(Refusal::OutputLimit)?;
                unconverted.push(pointer);
            }
        }
        unconverted.sort_unstable();
        Ok(FreshLinkedRecordResult {
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            roots: vec![RecordPair {
                source: "/scan".into(),
                target: target_pointer,
            }],
            fields: report_fields,
            references,
            source_advisories: Vec::new(),
            context_relocations: wrapped
                .then(|| RecordPair {
                    source: "/entity/target".into(),
                    target: "/entity/target/0".into(),
                })
                .into_iter()
                .collect(),
            unconverted_source_paths: unconverted,
            absent: Vec::new(),
            empty_collections: Vec::new(),
        })
    }
}
