//! Prepare shared Proxy codecs and the exact native ownership rules for each route.
use super::{
    ProxyChainInput, proxy_chain_address::ReportedProxyPlans,
    reported_proxy_registry_configuration::Configuration,
};
use crate::{
    Error,
    conversion::{
        ProxyDirectoryFields, ProxyManagerAttachments, Refusal,
        network_proxy_reported_context_attachments::ReportedAttachments,
        network_proxy_reported_owner_groups::ReportedOwnerGroups,
        network_proxy_reported_owner_organization::ReportedOwnerOrganization,
    },
    validation::ValidationPlan,
};
use serde_json::Value;

pub(super) struct Plans {
    pub(super) input: ProxyChainInput,
    attachments: ReportedAttachments,
    organization: ReportedOwnerOrganization,
    routes: Vec<Ownership>,
}

struct Ownership {
    groups: ReportedOwnerGroups,
    directory: ProxyDirectoryFields,
    managers: ProxyManagerAttachments,
}

impl Plans {
    pub(super) fn compile(
        configuration: Configuration,
        reference: &Value,
        class: &str,
        targets: &[ValidationPlan],
    ) -> Result<Self, Error> {
        if targets.is_empty() {
            return Err(Error::Invalid(
                "Reported Proxy requires a selected native route".into(),
            ));
        }
        let input =
            ProxyChainInput::compile_with_fingerprint(reference, &configuration.fingerprint)?;
        let attachments = ReportedAttachments::compile(configuration.attachments, reference)?;
        let organization =
            ReportedOwnerOrganization::compile(configuration.organizations, reference)?;
        let routes = targets
            .iter()
            .map(|native| {
                let groups = ReportedOwnerGroups::compile_with_credentials(
                    configuration.groups.clone(),
                    configuration.credentials.uid.clone(),
                    configuration.credentials.programmatic.clone(),
                    reference,
                    class,
                    native,
                )?;
                let directory = ProxyDirectoryFields::compile(
                    configuration.directory.clone(),
                    reference,
                    native,
                )?;
                let managers = ProxyManagerAttachments::compile(
                    configuration.groups.clone(),
                    configuration.credentials.uid.clone(),
                    configuration.credentials.programmatic.clone(),
                    reference,
                    class,
                    native,
                )?;
                Ok(Ownership {
                    groups,
                    directory,
                    managers,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(Self {
            input,
            attachments,
            organization,
            routes,
        })
    }

    pub(super) fn route(&self, index: usize) -> Result<ReportedProxyPlans<'_>, Refusal> {
        let ownership = self.routes.get(index).ok_or(Refusal::Association)?;
        Ok(ReportedProxyPlans {
            attachments: &self.attachments,
            owner_groups: Some(&ownership.groups),
            owner_organization: Some(&self.organization),
            directory: Some(&ownership.directory),
            manager_attachments: Some(&ownership.managers),
        })
    }
}
