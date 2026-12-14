//! Use an explicit native endpoint as authority for a reported proxy port.
use super::{Error, RawNode, Value, is_reported_identity, is_reported_type};
use super::{network_proxy_reported_context, proxy_chain_provider};
use serde_json::json;
use std::net::IpAddr;

#[derive(Clone, Copy)]
pub(in crate::conversion) enum EndpointOwner {
    Source,
    Destination,
}

impl EndpointOwner {
    fn scope(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Destination => "destination",
        }
    }
}

fn port(node: RawNode<'_>) -> Option<u16> {
    node.number()
        .and_then(|number| number.as_u64())
        .and_then(|number| u16::try_from(number).ok())
}

fn ip(node: RawNode<'_>) -> Option<IpAddr> {
    node.string().and_then(|value| value.parse().ok())
}

fn mac(node: RawNode<'_>) -> Option<[u8; 6]> {
    let value = node.string()?;
    let separator = match value.as_bytes().get(2)? {
        b':' => ':',
        b'-' => '-',
        _ => return None,
    };
    let mut octets = value.split(separator);
    let mut bytes = [0; 6];
    for byte in &mut bytes {
        let octet = octets.next()?;
        if octet.len() != 2 || !octet.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        *byte = u8::from_str_radix(octet, 16).ok()?;
    }
    octets.next().is_none().then_some(bytes)
}

pub(super) fn native_proxy(
    proxy: RawNode<'_>,
    original: RawNode<'_>,
    owner: EndpointOwner,
    related: usize,
    observation: usize,
) -> Result<(Value, Value), Error> {
    let allowed = [
        "hostname",
        "name",
        "ip",
        "mac",
        "port",
        "network_scope",
        "network_scope_id",
        "proxy_endpoint",
        "fingerprints",
        "namespace_pid",
        "container",
        "owner",
    ];
    if proxy.members().is_some_and(|mut fields| {
        fields.any(|(name, _)| {
            !allowed.contains(&name)
                && !super::proxy_chain_address::ATTACHMENTS.contains(&name)
                && !proxy_chain_provider::handles(name)
                && !is_reported_identity(name)
                && !network_proxy_reported_context::handles(name)
                && !is_reported_type(name)
        })
    }) {
        return Err(Error::Invalid(
            "proxy has members outside the native endpoint layout".into(),
        ));
    }
    let scope = owner.scope();
    let endpoint = original
        .get(scope)
        .ok_or_else(|| Error::Invalid(format!("original /{scope} endpoint is absent")))?;
    let mut observed = json!({
        "source_kind": "network_endpoint",
        "native_scope": scope,
        "native_ref": format!("/{scope}"),
        "proxy_source_ref": format!("/related/{related}")
    });
    let raw_ip = proxy.get("ip");
    let hostname = proxy.get("hostname");
    let raw_mac = proxy.get("mac");
    if let Some(raw_port) = proxy.get("port") {
        let reported = port(raw_port).ok_or_else(|| {
            Error::Invalid("reported proxy port must be an unsigned 16-bit integer".into())
        })?;
        if endpoint.get("port").and_then(port) != Some(reported) {
            return Err(Error::Invalid(format!(
                "reported proxy port differs from /{scope}/port"
            )));
        }
        if raw_ip.is_none() && hostname.is_none() {
            return Err(Error::Invalid(
                "a port requires an original IP or hostname witness".into(),
            ));
        }
        observed["port_ref"] = json!(format!("/{scope}/port"));
    }
    if raw_ip.is_none() && hostname.is_none() && raw_mac.is_none() {
        return Err(Error::Invalid(
            "a proxy endpoint association requires an address witness".into(),
        ));
    }
    if let Some(value) = raw_ip {
        let expected =
            ip(value).ok_or_else(|| Error::Invalid("invalid reported proxy IP".into()))?;
        if endpoint.get("ip").and_then(ip) != Some(expected) {
            return Err(Error::Invalid(format!(
                "reported proxy IP differs from /{scope}/ip"
            )));
        }
        observed["ip_ref"] = json!(format!("/{scope}/ip"));
    }
    if let Some(value) = hostname {
        let expected = value
            .string()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::Invalid("invalid reported proxy hostname".into()))?;
        if endpoint.get("domain").and_then(RawNode::string) != Some(expected) {
            return Err(Error::Invalid(format!(
                "reported proxy hostname differs from /{scope}/domain"
            )));
        }
        observed["hostname_ref"] = json!(format!("/{scope}/domain"));
    }
    if let Some(value) = raw_mac {
        let expected =
            mac(value).ok_or_else(|| Error::Invalid("invalid reported MAC-48".into()))?;
        if endpoint.get("mac").and_then(mac) != Some(expected) {
            return Err(Error::Invalid(format!(
                "reported proxy MAC differs from /{scope}/mac"
            )));
        }
        observed["mac_ref"] = json!(format!("/{scope}/mac"));
    }
    let mut record = json!({"ecspect": {"proxy": {
        "context": "proxy_address", "layout": "native_endpoint",
        "endpoint_observation_ref": format!("/ecspect/target/endpoint_observation/{observation}")
    }}});
    if let Some(name) = proxy.get("name") {
        let name = name
            .string()
            .filter(|text| !text.is_empty())
            .ok_or_else(|| Error::Invalid("invalid reported proxy name".into()))?;
        record["ecspect"]["proxy"]["reported_name"] = json!(name);
    }
    Ok((record, observed))
}
