//! Populate facts owned by the selected relay occurrences in a staged chain.
use super::{
    Refusal, network_proxy_reported_agents::ReportedAgents,
    network_proxy_reported_hardware::ReportedHardware,
    network_proxy_reported_location::ReportedLocation,
};
use crate::{
    Error, network_proxy_reported_autonomous_system,
    network_proxy_reported_os::ReportedOs,
    raw_document::{RawDocument, RawNode},
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    os: Value,
    hardware: Value,
    location: Value,
    agents: Value,
}

pub struct ReportedAttachments {
    os: ReportedOs,
    hardware: ReportedHardware,
    location: ReportedLocation,
    agents: ReportedAgents,
}

pub struct AttachedChain {
    pub candidate: String,
    pub excluded: Vec<(usize, String)>,
}

impl ReportedAttachments {
    pub fn compile(projection: Value, reference: &Value) -> Result<Self, Error> {
        let projection: Declaration = serde_json::from_value(projection)?;
        Ok(Self {
            os: ReportedOs::compile(projection.os, reference)?,
            hardware: ReportedHardware::compile(projection.hardware, reference)?,
            location: ReportedLocation::compile(projection.location, reference)?,
            agents: ReportedAgents::compile(projection.agents, reference)?,
        })
    }

    pub fn project(
        &self,
        candidate: Value,
        first_index: usize,
        relays: &[RawNode<'_>],
    ) -> Result<AttachedChain, Refusal> {
        self.project_with_writer(candidate, first_index, relays, |candidate| {
            serde_json::to_string(candidate).map_err(|_| Refusal::Representation)
        })
    }

    pub fn project_with_writer(
        &self,
        mut candidate: Value,
        first_index: usize,
        relays: &[RawNode<'_>],
        write: impl FnOnce(&Value) -> Result<String, Refusal>,
    ) -> Result<AttachedChain, Refusal> {
        let end = first_index
            .checked_add(relays.len())
            .ok_or(Refusal::OutputLimit)?;
        for (index, relay) in (first_index..end).zip(relays.iter().copied()) {
            let related = candidate
                .get_mut("related")
                .and_then(Value::as_array_mut)
                .and_then(|rows| rows.get_mut(index))
                .ok_or(Refusal::Association)?;
            if related
                .pointer("/ecspect/proxy/context")
                .and_then(Value::as_str)
                != Some("proxy_address")
            {
                return Err(Refusal::Association);
            }
            network_proxy_reported_autonomous_system::attach(relay, related)?;
            self.os.attach(relay, related)?;
            candidate = self.hardware.append(candidate, relay, index)?;
            candidate = self.agents.append(candidate, relay, index)?;
        }

        // Raw location projection is last so exact decimal lexemes never pass through Value.
        let mut candidate = write(&candidate)?;
        let mut excluded = Vec::new();
        for (index, relay) in (first_index..end).zip(relays.iter().copied()) {
            if relay.get("location").is_none() {
                continue;
            }
            let event =
                RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            let projected = self.location.project(&event, relay, index)?;
            excluded.extend(projected.excluded.into_iter().map(|path| (index, path)));
            candidate = projected.candidate;
        }
        Ok(AttachedChain {
            candidate,
            excluded,
        })
    }
}
