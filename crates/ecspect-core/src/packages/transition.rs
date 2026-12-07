//! Source-bound identity conversion. Witnesses qualify finite examples, not all
//! producer semantics. No publication, source deletion or historical cleanup.
mod contract;
pub(crate) mod edit;
use super::{
    Deprecation, FieldObservation, MigrationKind, ObservationState, PackageIdentity, capture,
    files, invalid, retirement::observe,
};
use crate::{
    Error,
    dataset::DatasetPlan,
    raw_document::{Kind, Limits, RawDocument},
    validation::ValidationReport,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Copy,
    Move,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    InvalidInput,
    SourceInvalid,
    RuleRefused,
    TargetInvalid,
    OutputLimit,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConversionOutcome {
    Converted,
    Refused,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ValuePreservation {
    IdentityValuesPreserved,
    NotConverted,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleEffect {
    Absent,
    Copy,
    Move,
    AlreadyPresent,
    Blocked,
    Conflict,
    RepresentationConflict,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SemanticDecision {
    pub by: String,
    pub reason: String,
}
#[derive(Debug, Serialize)]
pub struct ExampleReceipt {
    pub id: String,
    pub input_sha256: String,
    pub expected_sha256: Option<String>,
    pub outcome: ConversionOutcome,
    pub refusal: Option<Refusal>,
}
/// Reproducible metadata, not a signed authorization or universal semantic proof.
#[derive(Debug, Serialize)]
pub struct TransitionIdentity {
    pub id: String,
    pub nickel_sha256: String,
    pub source_dataset_sha256: String,
    pub target_dataset_sha256: String,
    pub source_selection: String,
    pub target_selection: String,
    pub source_composition_sha256: String,
    pub dataset: String,
    pub source_version: String,
    pub target_version: String,
    pub decision: SemanticDecision,
    pub examples: Vec<ExampleReceipt>,
}
#[derive(Debug, Serialize)]
pub struct RuleResult<'a> {
    pub package: &'a PackageIdentity,
    pub declaration: &'a Deprecation,
    pub operation: Operation,
    pub source: FieldObservation,
    pub replacement: FieldObservation,
    /// Proposed effects only unless the whole conversion outcome is `converted`.
    pub effect: RuleEffect,
    pub creates_target: bool,
}
#[derive(Debug, Serialize)]
pub struct ConversionReport<'a> {
    pub format_version: u32,
    pub transition: &'a TransitionIdentity,
    pub input_sha256: String,
    pub candidate_sha256: Option<String>,
    pub outcome: ConversionOutcome,
    pub refusal: Option<Refusal>,
    pub value_preservation: ValuePreservation,
    pub source_validation: Option<ValidationReport<'a>>,
    pub target_validation: Option<ValidationReport<'a>>,
    pub rules: Vec<RuleResult<'a>>,
}
/// The original is borrowed intact; callers retain it before any later cleanup.
/// A candidate exists only after complete rule and target dataset validation.
/// Deliberately not Serialize/Debug: event data is obtained explicitly.
pub struct Conversion<'plan, 'input> {
    original: &'input [u8],
    candidate: Option<String>,
    report: ConversionReport<'plan>,
}
impl Conversion<'_, '_> {
    pub fn original(&self) -> &[u8] {
        self.original
    }
    pub fn candidate(&self) -> Option<&str> {
        self.candidate.as_deref()
    }
    pub fn report(&self) -> &ConversionReport<'_> {
        &self.report
    }
}
struct Rule<'a> {
    package: &'a PackageIdentity,
    declaration: &'a Deprecation,
    operation: Operation,
    source: Vec<&'a str>,
    target: Vec<&'a str>,
}
pub struct TransitionPlan<'a> {
    source: &'a DatasetPlan,
    target: &'a DatasetPlan,
    nickel: Vec<u8>,
    identity: TransitionIdentity,
    rules: Vec<Rule<'a>>,
}
fn overlap(a: &str, b: &str) -> bool {
    a == b
        || a.strip_prefix(b).is_some_and(|r| r.starts_with('.'))
        || b.strip_prefix(a).is_some_and(|r| r.starts_with('.'))
}
impl<'a> TransitionPlan<'a> {
    /// Admit a bounded standalone trusted Nickel transition and replay every
    /// authored witness. Each rule needs a positive example creating its target.
    /// Native endpoint coverage is required because dataset extras are open.
    ///
    /// # Errors
    /// Refuses unsupported metadata, pins/selections/coverage, manual or overlapping
    /// rules, mismatched/vacuous witnesses and resource limits. Nickel is trusted
    /// local code, not an evaluator CPU/memory sandbox.
    pub fn compile(
        source: &'a DatasetPlan,
        target: &'a DatasetPlan,
        nickel: &[u8],
    ) -> Result<Self, Error> {
        if nickel.len() > files::METADATA_BYTES {
            return Err(invalid("transition Nickel byte limit exceeded"));
        }
        let spec: contract::Spec = capture::metadata(nickel)
            .map_err(|_| invalid("invalid standalone Nickel transition metadata"))?;
        spec.check()?;
        if spec.source.dataset_sha256 != source.source_fingerprint()
            || spec.target.dataset_sha256 != target.source_fingerprint()
        {
            return Err(invalid("transition dataset fingerprint differs"));
        }
        if source.config().dataset != target.config().dataset {
            return Err(invalid("identity transition cannot rename event.dataset"));
        }
        let source_plan = source
            .base_plan(&spec.source.selection)
            .ok_or_else(|| invalid("transition source selection unknown"))?;
        let target_plan = target
            .base_plan(&spec.target.selection)
            .ok_or_else(|| invalid("transition target selection unknown"))?;
        let composition = source
            .composition()
            .ok_or_else(|| invalid("transition requires verified source packages"))?;
        let mut paths: Vec<&str> = Vec::new();
        let mut rules = Vec::with_capacity(spec.rules.len());
        for request in &spec.rules {
            let advisory = composition
                .deprecations()
                .iter()
                .find(|d| d.package == request.package && d.declaration.field == request.field)
                .ok_or_else(|| invalid("transition rule is not a verified deprecation"))?;
            let declaration = &advisory.declaration;
            if !matches!(declaration.migration.kind, MigrationKind::Identity) {
                return Err(invalid(
                    "transition requires identity intent; manual conversion has no implementation",
                ));
            }
            for path in [&declaration.field, &declaration.replacement] {
                if path.split('.').count() > 64 || paths.iter().any(|other| overlap(path, other)) {
                    return Err(invalid("overlapping or over-depth transition rule paths"));
                }
                paths.push(path.as_str());
            }
            if !source_plan.covers_native_field(&declaration.field)
                || !target_plan.covers_native_field(&declaration.replacement)
            {
                return Err(invalid(
                    "transition endpoints need unconditional native field coverage",
                ));
            }
            if !target_plan.replacement_is_current_base_field(&declaration.replacement) {
                return Err(invalid(
                    "transition replacement must remain a nondeprecated native base field in target",
                ));
            }
            let package = composition
                .packages()
                .iter()
                .find(|p| p.id == request.package)
                .ok_or_else(|| invalid("transition package identity missing"))?;
            rules.push(Rule {
                package,
                declaration,
                operation: request.operation,
                source: declaration.field.split('.').collect(),
                target: declaration.replacement.split('.').collect(),
            });
        }
        let identity = TransitionIdentity {
            id: spec.id,
            nickel_sha256: files::hash(nickel),
            source_dataset_sha256: spec.source.dataset_sha256,
            target_dataset_sha256: spec.target.dataset_sha256,
            source_selection: spec.source.selection,
            target_selection: spec.target.selection,
            source_composition_sha256: composition.fingerprint()?,
            dataset: source.config().dataset.clone(),
            source_version: source.release().version().into(),
            target_version: target.release().version().into(),
            decision: spec.decision,
            examples: Vec::new(),
        };
        let mut plan = Self {
            source,
            target,
            nickel: nickel.to_vec(),
            identity,
            rules,
        };
        let mut covered = vec![false; plan.rules.len()];
        let mut receipts = Vec::with_capacity(spec.examples.len());
        for example in spec.examples {
            let receipt = match example {
                contract::Example::Converted { id, raw, expected } => {
                    let expected_document =
                        RawDocument::parse(expected.as_bytes()).map_err(|_| {
                            invalid("transition expected example is invalid or exceeds JSON limits")
                        })?;
                    let result = plan.convert_raw(raw.as_bytes())?;
                    if result.candidate() != Some(expected_document.write_compact()?.as_str()) {
                        return Err(invalid(format!(
                            "transition example {id}: complete expected candidate differs or was refused"
                        )));
                    }
                    for (covered, rule) in covered.iter_mut().zip(&result.report.rules) {
                        *covered |= rule.creates_target;
                    }
                    ExampleReceipt {
                        id,
                        input_sha256: files::hash(raw.as_bytes()),
                        expected_sha256: Some(files::hash(expected.as_bytes())),
                        outcome: ConversionOutcome::Converted,
                        refusal: None,
                    }
                }
                contract::Example::Refused { id, raw, reason } => {
                    let result = plan.convert_raw(raw.as_bytes())?;
                    if result.report.refusal != Some(reason) || result.candidate().is_some() {
                        return Err(invalid(format!(
                            "transition example {id}: expected refusal differs"
                        )));
                    }
                    ExampleReceipt {
                        id,
                        input_sha256: files::hash(raw.as_bytes()),
                        expected_sha256: None,
                        outcome: ConversionOutcome::Refused,
                        refusal: Some(reason),
                    }
                }
            };
            receipts.push(receipt);
        }
        if covered.iter().any(|v| !v) {
            return Err(invalid(
                "each transition rule needs a positive example creating its target",
            ));
        }
        plan.identity.examples = receipts;
        Ok(plan)
    }
    /// Exact admitted Nickel, including witnesses; retain once for replay.
    pub fn nickel_source(&self) -> &[u8] {
        &self.nickel
    }
    pub fn identity(&self) -> &TransitionIdentity {
        &self.identity
    }

    /// Deterministically replay the original input. No I/O, interpretation,
    /// in-place mutation, deletion or publication occurs. Parser messages are
    /// redacted; validation diagnostics retain their normal SDK document paths.
    ///
    /// # Errors
    /// Oversized input or an internal preparation/edit invariant failure. Bounded
    /// invalid data and target/rule refusals are reported without any candidate.
    pub fn convert_raw<'plan, 'input>(
        &'plan self,
        bytes: &'input [u8],
    ) -> Result<Conversion<'plan, 'input>, Error> {
        if bytes.len() > Limits::default().max_bytes {
            return Err(invalid("transition input byte limit exceeded"));
        }
        let mut report = ConversionReport {
            format_version: 1,
            transition: &self.identity,
            input_sha256: files::hash(bytes),
            candidate_sha256: None,
            outcome: ConversionOutcome::Refused,
            refusal: Some(Refusal::InvalidInput),
            value_preservation: ValuePreservation::NotConverted,
            source_validation: None,
            target_validation: None,
            rules: Vec::with_capacity(self.rules.len()),
        };
        let Ok(document) = RawDocument::parse(bytes) else {
            return Ok(refused(bytes, report));
        };
        if document.root().kind() != Kind::Object {
            return Ok(refused(bytes, report));
        }
        let source = self
            .source
            .validate(&self.identity.source_selection, &document)?;
        let valid = source.structure_valid();
        report.source_validation = Some(source);
        if !valid {
            report.refusal = Some(Refusal::SourceInvalid);
            return Ok(refused(bytes, report));
        }
        let mut edits = Vec::with_capacity(self.rules.len());
        let mut blocked = false;
        for rule in &self.rules {
            let source = observe(document.root(), &rule.source);
            let target = observe(document.root(), &rule.target);
            let mut creates = false;
            let effect = if [source.observation.state, target.observation.state]
                .iter()
                .any(|s| !matches!(s, ObservationState::Present | ObservationState::Absent))
            {
                blocked = true;
                RuleEffect::Blocked
            } else if let Some(value) = source.node {
                let matches = target
                    .node
                    .map(|n| {
                        Ok::<_, Error>((
                            value.same_value(n),
                            value.write_compact()? == n.write_compact()?,
                        ))
                    })
                    .transpose()?;
                match matches {
                    Some((false, _)) => {
                        blocked = true;
                        RuleEffect::Conflict
                    }
                    Some((true, false)) => {
                        blocked = true;
                        RuleEffect::RepresentationConflict
                    }
                    Some((true, true)) | None => {
                        creates = target.node.is_none();
                        edits.push(edit::Edit {
                            value,
                            source: &rule.source,
                            target: &rule.target,
                            create: creates,
                            remove: rule.operation == Operation::Move,
                        });
                        match rule.operation {
                            Operation::Move => RuleEffect::Move,
                            Operation::Copy if creates => RuleEffect::Copy,
                            Operation::Copy => RuleEffect::AlreadyPresent,
                        }
                    }
                }
            } else {
                RuleEffect::Absent
            };
            report.rules.push(RuleResult {
                package: rule.package,
                declaration: rule.declaration,
                operation: rule.operation,
                source: source.observation,
                replacement: target.observation,
                effect,
                creates_target: creates,
            });
        }
        if blocked {
            report.refusal = Some(Refusal::RuleRefused);
            return Ok(refused(bytes, report));
        }
        let Some(candidate) = edit::render(document.root(), &edits)? else {
            report.refusal = Some(Refusal::OutputLimit);
            return Ok(refused(bytes, report));
        };
        let Ok(candidate_document) = RawDocument::parse(candidate.as_bytes()) else {
            report.refusal = Some(Refusal::OutputLimit);
            return Ok(refused(bytes, report));
        };
        let target = self
            .target
            .validate(&self.identity.target_selection, &candidate_document)?;
        let valid = target.structure_valid();
        report.target_validation = Some(target);
        if !valid {
            report.refusal = Some(Refusal::TargetInvalid);
            return Ok(refused(bytes, report));
        }
        report.refusal = None;
        report.outcome = ConversionOutcome::Converted;
        report.value_preservation = ValuePreservation::IdentityValuesPreserved;
        report.candidate_sha256 = Some(files::hash(candidate.as_bytes()));
        Ok(Conversion {
            original: bytes,
            candidate: Some(candidate),
            report,
        })
    }
}
fn refused<'plan, 'input>(
    original: &'input [u8],
    report: ConversionReport<'plan>,
) -> Conversion<'plan, 'input> {
    Conversion {
        original,
        candidate: None,
        report,
    }
}
