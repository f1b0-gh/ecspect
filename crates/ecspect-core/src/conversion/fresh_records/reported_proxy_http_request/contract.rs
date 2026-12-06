//! Compile exactly the source contracts used by proxy request construction.

use crate::Error;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

use super::Placement;
const REQUEST: &str = "http_request";
const HEADER: &str = "http_header";
const URL: &str = "url";

type Field = (&'static str, &'static str, &'static str, bool);
const REQUEST_FIELDS: [Field; 11] = [
    ("args", "string_t", "optional", false),
    ("body_length", "integer_t", "optional", false),
    ("http_headers", "object_t", "recommended", true),
    ("http_method", "string_t", "recommended", false),
    ("length", "integer_t", "optional", false),
    ("referrer", "string_t", "optional", false),
    ("uid", "string_t", "optional", false),
    ("url", "object_t", "recommended", false),
    ("user_agent", "string_t", "recommended", false),
    ("version", "string_t", "recommended", false),
    ("x_forwarded_for", "ip_t", "optional", true),
];
const HEADER_FIELDS: [Field; 2] = [
    ("name", "string_t", "required", false),
    ("value", "string_t", "required", false),
];
const URL_FIELDS: [Field; 11] = [
    ("categories", "string_t", "optional", true),
    ("category_ids", "integer_t", "recommended", true),
    ("domain", "string_t", "optional", false),
    ("hostname", "hostname_t", "recommended", false),
    ("path", "string_t", "recommended", false),
    ("port", "port_t", "recommended", false),
    ("query_string", "string_t", "recommended", false),
    ("resource_type", "string_t", "optional", false),
    ("scheme", "string_t", "recommended", false),
    ("subdomain", "string_t", "optional", false),
    ("url_string", "url_t", "recommended", false),
];
pub(crate) struct Contract {
    pub(crate) methods: Vec<String>,
    pub(crate) categories: Vec<(u64, String)>,
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

fn is_array(value: &Value, array: bool) -> bool {
    match value.get("is_array") {
        None => !array,
        Some(value) => value.as_bool() == Some(array),
    }
}

fn object<'a>(
    reference: &'a Value,
    name: &str,
    fields: &[Field],
    enumeration: Option<&str>,
) -> Result<&'a Map<String, Value>, Error> {
    let source = &reference["objects"][name];
    let attrs = source["attributes"]
        .as_object()
        .ok_or_else(|| invalid("missing pinned proxy HTTP source object"))?;
    if attrs.len() != fields.len()
        || fields.iter().any(|(name, kind, requirement, array)| {
            attrs.get(*name).is_none_or(|value| {
                value["type"] != *kind
                    || value["requirement"] != *requirement
                    || !is_array(value, *array)
                    || value.get("enum").is_some() != (enumeration == Some(*name))
            })
        })
    {
        return Err(invalid("pinned proxy HTTP source object members changed"));
    }
    let constraints = &source["constraints"];
    if (name == URL && constraints != &json!({"at_least_one":["url_string","path"]}))
        || (name != URL && !constraints.is_null())
    {
        return Err(invalid("pinned proxy HTTP source constraints changed"));
    }
    Ok(attrs)
}

fn describe(
    descriptions: &mut BTreeMap<String, String>,
    path: String,
    value: &Value,
) -> Result<(), Error> {
    let meaning = value["description"]
        .as_str()
        .filter(|meaning| !meaning.trim().is_empty())
        .ok_or_else(|| invalid("pinned proxy HTTP source meaning is missing"))?;
    descriptions.insert(path, meaning.into());
    Ok(())
}

fn categories(source: &Map<String, Value>, target: &[String]) -> Result<Vec<(u64, String)>, Error> {
    let mismatch = || invalid("pinned URL category codes or meanings differ from the target");
    let mut expected: BTreeSet<_> = target.iter().map(String::as_str).collect();
    if expected.len() != target.len()
        || source.get("0").and_then(|value| value["caption"].as_str()) != Some("Unknown")
        || source.get("99").and_then(|value| value["caption"].as_str()) != Some("Other")
    {
        return Err(mismatch());
    }
    let mut result = Vec::with_capacity(target.len());
    for (code, entry) in source {
        if matches!(code.as_str(), "0" | "99") {
            continue;
        }
        let id = code.parse::<u64>().map_err(|_| mismatch())?;
        if id.to_string() != *code {
            return Err(mismatch());
        }
        let caption = entry["caption"].as_str().ok_or_else(mismatch)?;
        let kind = caption
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .map(str::to_ascii_lowercase)
            .collect::<Vec<_>>()
            .join("_");
        if !expected.remove(kind.as_str()) {
            return Err(mismatch());
        }
        result.push((id, kind));
    }
    if !expected.is_empty() {
        return Err(mismatch());
    }
    Ok(result)
}

pub(crate) fn compile(
    reference: &Value,
    class: &str,
    target_categories: &[String],
    placement: Placement,
) -> Result<Contract, Error> {
    let source = &reference["classes"][class]["attributes"][placement.source()];
    if source["object_type"] != REQUEST
        || source["type"] != "object_t"
        || !placement.admits_source(source["requirement"].as_str())
        || !is_array(source, false)
    {
        return Err(invalid("the class has no matching reported HTTP request"));
    }
    let request = object(reference, REQUEST, &REQUEST_FIELDS, Some("http_method"))?;
    object(reference, HEADER, &HEADER_FIELDS, None)?;
    let url = object(reference, URL, &URL_FIELDS, Some("category_ids"))?;
    if request
        .get("http_headers")
        .and_then(|value| value["object_type"].as_str())
        != Some(HEADER)
        || request
            .get("url")
            .and_then(|value| value["object_type"].as_str())
            != Some(URL)
    {
        return Err(invalid("pinned HTTP header or URL owner changed"));
    }
    let methods = request
        .get("http_method")
        .and_then(|value| value["enum"].as_object())
        .filter(|methods| !methods.is_empty())
        .ok_or_else(|| invalid("the pinned HTTP method enumeration is missing"))?
        .keys()
        .cloned()
        .collect();
    let enum_values = url
        .get("category_ids")
        .and_then(|value| value["enum"].as_object())
        .ok_or_else(|| invalid("the pinned URL category enumeration is missing"))?;
    let categories = categories(enum_values, target_categories)?;
    Ok(Contract {
        methods,
        categories,
    })
}

pub(crate) fn descriptions(
    reference: &Value,
    class: &str,
    placement: Placement,
) -> Result<BTreeMap<String, String>, Error> {
    let source = &reference["classes"][class]["attributes"][placement.source()];
    let request = object(reference, REQUEST, &REQUEST_FIELDS, Some("http_method"))?;
    let header = object(reference, HEADER, &HEADER_FIELDS, None)?;
    let url = object(reference, URL, &URL_FIELDS, Some("category_ids"))?;
    let mut descriptions = BTreeMap::new();
    let path = placement.source();
    describe(&mut descriptions, path.into(), source)?;
    for (prefix, attrs) in [
        (path.into(), request),
        (format!("{path}.http_headers"), header),
        (format!("{path}.url"), url),
    ] {
        for (name, value) in attrs {
            describe(&mut descriptions, format!("{prefix}.{name}"), value)?;
        }
    }
    Ok(descriptions)
}
