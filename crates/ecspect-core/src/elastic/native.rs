mod destination;
// Destination mapping from a compiled native FieldSchema, without a duplicate field contract.
use super::invalid;
use crate::{Error, ecs::EcsReference, raw_document::KeyBoundary, validation::SchemaPlan};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// A deterministic create-index body. Not proof of installation, validation or publication.
pub struct NativeMapping {
    body: Value,
    fingerprint: String,
}
impl NativeMapping {
    /// Include all admitted branches; preserve native types and upstream parameters.
    /// Extra fields stay in stored `_source`, unindexed. Native validation remains mandatory.
    ///
    /// # Errors
    /// Refuses shape conflicts, paths crossing nonstructural boundaries, or invalid native metadata.
    pub fn from_schema(plan: &SchemaPlan) -> Result<Self, Error> {
        Self::from_shape(plan.mapping_shape()?)
    }
    /// Map the exact selected components, including custom-package source identity.
    pub fn from_selection(plan: &crate::validation::ValidationPlan) -> Result<Self, Error> {
        let mut mapping = Self::from_shape(plan.mapping_shape()?)?;
        mapping.body["mappings"]["_meta"]["selection_source_sha256"] =
            json!(plan.mapping_source_fingerprint()?);
        if let Some(composition) = plan.composition() {
            mapping.body["mappings"]["_meta"]["composition_sha256"] =
                json!(composition.fingerprint()?);
            mapping.body["mappings"]["_meta"]["catalogue_advisories"] =
                serde_json::to_value(composition.deprecations())?;
        }
        mapping.seal()?;
        Ok(mapping)
    }
    /// One index envelope for all configured selections; never a publication receipt.
    pub fn from_dataset(plan: &crate::dataset::DatasetPlan) -> Result<Self, Error> {
        let mut mapping = Self::from_shape(plan.mapping_shape()?)?;
        let meta = &mut mapping.body["mappings"]["_meta"];
        meta["dataset_source_sha256"] = json!(plan.source_fingerprint());
        meta["catalogue_sha256"] = json!(plan.catalogue_fingerprint());
        meta["dataset"] = json!(plan.config().dataset);
        meta["selection_ids"] = json!(plan.selection_ids().collect::<Vec<_>>());
        if let Some(composition) = plan.composition() {
            meta["composition_sha256"] = json!(composition.fingerprint()?);
            meta["catalogue_advisories"] = serde_json::to_value(composition.deprecations())?;
        }
        mapping.seal()?;
        Ok(mapping)
    }
    fn from_shape(shape: crate::validation::MappingShape) -> Result<Self, Error> {
        let reference = EcsReference::load()?;
        let mut definitions = BTreeMap::new();
        let mut templates = Vec::new();
        for (path, field) in shape.fields() {
            if field.has_literal_parent() {
                let (parent, _) = path
                    .rsplit_once('.')
                    .ok_or_else(|| invalid("missing flattened parent"))?;
                if reference.field_type(parent) != Some("flattened") {
                    return Err(invalid(format!("invalid flattened mapping parent: {path}")));
                }
                let mut mapping = reference.mapping_parameters(parent)?;
                mapping["type"] = json!("flattened");
                match definitions.get(parent) {
                    Some(previous) if previous != &mapping => {
                        return Err(invalid(format!(
                            "flattened parent mapping conflict: {parent}"
                        )));
                    }
                    _ => {
                        definitions.insert(parent.to_string(), mapping);
                    }
                }
                continue;
            }
            let mut mapping = if reference.fields.contains_key(path) {
                reference.mapping_parameters(path)?
            } else {
                json!({})
            };
            mapping["type"] = json!(field.kind());
            match field.kind() {
                "json" => mapping = json!({"type":"object","enabled":false}),
                "object" | "nested" => {
                    if field.boundary() == KeyBoundary::Dictionary {
                        mapping["dynamic"] = json!(true);
                        mapping["subobjects"] = json!(false);
                        let name = format!("dictionary_{}", templates.len());
                        templates.push(json!({name:{"match_pattern":"regex","path_match":format!("(?s)^{}\\..+$",regex::escape(path)),"mapping":{"type":"keyword"}}}));
                    } else {
                        mapping["dynamic"] = json!(false);
                        mapping["properties"] = json!({});
                    }
                }
                "long" | "integer" | "short" | "byte" | "double" | "float" | "half_float"
                | "scaled_float" => mapping["coerce"] = json!(false),
                "date" => mapping["format"] = json!("strict_date_optional_time||epoch_millis"),
                _ => {}
            }
            if let Some(native) = reference.fields.get(path) {
                let mut multi = Map::new();
                let prefix = format!("{path}.");
                for (name, kind) in &native.multi_fields {
                    let child = name
                        .strip_prefix(&prefix)
                        .filter(|name| !name.is_empty() && !name.contains('.'))
                        .ok_or_else(|| invalid(format!("invalid ECS multifield: {name}")))?;
                    multi.insert(child.to_string(), json!({"type":kind}));
                }
                if !multi.is_empty() {
                    mapping["fields"] = Value::Object(multi);
                }
            }
            match definitions.entry(path.clone()) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(mapping);
                }
                std::collections::btree_map::Entry::Occupied(entry) if entry.get() != &mapping => {
                    return Err(invalid(format!("mapping definition conflict: {path}")));
                }
                _ => {}
            }
        }
        let mut properties = Map::new();
        for (path, mapping) in definitions {
            insert(&mut properties, &path, mapping)?;
        }
        let reference_hash: String =
            Sha256::digest(include_bytes!("../../reference/ecs/9.5.0.ncl"))
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
        let mut mapping = Self {
            body: json!({
                "settings":{"index.mapping.source.mode":"stored"},
                "mappings":{"dynamic":false,"properties":properties,"dynamic_templates":templates,
                    "_meta":{"native_field_mapping":"compiled-schema-shape","ecs_version":reference.version(),
                    "ecs_source_sha256":reference.source_sha256(),"ecs_reference_sha256":reference_hash,
                    "extra_fields":"retained_unindexed","validation":"native_plan_required",
                    "index_precision":"backend_type_specific","publication":"not_confirmed"}}
            }),
            fingerprint: String::new(),
        };
        mapping.seal()?;
        Ok(mapping)
    }
    fn seal(&mut self) -> Result<(), Error> {
        // The body is generated from a bounded compiled shape. Canonicalize
        // this owned request, preserving arrays and exact numeric values.
        self.body.sort_all_objects();
        self.fingerprint = Sha256::digest(serde_json::to_vec(&self.body)?)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Ok(())
    }
    /// Content identity of this exact create-index body, not installed-state proof.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
    pub fn index_body(&self) -> &Value {
        &self.body
    }
}
fn insert(properties: &mut Map<String, Value>, path: &str, mapping: Value) -> Result<(), Error> {
    if let Some((head, tail)) = path.split_once('.') {
        let entry = properties
            .entry(head)
            .or_insert_with(|| json!({"type":"object","dynamic":false,"properties":{}}));
        let children = entry
            .get_mut("properties")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| invalid(format!("mapping crosses a nonstructural field: {path}")))?;
        insert(children, tail, mapping)
    } else {
        if properties.insert(path.to_string(), mapping).is_some() {
            return Err(invalid(format!("duplicate mapping path: {path}")));
        }
        Ok(())
    }
}
