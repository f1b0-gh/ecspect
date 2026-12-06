//! Selected native reference readers, shared without exporting JSON Schema.
use super::Diagnostic;
use super::{EventPlan, SchemaCompiler, invalid, references::Reference};
use crate::raw_document::{RawDocument, RawNode};
use crate::{
    Error,
    model::{definitions::EventSchema, relations::ValueType},
};
use std::{collections::BTreeMap, sync::Arc};

pub struct ReferenceValue<'a> {
    pub source: String,
    pub target: String,
    pub value: RawNode<'a>,
}
#[must_use]
pub struct ReferenceReport<'a> {
    pub values: Vec<ReferenceValue<'a>>,
    pub diagnostics: Vec<Diagnostic>,
}

pub(crate) struct ReferenceContext {
    references: BTreeMap<String, Arc<Reference>>,
    fields: Arc<super::Body>,
}
/// Admitted binding and projection; class-wide validation is a separate gate.
pub struct ReferencePlan {
    reference: Arc<Reference>,
    suffix: String,
    projection: Option<Arc<super::Body>>,
}
impl SchemaCompiler {
    pub(crate) fn observable_context(&self, event: EventSchema) -> Result<ReferenceContext, Error> {
        self.compile_event(event)
            .and_then(EventPlan::into_reference_context)
    }
}
impl ReferenceContext {
    pub(super) fn new(references: Vec<Reference>, fields: super::Body) -> Self {
        Self {
            fields: Arc::new(fields),
            references: references
                .into_iter()
                .map(|reference| (reference.name().to_owned(), Arc::new(reference)))
                .collect(),
        }
    }
    pub(crate) fn select(
        &self,
        binding: &str,
        input: &str,
        target: &str,
        kind: ValueType,
    ) -> Result<ReferencePlan, Error> {
        let reference = self
            .references
            .get(binding)
            .ok_or_else(|| invalid(binding, "native reference binding absent"))?;
        let suffix = reference.observable_suffix(input, target, kind)?;
        Ok(ReferencePlan {
            reference: Arc::clone(reference),
            projection: (!suffix.is_empty()).then(|| Arc::clone(&self.fields)),
            suffix,
        })
    }
}
impl ReferencePlan {
    /// Resolve occurrences with the same checks as native reference validation.
    /// Values are borrowed, retaining original numbers; primitive observable value
    /// checks and whole-event admission remain separate responsibilities.
    pub fn evaluate<'a>(&self, document: &'a RawDocument<'_>) -> ReferenceReport<'a> {
        let root = document.root();
        let mut values = Vec::new();
        let mut diagnostics = Vec::new();
        if root.kind() != crate::raw_document::Kind::Object {
            super::diagnostic(
                &mut diagnostics,
                "reference_record",
                "",
                "reference reader requires an object",
            );
            return ReferenceReport {
                values,
                diagnostics,
            };
        }
        let mut projection_issues = Vec::new();
        let mut guard_issues = Vec::new();
        self.reference.check_with_matches(
            root,
            &mut diagnostics,
            |source, target| {
                let target = format!("{target}{}", self.suffix);
                match super::reference_ownership::resolve(root, &target) {
                    Some(value) if self.projection.as_ref().is_none_or(|body| body.observable_projection(root, &target) == Ok(true)) => values.push(ReferenceValue {
                        source: source.into(),
                        target,
                        value,
                    }),
                    _ => super::diagnostic(
                        &mut projection_issues,
                        "reference_projection",
                        source,
                        "projected target field absent, undeclared or invalid in its active field body",
                    ),
                }
            },
            |source| {
                super::diagnostic(
                    &mut guard_issues,
                    "reference_guard",
                    source,
                    "native reference guard failed; see detailed diagnostics",
                );
            },
        );
        // A malformed source reader is not a collection of trustworthy occurrences.
        // An individual unresolved target or mirror remains a local failure.
        if diagnostics.iter().any(|issue| issue.code == "route_shape") {
            values.clear();
        }
        diagnostics.extend(projection_issues);
        diagnostics.extend(guard_issues);
        ReferenceReport {
            values,
            diagnostics,
        }
    }
    pub fn binding(&self) -> &str {
        self.reference.name()
    }
    /// JSON Pointer suffix appended only after the referenced occurrence qualifies.
    pub fn target_suffix(&self) -> &str {
        &self.suffix
    }
}
