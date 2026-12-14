//! Structural requirements retain semantic commitments for separate provenance checks.
use super::{Diagnostic, Domain, Literal, SchemaCompiler, diagnostic, invalid, pointer};
use crate::{
    Error,
    compatibility::Compatibility,
    model::definitions::{FieldRequirement, Requirements},
    raw_document::{Kind, RawDocument, RawNode},
};
use std::collections::BTreeMap;

pub struct RequirementsPlan {
    pub(super) source: Requirements,
    pub(super) all: Vec<Required>,
    pub(super) alternatives: Vec<Vec<Required>>,
}
pub(super) struct Step {
    pub(super) field: String,
    pub(super) array: bool,
    pub(super) owner_kind: Option<&'static str>,
}
pub(super) struct Required {
    pub(super) route: Vec<Step>,
    pub(super) domain: Domain,
    pub(super) native_values: Vec<String>,
    pub(super) allowed_values: Vec<Literal>,
    pub(super) array_only: bool,
}
impl SchemaCompiler {
    /// This checks structure only; semantic commitments remain in requirements().
    pub fn compile_requirements(&self, source: Requirements) -> Result<RequirementsPlan, Error> {
        if !matches!(source.format_version, 1 | 2)
            || !Compatibility::load()?.domain_supported(&source.domain)
        {
            return Err(invalid(
                &source.domain,
                "unsupported requirements version/domain",
            ));
        }
        let compile = |fields: &BTreeMap<String, FieldRequirement>| {
            fields
                .iter()
                .map(|(path, need)| self.required(path, need, source.format_version))
                .collect::<Result<Vec<_>, Error>>()
        };
        let all = compile(&source.fields)?;
        let alternatives = source
            .any_of
            .iter()
            .map(|group| {
                if group.is_empty() {
                    return Err(invalid("requirements", "empty alternative"));
                }
                compile(group)
            })
            .collect::<Result<_, _>>()?;
        Ok(RequirementsPlan {
            source,
            all,
            alternatives,
        })
    }
    fn required(
        &self,
        path: &str,
        need: &FieldRequirement,
        version: u32,
    ) -> Result<Required, Error> {
        let (kind, native_values) = if let Some(field) = self.reference.fields.get(path) {
            (field.kind.as_str(), &field.values)
        } else if let Some(field) = self.extensions.get(path) {
            (field.kind.as_str(), &field.allowed_values)
        } else {
            return Err(invalid(
                path,
                "requirement must name a declared source field, not a multifield",
            ));
        };
        if kind != need.kind || matches!(kind, "object" | "nested" | "flattened" | "json") {
            return Err(invalid(path, "unsupported or mismatched requirement type"));
        }
        let domain = if kind == "geo_point" {
            Domain::GeoPoint(Box::new(super::geo::Geo::new()?))
        } else {
            Domain::from_kind(kind)
                .ok_or_else(|| invalid(path, "unsupported requirement domain"))?
        };
        // Preserve the declaration grammar of the historical requirements reader.
        // Runtime string values only require nonempty text, whereas authored
        // keyword choices also reject surrounding whitespace.
        for value in &need.allowed_values {
            let valid = match kind {
                "keyword" => value
                    .as_str()
                    .is_some_and(|s| !s.is_empty() && s == s.trim()),
                "wildcard" => value.as_str().is_some_and(|s| !s.is_empty()),
                "long" => value.as_i64().is_some(),
                "double" => value.as_f64().is_some_and(f64::is_finite),
                "boolean" | "geo_point" | "ip" => domain.source_valid(value),
                "date" => value.as_str().is_some_and(super::dates::literal_valid),
                _ => false,
            };
            if !valid {
                return Err(invalid(path, "invalid requirement literal"));
            }
        }
        let allowed_values = need
            .allowed_values
            .iter()
            .map(Literal::from_value)
            .collect::<Result<_, _>>()?;
        let mut prefix = String::new();
        let parts: Vec<_> = path.split('.').collect();
        let mut route = Vec::new();
        for (index, field) in parts.iter().enumerate() {
            if field.is_empty() {
                return Err(invalid(path, "empty requirement segment"));
            }
            prefix = super::full(&prefix, field);
            let array = version == 2
                && index + 1 < parts.len()
                && self
                    .reference
                    .fields
                    .get(&prefix)
                    .is_some_and(|f| f.many && matches!(f.kind.as_str(), "object" | "nested"));
            let owner_kind = if index + 1 < parts.len() {
                self.reference
                    .fields
                    .get(&prefix)
                    .filter(|f| matches!(f.kind.as_str(), "object" | "nested"))
                    .and_then(|f| super::mapping_shape::retained_kind(&f.kind))
            } else {
                None
            };
            route.push(Step {
                field: (*field).into(),
                array,
                owner_kind,
            });
        }
        Ok(Required {
            route,
            domain,
            native_values: native_values.clone(),
            allowed_values,
            array_only: matches!(path, "event.category" | "event.type"),
        })
    }
}
impl Required {
    fn scalar(&self, node: RawNode<'_>) -> bool {
        self.domain.valid(node)
            && (!self.domain.is_string() || node.string().is_some_and(|s| !s.is_empty()))
            && (self.native_values.is_empty()
                || node
                    .string()
                    .is_some_and(|s| self.native_values.iter().any(|v| v == s)))
            && (self.allowed_values.is_empty()
                || self.allowed_values.iter().any(|v| v.matches(node)))
    }
    fn leaf(&self, node: RawNode<'_>) -> bool {
        (!self.array_only && self.scalar(node))
            || node.items().is_some_and(|mut items| {
                let Some(first) = items.next() else {
                    return false;
                };
                self.scalar(first) && items.all(|item| self.scalar(item))
            })
    }
    fn failure(&self, root: RawNode<'_>) -> Option<String> {
        let mut pending = vec![(root, 0, String::new())];
        while let Some((owner, depth, prefix)) = pending.pop() {
            let step = &self.route[depth];
            let path = pointer(&prefix, &step.field);
            let Some(value) = owner.get(&step.field) else {
                return Some(path);
            };
            if depth + 1 == self.route.len() {
                if !self.leaf(value) {
                    return Some(path);
                }
            } else if step.array {
                let Some(items) = value.items() else {
                    return Some(path);
                };
                let mut empty = true;
                for (index, item) in items.enumerate() {
                    empty = false;
                    pending.push((item, depth + 1, format!("{path}/{index}")));
                }
                if empty {
                    return Some(path);
                }
            } else {
                pending.push((value, depth + 1, path));
            }
        }
        None
    }
}
impl RequirementsPlan {
    pub(super) fn admits_projection_scalar(
        &self,
        path: &str,
        value: RawNode<'_>,
        check_all_branches: bool,
        allow_array_parents: bool,
    ) -> bool {
        let admits = |names: &BTreeMap<String, FieldRequirement>, needs: &[Required]| {
            names.keys().zip(needs).all(|(name, need)| {
                name != path
                    || (!need.array_only
                        && (allow_array_parents || need.route.iter().all(|s| !s.array))
                        && need.scalar(value))
            })
        };
        admits(&self.source.fields, &self.all)
            && (!check_all_branches
                || self
                    .source
                    .any_of
                    .iter()
                    .zip(&self.alternatives)
                    .all(|(names, needs)| admits(names, needs)))
    }

    /// Includes conditional alternatives and semantic needs, which this plan
    /// deliberately does not certify from event values alone.
    pub fn requirements(&self) -> &Requirements {
        &self.source
    }
    pub fn validate_structure_raw(&self, bytes: &[u8]) -> Result<Vec<Diagnostic>, Error> {
        Ok(self.validate_structure(&RawDocument::parse(bytes)?))
    }
    pub fn validate_structure(&self, document: &RawDocument<'_>) -> Vec<Diagnostic> {
        self.validate_before_fresh_root(document, None)
    }

    pub(super) fn validate_before_fresh_root(
        &self,
        document: &RawDocument<'_>,
        fresh_root: Option<&str>,
    ) -> Vec<Diagnostic> {
        let root = document.root();
        let mut out = Vec::new();
        if root.kind() != Kind::Object {
            diagnostic(&mut out, "type", "", "requirements apply to an object");
            return out;
        }
        let pending = fresh_root
            .filter(|field| root.get(field).is_none())
            .map(|field| pointer("", field));
        // Only a missing owned root may be supplied by the pending write.
        // Final validation still checks the real values and branch vocabulary.
        let failure = |need: &Required| {
            need.failure(root)
                .filter(|path| pending.as_ref() != Some(path))
        };
        for need in &self.all {
            if let Some(path) = failure(need) {
                diagnostic(
                    &mut out,
                    "required_field",
                    &path,
                    "required value, type or vocabulary not satisfied",
                );
            }
        }
        if !self.alternatives.is_empty()
            && !self
                .alternatives
                .iter()
                .any(|group| group.iter().all(|need| failure(need).is_none()))
        {
            diagnostic(
                &mut out,
                "required_alternative",
                "",
                "no complete requirement alternative is satisfied",
            );
        }
        out
    }
}

impl RequirementsPlan {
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
        for path in self
            .source
            .fields
            .keys()
            .chain(self.source.any_of.iter().flat_map(|group| group.keys()))
        {
            policy.insert(path, crate::raw_document::KeyBoundary::Leaf)?;
        }
        Ok(())
    }
}

impl RequirementsPlan {
    /// All admitted requirement alternatives, without turning them into unconditional constraints.
    pub fn mapping_shape(&self) -> Result<super::MappingShape, Error> {
        let mut builder = super::mapping_shape::Builder::default();
        self.add_mapping(&mut builder)?;
        Ok(builder.finish())
    }
    pub(super) fn add_mapping(
        &self,
        builder: &mut super::mapping_shape::Builder,
    ) -> Result<(), Error> {
        use super::MappingCardinality;
        for (names, needs) in std::iter::once((&self.source.fields, &self.all))
            .chain(self.source.any_of.iter().zip(&self.alternatives))
        {
            for ((path, source), need) in names.iter().zip(needs) {
                let kind = super::mapping_shape::retained_kind(&source.kind)
                    .ok_or_else(|| invalid(path, "unknown admitted requirement type"))?;
                let mut prefix = String::new();
                for step in &need.route {
                    prefix = super::full(&prefix, &step.field);
                    if let Some(owner) = step.owner_kind {
                        builder.declared(
                            &prefix,
                            owner,
                            if step.array {
                                MappingCardinality::Array
                            } else {
                                MappingCardinality::Scalar
                            },
                        )?;
                    }
                }
                builder.declared(
                    path,
                    kind,
                    if need.array_only {
                        MappingCardinality::Array
                    } else {
                        MappingCardinality::ScalarOrArray
                    },
                )?;
            }
        }
        Ok(())
    }
}
