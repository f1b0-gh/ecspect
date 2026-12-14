//! Bind reported Tunnel ports to the same explicit interface in both contexts.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
    validation::resolve_pointer,
};
use std::net::IpAddr;

const TUNNEL: &str = "/event/ecspect/tunnel";
const METADATA: &str = "/ecspect/network_interface";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Owner<'a> {
    Inline,
    Linked(&'a str),
}

pub(super) fn bind<'a>(
    source: RawNode<'_>,
    original: RawNode<'_>,
    staged: RawNode<'a>,
) -> Result<Owner<'a>, Refusal> {
    // Both contexts must have passed native validation before interpreting references.
    if source.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    let before = selected(original)?;
    let after = selected(staged)?;
    if before != after
        || !stable_references(original, staged, after)
        || !witnesses(source, original, before)?
        || !witnesses(source, staged, after)?
    {
        return Err(Refusal::Association);
    }
    Ok(after)
}

fn stable_references(original: RawNode<'_>, staged: RawNode<'_>, owner: Owner<'_>) -> bool {
    let (path, fields): (&str, &[&str]) = match owner {
        Owner::Inline => (
            "/event/ecspect/tunnel/interface",
            &[
                "/binding",
                "/native_ref",
                "/uid_ref",
                "/uid_numeric_ref",
                "/name_ref",
                "/ip_ref",
                "/mac_ref",
                "/hostname_ref",
                "/namespace",
            ],
        ),
        Owner::Linked(path) => (
            path,
            &[
                "/id",
                "/name",
                "/raw/uid_numeric",
                "/ecspect/network_interface/namespace",
                "/ecspect/network_interface/source",
            ],
        ),
    };
    let Some(from) = resolve_pointer(original, path) else {
        return false;
    };
    let Some(to) = resolve_pointer(staged, path) else {
        return false;
    };
    fields.iter().all(
        |field| match (resolve_pointer(from, field), resolve_pointer(to, field)) {
            (None, None) => true,
            (Some(from), Some(to)) => from.same_value(to),
            _ => false,
        },
    )
}

fn selected(root: RawNode<'_>) -> Result<Owner<'_>, Refusal> {
    let tunnel = resolve_pointer(root, TUNNEL).ok_or(Refusal::Association)?;
    match (tunnel.get("interface"), tunnel.get("interface_ref")) {
        (Some(inline), None) if inline.kind() == Kind::Object => Ok(Owner::Inline),
        (None, Some(reference)) => {
            let pointer = reference.string().ok_or(Refusal::Association)?;
            let indexed = pointer.strip_prefix("/entity/target/").and_then(|part| {
                part.parse::<usize>()
                    .ok()
                    .filter(|index| index.to_string() == part)
            });
            if pointer != "/entity/target" && indexed.is_none() {
                return Err(Refusal::Association);
            }
            let target = resolve_pointer(root, pointer).ok_or(Refusal::Association)?;
            if resolve_pointer(target, "/ecspect/context/role").and_then(RawNode::string)
                != Some("network_interface")
            {
                return Err(Refusal::Association);
            }
            Ok(Owner::Linked(pointer))
        }
        _ => Err(Refusal::Association),
    }
}

fn witnesses(source: RawNode<'_>, root: RawNode<'_>, owner: Owner<'_>) -> Result<bool, Refusal> {
    let target = match owner {
        Owner::Inline => resolve_pointer(root, "/event/ecspect/tunnel/interface"),
        Owner::Linked(pointer) => resolve_pointer(root, pointer),
    }
    .ok_or(Refusal::Association)?;
    let (metadata, refs) = match owner {
        Owner::Inline => (target, target),
        Owner::Linked(_) => {
            let data = resolve_pointer(target, METADATA).ok_or(Refusal::Association)?;
            (data, data.get("source").ok_or(Refusal::Association)?)
        }
    };
    let via_ref = |key| {
        refs.get(key)
            .and_then(RawNode::string)
            .and_then(|pointer| resolve_pointer(root, pointer))
    };
    let mut matched = false;
    for (field, reference) in [
        ("uid", "uid_ref"),
        ("name", "name_ref"),
        ("ip", "ip_ref"),
        ("mac", "mac_ref"),
        ("hostname", "hostname_ref"),
    ] {
        let Some(value) = source.get(field) else {
            continue;
        };
        let value = value.string().ok_or(Refusal::SourceValue)?;
        let selected = match (owner, field) {
            (Owner::Linked(pointer), "uid" | "name") => {
                let key = if field == "uid" { "id" } else { field };
                let path = refs.get(reference).and_then(RawNode::string);
                if path
                    .and_then(|path| path.strip_prefix(pointer))
                    .and_then(|leaf| leaf.strip_prefix('/'))
                    != Some(key)
                {
                    return Ok(false);
                }
                target.get(key)
            }
            (Owner::Linked(_), "mac") => metadata.get(field),
            _ => via_ref(reference),
        };
        let Some(expected) = selected.and_then(RawNode::string) else {
            return Ok(false);
        };
        let equal = match field {
            "ip" => value
                .parse::<IpAddr>()
                .ok()
                .zip(expected.parse::<IpAddr>().ok())
                .is_some_and(|(left, right)| left == right),
            "mac" => value.eq_ignore_ascii_case(expected),
            _ => value == expected,
        };
        if value.is_empty() || !equal {
            return Ok(false);
        }
        matched = true;
    }
    if let Some(namespace) = source.get("namespace") {
        let namespace = namespace.string().ok_or(Refusal::SourceValue)?;
        if metadata.get("namespace").and_then(RawNode::string) != Some(namespace) {
            return Ok(false);
        }
    }
    if let Some(number) = source.get("uid_numeric") {
        if source.get("uid").is_none() {
            return Err(Refusal::SourceValue);
        }
        let number = number
            .number()
            .and_then(|number| number.as_i64())
            .ok_or(Refusal::SourceValue)?;
        let target = match owner {
            Owner::Inline => via_ref("uid_numeric_ref")
                .and_then(RawNode::string)
                .and_then(|text| text.parse::<i64>().ok()),
            Owner::Linked(_) => resolve_pointer(target, "/raw/uid_numeric")
                .and_then(RawNode::number)
                .and_then(|number| number.as_i64()),
        };
        if target != Some(number) {
            return Ok(false);
        }
    }
    Ok(matched)
}

#[cfg(test)]
#[path = "reported_tunnel_interface_owner_tests.rs"]
mod tests;
