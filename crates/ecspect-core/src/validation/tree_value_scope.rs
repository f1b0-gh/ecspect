//! Validate references to the primitive pool belonging to a tree's original root.
use super::*;
use crate::model::relations::{
    LinkDescentSpec, LinkTargetOptions, LinkTargetSpec, LinkVariantSpec, TreeNodes, TreeValueScope,
};

#[derive(Serialize)]
pub(super) struct Scope {
    pool: String,
    pool_pointer: String,
    variants: BTreeMap<String, Vec<Member>>,
}

#[derive(Serialize)]
struct Member {
    path: String,
    array: bool,
}

fn text_route(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
    root: &str,
    variant: Option<LinkVariantSpec>,
    descend: Vec<LinkDescentSpec>,
) -> Result<routes::Route, Error> {
    compiler.source_text_route(
        schema,
        &LinkTargetSpec::Options(LinkTargetOptions {
            root: root.into(),
            variant,
            descend,
            dictionary: None,
            predicates: None,
            value_type: None,
            alternatives: None,
            unique: false,
            within: None,
        }),
    )
}

impl Scope {
    pub(super) fn compile(
        compiler: &SchemaCompiler,
        schema: &FieldSchema,
        nodes: &TreeNodes,
        root: &LinkTargetSpec,
        tags: &BTreeSet<String>,
        spec: &TreeValueScope,
    ) -> Result<Self, Error> {
        let LinkTargetSpec::Options(root) = root else {
            return Err(invalid(
                "value_scope",
                "explicit rooted owner selector required",
            ));
        };
        if root.descend.len() != 1
            || !matches!(root.variant, Some(LinkVariantSpec::Name(_)))
            || !nodes.descend.is_empty()
            || spec.variants.is_empty()
            || spec.variants.len() > 32
        {
            return Err(invalid(
                "value_scope",
                "direct selected root and bounded direct node variants required",
            ));
        }
        let pool_pointer = reference_ownership::field_pointer(&spec.pool)?;
        let pool = text_route(
            compiler,
            schema,
            &root.root,
            root.variant.clone(),
            vec![LinkDescentSpec {
                field: spec.pool.clone(),
                variant: None,
            }],
        )?;
        if pool.text_array() != Some(true) {
            return Err(invalid(&spec.pool, "explicit string array required"));
        }
        let mut variants = BTreeMap::new();
        for (tag, members) in &spec.variants {
            if !tags.contains(tag) || members.is_empty() || members.len() > 32 {
                return Err(invalid(
                    tag,
                    "bounded members of a selected tree variant required",
                ));
            }
            let mut paths = BTreeSet::new();
            let mut compiled = Vec::new();
            for member in members {
                if !(1..=4).contains(&member.len()) {
                    return Err(invalid(tag, "one to four member descents required"));
                }
                let path = member
                    .iter()
                    .map(|step| step.field.as_str())
                    .collect::<Vec<_>>()
                    .join(".");
                reference_ownership::field_pointer(&path)?;
                if !paths.insert(path.clone()) {
                    return Err(invalid(&path, "duplicate root-owned reference"));
                }
                let route = text_route(
                    compiler,
                    schema,
                    &nodes.root,
                    Some(LinkVariantSpec::Name(tag.clone())),
                    member.clone(),
                )?;
                let array = route.text_array().ok_or_else(|| {
                    invalid(&path, "explicit scalar or array string reference required")
                })?;
                compiled.push(Member { path, array });
            }
            variants.insert(tag.clone(), compiled);
        }
        Ok(Self {
            pool: spec.pool.clone(),
            pool_pointer,
            variants,
        })
    }

    pub(super) fn check(
        &self,
        root: RawNode<'_>,
        root_owner: &str,
        node: RawNode<'_>,
        node_path: &str,
        tag: &str,
        out: &mut Vec<Diagnostic>,
    ) {
        let Some(members) = self.variants.get(tag) else {
            return;
        };
        let values = reference_ownership::resolve(root, root_owner)
            .and_then(|owner| lookup(owner, &self.pool).ok().flatten());
        let prefix = format!("{root_owner}{}/", self.pool_pointer);
        let index = |reference: RawNode<'_>| {
            let tail = reference.string()?.strip_prefix(&prefix)?;
            let index = reference_ownership::array_index(tail)?;
            values?.at(index)?.string()?;
            Some(index)
        };
        for member in members {
            let Ok(Some(value)) = lookup(node, &member.path) else {
                continue;
            };
            let valid = if member.array {
                let mut seen = BTreeSet::new();
                value.items().is_some_and(|mut items| {
                    items.all(|value| index(value).is_some_and(|index| seen.insert(index)))
                })
            } else {
                index(value).is_some()
            };
            if !valid {
                diagnostic(
                    out,
                    "tree_value_scope",
                    &pointer(node_path, &member.path),
                    "reference must name a distinct value in the reporting root's pool",
                );
            }
        }
    }
}
