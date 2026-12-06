//! Bounded destination shape of an admitted plan, never a replacement validator.
use super::{Body, Field, Representation, SchemaPlan, Shape, full, invalid};
use crate::{Error, raw_document::KeyBoundary};
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

pub(super) fn retained_kind(kind: &str) -> Option<&'static str> {
    const KINDS: &[&str] = &[
        "keyword",
        "constant_keyword",
        "wildcard",
        "text",
        "match_only_text",
        "version",
        "long",
        "integer",
        "short",
        "byte",
        "unsigned_long",
        "double",
        "float",
        "half_float",
        "scaled_float",
        "boolean",
        "ip",
        "date",
        "object",
        "nested",
        "flattened",
        "json",
        "geo_point",
    ];
    KINDS.iter().copied().find(|candidate| *candidate == kind)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappingCardinality {
    Scalar,
    Array,
    ScalarOrArray,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MappingRepresentation {
    Native,
    Dictionary,
    EpochMillis,
    DatePair,
    KeywordTuple,
}

/// Union of possible storage shapes; requiredness and branch predicates stay in the plan.
#[derive(Debug)]
pub struct MappingField {
    kind: &'static str,
    cardinality: MappingCardinality,
    boundary: KeyBoundary,
    literal_parent: bool,
    representations: BTreeSet<MappingRepresentation>,
}
impl MappingField {
    pub fn kind(&self) -> &'static str {
        self.kind
    }
    pub fn cardinality(&self) -> MappingCardinality {
        self.cardinality
    }
    pub fn boundary(&self) -> KeyBoundary {
        self.boundary
    }
    /// This is a literal entry of a native flattened parent, not an independent mapping.
    pub fn has_literal_parent(&self) -> bool {
        self.literal_parent
    }
    pub fn representations(&self) -> &BTreeSet<MappingRepresentation> {
        &self.representations
    }
    fn from_field(field: &Field) -> Self {
        Self {
            kind: field.kind,
            cardinality: match field.shape {
                Shape::Scalar => MappingCardinality::Scalar,
                Shape::Array => MappingCardinality::Array,
                Shape::Either => MappingCardinality::ScalarOrArray,
            },
            boundary: field.key_boundary,
            literal_parent: field.dictionary_parent,
            representations: BTreeSet::from([match field.representation {
                Representation::Normal => MappingRepresentation::Native,
                Representation::Dictionary => MappingRepresentation::Dictionary,
                Representation::EpochMillis => MappingRepresentation::EpochMillis,
                Representation::DatePair => MappingRepresentation::DatePair,
                Representation::KeywordTuple(_) => MappingRepresentation::KeywordTuple,
            }]),
        }
    }
}
/// Exact admitted types and boundaries across all branches. No event values are read.
#[derive(Debug, Default)]
pub struct MappingShape {
    fields: BTreeMap<String, MappingField>,
}
impl MappingShape {
    pub fn fields(&self) -> &BTreeMap<String, MappingField> {
        &self.fields
    }
}
impl SchemaPlan {
    /// Compile once for a destination. Does not certify that a backend accepts every value.
    ///
    /// # Errors
    /// Refuses inconsistent branch types/boundaries or more than 64 traversal levels,
    /// 65536 field visits, 64 path segments or 4 MiB of distinct field paths.
    pub fn mapping_shape(&self) -> Result<MappingShape, Error> {
        let mut builder = Builder::default();
        builder.visit(&self.body, "", 0)?;
        Ok(builder.shape)
    }
}
#[derive(Default)]
pub(crate) struct Builder {
    shape: MappingShape,
    visits: usize,
    path_bytes: usize,
}
impl Builder {
    pub(crate) fn finish(self) -> MappingShape {
        self.shape
    }
    pub(crate) fn schema(&mut self, plan: &SchemaPlan) -> Result<(), Error> {
        self.visit(&plan.body, "", 0)
    }
    pub(crate) fn declared(
        &mut self,
        path: &str,
        kind: &'static str,
        cardinality: MappingCardinality,
    ) -> Result<(), Error> {
        self.insert(
            path.to_owned(),
            MappingField {
                kind,
                cardinality,
                boundary: if matches!(kind, "object" | "nested") {
                    KeyBoundary::Structural
                } else {
                    KeyBoundary::Leaf
                },
                literal_parent: false,
                representations: BTreeSet::from([MappingRepresentation::Native]),
            },
        )
    }
    fn insert(&mut self, path: String, candidate: MappingField) -> Result<(), Error> {
        self.visits += 1;
        if self.visits > 65536 {
            return Err(invalid(&path, "mapping shape field visit budget exceeded"));
        }
        if path.split('.').count() > 64 || path.split('.').any(str::is_empty) {
            return Err(invalid(
                &path,
                "mapping shape path depth exceeded or empty segment",
            ));
        }
        match self.shape.fields.entry(path.clone()) {
            Entry::Vacant(slot) => {
                self.path_bytes = self.path_bytes.saturating_add(path.len());
                if self.path_bytes > 4 * 1024 * 1024 {
                    return Err(invalid(&path, "mapping shape path byte budget exceeded"));
                }
                slot.insert(candidate);
            }
            Entry::Occupied(mut slot) => {
                let previous = slot.get_mut();
                if previous.kind != candidate.kind
                    || previous.boundary != candidate.boundary
                    || previous.literal_parent != candidate.literal_parent
                {
                    return Err(invalid(
                        &path,
                        "conflicting mapping shapes across components or branches",
                    ));
                }
                if previous.cardinality != candidate.cardinality {
                    previous.cardinality = MappingCardinality::ScalarOrArray;
                }
                previous.representations.extend(candidate.representations);
            }
        }
        Ok(())
    }
    fn visit(&mut self, body: &Body, prefix: &str, depth: usize) -> Result<(), Error> {
        if depth > 64 {
            return Err(invalid(prefix, "mapping shape traversal depth exceeded"));
        }
        for (relative, field) in &body.fields {
            let path = full(prefix, relative);
            self.insert(path.clone(), MappingField::from_field(field))?;
            if let Some(child) = &field.body {
                self.visit(child, &path, depth + 1)?;
            }
        }
        for child in body
            .variants
            .iter()
            .flat_map(|variant| variant.flat_key_bodies())
            .chain(body.when_present.iter().map(|(_, body)| body))
        {
            self.visit(child, prefix, depth + 1)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::SchemaCompiler;
    use serde_json::json;
    #[test]
    fn shape_resource_limits_refuse_instead_of_returning_a_partial_projection() -> Result<(), Error>
    {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let plan = compiler.compile(serde_json::from_value(
            json!({"format_version":1,"fields":{"process.pid":{}}}),
        )?)?;
        assert_eq!(plan.mapping_shape()?.fields().len(), 1);
        assert!(Builder::default().visit(&plan.body, "", 65).is_err());
        assert!(
            Builder {
                visits: 65536,
                ..Builder::default()
            }
            .visit(&plan.body, "", 0)
            .is_err()
        );
        assert!(
            Builder {
                path_bytes: 4 * 1024 * 1024,
                ..Builder::default()
            }
            .visit(&plan.body, "", 0)
            .is_err()
        );
        assert!(
            Builder::default()
                .visit(&plan.body, &vec!["x"; 64].join("."), 0)
                .is_err()
        );
        Ok(())
    }
    #[test]
    fn static_kinds_cover_the_pinned_ecs_reference_without_inventing_unknown_types()
    -> Result<(), Error> {
        let reference = crate::ecs::EcsReference::load()?;
        for field in reference.paths().values() {
            assert_eq!(retained_kind(field.kind()), Some(field.kind()));
        }
        assert_eq!(retained_kind("made_up"), None);
        Ok(())
    }
}
