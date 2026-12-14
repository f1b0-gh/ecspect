//! Compile the raw proxy chain's source authority and retain its occurrences.
pub(super) mod network_proxy_namespace_pid;
mod network_proxy_reported_container;
mod network_proxy_reported_container_image;
mod network_proxy_reported_container_image_path;
mod network_proxy_reported_container_image_tags;
mod network_proxy_reported_container_orchestrator;
mod network_proxy_reported_context;
mod network_proxy_reported_fingerprints;
mod network_proxy_reported_identity;
mod network_proxy_reported_owner;
mod network_proxy_reported_type;
pub(super) mod proxy_chain_address;
pub(super) mod proxy_chain_endpoint;
mod proxy_chain_provider;
mod proxy_chain_scope;
use super::{Refusal, enumeration, fingerprint, source_presence, source_text, uid_pair};
use crate::conversion;

fn is_reported_type(member: &str) -> bool {
    matches!(member, "type_id" | "type" | "vlan_uid")
}

fn is_reported_identity(member: &str) -> bool {
    matches!(
        member,
        "uid" | "uid_numeric" | "svc_name" | "instance_uid" | "interface_uid" | "interface_name"
    )
}

use crate::{
    Error,
    raw_document::{RawDocument, RawNode},
};
use serde_json::Value;

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

pub(super) struct ProxyChainInput {
    owner_source: source_presence::Plan,
    scope: proxy_chain_scope::NetworkScope,
    reported_type: network_proxy_reported_type::ReportedType,
    fingerprints: network_proxy_reported_fingerprints::Fingerprints,
}

impl ProxyChainInput {
    pub(super) fn compile_with_fingerprint(
        reference: &Value,
        rule: &conversion::RawFingerprintRule,
    ) -> Result<Self, Error> {
        network_proxy_reported_context::check_source(reference)?;
        network_proxy_namespace_pid::check_source(
            &reference["objects"]["network_proxy"]["attributes"]["namespace_pid"],
        )?;
        let scope = proxy_chain_scope::NetworkScope::compile(
            &reference["objects"]["network_proxy"]["attributes"],
        )?;
        proxy_chain_provider::check_source(&reference["objects"]["network_proxy"]["attributes"])?;
        let owner = &reference["objects"]["network_proxy"]["attributes"]["owner"];
        if owner["type"] != "object_t"
            || owner["object_type"] != "user"
            || !matches!(owner.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(Error::Invalid(
                "Missing scalar Proxy owner authority".into(),
            ));
        }
        let owner_source = source_presence::Plan::compile_projection(
            reference,
            "user",
            &[
                ("user", "uid_numeric", "uid"),
                ("account", "uid_numeric", "uid"),
            ],
        )?;
        Ok(Self {
            owner_source,
            fingerprints: network_proxy_reported_fingerprints::Fingerprints::compile(
                reference, rule,
            )?,
            scope,
            reported_type: network_proxy_reported_type::ReportedType::compile(reference)?,
        })
    }
}

mod reported_proxy_registry_associations;
mod reported_proxy_registry_configuration;
mod reported_proxy_registry_source;
mod reported_proxy_registry_transaction;
mod reported_proxy_route_plans;

use super::{
    AssociationDeclaration, FreshRecordGroup, FreshRecordPreconditions,
    anchored_records::FreshLinkedRecordResult,
};
use crate::validation::ValidationPlan;
use reported_proxy_registry_configuration::Configuration;
use std::collections::BTreeMap;

pub(crate) fn recognizes(group: &FreshRecordGroup) -> Result<bool, Error> {
    Ok(Configuration::from_group(group)?.is_some())
}

pub(super) struct Prepared {
    transaction: reported_proxy_registry_transaction::Prepared,
    plans: reported_proxy_route_plans::Plans,
}

impl Prepared {
    pub(super) fn compile(
        group: &FreshRecordGroup,
        reference: &Value,
        class: &str,
        targets: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let config = Configuration::from_group(group)?
            .ok_or_else(|| invalid("Missing shared Proxy construction configuration"))?;
        Ok(Self {
            transaction: reported_proxy_registry_transaction::Prepared::compile(
                reference, class, targets,
            )?,
            plans: reported_proxy_route_plans::Plans::compile(config, reference, class, targets)?,
        })
    }

    pub(super) fn project(
        &self,
        route: (usize, &ValidationPlan),
        original: (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        associations: &BTreeMap<String, AssociationDeclaration>,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        let plans = self.plans.route(route.0)?;
        self.transaction.project(
            original,
            staged,
            proof,
            route.1,
            associations,
            |context, selection, owners| {
                let output = proxy_chain_address::project_with_plans(
                    &self.plans.input,
                    route.1,
                    plans,
                    &selection.relay,
                    context,
                    &owners.endpoints,
                    &owners.processes,
                )
                .map_err(|_| Refusal::Representation)?;
                let first = match context.root().get("related") {
                    None => 0,
                    Some(node) if node.kind() == crate::raw_document::Kind::Object => 1,
                    Some(node) => node.items().ok_or(Refusal::ContextShape)?.len(),
                };
                let unconverted_source_paths = output
                    .excluded
                    .into_iter()
                    .map(|(index, path)| {
                        let occurrence = index
                            .checked_sub(first)
                            .and_then(|offset| selection.relay.get(offset))
                            .ok_or(Refusal::Association)?;
                        let member = path
                            .strip_prefix("objects.location.attributes.")
                            .ok_or(Refusal::Representation)?;
                        Ok(format!("{}/location/{member}", occurrence.pointer))
                    })
                    .collect::<Result<_, _>>()?;
                Ok(FreshLinkedRecordResult {
                    source_sha256: String::new(),
                    context_sha256: String::new(),
                    candidate_sha256: String::new(),
                    candidate: output.candidate,
                    roots: Vec::new(),
                    fields: Vec::new(),
                    references: Vec::new(),
                    source_advisories: Vec::new(),
                    context_relocations: Vec::new(),
                    unconverted_source_paths,
                    absent: Vec::new(),
                    empty_collections: Vec::new(),
                })
            },
        )
    }
}

pub(super) const SOURCE: &str = "proxy";
pub(super) const TARGETS: &[&str] = &[
    "container",
    "ecspect.target",
    "entity.target",
    "event.ecspect.user_source_observation",
    "file",
    "group",
    "organization",
    "orchestrator",
    "related",
];

pub(super) fn descriptions(
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let source = &reference["classes"][class]["attributes"][SOURCE];
    let description = source["description"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| invalid("Missing pinned OCSF Proxy root description"))?;
    Ok(BTreeMap::from([(SOURCE.into(), description.into())]))
}
