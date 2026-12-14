//! Per-owner environment separator ordinals, without cross-occurrence joins.
use super::*;
use crate::model::relations::LinkTargetSpec;

#[derive(Serialize)]
pub(super) struct Binding {
    name: String,
    owner: routes::Route,
    values: String,
    counts: String,
}
pub(super) fn compile(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
) -> Result<Vec<Binding>, Error> {
    schema.record_environment_bindings.iter().map(|(name, spec)| {
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(invalid(name, "environment binding needs a nonempty name without controls"));
        }
        let owner = compiler.source_owner_route(schema, &spec.owner, &[&spec.values, &spec.counts])?;
        let (root, descent) = match &spec.owner {
            LinkTargetSpec::Root(root) => (root.as_str(), &[][..]),
            LinkTargetSpec::Options(options) => (options.root.as_str(), options.descend.as_slice()),
        };
        let bodies = schema.fields.get(root).into_iter().chain(schema.variant.iter().flat_map(|v| v.cases.values().chain(v.untagged.iter())).filter_map(|case| case.fields.get(root)));
        let mut checked = false;
        for mut body in bodies {
            let mut absolute = root.to_owned();
            let mut declared = true;
            for step in descent {
                let Some(child) = body.fields.get(&step.field) else { declared = false; break; };
                body = child;
                absolute = full(&absolute, &step.field);
            }
            if !declared || (!body.fields.contains_key(&spec.values) && !body.fields.contains_key(&spec.counts)) { continue; }
            for (field, expected) in [(&spec.values, "keyword"), (&spec.counts, "long")] {
                let path = full(&absolute, field);
                let rule = body.fields.get(field).ok_or_else(|| invalid(field, "missing common owner leaf"))?;
                let kind = compiler.reference.fields.get(&path).map(|f| f.kind.as_str()).or_else(|| compiler.extensions.get(&path).map(|f| f.kind.as_str()));
                if kind != Some(expected) || rule.cardinality != Cardinality::Array || !rule.fields.is_empty() || rule.variant.is_some() || rule.raw_type.is_some() || rule.keyword_tuple.is_some() {
                    return Err(invalid(field, "environment companion needs an explicit primitive array of the expected type"));
                }
            }
            checked = true;
        }
        if !checked { return Err(invalid(name, "explicit common owner fields required")); }
        Ok(Binding { name: name.clone(), owner, values: spec.values.clone(), counts: spec.counts.clone() })
    }).collect()
}
impl Binding {
    pub(super) fn admits_projection(
        &self,
        name: &str,
        owner: &str,
        values: &str,
        separators: &str,
    ) -> Option<bool> {
        (self.name == name).then(|| {
            self.owner.matches_unconditional_owner(owner)
                && self.values == values
                && self.counts == separators
        })
    }

    pub(super) fn validate(&self, root: RawNode<'_>, out: &mut Vec<Diagnostic>) {
        self.owner.visit(root, out, |owner, prefix, out| {
            let counts = match lookup(owner, &self.counts) {
                Ok(None) => return,
                Ok(Some(counts)) => counts,
                Err(()) => {
                    self.issue(
                        out,
                        &pointer(prefix, &self.counts),
                        "count parent must be an object",
                    );
                    return;
                }
            };
            let path = pointer(prefix, &self.counts);
            let Some(counts) = counts.items() else {
                self.issue(out, &path, "counts must be an array");
                return;
            };
            let values = lookup(owner, &self.values)
                .ok()
                .flatten()
                .and_then(RawNode::items);
            let Some(values) = values else {
                self.issue(
                    out,
                    &pointer(prefix, &self.values),
                    "values array required when counts are present",
                );
                return;
            };
            // Keep both iterators aligned; no allocation and no lookup by untrusted ordinal.
            let mut values = values;
            for (index, count) in counts.enumerate() {
                let valid = values
                    .next()
                    .and_then(RawNode::string)
                    .zip(count.number().and_then(|n| n.as_u64()))
                    .is_some_and(|(text, ordinal)| {
                        ordinal < text.bytes().filter(|b| *b == b'=').count() as u64
                    });
                if !valid {
                    self.issue(
                        out,
                        &format!("{path}/{index}"),
                        "missing value or invalid separator ordinal",
                    );
                }
            }
            if values.next().is_some() {
                self.issue(out, &path, "values and counts must have equal lengths");
            }
        });
    }
    fn issue(&self, out: &mut Vec<Diagnostic>, path: &str, message: &str) {
        diagnostic(
            out,
            "environment_binding",
            path,
            &format!("{}: {message}", self.name),
        );
    }
}
