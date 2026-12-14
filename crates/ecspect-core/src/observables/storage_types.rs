//! Storage metadata derived during admission; no source reload or event coercion.
use super::{
    Finding, HeaderPart, NativeFields, Plan, ResolvedObservable, ValueSelector, budget, err,
};
use std::collections::BTreeMap;

/// Native source and projected types for one admitted association component.
/// This is metadata, not a checked value, event classification or publication proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionType<'a> {
    pub path: &'a str,
    pub source: &'a str,
    pub projected: &'a str,
}

impl Plan {
    /// Only fields used by admitted associations, contexts and reference targets.
    /// Unused native/custom fields are deliberately absent; this is not the full
    /// ECS field catalogue. Owned strings survive the compiler's lifetime.
    pub fn storage_field_types(&self) -> &BTreeMap<String, String> {
        &self.storage_types
    }

    /// Resolve the exact named component of one alternative, including optional
    /// components and inherited names in specializations. No alternative fallback.
    /// Unknown recipes, alternatives and components return None.
    pub fn component_storage_type(
        &self,
        observable: &str,
        alternative: usize,
        component: &str,
    ) -> Option<ProjectionType<'_>> {
        let definition = self.get(observable)?;
        let association = definition.associations.get(alternative)?;
        let path = association
            .fields
            .get(component)
            .or_else(|| association.optional_fields.get(component))?;
        let source = self.storage_types.get(path)?.as_str();
        let selector = definition
            .selectors
            .get(component)
            .and_then(|paths| paths.get(path));
        let projected = match selector {
            None => source,
            Some(ValueSelector::Reference { target, .. }) => {
                self.storage_types.get(target)?.as_str()
            }
            Some(ValueSelector::Header {
                part: HeaderPart::IpLiteral,
                ..
            }) => "ip",
            Some(_) => "keyword",
        };
        Some(ProjectionType {
            path,
            source,
            projected,
        })
    }

    /// A context predicate must name a declared context of this alternative.
    /// Knowing a native field's type does not make it an authorized context.
    pub fn context_storage_type(
        &self,
        observable: &str,
        alternative: usize,
        path: &str,
    ) -> Option<&str> {
        let association = self.get(observable)?.associations.get(alternative)?;
        if !association
            .context_fields
            .iter()
            .any(|field| field.path == path)
        {
            return None;
        }
        self.storage_types.get(path).map(String::as_str)
    }
}

pub(super) fn collect(
    definitions: &BTreeMap<String, ResolvedObservable>,
    native: &NativeFields<'_>,
    budget: &mut budget::Budget,
) -> Result<BTreeMap<String, String>, Finding> {
    let mut fields = BTreeMap::new();
    let mut insert = |path: &str| -> Result<(), Finding> {
        if fields.contains_key(path) {
            return Ok(());
        }
        let kind = native
            .kind(path)
            .ok_or_else(|| err("OBS2", path, "admitted storage field type missing"))?;
        // Charge before allocating owned metadata. A failure refuses the entire
        // plan; it must not publish a partly typed recipe set.
        budget.storage_field(path, kind)?;
        fields.insert(path.to_owned(), kind.to_owned());
        Ok(())
    };
    for definition in definitions.values() {
        for association in &definition.associations {
            for (component, path) in association
                .fields
                .iter()
                .chain(&association.optional_fields)
            {
                insert(path)?;
                if let Some(ValueSelector::Reference { target, .. }) = definition
                    .selectors
                    .get(component)
                    .and_then(|paths| paths.get(path))
                {
                    insert(target)?;
                }
            }
            for context in &association.context_fields {
                insert(&context.path)?;
            }
        }
    }
    Ok(fields)
}
