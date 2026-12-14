//! Bounds on logical compilation entries and owned text, not a process RSS limit.
use super::*;
const MAX_ENTRIES: usize = 65_536;
const MAX_TEXT: usize = 16 * 1024 * 1024;

pub(super) fn limit(message: &str) -> Finding {
    err("OBS_LIMIT", CATALOGUE_ID, message)
}
#[derive(Default)]
pub(super) struct Budget {
    entries: usize,
    text: usize,
}
impl Budget {
    pub(super) fn storage_field(&mut self, path: &str, kind: &str) -> Result<(), Finding> {
        self.text(path)?;
        self.text(kind)
    }
    fn text(&mut self, value: &str) -> Result<(), Finding> {
        if self.entries >= MAX_ENTRIES || value.len() > MAX_TEXT - self.text {
            return Err(limit("observable compilation entry/text budget exceeded"));
        }
        self.entries += 1;
        self.text += value.len();
        Ok(())
    }
    fn selector(&mut self, selector: &ValueSelector) -> Result<(), Finding> {
        match selector {
            ValueSelector::Header { name, .. } => self.text(name),
            ValueSelector::HeaderParameter { name, parameter } => {
                self.text(name)?;
                self.text(parameter)
            }
            ValueSelector::Mailbox { .. } | ValueSelector::SpfIdentity { .. } => {
                self.text("selector")
            }
            ValueSelector::Reference {
                schema,
                binding,
                target,
            } => {
                self.text(schema)?;
                self.text(binding)?;
                self.text(target)
            }
        }
    }
    fn field(&mut self, field: &ObservableField) -> Result<(), Finding> {
        self.text(&field.path)?;
        self.text(&field.owner)?;
        if let Some(selector) = &field.selector {
            self.selector(selector)?;
        }
        Ok(())
    }
    fn linked(&mut self, fields: &LinkedFields) -> Result<(), Finding> {
        if fields.len() > 128 {
            return Err(limit("association exceeds 128 components"));
        }
        for (component, field) in fields {
            self.text(component)?;
            self.text(field)?;
        }
        Ok(())
    }
    pub(super) fn row(&mut self, row: &Association) -> Result<(), Finding> {
        row_shape(row)?;
        self.linked(&row.fields)?;
        self.linked(&row.optional_fields)?;
        for condition in &row.conditions {
            self.text(&condition.field)?;
            self.text(&condition.equals)?;
        }
        for field in &row.context_fields {
            self.field(field)?;
        }
        Ok(())
    }
    pub(super) fn metadata(
        &mut self,
        name: &str,
        value: &ResolvedObservable,
    ) -> Result<(), Finding> {
        self.text(name)?;
        self.text(&value.description)?;
        if let Some(role) = &value.role {
            self.text(role)?;
        }
        for (path, owner) in &value.field_owners {
            self.text(path)?;
            self.text(owner)?;
        }
        for (component, paths) in &value.selectors {
            self.text(component)?;
            for (path, selector) in paths {
                self.text(path)?;
                self.selector(selector)?;
            }
        }
        Ok(())
    }
}
pub(super) fn row_shape(row: &Association) -> Result<(), Finding> {
    if row.fields.len().saturating_add(row.optional_fields.len()) > 128
        || row.conditions.len() > 128
        || row.context_fields.len() > 128
    {
        return Err(limit(
            "association components, conditions or context exceed 128",
        ));
    }
    Ok(())
}
pub(super) fn declarations(source: &ObservableCatalogue) -> Result<(), Finding> {
    if source.observables.len() > 4096 {
        return Err(limit("observable definition count exceeds 4096"));
    }
    let mut budget = Budget::default();
    for (name, definition) in &source.observables {
        if name.len() > 128 {
            return Err(limit("observable name exceeds 128 bytes"));
        }
        budget.text(name)?;
        budget.text(&definition.description)?;
        if let Some(role) = &definition.role {
            budget.text(role)?;
        }
        for dependency in definition
            .required_observables
            .iter()
            .chain(&definition.optional_observables)
        {
            budget.text(dependency)?;
        }
        for field in &definition.fields {
            budget.field(field)?;
        }
        for row in definition.linked_fields.iter().flatten() {
            budget.linked(row)?;
        }
        for row in definition.associations.iter().flatten() {
            budget.row(row)?;
        }
    }
    Ok(())
}
