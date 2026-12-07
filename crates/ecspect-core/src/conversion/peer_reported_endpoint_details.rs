//! Exact reported network-endpoint facts carried by their existing peer occurrence.
use super::{Error, Map, POOL, RawNode, Refusal, ValidationPlan, Value, invalid};
use crate::validation::LinkedRecordValue;
use serde_json::value::{RawValue, to_raw_value};
#[path = "peer_endpoint_reported_os.rs"]
mod os;
#[path = "peer_endpoint_reported_pool.rs"]
mod pool;

pub(super) const OWNER: &str = "reported_details";
const DECIMAL: &str = "namespace_pid_decimal";
pub(super) const MAX_DECIMAL_BYTES: usize = 32_766;
const MAX_TEXT_BYTES: usize = 65_536;
const TEXT: [&str; 10] = [
    "instance_uid",
    "interface_name",
    "interface_uid",
    "mac_vendor",
    "subnet_uid",
    "type",
    "uid",
    "vlan_uid",
    "vpc_uid",
    "zone",
];
const NUMBERS: [(&str, &str); 3] = [
    ("uid_numeric", "long_t"),
    ("type_id", "integer_t"),
    ("namespace_pid", "integer_t"),
];

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    TEXT.into_iter()
        .map(|field| (field, field))
        .chain(NUMBERS.map(|(field, _)| (field, field)))
        .chain([("namespace_pid", DECIMAL), ("mac", "mac")])
        .chain(pool::placements().map(|path| (path, path)))
        .chain(os::placements())
        .chain(super::reported_location::placements())
        .chain(super::reported_container::placements())
        .chain(super::reported_hardware::placements())
        .chain(super::reported_owner::placements())
        .chain(super::owner_directory::placements())
        .chain(super::manager_chain::placements())
}

pub(super) fn compile(
    reference: &Value,
    roles: impl Iterator<Item = &'static str>,
    native: &ValidationPlan,
) -> Result<Prepared, Error> {
    let attrs = &reference["objects"]["network_endpoint"]["attributes"];
    for (field, kind) in TEXT
        .map(|field| (field, "string_t"))
        .into_iter()
        .chain(NUMBERS)
    {
        let attr = &attrs[field];
        if attr["type"] != kind
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            || !matches!(
                attr["requirement"].as_str(),
                Some("optional" | "recommended")
            )
            || (attr.get("enum").is_some() != (field == "type_id"))
        {
            return Err(invalid(
                "reported peer member has a different pinned source domain",
            ));
        }
    }
    let codes = attrs["type_id"]["enum"]
        .as_object()
        .ok_or_else(|| invalid("reported peer type code domain missing"))?;
    if codes.len() != 17
        || !(0..=15)
            .chain([99])
            .all(|code| codes.contains_key(&code.to_string()))
    {
        return Err(invalid("reported peer type code domain differs"));
    }
    if attrs["mac"]["type"] != "mac_t" || attrs["mac"]["is_array"] == true {
        return Err(invalid("reported peer MAC source domain differs"));
    }
    pool::validate_source(reference)?;
    os::validate_source(reference)?;
    for role in roles {
        let selectors = [
            ("native_scope", Some(role)),
            ("source_kind", Some("network_endpoint")),
        ];
        let check = |field, kind| {
            native.linked_record_value(POOL, &format!("{OWNER}.{field}"), &selectors, kind)
        };
        pool::validate_native(native, &selectors)?;
        os::validate_native(native, &selectors)?;
        super::reported_location::validate_native(native, &selectors, "")?;
        super::owner_directory::validate_native(native, &selectors)?;
        super::manager_chain::validate_native(native, &selectors)?;
        super::reported_container::validate_native(native, &selectors)?;
        super::reported_hardware::validate_native(native, &selectors)?;
        super::reported_owner::validate_native(native, &selectors)?;
        if !check("mac", LinkedRecordValue::Text)
            || !TEXT
                .into_iter()
                .all(|field| check(field, LinkedRecordValue::Text))
            || !NUMBERS
                .into_iter()
                .all(|(field, _)| check(field, LinkedRecordValue::Integer))
            || !check(
                DECIMAL,
                LinkedRecordValue::IntegerDecimal {
                    max_bytes: MAX_DECIMAL_BYTES,
                },
            )
        {
            return Err(invalid(
                "reported peer members need typed native authority in the selected role",
            ));
        }
    }
    Ok(Prepared {
        location: super::reported_location::Plan::compile(reference)?,
        container: super::reported_container::Plan::compile(reference)?,
        hardware: super::reported_hardware::Plan::compile(reference)?,
        owner: super::reported_owner::Plan::compile(reference)?,
        owner_directory: super::owner_directory::Plan::compile(reference)?,
    })
}

pub(super) struct Prepared {
    location: super::reported_location::Plan,
    container: super::reported_container::Plan,
    hardware: super::reported_hardware::Plan,
    owner: super::reported_owner::Plan,
    owner_directory: super::owner_directory::Plan,
}

impl Prepared {
    pub(super) fn collect_owner(
        &self,
        source: RawNode<'_>,
        report: &mut Report,
    ) -> Result<(), Refusal> {
        self.owner.collect_admitted(source, report)?;
        if let Some(directory) = source.get("ldap_person") {
            report.owner_directory = Some(self.owner_directory.collect(
                directory,
                &self.location,
                report,
            )?);
        }
        Ok(())
    }
}

pub(super) fn carries(field: &str) -> bool {
    matches!(
        field,
        "mac" | "pool" | "os" | "location" | "container" | "hw_info" | "owner"
    ) || TEXT.contains(&field)
        || NUMBERS.iter().any(|(name, _)| *name == field)
}

#[derive(Default)]
pub(super) struct Report {
    pub(super) values: Map<String, Value>,
    pub(super) pairs: Vec<(&'static str, &'static str)>,
    pub(super) unconverted_paths: Vec<String>,
    location: Option<Box<RawValue>>,
    container: Option<Box<RawValue>>,
    owner_directory: Option<Box<RawValue>>,
    pub(super) owner_manager_chain: Vec<Box<RawValue>>,
    pub(super) nested_pairs: Vec<(String, String)>,
}

#[derive(serde::Serialize)]
struct EncodedDetails<'a> {
    #[serde(flatten)]
    fields: &'a Map<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<&'a RawValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    container: Option<&'a RawValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    owner_directory: Option<&'a RawValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    owner_manager_chain: Option<&'a [Box<RawValue>]>,
}

impl Report {
    pub(super) fn encoded(&self) -> Result<Option<Box<RawValue>>, Refusal> {
        if self.values.is_empty()
            && self.location.is_none()
            && self.container.is_none()
            && self.owner_directory.is_none()
            && self.owner_manager_chain.is_empty()
        {
            return Ok(None);
        }
        to_raw_value(&EncodedDetails {
            fields: &self.values,
            location: self.location.as_deref(),
            container: self.container.as_deref(),
            owner_directory: self.owner_directory.as_deref(),
            owner_manager_chain: (!self.owner_manager_chain.is_empty())
                .then_some(self.owner_manager_chain.as_slice()),
        })
        .map(Some)
        .map_err(|_| Refusal::Representation)
    }
}

pub(super) fn text(node: RawNode<'_>) -> Result<Value, Refusal> {
    let value = node.string().ok_or(Refusal::SourceValue)?;
    if value.len() > MAX_TEXT_BYTES {
        return Err(Refusal::OutputLimit);
    }
    Ok(Value::String(value.into()))
}

pub(super) fn collect(source: RawNode<'_>, prepared: &Prepared) -> Result<Report, Refusal> {
    let mut values = Map::new();
    let mut pairs = Vec::new();
    for field in TEXT {
        if let Some(node) = source.get(field) {
            values.insert(field.into(), text(node)?);
            pairs.push((field, field));
        }
    }
    for (field, _) in NUMBERS {
        let Some(node) = source.get(field) else {
            continue;
        };
        let number = node
            .number()
            .filter(|n| n.is_integer())
            .ok_or(Refusal::SourceValue)?;
        let (target, value) = match (field, number.as_i64()) {
            ("type_id", Some(code @ (0..=15 | 99))) => (field, Value::from(code)),
            ("type_id", _) | ("uid_numeric", None) => return Err(Refusal::SourceValue),
            (_, Some(value)) => (field, Value::from(value)),
            (_, None) => (
                DECIMAL,
                Value::String(
                    number
                        .integer_text(MAX_DECIMAL_BYTES)
                        .ok_or(Refusal::OutputLimit)?,
                ),
            ),
        };
        values.insert(target.into(), value);
        pairs.push((field, target));
    }
    if let Some(node) = source.get("mac") {
        values.insert("mac".into(), text(node)?);
        pairs.push(("mac", "mac"));
    }
    let mut report = Report {
        values,
        pairs,
        ..Report::default()
    };
    if let Some(node) = source.get("pool") {
        pool::collect(node, &mut report)?;
    }
    if let Some(node) = source.get("os") {
        os::collect(node, &mut report)?;
    }
    if let Some(node) = source.get("location") {
        report.location = Some(prepared.location.collect(
            node,
            &mut report.pairs,
            &mut report.unconverted_paths,
        )?);
    }
    if let Some(node) = source.get("container") {
        let mut paths = Vec::new();
        report.container = Some(prepared.container.collect(node, &mut paths)?);
        report
            .nested_pairs
            .extend(paths.into_iter().map(|path| (path.clone(), path)));
    }
    if let Some(node) = source.get("hw_info") {
        prepared.hardware.collect(node, &mut report)?;
    }
    if let Some(node) = source.get("owner") {
        prepared.owner.validate(node)?;
        prepared.collect_owner(node, &mut report)?;
        super::manager_chain::collect(node, prepared, &mut report)?;
    }
    Ok(report)
}

pub(super) fn typed_object(
    source: RawNode<'_>,
    path: &str,
    pairs: &mut Vec<(String, String)>,
    excluded: &[&str],
) -> Result<Value, Refusal> {
    let mut object = Map::new();
    pairs.push((path.into(), path.into()));
    for (field, child) in source.members().ok_or(Refusal::SourceValue)? {
        if excluded.contains(&field) {
            continue;
        }
        let source_path = format!("{path}/{field}");
        let mut target = field.to_owned();
        let value = if child.members().is_some() {
            typed_object(child, &source_path, pairs, &[])?
        } else {
            let value = if let Some(items) = child.items() {
                let records = items
                    .enumerate()
                    .map(|(index, item)| {
                        if item.members().is_some() {
                            typed_object(item, &format!("{source_path}/{index}"), pairs, &[])
                        } else {
                            text(item)
                        }
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Value::Array(records)
            } else if let Some(number) = child.number() {
                if let Some(value) = number.as_i64() {
                    Value::from(value)
                } else {
                    target.push_str("_decimal");
                    Value::String(
                        number
                            .integer_text(MAX_DECIMAL_BYTES)
                            .ok_or(Refusal::OutputLimit)?,
                    )
                }
            } else {
                if let Some(value) = child.boolean() {
                    Value::Bool(value)
                } else {
                    text(child)?
                }
            };
            let target_path = format!("{path}/{target}");
            pairs.push((source_path, target_path));
            value
        };
        object.insert(target, value);
    }
    Ok(Value::Object(object))
}
