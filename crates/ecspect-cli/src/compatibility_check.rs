//! Source-stable static compatibility sweep, distinct from full schema admission.
use ecspect_core::{
    Error,
    catalogue::{Catalogue, Kind},
    compatibility::{Compatibility, Finding},
    model::{Definition, definitions::ObjectDef},
    snapshot,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::Path,
    process::Command,
};
const SIZE: usize = 8;
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
pub fn supported(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Event | Kind::NativeObject | Kind::ExtensionObject
    )
}
pub fn batch(root: &Path, ids: &[String]) -> Result<Value, Error> {
    if !(1..=SIZE).contains(&ids.len()) || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
        return Err(invalid("compatibility batch requires 1..8 unique IDs"));
    }
    let catalogue = Catalogue::load(root)?;
    let checker = Compatibility::load()?;
    let mut rows = Vec::new();
    for id in ids {
        let entry = catalogue
            .entries()
            .find(|e| e.id == *id)
            .ok_or_else(|| invalid(format!("unknown catalogue id: {id}")))?;
        if !supported(entry.kind) {
            return Err(invalid("unsupported static definition kind"));
        }
        let definition = catalogue.typed_definition(id)?;
        let findings = checker.check_definition(id, &definition)?;
        let (name, object) = match &definition {
            Definition::Event(e) => (e.class.as_str(), None),
            Definition::NativeObject(o) | Definition::ExtensionObject(o) => {
                (o.name.as_str(), Some(o))
            }
            _ => return Err(invalid("unsupported static definition kind")),
        };
        rows.push(
            json!({"id":id,"kind":entry.kind,"name":name,"object":object,"findings":findings}),
        );
    }
    Ok(json!(rows))
}
pub fn check(root: &Path) -> Result<Value, Error> {
    let before = snapshot::capture(root)?;
    Compatibility::check_root(root)?;
    let catalogue = Catalogue::load(root)?;
    let checker = Compatibility::load()?;
    let (selected, unvalidated): (Vec<_>, Vec<_>) =
        catalogue.entries().partition(|e| supported(e.kind));
    let executable = env::current_exe()?;
    let mut findings = Vec::<Finding>::new();
    let mut names = BTreeMap::<(bool, String), String>::new();
    let mut objects = BTreeMap::new();
    let mut batches = 0_usize;
    let mut by_kind = BTreeMap::<Kind, usize>::new();
    for chunk in selected.chunks(SIZE) {
        let output = Command::new(&executable)
            .arg("catalogue-ecs-batch")
            .arg(root)
            .args(chunk.iter().map(|e| e.id.as_str()))
            .output()?;
        if !output.status.success() {
            return Err(invalid(format!(
                "compatibility worker failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
        let value: Value = serde_json::from_slice(&output.stdout)?;
        let rows = value
            .as_array()
            .filter(|rows| rows.len() == chunk.len())
            .ok_or_else(|| invalid("compatibility receipt count mismatch"))?;
        for (row, entry) in rows.iter().zip(chunk) {
            if row.as_object().is_none_or(|r| r.len() != 5)
                || row["id"] != entry.id
                || row["kind"] != json!(entry.kind)
            {
                return Err(invalid("compatibility receipt identity mismatch"));
            }
            let name = row["name"]
                .as_str()
                .ok_or_else(|| invalid("compatibility receipt missing name"))?;
            let object: Option<ObjectDef> = serde_json::from_value(row["object"].clone())?;
            if (entry.kind == Kind::Event) != object.is_none()
                || object.as_ref().is_some_and(|o| o.name != name)
            {
                return Err(invalid("compatibility object identity mismatch"));
            }
            if let Some(object) = object {
                objects.insert(entry.id.clone(), object);
            }
            if let Some(previous) =
                names.insert((entry.kind == Kind::Event, name.into()), entry.id.clone())
            {
                let mut finding = Finding::error(
                    if entry.kind == Kind::Event {
                        "V1"
                    } else {
                        "O1"
                    },
                    name,
                    format!("name also declared by {previous}"),
                );
                finding.definition = Some(entry.id.clone());
                findings.push(finding);
            }
            let local: Vec<Finding> = serde_json::from_value(row["findings"].clone())?;
            if local
                .iter()
                .any(|f| f.definition.as_deref() != Some(entry.id.as_str()))
            {
                return Err(invalid("diagnostic definition mismatch"));
            }
            findings.extend(local);
            *by_kind.entry(entry.kind).or_default() += 1;
        }
        batches += 1;
    }
    findings.extend(checker.check_objects(&objects));
    let custom_field_paths = objects
        .values()
        .flat_map(|o| o.fields.iter().map(|f| f.path.as_str()))
        .collect::<BTreeSet<_>>()
        .len();
    findings.sort();
    findings.dedup();
    if before != snapshot::capture(root)? {
        return Err(invalid("Nickel inputs changed during compatibility check"));
    }
    Ok(
        json!({"checks_passed":findings.is_empty(),"findings":findings,"checked_definitions":selected.len(),"by_kind":by_kind,
        "custom_field_paths":custom_field_paths,"worker_batches":batches,"max_definitions_per_worker":SIZE,"unvalidated":unvalidated,
        "source_sha256":before.sha256,"full_catalogue_validation":false,"event_validation":false,
        "checked_scope":["field_namespaces","native_types","scalar_parent_collisions","class_names_domains_categories_activities","object_names_role_membership_identity","native_field_entity_role_bindings","generic_within_ancestor_chains","custom_leaf_types_vocabularies_substring_type","duplicate_names_and_custom_paths","custom_path_role_entity_bindings","native_concept_duplication","specialized_nested_metadata_bindings"],
        "pending_checks":["field_schema_constraints","profiles_states_records_auxiliary_modules","event_data"]}),
    )
}
