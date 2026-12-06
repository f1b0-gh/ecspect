//! Conservative finite-value admission for compiled projection declarations.
//! This is not a satisfiability proof: relations and context still validate at runtime.
use super::{Body, Domain, RawNode, SchemaPlan, Shape};

#[derive(Clone, Copy)]
pub(super) enum OwnerValueKind {
    Text,
    Boolean,
    Integer,
}

impl SchemaPlan {
    pub(super) fn admits_projection_scalar(
        &self,
        path: &str,
        value: RawNode<'_>,
        check_all_branches: bool,
        allow_array_parents: bool,
    ) -> bool {
        self.body
            .admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
    }
}
impl Body {
    pub(super) fn admits_projection_scalar(
        &self,
        path: &str,
        value: RawNode<'_>,
        check_all_branches: bool,
        allow_array_parents: bool,
    ) -> bool {
        if self.forbidden.iter().any(|field| {
            let p = field.path.as_str();
            path == p
                || path
                    .strip_prefix(p)
                    .is_some_and(|rest| rest.starts_with('.'))
        }) {
            return false;
        }
        for (name, field) in &self.fields {
            if path == name {
                let mut diagnostics = Vec::new();
                field.validate(value, "", &mut diagnostics);
                if !diagnostics.is_empty() {
                    return false;
                }
            } else if let Some(rest) = path.strip_prefix(name).and_then(|s| s.strip_prefix('.')) {
                if (!allow_array_parents && field.shape == Shape::Array)
                    || !matches!(field.domain, Domain::Object)
                {
                    return false;
                }
                if field.body.as_ref().is_some_and(|b| {
                    !b.admits_projection_scalar(
                        rest,
                        value,
                        check_all_branches,
                        allow_array_parents,
                    )
                }) {
                    return false;
                }
            }
        }
        // The conservative default checks every refinement. Explicit contextual
        // admission defers only branches controlled by other supplied facts.
        // Writing this field still proves presence of itself and its parents.
        self.when_present
            .iter()
            .filter(|(trigger, _)| {
                check_all_branches
                    || path == trigger
                    || path
                        .strip_prefix(trigger)
                        .is_some_and(|rest| rest.starts_with('.'))
            })
            .all(|(_, b)| {
                b.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
            })
            && self.variants.iter().all(|v| {
                v.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
            })
    }
}

#[derive(Clone, Copy)]
enum ScalarDomain {
    Boolean,
    Text,
    Integer,
    Ip,
}
impl ScalarDomain {
    fn accepts(self, domain: &Domain) -> bool {
        match self {
            Self::Boolean => matches!(domain, Domain::Bool),
            Self::Text => matches!(domain, Domain::String),
            Self::Integer => matches!(domain, Domain::Signed(_, _) | Domain::Unsigned),
            Self::Ip => matches!(domain, Domain::Ip),
        }
    }
}

impl SchemaPlan {
    pub(super) fn context_witness_scalar(&self, path: &str, kind: &str) -> Option<bool> {
        let kind = match kind {
            "boolean" => ScalarDomain::Boolean,
            "keyword" => ScalarDomain::Text,
            "long" => ScalarDomain::Integer,
            "ip" => ScalarDomain::Ip,
            _ => return Some(false),
        };
        self.body
            .occurrence_typed_leaf(path, kind, false, &Shape::Scalar, true)
    }
    pub(super) fn occurrence_scalar(&self, path: &str, text: bool) -> Option<bool> {
        self.body
            .occurrence_leaf(path, text, false, &Shape::Scalar, false)
    }
    pub(super) fn reference_text_value(&self, path: &str) -> Option<bool> {
        self.body
            .occurrence_leaf(path, true, false, &Shape::Scalar, true)
    }
    pub(super) fn occurrence_text_array(&self, path: &str) -> Option<bool> {
        self.body
            .occurrence_leaf(path, true, false, &Shape::Array, false)
    }
    pub(super) fn occurrence_integer_array(&self, path: &str) -> Option<bool> {
        self.body
            .occurrence_leaf(path, false, false, &Shape::Array, false)
    }
    pub(super) fn singleton_scalar(&self, path: &str, text: bool) -> Option<bool> {
        self.body
            .occurrence_leaf(path, text, true, &Shape::Scalar, false)
    }
    pub(super) fn singleton_integer_array(&self, path: &str) -> Option<bool> {
        self.body
            .occurrence_leaf(path, false, true, &Shape::Array, false)
    }
    pub(super) fn singleton_text_array(&self, path: &str) -> Option<bool> {
        self.body
            .occurrence_leaf(path, true, true, &Shape::Array, false)
    }
}
impl Body {
    fn occurrence_leaf(
        &self,
        path: &str,
        text: bool,
        singleton: bool,
        shape: &Shape,
        allow_either: bool,
    ) -> Option<bool> {
        self.occurrence_typed_leaf(
            path,
            if text {
                ScalarDomain::Text
            } else {
                ScalarDomain::Integer
            },
            singleton,
            shape,
            allow_either,
        )
    }
    fn occurrence_typed_leaf(
        &self,
        path: &str,
        domain: ScalarDomain,
        singleton: bool,
        shape: &Shape,
        allow_either: bool,
    ) -> Option<bool> {
        let mut covered = None;
        for (name, field) in &self.fields {
            let candidate = if name == path {
                let compatible = field.native_predicate
                    && !field.dictionary_parent
                    && domain.accepts(&field.domain);
                if singleton && compatible && field.shape == Shape::Either {
                    // A permissive leaf does not contradict a narrower refinement,
                    // but cannot prove it. Another unconditional component must
                    // supply the required shape; runtime constraints still apply.
                    None
                } else {
                    Some(
                        compatible
                            && (field.shape == *shape
                                || allow_either && field.shape == Shape::Either),
                    )
                }
            } else if let Some(rest) = path.strip_prefix(name).and_then(|p| p.strip_prefix('.')) {
                if !field.native_predicate
                    || !matches!(field.domain, Domain::Object)
                    || (singleton && (field.shape != Shape::Scalar || field.dictionary_parent))
                {
                    Some(false)
                } else {
                    field.body.as_ref().and_then(|b| {
                        b.occurrence_typed_leaf(rest, domain, singleton, shape, allow_either)
                    })
                }
            } else {
                None
            };
            if candidate == Some(false) {
                return Some(false);
            }
            if candidate.is_some() {
                covered = candidate;
            }
        }
        covered
    }
}

// Unlike associated object projections, root scalar temporal rules cannot cross
// array parents. Literal/conditional value constraints still validate at runtime.
impl SchemaPlan {
    pub(super) fn temporal_scalar(&self, path: &str, date: bool) -> Option<bool> {
        self.body.temporal_leaf(path, date, true)
    }
}
impl Body {
    fn temporal_leaf(&self, path: &str, date: bool, singleton: bool) -> Option<bool> {
        let mut covered = None;
        for (name, field) in &self.fields {
            let candidate = if name == path {
                let compatible = field.native_predicate
                    && !field.dictionary_parent
                    && if date {
                        matches!(field.domain, Domain::Date)
                            && matches!(field.representation, super::Representation::Normal)
                    } else {
                        matches!(field.domain, Domain::Signed(_, _))
                    };
                if !compatible || field.shape == Shape::Array {
                    Some(false)
                } else if field.shape == Shape::Scalar {
                    Some(true)
                } else {
                    // A compatible permissive leaf neither contradicts nor proves
                    // scalar cardinality. Another unconditional component must
                    // prove it; all value constraints still validate at runtime.
                    None
                }
            } else if let Some(rest) = path.strip_prefix(name).and_then(|s| s.strip_prefix('.')) {
                if !field.native_predicate
                    || (singleton && field.shape != Shape::Scalar)
                    || (!singleton && field.dictionary_parent)
                    || !matches!(field.domain, Domain::Object)
                {
                    Some(false)
                } else {
                    field
                        .body
                        .as_ref()
                        .and_then(|b| b.temporal_leaf(rest, date, singleton))
                }
            } else {
                None
            };
            if candidate == Some(false) {
                return Some(false);
            }
            if candidate.is_some() {
                covered = candidate;
            }
        }
        covered
    }
}

#[cfg(test)]
#[path = "reference_text_domain_tests.rs"]
mod reference_text_domain_tests;

impl SchemaPlan {
    pub(super) fn reference_owner_value(
        &self,
        owner: &str,
        field: &str,
        scope: Option<&(String, String)>,
        kind: OwnerValueKind,
    ) -> Option<bool> {
        self.body.reference_owner_value(owner, field, scope, kind)
    }
}
impl Body {
    fn reference_owner_value(
        &self,
        owner: &str,
        member: &str,
        scope: Option<&(String, String)>,
        kind: OwnerValueKind,
    ) -> Option<bool> {
        let mut covered = None;
        for (name, field) in &self.fields {
            let rest = if owner == name {
                ""
            } else if let Some(rest) = owner.strip_prefix(name).and_then(|p| p.strip_prefix('.')) {
                rest
            } else {
                continue;
            };
            if !field.native_predicate
                || field.dictionary_parent
                || !matches!(field.domain, Domain::Object)
            {
                return Some(false);
            }
            let candidate = field.body.as_ref().and_then(|body| {
                if rest.is_empty() {
                    body.scoped_owner_member(member, scope, kind)
                } else {
                    body.reference_owner_value(rest, member, scope, kind)
                }
            });
            if candidate == Some(false) {
                return Some(false);
            }
            if candidate.is_some() {
                covered = candidate;
            }
        }
        covered
    }
    fn scoped_owner_member(
        &self,
        field: &str,
        scope: Option<&(String, String)>,
        kind: OwnerValueKind,
    ) -> Option<bool> {
        if self.forbidden.iter().any(|f| f.path == field) {
            return Some(false);
        }
        let mut covered = match kind {
            OwnerValueKind::Text => self.occurrence_leaf(field, true, false, &Shape::Scalar, true),
            OwnerValueKind::Integer => {
                self.occurrence_leaf(field, false, false, &Shape::Scalar, true)
            }
            OwnerValueKind::Boolean => self.fields.get(field).map(|leaf| {
                leaf.native_predicate
                    && !leaf.dictionary_parent
                    && matches!(leaf.domain, Domain::Bool)
                    && matches!(leaf.shape, Shape::Scalar | Shape::Either)
            }),
        };
        if covered == Some(false) {
            return covered;
        }
        for variant in &self.variants {
            if let Some((selector, value)) =
                scope.filter(|(selector, _)| *selector == variant.field)
            {
                let _ = selector;
                let Some(branch) = variant.cases.get(value) else {
                    return Some(false);
                };
                let candidate = branch.scoped_owner_member(field, None, kind);
                if candidate == Some(false) {
                    return Some(false);
                }
                if candidate.is_some() {
                    covered = candidate;
                }
            } else {
                // An unselected condition cannot establish field presence/type.
                // Conservatively reject incompatible refinements in any such branch.
                for branch in variant
                    .cases
                    .values()
                    .chain(variant.untagged.iter().map(|b| b.as_ref()))
                {
                    if branch.scoped_owner_member(field, None, kind) == Some(false) {
                        return Some(false);
                    }
                }
            }
        }
        for (_, branch) in &self.when_present {
            if branch.scoped_owner_member(field, None, kind) == Some(false) {
                return Some(false);
            }
        }
        covered
    }
}

// A projection emits one point; an array-only collection cannot admit it.
impl SchemaPlan {
    pub(super) fn occurrence_geo_point(&self, path: &str) -> Option<bool> {
        self.body.occurrence_geo_point(path)
    }
}
impl Body {
    fn occurrence_geo_point(&self, path: &str) -> Option<bool> {
        let mut covered = None;
        for (name, field) in &self.fields {
            let candidate = if path == name {
                Some(
                    field.native_predicate
                        && !field.dictionary_parent
                        && matches!(field.domain, Domain::GeoPoint(_))
                        && field.shape != Shape::Array,
                )
            } else if let Some(rest) = path.strip_prefix(name).and_then(|p| p.strip_prefix('.')) {
                if !field.native_predicate
                    || field.dictionary_parent
                    || !matches!(field.domain, Domain::Object)
                {
                    Some(false)
                } else {
                    field
                        .body
                        .as_ref()
                        .and_then(|b| b.occurrence_geo_point(rest))
                }
            } else {
                None
            };
            if candidate == Some(false) {
                return Some(false);
            }
            if candidate.is_some() {
                covered = candidate;
            }
        }
        covered
    }
}

impl SchemaPlan {
    pub(super) fn occurrence_timestamp(&self, path: &str) -> Option<bool> {
        self.body.temporal_leaf(path, true, false)
    }
}

#[cfg(test)]
mod occurrence_value_tests {
    use crate::{Error, raw_document::RawDocument, validation::SchemaCompiler};
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn occurrence_values_cross_object_arrays_without_weakening_scalar_admission()
    -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let plan=compiler.compile(serde_json::from_value(json!({"format_version":1,"fields":{
            "process":{"cardinality":"array","fields":{
                "command_line":{"cardinality":"scalar","allowed_values":["known"]},
                "parent":{"cardinality":"array","fields":{"command_line":{"cardinality":"scalar","allowed_values":["known"]}}}
            }}
        }}))?)?;
        for (path, text) in [
            ("process.command_line", "known"),
            ("process.parent.command_line", "known"),
        ] {
            let bytes = serde_json::to_vec(text)?;
            let value = RawDocument::parse(&bytes)?;
            assert!(!plan.admits_projection_scalar(path, value.root(), true, false));
            assert!(plan.admits_projection_scalar(path, value.root(), true, true));
            let wrong = RawDocument::parse(b"\"unknown\"")?;
            assert!(!plan.admits_projection_scalar(path, wrong.root(), true, true));
            let number = RawDocument::parse(b"1")?;
            assert!(!plan.admits_projection_scalar(path, number.root(), true, true));
        }
        Ok(())
    }
    #[test]
    fn occurrence_values_keep_conditional_and_array_leaf_refusals() -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let email = json!({"cardinality":"array","fields":{"subject":{"cardinality":"scalar"},"message_id":{"cardinality":"scalar"}}});
        for declaration in [
            json!({"format_version":1,"fields":{"email":email},"if_present":{"email":{"fields":{"email":{"forbidden":["message_id"]}}}}}),
            json!({"format_version":1,"fields":{"email":email},"if_present":{"email":{"fields":{"email":{"fields":{"message_id":{"allowed_values":["other"]}}}}}}}),
            json!({"format_version":1,"fields":{"email":{"cardinality":"array","fields":{"subject":{"cardinality":"scalar"},"message_id":{"cardinality":"scalar"}},"variant":{"field":"subject","cases":{"tag":{"fields":{"message_id":{"allowed_values":["other"]}}}}}}}}),
        ] {
            let plan = compiler.compile(serde_json::from_value(declaration)?)?;
            let value = RawDocument::parse(b"\"known\"")?;
            assert!(!plan.admits_projection_scalar("email.message_id", value.root(), true, true));
        }
        let plan=compiler.compile(serde_json::from_value(json!({"format_version":1,"fields":{"email":{"cardinality":"array","fields":{"message_id":{"cardinality":"array"}}}}}))?)?;
        let value = RawDocument::parse(b"\"known\"")?;
        assert!(!plan.admits_projection_scalar("email.message_id", value.root(), true, true));
        Ok(())
    }
}
