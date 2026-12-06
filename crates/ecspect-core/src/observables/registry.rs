//! Source-bound startup admission; extraction itself performs no source I/O.
use super::{
    Compiler, Plan, budget,
    extract::{ExtractionError, ExtractionLimits, ExtractionReport},
};
use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    compatibility::{Compatibility, Finding},
    compilation::{CompilationPhase, CompilationProgress},
    model::{Definition, observables::ValueSelector},
    packages::{self, Composition},
    raw_document::RawDocument,
    snapshot,
    validation::{
        DefinitionSource, SchemaCompiler,
        selection::{load, source_hash},
    },
};
use serde::Serialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    sync::Arc,
    time::Instant,
};

#[derive(Debug)]
#[non_exhaustive]
pub enum RegistryError {
    Source(Error),
    Recipes(Vec<Finding>),
}
impl From<Error> for RegistryError {
    fn from(error: Error) -> Self {
        Self::Source(error)
    }
}
impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(e) => e.fmt(f),
            Self::Recipes(findings) => write!(
                f,
                "observable admission refused: {} findings",
                findings.len()
            ),
        }
    }
}
impl std::error::Error for RegistryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Source(e) => Some(e),
            Self::Recipes(_) => None,
        }
    }
}
/// Compiled recipes and startup provenance. This is not event classification,
/// producer proof, an index publication receipt, or a binary attestation.
pub struct Registry {
    plan: Plan,
    fingerprint: String,
    catalogue_fingerprint: String,
    sources: Vec<Arc<DefinitionSource>>,
    composition: Option<Composition>,
}
/// Compact linkage to one registry. Extraction limits cover `extraction`; this
/// envelope adds a fixed-size source fingerprint. Serialize directly to JSON to
/// retain exact numeric tokens, without an intermediate serde_json::Value.
/// The caller must retain the requested names (empty means all) and extraction
/// limits for replay, especially for a negative result: the source fingerprint
/// identifies the catalogue, not which recipes were attempted on this event.
#[derive(Debug, Serialize)]
pub struct BoundReport<'registry, 'document> {
    pub source_fingerprint: &'registry str,
    pub extraction: ExtractionReport<'document>,
}
impl Registry {
    /// Compile the manifest's `observables` definition and its explicit native
    /// reference contexts. All object declarations are admitted once. Requires
    /// the maintained catalogue/reference/correspondences directory layout.
    ///
    /// # Errors
    /// Refuses policy mismatch, source drift, invalid composition, missing or
    /// wrong-kind declarations, and native/recipe admission failures. Nickel is
    /// trusted startup input, not sandboxed. Extracting events performs no I/O.
    pub fn compile(catalogue: &Catalogue) -> Result<Self, RegistryError> {
        Self::compile_observed(catalogue, &mut |_| {})
    }
    /// As `compile`, with cold-phase timing observations. Sources are checked
    /// after callbacks as well as at completion. These checks detect observed
    /// drift; they are not an atomic filesystem snapshot against hostile writers.
    pub fn compile_observed(
        catalogue: &Catalogue,
        observer: &mut dyn FnMut(CompilationProgress),
    ) -> Result<Self, RegistryError> {
        let started = Instant::now();
        let root = catalogue.repository_root()?;
        let composition = packages::verify(root)?;
        let before = snapshot::capture(root)?;
        packages::check_sources(root, composition.as_ref())?;
        let mut notify = |phase, started: Instant, items| -> Result<(), Error> {
            observer(CompilationProgress {
                phase,
                elapsed: started.elapsed(),
                items,
            });
            packages::check_sources(root, composition.as_ref())?;
            if snapshot::capture(root)? != before {
                return Err(Error::Invalid(
                    "maintained sources changed during observable compilation".into(),
                ));
            }
            Ok(())
        };
        let fresh = Catalogue::load(root)?;
        Compatibility::check_root(root)?;
        for (name, embedded) in [
            (
                "field-policy.ncl",
                include_str!("../../reference/field-policy.ncl"),
            ),
            (
                "lexical-policy.ncl",
                include_str!("../../reference/lexical-policy.ncl"),
            ),
        ] {
            if crate::evaluate(&root.join("reference").join(name), None)?
                != crate::evaluate_expression(embedded)?
            {
                return Err(Error::Invalid(format!(
                    "root {name} differs from compiled SDK policy"
                ))
                .into());
            }
        }
        notify(CompilationPhase::Inputs, started, 1)?;
        let started = Instant::now();
        let mut sources = Vec::new();
        let mut objects = BTreeMap::new();
        for entry in fresh
            .entries()
            .filter(|e| matches!(e.kind, Kind::NativeObject | Kind::ExtensionObject))
        {
            let definition = load(&fresh, &entry.id, entry.kind, &mut sources)?;
            let (Definition::NativeObject(object) | Definition::ExtensionObject(object)) =
                definition
            else {
                return Err(Error::Invalid("expected object declaration".into()).into());
            };
            objects.insert(entry.id.clone(), object);
        }
        let native = SchemaCompiler::new(objects)?;
        notify(CompilationPhase::Objects, started, sources.len())?;
        let started = Instant::now();
        let Definition::Observables(declarations) =
            load(&fresh, "observables", Kind::Observables, &mut sources)?
        else {
            return Err(Error::Invalid("expected observables declaration".into()).into());
        };
        budget::declarations(&declarations).map_err(|f| RegistryError::Recipes(vec![f]))?;
        let contexts: BTreeSet<_> = declarations
            .observables
            .values()
            .flat_map(|d| &d.fields)
            .filter_map(|f| match &f.selector {
                Some(ValueSelector::Reference { schema, .. }) => Some(schema.as_str()),
                _ => None,
            })
            .collect();
        if contexts.len() > 64 {
            return Err(Error::Invalid("at most 64 observable reference contexts".into()).into());
        }
        let mut compiler = Compiler::new(&native);
        for id in contexts {
            let Definition::Event(event) = load(&fresh, id, Kind::Event, &mut sources)? else {
                return Err(Error::Invalid("expected event reference context".into()).into());
            };
            compiler.add_reference_context(id, *event)?;
        }
        let plan = compiler
            .compile(&declarations)
            .map_err(RegistryError::Recipes)?;
        notify(CompilationPhase::Selections, started, plan.len())?;
        let started = Instant::now();
        sources.sort_by(|a, b| a.id.cmp(&b.id));
        let definitions: Vec<_> = sources.iter().map(Arc::as_ref).collect();
        let identity = json!({"format":"ecspect-observable-sources-v1", "sdk_version":env!("CARGO_PKG_VERSION"),
            "snapshot":before.sha256, "definitions":definitions,
            "composition":composition.as_ref().map(Composition::fingerprint).transpose()?});
        let fingerprint = source_hash(&identity)?;
        notify(CompilationPhase::SourceCheck, started, sources.len())?;
        Ok(Self {
            plan,
            fingerprint,
            catalogue_fingerprint: before.sha256,
            sources,
            composition,
        })
    }
    /// Evaluated object, recipe and referenced event identities, sorted by ID.
    pub fn sources(&self) -> &[Arc<DefinitionSource>] {
        &self.sources
    }
    /// Identity of SDK version, snapshot, evaluated definitions and composition.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
    pub fn catalogue_fingerprint(&self) -> &str {
        &self.catalogue_fingerprint
    }
    pub fn composition(&self) -> Option<&Composition> {
        self.composition.as_ref()
    }
    pub fn plan(&self) -> &Plan {
        &self.plan
    }
    pub fn extract<'r, 'd>(
        &'r self,
        document: &'d RawDocument<'_>,
        names: &[&str],
        limits: ExtractionLimits,
    ) -> Result<BoundReport<'r, 'd>, ExtractionError> {
        Ok(BoundReport {
            source_fingerprint: &self.fingerprint,
            extraction: self.plan.extract(document, names, limits)?,
        })
    }
}
