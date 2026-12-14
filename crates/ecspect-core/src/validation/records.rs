//! Records preserve admitted facts without claiming event classification.
use super::{Diagnostic, SchemaCompiler, SchemaPlan, diagnostic, invalid};
use crate::{
    Error,
    model::definitions::RecordSchema,
    raw_document::{Kind, RawDocument},
};

/// A record component: declared constraints and absence of event classification.
///
/// A record can retain facts without asserting a class. This component does not
/// check undeclared ECS fields globally. Use [`super::ValidationPlan`] for the
/// complete selection or [`crate::dataset::DatasetPlan`] for source admission.
pub struct RecordPlan {
    pub(super) name: String,
    pub(super) fields: SchemaPlan,
}
pub(super) fn name_valid(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
impl SchemaCompiler {
    pub fn compile_record(&self, record: RecordSchema) -> Result<RecordPlan, Error> {
        if !name_valid(&record.record) {
            return Err(invalid(
                &record.record,
                "record name must contain only lowercase ASCII, digits or underscores",
            ));
        }
        Ok(RecordPlan {
            name: record.record,
            fields: self.compile(record.schema)?,
        })
    }
}
fn classification_key(key: &str, prefix: &str) -> bool {
    ["class", "activity"].iter().any(|leaf| {
        let path = format!("{prefix}{leaf}");
        key == path
            || key
                .strip_prefix(&path)
                .is_some_and(|tail| tail.starts_with('.'))
    })
}
fn key_pointer(prefix: &str, key: &str) -> String {
    format!("{prefix}/{}", key.replace('~', "~0").replace('/', "~1"))
}
pub(super) fn unclassified(document: &RawDocument<'_>, out: &mut Vec<Diagnostic>) {
    let root = document.root();
    if let Some(members) = root.members() {
        for (key, _) in members {
            if classification_key(key, "ecspect.") {
                diagnostic(
                    out,
                    "record_classification",
                    &key_pointer("", key),
                    "unclassified record forbids class/activity keys",
                );
            }
        }
    }
    if let Some(ecspect) = root.get("ecspect") {
        if ecspect.kind() != Kind::Object {
            diagnostic(
                out,
                "record_classification",
                "/ecspect",
                "classification metadata must be an object when present",
            );
        } else if let Some(members) = ecspect.members() {
            for (key, _) in members {
                if classification_key(key, "") {
                    diagnostic(
                        out,
                        "record_classification",
                        &key_pointer("/ecspect", key),
                        "unclassified record forbids class/activity keys",
                    );
                }
            }
        }
    }
}
impl RecordPlan {
    pub(super) fn occurrence_geo_point(&self, path: &str) -> Option<bool> {
        self.fields.occurrence_geo_point(path)
    }
    pub(super) fn occurrence_scalar(&self, path: &str, text: bool) -> Option<bool> {
        self.fields.occurrence_scalar(path, text)
    }
    pub(super) fn occurrence_text_array(&self, path: &str) -> Option<bool> {
        self.fields.occurrence_text_array(path)
    }
    pub(super) fn singleton_scalar(&self, path: &str, text: bool) -> Option<bool> {
        self.fields.singleton_scalar(path, text)
    }
    pub(super) fn singleton_text_array(&self, path: &str) -> Option<bool> {
        self.fields.singleton_text_array(path)
    }

    pub(super) fn object_selector_candidate(
        &self,
        path: &str,
    ) -> Result<Option<super::NativeObjectSelector>, Error> {
        self.fields.object_selector_candidate(path)
    }
    pub(super) fn covers_exact_json_value(&self, path: &str) -> bool {
        self.fields.covers_exact_json_value(path)
    }
    pub(super) fn covers_exact_json_object(&self, path: &str) -> bool {
        self.fields.covers_exact_json_object(path)
    }
    pub(super) fn covers_native_field(&self, path: &str) -> bool {
        self.fields.covers_native_field(path)
    }
    pub(super) fn admits_projection_scalar(
        &self,
        path: &str,
        value: crate::raw_document::RawNode<'_>,
        check_all_branches: bool,
        allow_array_parents: bool,
    ) -> bool {
        self.fields
            .admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn validate_raw(&self, bytes: &[u8]) -> Result<Vec<Diagnostic>, Error> {
        Ok(self.validate(&RawDocument::parse(bytes)?))
    }
    /// Check this record component, not a complete source admission. An empty
    /// diagnostic list does not certify undeclared fields or publication.
    pub fn validate(&self, document: &RawDocument<'_>) -> Vec<Diagnostic> {
        self.validate_fresh_context(document, None)
    }

    pub(super) fn validate_fresh_context(
        &self,
        document: &RawDocument<'_>,
        fresh_root: Option<&str>,
    ) -> Vec<Diagnostic> {
        let mut out = self.fields.validate_fresh_context(document, fresh_root);
        unclassified(document, &mut out);
        out
    }
}

impl RecordPlan {
    pub(super) fn add_flat_keys(
        &self,
        policy: &mut crate::raw_document::FlatKeyPolicy,
    ) -> Result<(), Error> {
        self.fields.add_flat_keys(policy)
    }
}

impl RecordPlan {
    pub(super) fn temporal_scalar(&self, path: &str, date: bool) -> Option<bool> {
        self.fields.temporal_scalar(path, date)
    }
}

impl RecordPlan {
    /// Fields only: records do not acquire event classification through a mapping.
    pub fn mapping_shape(&self) -> Result<super::MappingShape, Error> {
        self.fields.mapping_shape()
    }
    pub(super) fn add_mapping(
        &self,
        builder: &mut super::mapping_shape::Builder,
    ) -> Result<(), Error> {
        builder.schema(&self.fields)
    }
}

impl RecordPlan {
    pub(super) fn occurrence_timestamp(&self, path: &str) -> Option<bool> {
        self.fields.occurrence_timestamp(path)
    }
}
