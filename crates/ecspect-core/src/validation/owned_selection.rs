//! Finite, disjoint native owner selectors authorize exact target occurrences.
use super::reference_ownership::{field_pointer, resolve, valid_pointer};
use super::*;
use crate::model::relations::{SelectionCase, SelectorMatch};

#[derive(Clone, Serialize)]
pub(super) struct Selection {
    cases: Vec<SelectionCase>,
}
impl Selection {
    pub(super) fn compile(
        compiler: &SchemaCompiler,
        schema: &FieldSchema,
        routes: &[&routes::Route],
        cases: &[SelectionCase],
        forbidden: &[Vec<String>],
    ) -> Result<Self, Error> {
        if !valid_cases(cases)
            || routes.iter().any(|r| {
                !r.is_string_or_number()
                    || (r.is_number() && cases.iter().any(|c| c.selection.is_some()))
            })
        {
            return Err(invalid(
                "selection",
                "finite disjoint string/number cases required; untagged applies to strings only",
            ));
        }
        let mut covered = vec![false; routes.len()];
        for case in cases {
            let target = field_pointer(&case.target_field)?;
            let mut applies = false;
            for (i, route) in routes.iter().enumerate() {
                let absolute = route.static_path();
                let Some(owner) = absolute.strip_suffix(&target).filter(|p| !p.is_empty()) else {
                    continue;
                };
                applies = true;
                covered[i] = true;
                let owner = owner
                    .split('/')
                    .skip(1)
                    .map(|p| p.replace("~1", "/").replace("~0", "~"))
                    .collect::<Vec<_>>()
                    .join(".");
                for (selector, values) in &case.selectors {
                    let absolute = full(&owner, selector);
                    if forbidden.get(i).is_some_and(|paths| {
                        paths
                            .iter()
                            .any(|p| absolute == *p || absolute.starts_with(&format!("{p}.")))
                    }) {
                        return Err(invalid(
                            selector,
                            "selector forbidden by selected target route",
                        ));
                    }
                    let mut found = Vec::new();
                    common_rules(&schema.fields, "", &absolute, &owner, &[], &mut found)?;
                    let [rule] = found.as_slice() else {
                        return Err(invalid(
                            selector,
                            "one common unambiguous selector declaration required",
                        ));
                    };
                    let kind = compiler
                        .reference
                        .fields
                        .get(&absolute)
                        .map(|f| f.kind.as_str())
                        .or_else(|| compiler.extensions.get(&absolute).map(|f| f.kind.as_str()));
                    if !matches!(kind, Some("keyword" | "constant_keyword"))
                        || rule.cardinality != Cardinality::Scalar
                        || rule.lexical.is_some()
                        || rule.keyword_tuple.is_some()
                        || rule.raw_type.is_some()
                        || rule.dictionary_values.is_some()
                        || rule.flattened_value.is_some()
                        || rule.variant.is_some()
                        || !rule.value_variants.is_empty()
                        || !rule.fields.is_empty()
                    {
                        return Err(invalid(selector, "common scalar keyword selector required"));
                    }
                    if let SelectorMatch::Values(values) = values {
                        let allowed = compiler
                            .reference
                            .fields
                            .get(&absolute)
                            .map(|f| &f.values)
                            .or_else(|| {
                                compiler
                                    .extensions
                                    .get(&absolute)
                                    .map(|f| &f.allowed_values)
                            });
                        if values.iter().any(|v| {
                            allowed.is_some_and(|a| !a.is_empty() && !a.contains(v))
                                || (!rule.allowed_values.is_empty()
                                    && !rule.allowed_values.iter().any(|a| a.as_str() == Some(v)))
                                || rule
                                    .min_length
                                    .is_some_and(|n| (v.chars().count() as u64) < n)
                                || rule
                                    .max_length
                                    .is_some_and(|n| (v.chars().count() as u64) > n)
                        }) {
                            return Err(invalid(
                                selector,
                                "selector values outside declared domain",
                            ));
                        }
                    }
                }
            }
            if !applies {
                return Err(invalid(
                    &case.target_field,
                    "selection case has no matching target route",
                ));
            }
        }
        if covered.contains(&false) {
            return Err(invalid(
                "selection",
                "every target route needs a selection case",
            ));
        }
        Ok(Self {
            cases: cases.to_vec(),
        })
    }
    pub(super) fn contains(&self, root: RawNode<'_>, owner: &str, target: &str) -> bool {
        if !valid_pointer(owner) {
            return false;
        }
        let Some(object) = resolve(root, owner).filter(|n| n.kind() == Kind::Object) else {
            return false;
        };
        let mut matching = self.cases.iter().filter(|case| {
            case.selectors.iter().all(
                |(field, selector)| match (lookup(object, field), selector) {
                    (Ok(None), SelectorMatch::Absent(_)) => true,
                    (Ok(Some(node)), SelectorMatch::Values(values)) => {
                        node.string().is_some_and(|v| values.iter().any(|s| s == v))
                    }
                    _ => false,
                },
            )
        });
        let Some(case) = matching.next() else {
            return false;
        };
        if matching.next().is_some() {
            return false;
        }
        let selected = format!("{owner}{}", pointer("", &case.target_field));
        if case.selection.is_some() {
            return resolve(root, target).is_some_and(|n| n.string().is_some())
                && (target == selected
                    || target
                        .strip_prefix(&selected)
                        .and_then(|p| p.strip_prefix('/'))
                        .and_then(reference_ownership::array_index)
                        .is_some_and(|i| {
                            resolve(root, &selected).and_then(|n| n.at(i)).is_some()
                        }));
        }
        let path = case
            .index
            .map_or(selected.clone(), |i| format!("{selected}/{i}"));
        target == path
            && resolve(root, &path).is_some_and(|n| n.string().is_some() || n.number().is_some())
    }
}
fn valid_cases(cases: &[SelectionCase]) -> bool {
    let discriminators: BTreeSet<_> = cases
        .iter()
        .filter(|c| c.selection.is_none())
        .flat_map(|c| {
            c.selectors
                .iter()
                .filter_map(|(p, v)| matches!(v, SelectorMatch::Values(_)).then_some(p))
        })
        .collect();
    !cases.is_empty()
        && cases.iter().all(|case| {
            field_pointer(&case.target_field).is_ok()
                && !case.selectors.is_empty()
                && case.selectors.iter().all(|(field, selector)| {
                    field_pointer(field).is_ok()
                        && match selector {
                            SelectorMatch::Values(values) => {
                                !values.is_empty()
                                    && values.iter().collect::<BTreeSet<_>>().len() == values.len()
                            }
                            SelectorMatch::Absent(a) => a.absent,
                        }
                })
                && (case.selection.is_none()
                    || (!discriminators.is_empty()
                        && case.index.is_none()
                        && case.selectors.keys().collect::<BTreeSet<_>>() == discriminators
                        && case
                            .selectors
                            .values()
                            .all(|v| matches!(v, SelectorMatch::Absent(_)))))
                && (case.index.is_none()
                    || case
                        .selectors
                        .values()
                        .any(|v| matches!(v, SelectorMatch::Values(_))))
        })
        && cases.iter().enumerate().all(|(i, a)| {
            cases[i + 1..].iter().all(|b| {
                a.selectors.iter().any(|(key, values)| {
                    b.selectors
                        .get(key)
                        .is_some_and(|other| match (values, other) {
                            (SelectorMatch::Values(a), SelectorMatch::Values(b)) => {
                                !a.iter().any(|v| b.contains(v))
                            }
                            (SelectorMatch::Absent(_), SelectorMatch::Absent(_)) => false,
                            _ => true,
                        })
                })
            })
        })
}
fn common_rules<'a>(
    fields: &'a BTreeMap<String, FieldRule>,
    prefix: &str,
    path: &str,
    owner: &str,
    forbidden: &[String],
    found: &mut Vec<&'a FieldRule>,
) -> Result<(), Error> {
    if forbidden.iter().any(|p| {
        let p = full(prefix, p);
        path == p || path.starts_with(&format!("{p}."))
    }) {
        return Err(invalid(path, "selector forbidden under owner"));
    }
    for (name, rule) in fields {
        let absolute = full(prefix, name);
        if absolute == path {
            found.push(rule);
        } else if path.starts_with(&format!("{absolute}.")) {
            if absolute.starts_with(&format!("{owner}."))
                && (rule.cardinality != Cardinality::Scalar
                    || rule.raw_type.is_some()
                    || rule.dictionary_values.is_some())
            {
                return Err(invalid(
                    path,
                    "selector ancestors must be common scalar objects",
                ));
            }
            common_rules(&rule.fields, &absolute, path, owner, &rule.forbidden, found)?;
        }
    }
    Ok(())
}
