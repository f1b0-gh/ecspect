//! Occurrence forests: references retain ownership and each node has one path in.
use super::*;
use crate::model::{
    fields::VariantCase,
    relations::{TreeChildren, TreeRoot},
};

pub(crate) struct TreeConstruction<'a> {
    pub tree: &'a str,
    pub root_reference: &'a str,
    pub collection: &'a str,
    pub discriminator: &'a str,
    pub variant: &'a str,
    pub child_reference: &'a str,
}

#[derive(Serialize)]
pub(super) struct Tree {
    name: String,
    nodes: routes::Route,
    owner_depth: Option<usize>,
    discriminator: String,
    roots: Vec<routes::Route>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    root_values: BTreeMap<usize, tree_value_scope::Scope>,
    children: Vec<Child>,
}
#[derive(Serialize)]
struct Child {
    field: String,
    array: bool,
    variant: Option<String>,
    mirror: Option<tree_mirrors::Mirror>,
}
fn overlaps(a: &str, b: &str) -> bool {
    a == b || a.starts_with(&format!("{b}.")) || b.starts_with(&format!("{a}."))
}
fn forbidden(branch: &[&VariantCase], path: &str) -> bool {
    branch.iter().any(|c| {
        c.forbidden
            .iter()
            .any(|p| path == p || path.starts_with(&format!("{p}.")))
    })
}
fn declared<'a>(
    pool: &'a FieldRule,
    branch: &[&'a VariantCase],
    path: &str,
) -> Result<&'a FieldRule, Error> {
    if forbidden(branch, path) {
        return Err(invalid(path, "tree field forbidden in selected branch"));
    }
    let mut value = pool.fields.get(path);
    for case in branch {
        if let Some(rule) = case.fields.get(path) {
            if value.is_some() {
                return Err(invalid(path, "ambiguous common/variant tree field"));
            }
            value = Some(rule);
        }
    }
    value.ok_or_else(|| invalid(path, "tree field must be declared in selected branch"))
}
pub(super) fn compile(compiler: &SchemaCompiler, schema: &FieldSchema) -> Result<Vec<Tree>, Error> {
    let mut trees: Vec<Tree> = Vec::new();
    for (name, spec) in &schema.record_trees {
        if !name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
            || !name
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        {
            return Err(invalid(name, "lowercase occurrence tree name required"));
        }
        let view = compiler.tree_nodes(schema, &spec.nodes)?;
        let (discriminator, tags) = view.route.tree_qualification()?;
        let base = view
            .route
            .static_path()
            .trim_start_matches('/')
            .replace('/', ".");
        let mut children = Vec::new();
        match &spec.children {
            TreeChildren::Legacy(field) => {
                reference_ownership::field_pointer(field)?;
                for branch in &view.branches {
                    if branch
                        .iter()
                        .flat_map(|c| &c.forbidden)
                        .any(|p| overlaps(p, field))
                    {
                        return Err(invalid(
                            field,
                            "legacy child field overlaps a forbidden path",
                        ));
                    }
                    let rule = declared(view.pool, branch, field)?;
                    compiler.tree_keyword(&full(&base, field), rule)?;
                    if rule.cardinality != Cardinality::Array {
                        return Err(invalid(field, "explicit child reference array required"));
                    }
                }
                children.push(Child {
                    field: field.clone(),
                    array: true,
                    variant: None,
                    mirror: None,
                });
            }
            TreeChildren::Typed(specs) => {
                for (field, spec) in specs {
                    reference_ownership::field_pointer(field)?;
                    if !tags.contains(&spec.variant) {
                        return Err(invalid(
                            field,
                            "child variant must belong to selected node pool",
                        ));
                    }
                    let mut shape = None;
                    for branch in view.branches.iter().filter(|b| !forbidden(b, field)) {
                        let rule = declared(view.pool, branch, field)?;
                        compiler.tree_keyword(&full(&base, field), rule)?;
                        let array = match rule.cardinality {
                            Cardinality::Array => true,
                            Cardinality::Scalar => false,
                            _ => {
                                return Err(invalid(
                                    field,
                                    "explicit constant child cardinality required",
                                ));
                            }
                        };
                        if shape.is_some_and(|prior| prior != array) {
                            return Err(invalid(
                                field,
                                "child cardinality varies across selected branches",
                            ));
                        }
                        shape = Some(array);
                    }
                    let mirror = spec
                        .mirror
                        .as_ref()
                        .map(|spec| {
                            let sources = view
                                .branches
                                .iter()
                                .filter(|b| !forbidden(b, field))
                                .cloned()
                                .collect::<Vec<_>>();
                            let targets = compiler.tree_target_branches(
                                view.pool,
                                &base,
                                &specs[field].variant,
                            )?;
                            tree_mirrors::compile(
                                compiler, &base, view.pool, &sources, &targets, spec,
                            )
                        })
                        .transpose()?;
                    children.push(Child {
                        mirror,
                        field: field.clone(),
                        array: shape.ok_or_else(|| {
                            invalid(field, "child is forbidden in every selected branch")
                        })?,
                        variant: Some(spec.variant.clone()),
                    });
                }
            }
        }
        for (i, child) in children.iter().enumerate() {
            if overlaps(&child.field, &discriminator)
                || children[..i]
                    .iter()
                    .any(|prior| overlaps(&prior.field, &child.field))
            {
                return Err(invalid(
                    &child.field,
                    "child references and discriminator must not overlap",
                ));
            }
        }
        check_mirrors(&children, &discriminator)?;
        if spec.roots.is_empty() {
            return Err(invalid(name, "nonempty tree root declarations required"));
        }
        let mut roots: Vec<routes::Route> = Vec::new();
        let mut root_values = BTreeMap::new();
        for (index, root) in spec.roots.iter().enumerate() {
            let route = match root {
                TreeRoot::Fixed(path) => compiler.tree_fixed_root(schema, path)?,
                TreeRoot::Routed(root_spec) => {
                    let route = compiler.source_text_route(schema, &root_spec.source)?;
                    if let Some(scope) = &root_spec.value_scope {
                        root_values.insert(
                            index,
                            tree_value_scope::Scope::compile(
                                compiler,
                                schema,
                                &spec.nodes,
                                &root_spec.source,
                                &tags,
                                scope,
                            )?,
                        );
                    }
                    if !(1..=16).contains(&route.descent_count()) {
                        return Err(invalid(name, "routed tree root requires 1..=16 descents"));
                    }
                    route
                }
            };
            if route.overlaps_pool(&view.route) || roots.iter().any(|r| r.overlaps_pool(&route)) {
                return Err(invalid(
                    name,
                    "tree root declarations must be disjoint from roots and node pool",
                ));
            }
            roots.push(route);
        }
        for prior in &trees {
            if prior.nodes.overlaps_pool(&view.route)
                || prior
                    .roots
                    .iter()
                    .any(|a| roots.iter().any(|b| a.overlaps_pool(b)))
            {
                return Err(invalid(name, "overlapping occurrence forests"));
            }
        }
        trees.push(Tree {
            name: name.clone(),
            nodes: view.route,
            owner_depth: view.owner_depth,
            discriminator,
            roots,
            root_values,
            children,
        });
    }
    check_dependencies(&trees)?;
    Ok(trees)
}
fn check_dependencies(trees: &[Tree]) -> Result<(), Error> {
    let composed = trees.iter().enumerate().any(|(di, dependent)| {
        trees.iter().enumerate().any(|(oi, owner)| {
            di != oi
                && (dependent.children.is_empty() || !owner.children.is_empty())
                && dependent
                    .roots
                    .iter()
                    .any(|r| r.overlaps_pool(&owner.nodes))
        })
    });
    let mut edges = vec![Vec::new(); trees.len()];
    let mut incoming = vec![0usize; trees.len()];
    for (owner_index, owner) in trees.iter().enumerate() {
        for (index, dependent) in trees.iter().enumerate() {
            let mut connected = false;
            for root in &dependent.roots {
                if root.overlaps_pool(&owner.nodes) {
                    if !root.sources_from_pool(&owner.nodes, composed)
                        || (!composed
                            && (dependent.children.is_empty() || !owner.children.is_empty()))
                    {
                        return Err(invalid(
                            &dependent.name,
                            "forest root must come from the qualified owner node route",
                        ));
                    }
                    connected = true;
                }
            }
            if connected {
                edges[owner_index].push(index);
                incoming[index] += 1;
            }
        }
    }
    let mut ready = incoming
        .iter()
        .enumerate()
        .filter_map(|(i, n)| (*n == 0).then_some(i))
        .collect::<Vec<_>>();
    let mut visited = 0;
    while let Some(i) = ready.pop() {
        visited += 1;
        for &child in &edges[i] {
            incoming[child] -= 1;
            if incoming[child] == 0 {
                ready.push(child);
            }
        }
    }
    if visited != trees.len() {
        return Err(invalid("trees", "cyclic occurrence-forest declarations"));
    }
    Ok(())
}
struct Node<'a> {
    index: usize,
    value: RawNode<'a>,
    owner: Option<String>,
}
struct Forest<'a, 'n> {
    tree: &'n Tree,
    nodes: &'n BTreeMap<String, Node<'a>>,
    edges: Vec<Vec<usize>>,
    incoming: Vec<usize>,
    roots: Vec<usize>,
}
impl Forest<'_, '_> {
    fn resolve(
        &mut self,
        value: RawNode<'_>,
        path: &str,
        source: Option<(&str, &Node<'_>, &Child, usize)>,
        out: &mut Vec<Diagnostic>,
    ) {
        let Some((target_path, target)) = value
            .string()
            .and_then(|p| self.nodes.get(p).map(|n| (p, n)))
        else {
            diagnostic(out, "tree_reference", path, "unresolved selected tree node");
            return;
        };
        if let Some((_, owner, edge, _)) = source {
            if edge.variant.as_ref().is_some_and(|tag| {
                lookup(target.value, &self.tree.discriminator)
                    .ok()
                    .flatten()
                    .and_then(RawNode::string)
                    != Some(tag)
            }) {
                diagnostic(
                    out,
                    "tree_reference",
                    path,
                    "child does not match declared target variant",
                );
                return;
            }
            if owner.owner != target.owner {
                diagnostic(
                    out,
                    "tree_owner",
                    path,
                    "child belongs to another node-pool owner",
                );
                return;
            }
        }
        self.incoming[target.index] += 1;
        if self.incoming[target.index] > 1 {
            diagnostic(
                out,
                "tree_duplicate_owner",
                path,
                "node has multiple roots or parents",
            );
        }
        if let Some((owner_path, owner, edge, position)) = source {
            if let Some(mirror) = edge.mirror.as_ref().filter(|m| !m.first || position == 0) {
                if mirror.on_target {
                    mirror.check(target_path, target.value, Some(owner.value), out);
                } else {
                    mirror.check(owner_path, owner.value, Some(target.value), out);
                }
            }
            self.edges[owner.index].push(target.index);
        } else {
            self.roots.push(target.index);
        }
    }
}
impl Tree {
    pub(super) fn admits_construction(&self, spec: &TreeConstruction<'_>) -> Option<bool> {
        if self.name != spec.tree {
            return None;
        }
        let collection = self
            .nodes
            .static_path()
            .trim_start_matches('/')
            .replace('/', ".");
        let variant = self.nodes.tree_qualification().is_ok_and(|(path, tags)| {
            path == spec.discriminator && tags.len() == 1 && tags.contains(spec.variant)
        });
        let root = self
            .roots
            .iter()
            .any(|route| route.is_unconditional_scalar_string(spec.root_reference));
        let child = self.children.iter().any(|child| {
            child.field == spec.child_reference
                && child.variant.as_deref() == Some(spec.variant)
                && !child.array
                && child.mirror.is_none()
        });
        Some(collection == spec.collection && variant && root && child)
    }

    pub(super) fn validate(&self, root: RawNode<'_>, out: &mut Vec<Diagnostic>) {
        let mut nodes = BTreeMap::new();
        self.nodes
            .visit_owned(root, self.owner_depth, out, |value, path, owner, _| {
                let index = nodes.len();
                nodes.insert(
                    path.to_owned(),
                    Node {
                        index,
                        value,
                        owner: owner.map(str::to_owned),
                    },
                );
            });
        let mut forest = Forest {
            tree: self,
            nodes: &nodes,
            edges: vec![Vec::new(); nodes.len()],
            incoming: vec![0; nodes.len()],
            roots: Vec::new(),
        };
        let mut owned_roots = Vec::new();
        for (root_index, route) in self.roots.iter().enumerate() {
            if let Some(scope) = self.root_values.get(&root_index) {
                route.visit_owned(root, Some(0), out, |value, path, owner, out| {
                    let before = forest.roots.len();
                    forest.resolve(value, path, None, out);
                    if let Some(index) = forest.roots.get(before) {
                        if let Some(owner) = owner {
                            owned_roots.push((*index, owner.to_owned(), scope));
                        } else {
                            diagnostic(
                                out,
                                "tree_value_scope",
                                path,
                                "root occurrence owner unavailable",
                            );
                        }
                    }
                });
            } else {
                route.visit(root, out, |value, path, out| {
                    forest.resolve(value, path, None, out)
                });
            }
        }
        for (owner_path, node) in &nodes {
            for edge in &self.children {
                let Some(value) = lookup(node.value, &edge.field).ok().flatten() else {
                    continue;
                };
                let path = pointer(owner_path, &edge.field);
                if edge.array {
                    if let Some(mut items) = value.items() {
                        if items.next().is_none()
                            && let Some(mirror) = edge.mirror.as_ref().filter(|m| m.first)
                        {
                            mirror.check(owner_path, node.value, None, out);
                        }
                        for (index, value) in value.items().into_iter().flatten().enumerate() {
                            forest.resolve(
                                value,
                                &format!("{path}/{index}"),
                                Some((owner_path, node, edge, index)),
                                out,
                            );
                        }
                    } else {
                        diagnostic(out, "tree_shape", &path, "child reference array required");
                    }
                } else {
                    forest.resolve(value, &path, Some((owner_path, node, edge, 0)), out);
                }
            }
        }
        validate_root_values(
            root,
            &nodes,
            &forest.edges,
            owned_roots,
            &self.discriminator,
            out,
        );
        let mut reached = vec![false; nodes.len()];
        while let Some(index) = forest.roots.pop() {
            if !reached[index] {
                reached[index] = true;
                forest.roots.extend(&forest.edges[index]);
            }
        }
        for (path, node) in &nodes {
            if !reached[node.index] {
                diagnostic(
                    out,
                    "tree_unreachable",
                    path,
                    &format!("{}: node is not reachable from a root", self.name),
                );
            }
        }
        let mut degrees = vec![0usize; nodes.len()];
        for edges in &forest.edges {
            for &child in edges {
                degrees[child] += 1;
            }
        }
        let mut ready = degrees
            .iter()
            .enumerate()
            .filter_map(|(i, d)| (*d == 0).then_some(i))
            .collect::<Vec<_>>();
        let mut visited = 0;
        while let Some(index) = ready.pop() {
            visited += 1;
            for &child in &forest.edges[index] {
                degrees[child] -= 1;
                if degrees[child] == 0 {
                    ready.push(child);
                }
            }
        }
        if visited != nodes.len() {
            diagnostic(
                out,
                "tree_cycle",
                &self.nodes.static_path(),
                "cyclic occurrence forest",
            );
        }
    }
}

fn validate_root_values(
    root: RawNode<'_>,
    nodes: &BTreeMap<String, Node<'_>>,
    edges: &[Vec<usize>],
    roots: Vec<(usize, String, &tree_value_scope::Scope)>,
    discriminator: &str,
    out: &mut Vec<Diagnostic>,
) {
    if roots.is_empty() {
        return;
    }
    let mut indexed = vec![None; nodes.len()];
    for (path, node) in nodes {
        indexed[node.index] = Some((path, node));
    }
    let mut checked = vec![false; indexed.len()];
    for (index, root_owner, scope) in roots {
        let mut pending = vec![index];
        while let Some(index) = pending.pop() {
            if std::mem::replace(&mut checked[index], true) {
                continue;
            }
            if let Some((path, node)) = indexed[index]
                && let Some(tag) = lookup(node.value, discriminator)
                    .ok()
                    .flatten()
                    .and_then(RawNode::string)
            {
                scope.check(root, &root_owner, node.value, path, tag, out);
            }
            pending.extend(&edges[index]);
        }
    }
}

fn check_mirrors(children: &[Child], discriminator: &str) -> Result<(), Error> {
    for child in children {
        let Some(mirror) = &child.mirror else {
            continue;
        };
        if (mirror.array_values && !mirror.on_target)
            || (mirror.on_target && (child.array || mirror.first || mirror.unless.is_some()))
            || child.array != mirror.first
            || overlaps(&mirror.field, discriminator)
            || children
                .iter()
                .any(|edge| overlaps(&edge.field, &mirror.field))
            || mirror.fields.is_empty()
        {
            return Err(invalid(
                &child.field,
                "incompatible tree mirror shape or overlapping projection",
            ));
        }
        if let Some(unless) = &mirror.unless
            && (!mirror.first
                || !children.iter().any(|other| {
                    other.field == *unless
                        && !other.array
                        && other.mirror.as_ref().is_some_and(|m| {
                            !m.first
                                && m.unless.is_none()
                                && m.field == mirror.field
                                && m.fields == mirror.fields
                                && m.on_target == mirror.on_target
                                && m.array_values == mirror.array_values
                        })
                }))
        {
            return Err(invalid(
                unless,
                "fallback mirror requires matching scalar primary projection",
            ));
        }
        for (i, field) in mirror.fields.iter().enumerate() {
            if mirror.fields[..i].iter().any(|p| overlaps(p, field)) {
                return Err(invalid(field, "mirror projection leaves overlap"));
            }
        }
    }
    Ok(())
}
