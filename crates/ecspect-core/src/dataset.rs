//! Native dataset selection. Declared roles/freshness are not observations.
mod compilation;
mod contracts;
mod release;
use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    compilation::CompilationProgress,
    packages::{Composition, PackageDeprecation},
    raw_document::RawDocument,
    validation::{
        DefinitionSource, Diagnostic, SourceDiagnostic, ValidationPlan, ValidationReport,
    },
};
use chrono::NaiveDate;
pub use contracts::{DeclaredSelection, SourceContracts};
pub use release::Release;
pub(crate) use release::version as release_version;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
fn invalid(reason: &str) -> Error {
    Error::Invalid(reason.into())
}
fn date(s: &str) -> Result<NaiveDate, Error> {
    let parsed = NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|_| invalid("invalid declaration date"))?;
    if parsed.format("%Y-%m-%d").to_string() != s {
        return Err(invalid("canonical declaration date required"));
    }
    Ok(parsed)
}
fn snake(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 512
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DatasetConfig {
    pub format_version: u32,
    pub dataset: String,
    pub catalogue_version: String,
    pub ecs_version: String,
    pub roles_populated: Vec<String>,
    #[serde(default)]
    pub stale_after: Option<String>,
    pub selections: Vec<DatasetSelection>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileName {
    pub domain: String,
    pub name: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DatasetSelection {
    Event {
        id: String,
        class: String,
        activity: String,
        #[serde(default)]
        profiles: Vec<ProfileName>,
    },
    State {
        id: String,
        name: String,
    },
    Record {
        id: String,
        name: String,
    },
}
impl DatasetSelection {
    pub fn id(&self) -> &str {
        match self {
            Self::Event { id, .. } | Self::State { id, .. } | Self::Record { id, .. } => id,
        }
    }
    fn key(&self) -> (Kind, &str, &str) {
        match self {
            Self::Event {
                class, activity, ..
            } => (Kind::Event, class, activity),
            Self::State { name, .. } => (Kind::State, name, ""),
            Self::Record { name, .. } => (Kind::Record, name, ""),
        }
    }
}
impl DatasetConfig {
    fn check(
        &self,
        config_id: &str,
        release: &Release,
        allowed_roles: &BTreeSet<String>,
    ) -> Result<(), Error> {
        if self.format_version != 1
            || self.dataset.is_empty()
            || self.dataset.len() > 512
            || self.dataset.trim() != self.dataset
            || self.dataset.contains(['*', '?', '[', ']'])
            || self.catalogue_version != release.version()
            || self.ecs_version != release.ecs_version()
            || self.selections.is_empty()
            || self.selections.len() > 64
        {
            return Err(invalid(
                "invalid dataset identity, exact versions or selection count",
            ));
        }
        let mut roles = BTreeSet::new();
        if self
            .roles_populated
            .iter()
            .any(|r| !allowed_roles.contains(r) || !roles.insert(r))
        {
            return Err(invalid("roles must be known and unique declarations"));
        }
        if let Some(d) = &self.stale_after {
            date(d)?;
        }
        let mut ids = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for selection in &self.selections {
            (|| {
                let (_, name, activity) = selection.key();
                if !snake(selection.id())
                    || !ids.insert(selection.id())
                    || !snake(name)
                    || !keys.insert(selection.key())
                {
                    return Err(invalid("duplicate or invalid selection identity"));
                }
                if let DatasetSelection::Event { profiles, .. } = selection {
                    let mut names = BTreeSet::new();
                    if !snake(activity)
                        || profiles.len() > 64
                        || profiles.iter().any(|p| {
                            !snake(&p.name)
                                || !snake(&p.domain)
                                || !names.insert((&p.domain, &p.name))
                        })
                    {
                        return Err(invalid("invalid activity or duplicate profile selection"));
                    }
                }
                Ok(())
            })()
            .map_err(|source| Error::Selection {
                configuration: config_id.into(),
                selection: selection.id().into(),
                source: Box::new(source),
            })?;
        }
        Ok(())
    }
}
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationFreshness {
    NotDeclared,
    Current,
    Stale,
}
/// Immutable plan and declared context. No transport or automatic selection fallback.
pub struct DatasetPlan {
    config: DatasetConfig,
    release: Arc<Release>,
    config_source: DefinitionSource,
    release_source: DefinitionSource,
    plans: BTreeMap<String, ValidationPlan>,
    source_fingerprint: String,
    catalogue_fingerprint: String,
    composition: Option<Arc<Composition>>,
}
impl DatasetPlan {
    /// Verified package provenance shared across the admitted batch, if composed.
    pub fn composition(&self) -> Option<&Composition> {
        self.composition.as_deref()
    }
    /// Catalogue declarations, not evidence that an event uses a deprecated field.
    pub fn catalogue_advisories(&self) -> &[PackageDeprecation] {
        self.composition().map_or(&[], Composition::deprecations)
    }
    /// Compile a current, explicitly named Nickel dataset and release. Uses a fresh
    /// manifest and compares maintained source snapshots before and after resolution.
    /// No historical fallback, publication claim or proof of producer semantics.
    pub fn compile(
        catalogue: &Catalogue,
        release_id: &str,
        config_id: &str,
    ) -> Result<Self, Error> {
        Self::compile_with_observer(catalogue, release_id, config_id, &mut |_| {})
    }

    /// Same admission as `compile`, with synchronous notifications of completed
    /// preparation phases. Inputs must remain stable, including in the observer.
    /// Snapshots checked after callbacks refuse observed changes; they do not
    /// isolate evaluation from arbitrary concurrent filesystem change-and-restore.
    /// No output is logged here.
    pub fn compile_with_observer(
        catalogue: &Catalogue,
        release_id: &str,
        config_id: &str,
        observer: &mut dyn FnMut(CompilationProgress),
    ) -> Result<Self, Error> {
        Self::compile_many_with_observer(catalogue, release_id, &[config_id], observer)?
            .pop()
            .ok_or_else(|| invalid("missing compiled dataset"))
    }
    /// Atomically compile 1..64 distinct datasets, each with at most 64 selections.
    /// Shared source preparation; returned plans retain the requested order.
    pub fn compile_many(
        catalogue: &Catalogue,
        release_id: &str,
        config_ids: &[&str],
    ) -> Result<Vec<Self>, Error> {
        Self::compile_many_with_observer(catalogue, release_id, config_ids, &mut |_| {})
    }
    /// Same batch admission with one completed-phase notification per shared phase.
    /// No partial plans are returned if any member or the final source check fails.
    pub fn compile_many_with_observer(
        catalogue: &Catalogue,
        release_id: &str,
        config_ids: &[&str],
        observer: &mut dyn FnMut(CompilationProgress),
    ) -> Result<Vec<Self>, Error> {
        compilation::compile(catalogue, release_id, config_ids, observer)
    }
    /// Exact maintained Nickel snapshot shared by this compilation's dataset plans.
    pub fn catalogue_fingerprint(&self) -> &str {
        &self.catalogue_fingerprint
    }
    /// Evaluated Nickel configuration identity, distinct from the release identity.
    pub fn config_source(&self) -> &DefinitionSource {
        &self.config_source
    }
    pub fn config(&self) -> &DatasetConfig {
        &self.config
    }
    pub fn release(&self) -> &Release {
        &self.release
    }
    pub fn release_source(&self) -> &DefinitionSource {
        &self.release_source
    }
    /// Content identity, not a signature, semantic qualification or executable hash.
    pub fn source_fingerprint(&self) -> &str {
        &self.source_fingerprint
    }
    pub fn selection_ids(&self) -> impl Iterator<Item = &str> {
        self.plans.keys().map(String::as_str)
    }
    /// Base structural plan only: use validate_raw for dataset admission.
    pub fn base_plan(&self, id: &str) -> Option<&ValidationPlan> {
        self.plans.get(id)
    }
    pub fn declaration_freshness_on(&self, as_of: &str) -> Result<DeclarationFreshness, Error> {
        let today = date(as_of)?;
        Ok(match &self.config.stale_after {
            None => DeclarationFreshness::NotDeclared,
            Some(end) if today > date(end)? => DeclarationFreshness::Stale,
            Some(_) => DeclarationFreshness::Current,
        })
    }
    pub fn validate_raw(
        &self,
        selection: &str,
        bytes: &[u8],
    ) -> Result<ValidationReport<'_>, Error> {
        let plan = self
            .plans
            .get(selection)
            .ok_or_else(|| invalid("unknown dataset selection"))?;
        let document = RawDocument::parse(bytes)?;
        Ok(self.validate_plan(plan, &document))
    }
    /// Validate an already parsed exact document with the same dataset admission.
    pub fn validate(
        &self,
        selection: &str,
        document: &RawDocument<'_>,
    ) -> Result<ValidationReport<'_>, Error> {
        let plan = self
            .plans
            .get(selection)
            .ok_or_else(|| invalid("unknown dataset selection"))?;
        Ok(self.validate_plan(plan, document))
    }
    fn validate_plan<'a>(
        &'a self,
        plan: &'a ValidationPlan,
        document: &RawDocument<'_>,
    ) -> ValidationReport<'a> {
        let mut report = plan.validate(document);
        if document
            .root()
            .get("event")
            .and_then(|n| n.get("dataset"))
            .and_then(|n| n.string())
            != Some(self.config.dataset.as_str())
        {
            report.diagnostics.push(SourceDiagnostic {
                source: &self.config_source,
                diagnostic: Diagnostic {
                    code: "dataset",
                    path: "/event/dataset".into(),
                    message: "exact configured dataset is required".into(),
                },
            });
        }
        report
    }
}

impl DatasetPlan {
    /// Prepare the policy for exactly one declared dataset selection.
    pub fn flat_key_policy(
        &self,
        selection: &str,
    ) -> Result<crate::raw_document::FlatKeyPolicy, Error> {
        let plan = self
            .plans
            .get(selection)
            .ok_or_else(|| invalid("unknown dataset selection"))?;
        let mut policy = plan.flat_key_policy()?;
        policy.insert("event.dataset", crate::raw_document::KeyBoundary::Leaf)?;
        Ok(policy)
    }
}

/// Compatibility is bound to one selection within this admitted dataset.
pub struct CompatibleDataset<'p> {
    dataset: &'p DatasetPlan,
    plan: &'p ValidationPlan,
    policy: crate::raw_document::FlatKeyPolicy,
}
impl DatasetPlan {
    pub fn with_flat_keys(&self, selection: &str) -> Result<CompatibleDataset<'_>, Error> {
        let plan = self
            .plans
            .get(selection)
            .ok_or_else(|| invalid("unknown dataset selection"))?;
        Ok(CompatibleDataset {
            dataset: self,
            plan,
            policy: self.flat_key_policy(selection)?,
        })
    }
}
impl<'p> CompatibleDataset<'p> {
    pub fn prepare<'i>(
        &self,
        bytes: &'i [u8],
    ) -> Result<crate::validation::PreparedValidation<'p, 'i>, Error> {
        let adapted = self.policy.adapt(bytes)?;
        let report = self.dataset.validate_plan(self.plan, adapted.document());
        Ok(crate::validation::PreparedValidation::new(adapted, report))
    }
}

impl DatasetPlan {
    /// Storage envelope of every configured selection, plus the dataset identity field.
    /// Incompatible shapes refuse one common mapping; no selection is silently omitted.
    pub fn mapping_shape(&self) -> Result<crate::validation::MappingShape, Error> {
        let mut builder = crate::validation::mapping_shape::Builder::default();
        builder.declared(
            "event.dataset",
            "keyword",
            crate::validation::MappingCardinality::Scalar,
        )?;
        for plan in self.plans.values() {
            plan.add_mapping(&mut builder)?;
        }
        Ok(builder.finish())
    }
}
