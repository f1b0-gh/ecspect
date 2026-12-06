//! Attach a Device observation to an independently matched Config State host.

use super::Refusal;
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{RawDocument, RawNode},
    reported_device_identity::{IdentityOwners, match_existing},
    reported_device_owner::match_config_state,
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Value, json};
use std::net::IpAddr;

const EVENT_LINK: &str = "/ecspect/target/event/host_observation_ref";
const POOL: &str = "/ecspect/target/host_observation";
const HOST: &str = "/host";
const IDENTITIES: &str = "/host/ecspect/identity";

pub(crate) fn bind_existing_host(
    native: &ValidationPlan,
    device: RawNode<'_>,
    original: &RawDocument<'_>,
) -> Result<Option<String>, Refusal> {
    let root = original.root();
    if resolve_pointer(root, EVENT_LINK).is_some() {
        match_config_state(native, original, device).map_err(|_| Refusal::Association)?;
        return Ok(None);
    }
    if !native.validate(original).structure_valid() {
        return Err(Refusal::TargetInvalid);
    }
    let host = resolve_pointer(root, HOST).ok_or(Refusal::Association)?;
    let identity = selected_identity(root, host, device)?;
    let count = resolve_pointer(root, POOL)
        .map(|rows| {
            rows.items()
                .map(|items| items.len())
                .ok_or(Refusal::TargetInvalid)
        })
        .transpose()?
        .unwrap_or_default();
    if count >= 4096 {
        return Err(Refusal::OutputLimit);
    }
    let mut observation = json!({"native_scope":"primary","native_ref":HOST});
    for (source, reference, field) in [
        ("uid", "uid_ref", "/host/id"),
        ("hostname", "hostname_ref", "/host/hostname"),
        ("name", "name_ref", "/host/name"),
    ] {
        if device.get(source).is_some() {
            observation[reference] = json!(field);
        }
    }
    if let Some(index) = identity {
        observation["identity_ref"] = json!(format!("{IDENTITIES}/{index}"));
    }
    if let Some(ip) = device.get("ip") {
        let ip: IpAddr = ip
            .string()
            .ok_or(Refusal::SourceValue)?
            .parse()
            .map_err(|_| Refusal::SourceValue)?;
        observation["ip_ref"] = json!(ip_pointer(host, ip)?);
    }
    let row = serde_json::to_vec(&observation).map_err(|_| Refusal::Representation)?;
    let link = serde_json::to_vec(&Value::String(format!("{POOL}/{count}")))
        .map_err(|_| Refusal::Representation)?;
    let row = RawDocument::parse(&row).map_err(|_| Refusal::Representation)?;
    let link = RawDocument::parse(&link).map_err(|_| Refusal::Representation)?;
    let pool_path = [
        Segment::Key("ecspect"),
        Segment::Key("target"),
        Segment::Key("host_observation"),
    ];
    let link_path = [
        Segment::Key("ecspect"),
        Segment::Key("target"),
        Segment::Key("event"),
        Segment::Key("host_observation_ref"),
    ];
    let candidate = edit::render_at_and_append_objects(
        root,
        &[LocatedEdit {
            value: link.root(),
            target: &link_path,
        }],
        &[LocatedEdit {
            value: row.root(),
            target: &pool_path,
        }],
    )
    .map_err(|_| Refusal::Representation)?
    .ok_or(Refusal::OutputLimit)?;
    let parsed = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::Representation)?;
    match_config_state(native, &parsed, device).map_err(|_| Refusal::TargetInvalid)?;
    Ok(Some(candidate))
}

fn selected_identity(
    root: RawNode<'_>,
    host: RawNode<'_>,
    device: RawNode<'_>,
) -> Result<Option<usize>, Refusal> {
    if !["instance_uid", "interface_uid", "interface_name"]
        .iter()
        .any(|key| device.get(key).is_some())
    {
        match_existing(
            device,
            &IdentityOwners {
                host,
                cloud: None,
                interface: None,
            },
        )
        .map_err(|_| Refusal::Association)?;
        return Ok(None);
    }
    let identity = resolve_pointer(root, IDENTITIES)
        .and_then(RawNode::items)
        .ok_or(Refusal::Association)?;
    if identity.len() > 4096 {
        return Err(Refusal::OutputLimit);
    }
    let mut selected = None;
    for (index, row) in identity.enumerate() {
        let resolve = |key| {
            row.get(key)
                .and_then(RawNode::string)
                .and_then(|path| resolve_pointer(root, path))
        };
        let owner = IdentityOwners {
            host,
            cloud: resolve("cloud_ref"),
            interface: resolve("interface_ref"),
        };
        if match_existing(device, &owner).is_ok() && selected.replace(index).is_some() {
            return Err(Refusal::Association);
        }
    }
    selected.map(Some).ok_or(Refusal::Association)
}

fn ip_pointer(host: RawNode<'_>, supplied: IpAddr) -> Result<String, Refusal> {
    let native = host.get("ip").ok_or(Refusal::Association)?;
    if native.string().and_then(|ip| ip.parse().ok()) == Some(supplied) {
        return Ok("/host/ip".into());
    }
    let matches =
        |node: RawNode<'_>| node.string().and_then(|ip| ip.parse().ok()) == Some(supplied);
    let mut found = native
        .items()
        .ok_or(Refusal::Association)?
        .enumerate()
        .filter_map(|(index, ip)| matches(ip).then_some(index));
    let index = found.next().ok_or(Refusal::Association)?;
    if found.next().is_some() {
        return Err(Refusal::Association);
    }
    Ok(format!("/host/ip/{index}"))
}
