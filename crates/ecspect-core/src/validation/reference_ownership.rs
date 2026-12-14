//! Bounded owner rules for inline references; paths remain occurrence-specific.
use super::*;
use crate::model::relations::{DictionarySelection, LinkTargetSpec, Within};

#[derive(Clone, Serialize)]
pub(super) struct Ownership {
    depth: usize,
    rule: Rule,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "snake_case")]
enum Rule {
    Ancestor,
    Selected {
        field: String,
        selection: owned_selection::Selection,
    },
    Dictionary {
        field: String,
    },
    Entry {
        field: String,
    },
    Source {
        field: String,
        targets: Option<Vec<String>>,
    },
    Target {
        field: String,
    },
}
impl Ownership {
    pub(super) fn is_source_root(&self) -> bool {
        self.depth == 0 && matches!(self.rule, Rule::Ancestor)
    }

    pub(super) fn compile(
        compiler: &SchemaCompiler,
        schema: &FieldSchema,
        within: &Within,
        source_spec: &LinkTargetSpec,
        target_spec: &LinkTargetSpec,
        source: &routes::Route,
        targets: &[&routes::Route],
    ) -> Result<Self, Error> {
        let depth = match within {
            Within::SourceRoot {}
            | Within::SourceReference { .. }
            | Within::TargetReference { .. } => 0,
            Within::SourceAncestor { depth }
            | Within::SourceAncestorReference { depth, .. }
            | Within::SourceAncestorReferenceFields { depth, .. }
            | Within::TargetAncestorReference { depth, .. }
            | Within::SourceAncestorDictionaryReference { depth, .. }
            | Within::SourceEntryReference { depth, .. }
            | Within::SourceAncestorSelection { depth, .. } => *depth,
        };
        if !source.has_owner(depth) {
            return Err(invalid("within", "owner must precede source leaf"));
        }
        let multiple = targets.len() > 1;
        let rule = match within {
            Within::SourceRoot {} | Within::SourceAncestor { .. } => {
                if (matches!(within, Within::SourceAncestor { .. }) && depth == 0)
                    || targets
                        .iter()
                        .any(|target| !source.same_owner_prefix(target, depth))
                {
                    return Err(invalid(
                        "within",
                        "matching strict ancestor routes required",
                    ));
                }
                Rule::Ancestor
            }
            Within::SourceReference { field } => {
                if multiple || field.contains('.') {
                    return Err(invalid(
                        field,
                        "direct source owner without alternatives required",
                    ));
                }
                compiler.reference_owner_field(schema, source_spec, depth, field, true, true)?;
                Rule::Source {
                    field: field.clone(),
                    targets: None,
                }
            }
            Within::SourceAncestorReference {
                field,
                target_field,
                ..
            } => {
                compiler.reference_owner_field(schema, source_spec, depth, field, false, true)?;
                Rule::Source {
                    field: field.clone(),
                    targets: Some(vec![field_pointer(target_field)?]),
                }
            }
            Within::SourceAncestorReferenceFields {
                field,
                target_fields,
                ..
            } => {
                if target_fields.is_empty()
                    || target_fields.iter().collect::<BTreeSet<_>>().len() != target_fields.len()
                {
                    return Err(invalid(field, "nonempty distinct target fields required"));
                }
                compiler.reference_owner_field(schema, source_spec, depth, field, false, true)?;
                Rule::Source {
                    field: field.clone(),
                    targets: Some(
                        target_fields
                            .iter()
                            .map(|f| field_pointer(f))
                            .collect::<Result<_, _>>()?,
                    ),
                }
            }
            Within::SourceAncestorDictionaryReference {
                field,
                target_field,
                ..
            } => {
                if multiple
                    || target_field != "labels"
                    || field.contains(['.', '/', '~'])
                    || targets.iter().any(|t| !t.is_container_label_keys())
                {
                    return Err(invalid(
                        field,
                        "direct native container label-key owner required",
                    ));
                }
                compiler.reference_owner_field(schema, source_spec, depth, field, false, true)?;
                Rule::Dictionary {
                    field: field.clone(),
                }
            }
            Within::SourceEntryReference { field, .. } => {
                if multiple
                    || depth == 0
                    || field.contains('.')
                    || targets.iter().any(|t| {
                        !t.is_string() && t.dictionary() != Some(DictionarySelection::Values)
                    })
                {
                    return Err(invalid(
                        field,
                        "single string or dictionary-value target with direct entry owner required",
                    ));
                }
                let dictionary = targets.iter().any(|t| t.dictionary().is_some());
                compiler.reference_owner_field(
                    schema,
                    source_spec,
                    depth,
                    field,
                    dictionary,
                    false,
                )?;
                Rule::Entry {
                    field: field.clone(),
                }
            }
            Within::TargetReference { field } | Within::TargetAncestorReference { field, .. } => {
                if multiple
                    || targets.iter().any(|t| !t.is_object())
                    || (matches!(within, Within::TargetAncestorReference { .. }) && depth == 0)
                {
                    return Err(invalid(
                        field,
                        "single object target and valid source ancestor required",
                    ));
                }
                compiler.reference_target_owner_field(schema, target_spec, field)?;
                Rule::Target {
                    field: field.clone(),
                }
            }
            Within::SourceAncestorSelection { field, cases, .. } => {
                if let LinkTargetSpec::Options(o) = target_spec
                    && (o.predicates.is_some()
                        || o.dictionary.is_some()
                        || o.alternatives
                            .iter()
                            .flatten()
                            .any(|a| a.predicates.is_some() || a.dictionary.is_some()))
                {
                    return Err(invalid(field, "plain primitive selection targets required"));
                }
                compiler.reference_owner_field(schema, source_spec, depth, field, false, true)?;
                let forbidden = compiler.inline_target_forbidden(schema, target_spec)?;
                Rule::Selected {
                    field: field.clone(),
                    selection: owned_selection::Selection::compile(
                        compiler, schema, targets, cases, &forbidden,
                    )?,
                }
            }
        };
        Ok(Self { depth, rule })
    }
    pub(super) fn is_exact_ancestor(&self, depth: usize) -> bool {
        self.depth == depth && matches!(self.rule, Rule::Ancestor)
    }
    pub(super) fn is_direct_target_reference(&self, inverse: &str) -> bool {
        self.depth == 0 && matches!(&self.rule, Rule::Target { field } if field == inverse)
    }
    pub(super) fn depth(&self) -> usize {
        self.depth
    }
    pub(super) fn is_direct_source_reference(&self, source: &str) -> bool {
        self.depth == 0
            && matches!(&self.rule, Rule::Source {field, targets:None} if field == source)
    }
    pub(super) fn entry(&self) -> Option<(usize, &str)> {
        if let Rule::Entry { field } = &self.rule {
            Some((self.depth, field))
        } else {
            None
        }
    }
    pub(super) fn contains(&self, root: RawNode<'_>, owner: &str, target: &str) -> bool {
        let Some(node) = resolve(root, owner).filter(|n| n.kind() == Kind::Object) else {
            return false;
        };
        match &self.rule {
            Rule::Ancestor => descendant(owner, target),
            Rule::Selected { field, selection } => lookup(node, field)
                .ok()
                .flatten()
                .and_then(RawNode::string)
                .is_some_and(|owner| selection.contains(root, owner, target)),
            Rule::Source { field, targets } => {
                let Some(referenced) = lookup(node, field)
                    .ok()
                    .flatten()
                    .and_then(RawNode::string)
                    .filter(|p| {
                        valid_pointer(p)
                            && resolve(root, p).is_some_and(|n| n.kind() == Kind::Object)
                    })
                else {
                    return false;
                };
                targets.as_ref().map_or_else(
                    || descendant(referenced, target),
                    |fields| {
                        fields.iter().any(|field| {
                            let selected = format!("{referenced}{field}");
                            target == selected
                                || target
                                    .strip_prefix(&selected)
                                    .and_then(|s| s.strip_prefix('/'))
                                    .and_then(array_index)
                                    .is_some_and(|index| {
                                        resolve(root, &selected).and_then(|n| n.at(index)).is_some()
                                    })
                        })
                    },
                )
            }
            Rule::Dictionary { field } => lookup(node, field)
                .ok()
                .flatten()
                .and_then(RawNode::string)
                .filter(|p| {
                    valid_pointer(p) && resolve(root, p).is_some_and(|n| n.kind() == Kind::Object)
                })
                .is_some_and(|owner| {
                    target
                        .rsplit_once('/')
                        .is_some_and(|(parent, _)| parent == format!("{owner}/labels"))
                }),
            Rule::Entry { field } => lookup(node, field)
                .ok()
                .flatten()
                .and_then(RawNode::string)
                .is_some_and(|entry| {
                    resolve(root, entry).is_some_and(|value| {
                        if value.string().is_some() {
                            return target == entry;
                        }
                        value
                            .items()
                            .is_some_and(|mut values| values.all(|v| v.string().is_some()))
                            && target
                                .strip_prefix(entry)
                                .and_then(|s| s.strip_prefix('/'))
                                .and_then(array_index)
                                .is_some_and(|index| value.at(index).is_some())
                    })
                }),
            Rule::Target { field } => {
                resolve(root, target)
                    .and_then(|n| lookup(n, field).ok().flatten())
                    .and_then(RawNode::string)
                    == Some(owner)
            }
        }
    }
}
fn descendant(owner: &str, target: &str) -> bool {
    valid_pointer(owner)
        && target
            .strip_prefix(owner)
            .is_some_and(|s| s.starts_with('/'))
}
pub(super) fn field_pointer(field: &str) -> Result<String, Error> {
    if field.is_empty()
        || field.chars().any(char::is_control)
        || field.split('.').any(|p| p.is_empty())
        || field.contains(['/', '~'])
    {
        return Err(invalid(field, "nonempty local target path required"));
    }
    Ok(pointer("", field))
}
pub(super) fn array_index(text: &str) -> Option<usize> {
    if text.is_empty()
        || (text.starts_with('0') && text.len() > 1)
        || !text.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    text.parse().ok()
}
pub(super) fn valid_pointer(path: &str) -> bool {
    path.starts_with('/')
        && path.len() > 1
        && !path.chars().any(char::is_control)
        && path[1..].split('/').all(|part| {
            if part.is_empty() {
                return false;
            }
            let mut chars = part.chars();
            while let Some(c) = chars.next() {
                if c == '~' && !matches!(chars.next(), Some('0' | '1')) {
                    return false;
                }
            }
            true
        })
}
pub(crate) fn resolve<'a>(mut root: RawNode<'a>, path: &str) -> Option<RawNode<'a>> {
    if path.is_empty() {
        return Some(root);
    }
    for part in path.strip_prefix('/')?.split('/') {
        let decoded = part.replace("~1", "/").replace("~0", "~");
        root = match root.kind() {
            Kind::Object => root.get(&decoded)?,
            Kind::Array => root.at(array_index(&decoded)?)?,
            _ => return None,
        };
    }
    Some(root)
}

pub(super) fn valid_json_owner(route: &routes::Route, within: Option<&Within>) -> bool {
    let Some(Within::SourceAncestorReference { target_field, .. }) = within else {
        return false;
    };
    let path = route.static_path();
    [
        "/service",
        "/service/origin",
        "/service/target",
        "/entity/target",
    ]
    .into_iter()
    .any(|owner| {
        let prefix = if owner == "/entity/target" {
            "/raw/"
        } else {
            "/entity/raw/"
        };
        path.strip_prefix(&format!("{owner}{prefix}"))
            .is_some_and(|key| !key.is_empty() && !key.contains('/'))
            && path == format!("{owner}{}", pointer("", target_field))
    })
}
