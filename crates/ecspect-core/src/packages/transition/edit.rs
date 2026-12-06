//! Copy-on-write object branches; untouched subtrees retain original number tokens.
use crate::{
    Error,
    packages::invalid,
    raw_document::{Kind, Limits, RawNode},
};
use std::{borrow::Cow, collections::BTreeMap};

pub(crate) struct Edit<'data, 'path> {
    pub value: RawNode<'data>,
    pub source: &'path [&'path str],
    pub target: &'path [&'path str],
    pub create: bool,
    pub remove: bool,
}
/// Literal object keys and array coordinates are never interchangeable.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Segment<'a> {
    Key(&'a str),
    Index(usize),
}
/// Insert a field at an already established occurrence; never infer association.
pub(crate) struct LocatedEdit<'data, 'path> {
    pub value: RawNode<'data>,
    pub target: &'path [Segment<'path>],
}
enum Tree<'a> {
    Original(RawNode<'a>),
    Object(BTreeMap<Cow<'a, str>, Tree<'a>>),
    Array(Vec<Tree<'a>>),
}
impl<'a> Tree<'a> {
    fn object(&mut self) -> Result<&mut BTreeMap<Cow<'a, str>, Tree<'a>>, Error> {
        if let Self::Original(node) = self {
            let members = node
                .members()
                .ok_or_else(|| invalid("transition edit crossed a non-object"))?;
            *self = Self::Object(
                members
                    .map(|(k, v)| (Cow::Borrowed(k), Self::Original(v)))
                    .collect(),
            );
        }
        match self {
            Self::Object(map) => Ok(map),
            Self::Original(_) | Self::Array(_) => {
                Err(invalid("transition object expansion failed"))
            }
        }
    }
    fn at(&mut self, path: &[Segment<'_>]) -> Result<&mut Tree<'a>, Error> {
        let Some((head, tail)) = path.split_first() else {
            return Ok(self);
        };
        let next = match head {
            Segment::Key(key) => self.object()?.get_mut(*key),
            Segment::Index(index) => self.array()?.get_mut(*index),
        }
        .ok_or_else(|| invalid("append pool target disappeared"))?;
        next.at(tail)
    }
    fn array(&mut self) -> Result<&mut Vec<Tree<'a>>, Error> {
        if let Self::Original(node) = self {
            let items = node
                .items()
                .ok_or_else(|| invalid("transition edit crossed a non-array"))?;
            *self = Self::Array(items.map(Self::Original).collect());
        }
        match self {
            Self::Array(items) => Ok(items),
            Self::Original(_) | Self::Object(_) => {
                Err(invalid("transition array expansion failed"))
            }
        }
    }
    fn change(&mut self, path: &[Segment<'_>], value: Option<RawNode<'a>>) -> Result<(), Error> {
        let (head, tail) = path
            .split_first()
            .ok_or_else(|| invalid("empty transition edit path"))?;
        match head {
            Segment::Index(index) => {
                if tail.is_empty() {
                    return Err(invalid(
                        "transition cannot replace or remove an array element",
                    ));
                }
                self.array()?
                    .get_mut(*index)
                    .ok_or_else(|| invalid("transition array index outside existing occurrences"))?
                    .change(tail, value)
            }
            Segment::Key(head) => {
                let map = self.object()?;
                if tail.is_empty() {
                    match value {
                        Some(value) => {
                            if map.contains_key(*head) {
                                return Err(invalid("transition would overwrite a target"));
                            }
                            map.insert(Cow::Owned((*head).into()), Self::Original(value));
                        }
                        None => {
                            if map.remove(*head).is_none() {
                                return Err(invalid("transition source disappeared"));
                            }
                        }
                    }
                } else {
                    if !map.contains_key(*head) {
                        if value.is_none() {
                            return Err(invalid("transition source parent disappeared"));
                        }
                        map.insert(Cow::Owned((*head).into()), Self::Object(BTreeMap::new()));
                    }
                    map.get_mut(*head)
                        .ok_or_else(|| invalid("transition parent missing"))?
                        .change(tail, value)?;
                }
                Ok(())
            }
        }
    }
    fn append_object(&mut self, path: &[Segment<'_>], value: RawNode<'a>) -> Result<(), Error> {
        let (step, rest) = path
            .split_first()
            .ok_or_else(|| invalid("object append requires an array field"))?;
        let key = match step {
            Segment::Key(key) => key,
            Segment::Index(index) => {
                return self
                    .array()?
                    .get_mut(*index)
                    .ok_or_else(|| invalid("object append index outside existing array"))?
                    .append_object(rest, value);
            }
        };
        let array = rest.is_empty();
        let node = self
            .object()?
            .entry(Cow::Owned((*key).into()))
            .or_insert_with(|| {
                if array {
                    Self::Array(Vec::new())
                } else {
                    Self::Object(BTreeMap::new())
                }
            });
        if array {
            node.array()?.push(Self::Original(value));
            Ok(())
        } else {
            node.append_object(rest, value)
        }
    }

    fn wrap_scalar_object(&mut self, path: &[Segment<'_>]) -> Result<(), Error> {
        let target = self.at(path)?;
        let Self::Original(node) = target else {
            return Err(invalid("scalar pool must be an untouched original object"));
        };
        if node.kind() != Kind::Object {
            return Err(invalid("scalar pool must be an object"));
        }
        *target = Self::Array(vec![Self::Original(*node)]);
        Ok(())
    }

    fn write(&self, out: &mut String) -> Result<bool, Error> {
        match self {
            Self::Original(node) => Ok(append(out, &node.write_compact()?)),
            Self::Array(items) => {
                if !append(out, "[") {
                    return Ok(false);
                }
                for (index, value) in items.iter().enumerate() {
                    if (index != 0 && !append(out, ",")) || !value.write(out)? {
                        return Ok(false);
                    }
                }
                Ok(append(out, "]"))
            }
            Self::Object(map) => {
                if !append(out, "{") {
                    return Ok(false);
                }
                for (index, (key, value)) in map.iter().enumerate() {
                    if (index != 0 && !append(out, ","))
                        || !append(out, &serde_json::to_string(key)?)
                        || !append(out, ":")
                        || !value.write(out)?
                    {
                        return Ok(false);
                    }
                }
                Ok(append(out, "}"))
            }
        }
    }
}
fn append(out: &mut String, text: &str) -> bool {
    if text.len() > Limits::default().max_bytes.saturating_sub(out.len()) {
        return false;
    }
    out.push_str(text);
    true
}
pub(crate) fn render<'a>(
    root: RawNode<'a>,
    edits: &[Edit<'a, '_>],
) -> Result<Option<String>, Error> {
    let paths = edits
        .iter()
        .map(|edit| {
            edit.target
                .iter()
                .map(|k| Segment::Key(k))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    if edits.iter().all(|edit| edit.create && !edit.remove) {
        let located = edits
            .iter()
            .zip(&paths)
            .map(|(edit, path)| LocatedEdit {
                value: edit.value,
                target: path,
            })
            .collect::<Vec<_>>();
        return render_at(root, &located);
    }
    let mut tree = Tree::Original(root);
    for (edit, target) in edits.iter().zip(&paths) {
        if edit.create {
            tree.change(target, Some(edit.value))?;
        }
        if edit.remove {
            let source = edit
                .source
                .iter()
                .map(|key| Segment::Key(key))
                .collect::<Vec<_>>();
            tree.change(&source, None)?;
        }
    }
    let mut output = String::new();
    Ok(tree.write(&mut output)?.then_some(output))
}
/// Bounded atomic insertion into existing object/array occurrences.
/// This does not establish source/target correspondence or validate field types.
pub(crate) fn render_at<'a>(
    root: RawNode<'a>,
    edits: &[LocatedEdit<'a, '_>],
) -> Result<Option<String>, Error> {
    render_at_and_append_objects(root, edits, &[])
}

/// Insert absent leaves and append new objects without rewriting existing entries.
pub(crate) fn render_at_and_append_objects<'a>(
    root: RawNode<'a>,
    edits: &[LocatedEdit<'a, '_>],
    appends: &[LocatedEdit<'a, '_>],
) -> Result<Option<String>, Error> {
    render_at_and_append_objects_wrapping_scalars(root, edits, appends, &[])
}

/// Explicitly wrap original scalar objects only at pools actually being extended.
/// The caller must admit the new shape and validate all native relations afterwards.
pub(crate) fn render_at_and_append_objects_wrapping_scalars<'a>(
    root: RawNode<'a>,
    edits: &[LocatedEdit<'a, '_>],
    appends: &[LocatedEdit<'a, '_>],
    scalar_pools: &[&[Segment<'_>]],
) -> Result<Option<String>, Error> {
    if edits
        .len()
        .saturating_add(appends.len())
        .saturating_add(scalar_pools.len())
        > 4096
        || edits
            .iter()
            .chain(appends)
            .map(|edit| edit.target)
            .chain(scalar_pools.iter().copied())
            .any(|path| {
                path.is_empty()
            || path.len() > Limits::default().max_depth
            || path.iter().any(
                |step| matches!(step, Segment::Key(key) if key.len() > Limits::default().max_bytes),
            )
            })
        || scalar_pools
            .iter()
            .any(|path| !appends.iter().any(|edit| edit.target == *path))
    {
        return Err(invalid("occurrence edit count/path budget exceeded"));
    }
    let mut tree = Tree::Original(root);
    for path in scalar_pools {
        tree.wrap_scalar_object(path)?;
    }
    for edit in edits {
        tree.change(edit.target, Some(edit.value))?;
    }
    for append in appends {
        if append.value.kind() != Kind::Object
            || !matches!(append.target.first(), Some(Segment::Key(_)))
        {
            return Err(invalid("object append requires an object and a root field"));
        }
        tree.append_object(append.target, append.value)?;
    }
    let mut output = String::new();
    Ok(tree.write(&mut output)?.then_some(output))
}

/// Append only to existing arrays of text; every original position must match.
/// Does not permit replacement, shrinking, array-element edits or missing owners.
pub(crate) fn render_text_appends_at<'a>(
    root: RawNode<'a>,
    edits: &[LocatedEdit<'a, '_>],
) -> Result<Option<String>, Error> {
    render_appends_at(root, edits, AppendKind::Text)
}

/// Append native objects without changing any existing object's encoded bytes.
/// This preserves number lexemes and occurrence pointers, not just JSON equality.
pub(crate) fn render_object_appends_at<'a>(
    root: RawNode<'a>,
    edits: &[LocatedEdit<'a, '_>],
) -> Result<Option<String>, Error> {
    render_appends_at(root, edits, AppendKind::Object)
}

#[derive(Clone, Copy)]
enum AppendKind {
    Text,
    Object,
    Integer,
}
fn render_appends_at<'a>(
    root: RawNode<'a>,
    edits: &[LocatedEdit<'a, '_>],
    kind: AppendKind,
) -> Result<Option<String>, Error> {
    if edits.len() > 4096 {
        return Err(invalid("append pool edit limit"));
    }
    if matches!(kind, AppendKind::Integer) {
        // A proposal may be reused by many edits. Bound total materialized slots
        // before expanding any array, independently of the final byte limit.
        let mut remaining = Limits::default().max_nodes;
        for edit in edits {
            let count = edit
                .value
                .items()
                .ok_or_else(|| invalid("integer append requires an array"))?
                .len();
            remaining = remaining
                .checked_sub(count)
                .ok_or_else(|| invalid("integer pool aggregate node limit"))?;
        }
    }
    let mut tree = Tree::Original(root);
    for (i, edit) in edits.iter().enumerate() {
        if edit.target.is_empty()
            || edit.target.len() > Limits::default().max_depth
            || !matches!(edit.target.last(), Some(Segment::Key(_)))
            || edit
                .target
                .iter()
                .any(|s| matches!(s,Segment::Key(k) if k.len()>Limits::default().max_bytes))
            || edits[..i].iter().any(|other| {
                edit.target.starts_with(other.target) || other.target.starts_with(edit.target)
            })
        {
            return Err(invalid("append pool path conflict or limit"));
        }
        let mut original = root;
        for segment in edit.target {
            original = match segment {
                Segment::Key(k) => original.get(k),
                Segment::Index(i) => original.items().and_then(|mut items| items.nth(*i)),
            }
            .ok_or_else(|| invalid("append pool target missing"))?;
        }
        let mut proposed = edit
            .value
            .items()
            .ok_or_else(|| invalid("append pool requires array"))?;
        for old in original
            .items()
            .ok_or_else(|| invalid("append pool original requires array"))?
        {
            let next = proposed.next();
            let unchanged = match kind {
                AppendKind::Object => match next {
                    Some(n) if old.kind() == Kind::Object && n.kind() == Kind::Object => {
                        n.write_compact()? == old.write_compact()?
                    }
                    _ => false,
                },
                AppendKind::Text => {
                    old.string().is_some() && old.string() == next.and_then(|n| n.string())
                }
                AppendKind::Integer => {
                    let old = old.number().and_then(|n| n.as_i64());
                    old.is_some() && old == next.and_then(|n| n.number()).and_then(|n| n.as_i64())
                }
            };
            if !unchanged {
                return Err(invalid("append pool original prefix changed"));
            }
        }
        let mut extra = false;
        for value in proposed {
            if match kind {
                AppendKind::Object => value.kind() != Kind::Object,
                AppendKind::Text => value.string().is_none(),
                AppendKind::Integer => value.number().and_then(|n| n.as_i64()).is_none(),
            } {
                return Err(invalid("append pool appended value has the wrong kind"));
            }
            extra = true;
        }
        if !extra {
            return Err(invalid("append pool append must grow"));
        }
        if matches!(kind, AppendKind::Integer) {
            // Compare numeric facts above, but retain original tokens and positions.
            // In particular 1e3 and -0.00 are never rewritten as 1000 and 0.
            let values = tree.at(edit.target)?.array()?;
            let retained = values.len();
            values.extend(
                edit.value
                    .items()
                    .ok_or_else(|| invalid("append pool requires array"))?
                    .skip(retained)
                    .map(Tree::Original),
            );
        } else {
            tree.change(edit.target, None)?;
            tree.change(edit.target, Some(edit.value))?;
        }
    }
    let mut output = String::new();
    Ok(tree.write(&mut output)?.then_some(output))
}

/// Append signed i64 values without changing existing number tokens or indices.
/// Every original value must agree exactly; publication still checks native constraints.
pub(crate) fn render_integer_appends_at<'a>(
    root: RawNode<'a>,
    edits: &[LocatedEdit<'a, '_>],
) -> Result<Option<String>, Error> {
    render_appends_at(root, edits, AppendKind::Integer)
}

#[cfg(test)]
mod object_append_tests {
    use super::*;
    use crate::raw_document::RawDocument;

    #[test]
    fn object_pool_append_preserves_exact_prefix_and_other_paths() -> Result<(), Error> {
        let raw = br#"{"url":[{"n":1e2,"id":9007199254740993}],"keep":-0}"#;
        let source = RawDocument::parse(raw)?;
        let proposed =
            RawDocument::parse(br#"[{"n":1e2,"id":9007199254740993},{"original":"job"}]"#)?;
        let path = [Segment::Key("url")];
        let edits = [LocatedEdit {
            value: proposed.root(),
            target: &path,
        }];
        let rendered = render_object_appends_at(source.root(), &edits)?
            .ok_or_else(|| invalid("object append test exceeded output budget"))?;
        assert!(rendered.contains(r#"{"id":9007199254740993,"n":1e2}"#));
        assert!(rendered.contains(r#""keep":-0"#));
        let decoded = RawDocument::parse(rendered.as_bytes())?;
        assert_eq!(
            decoded
                .root()
                .get("url")
                .and_then(|n| n.items())
                .map(|v| v.len()),
            Some(2)
        );
        assert_eq!(
            source.root().get("keep").and_then(|n| n.number_token()),
            Some("-0")
        );
        assert!(render_text_appends_at(source.root(), &edits).is_err());
        Ok(())
    }

    #[test]
    fn object_pool_append_refuses_rewrite_shrink_wrong_type_and_overlapping_edits()
    -> Result<(), Error> {
        let source = RawDocument::parse(br#"{"url":[{"n":1e2}]}"#)?;
        let path = [Segment::Key("url")];
        for raw in [
            r#"[]"#,
            r#"[{"n":1e2}]"#,
            r#"[{"n":100},{}]"#,
            r#"[{"n":1e2},null]"#,
            r#"[{"n":1e2},"job"]"#,
            r#"{}"#,
        ] {
            let proposed = RawDocument::parse(raw.as_bytes())?;
            assert!(
                render_object_appends_at(
                    source.root(),
                    &[LocatedEdit {
                        value: proposed.root(),
                        target: &path
                    }]
                )
                .is_err(),
                "{raw}"
            );
        }
        let proposed = RawDocument::parse(br#"[{"n":1e2},{}]"#)?;
        let edits = [
            LocatedEdit {
                value: proposed.root(),
                target: &path,
            },
            LocatedEdit {
                value: proposed.root(),
                target: &path,
            },
        ];
        assert!(render_object_appends_at(source.root(), &edits).is_err());
        let absent = RawDocument::parse(b"{}")?;
        assert!(render_object_appends_at(absent.root(), &edits[..1]).is_err());
        Ok(())
    }
}

#[cfg(test)]
mod occurrence_tests {
    use super::*;
    use crate::raw_document::RawDocument;

    #[test]
    fn nested_occurrences_keep_indices_and_exact_number_tokens() -> Result<(), Error> {
        let original = br#"{"rows":[{"items":[{"value":"same"},{"value":"same"}]},{"items":[{"value":"same"}]}],"untouched":9007199254740993}"#;
        let base = RawDocument::parse(original)?;
        let first = RawDocument::parse(b"9007199254740993")?;
        let second = RawDocument::parse(b"1e3")?;
        let a = [
            Segment::Key("rows"),
            Segment::Index(0),
            Segment::Key("items"),
            Segment::Index(1),
            Segment::Key("count"),
        ];
        let b = [
            Segment::Key("rows"),
            Segment::Index(1),
            Segment::Key("items"),
            Segment::Index(0),
            Segment::Key("count"),
        ];
        let output = render_at(
            base.root(),
            &[
                LocatedEdit {
                    value: first.root(),
                    target: &a,
                },
                LocatedEdit {
                    value: second.root(),
                    target: &b,
                },
            ],
        )?
        .ok_or_else(|| invalid("unexpected output limit"))?;
        assert_eq!(
            output,
            r#"{"rows":[{"items":[{"value":"same"},{"count":9007199254740993,"value":"same"}]},{"items":[{"count":1e3,"value":"same"}]}],"untouched":9007199254740993}"#
        );
        assert_eq!(base.write_compact()?, String::from_utf8_lossy(original));
        Ok(())
    }

    #[test]
    fn numeric_object_keys_and_array_indices_are_distinct() -> Result<(), Error> {
        let base = RawDocument::parse(br#"{"0":{},"rows":[{}]}"#)?;
        let value = RawDocument::parse(b"7")?;
        let object = [Segment::Key("0"), Segment::Key("count")];
        assert_eq!(
            render_at(
                base.root(),
                &[LocatedEdit {
                    value: value.root(),
                    target: &object
                }]
            )?,
            Some(r#"{"0":{"count":7},"rows":[{}]}"#.into())
        );
        for wrong in [
            vec![Segment::Index(0), Segment::Key("count")],
            vec![
                Segment::Key("rows"),
                Segment::Key("0"),
                Segment::Key("count"),
            ],
        ] {
            assert!(
                render_at(
                    base.root(),
                    &[LocatedEdit {
                        value: value.root(),
                        target: &wrong
                    }]
                )
                .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn later_conflicts_are_atomic_and_do_not_overwrite() -> Result<(), Error> {
        let original = br#"{"rows":[{}, {"count":1}]}"#;
        let base = RawDocument::parse(original)?;
        let value = RawDocument::parse(b"2")?;
        let a = [
            Segment::Key("rows"),
            Segment::Index(0),
            Segment::Key("count"),
        ];
        let b = [
            Segment::Key("rows"),
            Segment::Index(1),
            Segment::Key("count"),
        ];
        assert!(
            render_at(
                base.root(),
                &[
                    LocatedEdit {
                        value: value.root(),
                        target: &a
                    },
                    LocatedEdit {
                        value: value.root(),
                        target: &b
                    },
                ]
            )
            .is_err()
        );
        assert_eq!(base.write_compact()?, r#"{"rows":[{},{"count":1}]}"#);
        Ok(())
    }

    #[test]
    fn array_growth_replacement_and_nonobject_elements_are_refused() -> Result<(), Error> {
        let base = RawDocument::parse(br#"{"rows":[{},null,1,[]]}"#)?;
        let value = RawDocument::parse(b"2")?;
        let mut paths = vec![vec![], vec![Segment::Key("rows"), Segment::Index(0)]];
        for index in 1..=4 {
            paths.push(vec![
                Segment::Key("rows"),
                Segment::Index(index),
                Segment::Key("count"),
            ]);
        }
        for path in paths {
            assert!(
                render_at(
                    base.root(),
                    &[LocatedEdit {
                        value: value.root(),
                        target: &path
                    }]
                )
                .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn occurrence_edit_budgets_and_output_growth_are_bounded() -> Result<(), Error> {
        let base = RawDocument::parse(b"{}")?;
        let value = RawDocument::parse(b"1")?;
        let too_deep = vec![Segment::Key("a"); 65];
        assert!(
            render_at(
                base.root(),
                &[LocatedEdit {
                    value: value.root(),
                    target: &too_deep
                }]
            )
            .is_err()
        );
        let path = [Segment::Key("count")];
        let too_many = (0..4097)
            .map(|_| LocatedEdit {
                value: value.root(),
                target: &path,
            })
            .collect::<Vec<_>>();
        assert!(render_at(base.root(), &too_many).is_err());
        let large = format!("\"{}\"", "x".repeat(Limits::default().max_bytes - 2));
        let large = RawDocument::parse(large.as_bytes())?;
        assert!(
            render_at(
                base.root(),
                &[LocatedEdit {
                    value: large.root(),
                    target: &path
                }]
            )?
            .is_none()
        );
        Ok(())
    }

    #[test]
    fn legacy_edits_still_treat_numeric_steps_as_literal_object_keys() -> Result<(), Error> {
        let base = RawDocument::parse(br#"{"rows":[{}]}"#)?;
        let value = RawDocument::parse(b"1")?;
        let edit = Edit {
            value: value.root(),
            source: &[],
            target: &["rows", "0", "count"],
            create: true,
            remove: false,
        };
        assert!(render(base.root(), &[edit]).is_err());
        Ok(())
    }
    #[test]
    fn text_pool_append_preserves_prefix_owners_and_exact_numbers() -> Result<(), Error> {
        let original = RawDocument::parse(
            br#"{"related":[{"ip":["a","a","b"]},{"ip":["untouched"]}],"n":1e999,"zero":-0.00}"#,
        )?;
        let value = RawDocument::parse(br#"["a","a","b","c"]"#)?;
        let path = [
            Segment::Key("related"),
            Segment::Index(0),
            Segment::Key("ip"),
        ];
        let rendered = render_text_appends_at(
            original.root(),
            &[LocatedEdit {
                value: value.root(),
                target: &path,
            }],
        )?
        .ok_or_else(|| invalid("output limit"))?;
        let result = RawDocument::parse(rendered.as_bytes())?;
        assert_eq!(
            result.root().get("n").and_then(|v| v.number_token()),
            Some("1e999")
        );
        assert_eq!(
            result.root().get("zero").and_then(|v| v.number_token()),
            Some("-0.00")
        );
        assert!(rendered.contains(r#"["a","a","b","c"]"#));
        assert!(rendered.contains(r#"["untouched"]"#));
        for raw in [
            r#"["a","b","c"]"#,
            r#"["a","a","b"]"#,
            r#"["a","a","b",42]"#,
            r#"["b","a","a","c"]"#,
            "null",
        ] {
            let value = RawDocument::parse(raw.as_bytes())?;
            assert!(
                render_text_appends_at(
                    original.root(),
                    &[LocatedEdit {
                        value: value.root(),
                        target: &path
                    }]
                )
                .is_err()
            );
        }
        let edit = LocatedEdit {
            value: value.root(),
            target: &path,
        };
        assert!(
            render_text_appends_at(
                original.root(),
                &[
                    edit,
                    LocatedEdit {
                        value: value.root(),
                        target: &path
                    }
                ]
            )
            .is_err()
        );
        let missing = [Segment::Key("missing")];
        assert!(
            render_text_appends_at(
                original.root(),
                &[LocatedEdit {
                    value: value.root(),
                    target: &missing
                }]
            )
            .is_err()
        );
        // The original insertion API must still refuse overwriting this pool.
        assert!(
            render_at(
                original.root(),
                &[LocatedEdit {
                    value: value.root(),
                    target: &path
                }]
            )
            .is_err()
        );
        Ok(())
    }
}

#[cfg(test)]
mod integer_append_tests {
    use super::*;
    use crate::raw_document::RawDocument;

    #[test]
    fn integer_pool_preserves_original_lexemes_owners_and_indices() -> Result<(), Error> {
        let original = RawDocument::parse(
            br#"{"network":[{"bytes":[1e3,9007199254740993,-0.00]},{"bytes":[7]}],"independent":1e999}"#,
        )?;
        let proposed = RawDocument::parse(b"[1000,9007199254740993,0,9223372036854775807]")?;
        let path = [
            Segment::Key("network"),
            Segment::Index(0),
            Segment::Key("bytes"),
        ];
        let output = render_integer_appends_at(
            original.root(),
            &[LocatedEdit {
                value: proposed.root(),
                target: &path,
            }],
        )?
        .ok_or_else(|| invalid("unexpected output bound"))?;
        assert!(
            output.contains("[1e3,9007199254740993,-0.00,9223372036854775807]"),
            "{output}"
        );
        assert!(output.contains("[7]"));
        assert!(output.contains("1e999"));
        let minimum = RawDocument::parse(b"[-9223372036854775808,0]")?;
        let existing = RawDocument::parse(br#"{"bytes":[-9223372036854775808]}"#)?;
        assert!(
            render_integer_appends_at(
                existing.root(),
                &[LocatedEdit {
                    value: minimum.root(),
                    target: &[Segment::Key("bytes")]
                }]
            )?
            .is_some()
        );
        Ok(())
    }

    #[test]
    fn integer_pool_refuses_replacement_reordering_wrong_types_and_width() -> Result<(), Error> {
        let original = RawDocument::parse(br#"{"bytes":[1,2]}"#)?;
        for text in [
            "[1]",
            "[1,2]",
            "[2,1,3]",
            "[1,3,4]",
            "[1,2,1.5]",
            "[1,2,null]",
            "[1,2,true]",
            "[1,2,\"3\"]",
            "[1,2,9223372036854775808]",
            "[1,2,-9223372036854775809]",
            "[1,2,1e999]",
            "null",
        ] {
            let proposed = RawDocument::parse(text.as_bytes())?;
            assert!(
                render_integer_appends_at(
                    original.root(),
                    &[LocatedEdit {
                        value: proposed.root(),
                        target: &[Segment::Key("bytes")]
                    }]
                )
                .is_err(),
                "{text}"
            );
        }
        for text in [
            r#"{"bytes":[1.5]}"#,
            r#"{"bytes":[9223372036854775808]}"#,
            r#"{"bytes":["1"]}"#,
            r#"{"bytes":null}"#,
            r#"{}"#,
        ] {
            let malformed = RawDocument::parse(text.as_bytes())?;
            let proposed = RawDocument::parse(b"[1,2]")?;
            assert!(
                render_integer_appends_at(
                    malformed.root(),
                    &[LocatedEdit {
                        value: proposed.root(),
                        target: &[Segment::Key("bytes")]
                    }]
                )
                .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn integer_pool_aggregate_allocation_is_rejected_before_materialization() -> Result<(), Error> {
        let original = RawDocument::parse(br#"{"a":[],"b":[]}"#)?;
        let text = format!(
            "[{}]",
            std::iter::repeat_n("0", 40_000)
                .collect::<Vec<_>>()
                .join(",")
        );
        let proposed = RawDocument::parse(text.as_bytes())?;
        let result = render_integer_appends_at(
            original.root(),
            &[
                LocatedEdit {
                    value: proposed.root(),
                    target: &[Segment::Key("a")],
                },
                LocatedEdit {
                    value: proposed.root(),
                    target: &[Segment::Key("b")],
                },
            ],
        );
        assert!(
            result.is_err(),
            "aggregate integer pool allocation must be bounded"
        );
        Ok(())
    }

    #[test]
    fn integer_pool_accepts_independent_empty_pools_and_rejects_invalid_paths() -> Result<(), Error>
    {
        let original = RawDocument::parse(br#"{"outer":{"a":[],"b":[2]}}"#)?;
        let a = RawDocument::parse(b"[0]")?;
        let b = RawDocument::parse(b"[2,3]")?;
        let output = render_integer_appends_at(
            original.root(),
            &[
                LocatedEdit {
                    value: a.root(),
                    target: &[Segment::Key("outer"), Segment::Key("a")],
                },
                LocatedEdit {
                    value: b.root(),
                    target: &[Segment::Key("outer"), Segment::Key("b")],
                },
            ],
        )?
        .ok_or_else(|| invalid("unexpected output bound"))?;
        assert_eq!(output, r#"{"outer":{"a":[0],"b":[2,3]}}"#);
        for path in [
            vec![],
            vec![Segment::Key("outer"), Segment::Key("b"), Segment::Index(0)],
            vec![Segment::Key("outer"); Limits::default().max_depth + 1],
        ] {
            assert!(
                render_integer_appends_at(
                    original.root(),
                    &[LocatedEdit {
                        value: a.root(),
                        target: &path
                    }]
                )
                .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn integer_pool_output_growth_remains_bounded() -> Result<(), Error> {
        let original = RawDocument::parse(br#"{"a":[],"b":[]}"#)?;
        let text = format!(
            "[{}]",
            std::iter::repeat_n("9223372036854775807", 32_000)
                .collect::<Vec<_>>()
                .join(",")
        );
        let value = RawDocument::parse(text.as_bytes())?;
        assert!(
            render_integer_appends_at(
                original.root(),
                &[
                    LocatedEdit {
                        value: value.root(),
                        target: &[Segment::Key("a")]
                    },
                    LocatedEdit {
                        value: value.root(),
                        target: &[Segment::Key("b")]
                    },
                ]
            )?
            .is_none()
        );
        Ok(())
    }

    #[test]
    fn integer_pool_multiple_appends_are_atomic_and_paths_are_literal() -> Result<(), Error> {
        let original = RawDocument::parse(br#"{"a":[1],"b":[2],"literal.bytes":[3]}"#)?;
        let good = RawDocument::parse(b"[1,4]")?;
        let bad = RawDocument::parse(b"[3,5]")?;
        assert!(
            render_integer_appends_at(
                original.root(),
                &[
                    LocatedEdit {
                        value: good.root(),
                        target: &[Segment::Key("a")]
                    },
                    LocatedEdit {
                        value: bad.root(),
                        target: &[Segment::Key("b")]
                    },
                ]
            )
            .is_err()
        );
        assert!(
            render_integer_appends_at(
                original.root(),
                &[
                    LocatedEdit {
                        value: good.root(),
                        target: &[Segment::Key("a")]
                    },
                    LocatedEdit {
                        value: good.root(),
                        target: &[Segment::Key("a")]
                    },
                ]
            )
            .is_err()
        );
        assert!(
            render_integer_appends_at(
                original.root(),
                &[LocatedEdit {
                    value: bad.root(),
                    target: &[Segment::Key("literal.bytes")]
                }]
            )?
            .is_some()
        );
        assert_eq!(
            original
                .root()
                .get("a")
                .and_then(|n| n.at(0))
                .and_then(|n| n.number_token()),
            Some("1")
        );
        Ok(())
    }
}

#[cfg(test)]
mod scalar_pool_tests {
    use super::*;
    use crate::raw_document::RawDocument;

    #[test]
    fn explicit_scalar_wrapping_keeps_original_values_and_number_tokens() -> Result<(), Error> {
        let raw = br#"{"group":{"literal.key":"/group","n":9007199254740993,"e":1e3}}"#;
        let base = RawDocument::parse(raw)?;
        let original_compact = base.write_compact()?;
        let item = RawDocument::parse(br#"{"id":"new"}"#)?;
        let path = [Segment::Key("group")];
        let appends = [LocatedEdit {
            value: item.root(),
            target: &path,
        }];
        assert!(render_at_and_append_objects(base.root(), &[], &appends).is_err());
        let output =
            render_at_and_append_objects_wrapping_scalars(base.root(), &[], &appends, &[&path])?
                .ok_or_else(|| invalid("unexpected output limit"))?;
        assert!(output.contains("9007199254740993"));
        assert!(output.contains("1e3"));
        let parsed = RawDocument::parse(output.as_bytes())?;
        let original = base
            .root()
            .get("group")
            .ok_or_else(|| invalid("original owner missing"))?;
        let mut items = parsed
            .root()
            .get("group")
            .and_then(RawNode::items)
            .ok_or_else(|| invalid("array missing"))?;
        assert!(items.next().is_some_and(|first| first.same_value(original)));
        assert!(
            items
                .next()
                .is_some_and(|second| second.same_value(item.root()))
        );
        assert!(items.next().is_none());
        assert_eq!(base.write_compact()?, original_compact);
        Ok(())
    }

    #[test]
    fn scalar_wrapping_requires_one_original_object_and_an_actual_bounded_append()
    -> Result<(), Error> {
        let item = RawDocument::parse(br#"{"id":"new"}"#)?;
        let path = [Segment::Key("group")];
        let appends = [LocatedEdit {
            value: item.root(),
            target: &path,
        }];
        for raw in [
            r#"{}"#,
            r#"{"group":null}"#,
            r#"{"group":7}"#,
            r#"{"group":[{}]}"#,
        ] {
            let base = RawDocument::parse(raw.as_bytes())?;
            assert!(
                render_at_and_append_objects_wrapping_scalars(base.root(), &[], &appends, &[&path])
                    .is_err()
            );
            assert_eq!(base.write_compact()?, raw);
        }
        let base = RawDocument::parse(br#"{"group":{"id":"original"}}"#)?;
        assert!(
            render_at_and_append_objects_wrapping_scalars(base.root(), &[], &[], &[&path]).is_err()
        );
        assert!(
            render_at_and_append_objects_wrapping_scalars(
                base.root(),
                &[],
                &appends,
                &[&path, &path]
            )
            .is_err()
        );
        let too_many: Vec<_> = (0..2049)
            .map(|_| LocatedEdit {
                value: item.root(),
                target: &path,
            })
            .collect();
        let wraps = vec![path.as_slice(); 2049];
        assert!(
            render_at_and_append_objects_wrapping_scalars(base.root(), &[], &too_many, &wraps)
                .is_err()
        );
        assert_eq!(base.write_compact()?, r#"{"group":{"id":"original"}}"#);
        Ok(())
    }
}
