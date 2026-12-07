//! Typed link collections. Identity is the selected pointer, never a field value.
use super::*;
mod index;
use crate::model::{
    fields::LexicalPattern,
    relations::{LinkTargetSpec, TargetPredicates, ValueLexical, ValueType},
};
pub use index::{NativeLinkedRecord, NativeRecordLinkGroups, NativeRecordLinkIndex};
use std::sync::Arc;
#[derive(Serialize)]
pub(super) struct Collection {
    path: String,
    endpoints: BTreeMap<String, Endpoint>,
}
#[derive(Serialize)]
struct Endpoint {
    routes: Vec<Target>,
    many: bool,
    unique: bool,
    within: Option<String>,
}
#[derive(Serialize)]
struct Target {
    route: routes::Route,
    predicate: Option<Predicate>,
}
#[derive(Serialize)]
pub(super) struct Predicate {
    values: Option<BTreeSet<String>>,
    lexical: Option<Matcher>,
    forbidden: Vec<String>,
    numeric: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Matcher {
    Shared(#[serde(serialize_with = "serialize_rule")] Arc<lexical::Rule>),
    Email(#[serde(serialize_with = "serialize_rule")] Arc<lexical::Rule>),
    Mac,
    Ipv6,
    Hash,
}
fn options(
    spec: &LinkTargetSpec,
) -> (
    Option<ValueType>,
    bool,
    Option<&str>,
    Option<&TargetPredicates>,
) {
    match spec {
        LinkTargetSpec::Root(_) => (None, false, None, None),
        LinkTargetSpec::Options(o) => (
            o.value_type,
            o.unique,
            o.within.as_deref(),
            o.predicates.as_ref(),
        ),
    }
}
fn root(spec: &LinkTargetSpec) -> &str {
    match spec {
        LinkTargetSpec::Root(r) => r,
        LinkTargetSpec::Options(o) => &o.root,
    }
}
pub(super) fn compile_predicate(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
    spec: &LinkTargetSpec,
) -> Result<Option<Predicate>, Error> {
    let (kind, _, _, Some(p)) = options(spec) else {
        return Ok(None);
    };
    if p.numeric.is_some() && kind != Some(ValueType::Number) {
        return Err(invalid(
            root(spec),
            "numeric predicate requires a numeric target",
        ));
    }
    let mut values = None;
    let mut lexical = None;
    let mut forbidden = Vec::new();
    match kind {
        Some(ValueType::Number) => {
            if p.numeric.is_none()
                || p.allowed_values.is_some()
                || p.lexical.is_some()
                || p.forbidden_fields.is_some()
            {
                return Err(invalid(root(spec), "numeric predicate cannot mix domains"));
            }
        }
        Some(ValueType::String) => {
            if p.forbidden_fields.is_some() || (p.allowed_values.is_none() && p.lexical.is_none()) {
                return Err(invalid(root(spec), "nonempty string predicate required"));
            }
            if let Some(allowed) = &p.allowed_values {
                let set: BTreeSet<_> = allowed.iter().cloned().collect();
                if set.is_empty() || set.len() != allowed.len() {
                    return Err(invalid(
                        root(spec),
                        "distinct nonempty predicate vocabulary required",
                    ));
                }
                values = Some(set);
            }
            lexical = p
                .lexical
                .map(|kind| -> Result<Matcher, Error> {
                    Ok(match kind {
                        ValueLexical::Uuid => {
                            Matcher::Shared(compiler.lexical.get(&LexicalPattern::Uuid)?)
                        }
                        ValueLexical::IntegerDecimal => {
                            Matcher::Shared(compiler.lexical.get(&LexicalPattern::IntegerDecimal)?)
                        }
                        ValueLexical::LongDecimal => {
                            Matcher::Shared(compiler.lexical.get(&LexicalPattern::LongDecimal)?)
                        }
                        ValueLexical::OcsfEmail => {
                            Matcher::Email(compiler.lexical.get(&LexicalPattern::OcsfEmail)?)
                        }
                        ValueLexical::CanonicalMac48 => Matcher::Mac,
                        ValueLexical::Ipv6Address => Matcher::Ipv6,
                        ValueLexical::AlgorithmPrefixedHash => Matcher::Hash,
                    })
                })
                .transpose()?;
        }
        None => {
            if p.allowed_values.is_some() || p.lexical.is_some() {
                return Err(invalid(
                    root(spec),
                    "object predicate requires forbidden fields only",
                ));
            }
            let fields = p
                .forbidden_fields
                .as_ref()
                .ok_or_else(|| invalid(root(spec), "nonempty object predicate required"))?;
            if fields.is_empty()
                || fields.iter().collect::<BTreeSet<_>>().len() != fields.len()
                || fields.iter().any(|field| {
                    field.split('.').any(str::is_empty)
                        || fields
                            .iter()
                            .any(|other| other != field && field.starts_with(&format!("{other}.")))
                })
            {
                return Err(invalid(
                    root(spec),
                    "distinct nonoverlapping predicate leaves required",
                ));
            }
            compiler.forbidden_target_fields(schema, spec, fields)?;
            forbidden = fields.clone();
        }
        _ => return Err(invalid(root(spec), "unsupported link predicate type")),
    }
    Ok(Some(Predicate {
        values,
        lexical,
        forbidden,
        numeric: p.numeric.is_some(),
    }))
}
fn target(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
    path: &str,
    spec: &LinkTargetSpec,
) -> Result<Target, Error> {
    if root(spec) == path {
        return Err(invalid(path, "target must differ from link collection"));
    }
    if matches!(spec,LinkTargetSpec::Options(o) if o.dictionary.is_some()) {
        return Err(invalid(path, "dictionary targets are inline-only"));
    }
    let (kind, _, _, _) = options(spec);
    if kind.is_some_and(|k| k != ValueType::String) {
        return Err(invalid(path, "primitive target type is inline-only"));
    }
    Ok(Target {
        route: compiler.table_route(schema, spec, kind.is_some())?,
        predicate: compile_predicate(compiler, schema, spec)?,
    })
}
pub(super) fn compile(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
) -> Result<Vec<Collection>, Error> {
    schema.record_links.iter().map(|(path,specs)|{
        let body=schema.fields.get(path).ok_or_else(||invalid(path,"common link collection required"))?;
        if body.cardinality!=Cardinality::Array || body.fields.is_empty() || specs.len()<2 {return Err(invalid(path,"explicit link array with at least two endpoints required"));}
        let mut endpoints=BTreeMap::new();
        for (name,spec) in specs {
            let field=body.fields.get(name).ok_or_else(||invalid(name,"declared link endpoint required"))?;
            if name.contains(['.','/','~']) || !field.required || !matches!(field.cardinality,Cardinality::Scalar|Cardinality::Array) {return Err(invalid(name,"required direct scalar/array reference required"));}
            compiler.table_reference_field(&full(path,name),field)?;
            let many=field.cardinality==Cardinality::Array;let (_,unique,within,_)=options(spec);
            if unique && many {return Err(invalid(name,"uniqueness requires scalar references"));}
            let mut routes=vec![target(compiler,schema,path,spec)?];
            if let LinkTargetSpec::Options(o)=spec && let Some(alternatives)=&o.alternatives {
                if alternatives.is_empty() || within.is_some() {return Err(invalid(name,"nonempty alternatives without within required"));}
                let mut roots=BTreeSet::from([o.root.as_str()]);
                for alternative in alternatives {
                    if alternative.alternatives.is_some() || alternative.dictionary.is_some() || alternative.unique || alternative.within.is_some() || alternative.value_type!=o.value_type || !roots.insert(&alternative.root) {return Err(invalid(name,"distinct alternatives with matching types and no nested controls required"));}
                    // Options are typed source metadata; borrowing their route fields avoids re-decoding.
                    let spec=LinkTargetSpec::Options(crate::model::relations::LinkTargetOptions{root:alternative.root.clone(),variant:alternative.variant.clone(),descend:alternative.descend.clone(),value_type:alternative.value_type,predicates:alternative.predicates.clone(),unique:false,within:None,alternatives:None,dictionary:None});
                    routes.push(target(compiler,schema,path,&spec)?);
                }
            }
            endpoints.insert(name.clone(),Endpoint{routes,many,unique,within:within.map(str::to_owned)});
        }
        for (name,endpoint) in &endpoints {
            if let Some(owner)=&endpoint.within {
                let valid=endpoints.get(owner).is_some_and(|parent|!parent.many && endpoint.routes.len()==1 && parent.routes.len()==1 && endpoint.routes[0].route.is_descendant_of(&parent.routes[0].route));
                if !valid {return Err(invalid(name,"within requires a declared scalar strict ancestor endpoint"));}
            }
        }
        Ok(Collection{path:path.clone(),endpoints})
    }).collect()
}
impl Matcher {
    fn matches(&self, text: &str) -> bool {
        match self {
            Self::Shared(rule) => rule.matches(text),
            Self::Email(rule) => rule.matches(text.strip_suffix('\n').unwrap_or(text)),
            Self::Mac => {
                text.len() == 17
                    && text.bytes().enumerate().all(|(i, b)| {
                        if i % 3 == 2 {
                            b == b'-'
                        } else {
                            b.is_ascii_digit() || (b'A'..=b'F').contains(&b)
                        }
                    })
            }
            Self::Ipv6 => text.parse::<std::net::Ipv6Addr>().is_ok(),
            Self::Hash => text
                .split_once(':')
                .is_some_and(|(a, v)| !a.is_empty() && !v.is_empty()),
        }
    }
}
impl Predicate {
    pub(super) fn matches(&self, node: RawNode<'_>) -> bool {
        (!self.numeric
            || node
                .number()
                .and_then(|n| n.as_u128_magnitude())
                .is_some_and(|n| {
                    let max = ((1_u128 << 24) - 1) << 104;
                    let discarded = (128 - n.leading_zeros()).saturating_sub(24);
                    n <= max && n & ((1_u128 << discarded) - 1) == 0
                }))
            && self
                .values
                .as_ref()
                .is_none_or(|values| node.string().is_some_and(|s| values.contains(s)))
            && self
                .lexical
                .as_ref()
                .is_none_or(|rule| node.string().is_some_and(|s| rule.matches(s)))
            && self
                .forbidden
                .iter()
                .all(|field| lookup(node, field).ok().flatten().is_none())
    }
}
impl Endpoint {
    fn candidates(&self, root: RawNode<'_>) -> BTreeSet<String> {
        let mut result = BTreeSet::new();
        for target in &self.routes {
            target.route.visit(root, &mut Vec::new(), |node, path, _| {
                if target.predicate.as_ref().is_none_or(|p| p.matches(node)) {
                    result.insert(path.into());
                }
            });
        }
        result
    }
}
impl Collection {
    pub(super) fn validate<'a>(&self, root: RawNode<'a>, out: &mut Vec<Diagnostic>) {
        let base = pointer("", &self.path);
        let rows = match lookup(root, &self.path) {
            Ok(None) => return,
            Ok(Some(rows)) => rows,
            Err(()) => {
                diagnostic(
                    out,
                    "link",
                    &base,
                    "link collection parent must be an object",
                );
                return;
            }
        };
        let Some(rows) = rows.items() else {
            diagnostic(out, "link", &base, "link collection must be an array");
            return;
        };
        let candidates: BTreeMap<&str, _> = self
            .endpoints
            .iter()
            .map(|(name, endpoint)| (name.as_str(), endpoint.candidates(root)))
            .collect();
        self.validate_rows(rows, &candidates, &mut |code, path, message| {
            diagnostic(out, code, path, message);
        });
    }
    fn validate_rows<'a>(
        &self,
        rows: impl Iterator<Item = RawNode<'a>>,
        candidates: &BTreeMap<&str, BTreeSet<String>>,
        emit: &mut impl FnMut(&'static str, &str, &str),
    ) {
        let base = pointer("", &self.path);
        let mut unique: BTreeMap<&str, BTreeSet<&'a str>> = BTreeMap::new();
        for (index, row) in rows.enumerate() {
            let row_path = format!("{base}/{index}");
            if row.kind() != Kind::Object {
                emit("link", &row_path, "link row must be an object");
                continue;
            }
            for (name, endpoint) in &self.endpoints {
                let path = pointer(&row_path, name);
                let Some(value) = row.get(name) else {
                    emit("link", &path, "required link endpoint missing");
                    continue;
                };
                let mut check = |value: RawNode<'a>, path: &str| {
                    let reference = value.string();
                    let valid = reference.is_some_and(|reference| {
                        candidates
                            .get(name.as_str())
                            .is_some_and(|set| set.contains(reference))
                            && endpoint.within.as_ref().is_none_or(|owner| {
                                row.get(owner)
                                    .and_then(RawNode::string)
                                    .is_some_and(|parent| {
                                        candidates
                                            .get(owner.as_str())
                                            .is_some_and(|set| set.contains(parent))
                                            && reference
                                                .strip_prefix(parent)
                                                .is_some_and(|rest| rest.starts_with('/'))
                                    })
                            })
                    });
                    if !valid {
                        emit(
                            "link",
                            path,
                            "unresolved reference or outside selected owner",
                        );
                    } else if endpoint.unique
                        && let Some(reference) = reference
                        && !unique.entry(name).or_default().insert(reference)
                    {
                        emit("link", path, "duplicate unique endpoint");
                    }
                };
                if endpoint.many {
                    if let Some(items) = value.items() {
                        for (i, value) in items.enumerate() {
                            check(value, &format!("{path}/{i}"));
                        }
                    } else {
                        emit("link", &path, "endpoint must be an array");
                    }
                } else {
                    check(value, &path);
                }
            }
        }
    }
}

fn serialize_rule<S: serde::Serializer>(
    value: &Arc<lexical::Rule>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    value.as_ref().serialize(serializer)
}
