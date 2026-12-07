//! Build the native records for a proxy request before editing its context.

use super::Placement;
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};
use serde_json::{Value, json};
use std::net::IpAddr;

pub(crate) const OBSERVATIONS: &str = "/ecspect/target/http_request_observation";
const HEADERS: &str = "/ecspect/target/http_request_source_header";
pub(crate) const MAX_OCCURRENCES: usize = 4096;
const MODELED: [&str; 11] = [
    "args",
    "body_length",
    "http_headers",
    "http_method",
    "length",
    "referrer",
    "uid",
    "url",
    "user_agent",
    "version",
    "x_forwarded_for",
];

pub(crate) struct IndexedPools {
    pub(crate) http: usize,
    pub(crate) observation: usize,
    pub(crate) first_header: usize,
    pub(crate) user_agent: usize,
}

pub(crate) struct Records<'a> {
    pub(crate) http: Value,
    pub(crate) observation: Value,
    pub(crate) headers: Vec<Value>,
    pub(crate) user_agent: Option<Value>,
    pub(crate) url: Option<RawNode<'a>>,
    pub(crate) forwarded: Option<Vec<&'a str>>,
    pub(crate) unconverted: Vec<String>,
}

fn text(node: RawNode<'_>) -> Result<&str, Refusal> {
    node.string().ok_or(Refusal::SourceValue)
}

fn size(node: RawNode<'_>) -> Result<u64, Refusal> {
    node.number()
        .and_then(|number| number.as_i64())
        .and_then(|number| u64::try_from(number).ok())
        .ok_or(Refusal::SourceValue)
}

fn escaped(member: &str) -> String {
    member.replace('~', "~0").replace('/', "~1")
}

fn header_records(
    values: RawNode<'_>,
    owner: &str,
    first: usize,
    source: &str,
    unconverted: &mut Vec<String>,
) -> Result<(Vec<Value>, Vec<String>), Refusal> {
    let items = values.items().ok_or(Refusal::SourceValue)?;
    if items.len() > MAX_OCCURRENCES - first {
        return Err(Refusal::OutputLimit);
    }
    let mut headers = Vec::with_capacity(items.len());
    let mut refs = Vec::with_capacity(items.len());
    for (index, header) in items.enumerate() {
        let name = text(header.get("name").ok_or(Refusal::SourceValue)?)?;
        let value = text(header.get("value").ok_or(Refusal::SourceValue)?)?;
        headers.push(json!({"name":name,"value":value,"owner_ref":owner}));
        refs.push(format!("{HEADERS}/{}", first + index));
        if let Some(members) = header.members() {
            unconverted.extend(
                members
                    .filter(|(member, _)| !matches!(*member, "name" | "value"))
                    .map(|(member, _)| {
                        format!("{source}/http_headers/{index}/{}", escaped(member))
                    }),
            );
        }
    }
    Ok((headers, refs))
}

fn forwarded_addresses(value: RawNode<'_>) -> Result<Vec<&str>, Refusal> {
    let addresses = value.items().ok_or(Refusal::SourceValue)?;
    if addresses.len() > MAX_OCCURRENCES {
        return Err(Refusal::OutputLimit);
    }
    addresses
        .map(|node| {
            let address = text(node)?;
            address
                .parse::<IpAddr>()
                .map_err(|_| Refusal::SourceValue)?;
            Ok(address)
        })
        .collect()
}

pub(crate) fn assemble<'a>(
    input: RawNode<'a>,
    pools: IndexedPools,
    methods: &[&str],
    placement: Placement,
    existing_primary: bool,
) -> Result<Records<'a>, Refusal> {
    if pools.http >= MAX_OCCURRENCES
        || pools.observation >= MAX_OCCURRENCES
        || pools.first_header > MAX_OCCURRENCES
        || pools.user_agent > MAX_OCCURRENCES
    {
        return Err(Refusal::OutputLimit);
    }
    let source_pointer = placement.source_pointer();
    let members = input.members().ok_or(Refusal::SourceValue)?;
    let mut unconverted = members
        .filter(|(member, _)| !MODELED.contains(member))
        .map(|(member, _)| format!("{source_pointer}/{}", escaped(member)))
        .collect::<Vec<_>>();
    let owner = format!("{OBSERVATIONS}/{}", pools.observation);
    let native = if existing_primary {
        "/http".to_owned()
    } else {
        format!("/http/{}", pools.http)
    };
    let request_path = format!("{native}/request");
    let mut request = json!({});
    let mut observation = json!({
        "context":placement.role(), "native_ref":native, "request_ref":request_path,
    });
    for (source, field, reference) in [
        ("uid", "id", "uid_ref"),
        ("http_method", "method", "method_ref"),
        ("referrer", "referrer", "referrer_ref"),
    ] {
        if let Some(node) = input.get(source) {
            let value = text(node)?;
            if source == "http_method" && !methods.contains(&value) {
                return Err(Refusal::SourceValue);
            }
            request[field] = json!(value);
            observation[reference] = json!(format!("{request_path}/{field}"));
        }
    }
    if let Some(bytes) = input.get("body_length") {
        request["body"] = json!({"bytes":size(bytes)?});
        observation["body_length_ref"] = json!(format!("{request_path}/body/bytes"));
    }
    if let Some(bytes) = input.get("length") {
        request["bytes"] = json!(size(bytes)?);
        observation["length_ref"] = json!(format!("{request_path}/bytes"));
    }
    let mut http = json!({"request":request});
    if let Some(version) = input.get("version") {
        http["version"] = json!(text(version)?);
        observation["version_ref"] = json!(format!("{native}/version"));
    }
    if let Some(args) = input.get("args") {
        observation["args_binding"] = json!("source_arguments");
        observation["source_args"] = json!(text(args)?);
    }
    let mut headers = Vec::new();
    if let Some(values) = input.get("http_headers") {
        let (records, refs) = header_records(
            values,
            &owner,
            pools.first_header,
            source_pointer,
            &mut unconverted,
        )?;
        headers = records;
        observation["header_refs"] = json!(refs);
    }
    let user_agent = input.get("user_agent").map(text).transpose()?;
    if user_agent.is_some() {
        if pools.user_agent == MAX_OCCURRENCES {
            return Err(Refusal::OutputLimit);
        }
        observation["user_agent_ref"] = json!(format!("/user_agent/{}/original", pools.user_agent));
    }
    let url = input.get("url");
    if url.is_some_and(|value| value.kind() != Kind::Object) {
        return Err(Refusal::SourceValue);
    }
    let forwarded = input
        .get("x_forwarded_for")
        .map(forwarded_addresses)
        .transpose()?;
    Ok(Records {
        http,
        observation,
        headers,
        user_agent: user_agent.map(|original| json!({"original":original})),
        url,
        forwarded,
        unconverted,
    })
}
