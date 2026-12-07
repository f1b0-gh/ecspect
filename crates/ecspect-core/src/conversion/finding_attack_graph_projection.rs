//! Bind a source graph to the independently validated primary Finding.

use super::{
    FreshRecordPreconditions, Refusal, SourceObjectSelector, finding_attack_graph_records, hash,
    invalid,
};
use crate::{
    Error,
    packages::transition::edit::{LocatedEdit, Segment, render_at},
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;

const OWNER: &str = "/event/ecspect/primary_finding_graph";
const OWNER_PATH: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("primary_finding_graph"),
];

pub(crate) struct Prepared {
    source: SourceObjectSelector,
    class: String,
}

impl Prepared {
    pub(crate) fn compile(
        reference: &Value,
        class: &str,
        targets: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let source = SourceObjectSelector::from_reference(reference, class, &["finding_info"])?;
        let graph = SourceObjectSelector::from_reference(
            reference,
            class,
            &["finding_info", "attack_graph"],
        )?;
        if source.object_type() != "finding_info"
            || !source.is_singleton()
            || graph.object_type() != "graph"
            || !graph.is_singleton()
            || reference["classes"][class]["attributes"]["finding_info"]["requirement"]
                != "required"
            || reference["objects"]["finding_info"]["attributes"]["uid"]["type"] != "string_t"
            || targets.is_empty()
        {
            return Err(invalid(
                "Unexpected source or selection for primary Finding graph",
            ));
        }
        for target in targets {
            target.check_reference_binding(
                "primary_finding_graph_owner",
                "event.ecspect.primary_finding_graph.finding_ref",
                "entity",
                None,
            )?;
        }
        Ok(Self {
            source,
            class: class.into(),
        })
    }

    pub(crate) fn project(
        &self,
        source: &[u8],
        context: &[u8],
        proof: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<Option<String>, Refusal> {
        if source.len().max(context.len()) > Limits::default().max_bytes {
            return Err(Refusal::OutputLimit);
        }
        if hash(source) != proof.source_sha256 || hash(context) != proof.context_sha256 {
            return Err(Refusal::Association);
        }
        let source = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let context = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        if !native.validate(&context).structure_valid() {
            return Err(Refusal::ContextShape);
        }
        let selected = self
            .source
            .select(&source)
            .map_err(|_| Refusal::SourceValue)?;
        let [finding] = selected.occurrences.as_slice() else {
            return Err(Refusal::SourceValue);
        };
        let Some(graph) = finding.value.get("attack_graph") else {
            return Ok(None);
        };
        let uid = finding
            .value
            .get("uid")
            .and_then(RawNode::string)
            .ok_or(Refusal::SourceValue)?;
        let owner = context.root().get("entity").ok_or(Refusal::Association)?;
        if owner.get("id").and_then(RawNode::string) != Some(uid)
            || owner.get("sub_type").and_then(RawNode::string) != Some(&self.class)
        {
            return Err(Refusal::Association);
        }
        if resolve_pointer(context.root(), OWNER).is_some() {
            return Err(Refusal::TargetConflict);
        }
        let graph = finding_attack_graph_records::project(graph)?;
        let graph = serde_json::to_vec(&graph).map_err(|_| Refusal::Representation)?;
        let graph = RawDocument::parse(&graph).map_err(|_| Refusal::OutputLimit)?;
        let projected = render_at(
            context.root(),
            &[LocatedEdit {
                value: graph.root(),
                target: OWNER_PATH,
            }],
        )
        .map_err(|_| Refusal::TargetConflict)?
        .ok_or(Refusal::OutputLimit)?;
        let candidate =
            RawDocument::parse(projected.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&candidate).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        Ok(Some(projected))
    }
}
