//! Compile and apply source-owned HTTP response placements.

use super::super::{Error, FreshRecordPreconditions, Refusal, SourceObjectSelector, hash, invalid};
use crate::{
    conversion::anchored_records::{FreshLinkedRecordResult, RecordPair},
    raw_document::{Kind, Limits, RawDocument, RawNode},
    validation::ValidationPlan,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[path = "reported_http_responses/assembly.rs"]
mod assembly;

pub(crate) const OBSERVATIONS: &str = "ecspect.target.http_response_observation";
pub(crate) const HEADERS: &str = "ecspect.target.http_response_source_header";
const RESPONSE: &str = "http_response";
const HEADER: &str = "http_header";

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Role {
    Event,
    Proxy,
}

impl Role {
    const fn slot(self) -> usize {
        match self {
            Self::Event => 0,
            Self::Proxy => 1,
        }
    }

    pub(crate) const fn source(self) -> &'static str {
        match self {
            Self::Event => RESPONSE,
            Self::Proxy => "proxy_http_response",
        }
    }

    pub(crate) const fn root_reference(self) -> &'static str {
        match self {
            Self::Event => "ecspect.target.http.response_observation_ref",
            Self::Proxy => "ecspect.target.network.proxy_http_response_ref",
        }
    }

    const fn binding(self) -> &'static str {
        match self {
            Self::Event => "source_http_response_event_source",
            Self::Proxy => "source_http_response_proxy_source",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    source: String,
    role: Role,
}

pub(super) fn roles(value: &Value) -> Result<Vec<Role>, Error> {
    let placements = value
        .as_array()
        .filter(|entries| (1..=2).contains(&entries.len()))
        .ok_or_else(|| invalid("one or two reported HTTP response placements required"))?;
    let mut roles = Vec::new();
    for entry in placements {
        let binding: Placement = serde_json::from_value(entry.clone())?;
        if binding.source != binding.role.source()
            || roles
                .last()
                .is_some_and(|previous: &Role| previous.slot() >= binding.role.slot())
        {
            return Err(invalid(
                "HTTP response placements require their distinct source owners",
            ));
        }
        roles.push(binding.role);
    }
    Ok(roles)
}

const RESPONSE_FIELDS: [(&str, &str, &str); 8] = [
    ("code", "integer_t", "required"),
    ("body_length", "integer_t", "optional"),
    ("length", "integer_t", "optional"),
    ("latency", "integer_t", "optional"),
    ("status", "string_t", "optional"),
    ("message", "string_t", "optional"),
    ("content_type", "string_t", "optional"),
    ("http_headers", "object_t", "recommended"),
];
const HEADER_FIELDS: [(&str, &str, &str); 2] = [
    ("name", "string_t", "required"),
    ("value", "string_t", "required"),
];

fn attributes(reference: &Value, owner: &str, fields: &[(&str, &str, &str)]) -> Result<(), Error> {
    let object = &reference["objects"][owner];
    let actual = object["attributes"]
        .as_object()
        .ok_or_else(|| invalid("missing pinned HTTP response attributes"))?;
    if actual.len() != fields.len()
        || object
            .get("constraints")
            .is_some_and(|constraints| !constraints.is_null())
        || fields.iter().any(|(name, kind, requirement)| {
            let field = &object["attributes"][name];
            field["type"] != *kind
                || field["requirement"] != *requirement
                || field.get("enum").is_some()
                || if *name == "http_headers" {
                    field["is_array"] != true || field["object_type"] != HEADER
                } else {
                    !matches!(field.get("is_array"), None | Some(Value::Bool(false)))
                }
        })
    {
        return Err(invalid("pinned HTTP response or header attributes changed"));
    }
    Ok(())
}

fn description(
    definitions: &mut BTreeMap<String, String>,
    path: String,
    schema: &Value,
) -> Result<(), Error> {
    let text = schema["description"]
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .ok_or_else(|| invalid("missing pinned HTTP response description"))?;
    definitions.insert(path, text.into());
    Ok(())
}

pub(super) fn descriptions(
    roles: &[Role],
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let mut definitions = BTreeMap::new();
    for role in roles {
        let root = role.source();
        description(
            &mut definitions,
            root.into(),
            &reference["classes"][class]["attributes"][root],
        )?;
        for (member, _, _) in RESPONSE_FIELDS {
            description(
                &mut definitions,
                format!("{root}.{member}"),
                &reference["objects"][RESPONSE]["attributes"][member],
            )?;
        }
        for (member, _, _) in HEADER_FIELDS {
            description(
                &mut definitions,
                format!("{root}.http_headers.{member}"),
                &reference["objects"][HEADER]["attributes"][member],
            )?;
        }
    }
    Ok(definitions)
}

pub(in crate::conversion) struct Prepared {
    sources: Vec<(Role, SourceObjectSelector)>,
}

impl Prepared {
    pub(super) fn compile(
        roles: Vec<Role>,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        attributes(reference, RESPONSE, &RESPONSE_FIELDS)?;
        attributes(reference, HEADER, &HEADER_FIELDS)?;
        let mut sources = Vec::new();
        for role in roles {
            let selected =
                SourceObjectSelector::from_reference(reference, class, &[role.source()])?;
            if !selected.is_singleton()
                || selected.object_type() != RESPONSE
                || !matches!(
                    reference["classes"][class]["attributes"][role.source()]["requirement"]
                        .as_str(),
                    Some("recommended" | "optional")
                )
            {
                return Err(invalid(
                    "the declared source is not an optional singleton HTTP response",
                ));
            }
            for plan in plans {
                for owner in ["http", OBSERVATIONS, HEADERS] {
                    if !plan.object_selector(owner)?.admits_root_array() {
                        return Err(invalid(
                            "the HTTP response target requires addressable arrays",
                        ));
                    }
                }
                plan.check_inline_record_construction(
                    role.binding(),
                    role.root_reference(),
                    OBSERVATIONS,
                    false,
                )?;
            }
            sources.push((role, selected));
        }
        Ok(Self { sources })
    }

    pub(super) fn project(
        &self,
        (source, context): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        plan: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        if source.len().max(context.len()).max(staged.len()) > Limits::default().max_bytes {
            return Err(Refusal::OutputLimit);
        }
        if proof.source_sha256 != hash(source) || proof.context_sha256 != hash(context) {
            return Err(Refusal::Association);
        }
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged_document =
            RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if !plan.validate(&original).structure_valid() {
            return Err(Refusal::ContextShape);
        }
        let mut responses = [None, None];
        let mut absent = Vec::new();
        for (role, selector) in &self.sources {
            let selected = selector.select(&input).map_err(|_| Refusal::SourceValue)?;
            absent.extend(selected.absent);
            match selected.occurrences.as_slice() {
                [] => {}
                [response] => {
                    if lookup(original.root(), role.root_reference()).is_some() {
                        return Err(Refusal::TargetConflict);
                    }
                    responses[role.slot()] = Some(response.value);
                }
                _ => return Err(Refusal::SourceValue),
            }
        }
        let staged_scalar = staged_document
            .root()
            .get("http")
            .is_some_and(|http| http.kind() == Kind::Object);
        // The assembler checks every mapped value. The report accounts for extra members.
        let inserted = assembly::insert(staged_document.root(), responses)?;
        let wrapped = inserted.is_some() && staged_scalar;
        let candidate = inserted.unwrap_or_else(|| staged.to_owned());
        let output = RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !plan.validate(&output).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        let mut result = FreshLinkedRecordResult {
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: hash(candidate.as_bytes()),
            candidate: String::new(),
            roots: Vec::new(),
            fields: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: Vec::new(),
            absent,
            empty_collections: Vec::new(),
        };
        if wrapped {
            result.context_relocations.push(pair("/http", "/http/0"));
        }
        for (role, _) in &self.sources {
            if let Some(source) = responses[role.slot()] {
                report(*role, source, &output, plan, &mut result)?;
            }
        }
        result.candidate = candidate;
        Ok(result)
    }
}

fn lookup<'a>(root: RawNode<'a>, path: &str) -> Option<RawNode<'a>> {
    path.split('.').try_fold(root, RawNode::get)
}

fn pair(source: impl Into<String>, target: impl Into<String>) -> RecordPair {
    RecordPair {
        source: source.into(),
        target: target.into(),
    }
}

fn unconverted(
    path: &str,
    node: RawNode<'_>,
    known: impl Fn(&str) -> bool,
    output: &mut Vec<String>,
) {
    if let Some(members) = node.members() {
        output.extend(
            members
                .filter(|(member, _)| !known(member))
                .map(|(member, _)| {
                    format!("{path}/{}", member.replace('~', "~0").replace('/', "~1"))
                }),
        );
    }
}

fn report(
    role: Role,
    input: RawNode<'_>,
    output: &RawDocument<'_>,
    plan: &ValidationPlan,
    result: &mut FreshLinkedRecordResult,
) -> Result<(), Refusal> {
    let from = format!("/{}", role.source());
    let root_reference = format!("/{}", role.root_reference().replace('.', "/"));
    let owner = lookup(output.root(), role.root_reference())
        .and_then(RawNode::string)
        .ok_or(Refusal::Association)?;
    plan.verify_constructed_inline_links(role.binding(), &[(&root_reference, owner)], output)
        .map_err(|_| Refusal::Association)?;
    let index: usize = owner
        .strip_prefix("/ecspect/target/http_response_observation/")
        .and_then(|index| index.parse().ok())
        .ok_or(Refusal::Association)?;
    let observation = lookup(output.root(), OBSERVATIONS)
        .and_then(RawNode::items)
        .and_then(|mut records| records.nth(index))
        .ok_or(Refusal::Association)?;
    result.roots.push(pair(from.clone(), owner));
    result.references.push(pair(from.clone(), root_reference));
    for (member, reference) in [
        ("code", "code_ref"),
        ("body_length", "body_length_ref"),
        ("length", "length_ref"),
    ] {
        if input.get(member).is_some() {
            let pointer = observation
                .get(reference)
                .and_then(RawNode::string)
                .ok_or(Refusal::Association)?;
            result
                .fields
                .push(pair(format!("{from}/{member}"), pointer));
        }
    }
    for (member, field) in [
        ("status", "status_label"),
        ("message", "status_line"),
        ("latency", "latency_millis"),
    ] {
        if input.get(member).is_some() {
            result
                .fields
                .push(pair(format!("{from}/{member}"), format!("{owner}/{field}")));
        }
    }
    if input.get("content_type").is_some() {
        let header = observation
            .get("content_type_ref")
            .and_then(RawNode::string)
            .ok_or(Refusal::Association)?;
        result.fields.push(pair(
            format!("{from}/content_type"),
            format!("{header}/value"),
        ));
    }
    if let Some(headers) = input.get("http_headers").and_then(RawNode::items) {
        let links = observation
            .get("header_refs")
            .and_then(RawNode::items)
            .ok_or(Refusal::Association)?;
        if headers.len() != links.len() {
            return Err(Refusal::Association);
        }
        let source = format!("{from}/http_headers");
        if headers.len() == 0 {
            result.empty_collections.push(source.clone());
        }
        result
            .fields
            .push(pair(source.clone(), format!("{owner}/header_refs")));
        for (index, (header, link)) in headers.zip(links).enumerate() {
            let target = link.string().ok_or(Refusal::Association)?;
            let path = format!("{source}/{index}");
            for (member, _, _) in HEADER_FIELDS {
                result.fields.push(pair(
                    format!("{path}/{member}"),
                    format!("{target}/{member}"),
                ));
            }
            unconverted(
                &path,
                header,
                |name| name == "name" || name == "value",
                &mut result.unconverted_source_paths,
            );
        }
    }
    unconverted(
        &from,
        input,
        |name| RESPONSE_FIELDS.iter().any(|field| field.0 == name),
        &mut result.unconverted_source_paths,
    );
    Ok(())
}
