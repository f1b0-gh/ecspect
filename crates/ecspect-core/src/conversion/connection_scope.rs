//! Admitted source and target owners for OCSF network connection records.

pub(crate) const EVIDENCE_OWNER: &str = "ecspect.target.query.source_evidence";
pub(crate) const EVIDENCE_LINK: &str = "discovery_evidence_connection_info";
pub(super) const UNCLASSIFIED_CONNECTION: &str = "records/connection_unclassified";

#[derive(Clone, Copy)]
pub(super) enum EndpointlessSource {
    Query,
    Remediation,
}

impl EndpointlessSource {
    pub(super) fn class(self) -> &'static str {
        match self {
            Self::Query => "network_connection_query",
            Self::Remediation => "network_remediation_activity",
        }
    }

    pub(super) fn selection(self, activity: u64) -> Option<(&'static str, Option<&'static str>)> {
        if matches!(activity, 0 | 99) {
            return Some((UNCLASSIFIED_CONNECTION, None));
        }
        match (self, activity) {
            (Self::Query, 1) => Some(("states/connection_state", None)),
            (Self::Remediation, 1..=6) => {
                let action = ["isolate", "evict", "restore", "harden", "detect", "deceive"]
                    .get(usize::try_from(activity - 1).ok()?)?;
                Some(("events/response/remediation", Some(action)))
            }
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConnectionScope {
    pub source: &'static str,
    pub network: &'static str,
    pub observation: &'static str,
    pub connection_role: &'static str,
    pub session_role: &'static str,
}

const PRINCIPAL: ConnectionScope = ConnectionScope {
    source: "connection_info",
    network: "network",
    observation: "ecspect.target.connection_observation",
    connection_role: "connection",
    session_role: "session",
};

const PROXY: ConnectionScope = ConnectionScope {
    source: "proxy_connection_info",
    network: "ecspect.target.proxy_connection_network",
    observation: "event.ecspect.proxy_connection_observation",
    connection_role: "proxy_connection",
    session_role: "proxy_session",
};

const EVIDENCE: ConnectionScope = ConnectionScope {
    source: "query_evidence.connection_info",
    ..PRINCIPAL
};

impl ConnectionScope {
    pub fn is_proxy(&self) -> bool {
        self.source == PROXY.source
    }

    pub(crate) fn is_evidence(&self) -> bool {
        self.source == EVIDENCE.source
    }

    pub(super) fn endpointless_source(&self, class: &str) -> Option<EndpointlessSource> {
        if self.source != PRINCIPAL.source {
            return None;
        }
        match class {
            "network_connection_query" => Some(EndpointlessSource::Query),
            "network_remediation_activity" => Some(EndpointlessSource::Remediation),
            _ => None,
        }
    }

    pub(crate) fn is_endpointless(&self, class: &str) -> bool {
        self.endpointless_source(class).is_some()
    }

    pub fn has_proxy_source(&self, reference: &serde_json::Value, class: &str) -> bool {
        let attribute = &reference["classes"][class]["attributes"]["proxy"];
        self.is_proxy()
            && attribute["type"] == "object_t"
            && attribute["object_type"] == "network_proxy"
            && attribute["is_array"] != true
    }

    pub fn select(source: &str, network: &str, observation: &str) -> Option<Self> {
        let scope = match source {
            "connection_info" => PRINCIPAL,
            "proxy_connection_info" => PROXY,
            "query_evidence.connection_info" => EVIDENCE,
            _ => return None,
        };
        (scope.network == network && scope.observation == observation).then_some(scope)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_scopes_require_the_exact_source_carrier_and_observation() {
        for (expected, other) in [(PRINCIPAL, PROXY), (PROXY, PRINCIPAL)] {
            let source = expected.source;
            let network = expected.network;
            let observation = expected.observation;
            assert_eq!(
                ConnectionScope::select(source, network, observation),
                Some(expected)
            );
            assert_eq!(
                ConnectionScope::select(other.source, network, observation),
                None
            );
            assert_eq!(
                ConnectionScope::select(source, other.network, observation),
                None
            );
            assert_eq!(
                ConnectionScope::select(source, network, other.observation),
                None
            );
        }
        assert_eq!(
            ConnectionScope::select("proxy", PROXY.network, PROXY.observation),
            None
        );
    }
}
