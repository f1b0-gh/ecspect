//! Inverse native projections retain source occurrences, order and absence.
use super::reference_ownership::{array_index, resolve};
use super::*;
use crate::model::relations::{ReferenceMirror, ReferenceSpec, Within};
#[derive(Serialize)]
pub(super) struct Mirror {
    source_reference: String,
    target_reference: String,
    projection_reference: Option<String>,
    source: Vec<routes::Route>,
    target: Vec<routes::Route>,
    field: String,
    fields: Vec<String>,
}
pub(super) struct Index<'a> {
    source: BTreeMap<String, RawNode<'a>>,
    target: BTreeMap<String, RawNode<'a>>,
}
impl Mirror {
    pub(super) fn compile(
        compiler: &SchemaCompiler,
        schema: &FieldSchema,
        reference: &ReferenceSpec,
        spec: &ReferenceMirror,
    ) -> Result<Self, Error> {
        let depth = match reference.within.as_ref() {
            Some(Within::TargetReference { .. }) => 0,
            Some(Within::TargetAncestorReference { depth, .. }) => *depth,
            _ => return Err(invalid("mirror", "exact inverse ownership required")),
        };
        if reference.target_geo_point.is_some() {
            return Err(invalid(
                "mirror",
                "geographic channel and mirror cannot be combined",
            ));
        }
        compiler.mirror_owner_field(
            schema,
            &reference.source,
            Some(depth),
            &spec.source_reference,
        )?;
        compiler.mirror_owner_field(schema, &reference.target, None, &spec.target_reference)?;
        if let Some(field) = &spec.projection_reference {
            compiler.mirror_owner_field(schema, &reference.target, None, field)?;
        }
        if spec.fields.is_empty()
            || spec.fields.iter().collect::<BTreeSet<_>>().len() != spec.fields.len()
        {
            return Err(invalid(
                "mirror",
                "distinct nonempty native leaves required",
            ));
        }
        let source = compiler.mirror_routes(schema, &spec.source)?;
        let target = compiler.mirror_routes(schema, &spec.target)?;
        for route in &source {
            compiler.mirror_native_fields(schema, route, None, &spec.fields, false)?;
        }
        for route in &target {
            compiler.mirror_native_fields(
                schema,
                route,
                Some(&spec.field),
                &spec.fields,
                spec.projection_reference.is_some(),
            )?;
        }
        Ok(Self {
            source_reference: spec.source_reference.clone(),
            target_reference: spec.target_reference.clone(),
            projection_reference: spec.projection_reference.clone(),
            source,
            target,
            field: spec.field.clone(),
            fields: spec.fields.clone(),
        })
    }
    pub(super) fn index<'a>(&self, root: RawNode<'a>) -> Index<'a> {
        let collect = |routes: &[routes::Route]| {
            let mut values = BTreeMap::new();
            for route in routes {
                route.visit(root, &mut Vec::new(), |node, path, _| {
                    if node.kind() == Kind::Object {
                        values.insert(path.to_owned(), node);
                    }
                });
            }
            values
        };
        Index {
            source: collect(&self.source),
            target: collect(&self.target),
        }
    }
    pub(super) fn check(
        &self,
        root: RawNode<'_>,
        source_row: &str,
        target_row: &str,
        index: &Index<'_>,
        out: &mut Vec<Diagnostic>,
    ) {
        let reference = |row, field: &str| {
            resolve(root, row)
                .and_then(|r| lookup(r, field).ok().flatten())
                .and_then(RawNode::string)
        };
        let source = reference(source_row, &self.source_reference)
            .and_then(|p| index.source.get(p).copied());
        let Some(source) = source else {
            diagnostic(
                out,
                "reference_mirror",
                &pointer(source_row, &self.source_reference),
                "native source occurrence unresolved",
            );
            return;
        };
        let target = reference(target_row, &self.target_reference)
            .and_then(|p| index.target.get(p).map(|node| (p, *node)));
        let Some((target_path, _)) = target else {
            diagnostic(
                out,
                "reference_mirror",
                &pointer(target_row, &self.target_reference),
                "native target occurrence unresolved",
            );
            return;
        };
        let base = pointer(target_path, &self.field);
        let projection = if let Some(field) = &self.projection_reference {
            reference(target_row, field).filter(|path| {
                if *path == base {
                    return resolve(root, path).is_some_and(|n| n.kind() == Kind::Object);
                }
                path.strip_prefix(&base)
                    .and_then(|p| p.strip_prefix('/'))
                    .and_then(array_index)
                    .is_some_and(|i| {
                        resolve(root, &base)
                            .and_then(|n| n.at(i))
                            .is_some_and(|n| n.kind() == Kind::Object)
                    })
            })
        } else {
            Some(base.as_str())
        };
        let Some(path) = projection else {
            diagnostic(
                out,
                "reference_mirror",
                &pointer(
                    target_row,
                    self.projection_reference.as_deref().unwrap_or(""),
                ),
                "exact native projection occurrence unresolved",
            );
            return;
        };
        let Some(snapshot) = resolve(root, path).filter(|n| n.kind() == Kind::Object) else {
            diagnostic(
                out,
                "reference_mirror",
                path,
                "native projection object missing",
            );
            return;
        };
        for field in &self.fields {
            let expected = source.get(field);
            let actual = snapshot.get(field);
            let equal = match (expected, actual) {
                (None, None) => true,
                (Some(expected), Some(actual)) => {
                    if let Some(text) = expected.string() {
                        actual.items().is_some_and(|mut items| {
                            items.next().and_then(RawNode::string) == Some(text)
                                && items.next().is_none()
                        })
                    } else if let (Some(mut a), Some(mut b)) = (expected.items(), actual.items()) {
                        loop {
                            match (a.next(), b.next()) {
                                (None, None) => break true,
                                (Some(a), Some(b))
                                    if a.string().is_some() && a.string() == b.string() => {}
                                _ => break false,
                            }
                        }
                    } else {
                        false
                    }
                }
                _ => false,
            };
            if !equal {
                diagnostic(
                    out,
                    "reference_mirror",
                    &pointer(path, field),
                    "native keyword projection differs in value, order or presence",
                );
            }
        }
    }
}
