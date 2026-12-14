//! Match a reported Device through its native owner links.

use super::reported_device_identity::{IdentityError, IdentityOwners, match_existing};
use crate::{
    raw_document::{RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};

const EVENT_LINK: &str = "/ecspect/target/event/host_observation_ref";
const OBSERVATION_POOL: &str = "/ecspect/target/host_observation/";
const HOST: &str = "/host";
const TARGET_HOST: &str = "/host/target";
const TARGET_HOST_POOL: &str = "/host/target/";
const CLOUD: &str = "/cloud";
const INTERFACE: &str = "/entity/target";

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum MatchError {
    Unbound,
    WrongOwner,
    InvalidNativeContext,
    Identity(IdentityError),
}

fn reference<'a>(node: RawNode<'a>, field: &str) -> Result<Option<&'a str>, MatchError> {
    node.get(field)
        .map(|value| value.string().ok_or(MatchError::WrongOwner))
        .transpose()
}

fn selected_occurrence(root: RawNode<'_>, pointer: &str, pool: &str) -> bool {
    pointer.strip_prefix(pool).is_some_and(|suffix| {
        !suffix.is_empty()
            && suffix.bytes().all(|byte| byte.is_ascii_digit())
            && pool.strip_suffix('/').is_some_and(|parent| {
                resolve_pointer(root, parent).is_some_and(|node| node.items().is_some())
            })
            && resolve_pointer(root, pointer).is_some_and(|node| node.members().is_some())
    })
}

fn selected_device(context: RawNode<'_>) -> Result<(&str, RawNode<'_>), MatchError> {
    let pointer = match resolve_pointer(context, EVENT_LINK) {
        None => return Err(MatchError::Unbound),
        Some(node) => node.string().ok_or(MatchError::WrongOwner)?,
    };
    if !selected_occurrence(context, pointer, OBSERVATION_POOL) {
        return Err(MatchError::WrongOwner);
    }
    let observation = resolve_pointer(context, pointer).ok_or(MatchError::WrongOwner)?;
    Ok((pointer, observation))
}

fn identity_owners<'a>(
    context: RawNode<'a>,
    observation: RawNode<'a>,
    host_pointer: &str,
) -> Result<IdentityOwners<'a>, MatchError> {
    let host = resolve_pointer(context, host_pointer).ok_or(MatchError::WrongOwner)?;
    let mut owners = IdentityOwners {
        host,
        cloud: None,
        interface: None,
    };
    if let Some(identity_pointer) = reference(observation, "identity_ref")? {
        let pool = format!("{host_pointer}/ecspect/identity/");
        if !selected_occurrence(context, identity_pointer, &pool) {
            return Err(MatchError::WrongOwner);
        }
        let identity = resolve_pointer(context, identity_pointer).ok_or(MatchError::WrongOwner)?;
        if let Some(cloud) = reference(identity, "cloud_ref")? {
            if cloud != CLOUD {
                return Err(MatchError::WrongOwner);
            }
            owners.cloud = Some(resolve_pointer(context, cloud).ok_or(MatchError::WrongOwner)?);
        }
        if let Some(interface) = reference(identity, "interface_ref")? {
            if interface != INTERFACE && !selected_occurrence(context, interface, "/entity/target/")
            {
                return Err(MatchError::WrongOwner);
            }
            owners.interface =
                Some(resolve_pointer(context, interface).ok_or(MatchError::WrongOwner)?);
        }
    }
    Ok(owners)
}

/// Match one already reported host occurrence. The native plan checks pointer
/// roles and ownership before any native field can witness source identity.
pub(crate) fn match_config_state<'a>(
    plan: &ValidationPlan,
    document: &'a RawDocument<'_>,
    source: RawNode<'_>,
) -> Result<&'a str, MatchError> {
    let context = document.root();
    let (pointer, observation) = selected_device(context)?;
    if reference(observation, "native_scope")? != Some("primary")
        || reference(observation, "native_ref")? != Some(HOST)
    {
        return Err(MatchError::WrongOwner);
    }
    let owners = identity_owners(context, observation, HOST)?;
    if !plan.validate(document).structure_valid() {
        return Err(MatchError::InvalidNativeContext);
    }
    match_existing(source, &owners).map_err(MatchError::Identity)?;
    Ok(pointer)
}

pub(crate) struct PatchStateOwner<'a> {
    pub observation: &'a str,
    pub host: &'a str,
}

/// Verify the original, explicitly tagged Device association. The caller must
/// validate the staged event after supplying the OS facts it owns.
pub(crate) fn match_patch_state<'a>(
    document: &'a RawDocument<'_>,
    source: RawNode<'_>,
) -> Result<PatchStateOwner<'a>, MatchError> {
    let context = document.root();
    let (pointer, observation) = selected_device(context)?;
    if reference(observation, "source_context")? != Some("device") {
        return Err(MatchError::WrongOwner);
    }
    let host = reference(observation, "native_ref")?.ok_or(MatchError::WrongOwner)?;
    match reference(observation, "native_scope")? {
        Some("primary") if host == HOST => {}
        Some("target")
            if host == TARGET_HOST || selected_occurrence(context, host, TARGET_HOST_POOL) => {}
        _ => return Err(MatchError::WrongOwner),
    }
    let owners = identity_owners(context, observation, host)?;
    if owners.host.members().is_none() {
        return Err(MatchError::WrongOwner);
    }
    match_existing(source, &owners).map_err(MatchError::Identity)?;
    Ok(PatchStateOwner {
        observation: pointer,
        host,
    })
}
