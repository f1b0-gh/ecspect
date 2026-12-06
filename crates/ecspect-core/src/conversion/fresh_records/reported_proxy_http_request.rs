//! Guard and report the native placement of an independently owned proxy request.

use super::super::{Error, FreshRecordPreconditions, Refusal, SourceObjectSelector, hash, invalid};
use crate::{
    conversion::anchored_records::{FreshLinkedRecordResult, RecordPair},
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;

mod assembly;
mod contract;
mod placement;
mod primary_context;
pub(crate) use placement::Placement;
mod records;
mod url;

pub(super) use contract::descriptions;

const OBSERVATIONS: &str = "ecspect.target.http_request_observation";
const HEADERS: &str = "ecspect.target.http_request_source_header";
const CATEGORY: &str = "url.ecspect.details.categories.kind";

pub(super) const POOLS: [&str; 6] = [
    "http",
    "url",
    "user_agent",
    "related.ip",
    OBSERVATIONS,
    HEADERS,
];

pub(in crate::conversion) struct Prepared {
    placement: Placement,
    guarded_primary: bool,
    selector: SourceObjectSelector,
    contract: contract::Contract,
}

impl Prepared {
    pub(super) fn compile(
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
        placement: Placement,
    ) -> Result<Self, Error> {
        let selector =
            SourceObjectSelector::from_reference(reference, class, &[placement.source()])?;
        let mut target_categories = None;
        for plan in plans {
            for path in ["http", "url", "user_agent", OBSERVATIONS, HEADERS] {
                if !plan.object_selector(path)?.admits_root_array() {
                    return Err(invalid("HTTP request pools must admit addressable arrays"));
                }
            }
            let allowed = plan.required_keyword_domain(CATEGORY)?;
            if target_categories
                .as_ref()
                .is_some_and(|values| *values != allowed)
            {
                return Err(invalid("HTTP request routes disagree about URL categories"));
            }
            target_categories = Some(allowed);
            plan.check_inline_record_construction(
                placement.binding(),
                placement.target(),
                OBSERVATIONS,
                false,
            )?;
        }
        let categories = target_categories.ok_or_else(|| invalid("missing proxy request route"))?;
        Ok(Self {
            placement,
            guarded_primary: placement == Placement::Event && class == "http_activity",
            selector,
            contract: contract::compile(reference, class, &categories, placement)?,
        })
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
        if !plan.validate(&original).structure_valid() {
            return Err(Refusal::ContextShape);
        }
        let selection = self
            .selector
            .select(&input)
            .map_err(|_| Refusal::SourceValue)?;
        let mut result = FreshLinkedRecordResult {
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: String::new(),
            candidate: staged.into(),
            roots: Vec::new(),
            fields: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: Vec::new(),
            absent: selection.absent,
            empty_collections: Vec::new(),
        };
        match selection.occurrences.as_slice() {
            [] => {}
            [request] => {
                let existing_primary = self.guarded_primary
                    && plan
                        .sources()
                        .any(|source| source.id == "events/network/http");
                if existing_primary
                    && primary_context::primary_method(original.root(), request.value)?.is_none()
                {
                    return Err(Refusal::ContextRequirement);
                }
                self.placement
                    .require_unoccupied(original.root(), existing_primary)?;
                let staged =
                    RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
                let methods: Vec<_> = self.contract.methods.iter().map(String::as_str).collect();
                let categories: Vec<_> = self
                    .contract
                    .categories
                    .iter()
                    .map(|(code, name)| (*code, name.as_str()))
                    .collect();
                let candidate = assembly::insert(
                    staged.root(),
                    request.value,
                    &methods,
                    &categories,
                    self.placement,
                    existing_primary,
                )?;
                result.context_relocations = candidate
                    .wrapped
                    .iter()
                    .map(|path| pair(*path, format!("{path}/0")))
                    .collect();
                result.unconverted_source_paths = candidate.unconverted;
                result.candidate = candidate.raw;
                let output = RawDocument::parse(result.candidate.as_bytes())
                    .map_err(|_| Refusal::OutputLimit)?;
                if !plan.validate(&output).structure_valid() {
                    return Err(Refusal::TargetInvalid);
                }
                let (owner, fields) = report(
                    request.value,
                    &output,
                    plan,
                    &mut result.empty_collections,
                    self.placement,
                )?;
                result
                    .roots
                    .push(pair(self.placement.source_pointer(), owner));
                result.references.push(pair(
                    self.placement.source_pointer(),
                    self.placement.pointer(),
                ));
                result.fields = fields;
            }
            _ => return Err(Refusal::SourceValue),
        }
        result.candidate_sha256 = hash(result.candidate.as_bytes());
        Ok(result)
    }
}

fn pair(source: impl Into<String>, target: impl Into<String>) -> RecordPair {
    RecordPair {
        source: source.into(),
        target: target.into(),
    }
}

fn link<'a>(node: RawNode<'a>, name: &str) -> Result<&'a str, Refusal> {
    node.get(name)
        .and_then(RawNode::string)
        .ok_or(Refusal::Association)
}

fn report(
    request: RawNode<'_>,
    output: &RawDocument<'_>,
    plan: &ValidationPlan,
    empty: &mut Vec<String>,
    placement: Placement,
) -> Result<(String, Vec<RecordPair>), Refusal> {
    let source_root = placement.source_pointer();
    let root_link = placement.pointer();
    let owner = resolve_pointer(output.root(), root_link)
        .and_then(RawNode::string)
        .ok_or(Refusal::Association)?;
    plan.verify_constructed_inline_links(placement.binding(), &[(root_link, owner)], output)
        .map_err(|_| Refusal::Association)?;
    let observation = resolve_pointer(output.root(), owner).ok_or(Refusal::Association)?;
    let mut fields = Vec::new();
    for (input, reference) in [
        ("uid", "uid_ref"),
        ("http_method", "method_ref"),
        ("referrer", "referrer_ref"),
        ("body_length", "body_length_ref"),
        ("length", "length_ref"),
        ("version", "version_ref"),
        ("user_agent", "user_agent_ref"),
    ] {
        if request.get(input).is_some() {
            fields.push(pair(
                format!("{source_root}/{input}"),
                link(observation, reference)?,
            ));
        }
    }
    if request.get("args").is_some() {
        fields.push(pair(
            format!("{source_root}/args"),
            format!("{owner}/source_args"),
        ));
    }
    if let Some(source_url) = request.get("url") {
        let url_owner = link(observation, "url_ref")?;
        let native = url_owner
            .strip_suffix("/ecspect/http_request")
            .ok_or(Refusal::Association)?;
        fields.push(pair(format!("{source_root}/url"), native));
        for (input, target) in url::report_fields() {
            if let Some(value) = source_url.get(input) {
                let source = format!("{source_root}/url/{input}");
                if value.items().is_some_and(|items| items.len() == 0) {
                    empty.push(source.clone());
                }
                fields.push(pair(source, format!("{native}/{target}")));
            }
        }
    }
    for (member, reference) in [
        ("http_headers", "header_refs"),
        ("x_forwarded_for", "x_forwarded_for_refs"),
    ] {
        let Some(values) = request.get(member).and_then(RawNode::items) else {
            continue;
        };
        let links = observation
            .get(reference)
            .and_then(RawNode::items)
            .ok_or(Refusal::Association)?;
        if values.len() != links.len() {
            return Err(Refusal::Association);
        }
        let source = format!("{source_root}/{member}");
        if values.len() == 0 {
            empty.push(source.clone());
        }
        fields.push(pair(source.clone(), format!("{owner}/{reference}")));
        for (index, reference) in links.enumerate() {
            let target = reference.string().ok_or(Refusal::Association)?;
            let occurrence = format!("{source}/{index}");
            if member == "http_headers" {
                for field in ["name", "value"] {
                    fields.push(pair(
                        format!("{occurrence}/{field}"),
                        format!("{target}/{field}"),
                    ));
                }
            } else {
                fields.push(pair(occurrence, target));
            }
        }
    }
    Ok((owner.into(), fields))
}
