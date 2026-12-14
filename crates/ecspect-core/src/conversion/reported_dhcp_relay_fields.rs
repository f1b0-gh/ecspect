//! Construct facts for one typed relay after its native occurrence has been allocated.
use crate::{
    Error,
    conversion::Refusal,
    json_number::ExactDecimal,
    raw_document::{Kind, RawNode},
};
use serde_json::{Map, Value, json};
use std::net::IpAddr;

use crate::conversion::reported_interface_port_projection as ports;
#[path = "reported_interface_type.rs"]
mod ty;

const META: &str = "/ecspect/network_interface";
const SOURCE: &str = "/ecspect/network_interface/source";
const MEMBERS: &[&str] = &[
    "uid",
    "uid_numeric",
    "name",
    "ip",
    "hostname",
    "mac",
    "namespace",
    "subnet_prefix",
    "type",
    "type_id",
    "open_ports",
];

pub(super) struct Addresses<'a> {
    pub(super) ip: Option<String>,
    pub(super) hostname: Option<&'a str>,
}

pub(super) struct AddressReferences<'a> {
    pub(super) ip: Option<&'a str>,
    pub(super) hostname: Option<&'a str>,
}

pub(super) struct Output {
    pub(super) interface: Value,
    pub(super) fields: Vec<(String, String)>,
    pub(super) unconverted: Vec<String>,
    pub(super) empty_ports: bool,
}

pub(super) struct Fields {
    ports: ports::Slots,
    ty: ty::Rule,
}

impl Fields {
    pub(super) fn compile(rule: &Value) -> Result<Self, Error> {
        let identity = &rule["identity"];
        let values = &rule["values"];
        if identity["any_of"] != json!(["uid", "name", "ip", "hostname", "mac"])
            || identity["uid_numeric"] != json!({"target":"raw.uid_numeric","requires":["uid"]})
            || identity["mac"]["target"] != "ecspect.network_interface.mac"
            || values["namespace"]["target"] != "ecspect.network_interface.namespace"
            || values["type"]["separate_label"]
                != "entity.target.ecspect.network_interface.source.reported_type"
            || values["subnet_prefix"]
                != json!({
                    "signed_long":"ecspect.network_interface.subnet_prefix",
                    "exact_decimal":"ecspect.network_interface.subnet_prefix_decimal",
                })
            || rule["ports"]["source"] != "open_ports"
            || rule["ports"]["target"] != "ecspect.network_interface.open_ports"
        {
            return Err(Error::Invalid(
                "Unexpected DHCP relay field placement".into(),
            ));
        }
        for (field, rule, value, slot) in [
            ("uid", identity, "id", "uid_ref"),
            ("name", identity, "name", "name_ref"),
            ("ip", identity, "related.ip", "ip_ref"),
            ("hostname", identity, "related.hosts", "hostname_ref"),
            ("type", values, "sub_type", "type_label_ref"),
            ("type_id", values, "sub_type", "type_kind_ref"),
        ] {
            if rule[field]["value"] != value
                || rule[field]["reference"] != format!("ecspect.network_interface.source.{slot}")
            {
                return Err(Error::Invalid(format!(
                    "Unexpected DHCP relay placement for {field}"
                )));
            }
        }
        Ok(Self {
            ports: ports::Slots::compile(rule["ports"]["fields"].clone())?,
            ty: ty::Rule::compile(&values["type_id"])?,
        })
    }

    pub(super) fn addresses<'a>(&self, source: RawNode<'a>) -> Result<Addresses<'a>, Refusal> {
        let ip = text(source, "ip")?
            .map(|value| {
                value
                    .trim()
                    .parse::<IpAddr>()
                    .map(|ip| ip.to_string())
                    .map_err(|_| Refusal::SourceValue)
            })
            .transpose()?;
        let hostname = identity(source, "hostname")?;
        Ok(Addresses { ip, hostname })
    }

    pub(super) fn render(
        &self,
        input: RawNode<'_>,
        (source, target): (&str, &str),
        related: AddressReferences<'_>,
        budget: &mut usize,
    ) -> Result<Output, Refusal> {
        if input.kind() != Kind::Object {
            return Err(Refusal::SourceValue);
        }
        let uid = identity(input, "uid")?;
        let name = identity(input, "name")?;
        let raw_mac = identity(input, "mac")?;
        if raw_mac.is_some_and(|value| !mac(value)) {
            return Err(Refusal::SourceValue);
        }
        let addresses = self.addresses(input)?;
        if [
            uid,
            name,
            raw_mac,
            addresses.ip.as_deref(),
            addresses.hostname,
        ]
        .into_iter()
        .all(|value| value.is_none())
        {
            return Err(Refusal::SourceValue);
        }
        let numeric = integer(input, "uid_numeric")?
            .map(|value| value.as_i64().ok_or(Refusal::SourceValue))
            .transpose()?;
        if numeric.is_some() && uid.is_none() {
            return Err(Refusal::SourceValue);
        }
        let mut work = Work {
            source,
            target,
            remaining: *budget,
            fields: Vec::new(),
            unconverted: Vec::new(),
        };
        work.charge(384)?;
        let mut record = Map::new();
        let mut metadata = Map::new();
        let mut references = Map::new();
        for (member, value, destination, slot) in [
            ("uid", uid, "id", "uid_ref"),
            ("name", name, "name", "name_ref"),
        ] {
            if let Some(value) = value {
                let path = work.field(member, &format!("/{destination}"), value.len())?;
                references.insert(slot.into(), path.into());
                record.insert(destination.into(), value.into());
            }
        }
        if let Some(value) = numeric {
            work.field("uid_numeric", "/raw/uid_numeric", 24)?;
            record.insert("raw".into(), json!({"uid_numeric":value}));
        }
        for (member, present, pointer, slot) in [
            ("ip", addresses.ip.is_some(), related.ip, "ip_ref"),
            (
                "hostname",
                addresses.hostname.is_some(),
                related.hostname,
                "hostname_ref",
            ),
        ] {
            match (present, pointer) {
                (true, Some(pointer)) => {
                    work.pair(member, pointer, pointer.len())?;
                    references.insert(slot.into(), pointer.into());
                }
                (false, None) => {}
                _ => return Err(Refusal::Association),
            }
        }
        for (member, value) in [("mac", raw_mac), ("namespace", text(input, "namespace")?)] {
            if let Some(value) = value {
                work.field(member, &format!("{META}/{member}"), value.len())?;
                metadata.insert(member.into(), value.into());
            }
        }
        if let Some(number) = integer(input, "subnet_prefix")? {
            let (field, value) = match number.as_i64() {
                Some(number) => ("subnet_prefix", Value::from(number)),
                None => {
                    let decimal = number
                        .integer_text(work.remaining.min(32_766))
                        .ok_or(Refusal::OutputLimit)?;
                    work.charge(decimal.len())?;
                    ("subnet_prefix_decimal", Value::String(decimal))
                }
            };
            work.field("subnet_prefix", &format!("{META}/{field}"), 24)?;
            metadata.insert(field.into(), value);
        }
        place_type(
            self.ty.read(input)?,
            &mut record,
            &mut references,
            &mut work,
        )?;
        let ports = self.ports.render(
            input,
            source,
            &format!("{target}{META}"),
            &mut work.remaining,
        )?;
        let mut empty_ports = false;
        if let Some(ports) = ports {
            empty_ports = ports.values.is_empty();
            metadata.insert("open_ports".into(), json!(ports.values));
            work.fields.extend(ports.fields);
            work.unconverted.extend(ports.unconverted);
        }
        for (name, _) in input.members().ok_or(Refusal::SourceValue)? {
            if !MEMBERS.contains(&name) {
                work.unconverted(name)?;
            }
        }
        metadata.insert("source".into(), Value::Object(references));
        record.insert(
            "ecspect".into(),
            json!({
                "context":{"role":"network_interface"},"network_interface":metadata,
            }),
        );
        *budget = work.remaining;
        Ok(Output {
            interface: Value::Object(record),
            fields: work.fields,
            unconverted: work.unconverted,
            empty_ports,
        })
    }
}

fn place_type(
    facts: ty::Facts<'_>,
    target: &mut Map<String, Value>,
    references: &mut Map<String, Value>,
    work: &mut Work<'_>,
) -> Result<(), Refusal> {
    let known = match facts.kind {
        Some(ty::Kind::Known(label)) => {
            let path = work.field("type_id", "/sub_type", label.len())?;
            target.insert("sub_type".into(), label.into());
            references.insert("type_kind_ref".into(), path.into());
            Some(label)
        }
        Some(ty::Kind::Reserved(code)) if code != 99 || facts.label.is_some() => {
            work.field("type_id", &format!("{SOURCE}/type_unmapped_code"), 3)?;
            references.insert("type_unmapped_code".into(), code.into());
            None
        }
        Some(ty::Kind::Unrecognized(number)) => {
            // The original number stays available at the unconverted source pointer.
            if !number.is_integer() {
                return Err(Refusal::SourceValue);
            }
            work.unconverted("type_id")?;
            None
        }
        Some(ty::Kind::Reserved(_)) => {
            work.unconverted("type_id")?;
            None
        }
        None => None,
    };
    if let Some(label) = facts.label {
        if known.is_some_and(|kind| kind != label) {
            work.field("type", &format!("{SOURCE}/reported_type"), label.len())?;
            references.insert("reported_type".into(), label.into());
        } else {
            let path = work.field("type", "/sub_type", label.len())?;
            target.insert("sub_type".into(), label.into());
            references.insert("type_label_ref".into(), path.into());
        }
    }
    Ok(())
}

struct Work<'a> {
    source: &'a str,
    target: &'a str,
    remaining: usize,
    fields: Vec<(String, String)>,
    unconverted: Vec<String>,
}

impl Work<'_> {
    fn charge(&mut self, amount: usize) -> Result<(), Refusal> {
        self.remaining = self
            .remaining
            .checked_sub(amount)
            .ok_or(Refusal::OutputLimit)?;
        Ok(())
    }

    fn pair(&mut self, member: &str, path: &str, bytes: usize) -> Result<(), Refusal> {
        self.charge(self.source.len() + member.len() + path.len() + bytes.saturating_mul(6) + 72)?;
        self.fields
            .push((format!("{}/{member}", self.source), path.into()));
        Ok(())
    }

    fn field(&mut self, member: &str, suffix: &str, bytes: usize) -> Result<String, Refusal> {
        let path = format!("{}{suffix}", self.target);
        self.pair(member, &path, bytes)?;
        Ok(path)
    }

    fn unconverted(&mut self, member: &str) -> Result<(), Refusal> {
        self.charge(self.source.len() + member.len().saturating_mul(2) + 48)?;
        self.unconverted.push(format!(
            "{}/{}",
            self.source,
            member.replace('~', "~0").replace('/', "~1")
        ));
        Ok(())
    }
}

fn text<'a>(input: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    input
        .get(field)
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()
}

fn identity<'a>(input: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    text(input, field)?
        .map(|value| {
            (!value.trim().is_empty())
                .then_some(value)
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}

fn integer<'a>(input: RawNode<'a>, field: &str) -> Result<Option<&'a ExactDecimal>, Refusal> {
    input
        .get(field)
        .map(|value| {
            value
                .number()
                .filter(|number| number.is_integer())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}

fn mac(value: &str) -> bool {
    value.len() == 17
        && value.bytes().enumerate().all(|(index, byte)| {
            if index % 3 == 2 {
                matches!(byte, b':' | b'-')
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

#[cfg(test)]
#[path = "reported_dhcp_relay_fields_tests.rs"]
mod tests;
