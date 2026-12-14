//! Public conversion adapter for the guarded Config State Device projection.

use super::super::{
    FreshRecordPreconditions, Refusal, anchored_records::FreshLinkedRecordResult,
    config_state_device::DevicePlan, hash, invalid,
};
use crate::{
    Error,
    conversion::anchored_records::RecordPair,
    raw_document::{Kind, Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) const SOURCE: &str = "device";
pub(crate) const OBSERVATION: &str = "ecspect.target.host_observation";
pub(crate) const EVENT_LINK: &str = "ecspect.target.event.host_observation_ref";
pub(crate) const DECLARATION_KEY: &str = "reported_config_state_device";
const EVENT_POINTER: &str = "/ecspect/target/event/host_observation_ref";
const GROUP_ROLE: [&str; 2] = ["reported_device_group", "reported_device_pool"];
const OWNER_LOCATIONS: [(&str, &str); 7] = [
    ("device", "/device"),
    ("host", "/host"),
    ("cloud", "/cloud"),
    ("entity.target", "/entity/target"),
    ("group", "/group"),
    (OBSERVATION, "/ecspect/target/host_observation"),
    (EVENT_LINK, EVENT_POINTER),
];
pub(crate) const IDENTITY: [&str; 7] = [
    "uid",
    "hostname",
    "name",
    "ip",
    "instance_uid",
    "interface_uid",
    "interface_name",
];
const OPTIONAL: [&str; 4] = ["type", "imei", "groups", "pool"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declaration {
    native_types: Vec<Value>,
    attachments: Value,
    pub(super) hardware: Option<Value>,
}

impl Declaration {
    pub(super) fn from_value(value: &Value) -> Result<Self, Error> {
        let declaration: Self = serde_json::from_value(value.clone())?;
        let rows = declaration
            .attachments
            .as_array()
            .ok_or_else(|| invalid("expected Device attachments"))?;
        let [groups, pool] = rows.as_slice() else {
            return Err(invalid(
                "expected both the Device Group list and Pool singleton",
            ));
        };
        for (row, member, slot, role, array, binding) in [
            (
                groups,
                "groups",
                "reported_group_refs",
                GROUP_ROLE[0],
                true,
                "reported_device_group_owner",
            ),
            (
                pool,
                "pool",
                "reported_pool_ref",
                GROUP_ROLE[1],
                false,
                "reported_device_pool_owner",
            ),
        ] {
            let inline = &row["inline_reference"];
            if row["source"] != member
                || row["source_record"] != "group"
                || row["source_array"] != array
                || row["target_collection"] != "group"
                || row["binding"] != binding
                || row["scope"] != serde_json::json!(["ecspect.context.role", role])
                || inline["source"] != format!("{OBSERVATION}.{slot}")
                || inline["target_backlink"] != "ecspect.context.host_observation_ref"
                || inline["replay_original_list"] != array
                || inline["replay_original_scalar"] != !array
            {
                return Err(invalid(
                    "Device Group or Pool binding changed role, owner or cardinality",
                ));
            }
        }
        Ok(declaration)
    }
}

pub(super) fn target_paths() -> Vec<String> {
    OWNER_LOCATIONS
        .iter()
        .map(|(name, _)| (*name).into())
        .collect()
}

pub(super) fn descriptions(
    reference: &Value,
    class: &str,
    hardware: Option<&Value>,
) -> Result<BTreeMap<String, String>, Error> {
    let mut fields = BTreeMap::new();
    let mut child_descriptions = BTreeMap::new();
    let mut insert = |path, attribute: &Value| -> Result<(), Error> {
        let description = attribute["description"]
            .as_str()
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| invalid("missing pinned Device correspondence description"))?;
        fields.insert(path, description.into());
        Ok(())
    };
    insert(
        SOURCE.into(),
        &reference["classes"][class]["attributes"][SOURCE],
    )?;
    let device = &reference["objects"][SOURCE]["attributes"];
    for key in IDENTITY.into_iter().chain(OPTIONAL).chain(["type_id"]) {
        insert(format!("{SOURCE}.{key}"), &device[key])?;
    }
    if let Some(value) = hardware {
        let rules: super::super::config_state_device::hardware::Rules =
            serde_json::from_value(value.clone())?;
        super::super::anchored_records::hardware_child_plans::HardwareChildPlans::describe(
            &rules.children,
            reference,
            &mut child_descriptions,
        )?;
        if rules.processor_carriers {
            for child in &rules.children {
                if !child.scalar {
                    for key in ["model", "vendor_name"] {
                        insert(
                            format!("{SOURCE}.hw_info.{}.{key}", child.source_collection),
                            &reference["objects"][&child.source_record]["attributes"][key],
                        )?;
                    }
                }
            }
        }
        for key in rules
            .members()
            .chain(rules.uuid_reference.then_some("uuid"))
        {
            insert(
                format!("{SOURCE}.hw_info.{key}"),
                &reference["objects"]["device_hw_info"]["attributes"][key],
            )?;
        }
    }
    let group = reference["objects"]["group"]["attributes"]
        .as_object()
        .ok_or_else(|| invalid("missing the pinned Device Group value contract"))?;
    for relation in ["groups", "pool"] {
        for (key, attribute) in group {
            insert(format!("{SOURCE}.{relation}.{key}"), attribute)?;
        }
    }
    fields.extend(child_descriptions);
    Ok(fields)
}

pub(in crate::conversion) struct Prepared(Vec<DevicePlan>);

impl Prepared {
    pub(super) fn compile(
        declaration: Declaration,
        reference: &Value,
        class: &str,
        routes: &[ValidationPlan],
    ) -> Result<Self, Error> {
        if class != "config_state" {
            return Err(invalid(
                "reported Device construction requires Config State",
            ));
        }
        let source_codes = &reference["objects"][SOURCE]["attributes"]["type_id"]["enum"];
        for (index, target) in declaration.native_types.iter().enumerate() {
            let code = (index + 1).to_string();
            if source_codes[code]["caption"]
                .as_str()
                .is_none_or(|caption| target != &caption.to_ascii_lowercase().replace(' ', "_"))
            {
                return Err(invalid(
                    "reported Device types must follow the pinned source code order",
                ));
            }
        }
        routes
            .iter()
            .map(|plan| {
                plan.check_inline_record_construction(
                    "event_host_observation",
                    EVENT_LINK,
                    OBSERVATION,
                    false,
                )?;
                for (path, value) in declaration
                    .native_types
                    .iter()
                    .map(|value| ("host.type", value))
                {
                    let bytes = serde_json::to_vec(value)?;
                    let value = RawDocument::parse(&bytes)?;
                    if !plan.covers_native_field(path)
                        || !plan.admits_projection_scalar(path, value.root())
                    {
                        return Err(invalid(
                            "Config State route does not admit a Device type value",
                        ));
                    }
                }
                DevicePlan::compile(
                    reference,
                    &declaration.native_types,
                    &declaration.attachments,
                    declaration.hardware.as_ref(),
                    plan,
                )
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub(super) fn project(
        &self,
        route: (usize, &ValidationPlan),
        (source, context): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        let plan = self.0.get(route.0).ok_or(Refusal::Association)?;
        if source.len().max(context.len()).max(staged.len()) > Limits::default().max_bytes {
            return Err(Refusal::OutputLimit);
        }
        let source_sha256 = hash(source);
        let context_sha256 = hash(context);
        if proof.source_sha256 != source_sha256 || proof.context_sha256 != context_sha256 {
            return Err(Refusal::Association);
        }
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        for (_, pointer) in OWNER_LOCATIONS {
            match (
                resolve_pointer(original.root(), pointer),
                resolve_pointer(staged.root(), pointer),
            ) {
                (Some(a), Some(b)) if a.same_value(b) => {}
                (None, None) => {}
                _ => return Err(Refusal::TargetConflict),
            }
        }
        let result = plan.project(&input, &staged, route.1)?;
        let device = input.root().get(SOURCE).ok_or(Refusal::SourceValue)?;
        let output =
            RawDocument::parse(result.candidate.as_bytes()).map_err(|_| Refusal::Representation)?;
        let observation = resolve_pointer(output.root(), EVENT_POINTER)
            .and_then(RawNode::string)
            .ok_or(Refusal::TargetInvalid)?
            .to_owned();
        let mut context_relocations = Vec::new();
        for pool in ["group", "device"] {
            if let Some(row) = original
                .root()
                .get(pool)
                .filter(|row| row.kind() == Kind::Object)
                && output
                    .root()
                    .get(pool)
                    .is_some_and(|value| value.kind() == Kind::Array)
            {
                let destination = format!("/{pool}/0");
                let relocated =
                    resolve_pointer(output.root(), &destination).ok_or(Refusal::TargetInvalid)?;
                if !row.same_value(relocated) {
                    return Err(Refusal::TargetConflict);
                }
                context_relocations.push(RecordPair {
                    source: format!("/{pool}"),
                    target: destination,
                });
            }
        }
        Ok(FreshLinkedRecordResult {
            candidate_sha256: hash(result.candidate.as_bytes()),
            candidate: result.candidate,
            source_sha256,
            context_sha256,
            roots: vec![RecordPair {
                source: "/device".into(),
                target: observation,
            }],
            fields: result.fields,
            references: vec![RecordPair {
                source: "/device".into(),
                target: EVENT_POINTER.into(),
            }],
            source_advisories: Vec::new(),
            context_relocations,
            unconverted_source_paths: result.unconverted,
            absent: OPTIONAL
                .into_iter()
                .filter(|key| device.get(key).is_none())
                .map(|key| format!("/device/{key}"))
                .collect(),
            empty_collections: device
                .get("groups")
                .and_then(RawNode::items)
                .filter(|members| members.len() == 0)
                .map(|_| "/device/groups".into())
                .into_iter()
                .collect(),
        })
    }
}
