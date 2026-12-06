//! Shared native ECS domains for fields present outside selected declarations.
//! This does not supply class semantics, publication mappings or custom policy.
use super::{Body, Diagnostic, Field, SchemaCompiler, SchemaPlan, Shape, diagnostic, full};
use crate::{
    Error,
    model::{
        fields::{Cardinality, FieldRule, FieldSchema},
        relations::ValueType,
    },
    raw_document::{FlatKeyPolicy, KeyBoundary, RawDocument, RawNode},
};
use std::collections::BTreeMap;

pub(super) struct Plan {
    fields: BTreeMap<String, Node>,
    keys: FlatKeyPolicy,
}

impl Plan {
    pub(super) fn native_ip_array(&self, path: &str) -> bool {
        let mut fields = &self.fields;
        let mut parts = path.split('.').peekable();
        while let Some(part) = parts.next() {
            let Some(node) = fields.get(part) else {
                return false;
            };
            if parts.peek().is_none() {
                return matches!(node.field.domain, super::Domain::Ip)
                    && node.field.shape == Shape::Array;
            }
            if node.field.key_boundary != KeyBoundary::Structural {
                return false;
            }
            fields = &node.children;
        }
        false
    }

    pub(super) fn compile(compiler: &SchemaCompiler) -> Result<Self, Error> {
        let fields = native_schema(compiler)?;
        let mut keys = FlatKeyPolicy::default();
        fields.add_flat_keys(&mut keys)?;
        Ok(Self {
            fields: take_fields(fields.body),
            keys,
        })
    }

    pub(super) fn validate(&self, document: &RawDocument<'_>) -> Vec<Diagnostic> {
        let mut findings = Vec::new();
        self.visit(&self.fields, document.root(), "", "", &mut findings);
        findings
    }

    pub(super) fn add_flat_keys(&self, policy: &mut FlatKeyPolicy) -> Result<(), Error> {
        add_keys(&self.fields, "", policy)
    }

    // Only supplied members are looked up in the compiled tree. Each Field
    // retains the existing native scalar/array/representation checks; detached
    // child bodies are visited here without walking absent optional fields.
    fn visit(
        &self,
        fields: &BTreeMap<String, Node>,
        value: RawNode<'_>,
        logical: &str,
        pointer: &str,
        findings: &mut Vec<Diagnostic>,
    ) {
        let Some(members) = value.members() else {
            diagnostic(findings, "type", pointer, "expected object");
            return;
        };
        for (name, value) in members {
            if name.contains('.') {
                let path = full(logical, name);
                if self.known_dotted_path(&path) {
                    let location =
                        format!("{pointer}/{}", name.replace('~', "~0").replace('/', "~1"));
                    diagnostic(
                        findings,
                        "ecs_flat_key",
                        &location,
                        "ECS field keys require nested JSON or explicit flat-key compatibility",
                    );
                }
                continue;
            }
            let Some(node) = fields.get(name) else {
                continue;
            };
            let location = format!("{pointer}/{}", name.replace('~', "~0").replace('/', "~1"));
            node.field.validate(value, &location, findings);
            if node.children.is_empty() {
                continue;
            }
            let path = full(logical, name);
            if let Some(items) = value.items() {
                if node.field.shape != Shape::Scalar {
                    for (index, item) in items.enumerate() {
                        if node.field.domain.valid(item) {
                            self.visit(
                                &node.children,
                                item,
                                &path,
                                &format!("{location}/{index}"),
                                findings,
                            );
                        }
                    }
                }
            } else if node.field.shape != Shape::Array && node.field.domain.valid(value) {
                self.visit(&node.children, value, &path, &location, findings);
            }
        }
    }

    fn known_dotted_path(&self, path: &str) -> bool {
        if self.keys.boundary(path).is_some() {
            return true;
        }
        // A dotted key outside a dictionary/leaf cannot smuggle a literal
        // descendant across its boundary (including an Elasticsearch multifield).
        let mut prefix = path;
        while let Some((parent, _)) = prefix.rsplit_once('.') {
            if matches!(
                self.keys.boundary(parent),
                Some(KeyBoundary::Dictionary | KeyBoundary::Opaque | KeyBoundary::Leaf)
            ) {
                return true;
            }
            prefix = parent;
        }
        false
    }
}

fn native_schema(compiler: &SchemaCompiler) -> Result<SchemaPlan, Error> {
    let mut fields = BTreeMap::<String, FieldRule>::new();
    // Only declared ECS fields participate: derived Elasticsearch
    // multifields and extension payload keys are not event declarations.
    for path in compiler.reference.fields.keys() {
        let mut owner = &mut fields;
        for segment in path.split('.') {
            owner = &mut owner.entry(segment.into()).or_default().fields;
        }
    }
    prepare_owners(compiler, "", &mut fields);
    compiler.compile(FieldSchema {
        format_version: 1,
        fields,
        ..FieldSchema::default()
    })
}

struct Node {
    field: Field,
    children: BTreeMap<String, Node>,
}

// This consumes only the schema generated above: all fields are optional,
// all names are single segments, and there are no cross-field constraints.
// Selected schemas still run the full Body validator independently.
fn take_fields(body: Body) -> BTreeMap<String, Node> {
    body.fields
        .into_iter()
        .map(|(name, mut field)| {
            let children = field.body.take().map(take_fields).unwrap_or_default();
            (name, Node { field, children })
        })
        .collect()
}

fn add_keys(
    fields: &BTreeMap<String, Node>,
    prefix: &str,
    policy: &mut FlatKeyPolicy,
) -> Result<(), Error> {
    for (name, node) in fields {
        let path = full(prefix, name);
        policy.insert(&path, node.field.key_boundary)?;
        add_keys(&node.children, &path, policy)?;
    }
    Ok(())
}

fn prepare_owners(
    compiler: &SchemaCompiler,
    prefix: &str,
    fields: &mut BTreeMap<String, FieldRule>,
) {
    for (name, rule) in fields {
        let path = full(prefix, name);
        match compiler.reference.fields.get(&path) {
            Some(field)
                if field.kind == "object" && field.object_type.as_deref() == Some("keyword") =>
            {
                rule.dictionary_values = Some(ValueType::String);
            }
            Some(field)
                if !field.many
                    && matches!(field.kind.as_str(), "object" | "nested" | "flattened") =>
            {
                rule.cardinality = Cardinality::ScalarOrArray;
            }
            None => rule.cardinality = Cardinality::ScalarOrArray,
            _ => {}
        }
        prepare_owners(compiler, &path, &mut rule.fields);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present_member_walk_matches_dense_domains_for_every_reference_field() -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let dense = native_schema(&compiler)?;
        let sparse = Plan::compile(&compiler)?;
        let signature = |findings: Vec<Diagnostic>| {
            let mut keys: Vec<_> = findings
                .into_iter()
                .map(|d| (d.code, d.path, d.message))
                .collect();
            keys.sort();
            keys
        };
        let samples = [
            "null",
            "false",
            "0",
            "1.5",
            "9223372036854775808",
            "9007199254740993.000",
            r#""text""#,
            r#""192.0.2.1""#,
            r#""2026-11-24T12:00:00Z""#,
            "[]",
            "{}",
            r#"{"literal.key":"value"}"#,
            "[0,1]",
            "[{},null]",
            "[[1],2]",
        ];
        let mut cases = 0;
        for path in compiler.reference.fields.keys() {
            for value in samples {
                let mut input = value.to_string();
                for segment in path.rsplit('.') {
                    input = format!("{{{}:{input}}}", serde_json::to_string(segment)?);
                }
                let document = RawDocument::parse(input.as_bytes())?;
                assert_eq!(
                    signature(sparse.validate(&document)),
                    signature(dense.validate(&document)),
                    "{input}"
                );
                cases += 1;
            }
        }
        println!(
            "DENSE_COMPARISON fields={} cases={cases}",
            compiler.reference.fields.len()
        );
        Ok(())
    }
    #[test]
    fn all_pinned_ecs_fields_compile_with_shared_native_domains() -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let plan = Plan::compile(&compiler)?;
        let mut policy = FlatKeyPolicy::default();
        plan.add_flat_keys(&mut policy)?;
        for path in compiler.reference.fields.keys() {
            assert!(
                policy.boundary(path).is_some(),
                "missing native field {path}"
            );
        }
        for input in [
            r#"{}"#,
            r#"{"network":{"bytes":9007199254740993.000}}"#,
            r#"{"network":{"bytes":[1,2]}}"#,
            r#"{"process":{"pe":{"imphash":"hash"}}}"#,
            r#"{"event":{"category":["process"],"outcome":"success"}}"#,
            r#"{"dns":{"answers":[{"ttl":42,"data":"text"}]}}"#,
            r#"{"source":{"geo":{"location":[180,90]}}}"#,
            r#"{"labels":{"source.ip":"literal-key"}}"#,
            r#"{"vendor":{"process":{"pe":{"imphash":42}}}}"#,
        ] {
            let findings = plan.validate(&RawDocument::parse(input.as_bytes())?);
            assert!(findings.is_empty(), "{input}: {findings:?}");
        }
        for (input, path) in [
            (r#"{"network":{"bytes":1.5}}"#, "/network/bytes"),
            (
                r#"{"network":{"bytes":9223372036854775808}}"#,
                "/network/bytes",
            ),
            (r#"{"network":{"bytes":null}}"#, "/network/bytes"),
            (
                r#"{"process":{"pe":{"imphash":42}}}"#,
                "/process/pe/imphash",
            ),
            (r#"{"source":{"ip":"999.1.2.3"}}"#, "/source/ip"),
            (r#"{"event":{"outcome":"invented"}}"#, "/event/outcome"),
            (
                r#"{"dns":{"answers":[{"ttl":42},{"ttl":true}]}}"#,
                "/dns/answers/1/ttl",
            ),
            (
                r#"{"source":{"geo":{"location":[181,90]}}}"#,
                "/source/geo/location",
            ),
            (r#"{"labels":{"source.ip":42}}"#, "/labels/source.ip"),
            (r#"{"process":42}"#, "/process"),
        ] {
            let findings = plan.validate(&RawDocument::parse(input.as_bytes())?);
            // Native geo arrays can denote one coordinate tuple or several
            // points. Invalid tuples may therefore diagnose their elements;
            // require a refusal inside the affected field/occurrence.
            let descendant = format!("{path}/");
            assert!(
                findings
                    .iter()
                    .any(|f| f.path == path || f.path.starts_with(&descendant)),
                "{input}: {findings:?}"
            );
        }
        Ok(())
    }
    #[test]
    fn shared_ip_pool_admission_requires_exact_embedded_array_domain() -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let plan = Plan::compile(&compiler)?;
        assert!(plan.native_ip_array("related.ip"));
        for path in [
            "source.ip",
            "destination.ip",
            "related.user",
            "labels.ip",
            "related.ip.keyword",
            "ecspect.fake.ip",
            "related",
            "related.ip.child",
            "",
        ] {
            assert!(!plan.native_ip_array(path), "{path}");
        }
        Ok(())
    }
}
