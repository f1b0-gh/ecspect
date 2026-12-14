//! Owner-local graphs and explicit witnesses to native entity relationships.
use super::*;
use crate::model::relations::{GraphNative, GraphSpec, LinkTargetSpec};
const RELATIONS: [&str; 4] = ["owns", "administers", "depends_on", "supervises"];
#[derive(Serialize)]
pub(super) struct Graph {
    name: String,
    owner: routes::Route,
    nodes: String,
    key: String,
    edges: String,
    source: String,
    target: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    endpoints_are_keys: bool,
    native: Option<Native>,
}
#[derive(Serialize)]
struct Native {
    owners: Vec<NativeOwner>,
    node: String,
    identity: String,
    label: String,
    kind: String,
    edge: String,
}
#[derive(Serialize)]
struct NativeOwner {
    owner: routes::Route,
    identity: routes::Route,
    label: routes::Route,
    relations: BTreeMap<String, routes::Route>,
}
struct OwnerView<'a> {
    owners: BTreeSet<String>,
    identities: BTreeMap<String, &'a str>,
    labels: BTreeMap<String, &'a str>,
    relations: BTreeMap<String, BTreeMap<String, &'a str>>,
}
fn field_path(path: &str) -> bool {
    !path.is_empty()
        && path
            .split('.')
            .all(|s| !s.is_empty() && !s.bytes().all(|b| b.is_ascii_digit()))
}
pub(super) fn compile(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
) -> Result<Vec<Graph>, Error> {
    schema
        .record_graphs
        .iter()
        .map(|(name, spec)| {
            if name.is_empty()
                || name.chars().any(char::is_control)
                || spec.nodes == spec.edges
                || spec.source == spec.target
                || spec.endpoints_are_keys && spec.native.is_some()
                || [
                    &spec.nodes,
                    &spec.key,
                    &spec.edges,
                    &spec.source,
                    &spec.target,
                ]
                .into_iter()
                .any(|s| !field_path(s))
            {
                return Err(invalid(name, "distinct typed graph declarations required"));
            }
            let owner = compiler.graph_route(schema, &spec.owner, &[], false)?;
            for collection in [&spec.nodes, &spec.edges] {
                if !compiler
                    .graph_route(schema, &spec.owner, &[collection], false)?
                    .terminal_is_array()
                {
                    return Err(invalid(collection, "explicit graph collection required"));
                }
            }
            for (collection, field) in [
                (&spec.nodes, &spec.key),
                (&spec.edges, &spec.source),
                (&spec.edges, &spec.target),
            ] {
                check_leaf(compiler, schema, spec, collection, field)?;
            }
            let native = spec
                .native
                .as_ref()
                .map(|native| compile_native(compiler, schema, spec, native))
                .transpose()?;
            Ok(Graph {
                name: name.clone(),
                owner,
                nodes: spec.nodes.clone(),
                key: spec.key.clone(),
                edges: spec.edges.clone(),
                source: spec.source.clone(),
                target: spec.target.clone(),
                endpoints_are_keys: spec.endpoints_are_keys,
                native,
            })
        })
        .collect()
}
fn check_leaf(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
    spec: &GraphSpec,
    collection: &str,
    field: &str,
) -> Result<(), Error> {
    if !field_path(field)
        || !compiler
            .graph_route(schema, &spec.owner, &[collection, field], true)?
            .terminal_is_scalar()
    {
        return Err(invalid(field, "scalar graph string leaf required"));
    }
    Ok(())
}
fn compile_native(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
    spec: &GraphSpec,
    native: &GraphNative,
) -> Result<Native, Error> {
    if native.owners.is_empty()
        || native.node_reference == native.identity_reference
        || native.edge_kind == native.edge_reference
    {
        return Err(invalid("graph", "distinct native witnesses required"));
    }
    for field in [
        &native.node_reference,
        &native.identity_reference,
        &native.label_reference,
    ] {
        check_leaf(compiler, schema, spec, &spec.nodes, field)?;
    }
    for field in [&native.edge_kind, &native.edge_reference] {
        check_leaf(compiler, schema, spec, &spec.edges, field)?;
    }
    let mut bases = BTreeSet::new();
    let mut owners = Vec::new();
    for declaration in &native.owners {
        let root = match declaration {
            LinkTargetSpec::Root(root) => root,
            LinkTargetSpec::Options(o) if o.descend.is_empty() => &o.root,
            _ => return Err(invalid("graph", "direct native owner required")),
        };
        if !matches!(root.as_str(), "entity" | "entity.target") || !bases.insert(root) {
            return Err(invalid(root, "distinct native entity owner required"));
        }
        let owner = compiler.graph_route(schema, declaration, &[], false)?;
        if owner.direct_base() != Some(root.as_str()) {
            return Err(invalid(root, "direct native owner required"));
        }
        let identity = compiler.graph_route(schema, declaration, &["id"], true)?;
        let label = compiler.graph_route(schema, declaration, &["name"], true)?;
        if compiler
            .reference
            .fields
            .get(&full(root, "id"))
            .is_none_or(|f| f.kind != "keyword")
            || !identity.exact_owner_leaf(&owner, "id")
            || !label.exact_owner_leaf(&owner, "name")
        {
            return Err(invalid(
                root,
                "exact native identity and label routes required",
            ));
        }
        let mut relations = BTreeMap::new();
        for kind in RELATIONS {
            let field = format!("relationships.{kind}.entity.id");
            if compiler
                .reference
                .fields
                .get(&full(root, &field))
                .is_none_or(|f| f.kind != "keyword" || !f.many)
            {
                return Err(invalid(&field, "native keyword array projection required"));
            }
            let route = compiler.graph_route(schema, declaration, &[&field], true)?;
            if !route.terminal_is_array() || !route.exact_owner_leaf(&owner, &field) {
                return Err(invalid(&field, "exact native relationship route required"));
            }
            relations.insert(kind.into(), route);
        }
        owners.push(NativeOwner {
            owner,
            identity,
            label,
            relations,
        });
    }
    Ok(Native {
        owners,
        node: native.node_reference.clone(),
        identity: native.identity_reference.clone(),
        label: native.label_reference.clone(),
        kind: native.edge_kind.clone(),
        edge: native.edge_reference.clone(),
    })
}
fn text<'a>(node: RawNode<'a>, field: &str) -> Option<&'a str> {
    lookup(node, field).ok().flatten().and_then(RawNode::string)
}
fn local_index(reference: &str, base: &str) -> Option<usize> {
    let index = reference.strip_prefix(base)?.strip_prefix('/')?;
    if index.is_empty()
        || (index.len() > 1 && index.starts_with('0'))
        || !index.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    index.parse().ok()
}
fn local_leaf(selected: &str, base: &str) -> bool {
    selected == base || local_index(selected, base).is_some()
}
fn string_index<'a>(route: &routes::Route, root: RawNode<'a>) -> BTreeMap<String, &'a str> {
    let mut result = BTreeMap::new();
    route.visit(root, &mut Vec::new(), |node, path, _| {
        if let Some(text) = node.string() {
            result.insert(path.into(), text);
        }
    });
    result
}
impl NativeOwner {
    fn view<'a>(&self, root: RawNode<'a>) -> OwnerView<'a> {
        let mut owners = BTreeSet::new();
        self.owner.visit(root, &mut Vec::new(), |_, path, _| {
            owners.insert(path.into());
        });
        OwnerView {
            owners,
            identities: string_index(&self.identity, root),
            labels: string_index(&self.label, root),
            relations: self
                .relations
                .iter()
                .map(|(kind, route)| (kind.clone(), string_index(route, root)))
                .collect(),
        }
    }
}
impl Native {
    fn identity<'a, 'v>(
        &self,
        node: RawNode<'a>,
        views: &'v [OwnerView<'a>],
    ) -> Option<(&'v OwnerView<'a>, &'a str, &'a str)> {
        let reference = text(node, &self.node)?;
        let identity = text(node, &self.identity)?;
        let view = views.iter().find(|v| v.owners.contains(reference))?;
        if !local_leaf(identity, &format!("{reference}/id")) {
            return None;
        }
        Some((view, reference, *view.identities.get(identity)?))
    }
    fn node_valid(&self, node: RawNode<'_>, views: &[OwnerView<'_>]) -> bool {
        let identity = self.identity(node, views);
        if (lookup(node, &self.node).ok().flatten().is_some()
            || lookup(node, &self.identity).ok().flatten().is_some())
            && identity.is_none()
        {
            return false;
        }
        if let Some(label) = lookup(node, &self.label).ok().flatten() {
            let Some((view, path, _)) = identity else {
                return false;
            };
            return label.string().is_some_and(|selected| {
                view.labels.contains_key(selected) && local_leaf(selected, &format!("{path}/name"))
            });
        }
        true
    }
    fn edge_valid(
        &self,
        edge: RawNode<'_>,
        source: RawNode<'_>,
        target: RawNode<'_>,
        views: &[OwnerView<'_>],
    ) -> bool {
        if lookup(edge, &self.kind).ok().flatten().is_none()
            && lookup(edge, &self.edge).ok().flatten().is_none()
        {
            return true;
        }
        let Some(kind) = text(edge, &self.kind) else {
            return false;
        };
        let Some(selected) = text(edge, &self.edge) else {
            return false;
        };
        let Some((view, owner, _)) = self.identity(source, views) else {
            return false;
        };
        let Some((_, _, target_id)) = self.identity(target, views) else {
            return false;
        };
        local_leaf(selected, &format!("{owner}/relationships/{kind}/entity/id"))
            && view
                .relations
                .get(kind)
                .and_then(|r| r.get(selected))
                .is_some_and(|value| *value == target_id)
    }
}
impl Graph {
    pub(super) fn validate(&self, root: RawNode<'_>, out: &mut Vec<Diagnostic>) {
        let views = self
            .native
            .as_ref()
            .map(|n| n.owners.iter().map(|o| o.view(root)).collect::<Vec<_>>())
            .unwrap_or_default();
        self.owner.visit(root, out, |owner, prefix, out| {
            let nodes_path = pointer(prefix, &self.nodes);
            let Some(nodes) = lookup(owner, &self.nodes)
                .ok()
                .flatten()
                .filter(|n| n.items().is_some())
            else {
                self.issue(out, &nodes_path, "nodes array required");
                return;
            };
            let mut keys = BTreeSet::new();
            if let Some(items) = nodes.items() {
                for (index, node) in items.enumerate() {
                    let path = format!("{nodes_path}/{index}");
                    if text(node, &self.key).is_none_or(|key| !keys.insert(key)) {
                        self.issue(
                            out,
                            &pointer(&path, &self.key),
                            "missing or duplicate graph key",
                        );
                    }
                    if self
                        .native
                        .as_ref()
                        .is_some_and(|n| !n.node_valid(node, &views))
                    {
                        self.issue(out, &path, "native identity or label is outside its owner");
                    }
                }
            }
            let edges_path = pointer(prefix, &self.edges);
            let edges = match lookup(owner, &self.edges) {
                Ok(None) => return,
                Ok(Some(edges)) => edges,
                Err(()) => {
                    self.issue(out, &edges_path, "edges parent must be an object");
                    return;
                }
            };
            let Some(edges) = edges.items() else {
                self.issue(out, &edges_path, "edges must be an array");
                return;
            };
            for (index, edge) in edges.enumerate() {
                let path = format!("{edges_path}/{index}");
                if self.endpoints_are_keys {
                    if [&self.source, &self.target]
                        .into_iter()
                        .any(|field| text(edge, field).is_none_or(|key| !keys.contains(key)))
                    {
                        self.issue(out, &path, "edge endpoint is outside this graph");
                    }
                    continue;
                }
                let source = text(edge, &self.source)
                    .and_then(|p| local_index(p, &nodes_path))
                    .and_then(|i| nodes.at(i));
                let target = text(edge, &self.target)
                    .and_then(|p| local_index(p, &nodes_path))
                    .and_then(|i| nodes.at(i));
                let (Some(source), Some(target)) = (source, target) else {
                    self.issue(out, &path, "edge endpoint is outside this graph");
                    continue;
                };
                if self
                    .native
                    .as_ref()
                    .is_some_and(|n| !n.edge_valid(edge, source, target, &views))
                {
                    self.issue(out, &path, "native relationship witness mismatch");
                }
            }
        });
    }
    fn issue(&self, out: &mut Vec<Diagnostic>, path: &str, message: &str) {
        diagnostic(out, "graph", path, &format!("{}: {message}", self.name));
    }
}
