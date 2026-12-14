//! Explicit syntax-only, exact-object or exact-value checks on string occurrences.
use super::*;
use crate::model::relations::JsonTextMode;
use serde::{Deserialize, de::IgnoredAny};

#[derive(Serialize)]
pub(super) struct Source {
    name: String,
    route: routes::Route,
    #[serde(serialize_with = "serialize_mode")]
    mode: JsonTextMode,
}
pub(super) fn compile(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
) -> Result<Vec<Source>, Error> {
    schema
        .record_json_text
        .iter()
        .map(|(name, spec)| {
            if name.is_empty() || name.chars().any(char::is_control) {
                return Err(invalid(
                    name,
                    "JSON text source needs a nonempty name without controls",
                ));
            }
            Ok(Source {
                name: name.clone(),
                route: compiler.source_text_route(schema, &spec.source)?,
                mode: spec.mode,
            })
        })
        .collect()
}
impl Source {
    pub(super) fn covers_exact_json_value(&self, path: &str) -> bool {
        matches!(self.mode, JsonTextMode::ValueExact)
            && self.route.is_unconditional_string_occurrence(path)
    }

    pub(super) fn covers_exact_owner_json_value(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
    ) -> bool {
        matches!(self.mode, JsonTextMode::ValueExact)
            && self.route.matches_owner_text(owner, member, selectors)
    }

    pub(super) fn covers_exact_owner_subtree_json_value(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
    ) -> bool {
        matches!(self.mode, JsonTextMode::ValueExact)
            && self
                .route
                .matches_owner_subtree_text(owner, member, selectors)
    }

    pub(super) fn covers_exact_json_object(&self, path: &str) -> bool {
        matches!(self.mode, JsonTextMode::ObjectExact)
            && self.route.is_unconditional_scalar_string(path)
    }

    pub(super) fn validate(&self, root: RawNode<'_>, out: &mut Vec<Diagnostic>) {
        self.route.visit(root, out, |node, path, out| {
            let valid = node.string().is_some_and(|text| match self.mode {
                JsonTextMode::Syntax => {
                    let mut reader = serde_json::Deserializer::from_str(text);
                    IgnoredAny::deserialize(&mut reader).is_ok() && reader.end().is_ok()
                }
                JsonTextMode::ObjectExact => RawDocument::parse(text.as_bytes())
                    .is_ok_and(|document| document.root().kind() == Kind::Object),
                JsonTextMode::ValueExact => RawDocument::parse(text.as_bytes()).is_ok(),
            });
            if !valid {
                diagnostic(
                    out,
                    "json_text",
                    path,
                    &format!("invalid encoded JSON in {}", self.name),
                );
            }
        });
    }
}

fn serialize_mode<S: serde::Serializer>(
    mode: &JsonTextMode,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(match mode {
        JsonTextMode::Syntax => "syntax",
        JsonTextMode::ObjectExact => "object_exact",
        JsonTextMode::ValueExact => "value_exact",
    })
}

impl Source {
    /// Admit the projected JSON shape at the exact applicable leaf.
    pub(super) fn admits_owner_json_value(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
        object_only: bool,
    ) -> Option<bool> {
        self.route
            .matches_owner_text(owner, member, selectors)
            .then_some(match self.mode {
                JsonTextMode::Syntax | JsonTextMode::ValueExact => true,
                JsonTextMode::ObjectExact => object_only,
            })
    }
}

#[cfg(test)]
mod scoped_json_admission_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn native_json_text_requires_the_exact_leaf_scope_and_value_mode() -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        for (mode, admitted) in [
            ("syntax", true),
            ("value_exact", true),
            ("object_exact", false),
        ] {
            let schema: FieldSchema = serde_json::from_value(json!({
                "format_version":1,
                "fields":{"rule":{"cardinality":"scalar_or_array",
                    "fields":{"category":{"cardinality":"scalar"}},
                    "variant":{"field":"category","cases":{
                        "payload":{"fields":{"version":{"cardinality":"scalar"}}},
                        "other":{"fields":{"version":{"cardinality":"scalar"}}}
                    }}}},
                "record_json_text":{"payload":{"source":{"root":"rule","variant":"payload",
                    "descend":[{"field":"version"}]},"mode":mode}}
            }))?;
            let bindings = compile(&compiler, &schema)?;
            let source = bindings
                .first()
                .ok_or_else(|| invalid("record_json_text", "missing JSON binding"))?;
            assert_eq!(
                source.admits_owner_json_value(
                    "rule",
                    "version",
                    &[("category", Some("payload"))],
                    false
                ),
                Some(admitted)
            );
            assert_eq!(
                source.admits_owner_json_value(
                    "rule",
                    "version",
                    &[("category", Some("payload"))],
                    true
                ),
                Some(true)
            );
            for (owner, member, selectors) in [
                ("rule", "version", vec![]),
                ("rule", "version", vec![("category", Some("other"))]),
                ("rule", "version", vec![("category", None)]),
                ("rule", "description", vec![("category", Some("payload"))]),
                ("group", "version", vec![("category", Some("payload"))]),
            ] {
                assert_eq!(
                    source.admits_owner_json_value(owner, member, &selectors, true),
                    None
                );
            }
        }
        Ok(())
    }
}
