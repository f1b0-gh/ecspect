//! Exercise raw chain placement through the existing related-address layouts.
#[path = "proxy_original_context.rs"]
mod proxy_original_context;

use super::network_proxy_namespace_pid::{self, ProcessOwner};
use super::network_proxy_reported_container;
use super::network_proxy_reported_context;
use super::network_proxy_reported_identity::ReportedIdentities;
use super::proxy_chain_endpoint::{EndpointOwner, native_proxy};
use super::proxy_chain_provider::{self, LINKS, Providers};
use super::{
    Error, ProxyChainInput, RawDocument, RawNode, Value, is_reported_identity, is_reported_type,
};
use crate::{
    conversion::network_proxy_reported_context_attachments::{AttachedChain, ReportedAttachments},
    conversion::{
        ProxyDirectoryFields, ProxyManagerAttachments,
        network_proxy_reported_owner_groups::ReportedOwnerGroups,
        network_proxy_reported_owner_organization::ReportedOwnerOrganization,
    },
    validation::ValidationPlan,
};
use serde_json::json;
use std::collections::BTreeMap;

pub(super) const ATTACHMENTS: &[&str] = &[
    "autonomous_system",
    "os",
    "hw_info",
    "agent_list",
    "location",
];

fn text(node: RawNode<'_>) -> Result<&str, Error> {
    node.string()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| Error::Invalid("expected a nonempty proxy address value".into()))
}

fn address(node: RawNode<'_>, source: &str, has_reported_identity: bool) -> Result<Value, Error> {
    let allowed = [
        "hostname",
        "name",
        "domain",
        "ip",
        "intermediate_ips",
        "network_scope_id",
        "network_scope",
        "fingerprints",
        "namespace_pid",
        "container",
        "owner",
        "proxy_endpoint",
    ];
    if let Some((name, _)) = node.members().and_then(|mut fields| {
        fields.find(|(name, _)| {
            !allowed.contains(name)
                && !ATTACHMENTS.contains(name)
                && !proxy_chain_provider::handles(name)
                && !is_reported_identity(name)
                && !network_proxy_reported_context::handles(name)
                && !is_reported_type(name)
        })
    }) {
        return Err(Error::Invalid(format!(
            "proxy member needs an owner at {source}/{name}"
        )));
    }
    let mut layout = Vec::new();
    let mut hosts = Vec::new();
    for name in ["hostname", "name", "domain"] {
        if let Some(value) = node.get(name) {
            layout.push(name);
            hosts.push(text(value)?);
        }
    }
    let mut addresses = Vec::new();
    if let Some(value) = node.get("ip") {
        layout.push("address");
        addresses.push(text(value)?);
    }
    if layout.is_empty() {
        if !has_reported_identity {
            return Err(Error::Invalid(format!(
                "proxy has no direct host, address or reported identity at {source}"
            )));
        }
        layout.push("reported_identity");
    }
    let mut has_ip_slot = !addresses.is_empty();
    if let Some(values) = node.get("intermediate_ips") {
        let values = values
            .items()
            .ok_or_else(|| Error::Invalid("proxy intermediate IPs must be an array".into()))?;
        for value in values {
            addresses.push(text(value)?);
        }
        layout.push("intermediates");
        has_ip_slot = true;
    }
    let mut record =
        json!({"ecspect": {"proxy": {"context": "proxy_address", "layout": layout.join("_")}}});
    if !hosts.is_empty() {
        record["hosts"] = json!(hosts);
    }
    if has_ip_slot {
        record["ip"] = json!(addresses);
    }
    Ok(record)
}

pub(in crate::conversion) struct ReportedProxyPlans<'a> {
    pub(super) attachments: &'a ReportedAttachments,
    pub(super) owner_groups: Option<&'a ReportedOwnerGroups>,
    pub(super) owner_organization: Option<&'a ReportedOwnerOrganization>,
    pub(super) directory: Option<&'a ProxyDirectoryFields>,
    pub(super) manager_attachments: Option<&'a ProxyManagerAttachments>,
}

pub(super) fn project_with_plans(
    input: &ProxyChainInput,
    target: &ValidationPlan,
    plans: ReportedProxyPlans<'_>,
    chain: &[super::reported_proxy_registry_source::Occurrence<'_>],
    original: &RawDocument<'_>,
    owners: &BTreeMap<&str, EndpointOwner>,
    process_owners: &BTreeMap<&str, ProcessOwner>,
) -> Result<AttachedChain, Error> {
    let plans = Some(plans);
    let mut candidate = proxy_original_context::layout(original.root())?;
    if candidate
        .pointer("/ecspect/target/network_proxy/primary_ref")
        .is_some()
    {
        return Err(Error::Invalid(
            "original primary proxy association is occupied".into(),
        ));
    }
    let observation_base = match candidate.pointer("/ecspect/target/endpoint_observation") {
        None => 0,
        Some(Value::Array(records)) => records.len(),
        Some(_) if owners.is_empty() => 0,
        Some(_) => {
            return Err(Error::Invalid(
                "expected original endpoint observation array".into(),
            ));
        }
    };
    let fingerprint_base = match candidate.pointer("/ecspect/target/endpoint_fingerprint") {
        None => 0,
        Some(Value::Array(rows)) => rows.len(),
        Some(_) => {
            return Err(Error::Invalid(
                "Expected the original fingerprint array".into(),
            ));
        }
    };
    let mut new_fingerprints = Vec::new();
    let original_targets = candidate.pointer("/entity/target");
    let target_base = original_targets.map_or(0, |value| value.as_array().map_or(1, Vec::len));
    let mut new_targets = Vec::new();
    let mut providers = Providers::new(candidate.get("organization"));
    let object = candidate
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("proxy context must be an object".into()))?;
    let related = object.entry("related").or_insert_with(|| json!([]));
    if related.is_object() {
        let existing = std::mem::take(related);
        *related = Value::Array(vec![existing]);
    }
    let records = related
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("proxy related pool must contain objects".into()))?;
    let start = records.len();
    let end = start
        .checked_add(chain.len())
        .ok_or_else(|| Error::Invalid("proxy occurrence count overflow".into()))?;
    let mut observations = Vec::new();
    for (index, occurrence) in (start..end).zip(chain) {
        providers.append(occurrence.value, &occurrence.pointer, index)?;
        let scope = input.scope.project(occurrence.value)?;
        let target_index = target_base
            .checked_add(new_targets.len())
            .ok_or_else(|| Error::Invalid("proxy reported target count overflow".into()))?;
        let reported =
            ReportedIdentities::stage(occurrence.value, index, target_index).map_err(|reason| {
                Error::Invalid(format!("proxy reported identity refused: {reason:?}"))
            })?;
        let mut record = if let Some(owner) = owners.get(occurrence.pointer.as_str()) {
            let position = observation_base
                .checked_add(observations.len())
                .ok_or_else(|| Error::Invalid("endpoint occurrence count overflow".into()))?;
            let (record, mut observed) =
                native_proxy(occurrence.value, original.root(), *owner, index, position)?;
            observed
                .as_object_mut()
                .ok_or_else(|| {
                    Error::Invalid("native endpoint observation must be an object".into())
                })?
                .extend(scope);
            observations.push(observed);
            record
        } else {
            let mut record = address(
                occurrence.value,
                &occurrence.pointer,
                !reported.targets.is_empty(),
            )?;
            record["ecspect"]["proxy"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("proxy address metadata must be an object".into()))?
                .extend(scope);
            record
        };
        let location =
            network_proxy_reported_context::project(occurrence.value).map_err(|why| {
                Error::Invalid(format!(
                    "proxy network context refused at {}: {why:?}",
                    occurrence.pointer
                ))
            })?;
        let first = fingerprint_base
            .checked_add(new_fingerprints.len())
            .ok_or_else(|| Error::Invalid("Proxy fingerprint count overflow".into()))?;
        let fingerprint_refs = if let Some(reported) = input
            .fingerprints
            .stage(occurrence.value, index, first)
            .map_err(|why| {
                Error::Invalid(format!(
                    "proxy fingerprints refused at {}: {why:?}",
                    occurrence.pointer
                ))
            })? {
            record["hash"] = Value::Array(reported.hashes);
            new_fingerprints.extend(reported.observations);
            Some(reported.references)
        } else {
            None
        };
        let proxy = record["ecspect"]["proxy"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("proxy metadata must be an object".into()))?;
        let reported_type = input
            .reported_type
            .project(occurrence.value)
            .map_err(|why| {
                Error::Invalid(format!(
                    "proxy type or VLAN refused at {}: {why:?}",
                    occurrence.pointer
                ))
            })?;
        if let Some(references) = fingerprint_refs {
            proxy.insert("fingerprint_refs".into(), Value::Array(references));
        }
        let namespace = network_proxy_namespace_pid::stage(
            occurrence.value,
            original.root(),
            process_owners.get(occurrence.pointer.as_str()).copied(),
        )
        .map_err(|why| {
            Error::Invalid(format!(
                "proxy namespace PID refused at {}: {why:?}",
                occurrence.pointer
            ))
        })?;
        if let Some(Value::Object(references)) = namespace {
            proxy.extend(references);
        }
        proxy.extend(location);
        proxy.extend(reported_type);
        proxy.extend(reported.refs);
        new_targets.extend(reported.targets);
        if index > start {
            proxy.insert(
                "previous_ref".into(),
                json!(format!("/related/{}", index - 1)),
            );
        }
        if index + 1 < end {
            proxy.insert(
                "owned_next_ref".into(),
                json!(format!("/related/{}", index + 1)),
            );
        }
        records.push(record);
    }
    if observations.len() != owners.len() {
        return Err(Error::Invalid(
            "endpoint association has no proxy occurrence".into(),
        ));
    }
    if !providers.organizations.is_empty() {
        let original = object.entry("organization").or_insert_with(|| json!([]));
        if original.is_object() {
            let first = std::mem::take(original);
            *original = Value::Array(vec![first]);
        }
        original
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("expected organization array".into()))?
            .extend(providers.organizations);
    }
    if !new_targets.is_empty() {
        let targets = object
            .entry("entity")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("proxy entity container must be an object".into()))?
            .entry("target")
            .or_insert_with(|| json!([]));
        if targets.is_object() {
            let existing = std::mem::take(targets);
            *targets = Value::Array(vec![existing]);
        }
        targets
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("proxy entity target must be an array".into()))?
            .extend(new_targets);
    }
    let mut owner = object;
    for name in ["ecspect", "target"] {
        owner = owner
            .entry(name)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| {
                Error::Invalid(format!("proxy association parent {name} must be an object"))
            })?;
    }
    owner
        .entry("network_proxy")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("network_proxy association parent must be an object".into()))?
        .insert("primary_ref".into(), json!(format!("/related/{start}")));
    if !new_fingerprints.is_empty() {
        owner
            .entry("endpoint_fingerprint")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("Expected an endpoint fingerprint array".into()))?
            .extend(new_fingerprints);
    }
    if !observations.is_empty() {
        owner
            .entry("endpoint_observation")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("expected endpoint observation array".into()))?
            .extend(observations);
    }
    for ((_, target), links) in LINKS.into_iter().zip(providers.links) {
        if !links.is_empty() {
            owner
                .entry(target)
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .ok_or_else(|| Error::Invalid(format!("expected {target} array")))?
                .extend(links);
        }
    }
    for (index, occurrence) in (start..end).zip(chain) {
        candidate = network_proxy_reported_container::append_to_relay(
            candidate,
            occurrence.value,
            index,
            &input.fingerprints,
        )
        .map_err(|why| {
            Error::Invalid(format!(
                "proxy container refused at {}: {why:?}",
                occurrence.pointer
            ))
        })?;
    }
    let owner_groups = plans.as_ref().and_then(|plans| plans.owner_groups);
    let organization = plans.as_ref().and_then(|plans| plans.owner_organization);
    let directory = plans.as_ref().and_then(|plans| plans.directory);
    let manager_attachments = plans.as_ref().and_then(|plans| plans.manager_attachments);
    for (index, occurrence) in (start..end).zip(chain) {
        if let Some(owner) = occurrence.value.get("owner") {
            input.owner_source.validate(owner)?;
        }
        candidate = super::network_proxy_reported_owner::append_to_relay(
            candidate,
            occurrence.value,
            index,
            owner_groups.is_some(),
            organization.is_some(),
            owner_groups.is_some_and(ReportedOwnerGroups::owns_credentials),
            directory.is_some(),
        )
        .map_err(|why| {
            Error::Invalid(format!(
                "proxy owner refused at {}: {why:?}",
                occurrence.pointer
            ))
        })?;
    }
    if let Some(organization) = organization {
        for (index, occurrence) in (start..end).zip(chain) {
            candidate = organization
                .append(candidate, occurrence.value, index)
                .map_err(|why| {
                    Error::Invalid(format!(
                        "proxy owner organization refused at {}: {why:?}",
                        occurrence.pointer
                    ))
                })?;
        }
    }
    let mut output = if let Some(plans) = plans {
        let relays = chain
            .iter()
            .map(|occurrence| occurrence.value)
            .collect::<Vec<_>>();
        plans
            .attachments
            .project_with_writer(candidate, start, &relays, |staged| {
                proxy_original_context::restore(original.root(), staged)
                    .map_err(|_| crate::conversion::Refusal::Representation)
            })
            .map_err(|why| Error::Invalid(format!("proxy attachments refused: {why:?}")))?
    } else {
        for occurrence in chain {
            if ATTACHMENTS
                .iter()
                .any(|name| occurrence.value.get(name).is_some())
            {
                return Err(Error::Invalid(format!(
                    "proxy attachments require a compiled plan at {}",
                    occurrence.pointer
                )));
            }
        }
        AttachedChain {
            candidate: proxy_original_context::restore(original.root(), &candidate)?,
            excluded: Vec::new(),
        }
    };
    if let Some(memberships) = owner_groups {
        let document = RawDocument::parse(output.candidate.as_bytes())?;
        let related = (start..end)
            .map(|index| format!("/related/{index}"))
            .collect::<Vec<_>>();
        let occurrences = chain
            .iter()
            .zip(&related)
            .map(|(proxy, pointer)| (proxy.value, proxy.pointer.as_str(), pointer.as_str()));
        output.candidate = memberships
            .project(target, &document, occurrences)
            .map_err(|why| Error::Invalid(format!("proxy owner attachments refused: {why:?}")))?;
    }
    if let Some(directory) = directory {
        for (index, occurrence) in (start..end).zip(chain) {
            let Some(owner) = occurrence.value.get("owner") else {
                continue;
            };
            if owner.get("ldap_person").is_none() {
                continue;
            }
            let current = RawDocument::parse(output.candidate.as_bytes())?;
            let source = format!("{}/owner", occurrence.pointer);
            let relay = format!("/related/{index}");
            output.candidate = directory
                .project_with_managers(
                    target,
                    owner,
                    &current,
                    (&source, &relay),
                    |user, context, pointers, ids| {
                        super::network_proxy_reported_owner::render_manager_user(
                            user,
                            context,
                            directory,
                            pointers,
                            ids,
                            manager_attachments.is_some(),
                            organization.is_some(),
                        )
                    },
                )
                .map_err(|why| {
                    Error::Invalid(format!("proxy LDAP refused at {source}: {why:?}"))
                })?;
            if let Some(plan) = manager_attachments {
                let current = RawDocument::parse(output.candidate.as_bytes())?;
                output.candidate = plan
                    .project(target, owner, &current, (&source, &relay))
                    .map_err(|why| {
                        Error::Invalid(format!(
                            "proxy manager attachments refused at {source}: {why:?}"
                        ))
                    })?;
            }
            if let Some(plan) = organization {
                let current = RawDocument::parse(output.candidate.as_bytes())?;
                output.candidate =
                    plan.project_managers(owner, &current, &relay)
                        .map_err(|why| {
                            Error::Invalid(format!(
                                "proxy manager organizations refused at {source}: {why:?}"
                            ))
                        })?;
            }
        }
    }
    let result = target.validate_raw(output.candidate.as_bytes())?;
    if !result.structure_valid() {
        return Err(Error::Invalid(format!(
            "invalid projected chain: {:?}",
            result.diagnostics
        )));
    }
    Ok(output)
}
