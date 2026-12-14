//! Project the reported URL without deriving components from a URL string.

use crate::{conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};

const TEXT: [(&str, &str); 7] = [
    ("url_string", "full"),
    ("path", "path"),
    ("hostname", "domain"),
    ("domain", "registered_domain"),
    ("query_string", "query"),
    ("scheme", "scheme"),
    ("subdomain", "subdomain"),
];
const DETAILS: [&str; 4] = ["port", "resource_type", "categories", "category_ids"];

fn text(value: RawNode<'_>) -> Result<&str, Refusal> {
    value.string().ok_or(Refusal::SourceValue)
}

fn category(value: RawNode<'_>, kinds: &[(u64, &str)]) -> Result<Value, Refusal> {
    let code = value
        .number()
        .and_then(|number| number.as_u64())
        .ok_or(Refusal::SourceValue)?;
    if matches!(code, 0 | 99) {
        return Ok(json!({"unmapped_code":code}));
    }
    kinds
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, kind)| json!({"kind":kind}))
        .ok_or(Refusal::SourceValue)
}

pub(crate) fn project(
    source: RawNode<'_>,
    owner: &str,
    kinds: &[(u64, &str)],
    source_pointer: &str,
    unconverted: &mut Vec<String>,
) -> Result<Value, Refusal> {
    let members = source.members().ok_or(Refusal::SourceValue)?;
    if source.get("url_string").is_none() && source.get("path").is_none() {
        return Err(Refusal::SourceValue);
    }
    let mut url = json!({"ecspect":{
        "context":{"role":"source_url"},
        "http_request":{"context":"request_url","owner_ref":owner},
    }});
    for (member, target) in TEXT {
        if let Some(value) = source.get(member) {
            url[target] = json!(text(value)?);
        }
    }
    if let Some(port) = source.get("port") {
        let port = port
            .number()
            .and_then(|number| number.as_u64())
            .and_then(|number| u16::try_from(number).ok())
            .ok_or(Refusal::SourceValue)?;
        url["port"] = json!(port);
    }
    let mut details = serde_json::Map::new();
    if let Some(value) = source.get("resource_type") {
        details.insert("resource_type".into(), json!(text(value)?));
    }
    if let Some(labels) = source.get("categories") {
        let labels = labels
            .items()
            .ok_or(Refusal::SourceValue)?
            .map(text)
            .collect::<Result<Vec<_>, _>>()?;
        details.insert("category_labels".into(), json!(labels));
    }
    if let Some(codes) = source.get("category_ids") {
        let categories = codes
            .items()
            .ok_or(Refusal::SourceValue)?
            .map(|value| category(value, kinds))
            .collect::<Result<Vec<_>, _>>()?;
        details.insert("categories".into(), json!(categories));
    }
    if !details.is_empty() {
        url["ecspect"]["details"] = Value::Object(details);
    }
    unconverted.extend(
        members
            .filter(|(name, _)| {
                !DETAILS.contains(name) && !TEXT.iter().any(|(field, _)| field == name)
            })
            .map(|(name, _)| {
                format!(
                    "{source_pointer}/url/{}",
                    name.replace('~', "~0").replace('/', "~1")
                )
            }),
    );
    Ok(url)
}

pub(super) fn report_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    TEXT.into_iter().chain([
        ("port", "port"),
        ("resource_type", "ecspect/details/resource_type"),
        ("categories", "ecspect/details/category_labels"),
        ("category_ids", "ecspect/details/categories"),
    ])
}
