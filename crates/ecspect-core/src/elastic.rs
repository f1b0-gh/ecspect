//! Disposable Nickel -> checked field plan -> Elasticsearch mapping/Bulk payload.
//! No network, YAML loader, JSON Schema engine, or full ECSpect invariant claim.
mod native;
pub use native::NativeMapping;
mod prepared;
use crate::{Error, ecs::EcsReference, evaluate};
pub use prepared::{PreparedCreate, RecoveredCreate};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, net::IpAddr, path::Path};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    id: String,
    ecs_version: String,
    fields: Vec<Field>,
    correspondences: Value,
    #[serde(default)]
    custom_namespaces: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    path: String,
    kind: Kind,
    scope: Scope,
    required: bool,
    many: bool,
    #[serde(default)]
    values: Vec<String>,
    minimum: Option<i64>,
    maximum: Option<i64>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
enum Scope {
    Ecs,
    Custom,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
enum Kind {
    Keyword,
    MatchOnlyText,
    Ip,
    Long,
    Date,
    Boolean,
}
impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Self::Keyword => "keyword",
            Self::MatchOnlyText => "match_only_text",
            Self::Ip => "ip",
            Self::Long => "long",
            Self::Date => "date",
            Self::Boolean => "boolean",
        }
    }
}

/// Immutable checked plan; construction rejects unsupported schema features.
#[derive(Debug)]
pub struct Plan {
    spec: Spec,
    mapping: Value,
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn checked_path(path: &str) -> bool {
    path.len() <= 256
        && path.split('.').count() <= 16
        && path.split('.').all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '@')
        })
}

impl Plan {
    /// Evaluate a trusted local Nickel catalogue and check its bounded grammar.
    pub fn load(path: &Path) -> Result<Self, Error> {
        Self::from_definition(evaluate(path, None)?)
    }

    /// Compile an already evaluated Nickel definition. No implicit field coercion.
    pub fn from_definition(definition: Value) -> Result<Self, Error> {
        let digest = crate::validation::selection::source_hash(&definition)?;
        let mut spec: Spec = serde_json::from_value(definition)?;
        let reference = EcsReference::load()?;
        if spec.ecs_version != reference.version
            || spec.id.is_empty()
            || spec.fields.is_empty()
            || spec.fields.len() > 512
            || !spec.correspondences.is_object()
        {
            return Err(invalid(
                "invalid catalogue identity, version, correspondence object or field count",
            ));
        }
        spec.fields.sort_by(|a, b| a.path.cmp(&b.path));
        let mut namespaces = std::collections::BTreeSet::new();
        for namespace in &spec.custom_namespaces {
            if !namespace.starts_with(|c: char| c.is_ascii_alphabetic())
                || !namespace
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
                || !namespaces.insert(namespace.as_str())
                || reference
                    .fields
                    .keys()
                    .any(|path| path == namespace || path.starts_with(&format!("{namespace}.")))
            {
                return Err(invalid(format!(
                    "invalid or ECS-owned custom namespace: {namespace}"
                )));
            }
        }
        for pair in spec.fields.windows(2) {
            if pair[0].path == pair[1].path
                || pair[1].path.starts_with(&format!("{}.", pair[0].path))
            {
                return Err(invalid(format!(
                    "duplicate or conflicting path: {}",
                    pair[0].path
                )));
            }
        }
        let mut properties = Map::new();
        reference.check_types(
            &spec
                .fields
                .iter()
                .filter(|f| f.scope == Scope::Ecs)
                .map(|f| (f.path.clone(), f.kind.name().to_owned()))
                .collect(),
        )?;
        for field in &mut spec.fields {
            if !checked_path(&field.path) {
                return Err(invalid(format!("invalid path: {}", field.path)));
            }
            match field.scope {
                Scope::Ecs => {
                    let native = reference
                        .fields
                        .get(&field.path)
                        .ok_or_else(|| invalid(format!("unknown ECS field: {}", field.path)))?;
                    if native.kind != field.kind.name() || native.many != field.many {
                        return Err(invalid(format!(
                            "ECS type/cardinality mismatch: {}",
                            field.path
                        )));
                    }
                    if !native.values.is_empty() {
                        if field.values.iter().any(|v| !native.values.contains(v)) {
                            return Err(invalid(format!("non-ECS enum value: {}", field.path)));
                        }
                        if field.values.is_empty() {
                            field.values.clone_from(&native.values);
                        }
                    }
                }
                Scope::Custom => {
                    let root = field
                        .path
                        .split('.')
                        .next()
                        .ok_or_else(|| invalid("empty custom path"))?;
                    if !namespaces.contains(root)
                        || reference
                            .fields
                            .keys()
                            .any(|p| p == root || p.starts_with(&format!("{root}.")))
                    {
                        return Err(invalid(format!(
                            "custom field requires a declared non-ECS namespace: {}",
                            field.path
                        )));
                    }
                }
            }
            if (field.minimum.is_some() || field.maximum.is_some()) && field.kind != Kind::Long
                || matches!((field.minimum,field.maximum),(Some(a),Some(b)) if a>b)
                || (!field.values.is_empty() && field.kind != Kind::Keyword)
            {
                return Err(invalid(format!("incompatible constraints: {}", field.path)));
            }
            // Ports are semantically bounded, even if the source spec forgets the bound.
            if field.scope == Scope::Ecs && field.path.ends_with(".port") {
                field.minimum = Some(field.minimum.unwrap_or(0).max(0));
                field.maximum = Some(field.maximum.unwrap_or(65535).min(65535));
                if field.minimum > field.maximum {
                    return Err(invalid("empty port range"));
                }
            }
            let mut mapping = match field.scope {
                Scope::Ecs => reference.mapping_parameters(&field.path)?,
                Scope::Custom => json!({}),
            };
            mapping["type"] = json!(field.kind.name());
            if field.kind == Kind::Long {
                mapping["coerce"] = json!(false);
            }
            if field.kind == Kind::Date {
                mapping["format"] = json!("strict_date_time");
            }
            insert_mapping(&mut properties, &field.path, mapping)?;
        }
        for (path, kind) in [("@timestamp", Kind::Date), ("ecs.version", Kind::Keyword)] {
            let field = spec
                .fields
                .iter_mut()
                .find(|f| f.path == path)
                .ok_or_else(|| invalid(format!("required field absent from catalogue: {path}")))?;
            if field.scope != Scope::Ecs || field.kind != kind || !field.required || field.many {
                return Err(invalid(format!("required single ECS field: {path}")));
            }
            if path == "ecs.version" {
                if !field.values.is_empty() && field.values != [reference.version.clone()] {
                    return Err(invalid("ecs.version must match the reference"));
                }
                field.values = vec![reference.version.clone()];
            }
        }
        let native_fields = spec.fields.iter().filter(|f| f.scope == Scope::Ecs).count();
        let mapping = json!({"mappings": {"dynamic":"strict", "properties":properties,
            "_meta": {"experiment":"nickel-elastic-v1", "catalogue_id":spec.id,
                "definition_sha256":digest,"ecs_version":reference.version,
                "ecs_source_sha256":reference.source_sha256,"correspondences":spec.correspondences,
                "ecs_validation": {"status":"accepted-supported-contract",
                    "mandatory":true,"native_fields_checked":native_fields,
                    "custom_fields_checked":spec.fields.len()-native_fields,
                    "full_ecspect_invariants_qualified":false}}}});
        Ok(Self { spec, mapping })
    }

    /// Create-index request body; correspondences remain provenance, not validated mappings to OCSF.
    pub fn mapping(&self) -> &Value {
        &self.mapping
    }

    /// Compatibility and provenance for the supported grammar, not a claim of
    /// complete ECSpect invariant qualification.
    pub fn compatibility(&self) -> &Value {
        &self.mapping["mappings"]["_meta"]
    }

    /// Retrieve OCSF candidates without reading existing correspondence metadata.
    /// Candidates require role, conversion and fixture review before promotion.
    pub fn discover(&self, ocsf_index: &Path) -> Result<Value, Error> {
        let fields: Vec<_> = self
            .spec
            .fields
            .iter()
            .map(|field| (field.path.as_str(), field.kind.name(), field.many))
            .collect();
        let mut report =
            crate::discovery::suggest(&self.spec.id, &fields, evaluate(ocsf_index, None)?)?;
        report["source_definition_sha256"] = self.compatibility()["definition_sha256"].clone();
        report["ecs_version"] = self.compatibility()["ecs_version"].clone();
        Ok(report)
    }

    /// Validate nested event data without changing, enriching or coercing it.
    pub fn validate(&self, event: &Value) -> Result<(), Error> {
        let mut leaves = BTreeMap::new();
        flatten(event, "", &mut leaves)?;
        for path in leaves.keys() {
            if !self.spec.fields.iter().any(|f| f.path == *path) {
                return Err(invalid(format!("unknown event field: {path}")));
            }
        }
        for field in &self.spec.fields {
            let Some(value) = leaves.get(&field.path) else {
                if field.required {
                    return Err(invalid(format!("missing field: {}", field.path)));
                }
                continue;
            };
            if field.many {
                let items = value
                    .as_array()
                    .ok_or_else(|| invalid(format!("expected array: {}", field.path)))?;
                if items.is_empty() {
                    return Err(invalid(format!("empty array: {}", field.path)));
                }
                for item in items {
                    check_value(field, item)?;
                }
            } else {
                check_value(field, value)?;
            }
        }
        Ok(())
    }

    /// Admit raw JSON before any duplicate keys can be collapsed by a caller.
    pub fn bulk_create_raw(&self, index: &str, id: &str, raw: &[u8]) -> Result<String, Error> {
        self.bulk_create(index, id, &crate::strict_json::parse(raw)?)
    }

    /// Return one create action and its unchanged document, ending in a newline.
    /// This is a preparation receipt, never a publication acknowledgement.
    pub fn bulk_create(&self, index: &str, id: &str, event: &Value) -> Result<String, Error> {
        let action = bulk_action(index, id)?;
        if serde_json::to_vec(event)?.len() > 1024 * 1024 {
            return Err(invalid("event exceeds 1 MiB"));
        }
        self.validate(event)?;
        Ok(format!("{action}{}\n", serde_json::to_string(event)?))
    }
}

fn insert_mapping(
    properties: &mut Map<String, Value>,
    path: &str,
    value: Value,
) -> Result<(), Error> {
    if let Some((head, tail)) = path.split_once('.') {
        let entry = properties
            .entry(head)
            .or_insert_with(|| json!({"type":"object","dynamic":"strict","properties":{}}));
        let children = entry
            .get_mut("properties")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| invalid(format!("mapping path collision: {path}")))?;
        insert_mapping(children, tail, value)
    } else {
        properties.insert(path.into(), value);
        Ok(())
    }
}
fn flatten<'a>(
    value: &'a Value,
    prefix: &str,
    out: &mut BTreeMap<String, &'a Value>,
) -> Result<(), Error> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid("event must be a nested object"))?;
    for (key, value) in object {
        if key.contains('.') {
            return Err(invalid("dotted keys are unsupported; use nested JSON"));
        }
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        if !checked_path(&path) {
            return Err(invalid(format!("invalid event path: {path}")));
        }
        if value.is_object() {
            if value.as_object().is_some_and(Map::is_empty) {
                return Err(invalid(format!("empty object: {path}")));
            }
            flatten(value, &path, out)?;
        } else {
            out.insert(path, value);
        }
    }
    Ok(())
}
fn check_value(field: &Field, value: &Value) -> Result<(), Error> {
    let valid = match field.kind {
        Kind::Keyword | Kind::MatchOnlyText => value
            .as_str()
            .is_some_and(|v| field.values.is_empty() || field.values.iter().any(|a| a == v)),
        Kind::Ip => value.as_str().is_some_and(|v| v.parse::<IpAddr>().is_ok()),
        Kind::Boolean => value.is_boolean(),
        Kind::Date => value.as_str().is_some_and(|v| {
            // Deliberately narrow subset shared with strict_date_time: milliseconds required.
            v.as_bytes().get(10) == Some(&b'T')
                && v.get(17..19).is_some_and(|seconds| seconds != "60")
                && v.as_bytes().get(19) == Some(&b'.')
                && v.as_bytes()
                    .get(20..23)
                    .is_some_and(|s| s.iter().all(u8::is_ascii_digit))
                && matches!(v.as_bytes().get(23), Some(b'Z' | b'+' | b'-'))
                && chrono::DateTime::parse_from_rfc3339(v).is_ok()
        }),
        Kind::Long => value.as_i64().is_some_and(|v| {
            field.minimum.is_none_or(|n| v >= n) && field.maximum.is_none_or(|n| v <= n)
        }),
    };
    if valid {
        Ok(())
    } else {
        Err(invalid(format!(
            "invalid {} value: {}",
            field.kind.name(),
            field.path
        )))
    }
}

crate::model::string_enum!(Kind {
    Keyword => "keyword",
    MatchOnlyText => "match_only_text",
    Ip => "ip",
    Long => "long",
    Date => "date",
    Boolean => "boolean",
});

crate::model::string_enum!(Scope {
    Ecs => "ecs",
    Custom => "custom",
});

impl Plan {
    /// Prepare from explicitly adapted input; never acknowledges publication.
    pub fn bulk_create_prepared(
        &self,
        index: &str,
        id: &str,
        input: &crate::validation::PreparedValidation<'_, '_>,
    ) -> Result<String, Error> {
        if !input.report().structure_valid() {
            return Err(invalid("native validation refused the prepared document"));
        }
        self.bulk_create_document(index, id, input.document())
    }

    fn bulk_create_document(
        &self,
        index: &str,
        id: &str,
        document: &crate::raw_document::RawDocument<'_>,
    ) -> Result<String, Error> {
        let action = bulk_action(index, id)?;
        let canonical = document.write_compact()?;
        if canonical.len() > 1024 * 1024 {
            return Err(invalid("event exceeds 1 MiB"));
        }
        // Value is only the bounded destination validator's exact projection.
        // Its reserialization must never replace the canonical numeric tokens.
        self.validate(&document.to_value_exact()?)?;
        for field in self
            .spec
            .fields
            .iter()
            .filter(|field| field.kind == Kind::Long)
        {
            let node = field
                .path
                .split('.')
                .try_fold(document.root(), |node, key| node.get(key));
            let Some(node) = node else {
                continue;
            };
            if field.many {
                let items = node
                    .items()
                    .ok_or_else(|| invalid("expected native numeric array"))?;
                for item in items {
                    checked_long_token(item, &field.path)?;
                }
            } else {
                checked_long_token(node, &field.path)?;
            }
        }
        Ok(format!("{action}{canonical}\n"))
    }
}

// Conservative destination spelling domain. Integer tokens retain i64 precision;
// decimal/exponent spellings additionally have to survive a binary64 reader.
// This is not a claim about every Elasticsearch version or parser configuration.
fn checked_long_token(node: crate::raw_document::RawNode<'_>, path: &str) -> Result<(), Error> {
    let token = node
        .number_token()
        .ok_or_else(|| invalid(format!("expected numeric token: {path}")))?;
    if token.len() > 1000 {
        return Err(invalid(format!(
            "destination numeric token exceeds 1000 bytes: {path}"
        )));
    }
    if token.contains(['.', 'e', 'E']) {
        let exact = node
            .number()
            .and_then(|value| value.as_i64())
            .ok_or_else(|| invalid(format!("expected exact long: {path}")))?;
        let binary = token.parse::<f64>().map_err(|error| {
            invalid(format!(
                "unsupported destination numeric token at {path}: {error}"
            ))
        })?;
        if !binary.is_finite() || binary.fract() != 0.0 || binary as i128 != i128::from(exact) {
            return Err(invalid(format!(
                "destination numeric token loses integer precision: {path}"
            )));
        }
    }
    Ok(())
}

fn bulk_action(index: &str, id: &str) -> Result<String, Error> {
    if index.is_empty()
        || index.len() > 255
        || index.starts_with(['_', '-', '+'])
        || index == "."
        || index == ".."
        || !index
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"-_.".contains(&c))
        || id.is_empty()
        || id.len() > 512
    {
        return Err(invalid("invalid index or document id"));
    }
    Ok(format!(
        "{}\n",
        serde_json::to_string(&json!({"create":{"_index":index,"_id":id}}))?
    ))
}
