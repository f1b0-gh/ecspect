//! Compile representation policy from admitted native constraints.
use super::{Body, SchemaPlan, full, invalid};
use crate::{
    Error,
    raw_document::{FlatKeyPolicy, KeyBoundary},
};

impl SchemaPlan {
    /// Optional compatibility admission, independent of default nested validation.
    ///
    /// # Errors
    /// Refuses conflicting boundaries across variants or excessive policy size.
    pub fn flat_key_policy(&self) -> Result<FlatKeyPolicy, Error> {
        let mut policy = FlatKeyPolicy::default();
        self.add_flat_keys(&mut policy)?;
        Ok(policy)
    }
    pub(super) fn add_flat_keys(&self, policy: &mut FlatKeyPolicy) -> Result<(), Error> {
        self.body.add_flat_keys("", policy, 0)
    }
}
impl Body {
    fn add_flat_keys(
        &self,
        prefix: &str,
        policy: &mut FlatKeyPolicy,
        depth: usize,
    ) -> Result<(), Error> {
        if depth > 64 {
            return Err(invalid(prefix, "flat key policy traversal depth exceeded"));
        }
        for (relative, field) in &self.fields {
            let path = full(prefix, relative);
            if field.dictionary_parent {
                let (parent, _) = path
                    .rsplit_once('.')
                    .ok_or_else(|| invalid(&path, "missing literal parent"))?;
                policy.insert(parent, KeyBoundary::Dictionary)?;
            }
            policy.insert(&path, field.key_boundary)?;
            if let Some(body) = &field.body {
                body.add_flat_keys(&path, policy, depth + 1)?;
            }
        }
        for field in &self.forbidden {
            policy.insert(&full(prefix, &field.path), field.key_boundary)?;
        }
        for body in self
            .variants
            .iter()
            .flat_map(|variant| variant.flat_key_bodies())
            .chain(self.when_present.iter().map(|(_, body)| body))
        {
            body.add_flat_keys(prefix, policy, depth + 1)?;
        }
        Ok(())
    }
}

pub(super) fn classification(policy: &mut FlatKeyPolicy) -> Result<(), Error> {
    policy.insert("ecspect.class", KeyBoundary::Leaf)?;
    policy.insert("ecspect.activity", KeyBoundary::Leaf)?;
    Ok(())
}

/// Compatibility policy bound to the exact native selection that admitted it.
pub struct CompatibleValidation<'p> {
    plan: &'p super::ValidationPlan,
    policy: FlatKeyPolicy,
}
/// Canonical input and the report produced by its source-bound validation plan.
pub struct PreparedValidation<'p, 'i> {
    adapted: crate::raw_document::AdaptedDocument<'i>,
    report: super::ValidationReport<'p>,
}
impl<'p, 'i> PreparedValidation<'p, 'i> {
    pub(crate) fn new(
        adapted: crate::raw_document::AdaptedDocument<'i>,
        report: super::ValidationReport<'p>,
    ) -> Self {
        Self { adapted, report }
    }
    pub fn adapted(&self) -> &crate::raw_document::AdaptedDocument<'i> {
        &self.adapted
    }
    pub fn document(&self) -> &crate::raw_document::RawDocument<'i> {
        self.adapted.document()
    }
    pub fn report(&self) -> &super::ValidationReport<'p> {
        &self.report
    }
}
impl super::ValidationPlan {
    /// Compile compatibility once for repeated validation, without changing the default reader.
    pub fn with_flat_keys(&self) -> Result<CompatibleValidation<'_>, Error> {
        Ok(CompatibleValidation {
            plan: self,
            policy: self.flat_key_policy()?,
        })
    }
}
impl<'p> CompatibleValidation<'p> {
    /// Adapt and validate; a returned report may still refuse the event.
    pub fn prepare<'i>(&self, bytes: &'i [u8]) -> Result<PreparedValidation<'p, 'i>, Error> {
        let adapted = self.policy.adapt(bytes)?;
        let report = self.plan.validate(adapted.document());
        Ok(PreparedValidation::new(adapted, report))
    }
}
