//! One native reader evaluation per selected binding/target and source document.
use super::*;
use crate::{model::observables::ValueSelector, validation::ReferenceValue};
pub(super) struct Selection<'a> {
    pub(super) matches: BTreeMap<String, ReferenceValue<'a>>,
    pub(super) issues: Vec<String>,
}
impl<'a> Run<'_, 'a> {
    pub(super) fn reference(
        &mut self,
        selector: &ValueSelector,
    ) -> Result<Arc<Selection<'a>>, ExtractionError> {
        let ValueSelector::Reference {
            schema,
            binding,
            target,
        } = selector
        else {
            return Err(ExtractionError::InvalidContract);
        };
        let key = format!("{schema}#{binding}#{target}");
        if let Some(selection) = self.references.get(&key) {
            return Ok(Arc::clone(selection));
        }
        // Each native route scans at most the bounded document. Charge before
        // dispatch so repeated references cannot evade the traversal budget.
        self.work(self.input_nodes)?;
        let reader = self
            .plan
            .reference(schema, binding, target)
            .ok_or(ExtractionError::InvalidContract)?;
        let report = reader.evaluate(self.event);
        let mut charge = |bytes: usize| -> Result<(), ExtractionError> {
            self.cache_remaining = self
                .cache_remaining
                .checked_sub(bytes)
                .ok_or(ExtractionError::Limit("reference cache"))?;
            Ok(())
        };
        charge(key.len())?;
        let mut matches = BTreeMap::new();
        for value in report.values {
            charge(
                value
                    .source
                    .len()
                    .saturating_mul(2)
                    .saturating_add(value.target.len())
                    .saturating_add(128),
            )?;
            matches.insert(value.source.clone(), value);
        }
        let mut issues = Vec::new();
        for issue in report.diagnostics {
            charge(issue.path.len().saturating_add(32))?;
            issues.push(issue.path);
        }
        let selection = Arc::new(Selection { matches, issues });
        self.references.insert(key, Arc::clone(&selection));
        Ok(selection)
    }
}
