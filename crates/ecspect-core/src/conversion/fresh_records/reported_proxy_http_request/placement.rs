//! Distinguish the reported primary request from the independently reported proxy request.

use crate::{
    conversion::Refusal,
    packages::transition::edit::Segment,
    raw_document::{Kind, RawNode},
    validation::resolve_pointer,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    Event,
    Proxy,
}

impl Placement {
    pub(crate) const fn declaration(self) -> &'static str {
        match self {
            Self::Event => "reported_event_http_request",
            Self::Proxy => "reported_proxy_http_request",
        }
    }

    pub(crate) const fn role(self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::Proxy => "proxy",
        }
    }

    pub(crate) const fn source(self) -> &'static str {
        match self {
            Self::Event => "http_request",
            Self::Proxy => "proxy_http_request",
        }
    }

    pub(super) const fn source_pointer(self) -> &'static str {
        match self {
            Self::Event => "/http_request",
            Self::Proxy => "/proxy_http_request",
        }
    }

    pub(crate) const fn target(self) -> &'static str {
        match self {
            Self::Event => "ecspect.target.http.request_observation_ref",
            Self::Proxy => "ecspect.target.network.proxy_http_request_ref",
        }
    }

    pub(super) const fn pointer(self) -> &'static str {
        match self {
            Self::Event => "/ecspect/target/http/request_observation_ref",
            Self::Proxy => "/ecspect/target/network/proxy_http_request_ref",
        }
    }

    pub(super) const fn target_segments(self) -> &'static [Segment<'static>] {
        match self {
            Self::Event => &[
                Segment::Key("ecspect"),
                Segment::Key("target"),
                Segment::Key("http"),
                Segment::Key("request_observation_ref"),
            ],
            Self::Proxy => &[
                Segment::Key("ecspect"),
                Segment::Key("target"),
                Segment::Key("network"),
                Segment::Key("proxy_http_request_ref"),
            ],
        }
    }

    pub(crate) const fn binding(self) -> &'static str {
        match self {
            Self::Event => "source_http_request_event",
            Self::Proxy => "network_proxy_http_request",
        }
    }

    pub(super) fn admits_source(self, requirement: Option<&str>) -> bool {
        matches!(requirement, Some("optional"))
            || (self == Self::Event && matches!(requirement, Some("recommended")))
    }

    /// A proxy owner does not claim the primary request. The original
    /// validation plan has already qualified all observed owner links.
    pub(super) fn require_unoccupied(
        self,
        context: RawNode<'_>,
        existing_primary: bool,
    ) -> Result<(), Refusal> {
        if resolve_pointer(context, self.pointer()).is_some() {
            return Err(Refusal::TargetConflict);
        }
        if self == Self::Proxy {
            return Ok(());
        }
        for previous in [
            "/ecspect/target/http/request_native_ref",
            "/ecspect/target/http/request_url_ref",
            "/event/ecspect/http_request_headers",
        ] {
            if resolve_pointer(context, previous).is_some() {
                return Err(Refusal::TargetConflict);
            }
        }
        let Some(http) = context.get("http") else {
            return Ok(());
        };
        let proxy_requests: BTreeSet<_> =
            resolve_pointer(context, "/ecspect/target/http_request_observation")
                .and_then(RawNode::items)
                .into_iter()
                .flatten()
                .filter(|node| node.get("context").and_then(RawNode::string) == Some("proxy"))
                .filter_map(|node| node.get("request_ref").and_then(RawNode::string))
                .collect();
        if http.kind() == Kind::Object {
            let proxy_owner = proxy_requests.contains("/http/request");
            if existing_primary && proxy_owner
                || !existing_primary && http.get("request").is_some() && !proxy_owner
            {
                return Err(Refusal::TargetConflict);
            }
            return Ok(());
        }
        let records = http.items().ok_or(Refusal::ContextShape)?;
        for (index, record) in records.enumerate() {
            if record.get("request").is_some()
                && !proxy_requests.contains(format!("/http/{index}/request").as_str())
            {
                return Err(Refusal::TargetConflict);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, raw_document::RawDocument};

    #[test]
    fn primary_request_can_share_http_with_the_reported_proxy() -> Result<(), Error> {
        for input in [
            br#"{"http":{"response":{"status_code":200}}}"#.as_slice(),
            br#"{
                "http":[{"response":{"status_code":200}},{"request":{"method":"CONNECT"}}],
                "ecspect":{"target":{"http_request_observation":[
                    {"context":"proxy","request_ref":"/http/1/request"}
                ]}}
            }"#,
            br#"{
                "http":{"request":{"method":"CONNECT"}},
                "ecspect":{"target":{"http_request_observation":[
                    {"context":"proxy","request_ref":"/http/request"}
                ]}}
            }"#,
        ] {
            let event = RawDocument::parse(input)?;
            assert!(
                Placement::Event
                    .require_unoccupied(event.root(), false)
                    .is_ok()
            );
        }
        Ok(())
    }

    #[test]
    fn primary_facts_and_wrong_proxy_occurrences_refuse_a_second_event_owner() -> Result<(), Error>
    {
        for input in [
            br#"{"http":{"request":{"method":"GET"}}}"#.as_slice(),
            br#"{
                "http":[{"request":{"method":"GET"}},{"request":{"method":"CONNECT"}}],
                "ecspect":{"target":{"http_request_observation":[
                    {"context":"proxy","request_ref":"/http/1/request"}
                ]}}
            }"#,
            br#"{"event":{"ecspect":{"http_request_headers":[]}}}"#,
            br#"{"ecspect":{"target":{"http":{"request_observation_ref":"/event"}}}}"#,
        ] {
            let event = RawDocument::parse(input)?;
            assert!(matches!(
                Placement::Event.require_unoccupied(event.root(), false),
                Err(Refusal::TargetConflict)
            ));
            assert!(
                Placement::Proxy
                    .require_unoccupied(event.root(), false)
                    .is_ok()
            );
        }
        Ok(())
    }
}
