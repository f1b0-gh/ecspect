//! Selected event classification conjoined with native field constraints.
//! This does not prove producer semantics, dataset completeness or publication.
use super::{Diagnostic, SchemaCompiler, SchemaPlan, diagnostic, invalid};
use crate::{
    Error,
    compatibility::Compatibility,
    model::{
        definitions::EventSchema,
        fields::{Cardinality, FieldRule, FieldSchema},
    },
    raw_document::RawDocument,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// A class component: declared fields, category and activities allowed by the class.
///
/// This is not admission of an exact activity/profile selection. Fields absent
/// from its declarations are not covered by a global ECS guard here. Use
/// [`super::ValidationPlan`] for the selected composition, or
/// [`crate::dataset::DatasetPlan`] for admission under a source contract.
pub struct EventPlan {
    pub(super) class: String,
    pub(super) domain: String,
    pub(super) activities: BTreeSet<String>,
    pub(super) categories: SchemaPlan,
    pub(super) fields: Option<SchemaPlan>,
}
impl SchemaCompiler {
    /// Admit class metadata against the pinned policy, then compile constraints.
    /// The caller must select this declaration from its trusted catalogue version.
    pub fn compile_event(&self, event: EventSchema) -> Result<EventPlan, Error> {
        let findings = Compatibility::load()?.event(&event);
        if !findings.is_empty() {
            return Err(invalid(
                &event.class,
                &format!("invalid event metadata: {findings:?}"),
            ));
        }
        if event.activities.is_empty() {
            return Err(invalid(
                &event.class,
                "at least one exportable activity is required",
            ));
        }
        let categories = self.compile(FieldSchema {
            format_version: 1,
            fields: BTreeMap::from([(
                "event.category".into(),
                FieldRule {
                    cardinality: Cardinality::Array,
                    // Admission permits an empty list only with an explicit
                    // authoring justification. Native ECS values and array
                    // cardinality still constrain supplied categories.
                    contains_any: (!event.compatible_event_category.is_empty()).then(|| {
                        event
                            .compatible_event_category
                            .into_iter()
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .map(Value::String)
                            .collect()
                    }),
                    ..FieldRule::default()
                },
            )]),
            ..FieldSchema::default()
        })?;
        Ok(EventPlan {
            class: event.class,
            domain: event.domain,
            activities: event.activities.into_iter().map(|a| a.name).collect(),
            categories,
            fields: event
                .schema
                .map(|schema| self.compile(schema))
                .transpose()?,
        })
    }
}
impl EventPlan {
    pub(super) fn occurrence_geo_point(&self, path: &str) -> Option<bool> {
        self.fields
            .as_ref()
            .and_then(|fields| fields.occurrence_geo_point(path))
    }
    pub(super) fn occurrence_scalar(&self, path: &str, text: bool) -> Option<bool> {
        self.fields
            .as_ref()
            .and_then(|fields| fields.occurrence_scalar(path, text))
    }
    pub(super) fn occurrence_text_array(&self, path: &str) -> Option<bool> {
        self.fields
            .as_ref()
            .and_then(|fields| fields.occurrence_text_array(path))
    }
    pub(super) fn singleton_scalar(&self, path: &str, text: bool) -> Option<bool> {
        self.fields
            .as_ref()
            .and_then(|fields| fields.singleton_scalar(path, text))
    }
    pub(super) fn singleton_text_array(&self, path: &str) -> Option<bool> {
        self.fields
            .as_ref()
            .and_then(|fields| fields.singleton_text_array(path))
    }

    pub(super) fn into_reference_context(self) -> Result<super::ReferenceContext, Error> {
        let fields = self
            .fields
            .ok_or_else(|| invalid(&self.class, "reference field schema required"))?;
        Ok(super::ReferenceContext::new(fields.references, fields.body))
    }
    pub(super) fn permits_activity(&self, activity: &str) -> bool {
        self.activities.contains(activity)
    }

    pub(super) fn object_selector_candidate(
        &self,
        path: &str,
    ) -> Result<Option<super::NativeObjectSelector>, Error> {
        self.fields
            .as_ref()
            .map(|fields| fields.object_selector_candidate(path))
            .transpose()
            .map(Option::flatten)
    }
    pub(super) fn covers_exact_json_value(&self, path: &str) -> bool {
        self.categories.covers_exact_json_value(path)
            || self
                .fields
                .as_ref()
                .is_some_and(|p| p.covers_exact_json_value(path))
    }
    pub(super) fn covers_exact_json_object(&self, path: &str) -> bool {
        self.categories.covers_exact_json_object(path)
            || self
                .fields
                .as_ref()
                .is_some_and(|p| p.covers_exact_json_object(path))
    }
    pub(super) fn covers_native_field(&self, path: &str) -> bool {
        self.categories.covers_native_field(path)
            || self
                .fields
                .as_ref()
                .is_some_and(|p| p.covers_native_field(path))
    }
    pub(super) fn admits_projection_scalar(
        &self,
        path: &str,
        value: crate::raw_document::RawNode<'_>,
        check_all_branches: bool,
        allow_array_parents: bool,
    ) -> bool {
        self.categories.admits_projection_scalar(
            path,
            value,
            check_all_branches,
            allow_array_parents,
        ) && self.fields.as_ref().is_none_or(|p| {
            p.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
        })
    }
    pub fn class(&self) -> &str {
        &self.class
    }
    pub fn domain(&self) -> &str {
        &self.domain
    }
    /// Validate original tokens; parsing failures remain technical/input errors.
    pub fn validate_raw(&self, bytes: &[u8]) -> Result<Vec<Diagnostic>, Error> {
        Ok(self.validate(&RawDocument::parse(bytes)?))
    }
    /// Check this class component. An empty diagnostic list does not certify a
    /// dataset, all supplied ECS fields, producer semantics or publication.
    pub fn validate(&self, document: &RawDocument<'_>) -> Vec<Diagnostic> {
        self.validate_fresh_context(document, None)
    }

    pub(super) fn validate_fresh_context(
        &self,
        document: &RawDocument<'_>,
        fresh_root: Option<&str>,
    ) -> Vec<Diagnostic> {
        let mut out = self.categories.validate(document);
        if let Some(fields) = &self.fields {
            out.extend(fields.validate_fresh_context(document, fresh_root));
        }
        let classification = document.root().get("ecspect");
        let class = classification
            .and_then(|n| n.get("class"))
            .and_then(|n| n.string());
        let activity = classification
            .and_then(|n| n.get("activity"))
            .and_then(|n| n.string());
        if class != Some(self.class.as_str()) {
            diagnostic(
                &mut out,
                "event_class",
                "/ecspect/class",
                "selected event class is required",
            );
        }
        if !activity.is_some_and(|a| self.activities.contains(a)) {
            diagnostic(
                &mut out,
                "event_activity",
                "/ecspect/activity",
                "activity from the selected class is required",
            );
        }
        out
    }
}

impl EventPlan {
    /// Prepare explicit compatibility policy without changing nested validation.
    pub fn flat_key_policy(&self) -> Result<crate::raw_document::FlatKeyPolicy, Error> {
        let mut policy = crate::raw_document::FlatKeyPolicy::default();
        self.add_flat_keys(&mut policy)?;
        Ok(policy)
    }
    pub(super) fn add_flat_keys(
        &self,
        policy: &mut crate::raw_document::FlatKeyPolicy,
    ) -> Result<(), Error> {
        super::flat_keys::classification(policy)?;
        self.categories.add_flat_keys(policy)?;
        if let Some(fields) = &self.fields {
            fields.add_flat_keys(policy)?;
        }
        Ok(())
    }
}

impl EventPlan {
    pub(super) fn temporal_scalar(&self, path: &str, date: bool) -> Option<bool> {
        self.fields
            .as_ref()
            .and_then(|p| p.temporal_scalar(path, date))
    }
}

impl EventPlan {
    /// Mapping envelope of classification, categories and all field branches.
    pub fn mapping_shape(&self) -> Result<super::MappingShape, Error> {
        let mut builder = super::mapping_shape::Builder::default();
        self.add_mapping(&mut builder)?;
        Ok(builder.finish())
    }
    pub(super) fn add_mapping(
        &self,
        builder: &mut super::mapping_shape::Builder,
    ) -> Result<(), Error> {
        for path in ["ecspect.class", "ecspect.activity"] {
            builder.declared(path, "keyword", super::MappingCardinality::Scalar)?;
        }
        builder.schema(&self.categories)?;
        if let Some(fields) = &self.fields {
            builder.schema(fields)?;
        }
        Ok(())
    }
}

impl EventPlan {
    pub(super) fn occurrence_timestamp(&self, path: &str) -> Option<bool> {
        self.fields
            .as_ref()
            .and_then(|p| p.occurrence_timestamp(path))
    }
}
