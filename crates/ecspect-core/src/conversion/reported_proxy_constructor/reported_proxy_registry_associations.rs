//! Bind optional producer evidence to the exact reported Proxy occurrences.
use super::reported_proxy_registry_source::Selection;
use super::{network_proxy_namespace_pid::ProcessOwner, proxy_chain_endpoint::EndpointOwner};
use crate::{
    conversion::{AssociationDeclaration, FreshRecordPreconditions, Refusal},
    raw_document::{Kind, RawNode},
    validation::resolve_pointer,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const ENDPOINTS: &str = "reported_proxy_endpoints";
pub(super) const PROCESSES: &str = "reported_proxy_namespace_processes";

pub(super) struct Owners<'a> {
    pub(super) endpoints: BTreeMap<&'a str, EndpointOwner>,
    pub(super) processes: BTreeMap<&'a str, ProcessOwner>,
}

impl<'a> Owners<'a> {
    pub(super) fn bind(
        selection: &Selection<'_>,
        context: RawNode<'_>,
        proof: &FreshRecordPreconditions,
        declarations: &'a BTreeMap<String, AssociationDeclaration>,
    ) -> Result<Self, Refusal> {
        let relay_paths = selection
            .relay
            .iter()
            .map(|row| row.pointer.as_str())
            .collect();
        Ok(Self {
            endpoints: bind(
                declarations.get(ENDPOINTS),
                &relay_paths,
                context,
                proof,
                |path| match path {
                    "/source" => Some(EndpointOwner::Source),
                    "/destination" => Some(EndpointOwner::Destination),
                    _ => None,
                },
            )?,
            processes: bind(
                declarations.get(PROCESSES),
                &relay_paths,
                context,
                proof,
                |path| match path {
                    "/process" => Some(ProcessOwner::Process),
                    "/process/parent" => Some(ProcessOwner::Parent),
                    _ => None,
                },
            )?,
        })
    }
}

fn bind<'a, T>(
    declaration: Option<&'a AssociationDeclaration>,
    relay_paths: &BTreeSet<&str>,
    context: RawNode<'_>,
    proof: &FreshRecordPreconditions,
    role: impl Fn(&str) -> Option<T>,
) -> Result<BTreeMap<&'a str, T>, Refusal> {
    let Some(declaration) = declaration else {
        return Ok(BTreeMap::new());
    };
    if declaration.source_sha256 != proof.source_sha256
        || declaration.context_sha256 != proof.context_sha256
        || declaration.pairs.len() > relay_paths.len()
    {
        return Err(Refusal::Association);
    }
    let mut owners = BTreeMap::new();
    for pair in &declaration.pairs {
        if !relay_paths.contains(pair.source.as_str())
            || resolve_pointer(context, &pair.target).is_none_or(|node| node.kind() != Kind::Object)
        {
            return Err(Refusal::Association);
        }
        let role = role(&pair.target).ok_or(Refusal::Association)?;
        if owners.insert(pair.source.as_str(), role).is_some() {
            return Err(Refusal::Association);
        }
    }
    Ok(owners)
}
