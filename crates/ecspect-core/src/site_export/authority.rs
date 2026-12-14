use super::{Error, array, invalid, text};
use crate::{catalogue::Catalogue, ecs::EcsReference};
use serde_json::Value;
use std::collections::{BTreeMap, btree_map::Entry};

fn declares(definition: &Value, path: &str, kind: &str, ecs: &EcsReference) -> bool {
    definition["fields"].as_array().is_some_and(|fields| {
        fields
            .iter()
            .any(|field| field["path"] == path && field["type"] == kind)
    }) || (ecs.field_type(path) == Some(kind)
        && definition["ecs_fields"].as_object().is_some_and(|roles| {
            roles
                .values()
                .filter_map(Value::as_array)
                .flatten()
                .any(|field| field == path)
        }))
}

fn supports(value: &Value, module: &str, declaration: &Value, ecs: &EcsReference) -> bool {
    match value {
        Value::Array(values) => values
            .iter()
            .any(|item| supports(item, module, declaration, ecs)),
        Value::Object(object) => {
            if let (Some(path), Some(kind), Some(owners)) = (
                value["path"].as_str(),
                value["type"].as_str(),
                value["nickel_definitions"].as_array(),
            ) {
                return owners.iter().any(|owner| owner == module)
                    && declares(declaration, path, kind, ecs);
            }
            object
                .values()
                .any(|item| supports(item, module, declaration, ecs))
        }
        _ => false,
    }
}

/// A pinned ECS type may be placed by a Nickel object or accompanied by a
/// typed supporting field (for example a container occurrence reference).
pub(super) fn check_owners(
    row: &Value,
    catalogue: &Catalogue,
    modules: &BTreeMap<String, &str>,
    cache: &mut BTreeMap<String, Value>,
    ecs: &EcsReference,
) -> Result<(), Error> {
    for owner in array(&row["nickel_definitions"])? {
        let module = text(owner)?;
        let declaration = match cache.entry(module.to_owned()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let id = modules
                    .get(module)
                    .filter(|_| module.starts_with("objects/"))
                    .ok_or_else(|| {
                        invalid("ECS placement owner is not a declared Nickel object")
                    })?;
                entry.insert(catalogue.definition(id)?)
            }
        };
        let direct = declares(
            declaration,
            text(&row["target"])?,
            text(&row["target_type"])?,
            ecs,
        );
        let supporting = || {
            row["target_context"].as_object().is_some_and(|context| {
                context.iter().any(|(key, value)| {
                    (key.ends_with("authority") || key.ends_with("authorities"))
                        && supports(value, module, declaration, ecs)
                })
            })
        };
        if !direct && !supporting() {
            return Err(invalid(format!(
                "unverified Nickel placement owner {module} for ECS field {}",
                row["target"]
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn checks_direct_and_supporting_placement_types_against_their_owner() -> Result<(), Error> {
        let ecs = EcsReference::load()?;
        let owner = "objects/native/cloud/main.ncl";
        let declaration = json!({"ecs_fields":{"cloud":["cloud.region"]},
            "fields":[{"path":"example.container_ref","type":"keyword"}]});
        assert!(declares(&declaration, "cloud.region", "keyword", &ecs));
        assert!(!declares(&declaration, "cloud.region", "long", &ecs));
        let mut authority =
            json!([{"path":"example.container_ref","type":"keyword","nickel_definitions":[owner]}]);
        assert!(supports(&authority, owner, &declaration, &ecs));
        assert!(!supports(&authority, "unrelated", &declaration, &ecs));
        authority[0]["type"] = json!("long");
        assert!(!supports(&authority, owner, &declaration, &ecs));
        authority[0]["path"] = json!("cloud.region");
        assert!(!supports(&authority, owner, &declaration, &ecs));
        Ok(())
    }
}
