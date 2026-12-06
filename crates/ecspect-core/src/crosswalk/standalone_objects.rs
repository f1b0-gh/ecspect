//! Structural correspondences for source objects without an event route.
use super::{invalid, native::Links, pinned_reference, resolve_source, schema_selection};
use crate::{
    Error,
    catalogue::Catalogue,
    model::Definition,
    snapshot::Snapshot,
    validation::{Selection, ValidationPlan},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const REGISTRY: &str = "correspondences/standalone-objects.ncl";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mapping {
    id: String,
    source_object: String,
    record: String,
    object: String,
    root: String,
    fields: Vec<String>,
}

pub(super) fn append(
    catalogue: &Catalogue,
    source: &Value,
    snapshot: &Snapshot,
    first_id: usize,
    links: &mut Links,
) -> Result<(), Error> {
    let Some(pin) = snapshot.files.get(REGISTRY) else {
        return Ok(());
    };
    let registry = catalogue.repository_root()?.join(REGISTRY);
    let declarations: Vec<Mapping> = serde_json::from_value(pinned_reference(&registry, pin)?)?;
    let mut identities = BTreeSet::new();
    if declarations.len() > 64 {
        return Err(invalid("standalone object mapping limit exceeded"));
    }
    for mapping in declarations {
        if mapping.id.is_empty()
            || !identities.insert(mapping.id.clone())
            || mapping.fields.is_empty()
            || mapping.fields.len() > 256
        {
            return Err(invalid("invalid standalone object mapping"));
        }
        let Definition::ExtensionObject(object) = catalogue.typed_definition(&mapping.object)?
        else {
            return Err(invalid(
                "standalone mapping requires extension object authority",
            ));
        };
        let metadata: BTreeMap<_, _> = object
            .fields
            .iter()
            .filter(|field| !field.deprecated)
            .map(|field| (field.path.as_str(), field.kind.as_str()))
            .collect();
        let selection = Selection::Record {
            definition: mapping.record.clone(),
        };
        let plan = ValidationPlan::compile(catalogue, &selection)?;
        if plan.object_selector(&mapping.root)?.is_array_leaf() {
            return Err(invalid("standalone mapping requires a scalar record owner"));
        }
        let record = catalogue.definition(&mapping.record)?;
        let modules = [&mapping.record, &mapping.object]
            .into_iter()
            .map(|id| {
                catalogue
                    .entry(id)
                    .and_then(|entry| entry.module.to_str())
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("standalone target definition has no module"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let group = format!("native:{}", mapping.id);
        let mut fields = BTreeSet::new();
        for path in &mapping.fields {
            if !fields.insert(path) || path.contains("[]") {
                return Err(invalid(
                    "standalone member paths must be unique and unmarked",
                ));
            }
            let source_path = format!("object:{}.{}", mapping.source_object, path);
            let resolved = resolve_source(source, &source_path).map_err(invalid)?;
            let target = format!("{}.{path}", mapping.root);
            let pointer = format!(
                "/schema/fields/{}/fields/{}",
                mapping.root,
                path.replace('.', "/fields/")
            );
            let layout = schema_selection(&record, &target, &pointer).map_err(invalid)?;
            let canonical = resolved["canonical"]
                .as_str()
                .ok_or_else(|| invalid("missing source identity"))?;
            let (owner, field) = canonical
                .strip_prefix("objects.")
                .and_then(|path| path.split_once(".attributes."))
                .ok_or_else(|| invalid("standalone source must be an object member"))?;
            let descriptor = &source["objects"][owner]["attributes"][field];
            let kind = match descriptor["type"].as_str() {
                Some("string_t") if plan.occurrence_scalar(&target, true) => "keyword",
                Some("integer_t") if plan.occurrence_scalar(&target, false) => {
                    let domain = descriptor["enum"].as_object().ok_or_else(|| {
                        invalid("standalone integer requires a pinned code domain")
                    })?;
                    let mut codes = domain
                        .keys()
                        .map(|code| {
                            code.parse::<i64>()
                                .map_err(|_| invalid("invalid standalone source code"))
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    codes.sort_unstable();
                    if codes.is_empty() || layout["rule"]["allowed_values"] != json!(codes) {
                        return Err(invalid("standalone code domain differs from pinned OCSF"));
                    }
                    "long"
                }
                Some("object_t") if plan.object_selector(&target).is_ok() => "object",
                _ => return Err(invalid("unsupported standalone projection domain")),
            };
            let arrays = resolved["arrays"]
                .as_array()
                .ok_or_else(|| invalid("source array authority missing"))?;
            let expected_arrays = arrays
                .iter()
                .map(|part| {
                    part.as_str()
                        .map(|name| format!("{}.{name}", mapping.root))
                        .ok_or_else(|| invalid("invalid source array path"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let metadata_matches = match metadata.get(target.as_str()) {
                Some(declared) => *declared == kind,
                None if kind == "object" => {
                    let prefix = format!("{target}.");
                    metadata
                        .range(prefix.as_str()..)
                        .next()
                        .is_some_and(|(path, _)| path.starts_with(&prefix))
                }
                None => false,
            };
            if !metadata_matches
                || layout["arrays"] != json!(expected_arrays)
                || layout["rule"]["required"].as_bool().unwrap_or_default()
                    != (descriptor["requirement"] == "required")
            {
                return Err(invalid(
                    "standalone mapping record differs from source type, cardinality or presence",
                ));
            }
            links.rows.push(json!({
                "id":first_id+links.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native",
                "group":group,"source":source_path,"canonical":canonical,"source_resolution":resolved,
                "target":target,"target_type":kind,"nickel_definitions":modules,
                "target_context":{"operation":"standalone_object_mapping","layout":layout,
                    "record":selection,"source_description":descriptor["description"],"event_routes":[]},
                "provenance":{"declaration":REGISTRY,"source_object":mapping.source_object,
                    "catalogue_sha256":snapshot.sha256,"qualification":"compiled_standalone_record_paths"},
                "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
            }));
        }
        links.selected_modules.extend(modules);
        links
            .groups
            .push(json!({"id":group,"path":REGISTRY,"declaration":{
                "kind":"standalone_object","source_object":mapping.source_object,"record":selection,
                "object":mapping.object,"target_root":mapping.root,"event_routes":[]
            }}));
    }
    Ok(())
}
