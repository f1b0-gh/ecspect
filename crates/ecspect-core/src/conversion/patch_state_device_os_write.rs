//! Write source OS facts on the selected Device and its native host.
use super::{
    Error, Refusal, invalid,
    patch_state_device_os::{Observation, ServicePackVersion},
};
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{RawDocument, RawNode},
    reported_device_owner::match_patch_state,
    validation::{ValidationPlan, resolve_pointer},
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const OBSERVATIONS: &str = "/ecspect/target/host_observation/";

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum OsType {
    Family {
        family: String,
        specialization: Option<String>,
    },
    Unmapped {
        unmapped_type_code: u64,
    },
}

pub(super) struct TypePlan(BTreeMap<u64, OsType>);

impl TypePlan {
    pub(super) fn compile(declaration: Value, reference: &Value) -> Result<Self, Error> {
        let vocabulary = &reference["objects"]["os"]["attributes"]["type_id"]["enum"];
        let types: BTreeMap<u64, OsType> = serde_json::from_value(declaration)?;
        if vocabulary.as_object().map(|values| values.len()) != Some(types.len())
            || types.is_empty()
            || types.iter().any(|(code, target)| {
                vocabulary.get(code.to_string()).is_none()
                    || match target {
                        OsType::Unmapped { unmapped_type_code } => {
                            !matches!(code, 0 | 99) || code != unmapped_type_code
                        }
                        OsType::Family {
                            family,
                            specialization,
                        } => {
                            matches!(code, 0 | 99)
                                || family.trim().is_empty()
                                || specialization
                                    .as_ref()
                                    .is_some_and(|tag| tag.trim().is_empty())
                        }
                    }
            })
        {
            return Err(invalid("Patch State OS type vocabulary differs"));
        }
        Ok(Self(types))
    }

    pub(super) fn specializes(&self, code: u64) -> bool {
        matches!(
            self.0.get(&code),
            Some(OsType::Family {
                specialization: Some(_),
                ..
            })
        )
    }
}

pub(super) fn write(
    source: Observation<'_>,
    types: &TypePlan,
    context: &RawDocument<'_>,
    target: &ValidationPlan,
) -> Result<String, Refusal> {
    let os_type = types.0.get(&source.type_id).ok_or(Refusal::SourceValue)?;
    let owner = match_patch_state(context, source.device).map_err(|_| Refusal::Association)?;
    let root = context.root();
    let host = resolve_pointer(root, owner.host).ok_or(Refusal::Association)?;
    let observation = resolve_pointer(root, owner.observation).ok_or(Refusal::Association)?;
    let host_os = os_object(host)?;
    let observation_os = os_object(observation)?;

    let mut host_values = Map::new();
    host_values.insert("name".into(), json!(source.name));
    let mut observed_values = Map::new();
    observed_values.insert("name_ref".into(), json!(format!("{}/os/name", owner.host)));
    match os_type {
        OsType::Family {
            family,
            specialization,
        } => {
            refuse_field(observation_os, "unmapped_type_code")?;
            host_values.insert("type".into(), json!(family));
            observed_values.insert(
                "family_ref".into(),
                json!(format!("{}/os/type", owner.host)),
            );
            if let Some(value) = specialization {
                observed_values.insert("specialization".into(), json!(value));
            } else {
                refuse_field(observation_os, "specialization")?;
            }
        }
        OsType::Unmapped { unmapped_type_code } => {
            refuse_field(observation_os, "family_ref")?;
            refuse_field(observation_os, "specialization")?;
            observed_values.insert("unmapped_type_code".into(), json!(unmapped_type_code));
        }
    }
    if let Some(value) = source.device.get("os").and_then(|os| os.get("type")) {
        let label = value.string().ok_or(Refusal::SourceValue)?;
        observed_values.insert("type_label".into(), json!(label));
    }
    if let Some(value) = source.version {
        host_values.insert("version".into(), json!(value));
        observed_values.insert(
            "version_ref".into(),
            json!(format!("{}/os/version", owner.host)),
        );
    }
    if let Some(value) = source.service_pack {
        observed_values.insert("service_pack".into(), json!(value));
    }
    match source.service_pack_version {
        Some(ServicePackVersion::Long(value)) => {
            refuse_field(observation_os, "service_pack_version_decimal")?;
            observed_values.insert("service_pack_version".into(), json!(value));
        }
        Some(ServicePackVersion::Decimal(value)) => {
            refuse_field(observation_os, "service_pack_version")?;
            observed_values.insert("service_pack_version_decimal".into(), json!(value));
        }
        None => {}
    }
    let index = owner
        .observation
        .strip_prefix(OBSERVATIONS)
        .and_then(|value| value.parse().ok())
        .ok_or(Refusal::Association)?;
    let mut host_path = vec![Segment::Key("host")];
    if owner.host != "/host" {
        host_path.push(Segment::Key("target"));
        if let Some(index) = owner.host.strip_prefix("/host/target/") {
            host_path.push(Segment::Index(
                index.parse().map_err(|_| Refusal::Association)?,
            ));
        }
    }
    let observation_path = [
        Segment::Key("ecspect"),
        Segment::Key("target"),
        Segment::Key("host_observation"),
        Segment::Index(index),
    ];
    let mut pending = Vec::new();
    for (fields, existing, path) in [
        (host_values, host_os, host_path.as_slice()),
        (observed_values, observation_os, observation_path.as_slice()),
    ] {
        for (field, value) in fields {
            let raw = serde_json::to_string(&value).map_err(|_| Refusal::Representation)?;
            let parsed = RawDocument::parse(raw.as_bytes()).map_err(|_| Refusal::Representation)?;
            if let Some(stored) = existing.and_then(|os| os.get(&field)) {
                if !stored.same_value(parsed.root()) {
                    return Err(Refusal::TargetConflict);
                }
            } else {
                pending.push((path, field, raw));
            }
        }
    }
    let documents = pending
        .iter()
        .map(|(_, _, raw)| RawDocument::parse(raw.as_bytes()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Refusal::Representation)?;
    let paths = pending
        .iter()
        .map(|(prefix, field, _)| {
            let mut path = prefix.to_vec();
            path.extend([Segment::Key("os"), Segment::Key(field)]);
            path
        })
        .collect::<Vec<_>>();
    let edits = paths
        .iter()
        .zip(&documents)
        .map(|(path, doc)| LocatedEdit {
            value: doc.root(),
            target: path,
        })
        .collect::<Vec<_>>();
    let candidate = edit::render_at(root, &edits)
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)?;
    if !target
        .validate_raw(candidate.as_bytes())
        .map_err(|_| Refusal::Representation)?
        .structure_valid()
    {
        return Err(Refusal::TargetInvalid);
    }
    Ok(candidate)
}

fn os_object(node: RawNode<'_>) -> Result<Option<RawNode<'_>>, Refusal> {
    let os = node.get("os");
    if os.is_some_and(|node| node.members().is_none()) {
        return Err(Refusal::TargetConflict);
    }
    Ok(os)
}

fn refuse_field(os: Option<RawNode<'_>>, field: &str) -> Result<(), Refusal> {
    if os.and_then(|value| value.get(field)).is_some() {
        return Err(Refusal::TargetConflict);
    }
    Ok(())
}
