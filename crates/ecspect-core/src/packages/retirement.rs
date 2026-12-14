//! Observations only: no semantic approval, schema validation, rewrite or cleanup.
use super::{Composition, Deprecation, MigrationKind, PackageIdentity, files, invalid};
use crate::{
    Error,
    raw_document::{Kind, RawDocument, RawNode},
};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationState {
    Present,
    Absent,
    Blocked,
    ArrayBoundary,
    DottedKey,
}

/// Location of the value or first unresolved path component, without its data.
#[derive(Debug, Serialize)]
pub struct FieldObservation {
    pub state: ObservationState,
    pub pointer: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RetirementStatus {
    SourceAbsent,
    SourceBlocked,
    TargetBlocked,
    OccurrenceMappingRequired,
    FlatKeyCompatibilityRequired,
    ManualRequired,
    /// Identity intent and absent target; semantic approval/validation still needed.
    CopyCandidate,
    /// Mathematical JSON value equality is not semantic equivalence or byte equality.
    EqualValues,
    TargetConflict,
}

#[derive(Debug, Serialize)]
pub struct DeprecationFinding<'a> {
    pub package: &'a PackageIdentity,
    pub declaration: &'a Deprecation,
    pub source: FieldObservation,
    pub replacement: FieldObservation,
    pub status: RetirementStatus,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditMode {
    AuditOnly,
}

/// Derived observations, never a conversion, publication or cleanup receipt.
/// The caller must retain the input bytes separately; hashes cannot restore them.
#[derive(Debug, Serialize)]
pub struct DeprecationReport<'a> {
    pub mode: AuditMode,
    pub composition_sha256: &'a str,
    pub input_sha256: String,
    pub findings: Vec<DeprecationFinding<'a>>,
}

struct Rule<'a> {
    package: &'a PackageIdentity,
    declaration: &'a Deprecation,
    source: Vec<&'a str>,
    target: Vec<&'a str>,
}

/// Reusable read-only audit prepared from admitted Nickel package declarations.
/// The composition is borrowed. No filesystem access or Nickel evaluation occurs
/// per input. Call dataset validation separately; even invalid values are observed.
pub struct DeprecationAudit<'a> {
    fingerprint: String,
    rules: Vec<Rule<'a>>,
}

impl<'a> DeprecationAudit<'a> {
    /// Prepare up to 4,096 declarations from a verified composition.
    ///
    /// # Errors
    /// Refuses excessive declarations, invalid provenance or receipt serialization.
    pub fn compile(composition: &'a Composition) -> Result<Self, Error> {
        if composition.deprecations().len() > 4096 {
            return Err(invalid("retirement audit declaration limit exceeded"));
        }
        let fingerprint = composition.fingerprint()?;
        let mut rules = Vec::with_capacity(composition.deprecations().len());
        for advisory in composition.deprecations() {
            let package = composition
                .packages()
                .iter()
                .find(|p| p.id == advisory.package)
                .ok_or_else(|| invalid("retirement package identity missing"))?;
            rules.push(Rule {
                package,
                declaration: &advisory.declaration,
                source: advisory.declaration.field.split('.').collect(),
                target: advisory.declaration.replacement.split('.').collect(),
            });
        }
        rules.sort_by_key(|r| (&r.package.id, &r.declaration.field));
        Ok(Self { fingerprint, rules })
    }

    /// Inspect canonical nested JSON without changing any value. Flat/mixed keys
    /// that could designate a requested path require explicit compatibility;
    /// arrays along paths require an explicit occurrence mapping. No pairing is
    /// inferred. Leaf arrays compare in order, retaining duplicate multiplicity.
    ///
    /// # Errors
    /// Refuses malformed/duplicate-key JSON, non-object inputs and RawDocument's
    /// default byte/depth/node limits. Never returns a partial report on error.
    pub fn audit_raw(&self, bytes: &[u8]) -> Result<DeprecationReport<'_>, Error> {
        // Parser diagnostics (including their error sources) can contain input
        // keys. This reporting boundary deliberately discards those strings.
        let document = RawDocument::parse(bytes)
            .map_err(|_| invalid("retirement audit input is invalid or exceeds JSON limits"))?;
        if document.root().kind() != Kind::Object {
            return Err(invalid("retirement audit requires a JSON object"));
        }
        let mut findings = Vec::with_capacity(self.rules.len());
        for rule in &self.rules {
            let source = observe(document.root(), &rule.source);
            let target = observe(document.root(), &rule.target);
            let status = status(&rule.declaration.migration.kind, &source, &target);
            findings.push(DeprecationFinding {
                package: rule.package,
                declaration: rule.declaration,
                source: source.observation,
                replacement: target.observation,
                status,
            });
        }
        Ok(DeprecationReport {
            mode: AuditMode::AuditOnly,
            composition_sha256: &self.fingerprint,
            input_sha256: files::hash(bytes),
            findings,
        })
    }
}

pub(crate) struct Resolved<'a> {
    pub observation: FieldObservation,
    pub node: Option<RawNode<'a>>,
}
fn unresolved(state: ObservationState, pointer: String) -> Resolved<'static> {
    Resolved {
        observation: FieldObservation { state, pointer },
        node: None,
    }
}
pub(crate) fn observe<'a>(mut node: RawNode<'a>, parts: &[&str]) -> Resolved<'a> {
    let mut pointer = String::new();
    for (index, part) in parts.iter().enumerate() {
        match node.kind() {
            Kind::Array => return unresolved(ObservationState::ArrayBoundary, pointer),
            Kind::Object => {}
            _ => return unresolved(ObservationState::Blocked, pointer),
        }
        // Admitted field paths contain ASCII name components (no '/' or '~').
        // Check joined prefixes even if a canonical branch also exists.
        let mut joined = (*part).to_owned();
        for next in &parts[index + 1..] {
            joined.push('.');
            joined.push_str(next);
            if node.get(&joined).is_some() {
                pointer.push('/');
                pointer.push_str(&joined);
                return unresolved(ObservationState::DottedKey, pointer);
            }
        }
        pointer.push('/');
        pointer.push_str(part);
        let Some(child) = node.get(part) else {
            return unresolved(ObservationState::Absent, pointer);
        };
        node = child;
    }
    Resolved {
        observation: FieldObservation {
            state: ObservationState::Present,
            pointer,
        },
        node: Some(node),
    }
}

fn status(kind: &MigrationKind, source: &Resolved<'_>, target: &Resolved<'_>) -> RetirementStatus {
    use ObservationState as S;
    use RetirementStatus as R;
    match source.observation.state {
        S::DottedKey => return R::FlatKeyCompatibilityRequired,
        S::ArrayBoundary => return R::OccurrenceMappingRequired,
        S::Blocked => return R::SourceBlocked,
        S::Absent => return R::SourceAbsent,
        S::Present => {}
    }
    match target.observation.state {
        S::DottedKey => return R::FlatKeyCompatibilityRequired,
        S::ArrayBoundary => return R::OccurrenceMappingRequired,
        S::Blocked => return R::TargetBlocked,
        S::Absent | S::Present => {}
    }
    if let (Some(source), Some(target)) = (source.node, target.node)
        && !source.same_value(target)
    {
        return R::TargetConflict;
    }
    match kind {
        MigrationKind::Manual => R::ManualRequired,
        MigrationKind::Identity if target.observation.state == S::Absent => R::CopyCandidate,
        MigrationKind::Identity => R::EqualValues,
    }
}
