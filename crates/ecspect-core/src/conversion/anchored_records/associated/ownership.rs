//! Bound source-record identity separately from primitive-value provenance.
use crate::conversion::Refusal;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn check<'a>(
    fields: impl IntoIterator<Item = (&'a str, &'a str)>,
    record_sources: impl IntoIterator<Item = &'a str>,
    budget: &mut usize,
) -> Result<(), Refusal> {
    let mut records = BTreeSet::new();
    for source in record_sources {
        // Account for index nodes; strings remain borrowed from the staged proof.
        *budget = budget.checked_sub(64).ok_or(Refusal::OutputLimit)?;
        records.insert(source);
    }
    let mut destinations = BTreeMap::new();
    for (source, target) in fields {
        if !records.contains(source) {
            continue;
        }
        *budget = budget.checked_sub(64).ok_or(Refusal::OutputLimit)?;
        if let Some(previous) = destinations.insert(target, source)
            && previous != source
        {
            return Err(Refusal::Association);
        }
    }
    Ok(())
}
