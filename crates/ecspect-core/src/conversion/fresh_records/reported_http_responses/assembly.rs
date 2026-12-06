//! Assemble the native records for a reported HTTP response.

use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};

const RESPONSE_PATH: &str = "/ecspect/target/http_response_observation";
const HEADER_PATH: &str = "/ecspect/target/http_response_source_header";
const MAX_RECORDS: usize = 4096;

enum Role {
    Event,
    Proxy,
}

impl Role {
    fn name(&self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::Proxy => "proxy",
        }
    }
}

struct Records {
    http: Value,
    observation: Value,
    headers: Vec<Value>,
}

fn integer(value: RawNode<'_>) -> Result<i64, Refusal> {
    value
        .number()
        .and_then(|number| number.as_i64())
        .ok_or(Refusal::SourceValue)
}

fn text(value: RawNode<'_>) -> Result<&str, Refusal> {
    value.string().ok_or(Refusal::SourceValue)
}

fn add_header(
    headers: &mut Vec<Value>,
    first: usize,
    owner: &str,
    context: &str,
    name: &str,
    value: &str,
) -> Result<String, Refusal> {
    let index = first
        .checked_add(headers.len())
        .filter(|index| *index < MAX_RECORDS)
        .ok_or(Refusal::OutputLimit)?;
    headers.push(json!({
        "context": context, "name": name, "value": value, "owner_ref": owner
    }));
    Ok(format!("{HEADER_PATH}/{index}"))
}

fn assemble(
    source: RawNode<'_>,
    role: Role,
    [http_index, owner_index, first_header]: [usize; 3],
) -> Result<Records, Refusal> {
    if http_index >= MAX_RECORDS || owner_index >= MAX_RECORDS || first_header > MAX_RECORDS {
        return Err(Refusal::OutputLimit);
    }
    let code = integer(source.get("code").ok_or(Refusal::SourceValue)?)?;
    let owner = format!("{RESPONSE_PATH}/{owner_index}");
    let native = format!("/http/{http_index}");
    let response_path = format!("{native}/response");
    let mut response = json!({"status_code": code});
    let mut observation = json!({
        "context": role.name(),
        "native_ref": native,
        "response_ref": response_path,
        "code_ref": format!("{response_path}/status_code")
    });
    if let Some(bytes) = source.get("body_length") {
        let bytes = u64::try_from(integer(bytes)?).map_err(|_| Refusal::SourceValue)?;
        response["body"] = json!({"bytes": bytes});
        observation["body_length_ref"] = json!(format!("{response_path}/body/bytes"));
    }
    if let Some(bytes) = source.get("length") {
        let bytes = u64::try_from(integer(bytes)?).map_err(|_| Refusal::SourceValue)?;
        response["bytes"] = json!(bytes);
        observation["length_ref"] = json!(format!("{response_path}/bytes"));
    }
    if let Some(latency) = source.get("latency") {
        observation["latency_millis"] = json!(integer(latency)?);
    }
    for (member, target) in [("status", "status_label"), ("message", "status_line")] {
        if let Some(value) = source.get(member) {
            observation[target] = json!(text(value)?);
        }
    }

    let mut headers = Vec::new();
    if let Some(value) = source.get("content_type") {
        observation["content_type_ref"] = json!(add_header(
            &mut headers,
            first_header,
            &owner,
            "content_type",
            "Content-Type",
            text(value)?,
        )?);
    }
    if let Some(values) = source.get("http_headers") {
        let values = values.items().ok_or(Refusal::SourceValue)?;
        let remaining = MAX_RECORDS - first_header - headers.len();
        if values.len() > remaining {
            return Err(Refusal::OutputLimit);
        }
        let mut references = Vec::with_capacity(values.len());
        for value in values {
            let name = text(value.get("name").ok_or(Refusal::SourceValue)?)?;
            let value = text(value.get("value").ok_or(Refusal::SourceValue)?)?;
            references.push(add_header(
                &mut headers,
                first_header,
                &owner,
                "http_header",
                name,
                value,
            )?);
        }
        observation["header_refs"] = json!(references);
    }
    Ok(Records {
        http: json!({"response": response}),
        observation,
        headers,
    })
}

#[path = "insertion.rs"]
mod insertion;

pub(super) fn insert(
    context: RawNode<'_>,
    responses: [Option<RawNode<'_>>; 2],
) -> Result<Option<String>, Refusal> {
    insertion::insert(context, responses)
}
