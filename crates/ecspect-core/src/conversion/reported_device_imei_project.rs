//! Retain a reported scalar IMEI on the exact Config State host observation.

use super::Refusal;
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{RawDocument, RawNode},
    reported_device_owner::{MatchError, match_config_state},
    validation::{ValidationPlan, resolve_pointer},
};

const OBSERVATION_PREFIX: &str = "/ecspect/target/host_observation/";
const NATIVE_ID: &str = "/host/id";

pub(crate) fn project(
    native: &ValidationPlan,
    device: RawNode<'_>,
    original: &RawDocument<'_>,
) -> Result<Option<String>, Refusal> {
    let supplied = device
        .get("imei")
        .map(|node| {
            node.string()
                .filter(|value| !value.trim().is_empty())
                .map(|value| (node, value))
                .ok_or(Refusal::SourceValue)
        })
        .transpose()?;
    let owner = match_config_state(native, original, device).map_err(|error| match error {
        MatchError::InvalidNativeContext => Refusal::TargetInvalid,
        _ => Refusal::Association,
    })?;
    let root = original.root();
    let observation = resolve_pointer(root, owner).ok_or(Refusal::TargetInvalid)?;
    let scalar = observation.get("imei");
    let legacy = observation.get("imei_ref");
    let Some((field, imei)) = supplied else {
        return if scalar.is_some() || legacy.is_some() {
            Err(Refusal::TargetWithoutSource)
        } else {
            Ok(None)
        };
    };
    match (scalar, legacy) {
        (Some(existing), None) if existing.string() == Some(imei) => return Ok(None),
        (None, Some(link))
            if link.string() == Some(NATIVE_ID)
                && resolve_pointer(root, NATIVE_ID).and_then(RawNode::string) == Some(imei) =>
        {
            return Ok(None);
        }
        (None, None) => {}
        _ => return Err(Refusal::TargetConflict),
    }

    let idx = owner
        .strip_prefix(OBSERVATION_PREFIX)
        .and_then(|index| index.parse().ok())
        .ok_or(Refusal::Association)?;
    let target = [
        Segment::Key("ecspect"),
        Segment::Key("target"),
        Segment::Key("host_observation"),
        Segment::Index(idx),
        Segment::Key("imei"),
    ];
    let proposal = edit::render_at(
        root,
        &[LocatedEdit {
            value: field,
            target: &target,
        }],
    )
    .map_err(|_| Refusal::Representation)?
    .ok_or(Refusal::OutputLimit)?;
    if !native
        .validate_raw(proposal.as_bytes())
        .map_err(|_| Refusal::Representation)?
        .structure_valid()
    {
        return Err(Refusal::TargetInvalid);
    }
    Ok(Some(proposal))
}
