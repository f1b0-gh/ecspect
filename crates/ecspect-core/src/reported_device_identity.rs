//! The identity comparison shared by reported Device projections.

use crate::raw_document::RawNode;
use std::net::IpAddr;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Witness {
    Uid,
    Hostname,
    Name,
    Ip,
    InstanceUid,
    InterfaceUid,
    InterfaceName,
}

impl Witness {
    const ALL: [(Self, &'static str); 7] = [
        (Self::Uid, "uid"),
        (Self::Hostname, "hostname"),
        (Self::Name, "name"),
        (Self::Ip, "ip"),
        (Self::InstanceUid, "instance_uid"),
        (Self::InterfaceUid, "interface_uid"),
        (Self::InterfaceName, "interface_name"),
    ];
}

#[derive(Debug, Eq, PartialEq)]
pub enum IdentityError {
    Missing,
    Invalid(&'static str),
    Conflict(&'static str),
}

/// Owners resolved by the selected native validation plan. Cloud and interface
/// owners must come from that host's declared identity links.
pub struct IdentityOwners<'a> {
    pub host: RawNode<'a>,
    pub cloud: Option<RawNode<'a>>,
    pub interface: Option<RawNode<'a>>,
}

enum Evidence<'a> {
    Text(&'a str),
    Ip(IpAddr),
}

/// Require at least one reported witness. Every supplied witness must match
/// its own typed carrier on this occurrence, even if another witness matches.
pub fn match_existing(
    source: RawNode<'_>,
    owners: &IdentityOwners<'_>,
) -> Result<(), IdentityError> {
    if source.members().is_none() {
        return Err(IdentityError::Invalid("device"));
    }
    let mut found = false;
    for (witness, label) in Witness::ALL {
        let Some(value) = source.get(label) else {
            continue;
        };
        let raw = value
            .string()
            .filter(|text| !text.trim().is_empty())
            .ok_or(IdentityError::Invalid(label))?;
        let evidence = if witness == Witness::Ip {
            Evidence::Ip(raw.parse().map_err(|_| IdentityError::Invalid(label))?)
        } else {
            Evidence::Text(raw)
        };
        let target = match witness {
            Witness::Uid => owners.host.get("id"),
            Witness::Hostname => owners.host.get("hostname"),
            Witness::Name => owners.host.get("name"),
            Witness::Ip => owners.host.get("ip"),
            Witness::InstanceUid => owners
                .cloud
                .and_then(|owner| owner.get("instance"))
                .and_then(|instance| instance.get("id")),
            Witness::InterfaceUid => owners.interface.and_then(|owner| owner.get("id")),
            Witness::InterfaceName => owners.interface.and_then(|owner| owner.get("name")),
        };
        if !target.is_some_and(|node| matches_evidence(&evidence, node)) {
            return Err(IdentityError::Conflict(label));
        }
        found = true;
    }
    if found {
        Ok(())
    } else {
        Err(IdentityError::Missing)
    }
}

fn matches_evidence(evidence: &Evidence<'_>, target: RawNode<'_>) -> bool {
    match evidence {
        Evidence::Text(raw) => target.string() == Some(raw),
        Evidence::Ip(address) => {
            let matches_ip =
                |node: RawNode<'_>| node.string().and_then(|ip| ip.parse().ok()) == Some(*address);
            matches_ip(target)
                || target
                    .items()
                    .is_some_and(|mut items| items.any(matches_ip))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, raw_document::RawDocument};

    fn check(
        source: &str,
        host: &str,
        cloud: Option<&str>,
        interface: Option<&str>,
    ) -> Result<Result<(), IdentityError>, Error> {
        let source = RawDocument::parse(source.as_bytes())?;
        let host = RawDocument::parse(host.as_bytes())?;
        let cloud = cloud
            .map(|raw| RawDocument::parse(raw.as_bytes()))
            .transpose()?;
        let interface = interface
            .map(|raw| RawDocument::parse(raw.as_bytes()))
            .transpose()?;
        Ok(match_existing(
            source.root(),
            &IdentityOwners {
                host: host.root(),
                cloud: cloud.as_ref().map(RawDocument::root),
                interface: interface.as_ref().map(RawDocument::root),
            },
        ))
    }

    #[test]
    fn each_witness_can_identify_the_selected_owner() -> Result<(), Error> {
        let host =
            r#"{"id":"uid","hostname":"dns","name":"label","ip":["2001:db8::1","192.0.2.5"]}"#;
        let cloud = Some(r#"{"instance":{"id":"instance"}}"#);
        let interface = Some(r#"{"id":"interface","name":"eth0"}"#);
        for source in [
            r#"{"uid":"uid"}"#,
            r#"{"hostname":"dns"}"#,
            r#"{"name":"label"}"#,
            r#"{"ip":"2001:0db8:0:0:0:0:0:1"}"#,
            r#"{"instance_uid":"instance"}"#,
            r#"{"interface_uid":"interface"}"#,
            r#"{"interface_name":"eth0"}"#,
            r#"{"uid":"uid","ip":"192.0.2.5","interface_uid":"interface","interface_name":"eth0"}"#,
        ] {
            assert_eq!(check(source, host, cloud, interface)?, Ok(()));
        }
        Ok(())
    }

    #[test]
    fn same_text_in_a_different_carrier_or_a_partial_match_is_refused() -> Result<(), Error> {
        let host = r#"{"id":"uid","hostname":"dns","name":"label"}"#;
        let cloud = Some(r#"{"instance":{"id":"different"}}"#);
        let interface = Some(r#"{"id":"eth0","name":"actual-name"}"#);
        for (source, expected) in [
            (r#"{"hostname":"label"}"#, "hostname"),
            (r#"{"name":"dns"}"#, "name"),
            (r#"{"uid":"uid","instance_uid":"uid"}"#, "instance_uid"),
            (r#"{"uid":"uid","interface_name":"eth0"}"#, "interface_name"),
            (r#"{"instance_uid":"uid"}"#, "instance_uid"),
            (r#"{"ip":"192.0.2.14"}"#, "ip"),
        ] {
            assert_eq!(
                check(source, host, cloud, interface)?,
                Err(IdentityError::Conflict(expected))
            );
        }
        assert_eq!(
            check(r#"{"interface_uid":"eth0"}"#, host, cloud, None)?,
            Err(IdentityError::Conflict("interface_uid"))
        );
        Ok(())
    }

    #[test]
    fn blank_wrong_type_null_and_absent_witnesses_are_refused() -> Result<(), Error> {
        for (source, expected) in [
            (r#"{"uid":" "}"#, IdentityError::Invalid("uid")),
            (r#"{"uid":null}"#, IdentityError::Invalid("uid")),
            (r#"{"uid":2}"#, IdentityError::Invalid("uid")),
            (r#"{"ip":"192.0.2.999"}"#, IdentityError::Invalid("ip")),
            (r#"{"uid_numeric":2}"#, IdentityError::Missing),
            (r#"{}"#, IdentityError::Missing),
        ] {
            assert_eq!(check(source, r#"{"id":"uid"}"#, None, None)?, Err(expected));
        }
        Ok(())
    }
}
