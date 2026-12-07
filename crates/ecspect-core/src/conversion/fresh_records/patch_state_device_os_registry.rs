//! Register the observed Device OS projection and its admitted source paths.
use super::{
    Error, FreshRecordGroup, FreshRecordPreconditions, Refusal, ValidationPlan,
    anchored_records::{RecordPair, fresh::FreshLinkedRecordResult},
    hash, invalid,
    patch_state_device_os::{ServicePackVersion, SourcePlan},
    patch_state_device_os_write::{TypePlan, write},
};
use crate::{
    raw_document::RawDocument, reported_device_owner::match_patch_state,
    validation::resolve_pointer,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) const KEY: &str = "reported_patch_state_device_os";
pub(crate) const EVENT_LINK: &str = "ecspect.target.event.host_observation_ref";
pub(crate) const OBSERVATION: &str = "ecspect.target.host_observation";
pub(crate) const SOURCE_OS: &str = "device.os";
const OS_FIELDS: [&str; 6] = ["name", "type_id", "type", "version", "sp_name", "sp_ver"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declaration {
    pub(crate) os_types: Value,
}

pub(crate) fn declaration(group: &FreshRecordGroup) -> Result<Option<Declaration>, Error> {
    let Some(value) = group.records.get(KEY) else {
        return Ok(None);
    };
    if group.id != "observed_device_os"
        || group
            .records
            .as_object()
            .is_none_or(|fields| fields.len() != 1)
    {
        return Err(invalid(
            "Patch State Device OS requires its own projection group",
        ));
    }
    Ok(Some(serde_json::from_value(value.clone())?))
}

pub(super) fn descriptions(
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    if class != "patch_state" {
        return Err(invalid("observed Device OS requires Patch State"));
    }
    let describe = |attribute: &Value| {
        attribute["description"]
            .as_str()
            .map(str::to_owned)
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| invalid("Patch State Device OS source description missing"))
    };
    let mut descriptions = BTreeMap::from([(
        SOURCE_OS.to_owned(),
        describe(&reference["objects"]["device"]["attributes"]["os"])?,
    )]);
    for field in OS_FIELDS {
        descriptions.insert(
            format!("{SOURCE_OS}.{field}"),
            describe(&reference["objects"]["os"]["attributes"][field])?,
        );
    }
    Ok(descriptions)
}

pub(in crate::conversion) struct Prepared {
    source: SourcePlan,
    types: TypePlan,
}

impl Prepared {
    pub(super) fn compile(
        declaration: Declaration,
        reference: &Value,
        class: &str,
        routes: &[ValidationPlan],
    ) -> Result<Self, Error> {
        if class != "patch_state" {
            return Err(invalid("observed Device OS requires Patch State"));
        }
        for route in routes {
            route.check_inline_record_construction(
                "event_host_observation",
                EVENT_LINK,
                OBSERVATION,
                false,
            )?;
            if ![
                "name_ref",
                "version_ref",
                "family_ref",
                "service_pack",
                "service_pack_version",
                "service_pack_version_decimal",
                "unmapped_type_code",
                "specialization",
                "type_label",
            ]
            .into_iter()
            .all(|field| route.covers_native_field(&format!("{OBSERVATION}.os.{field}")))
            {
                return Err(invalid(
                    "Patch State route does not admit observed Device OS facts",
                ));
            }
        }
        Ok(Self {
            source: SourcePlan::compile(reference)?,
            types: TypePlan::compile(declaration.os_types, reference)?,
        })
    }

    pub(super) fn project(
        &self,
        (source, context): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        target: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        let source_sha256 = hash(source);
        let context_sha256 = hash(context);
        if proof.source_sha256 != source_sha256 || proof.context_sha256 != context_sha256 {
            return Err(Refusal::Association);
        }
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        let facts = self.source.read(input.root())?;
        let owner = match_patch_state(&original, facts.device).map_err(|_| Refusal::Association)?;
        let observed =
            match_patch_state(&staged, facts.device).map_err(|_| Refusal::Association)?;
        if owner.host != observed.host || owner.observation != observed.observation {
            return Err(Refusal::TargetConflict);
        }
        for path in [owner.host, owner.observation] {
            let before = resolve_pointer(original.root(), path).ok_or(Refusal::Association)?;
            let after = resolve_pointer(staged.root(), path).ok_or(Refusal::Association)?;
            if !before.same_value(after) {
                return Err(Refusal::TargetConflict);
            }
        }
        let os = facts.device.get("os").ok_or(Refusal::SourceValue)?;
        let pair = |field: &str, target: String| RecordPair {
            source: format!("/device/os/{field}"),
            target,
        };
        let native_os = format!("{}/os", owner.host);
        let observed_os = format!("{}/os", owner.observation);
        let mut fields = vec![
            pair("name", format!("{native_os}/name")),
            pair(
                "type_id",
                if matches!(facts.type_id, 0 | 99) {
                    format!("{observed_os}/unmapped_type_code")
                } else {
                    format!("{native_os}/type")
                },
            ),
        ];
        let mut references = vec![pair("name", format!("{observed_os}/name_ref"))];
        if !matches!(facts.type_id, 0 | 99) {
            references.push(pair("type_id", format!("{observed_os}/family_ref")));
        }
        if self.types.specializes(facts.type_id) {
            fields.push(pair("type_id", format!("{observed_os}/specialization")));
        }
        if facts.version.is_some() {
            fields.push(pair("version", format!("{native_os}/version")));
            references.push(pair("version", format!("{observed_os}/version_ref")));
        }
        if facts.service_pack.is_some() {
            fields.push(pair("sp_name", format!("{observed_os}/service_pack")));
        }
        if let Some(version) = &facts.service_pack_version {
            let target = match version {
                ServicePackVersion::Long(_) => "service_pack_version",
                ServicePackVersion::Decimal(_) => "service_pack_version_decimal",
            };
            fields.push(pair("sp_ver", format!("{observed_os}/{target}")));
        }
        if os.get("type").is_some() {
            fields.push(pair("type", format!("{observed_os}/type_label")));
        }
        let unconverted_source_paths = [
            ("/device", facts.device, &["os"][..]),
            ("/device/os", os, &OS_FIELDS[..]),
        ]
        .into_iter()
        .flat_map(|(path, node, mapped)| {
            node.members()
                .into_iter()
                .flatten()
                .filter(move |(key, _)| !mapped.contains(key))
                .map(move |(key, _)| {
                    format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"))
                })
        })
        .collect();
        let absent = OS_FIELDS
            .into_iter()
            .filter(|field| os.get(field).is_none())
            .map(|field| format!("/device/os/{field}"))
            .collect();
        let candidate = write(facts, &self.types, &staged, target)?;
        Ok(FreshLinkedRecordResult {
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            source_sha256,
            context_sha256,
            roots: vec![RecordPair {
                source: "/device/os".into(),
                target: observed_os,
            }],
            fields,
            references,
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths,
            absent,
            empty_collections: Vec::new(),
        })
    }
}
