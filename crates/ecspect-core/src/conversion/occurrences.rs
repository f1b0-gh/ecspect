//! Pinned typed source-object traversal, without event normalization or association.

use super::{OcsfRelease, invalid};
use crate::{
    Error,
    catalogue::Catalogue,
    packages::transition::edit::Segment,
    raw_document::{Kind, Limits, RawDocument, RawNode},
};
use serde_json::Value;

struct Step {
    field: String,
    array: bool,
}
/// A finite path of object attributes compiled against the pinned OCSF source.
/// It validates traversal shape and the class UID, not all source constraints,
/// activity routing, target association or normalization semantics.
pub struct SourceObjectSelector {
    release: OcsfRelease,
    class: String,
    uid: u64,
    object_type: String,
    steps: Vec<Step>,
}
/// One original object occurrence; its number tokens remain borrowed and exact.
pub struct SourceObjectOccurrence<'a> {
    pub pointer: String,
    /// Declared source objects, outermost first; excludes the class root.
    pub ancestors: Vec<String>,
    pub value: RawNode<'a>,
}
/// Absence and empty collections remain distinct from selected empty objects.
/// A traversal error returns no partial result.
#[derive(Default)]
pub struct SourceObjectSelection<'a> {
    pub occurrences: Vec<SourceObjectOccurrence<'a>>,
    pub absent: Vec<String>,
    pub empty_collections: Vec<String>,
    pointer_bytes: usize,
    visited: usize,
}
fn pointer(path: &[Segment<'_>]) -> String {
    let mut out = String::new();
    for step in path {
        out.push('/');
        match step {
            Segment::Key(key) => out.push_str(&key.replace('~', "~0").replace('/', "~1")),
            Segment::Index(index) => out.push_str(&index.to_string()),
        }
    }
    out
}
impl SourceObjectSelection<'_> {
    fn reserve_pointer(
        &mut self,
        path: &[Segment<'_>],
        ancestors: &[String],
    ) -> Result<String, Error> {
        if self.occurrences.len() + self.absent.len() + self.empty_collections.len() >= 4096 {
            return Err(invalid("source occurrence count budget exceeded"));
        }
        let value = pointer(path);
        let bytes = ancestors
            .iter()
            .fold(value.len(), |sum, p| sum.saturating_add(p.len()));
        if bytes
            > Limits::default()
                .max_bytes
                .saturating_sub(self.pointer_bytes)
        {
            return Err(invalid("source occurrence pointer budget exceeded"));
        }
        self.pointer_bytes += bytes;
        Ok(value)
    }
}
impl SourceObjectSelector {
    /// Compile literal source names; a dot in a field name is never a separator.
    ///
    /// # Errors
    /// Refuses a changed reference pin, unknown class/object, non-object step,
    /// malformed cardinality or an empty/path-depth/name budget violation.
    pub fn compile(catalogue: &Catalogue, class: &str, path: &[&str]) -> Result<Self, Error> {
        Self::compile_for_release(catalogue, class, path, OcsfRelease::V1_9_0)
    }

    /// Compile a source path from the exact selected vocabulary.
    ///
    /// # Errors
    /// Refuses changed source bytes and the path failures documented by [`Self::compile`].
    pub fn compile_for_release(
        catalogue: &Catalogue,
        class: &str,
        path: &[&str],
        release: OcsfRelease,
    ) -> Result<Self, Error> {
        let reference = release.load(catalogue.repository_root()?)?;
        Self::from_reference(&reference, class, path)
    }
    pub(super) fn from_reference(
        reference: &Value,
        class: &str,
        path: &[&str],
    ) -> Result<Self, Error> {
        if path.is_empty()
            || path.len() > 32
            || class.is_empty()
            || class.len() > 256
            || path.iter().any(|field| {
                field.is_empty() || field.len() > 256 || field.chars().any(char::is_control)
            })
        {
            return Err(invalid("source object path outside bounds"));
        }
        let class_value = &reference["classes"][class];
        let uid = class_value["uid"]
            .as_u64()
            .ok_or_else(|| invalid("unknown OCSF source class UID"))?;
        let mut attrs = class_value["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing OCSF class attributes"))?;
        let mut steps = Vec::new();
        let mut owner = "";
        for field in path {
            let attr = attrs
                .get(*field)
                .ok_or_else(|| invalid("unknown OCSF object-path field"))?;
            if attr["type"] != "object_t" || attr.get("enum").is_some() {
                return Err(invalid("source object path requires object attributes"));
            }
            let array = match attr.get("is_array") {
                None => false,
                Some(Value::Bool(value)) => *value,
                _ => return Err(invalid("source object cardinality must be boolean")),
            };
            owner = attr["object_type"]
                .as_str()
                .filter(|name| !name.is_empty())
                .ok_or_else(|| invalid("source object type missing"))?;
            attrs = reference["objects"][owner]["attributes"]
                .as_object()
                .ok_or_else(|| invalid("unresolved source object type"))?;
            steps.push(Step {
                field: (*field).into(),
                array,
            });
        }
        Ok(Self {
            release: OcsfRelease::from_reference(reference)?,
            class: class.into(),
            uid,
            object_type: owner.into(),
            steps,
        })
    }
    pub(super) fn is_singleton(&self) -> bool {
        self.steps.iter().all(|step| !step.array)
    }
    pub(super) fn has_immediate_parent(&self, parent: &Self) -> bool {
        self.release == parent.release
            && self.class == parent.class
            && self.uid == parent.uid
            && self.steps.len() == parent.steps.len() + 1
            && self
                .steps
                .iter()
                .zip(&parent.steps)
                .all(|(child, ancestor)| {
                    child.field == ancestor.field && child.array == ancestor.array
                })
    }
    pub(super) fn ancestor_count(&self) -> usize {
        self.steps.len().saturating_sub(1)
    }
    pub fn class(&self) -> &str {
        &self.class
    }
    pub fn object_type(&self) -> &str {
        &self.object_type
    }
    pub fn source_sha256(&self) -> &'static str {
        self.release.nickel_sha256()
    }

    /// Preserve original source object order and full occurrence addresses.
    ///
    /// # Errors
    /// Refuses wrong/missing class UID, null/non-object parents or elements,
    /// scalar/array mismatches and visit/result/pointer resource limits.
    pub fn select<'a>(
        &self,
        input: &'a RawDocument<'_>,
    ) -> Result<SourceObjectSelection<'a>, Error> {
        let root = input.root();
        if !super::release::accepts_metadata(root, self.release.version()) {
            return Err(invalid("source occurrence OCSF metadata version differs"));
        }
        if root.kind() != Kind::Object
            || root
                .get("class_uid")
                .and_then(|node| node.number())
                .and_then(|number| number.as_u64())
                != Some(self.uid)
        {
            return Err(invalid("source occurrence class UID differs"));
        }
        let mut result = SourceObjectSelection::default();
        self.walk(root, 0, &mut Vec::new(), &mut Vec::new(), &mut result)?;
        Ok(result)
    }
    fn walk<'s, 'a>(
        &'s self,
        node: RawNode<'a>,
        depth: usize,
        path: &mut Vec<Segment<'s>>,
        ancestors: &mut Vec<String>,
        out: &mut SourceObjectSelection<'a>,
    ) -> Result<(), Error> {
        out.visited += 1;
        if out.visited > Limits::default().max_nodes || node.kind() != Kind::Object {
            return Err(invalid("source object occurrence shape or visit budget"));
        }
        if depth == self.steps.len() {
            let pointer = out.reserve_pointer(path, ancestors)?;
            out.occurrences.push(SourceObjectOccurrence {
                pointer,
                ancestors: ancestors.clone(),
                value: node,
            });
            return Ok(());
        }
        let step = &self.steps[depth];
        path.push(Segment::Key(&step.field));
        match node.get(&step.field) {
            None => {
                let pointer = out.reserve_pointer(path, &[])?;
                out.absent.push(pointer);
            }
            Some(child) if step.array => {
                let items = child
                    .items()
                    .ok_or_else(|| invalid("source object path requires an array"))?;
                if items.len() == 0 {
                    let pointer = out.reserve_pointer(path, &[])?;
                    out.empty_collections.push(pointer);
                }
                for (index, item) in items.enumerate() {
                    path.push(Segment::Index(index));
                    let ancestor = depth + 1 < self.steps.len();
                    if ancestor {
                        ancestors.push(pointer(path));
                    }
                    self.walk(item, depth + 1, path, ancestors, out)?;
                    if ancestor {
                        ancestors.pop();
                    }
                    path.pop();
                }
            }
            Some(child) => {
                let ancestor = depth + 1 < self.steps.len();
                if ancestor {
                    ancestors.push(pointer(path));
                }
                self.walk(child, depth + 1, path, ancestors, out)?;
                if ancestor {
                    ancestors.pop();
                }
            }
        }
        path.pop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw_document::RawDocument;
    use serde_json::{Value, json};

    fn reference() -> Value {
        json!({"classes":{"finding":{"uid":2004,"attributes":{
            "analyses":{"type":"object_t","object_type":"analysis","is_array":true},
            "a.b":{"type":"object_t","object_type":"observation"},
            "count":{"type":"integer_t"}
        }}},"objects":{
            "analysis":{"attributes":{"observations":{"type":"object_t","object_type":"observation","is_array":true}}},
            "observation":{"attributes":{"count":{"type":"integer_t"}}}
        }})
    }
    #[test]
    fn nested_duplicates_have_distinct_exact_source_occurrences() -> Result<(), crate::Error> {
        let selector = SourceObjectSelector::from_reference(
            &reference(),
            "finding",
            &["analyses", "observations"],
        )?;
        let input = RawDocument::parse(br#"{"class_uid":2004,"analyses":[{"observations":[{"value":"same","count":9007199254740993},{"value":"same","count":1e3}]},{"observations":[{"value":"same","count":0}]}]}"#)?;
        let selected = selector.select(&input)?;
        assert_eq!(
            selected
                .occurrences
                .iter()
                .map(|v| v.pointer.as_str())
                .collect::<Vec<_>>(),
            [
                "/analyses/0/observations/0",
                "/analyses/0/observations/1",
                "/analyses/1/observations/0"
            ]
        );
        assert_eq!(
            selected
                .occurrences
                .iter()
                .map(|v| v.value.get("count").and_then(|n| n.number_token()))
                .collect::<Vec<_>>(),
            [Some("9007199254740993"), Some("1e3"), Some("0")]
        );
        assert!(selected.absent.is_empty() && selected.empty_collections.is_empty());
        assert_eq!(selected.occurrences[0].ancestors, ["/analyses/0"]);
        assert_eq!(selected.occurrences[1].ancestors, ["/analyses/0"]);
        assert_eq!(selected.occurrences[2].ancestors, ["/analyses/1"]);
        assert_eq!(selector.object_type(), "observation");
        Ok(())
    }
    #[test]
    fn absence_empty_collections_and_absent_leaf_are_not_conflated() -> Result<(), crate::Error> {
        let selector = SourceObjectSelector::from_reference(
            &reference(),
            "finding",
            &["analyses", "observations"],
        )?;
        let input = RawDocument::parse(
            br#"{"class_uid":2004,"analyses":[{}, {"observations":[]}, {"observations":[{}]}]}"#,
        )?;
        let selected = selector.select(&input)?;
        assert_eq!(selected.absent, ["/analyses/0/observations"]);
        assert_eq!(selected.empty_collections, ["/analyses/1/observations"]);
        assert_eq!(selected.occurrences.len(), 1);
        assert!(selected.occurrences[0].value.get("count").is_none());
        let absent = RawDocument::parse(br#"{"class_uid":2004}"#)?;
        assert_eq!(selector.select(&absent)?.absent, ["/analyses"]);
        Ok(())
    }
    #[test]
    fn shape_and_header_errors_refuse_the_whole_selection() -> Result<(), crate::Error> {
        let selector = SourceObjectSelector::from_reference(
            &reference(),
            "finding",
            &["analyses", "observations"],
        )?;
        for value in [
            json!(null),
            json!({}),
            json!({"class_uid":2005}),
            json!({"class_uid":true}),
            json!({"class_uid":2004,"analyses":null}),
            json!({"class_uid":2004,"analyses":{}}),
            json!({"class_uid":2004,"analyses":[null]}),
            json!({"class_uid":2004,"analyses":[{"observations":[{}]},{"observations":[null]}]}),
        ] {
            let bytes = serde_json::to_vec(&value)?;
            let doc = RawDocument::parse(&bytes)?;
            assert!(selector.select(&doc).is_err(), "{value}");
        }
        Ok(())
    }
    #[test]
    fn dotted_source_names_are_literal_and_scalar_objects_stay_scalar() -> Result<(), crate::Error>
    {
        let selector = SourceObjectSelector::from_reference(&reference(), "finding", &["a.b"])?;
        let input =
            RawDocument::parse(br#"{"class_uid":2004,"a.b":{"count":2},"a":{"b":{"count":3}}}"#)?;
        let selected = selector.select(&input)?;
        assert_eq!(selected.occurrences[0].pointer, "/a.b");
        assert_eq!(
            selected.occurrences[0]
                .value
                .get("count")
                .and_then(|n| n.number_token()),
            Some("2")
        );
        let input = RawDocument::parse(br#"{"class_uid":2004,"a.b":[]}"#)?;
        assert!(selector.select(&input).is_err());
        Ok(())
    }
    #[test]
    fn compile_requires_resolved_object_paths_and_bounded_depth() {
        for path in [
            vec![],
            vec!["count"],
            vec!["missing"],
            vec!["analyses", "missing"],
            vec!["analyses"; 33],
        ] {
            assert!(SourceObjectSelector::from_reference(&reference(), "finding", &path).is_err());
        }
        let mut reference = reference();
        reference["classes"]["finding"]["attributes"]["analyses"]["object_type"] = json!("missing");
        assert!(
            SourceObjectSelector::from_reference(&reference, "finding", &["analyses"]).is_err()
        );
        reference["classes"]["finding"]["attributes"]["analyses"]["object_type"] =
            json!("analysis");
        reference["classes"]["finding"]["attributes"]["analyses"]["is_array"] = json!("true");
        assert!(
            SourceObjectSelector::from_reference(&reference, "finding", &["analyses"]).is_err()
        );
    }
    #[test]
    fn occurrence_budget_includes_empty_and_absent_branches() -> Result<(), crate::Error> {
        let selector = SourceObjectSelector::from_reference(
            &reference(),
            "finding",
            &["analyses", "observations"],
        )?;
        for value in [
            json!({}),
            json!({"observations":[]}),
            json!({"observations":[{}]}),
        ] {
            let bytes = serde_json::to_vec(&json!({"class_uid":2004,"analyses":vec![value;4097]}))?;
            let input = RawDocument::parse(&bytes)?;
            assert!(selector.select(&input).is_err());
        }
        Ok(())
    }
    #[test]
    fn pointer_budget_includes_all_retained_source_ancestors() -> Result<(), Error> {
        let name = "x".repeat(200);
        let mut reference = json!({"classes":{"finding":{"uid":2004,"attributes":{}}},"objects":{"leaf":{"attributes":{}}}});
        let mut value = json!([{}, {}, {}, {}, {}, {}, {}, {}]);
        // 128 leaves remain below occurrence/node/input limits. Their retained
        // twelve-level ancestry exceeds the independent 1 MiB pointer budget.
        value
            .as_array_mut()
            .ok_or_else(|| invalid("test array"))?
            .resize(128, json!({}));
        for i in (0..12).rev() {
            let owner = if i == 11 {
                "leaf".into()
            } else {
                format!("o{}", i + 1)
            };
            let attribute = json!({"type":"object_t","object_type":owner,"is_array":i==11});
            if i == 0 {
                reference["classes"]["finding"]["attributes"][&name] = attribute;
            } else {
                reference["objects"][format!("o{i}")] =
                    json!({"attributes":{name.clone():attribute}});
            }
            value = json!({name.clone():value});
        }
        value
            .as_object_mut()
            .ok_or_else(|| invalid("test root"))?
            .insert("class_uid".into(), json!(2004));
        let bytes = serde_json::to_vec(&value)?;
        assert!(bytes.len() < 10_000);
        let selector =
            SourceObjectSelector::from_reference(&reference, "finding", &[name.as_str(); 12])?;
        let mut small = value.clone();
        let path = format!("/{}", [name.as_str(); 12].join("/"));
        small
            .pointer_mut(&path)
            .and_then(Value::as_array_mut)
            .ok_or_else(|| invalid("test leaves"))?
            .truncate(4);
        let small_bytes = serde_json::to_vec(&small)?;
        assert_eq!(
            selector
                .select(&RawDocument::parse(&small_bytes)?)?
                .occurrences
                .len(),
            4
        );
        assert!(selector.select(&RawDocument::parse(&bytes)?).is_err());
        Ok(())
    }
}
