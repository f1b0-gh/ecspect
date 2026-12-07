//! Compiled native object traversal. Selection proves a location and shape only;
//! all selected field constraints, relations and classification still validate.
use super::{Body, Domain, SchemaPlan, Shape, invalid};
use crate::{
    Error,
    raw_document::{KeyBoundary, Kind, Limits, RawDocument, RawNode},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ObjectShape {
    Scalar,
    Array,
    Either,
}
#[derive(PartialEq, Eq)]
struct Step {
    key: String,
    shape: ObjectShape,
    declared_owner: bool,
}
/// A bounded path compiled from unconditional native object declarations.
/// Flat input keys require the explicit compatibility adapter before selection.
#[derive(PartialEq, Eq)]
pub struct NativeObjectSelector {
    steps: Vec<Step>,
}
/// Distinct object occurrence with exact borrowed number tokens.
pub struct NativeObjectOccurrence<'a> {
    pub pointer: String,
    /// Declared object ancestors, outermost first; excludes implicit key prefixes.
    pub ancestors: Vec<String>,
    pub value: RawNode<'a>,
}
#[derive(Default)]
pub struct NativeObjectSelection<'a> {
    pub occurrences: Vec<NativeObjectOccurrence<'a>>,
    pub absent: Vec<String>,
    pub empty_collections: Vec<String>,
    bytes: usize,
    visited: usize,
}
impl SchemaPlan {
    /// Compile an object path once from this admitted FieldSchema.
    /// This is location coverage, not full validation or lifecycle admission.
    ///
    /// # Errors
    /// Refuses undeclared/conditional-only, non-native, opaque or ambiguous paths.
    pub fn object_selector(&self, path: &str) -> Result<NativeObjectSelector, Error> {
        self.object_selector_candidate(path)?
            .ok_or_else(|| invalid(path, "unconditional native object required"))
    }
    pub(super) fn object_selector_candidate(
        &self,
        path: &str,
    ) -> Result<Option<NativeObjectSelector>, Error> {
        if path.is_empty()
            || path.len() > 1024
            || path.split('.').count() > 32
            || path
                .split('.')
                .any(|p| p.is_empty() || p.chars().any(char::is_control))
        {
            return Err(invalid(path, "native object path outside bounds"));
        }
        self.body.object_selector(path)
    }
}
impl Body {
    fn object_selector(&self, path: &str) -> Result<Option<NativeObjectSelector>, Error> {
        let mut selected = None;
        for (name, field) in &self.fields {
            let rest = if name == path {
                ""
            } else if let Some(rest) = path.strip_prefix(name).and_then(|s| s.strip_prefix('.')) {
                rest
            } else {
                continue;
            };
            if !field.native_predicate
                || field.dictionary_parent
                || field.key_boundary != KeyBoundary::Structural
                || !matches!(field.domain, Domain::Object)
            {
                return Err(invalid(path, "native structural object owner required"));
            }
            let child = if rest.is_empty() {
                Some(NativeObjectSelector { steps: Vec::new() })
            } else {
                field
                    .body
                    .as_ref()
                    .map(|b| b.object_selector(rest))
                    .transpose()?
                    .flatten()
            };
            let Some(child) = child else { continue };
            let mut steps = name
                .split('.')
                .map(|key| Step {
                    key: key.into(),
                    shape: ObjectShape::Scalar,
                    declared_owner: false,
                })
                .collect::<Vec<_>>();
            if let Some(last) = steps.last_mut() {
                last.declared_owner = true;
                last.shape = match field.shape {
                    Shape::Scalar => ObjectShape::Scalar,
                    Shape::Array => ObjectShape::Array,
                    Shape::Either => ObjectShape::Either,
                };
            }
            steps.extend(child.steps);
            merge(&mut selected, Some(NativeObjectSelector { steps }), path)?;
        }
        Ok(selected)
    }
}
pub(super) fn merge(
    into: &mut Option<NativeObjectSelector>,
    other: Option<NativeObjectSelector>,
    path: &str,
) -> Result<(), Error> {
    if let Some(other) = other {
        if let Some(prior) = into.as_mut() {
            // Components are conjunctive: a profile may narrow Either to Scalar
            // or Array, but it cannot change keys or declared owner boundaries.
            // Check the whole path before mutating any step on a late conflict.
            if prior.steps.len() != other.steps.len()
                || prior.steps.iter().zip(&other.steps).any(|(left, right)| {
                    left.key != right.key
                        || left.declared_owner != right.declared_owner
                        || matches!(
                            (left.shape, right.shape),
                            (ObjectShape::Scalar, ObjectShape::Array)
                                | (ObjectShape::Array, ObjectShape::Scalar)
                        )
                })
            {
                return Err(invalid(path, "conflicting native object owner layouts"));
            }
            for (left, right) in prior.steps.iter_mut().zip(other.steps) {
                if left.shape == ObjectShape::Either {
                    left.shape = right.shape;
                }
            }
        } else {
            *into = Some(other);
        }
    }
    Ok(())
}
impl NativeObjectSelection<'_> {
    fn reserve(&mut self, pointer: &str, ancestors: &[String]) -> Result<(), Error> {
        if self.occurrences.len() + self.absent.len() + self.empty_collections.len() >= 4096 {
            return Err(invalid(pointer, "native object occurrence budget exceeded"));
        }
        let bytes = ancestors
            .iter()
            .fold(pointer.len(), |sum, p| sum.saturating_add(p.len()));
        if bytes > Limits::default().max_bytes.saturating_sub(self.bytes) {
            return Err(invalid(pointer, "native object pointer budget exceeded"));
        }
        self.bytes += bytes;
        Ok(())
    }
}
impl NativeObjectSelector {
    /// Identity preconditions select a scalar at runtime; permissive owners may
    /// admit that shape, but an array-only ancestor cannot satisfy the contract.
    pub(crate) fn admits_scalar_path(&self) -> bool {
        self.steps
            .iter()
            .all(|step| step.shape != ObjectShape::Array)
    }

    pub(crate) fn admits_array_leaf(&self) -> bool {
        self.steps
            .last()
            .is_some_and(|step| step.shape != ObjectShape::Scalar)
    }

    pub(crate) fn admits_root_array(&self) -> bool {
        self.steps.split_last().is_some_and(|(leaf, parents)| {
            leaf.shape != ObjectShape::Scalar
                && parents.iter().all(|step| step.shape == ObjectShape::Scalar)
        })
    }

    pub(crate) fn is_scalar_leaf(&self) -> bool {
        self.steps
            .last()
            .is_some_and(|step| step.shape == ObjectShape::Scalar)
    }

    pub(crate) fn is_array_leaf(&self) -> bool {
        self.steps
            .last()
            .is_some_and(|step| step.shape == ObjectShape::Array)
    }

    pub(crate) fn is_singleton(&self) -> bool {
        self.steps
            .iter()
            .all(|step| step.shape == ObjectShape::Scalar)
    }

    pub(crate) fn ancestor_count(&self) -> usize {
        self.steps
            .iter()
            .filter(|step| step.declared_owner)
            .count()
            .saturating_sub(1)
    }
    pub(crate) fn child_path(&self, depth: usize, field: &str) -> Result<String, Error> {
        let end = self
            .steps
            .iter()
            .enumerate()
            .filter(|(_, s)| s.declared_owner)
            .map(|(i, _)| i)
            .rev()
            .nth(depth)
            .ok_or_else(|| invalid(field, "native witness ancestor missing"))?;
        Ok(self.steps[..=end]
            .iter()
            .map(|s| s.key.as_str())
            .chain(std::iter::once(field))
            .collect::<Vec<_>>()
            .join("."))
    }
    /// Read existing owners without merging or changing their representation.
    ///
    /// # Errors
    /// Refuses scalar/array mismatches, null owners, flat aliases and budget excess.
    /// No partial selection is returned on error.
    pub fn select<'a>(
        &self,
        document: &'a RawDocument<'_>,
    ) -> Result<NativeObjectSelection<'a>, Error> {
        let mut out = NativeObjectSelection::default();
        self.walk(document.root(), 0, "", &mut Vec::new(), &mut out)?;
        Ok(out)
    }
    fn walk<'a>(
        &self,
        node: RawNode<'a>,
        depth: usize,
        pointer: &str,
        ancestors: &mut Vec<String>,
        out: &mut NativeObjectSelection<'a>,
    ) -> Result<(), Error> {
        out.visited += 1;
        if out.visited > Limits::default().max_nodes || node.kind() != Kind::Object {
            return Err(invalid(pointer, "native object shape or traversal budget"));
        }
        let Some(step) = self.steps.get(depth) else {
            out.reserve(pointer, ancestors)?;
            out.occurrences.push(NativeObjectOccurrence {
                pointer: pointer.into(),
                ancestors: ancestors.clone(),
                value: node,
            });
            return Ok(());
        };
        let key_prefix = format!("{}.", step.key);
        if node
            .members()
            .is_some_and(|mut members| members.any(|(key, _)| key.starts_with(&key_prefix)))
        {
            return Err(invalid(
                pointer,
                "flat native keys require explicit compatibility admission",
            ));
        }
        let child_pointer = format!(
            "{pointer}/{}",
            step.key.replace('~', "~0").replace('/', "~1")
        );
        let Some(child) = node.get(&step.key) else {
            out.reserve(&child_pointer, &[])?;
            out.absent.push(child_pointer);
            return Ok(());
        };
        let array = step.shape == ObjectShape::Array
            || (step.shape == ObjectShape::Either && child.kind() == Kind::Array);
        let mut visit = |value, location: &str| -> Result<(), Error> {
            let ancestor = step.declared_owner && depth + 1 < self.steps.len();
            if ancestor {
                ancestors.push(location.into());
            }
            self.walk(value, depth + 1, location, ancestors, out)?;
            if ancestor {
                ancestors.pop();
            }
            Ok(())
        };
        if array {
            let items = child
                .items()
                .ok_or_else(|| invalid(&child_pointer, "native object array required"))?;
            if items.len() == 0 {
                out.reserve(&child_pointer, &[])?;
                out.empty_collections.push(child_pointer);
            } else {
                for (index, value) in items.enumerate() {
                    visit(value, &format!("{child_pointer}/{index}"))?;
                }
            }
        } else {
            visit(child, &child_pointer)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Error,
        raw_document::RawDocument,
        validation::{SchemaCompiler, SchemaPlan},
    };
    use serde_json::{Value, json};

    fn plan(fields: Value) -> Result<SchemaPlan, Error> {
        SchemaCompiler::new(Default::default())?.compile(serde_json::from_value(json!({
            "format_version":1,"fields":fields
        }))?)
    }
    fn nested() -> Result<SchemaPlan, Error> {
        plan(json!({"process":{"cardinality":"array","fields":{
            "parent":{"cardinality":"array","fields":{"pid":{"cardinality":"scalar"}}}
        }}}))
    }
    #[test]
    fn typed_native_owners_keep_duplicate_values_and_exact_numbers_separate() -> Result<(), Error> {
        let selector = nested()?.object_selector("process.parent")?;
        let doc = RawDocument::parse(br#"{"process":[{"parent":[{"pid":9007199254740993},{"pid":9007199254740993}]},{"parent":[{"pid":1e3}]}]}"#)?;
        let selected = selector.select(&doc)?;
        assert_eq!(
            selected
                .occurrences
                .iter()
                .map(|o| o.pointer.as_str())
                .collect::<Vec<_>>(),
            [
                "/process/0/parent/0",
                "/process/0/parent/1",
                "/process/1/parent/0"
            ]
        );
        assert_eq!(
            selected
                .occurrences
                .iter()
                .map(|o| o.value.get("pid").and_then(|n| n.number_token()))
                .collect::<Vec<_>>(),
            [
                Some("9007199254740993"),
                Some("9007199254740993"),
                Some("1e3")
            ]
        );
        assert_eq!(selected.occurrences[0].ancestors, ["/process/0"]);
        assert_eq!(selected.occurrences[2].ancestors, ["/process/1"]);
        Ok(())
    }
    #[test]
    fn missing_empty_and_wrong_shapes_are_distinct_and_no_partial_result_escapes()
    -> Result<(), Error> {
        let selector = nested()?.object_selector("process.parent")?;
        let doc = RawDocument::parse(br#"{"process":[{}, {"parent":[]}, {"parent":[{}]}]}"#)?;
        let selected = selector.select(&doc)?;
        assert_eq!(selected.absent, ["/process/0/parent"]);
        assert_eq!(selected.empty_collections, ["/process/1/parent"]);
        assert_eq!(selected.occurrences.len(), 1);
        for bytes in [
            b"null".as_slice(),
            br#"{"process":{}}"#,
            br#"{"process":[null]}"#,
            br#"{"process":[{"parent":{}}]}"#,
            br#"{"process":[{"parent":[{},null]}]}"#,
        ] {
            assert!(selector.select(&RawDocument::parse(bytes)?).is_err());
        }
        Ok(())
    }
    #[test]
    fn selectors_require_declared_native_objects_not_leaves_dictionaries_or_opaque_fields()
    -> Result<(), Error> {
        let schema = nested()?;
        for path in [
            "process.parent.pid",
            "process.children",
            "process..parent",
            "",
            ".process",
            "process.",
        ] {
            assert!(schema.object_selector(path).is_err(), "{path}");
        }
        let labels = plan(json!({"labels":{}}))?;
        assert!(labels.object_selector("labels").is_err());
        let raw = plan(json!({"entity.target.raw.example":{"raw_type":"object"}}))?;
        assert!(raw.object_selector("entity.target.raw.example").is_err());
        let opaque =
            plan(json!({"entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}}))?;
        assert!(opaque.object_selector("entity.raw.evidence").is_err());
        Ok(())
    }
    #[test]
    fn implicit_structural_prefixes_are_nested_and_either_cardinality_is_explicit()
    -> Result<(), Error> {
        let schema =
            plan(json!({"process.parent":{"cardinality":"scalar_or_array","fields":{"pid":{}}}}))?;
        let selector = schema.object_selector("process.parent")?;
        for (text, pointer) in [
            (r#"{"process":{"parent":{"pid":42}}}"#, "/process/parent"),
            (
                r#"{"process":{"parent":[{"pid":42}]}}"#,
                "/process/parent/0",
            ),
        ] {
            let doc = RawDocument::parse(text.as_bytes())?;
            assert_eq!(selector.select(&doc)?.occurrences[0].pointer, pointer);
        }
        let flat = RawDocument::parse(br#"{"process.parent":{"pid":42}}"#)?;
        assert!(
            selector.select(&flat).is_err(),
            "flat keys require the explicit compatibility adapter"
        );
        let bad = RawDocument::parse(br#"{"process":[{"parent":{"pid":42}}]}"#)?;
        assert!(selector.select(&bad).is_err());
        Ok(())
    }
    #[test]
    fn selector_budget_counts_missing_and_empty_branches_too() -> Result<(), Error> {
        let selector = nested()?.object_selector("process.parent")?;
        for entry in [json!({}), json!({"parent":[]}), json!({"parent":[{}]})] {
            let bytes = serde_json::to_vec(&json!({"process":vec![entry;4097]}))?;
            assert!(selector.select(&RawDocument::parse(&bytes)?).is_err());
        }
        Ok(())
    }

    #[test]
    fn profile_cardinalities_intersect_in_both_orders() -> Result<(), Error> {
        for shape in ["scalar", "array"] {
            for reverse in [false, true] {
                let mut shapes = ["scalar_or_array", shape];
                if reverse {
                    shapes.reverse();
                }
                let mut combined = None;
                for cardinality in shapes {
                    let selector = plan(
                        json!({"process.parent":{"cardinality":cardinality,"fields":{"pid":{}}}}),
                    )?
                    .object_selector("process.parent")?;
                    super::merge(&mut combined, Some(selector), "process.parent")?;
                }
                let selector =
                    combined.ok_or_else(|| Error::Invalid("merged selector missing".into()))?;
                let scalar =
                    RawDocument::parse(br#"{"process":{"parent":{"pid":9007199254740993}}}"#)?;
                let array = RawDocument::parse(br#"{"process":{"parent":[{"pid":9007199254740993},{"pid":9007199254740993}]}}"#)?;
                let (accepted, refused, count) = if shape == "scalar" {
                    (&scalar, &array, 1)
                } else {
                    (&array, &scalar, 2)
                };
                let selected = selector.select(accepted)?;
                assert_eq!(selected.occurrences.len(), count);
                assert_eq!(
                    selected.occurrences[0]
                        .value
                        .get("pid")
                        .and_then(|n| n.number_token()),
                    Some("9007199254740993")
                );
                assert!(selector.select(refused).is_err());
            }
        }
        Ok(())
    }

    #[test]
    fn incompatible_profile_shapes_and_owner_boundaries_remain_refused() -> Result<(), Error> {
        let make = |shape| {
            plan(json!({"process.parent":{"cardinality":shape,"fields":{"pid":{}}}}))?
                .object_selector("process.parent")
        };
        let mut selected = Some(make("scalar")?);
        assert!(super::merge(&mut selected, Some(make("array")?), "process.parent").is_err());
        let nested = plan(json!({"process":{"cardinality":"scalar","fields":{
            "parent":{"cardinality":"scalar","fields":{"pid":{}}}
        }}}))?
        .object_selector("process.parent")?;
        assert!(super::merge(&mut selected, Some(nested), "process.parent").is_err());
        let selector = selected.ok_or_else(|| Error::Invalid("prior selector lost".into()))?;
        assert_eq!(selector.ancestor_count(), 0);
        assert!(
            selector
                .select(&RawDocument::parse(
                    br#"{"process":{"parent":{"pid":42}}}"#
                )?)
                .is_ok()
        );
        Ok(())
    }

    #[test]
    fn a_late_profile_conflict_does_not_partially_narrow_the_previous_selector() -> Result<(), Error>
    {
        let make = |parent, child| {
            plan(json!({"process":{"cardinality":parent,"fields":{
                "parent":{"cardinality":child,"fields":{"pid":{}}}
            }}}))?
            .object_selector("process.parent")
        };
        let mut selected = Some(make("scalar_or_array", "scalar")?);
        assert!(
            super::merge(
                &mut selected,
                Some(make("array", "array")?),
                "process.parent"
            )
            .is_err()
        );
        let selector = selected.ok_or_else(|| Error::Invalid("prior selector lost".into()))?;
        for raw in [
            br#"{"process":{"parent":{"pid":42}}}"#.as_slice(),
            br#"{"process":[{"parent":{"pid":42}}]}"#,
        ] {
            assert_eq!(
                selector
                    .select(&RawDocument::parse(raw)?)?
                    .occurrences
                    .len(),
                1
            );
        }
        Ok(())
    }
}
