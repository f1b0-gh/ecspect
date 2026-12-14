//! Owned, bounded storage tree derived from the admitted native mapping shape.
use ecspect_core::{
    Error,
    analytics::selection::{FieldSelection, SelectedFields},
    raw_document::KeyBoundary,
    validation::{MappingCardinality, MappingField, MappingRepresentation, MappingShape},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy)]
pub struct LayoutLimits {
    pub max_nodes: usize,
    pub max_depth: usize,
    pub max_path_bytes: usize,
}
impl Default for LayoutLimits {
    fn default() -> Self {
        Self {
            max_nodes: 65536,
            max_depth: 64,
            max_path_bytes: 4 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldShape {
    pub kind: &'static str,
    pub cardinality: MappingCardinality,
    pub boundary: KeyBoundary,
    pub representations: BTreeSet<MappingRepresentation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub path: String,
    pub field: Option<FieldShape>,
    pub children: BTreeMap<String, Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub root: Node,
    pub nodes: usize,
    pub path_bytes: usize,
}

impl Layout {
    pub fn compile(shape: &MappingShape) -> Result<Self, Error> {
        Self::compile_with_limits(shape, LayoutLimits::default())
    }
    /// Select physical fields while leaving the validating dataset unchanged.
    pub fn compile_selected(
        shape: &MappingShape,
        selection: &FieldSelection,
    ) -> Result<Self, Error> {
        let selected = SelectedFields::compile(shape, selection)?;
        Self::compile_fields(
            selected
                .fields()
                .iter()
                .map(|(path, field)| (*path, *field)),
            LayoutLimits::default(),
        )
    }
    pub fn compile_with_limits(shape: &MappingShape, limits: LayoutLimits) -> Result<Self, Error> {
        Self::compile_fields(
            shape
                .fields()
                .iter()
                .map(|(path, field)| (path.as_str(), field)),
            limits,
        )
    }
    fn compile_fields<'a>(
        fields: impl Iterator<Item = (&'a str, &'a MappingField)> + Clone,
        limits: LayoutLimits,
    ) -> Result<Self, Error> {
        let ceiling = LayoutLimits::default();
        if limits.max_nodes == 0
            || limits.max_nodes > ceiling.max_nodes
            || limits.max_depth == 0
            || limits.max_depth > ceiling.max_depth
            || limits.max_path_bytes == 0
            || limits.max_path_bytes > ceiling.max_path_bytes
        {
            return Err(invalid("invalid native layout resource limits"));
        }
        let mut root = Node {
            path: String::new(),
            field: None,
            children: BTreeMap::new(),
        };
        let mut budget = Budget {
            limits,
            nodes: 1,
            path_bytes: 0,
        };
        for (path, field) in fields.clone() {
            if field.has_literal_parent() {
                continue;
            }
            let field = FieldShape {
                kind: field.kind(),
                cardinality: field.cardinality(),
                boundary: field.boundary(),
                representations: field.representations().clone(),
            };
            insert(&mut root, path, path, field, 1, &mut budget)?;
        }
        let mut layout = Self {
            root,
            nodes: budget.nodes,
            path_bytes: budget.path_bytes,
        };
        for (path, field) in fields {
            if !field.has_literal_parent() {
                continue;
            }
            // The native compiler admits this marker only for a direct key of
            // an official flattened field. Keep that owner's full dictionary;
            // the literal key constraint remains in the validating source plan.
            let (owner, _) = path
                .rsplit_once('.')
                .ok_or_else(|| invalid("literal key lacks owner"))?;
            if let Some(existing) = layout.node(owner).and_then(|node| node.field.as_ref()) {
                if existing.kind != "flattened" || existing.boundary != KeyBoundary::Dictionary {
                    return Err(invalid("literal key has an incompatible owner"));
                }
                continue;
            }
            insert(
                &mut layout.root,
                owner,
                owner,
                FieldShape {
                    kind: "flattened",
                    cardinality: MappingCardinality::Scalar,
                    boundary: KeyBoundary::Dictionary,
                    representations: BTreeSet::from([MappingRepresentation::Native]),
                },
                1,
                &mut budget,
            )?;
        }
        layout.nodes = budget.nodes;
        layout.path_bytes = budget.path_bytes;
        Ok(layout)
    }
    pub fn node(&self, path: &str) -> Option<&Node> {
        let mut node = &self.root;
        if path.is_empty() {
            return Some(node);
        }
        for part in path.split('.') {
            node = node.children.get(part)?;
        }
        Some(node)
    }
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
struct Budget {
    limits: LayoutLimits,
    nodes: usize,
    path_bytes: usize,
}

fn insert(
    node: &mut Node,
    path: &str,
    remaining: &str,
    field: FieldShape,
    depth: usize,
    budget: &mut Budget,
) -> Result<(), Error> {
    if depth > budget.limits.max_depth {
        return Err(invalid("native layout depth budget exceeded"));
    }
    if node
        .field
        .as_ref()
        .is_some_and(|f| f.boundary != KeyBoundary::Structural)
    {
        return Err(invalid("storage path crosses a nonstructural owner"));
    }
    let (head, tail) = remaining
        .split_once('.')
        .map_or((remaining, None), |(head, tail)| (head, Some(tail)));
    if head.is_empty() {
        return Err(invalid("empty storage path segment"));
    }
    let child = match node.children.entry(head.to_owned()) {
        std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
        std::collections::btree_map::Entry::Vacant(entry) => {
            let prefix = &path[..path.len() - remaining.len() + head.len()];
            let bytes = budget.path_bytes.saturating_add(prefix.len());
            if budget.nodes >= budget.limits.max_nodes || bytes > budget.limits.max_path_bytes {
                return Err(invalid("native layout node or path byte budget exceeded"));
            }
            budget.nodes += 1;
            budget.path_bytes = bytes;
            entry.insert(Node {
                path: prefix.to_owned(),
                field: None,
                children: BTreeMap::new(),
            })
        }
    };
    if let Some(tail) = tail {
        return insert(child, path, tail, field, depth + 1, budget);
    }
    if child.field.is_some()
        || (!child.children.is_empty() && field.boundary != KeyBoundary::Structural)
    {
        return Err(invalid("duplicate or incompatible storage field"));
    }
    child.field = Some(field);
    Ok(())
}
