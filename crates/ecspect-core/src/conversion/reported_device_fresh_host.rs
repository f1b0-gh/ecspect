//! Create only the native identity carriers explicitly reported by Config State.

use super::{Refusal, reported_device_bootstrap::bind_existing_host};
use crate::{
    packages::transition::edit::{self, LocatedEdit, Segment},
    raw_document::{RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::{Map, Value, json};
use std::net::IpAddr;

pub(crate) fn bind_or_construct_host(
    native: &ValidationPlan,
    device: RawNode<'_>,
    context: &RawDocument<'_>,
) -> Result<Option<String>, Refusal> {
    let root = context.root();
    if root.get("host").is_some() {
        return bind_existing_host(native, device, context);
    }
    if native
        .validate_fresh_context(context, Some("host"))
        .diagnostics
        .iter()
        .any(|item| item.diagnostic.code != "required" || item.diagnostic.path != "/host")
    {
        return Err(Refusal::TargetInvalid);
    }
    let mut host = Map::new();
    for (source, target) in [("uid", "id"), ("hostname", "hostname"), ("name", "name")] {
        if let Some(value) = text(device, source)? {
            host.insert(target.into(), json!(value));
        }
    }
    if let Some(ip) = text(device, "ip")? {
        ip.parse::<IpAddr>().map_err(|_| Refusal::SourceValue)?;
        host.insert("ip".into(), json!([ip]));
    }
    let mut identity = Map::new();
    let new_cloud = if let Some(instance) = text(device, "instance_uid")? {
        identity.insert("cloud_ref".into(), json!("/cloud"));
        identity.insert("instance_uid_ref".into(), json!("/cloud/instance/id"));
        match root.get("cloud") {
            None => Some(json!({"instance":{"id":instance}})),
            Some(_)
                if resolve_pointer(root, "/cloud/instance/id").and_then(RawNode::string)
                    == Some(instance) =>
            {
                None
            }
            Some(_) => return Err(Refusal::TargetConflict),
        }
    } else {
        None
    };
    let new_interface = plan_interface(root, device, &mut identity)?;
    if !identity.is_empty() {
        host.insert("ecspect".into(), json!({"identity":[identity]}));
    }
    if host.is_empty() {
        return Err(Refusal::SourceValue);
    }
    let host = json_document(&Value::Object(host))?;
    let cloud = new_cloud.as_ref().map(json_document).transpose()?;
    let interface = new_interface.as_ref().map(json_document).transpose()?;
    let host = RawDocument::parse(host.as_bytes()).map_err(|_| Refusal::Representation)?;
    let cloud = cloud
        .as_deref()
        .map(|value| RawDocument::parse(value.as_bytes()))
        .transpose()
        .map_err(|_| Refusal::Representation)?;
    let interface = interface
        .as_deref()
        .map(|value| RawDocument::parse(value.as_bytes()))
        .transpose()
        .map_err(|_| Refusal::Representation)?;
    let mut edits = vec![LocatedEdit {
        value: host.root(),
        target: &[Segment::Key("host")],
    }];
    if let Some(cloud) = &cloud {
        edits.push(LocatedEdit {
            value: cloud.root(),
            target: &[Segment::Key("cloud")],
        });
    }
    let interface_path = [Segment::Key("entity"), Segment::Key("target")];
    let appends = interface.as_ref().map(|row| LocatedEdit {
        value: row.root(),
        target: &interface_path,
    });
    let staged = edit::render_at_and_append_objects(root, &edits, appends.as_slice())
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)?;
    let document = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::Representation)?;
    bind_existing_host(native, device, &document)
}

fn plan_interface(
    root: RawNode<'_>,
    device: RawNode<'_>,
    identity: &mut Map<String, Value>,
) -> Result<Option<Value>, Refusal> {
    let uid = text(device, "interface_uid")?;
    let name = text(device, "interface_name")?;
    if uid.is_none() && name.is_none() {
        return Ok(None);
    }
    let prior = resolve_pointer(root, "/entity/target");
    let (target, create) = match prior {
        None => ("/entity/target/0".into(), true),
        Some(row) if row.members().is_some() => {
            if ![("id", uid), ("name", name)]
                .into_iter()
                .all(|(field, value)| {
                    value.is_none_or(|text| row.get(field).and_then(RawNode::string) == Some(text))
                })
            {
                return Err(Refusal::TargetConflict);
            }
            ("/entity/target".into(), false)
        }
        Some(rows) => {
            let count = rows.items().ok_or(Refusal::TargetConflict)?.len();
            if count >= 4096 {
                return Err(Refusal::OutputLimit);
            }
            (format!("/entity/target/{count}"), true)
        }
    };
    let mut record = json!({
        "ecspect":{"context":{"role":"network_interface"},"network_interface":{"source":{}}}
    });
    identity.insert("interface_ref".into(), json!(target));
    for (key, fact, evidence, link) in [
        ("id", uid, "interface_uid_ref", "uid_ref"),
        ("name", name, "interface_name_ref", "name_ref"),
    ] {
        if let Some(fact) = fact {
            let reference = json!(format!("{target}/{key}"));
            identity.insert(evidence.into(), reference.clone());
            record[key] = json!(fact);
            record["ecspect"]["network_interface"]["source"][link] = reference;
        }
    }
    Ok(create.then_some(record))
}

fn text<'a>(device: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    device
        .get(field)
        .map(|value| {
            value
                .string()
                .filter(|text| !text.trim().is_empty())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}

fn json_document(value: &Value) -> Result<String, Refusal> {
    serde_json::to_string(value).map_err(|_| Refusal::Representation)
}
