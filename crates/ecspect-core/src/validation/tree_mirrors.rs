//! Typed local forest projections, ported from the historical contract.
//! Native field declarations prove shape; runtime equality uses borrowed raw nodes.
use super::*;
use crate::model::{fields::VariantCase, relations::TreeMirror};
#[derive(PartialEq, Serialize)]
pub(super) struct Mirror {
    pub(super) field: String,
    pub(super) fields: Vec<String>,
    pub(super) first: bool,
    pub(super) unless: Option<String>,
    pub(super) on_target: bool,
    pub(super) array_values: bool,
}
fn local_path(prefix: &str, path: &str) -> Result<String, Error> {
    reference_ownership::field_pointer(path)?;
    Ok(full(prefix, path))
}
fn known_kind<'a>(compiler: &'a SchemaCompiler, path: &str) -> Option<&'a str> {
    compiler
        .reference
        .fields
        .get(path)
        .map(|f| f.kind.as_str())
        .or_else(|| compiler.extensions.get(path).map(|f| f.kind.as_str()))
}
fn forbidden(branch: &[&VariantCase], path: &str) -> bool {
    branch.iter().any(|case| {
        case.forbidden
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
        return Err(invalid(
            path,
            "champ interdit dans une branche sélectionnée",
        ));
    }
    let mut field = pool.fields.get(path);
    for case in branch {
        if let Some(value) = case.fields.get(path) {
            if field.is_some() {
                return Err(invalid(
                    path,
                    "déclaration ambiguë entre corps et variantes",
                ));
            }
            field = Some(value);
        }
    }
    field.ok_or_else(|| invalid(path, "champ local non déclaré"))
}
fn branches(rule: &FieldRule) -> Result<Vec<Vec<&VariantCase>>, Error> {
    let Some(variant) = &rule.variant else {
        return Ok(vec![Vec::new()]);
    };
    let mut result = Vec::new();
    for case in variant
        .cases
        .values()
        .map(Some)
        .chain((!variant.required).then_some(variant.untagged.as_ref()))
    {
        result.extend(routes::layers(case)?);
    }
    if result.len() > 4096 {
        return Err(invalid(
            "mirror",
            "projection branch budget exceeded (4096)",
        ));
    }
    Ok(result)
}

fn primitive_kind(
    compiler: &SchemaCompiler,
    prefix: &str,
    body: &FieldRule,
    branch: &[&VariantCase],
    leaf: &str,
    target: bool,
) -> Result<String, Error> {
    let absolute = local_path(prefix, leaf)?;
    if !target && forbidden(branch, leaf) {
        return Err(invalid(&absolute, "feuille de projection interdite"));
    }
    // Multiple scalar declarations are intersections, as in identity-layout variants.
    let fields: Vec<_> = body
        .fields
        .get(leaf)
        .into_iter()
        .chain(branch.iter().filter_map(|c| c.fields.get(leaf)))
        .collect();
    if fields.is_empty()
        || fields
            .iter()
            .any(|r| !r.fields.is_empty() || r.variant.is_some() || r.raw_type.is_some())
    {
        return Err(invalid(
            &absolute,
            "feuille primitive de projection explicitement déclarée requise",
        ));
    }
    let kind = known_kind(compiler, &absolute)
        .ok_or_else(|| invalid(&absolute, "type de projection inconnu"))?;
    if kind != "geo_point"
        && Domain::from_kind(kind).is_none_or(|d| d.is_object() || kind == "json")
    {
        return Err(invalid(&absolute, "primitive projection type required"));
    }
    Ok(kind.to_owned())
}
// Whole-object equality preserves native object/ID arrays without projecting
// through an array using a JSON pointer that would resolve to absence.
#[derive(PartialEq)]
enum ProjectionKind {
    Primitive(String),
    Object(BTreeMap<String, ProjectionKind>),
    VariantObject {
        selector: String,
        required: bool,
        cases: BTreeMap<String, ProjectionBranches>,
        untagged: Option<ProjectionBranches>,
    },
}
type ProjectionBranches = Vec<BTreeMap<String, ProjectionKind>>;
fn projection_forbidden(branch: &[&VariantCase], path: &str) -> bool {
    forbidden(branch, path)
        || branch.iter().any(|case| {
            case.forbidden
                .iter()
                .any(|p| p.starts_with(&format!("{path}.")))
        })
}
fn projection_paths_overlap(left: &str, right: &str) -> bool {
    left == right
        || left.starts_with(&format!("{right}."))
        || right.starts_with(&format!("{left}."))
}
fn projection_has_overlay(body: &FieldRule, branch: &[&VariantCase], path: &str) -> bool {
    body.fields
        .keys()
        .chain(branch.iter().flat_map(|case| case.fields.keys()))
        .any(|other| other != path && projection_paths_overlap(other, path))
}
fn projection_kind(
    compiler: &SchemaCompiler,
    prefix: &str,
    body: &FieldRule,
    branch: &[&VariantCase],
    path: &str,
    target: bool,
) -> Result<ProjectionKind, Error> {
    let fields: Vec<_> = body
        .fields
        .get(path)
        .into_iter()
        .chain(branch.iter().filter_map(|c| c.fields.get(path)))
        .collect();
    if fields
        .iter()
        .all(|r| r.fields.is_empty() && r.variant.is_none())
    {
        return primitive_kind(compiler, prefix, body, branch, path, target)
            .map(ProjectionKind::Primitive);
    }
    let absolute = local_path(prefix, path)?;
    let [field] = fields.as_slice() else {
        return Err(invalid(&absolute, "projection objet ambiguë"));
    };
    // Explicit bodies prove which native types are compared. Conditional
    // bodies additionally retain the selector and each reachable branch proof;
    // raw JSON or dotted overlays cannot bypass this typed projection.
    if field.raw_type.is_some()
        || !field.value_variants.is_empty()
        || projection_has_overlay(body, branch, path)
        || (!target && projection_forbidden(branch, path))
    {
        return Err(invalid(
            &absolute,
            "projection objet explicite sans superposition ni interdiction requise",
        ));
    }
    if let Some(variant) = &field.variant {
        let project = |case: Option<&VariantCase>| -> Result<ProjectionBranches, Error> {
            routes::layers(case)?
                .into_iter()
                .map(|branch| projection_children(compiler, &absolute, field, &branch, target))
                .collect()
        };
        return Ok(ProjectionKind::VariantObject {
            selector: variant.field.clone(),
            required: variant.required,
            cases: variant
                .cases
                .iter()
                .map(|(name, case)| Ok((name.clone(), project(Some(case))?)))
                .collect::<Result<_, Error>>()?,
            untagged: if variant.required {
                None
            } else {
                Some(project(variant.untagged.as_ref())?)
            },
        });
    }
    Ok(ProjectionKind::Object(projection_children(
        compiler,
        &absolute,
        field,
        &[],
        target,
    )?))
}
fn projection_children(
    compiler: &SchemaCompiler,
    prefix: &str,
    field: &FieldRule,
    branch: &[&VariantCase],
    target: bool,
) -> Result<BTreeMap<String, ProjectionKind>, Error> {
    let names: BTreeSet<_> = field
        .fields
        .keys()
        .chain(branch.iter().flat_map(|case| case.fields.keys()))
        .collect();
    names
        .into_iter()
        .filter(|name| !forbidden(branch, name))
        .map(|name| {
            Ok((
                name.clone(),
                projection_kind(compiler, prefix, field, branch, name, target)?,
            ))
        })
        .collect()
}
pub(super) fn compile(
    compiler: &SchemaCompiler,
    root: &str,
    pool: &FieldRule,
    sources: &[Vec<&VariantCase>],
    targets: &[Vec<&VariantCase>],
    spec: &TreeMirror,
) -> Result<Mirror, Error> {
    let absolute = local_path(root, &spec.field)?;
    let (sources, targets) = if spec.on_target {
        (targets, sources)
    } else {
        (sources, targets)
    };
    for source in sources {
        let snapshot = declared(pool, source, &spec.field)?;
        if !compiler.tree_scalar_snapshot(snapshot, &absolute, &spec.field)? {
            return Err(invalid(
                &absolute,
                "projection locale objet scalaire requise",
            ));
        }
        for leaf in &spec.fields {
            let snapshot_leaf = local_path(&absolute, leaf)?;
            if spec.array_values
                && (!compiler
                    .reference
                    .fields
                    .get(&snapshot_leaf)
                    .is_some_and(|f| f.many)
                    || known_kind(compiler, &snapshot_leaf) != Some("keyword"))
            {
                return Err(invalid(
                    &snapshot_leaf,
                    "projection vers tableau keyword natif normalisé requise",
                ));
            }
            if projection_forbidden(source, &format!("{}.{}", spec.field, leaf)) {
                return Err(invalid(
                    leaf,
                    "feuille de projection interdite par le propriétaire",
                ));
            }
            for snapshot_branch in branches(snapshot)? {
                let source_kind =
                    projection_kind(compiler, &absolute, snapshot, &snapshot_branch, leaf, false)?;
                // A root-level dotted declaration can also extend the snapshot
                // outside its explicit local body, e.g. parent.user.name.
                if !matches!(&source_kind, ProjectionKind::Primitive(_)) {
                    let snapshot_prefix = format!("{}.", spec.field);
                    let projected_path = format!("{}.{}", spec.field, leaf);
                    if pool
                        .fields
                        .keys()
                        .chain(source.iter().flat_map(|case| case.fields.keys()))
                        .any(|path| {
                            path.starts_with(&snapshot_prefix)
                                && projection_paths_overlap(path, &projected_path)
                        })
                    {
                        return Err(invalid(
                            &snapshot_leaf,
                            "projection objet sans déclaration pointée superposée requise",
                        ));
                    }
                }
                for target in targets {
                    let target_kind = projection_kind(compiler, root, pool, target, leaf, true)?;
                    if source_kind != target_kind {
                        return Err(invalid(leaf, "types de projection natifs différents"));
                    }
                }
            }
        }
    }
    Ok(Mirror {
        on_target: spec.on_target,
        array_values: spec.array_values,
        first: spec.first,
        unless: spec
            .unless
            .as_ref()
            .map(|p| local_path("", p))
            .transpose()?,
        field: local_path("", &spec.field)?,
        fields: spec
            .fields
            .iter()
            .map(|p| local_path("", p))
            .collect::<Result<_, _>>()?,
    })
}
impl Mirror {
    pub(super) fn check(
        &self,
        owner_path: &str,
        owner: RawNode<'_>,
        target: Option<RawNode<'_>>,
        out: &mut Vec<Diagnostic>,
    ) {
        if self
            .unless
            .as_ref()
            .is_some_and(|field| lookup(owner, field).ok().flatten().is_some())
        {
            return;
        }
        let snapshot = lookup(owner, &self.field).ok().flatten();
        if target.is_none() && snapshot.is_none() {
            return;
        }
        let path = pointer(owner_path, &self.field);
        let Some(snapshot) = snapshot.filter(|n| n.kind() == Kind::Object) else {
            diagnostic(out, "tree_mirror", &path, "local projection object missing");
            return;
        };
        for field in &self.fields {
            let expected = target.and_then(|n| lookup(n, field).ok().flatten());
            let actual = lookup(snapshot, field).ok().flatten();
            let equal = match (expected, actual) {
                (None, None) => true,
                (Some(expected), Some(actual))
                    if self.array_values && expected.kind() != Kind::Array =>
                {
                    actual.items().is_some_and(|mut items| {
                        items.next().is_some_and(|n| equal_values(expected, n))
                            && items.next().is_none()
                    })
                }
                (Some(expected), Some(actual)) => equal_values(expected, actual),
                _ => false,
            };
            if !equal {
                diagnostic(
                    out,
                    "tree_mirror",
                    &pointer(&path, field),
                    "local projection differs in value, order or presence",
                );
            }
        }
    }
}
fn equal_values(left: RawNode<'_>, right: RawNode<'_>) -> bool {
    let mut pending = vec![(left, right)];
    while let Some((left, right)) = pending.pop() {
        if left.kind() != right.kind() {
            return false;
        }
        match left.kind() {
            Kind::Null => {}
            Kind::Bool => {
                if left.boolean() != right.boolean() {
                    return false;
                }
            }
            Kind::String => {
                if left.string() != right.string() {
                    return false;
                }
            }
            Kind::Number => {
                let floating = |token: &str| {
                    token == "-0"
                        || if token.starts_with('-') {
                            token.parse::<i64>().is_err()
                        } else {
                            token.parse::<u64>().is_err()
                        }
                };
                if left.number() != right.number()
                    || left.number_token().map(floating) != right.number_token().map(floating)
                {
                    return false;
                }
            }
            Kind::Array => {
                if left.items().map(Iterator::count) != right.items().map(Iterator::count) {
                    return false;
                }
                if let (Some(a), Some(b)) = (left.items(), right.items()) {
                    pending.extend(a.zip(b));
                }
            }
            Kind::Object => {
                if left.members().map(Iterator::count) != right.members().map(Iterator::count) {
                    return false;
                }
                if let Some(members) = left.members() {
                    for (key, value) in members {
                        let Some(other) = right.get(key) else {
                            return false;
                        };
                        pending.push((value, other));
                    }
                }
            }
        }
    }
    true
}
