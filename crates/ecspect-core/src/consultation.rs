//! Authored field declarations in one selected definition. This is not plan admission.
mod ownership;

use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    documentation::NativeDocumentation,
    evaluation::MAX_EVALUATED_SOURCE_NODES,
    model,
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const RESULT_BYTES: usize = 1_048_576;
struct ByteBudget {
    limit: usize,
    written: usize,
}
impl std::io::Write for ByteBudget {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > self.limit - self.written {
            return Err(std::io::Error::other(
                "consultation serialization byte budget exceeded",
            ));
        }
        self.written += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn encoded_size(value: &impl Serialize, limit: usize) -> Result<usize, Error> {
    let mut budget = ByteBudget { limit, written: 0 };
    serde_json::to_writer(&mut budget, value)?;
    Ok(budget.written)
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
fn pointer(parent: &str, key: &str) -> String {
    format!("{parent}/{}", key.replace('~', "~0").replace('/', "~1"))
}
fn full(parent: &str, path: &str) -> String {
    if parent.is_empty() {
        path.into()
    } else {
        format!("{parent}.{path}")
    }
}
fn entries(value: &Value) -> impl Iterator<Item = (&String, &Value)> {
    value.as_object().into_iter().flat_map(|v| v.iter())
}
fn items(value: &Value) -> impl Iterator<Item = (usize, &Value)> {
    value
        .as_array()
        .into_iter()
        .flat_map(|v| v.iter().enumerate())
}
// Preserve authored local predicates without expanding sibling branches/fields.
fn header(value: &Value) -> Value {
    Value::Object(
        entries(value)
            .filter(|(key, _)| {
                !matches!(
                    key.as_str(),
                    "fields"
                        | "schema"
                        | "requirements"
                        | "variant"
                        | "value_variants"
                        | "if_present"
                        | "cases"
                        | "untagged"
                ) && !key.starts_with("record_")
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    )
}
fn bounded(value: &Value) -> Result<(usize, usize), Error> {
    let mut stack = vec![(value, 0)];
    let mut visited = 0;
    while let Some((value, depth)) = stack.pop() {
        visited += 1;
        if visited > MAX_EVALUATED_SOURCE_NODES || depth > 64 {
            return Err(invalid("consultation source exceeds node/depth budget"));
        }
        match value {
            Value::Object(m) => {
                if m.keys().any(|key| key.len() > 4096) {
                    return Err(invalid("consultation source key exceeds byte budget"));
                }
                stack.extend(m.values().map(|v| (v, depth + 1)));
            }
            Value::Array(a) => stack.extend(a.iter().map(|v| (v, depth + 1))),
            _ => {}
        }
    }
    let bytes = encoded_size(value, 16 * 1024 * 1024)?;
    Ok((bytes, visited))
}
struct Walk<'a> {
    target: &'a str,
    declarations: Vec<Value>,
    relations: Vec<String>,
    declaration_bytes: usize,
}
#[derive(Serialize)]
struct Declaration<'a> {
    kind: &'a str,
    pointer: &'a str,
    path: &'a str,
    rule: &'a Value,
    contexts: &'a [&'a Value],
    applies_to_descendant: bool,
}
impl Walk<'_> {
    fn hit(
        &mut self,
        kind: &str,
        path: &str,
        source: &str,
        rule: Value,
        contexts: &[&Value],
    ) -> Result<(), Error> {
        let descendant = kind == "forbidden"
            && self
                .target
                .strip_prefix(path)
                .is_some_and(|tail| tail.starts_with('.'));
        if path == self.target || descendant {
            if self.declarations.len() >= 256 {
                return Err(invalid("consultation declaration budget exceeded"));
            }
            let declaration = Declaration {
                kind,
                pointer: source,
                path,
                rule: &rule,
                contexts,
                applies_to_descendant: descendant,
            };
            let bytes = encoded_size(&declaration, RESULT_BYTES - self.declaration_bytes)?;
            let value = serde_json::to_value(&declaration)?;
            self.declaration_bytes += bytes;
            self.declarations.push(value);
        }
        Ok(())
    }
    fn body(
        &mut self,
        value: &Value,
        prefix: &str,
        source: &str,
        contexts: &[&Value],
    ) -> Result<(), Error> {
        let mut scopes = contexts.to_vec();
        let scope =
            json!({"kind":"scope","pointer":source,"event_path":prefix,"rule":header(value)});
        scopes.push(&scope);
        for (key, _) in entries(value).filter(|(k, _)| k.starts_with("record_")) {
            self.relations.push(pointer(source, key));
        }
        for (name, rule) in entries(&value["fields"]) {
            let path = full(prefix, name);
            let at = pointer(&pointer(source, "fields"), name);
            self.hit("field_rule", &path, &at, header(rule), &scopes)?;
            let mut parents = scopes.clone();
            let parent =
                json!({"kind":"parent_field","pointer":at,"event_path":path,"rule":header(rule)});
            parents.push(&parent);
            self.body(rule, &path, &at, &parents)?;
        }
        for (index, name) in items(&value["forbidden"]) {
            if let Some(name) = name.as_str() {
                self.hit(
                    "forbidden",
                    &full(prefix, name),
                    &format!("{source}/forbidden/{index}"),
                    Value::String(name.into()),
                    &scopes,
                )?;
            }
        }
        if let Some(variant) = value.get("variant") {
            self.variant(
                variant,
                prefix,
                &pointer(source, "variant"),
                &scopes,
                "structural",
            )?;
        }
        for (index, variant) in items(&value["value_variants"]) {
            self.variant(
                variant,
                prefix,
                &format!("{source}/value_variants/{index}"),
                &scopes,
                "value",
            )?;
        }
        for (trigger, conditional) in entries(&value["if_present"]) {
            let at = pointer(&pointer(source, "if_present"), trigger);
            let mut branches = scopes.clone();
            let branch = json!({"kind":"if_present","pointer":at,"trigger":full(prefix,trigger)});
            branches.push(&branch);
            self.body(conditional, prefix, &at, &branches)?;
        }
        Ok(())
    }
    fn variant(
        &mut self,
        value: &Value,
        prefix: &str,
        source: &str,
        contexts: &[&Value],
        mode: &str,
    ) -> Result<(), Error> {
        let selector = value["field"]
            .as_str()
            .ok_or_else(|| invalid("variant selector is missing"))?;
        for (tag, case) in entries(&value["cases"]) {
            let at = pointer(&pointer(source, "cases"), tag);
            let mut branches = contexts.to_vec();
            let branch = json!({"kind":"variant_case","pointer":at,"selector":full(prefix,selector),"case":tag,
                "mode":mode,"authored_selector_required":value.get("required")});
            branches.push(&branch);
            self.body(case, prefix, &at, &branches)?;
        }
        if let Some(case) = value.get("untagged") {
            let at = pointer(source, "untagged");
            let mut branches = contexts.to_vec();
            let branch = json!({"kind":"untagged_variant","pointer":at,"selector":full(prefix,selector),"mode":mode});
            branches.push(&branch);
            self.body(case, prefix, &at, &branches)?;
        }
        Ok(())
    }
    fn requirements(&mut self, value: &Value) -> Result<(), Error> {
        let context = json!({"kind":"required_fields","pointer":"/requirements/fields","format_version":value["format_version"],"domain":value["domain"],"required_together":value["fields"]});
        for (path, rule) in entries(&value["fields"]) {
            self.hit(
                "requirement",
                path,
                &pointer("/requirements/fields", path),
                rule.clone(),
                &[&context],
            )?;
        }
        let count = value["any_of"].as_array().map_or(0, Vec::len);
        for (index, group) in items(&value["any_of"]) {
            let at = format!("/requirements/any_of/{index}");
            let context = json!({"kind":"requirement_alternative","pointer":at,"group":index,"alternative_count":count,
                "format_version":value["format_version"],"domain":value["domain"],"meaning":"at least one complete group","required_together":group});
            for (path, rule) in entries(group) {
                self.hit(
                    "requirement",
                    path,
                    &pointer(&at, path),
                    rule.clone(),
                    &[&context],
                )?;
            }
        }
        Ok(())
    }
    fn object(&mut self, value: &Value) -> Result<(), Error> {
        for (index, rule) in items(&value["fields"]) {
            if let Some(path) = rule["path"].as_str() {
                self.hit(
                    "custom_field",
                    path,
                    &format!("/fields/{index}"),
                    rule.clone(),
                    &[],
                )?;
            }
        }
        for (role, paths) in entries(&value["ecs_fields"]) {
            let context = json!({"kind":"object_role","role":role});
            for (index, path) in items(paths) {
                if let Some(path) = path.as_str() {
                    self.hit(
                        "native_role_use",
                        path,
                        &format!("{}/{index}", pointer("/ecs_fields", role)),
                        Value::String(path.into()),
                        &[&context],
                    )?;
                }
            }
        }
        for (role, path) in entries(&value["identity_fields"]) {
            if let Some(path) = path.as_str() {
                self.hit(
                    "identity_role",
                    path,
                    &pointer("/identity_fields", role),
                    Value::String(path.into()),
                    &[&json!({"kind":"object_role","role":role})],
                )?;
            }
        }
        Ok(())
    }
}

/// Consult exact authored declarations, with conditional scopes and native meaning.
/// Complex relations are cited, not resolved; plan admission and producer evidence
/// must be checked separately. A missing declaration is not a prohibition.
pub fn field(
    catalogue: &Catalogue,
    docs: &NativeDocumentation,
    id: &str,
    path: &str,
) -> Result<Value, Error> {
    if path.len() > 4096 || path.split('.').any(str::is_empty) {
        return Err(invalid("invalid consultation field path"));
    }
    let native = docs.get(path);
    // A handle keeps its initial index. Additive admission must use one fresh
    // manifest for both the selected source and every competing owner.
    let refreshed = if native.is_none() {
        Some(Catalogue::load(catalogue.repository_root()?)?)
    } else {
        None
    };
    let catalogue = refreshed.as_ref().unwrap_or(catalogue);
    let entry = catalogue
        .entries()
        .find(|e| e.id == id)
        .ok_or_else(|| invalid("unknown catalogue definition"))?;
    let value = catalogue.definition(id)?;
    bounded(&value)?;
    // Keep exact authored values for citations; typed decoding guards the grammar.
    // Only one selected definition is duplicated briefly, never the entire catalogue.
    model::decode(entry.kind, value.clone()).map_err(|source| Error::Definition {
        id: id.into(),
        source: Box::new(source),
    })?;
    let hash: String = Sha256::digest(serde_json::to_vec(&value)?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut walk = Walk {
        target: path,
        declarations: Vec::new(),
        relations: Vec::new(),
        declaration_bytes: 0,
    };
    match entry.kind {
        Kind::NativeObject | Kind::ExtensionObject => walk.object(&value)?,
        _ => {
            if let Some(schema) = value.get("schema") {
                walk.body(schema, "", "/schema", &[])?;
            }
            if let Some(requirements) = value.get("requirements") {
                walk.requirements(requirements)?;
            }
        }
    }
    // Official ECS documentation stays distinct from the additive registry.
    // Native-only consultation does not require evaluating unrelated objects.
    let additive = if native.is_none() {
        ownership::resolve(catalogue, path)?
    } else {
        None
    };
    // The additive owner has passed global admission; preserve the native meaning
    // as a cited source, without changing the identity of the queried field.
    let ecs_reuse = additive
        .as_ref()
        .and_then(|owner| owner.pointer("/field/ecs_reuse"))
        .and_then(Value::as_str)
        .map(|source| {
            let source = docs
                .get(source)
                .ok_or_else(|| invalid("missing ECS reuse source documentation"))?;
            Ok::<_, Error>(json!({"placement":"ecspect_extension","target":path,"source":source}))
        })
        .transpose()?;
    let mut related = Vec::new();
    let mut related_count = 0;
    if let Some(native) = &native {
        for candidate in docs
            .fields()
            .filter(|p| *p != path)
            .filter_map(|p| docs.get(p))
        {
            if candidate.kind == native.kind && candidate.description == native.description {
                related_count += 1;
                if related.len() < 32 {
                    related.push(json!({"path":candidate.path,"relationship":"same native description; roles are not interchangeable"}));
                }
            }
        }
    }
    let result = json!({
        "query":path,"native":native,"additive":additive,"ecs_reuse":ecs_reuse,
        "documentation_status":if native.is_some(){"native_definition_available"}else if ecs_reuse.is_some(){"ecs_derived_definition_available"}else if additive.is_some(){"additive_definition_available"}else{"native_definition_unavailable"},
        "definition":{"id":id,"kind":entry.kind,"module":entry.module,"evaluated_sha256":hash,"metadata":header(&value)},
        "schema_constraints":value.get("schema").map(header),
        "declarations":walk.declarations,"unexpanded_relation_blocks":walk.relations,
        "related_native_fields":related,"related_native_fields_total":related_count,"related_native_fields_truncated":related_count>32,
        "qualification":{"typed_grammar":"checked","plan_admission":"not_evaluated","semantic_mapping":"not_evaluated",
            "absence_means_forbidden":false,"scope":"exact declarations within one definition; relations and inherited usages are not expanded"}
    });
    encoded_size(&result, RESULT_BYTES)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_budget_rejects_a_large_scalar_before_decode_and_projection() {
        let value = json!({"payload":"x".repeat(16*1024*1024+1)});
        assert!(bounded(&value).is_err());
    }

    #[test]
    fn result_budget_stops_collection_before_retaining_an_oversized_declaration() {
        let mut walk = Walk {
            target: "field",
            declarations: Vec::new(),
            relations: Vec::new(),
            declaration_bytes: 0,
        };
        let result = walk.hit(
            "field_rule",
            "field",
            "/fields/field",
            json!({"allowed_values":["x".repeat(1_048_576)]}),
            &[],
        );
        assert!(result.is_err());
        assert!(walk.declarations.is_empty());
    }

    #[test]
    fn wide_shared_context_with_absent_target_is_traversed_without_materializing_results()
    -> Result<(), Error> {
        let fields: serde_json::Map<String, Value> = (0..10_000)
            .map(|i| (format!("field_{i}"), json!({})))
            .collect();
        let schema = json!({"format_version":1,"fields":fields,"any_of":[vec!["field_0";20_000]]});
        bounded(&schema)?;
        let _: crate::model::fields::FieldSchema = serde_json::from_value(schema.clone())?;
        let mut walk = Walk {
            target: "absent",
            declarations: Vec::new(),
            relations: Vec::new(),
            declaration_bytes: 0,
        };
        walk.body(&schema, "", "/schema", &[])?;
        assert!(walk.declarations.is_empty());
        assert_eq!(walk.declaration_bytes, 0);
        Ok(())
    }

    #[test]
    fn retained_catalogue_volume_has_a_finite_consultation_budget() -> Result<(), Error> {
        bounded(&Value::Array(vec![Value::Null; 150_086]))?;
        bounded(&Value::Array(vec![Value::Null; 199_999]))?;
        assert!(bounded(&Value::Array(vec![Value::Null; 200_000])).is_err());
        Ok(())
    }

    #[test]
    fn source_depth_node_and_key_limits_are_checked() {
        let mut deep = Value::Null;
        for _ in 0..65 {
            deep = Value::Array(vec![deep]);
        }
        assert!(bounded(&deep).is_err());
        assert!(bounded(&Value::Array(vec![Value::Null; 200_001])).is_err());
        let keys = serde_json::Map::from_iter([("k".repeat(4097), Value::Null)]);
        assert!(bounded(&Value::Object(keys)).is_err());
    }

    #[test]
    fn cumulative_declaration_budget_keeps_only_already_admitted_results() -> Result<(), Error> {
        let mut walk = Walk {
            target: "field",
            declarations: Vec::new(),
            relations: Vec::new(),
            declaration_bytes: 0,
        };
        let rule = json!({"allowed_values":["x".repeat(600_000)]});
        walk.hit("field_rule", "field", "/fields/field", rule.clone(), &[])?;
        assert!(
            walk.hit("field_rule", "field", "/variant/fields/field", rule, &[])
                .is_err()
        );
        assert_eq!(walk.declarations.len(), 1);
        assert!(walk.declaration_bytes <= RESULT_BYTES);
        Ok(())
    }
}
