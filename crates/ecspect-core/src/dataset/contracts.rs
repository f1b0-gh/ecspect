//! Query declarations from admitted plans; never infer observed source completeness.
use super::{DatasetPlan, DatasetSelection, invalid};
use crate::Error;
use std::collections::BTreeMap;

/// A selected declaration with its original dataset, release and source identity.
#[derive(Clone, Copy)]
pub struct DeclaredSelection<'a> {
    dataset: &'a DatasetPlan,
    selection: &'a DatasetSelection,
}
impl<'a> DeclaredSelection<'a> {
    pub fn dataset(&self) -> &'a DatasetPlan {
        self.dataset
    }
    pub fn selection(&self) -> &'a DatasetSelection {
        self.selection
    }
}

/// Borrowed declarations from one snapshot/release. Queries are exact and sorted
/// by dataset identity. No Nickel evaluation or source I/O occurs here.
pub struct SourceContracts<'a> {
    declarations: Option<&'a [DatasetPlan]>,
    events: BTreeMap<&'a str, BTreeMap<&'a str, Vec<DeclaredSelection<'a>>>>,
    states: BTreeMap<&'a str, Vec<DeclaredSelection<'a>>>,
    records: BTreeMap<&'a str, Vec<DeclaredSelection<'a>>>,
}
impl<'a> SourceContracts<'a> {
    /// Reject duplicate datasets and mixed snapshot/release identities. None means
    /// declarations unavailable; Some(&[]) explicitly declares an empty set.
    pub fn new(declarations: Option<&'a [DatasetPlan]>) -> Result<Self, Error> {
        let mut out = Self {
            declarations,
            events: BTreeMap::new(),
            states: BTreeMap::new(),
            records: BTreeMap::new(),
        };
        let Some(plans) = declarations else {
            return Ok(out);
        };
        let composition = plans
            .first()
            .and_then(DatasetPlan::composition)
            .map(|c| c.fingerprint())
            .transpose()?;
        let mut ordered = BTreeMap::new();
        for plan in plans {
            if ordered.insert(plan.config.dataset.as_str(), plan).is_some() {
                return Err(invalid(&format!(
                    "duplicate dataset contract: {}",
                    plan.config.dataset
                )));
            }
            if let Some(first) = plans.first() {
                if plan.composition().map(|c| c.fingerprint()).transpose()? != composition {
                    return Err(invalid("source contracts mix package compositions"));
                }
                if plan.catalogue_fingerprint != first.catalogue_fingerprint {
                    return Err(invalid("source contracts mix catalogue snapshots"));
                }
                if plan.release_source.id != first.release_source.id
                    || plan.release_source.module != first.release_source.module
                    || plan.release_source.evaluated_sha256 != first.release_source.evaluated_sha256
                {
                    return Err(invalid("source contracts mix release declarations"));
                }
            }
        }
        for plan in ordered.into_values() {
            for selection in &plan.config.selections {
                let declared = DeclaredSelection {
                    dataset: plan,
                    selection,
                };
                match selection {
                    DatasetSelection::Event {
                        class, activity, ..
                    } => out
                        .events
                        .entry(class)
                        .or_default()
                        .entry(activity)
                        .or_default()
                        .push(declared),
                    DatasetSelection::State { name, .. } => {
                        out.states.entry(name).or_default().push(declared)
                    }
                    DatasetSelection::Record { name, .. } => {
                        out.records.entry(name).or_default().push(declared)
                    }
                }
            }
        }
        Ok(out)
    }
    /// Presence is separate from query matches, expiry and observed log coverage.
    pub fn declarations(&self) -> Option<&'a [DatasetPlan]> {
        self.declarations
    }
    pub fn event_sources<'s>(
        &'s self,
        class: &str,
        activity: &str,
    ) -> impl Iterator<Item = DeclaredSelection<'a>> + use<'a, 's> {
        self.events
            .get(class)
            .and_then(|activities| activities.get(activity))
            .into_iter()
            .flatten()
            .copied()
    }
    pub fn state_sources<'s>(
        &'s self,
        name: &str,
    ) -> impl Iterator<Item = DeclaredSelection<'a>> + use<'a, 's> {
        self.states.get(name).into_iter().flatten().copied()
    }
    pub fn record_sources<'s>(
        &'s self,
        name: &str,
    ) -> impl Iterator<Item = DeclaredSelection<'a>> + use<'a, 's> {
        self.records.get(name).into_iter().flatten().copied()
    }
}
