//! Native path/coverage audit. Structural evidence never certifies a conversion.
pub(crate) mod analytic_sensor_correspondences;
mod csv;
mod native;
mod native_worker;
mod standalone_objects;
pub(crate) use native::iam_privilege_descriptions;
pub(crate) mod scope;
pub(crate) mod smb_dce_rpc_correspondences;
use crate::{Error, conversion::OcsfRelease, ecs::EcsReference};
pub(crate) use scope::excluded_shared_ocsf_attributes_for_release;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
    process::Command,
};

type Check<T> = Result<T, String>;

pub(crate) fn excluded_shared_ocsf_attributes() -> Result<BTreeSet<String>, Error> {
    excluded_shared_ocsf_attributes_for_release(OcsfRelease::V1_9_0)
}

/// Compile one native correspondence in a disposable trusted CLI process.
/// The audit verifies this bounded metadata receipt against its source snapshot.
/// This does not serialize a reusable validation plan or certify a whole class.
pub fn prepare_native(root: &Path, id: &str) -> Result<Value, Error> {
    native_worker::compile(root, id)
}

/// Internal bounded batch protocol; emits receipts only after all bindings pass.
pub fn prepare_native_batch(root: &Path, ids: &[&str]) -> Result<Value, Error> {
    prepare_native_batch_for_release(root, ids, OcsfRelease::V1_9_0)
}

pub fn prepare_native_batch_for_release(
    root: &Path,
    ids: &[&str],
    release: OcsfRelease,
) -> Result<Value, Error> {
    Ok(Value::Array(native_worker::compile_many(
        root, ids, release,
    )?))
}

/// Inventory the full pinned reference and distinguish retained work from exclusions.
pub fn inventory_source(
    source: &Value,
    references: &BTreeMap<String, Vec<usize>>,
) -> Result<Value, Error> {
    let release = match source.get("version") {
        Some(version) => OcsfRelease::parse(text(version))?,
        None => OcsfRelease::V1_9_0,
    };
    let scope = scope::DeliveryScope::new(source, release)?;
    inventory_with_inheritance(source, references, &BTreeMap::new(), &scope)
}

fn inventory_with_inheritance(
    source: &Value,
    references: &BTreeMap<String, Vec<usize>>,
    inherited_references: &BTreeMap<String, Vec<usize>>,
    scope: &scope::DeliveryScope,
) -> Result<Value, Error> {
    let historical = &scope.definitions;
    let mut inventory = Vec::new();
    let mut coverage = Vec::new();
    let mut families = BTreeMap::<String, Value>::new();
    let mut remaining = 0;
    let mut historically_excluded = 0;
    let mut excluded = 0;
    let mut linked_total = 0;
    for kind in ["classes", "objects"] {
        for (name, definition) in object(&source[kind])? {
            let mut linked = 0;
            let mut absent = 0;
            let mut omitted = 0;
            for (field, attribute) in object(&definition["attributes"])? {
                let canonical = format!("{kind}.{name}.attributes.{field}");
                let direct = references
                    .get(&canonical)
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                let reason = scope.attribute_reason(&canonical);
                let inherited = inherited_references
                    .get(&canonical)
                    .filter(|_| reason.is_none());
                let mut ids = direct.to_vec();
                if let Some(inherited) = inherited {
                    ids.extend(inherited);
                    ids.sort_unstable();
                    ids.dedup();
                }
                let was_excluded = historical.contains(&(kind.into(), name.clone()));
                if was_excluded {
                    historically_excluded += 1;
                }
                let status = if reason.is_some() {
                    excluded += 1;
                    omitted += 1;
                    "excluded"
                } else if ids.is_empty() {
                    remaining += 1;
                    absent += 1;
                    "unlinked"
                } else {
                    linked += 1;
                    linked_total += 1;
                    "paths_verified"
                };
                let mut item = json!({"canonical":canonical,"type":attribute["type"],"array":attribute["is_array"]==true,"child_object":attribute["object_type"],"requirement":attribute["requirement"],"profiles":attribute["profiles"],"deprecated":attribute.get("@deprecated"),"status":status,"mapping_rows":ids,"historically_excluded":was_excluded,"delivery_in_scope":reason.is_none(),"exclusion_reason":reason});
                if let Some(inherited) = inherited {
                    item["direct_mapping_rows"] = json!(direct);
                    item["inherited_mapping_rows"] = json!(inherited);
                }
                inventory.push(item);
                if reason.is_some() {
                    continue;
                }
                let signature = serde_json::to_string(&(field, attribute))?;
                let family = families.entry(signature).or_insert_with(
                    || json!({"attribute":field,"definition":attribute,"linked":[],"unlinked":[]}),
                );
                let key = if ids.is_empty() { "unlinked" } else { "linked" };
                family[key]
                    .as_array_mut()
                    .ok_or_else(|| invalid("invalid review family"))?
                    .push(json!(canonical));
            }
            coverage.push(json!({"kind":kind,"definition":name,"attributes":linked+absent+omitted,"in_scope_attributes":linked+absent,"linked":linked,"unlinked":absent,"excluded":omitted}));
        }
    }
    let review_families: Vec<_> = families
        .into_values()
        .filter(|v| v["unlinked"].as_array().is_some_and(|a| !a.is_empty()))
        .collect();
    Ok(
        json!({"source_inventory":inventory,"coverage":coverage,"review_families":review_families,
        "in_scope_attributes":inventory.len()-excluded,"linked_attributes":linked_total,"unlinked_attributes":remaining,"historically_excluded_attributes":historically_excluded,"excluded_attributes":excluded}),
    )
}

/// Query a generated report; conditions remain linked to the Nickel group.
pub fn lookup(path: &Path, term: &str) -> Result<Value, Error> {
    let data: Value = serde_json::from_slice(&fs::read(path)?)?;
    let rows = array(&data)?;
    Ok(
        json!({"query":term,"rows":rows.iter().filter(|r|r["source"]==term || r["canonical"]==term || r["target"]==term).collect::<Vec<_>>(),"status":"report lookup, not semantic certification"}),
    )
}

/// Read the complete original audit for a declaration, with every ancestor intact.
pub fn explain(run: &Path, evaluator: &Path, id: &str) -> Result<Value, Error> {
    let registry = run.join("correspondences");
    let groups = evaluated(evaluator, &registry.join("groups.ncl"))?;
    let group = groups.get(id).ok_or_else(|| invalid("unknown group"))?;
    let audits = evaluated(evaluator, &registry.join("audits.ncl"))?;
    let audit = audits
        .get(text(&group["audit"]))
        .ok_or_else(|| invalid("missing audit"))?;
    let declaration = audit
        .pointer(text(&group["pointer"]))
        .ok_or_else(|| invalid("missing declaration"))?;
    Ok(
        json!({"group":id,"declaration":declaration,"complete_audit_context":audit,"status":"documented conditions, not executable conversion"}),
    )
}
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn text(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}
fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}
fn array(value: &Value) -> Result<&Vec<Value>, Error> {
    value.as_array().ok_or_else(|| invalid("expected array"))
}
fn object(value: &Value) -> Result<&serde_json::Map<String, Value>, Error> {
    value.as_object().ok_or_else(|| invalid("expected object"))
}
fn evaluated(binary: &Path, path: &Path) -> Result<Value, Error> {
    let result = Command::new(binary).arg("inspect").arg(path).output()?;
    if !result.status.success() {
        return Err(invalid(format!(
            "{}: {}",
            path.display(),
            String::from_utf8_lossy(&result.stderr)
        )));
    }
    Ok(serde_json::from_slice(&result.stdout)?)
}

/// Attribute inheritance is structural and conditional on the concrete mapping.
fn inherited_attributes(source: &Value, owner: &str, name: &str, field: &Value) -> Vec<Value> {
    let objects = &source["objects"];
    let mut via = vec![owner];
    let mut current = owner;
    let mut inherited = Vec::new();
    while let Some(parent) = objects[current]["extends"].as_str() {
        if via.contains(&parent) || via.len() == 32 {
            return Vec::new();
        }
        if objects[parent]["attributes"].get(name) != Some(field) {
            break;
        }
        via.push(parent);
        inherited
            .push(json!({"canonical":format!("objects.{parent}.attributes.{name}"),"via":via}));
        current = parent;
    }
    inherited
}

/// Resolve one finite path. Track every traversed owner/array; never infer class scope.
pub fn resolve_source(source: &Value, reference: &str) -> Check<Value> {
    let (namespace, rest) = if let Some(s) = reference.strip_prefix("class:") {
        (Some("classes"), s.to_owned())
    } else if let Some(s) = reference.strip_prefix("object:") {
        (Some("objects"), s.to_owned())
    } else if let Some((kind, rest)) = reference.split_once('.') {
        if matches!(kind, "classes" | "objects") {
            let (root, tail) = rest
                .split_once(".attributes.")
                .ok_or("invalid canonical path")?;
            (Some(kind), format!("{root}.{tail}"))
        } else {
            (None, reference.to_owned())
        }
    } else {
        return Err("not a field path".into());
    };
    let (root, tail) = rest.split_once('.').ok_or("missing root")?;
    let kinds: Vec<_> = ["classes", "objects"]
        .into_iter()
        .filter(|k| namespace.is_none_or(|n| n == *k) && source[*k].get(root).is_some())
        .collect();
    if kinds.len() != 1 {
        return Err("absent or ambiguous root".into());
    }
    let mut kind = kinds[0];
    let mut owner = root;
    let mut definition = &source[kind][owner];
    let parts: Vec<_> = tail.split('.').collect();
    let mut arrays = Vec::new();
    let mut profiles = BTreeSet::new();
    let mut owners = vec![(kind, owner)];
    let mut path = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let name = part.strip_suffix("[]").unwrap_or(part);
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err("invalid path expression".into());
        }
        let field = definition["attributes"]
            .get(name)
            .ok_or_else(|| format!("missing {kind}.{owner}.{name}"))?;
        if part.ends_with("[]") && field["is_array"] != true {
            return Err("array marker on scalar".into());
        }
        path.push(name);
        if field["is_array"] == true {
            arrays.push(path.join("."));
        }
        profiles.extend(strings(&field["profiles"]));
        if i + 1 == parts.len() {
            let mut resolved = json!({"canonical":format!("{kind}.{owner}.attributes.{name}"),"type":field["type"],"arrays":arrays,"profiles":profiles,"owners":owners});
            if kind == "objects" {
                let inherited = inherited_attributes(source, owner, name, field);
                if !inherited.is_empty() {
                    resolved["inherited_attributes"] = json!(inherited);
                }
            }
            return Ok(resolved);
        }
        owner = field["object_type"]
            .as_str()
            .ok_or("no concrete child object")?;
        kind = "objects";
        definition = source[kind].get(owner).ok_or("unknown child object")?;
        owners.push((kind, owner));
    }
    Err("empty path".into())
}

/// Exact selected FieldRule, including parent prohibitions and chosen variants.
pub fn schema_selection(definition: &Value, target: &str, pointer: &str) -> Check<Value> {
    let tail = pointer
        .strip_prefix("/schema/")
        .ok_or("expected schema rule pointer")?;
    let parts: Vec<_> = tail
        .split('/')
        .map(|p| p.replace("~1", "/").replace("~0", "~"))
        .collect();
    let mut node = &definition["schema"];
    let mut absolute = String::new();
    let mut arrays = Vec::new();
    let mut branches = Vec::new();
    let mut i = 0;
    let mut selected = false;
    while i < parts.len() {
        let relative = if absolute.is_empty() {
            target
        } else {
            target.strip_prefix(&format!("{absolute}.")).unwrap_or("")
        };
        if strings(&node["forbidden"])
            .iter()
            .any(|f| relative == *f || relative.starts_with(&format!("{f}.")))
        {
            return Err("forbidden by selected ancestor".into());
        }
        match parts[i].as_str() {
            "fields" if i + 1 < parts.len() => {
                let field = &parts[i + 1];
                node = node["fields"].get(field).ok_or("missing selected field")?;
                if !absolute.is_empty() {
                    absolute.push('.');
                }
                absolute.push_str(field);
                if node["cardinality"] == "array" {
                    arrays.push(absolute.clone());
                }
                i += 2;
                selected = true;
            }
            "variant" if i + 1 < parts.len() => {
                let discriminator = node["variant"]["field"]
                    .as_str()
                    .ok_or("missing discriminator")?;
                let field = if absolute.is_empty() {
                    discriminator.to_owned()
                } else {
                    format!("{absolute}.{discriminator}")
                };
                if parts[i + 1] == "cases" && i + 2 < parts.len() {
                    let choice = &parts[i + 2];
                    node = node["variant"]["cases"]
                        .get(choice)
                        .ok_or("missing variant case")?;
                    branches.push(json!({"field":field,"equals":choice}));
                    i += 3;
                } else if parts[i + 1] == "untagged" {
                    node = node["variant"]
                        .get("untagged")
                        .ok_or("missing untagged variant")?;
                    branches.push(json!({"field":field,"absent":true}));
                    i += 2;
                } else {
                    return Err("unsupported variant pointer".into());
                }
                selected = false;
            }
            _ => return Err("not a field-rule traversal".into()),
        }
    }
    if !selected || absolute != target || !node.is_object() {
        return Err("selected path differs from target".into());
    }
    Ok(json!({"arrays":arrays,"branches":branches,"rule":node,"pointer":pointer}))
}

fn classification(
    source: &Value,
    scope: &scope::DeliveryScope,
    rows: &Value,
    entries: &BTreeMap<String, String>,
    catalogue: &Path,
    evaluator: &Path,
) -> Result<Value, Error> {
    let mut cache = BTreeMap::new();
    let mut results = Vec::new();
    let mut covered = BTreeSet::new();
    let mut routes = 0;
    for row in array(rows)? {
        let name = text(&row["ocsf_classe"]);
        covered.insert(name.to_owned());
        let mut errors = Vec::new();
        if scope.definitions.contains(&("classes".into(), name.into())) {
            results.push(json!({"source_class":name,"target_definition":row["ecspect_definition"],
                "target":row["ecspect_cible"],"status":row["statut_correspondance_ocsf_vers_ecspect"],
                "source_activities":row["ocsf_activites"],"target_activities":row["ecspect_activites"],
                "verified_declared_routes":false,"diagnostics":[],
                "conditions":row["conditions_et_limites_correspondance"],"complete_equivalence":false,
                "delivery_in_scope":false,"exclusion_reason":"unmanned_systems_class_context"}));
            continue;
        }
        let class = &source["classes"][name];
        if class.is_null()
            || class["uid"].as_u64().map(|n| n.to_string()).as_deref()
                != Some(text(&row["ocsf_class_uid"]))
        {
            errors.push("source class/UID mismatch".to_owned());
        }
        let original = text(&row["ecspect_definition"]);
        let mut nickel = None;
        if !original.is_empty() {
            if let Some(module) = entries.get(original) {
                nickel = Some(module);
                if !cache.contains_key(original) {
                    let main = catalogue.join(module);
                    let metadata = main.with_file_name("metadata.ncl");
                    cache.insert(
                        original.to_owned(),
                        evaluated(
                            evaluator,
                            if metadata.is_file() { &metadata } else { &main },
                        )?,
                    );
                }
                if let Some(def) = cache.get(original) {
                    let actual = text(&def["class"]);
                    let actual = if actual.is_empty() {
                        text(&def["name"])
                    } else {
                        actual
                    };
                    if actual != text(&row["ecspect_cible"]) {
                        errors.push("Nickel target identity mismatch".into());
                    }
                    let source_activities: Vec<_> = text(&row["ocsf_activites"])
                        .split(" | ")
                        .filter(|v| !v.is_empty())
                        .collect();
                    let target_activities: Vec<_> = text(&row["ecspect_activites"])
                        .split(" | ")
                        .filter(|v| !v.is_empty())
                        .collect();
                    if source_activities.len() != target_activities.len() {
                        errors.push("activity pair count mismatch".into());
                    }
                    for (source_activity, target_activity) in
                        source_activities.iter().zip(target_activities)
                    {
                        let (id, caption) = source_activity
                            .split_once(": ")
                            .ok_or_else(|| invalid("invalid activity route"))?;
                        if matches!(id, "0" | "99")
                            || class["attributes"]["activity_id"]["enum"][id]["caption"] != caption
                        {
                            errors.push(format!("unqualified activity {source_activity}"));
                        }
                        if !def["activities"]
                            .as_array()
                            .is_some_and(|v| v.iter().any(|a| a["name"] == target_activity))
                        {
                            errors.push(format!("missing Nickel activity {target_activity}"));
                        }
                        routes += 1;
                    }
                }
            } else {
                errors.push("no Nickel target entry".into());
            }
        }
        results.push(json!({"source_class":name,"target_definition":nickel,"target":row["ecspect_cible"],"status":row["statut_correspondance_ocsf_vers_ecspect"],"source_activities":row["ocsf_activites"],"target_activities":row["ecspect_activites"],"verified_declared_routes":errors.is_empty(),"diagnostics":errors,"conditions":row["conditions_et_limites_correspondance"],"complete_equivalence":false,"delivery_in_scope":true,"exclusion_reason":null}));
    }
    let absent: Vec<_> = object(&source["classes"])?
        .keys()
        .filter(|n| {
            !covered.contains(*n)
                && !scope
                    .definitions
                    .contains(&("classes".into(), (*n).clone()))
        })
        .collect();
    let excluded_classes: Vec<_> = scope
        .definitions
        .iter()
        .filter_map(|(kind, name)| (kind == "classes").then_some(name))
        .collect();
    let retained = covered
        .iter()
        .filter(|name| !excluded_classes.contains(name))
        .count();
    Ok(
        json!({"in_scope_classes_accounted":retained,"excluded_classes":excluded_classes,"classes_accounted":covered.len(),"missing_classes":absent,"activity_routes":routes,"rows":results}),
    )
}

pub(crate) fn observable_links(
    source: &Value,
    crosswalk: &Value,
    definitions: &Value,
) -> Result<Value, Error> {
    let mut diagnostics = Vec::new();
    let mut ids = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut linked = 0;
    let enums = object(&source["objects"]["observable"]["attributes"]["type_id"]["enum"])?;
    for row in array(&crosswalk["ocsf_to_ecspect"])? {
        let id = row["ocsf_type_id"]
            .as_u64()
            .ok_or_else(|| invalid("observable id absent"))?
            .to_string();
        if !ids.insert(id.clone())
            || enums
                .get(&id)
                .is_none_or(|v| v["caption"] != row["ocsf_caption"])
        {
            diagnostics.push(format!("source observable type mismatch {id}"));
        }
        for name in strings(&row["ecspect_observables"]) {
            if definitions["observables"].get(name).is_none() {
                diagnostics.push(format!("missing Nickel observable {name}"));
            }
            if !array(&crosswalk["ecspect_to_ocsf"])?.iter().any(|v| {
                v["ecspect_observable"] == name
                    && v["ocsf_correspondences"].as_array().is_some_and(|links| {
                        links
                            .iter()
                            .any(|link| link["ocsf_type_id"] == row["ocsf_type_id"])
                    })
            }) {
                diagnostics.push(format!("missing reverse observable link {id}/{name}"));
            }
        }
        for property in strings(&row["ocsf_properties"]) {
            let exists = if let Some(p) = property.strip_prefix("dictionary.types.attributes.") {
                source["dictionary"]["types"]["attributes"].get(p).is_some()
            } else if let Some(p) = property.strip_prefix("dictionary.attributes.") {
                source["dictionary"]["attributes"].get(p).is_some()
            } else {
                resolve_source(source, property).is_ok()
            };
            if !exists {
                diagnostics.push(format!("missing source property {property}"));
            }
        }
    }
    for row in array(&crosswalk["ecspect_to_ocsf"])? {
        let name = text(&row["ecspect_observable"]);
        if !names.insert(name.to_owned())
            || definitions["observables"][name] != row["ecspect_definition"]
        {
            diagnostics.push(format!("Nickel observable declaration differs: {name}"));
        }
        if row["ocsf_correspondences"]
            .as_array()
            .is_some_and(|v| !v.is_empty())
        {
            linked += 1;
        }
        for other in array(&row["ocsf_correspondences"])? {
            let id = &other["ocsf_type_id"];
            if !array(&crosswalk["ocsf_to_ecspect"])?.iter().any(|v| {
                v["ocsf_type_id"] == *id && strings(&v["ecspect_observables"]).contains(&name)
            }) {
                diagnostics.push(format!("non-reciprocal observable link {name}/{id}"));
            }
        }
    }
    if ids.len() != enums.len() || names.len() != object(&definitions["observables"])?.len() {
        diagnostics.push("incomplete observable inventory".into());
    }
    Ok(
        json!({"ocsf_types":ids.len(),"nickel_definitions":names.len(),"nickel_with_declared_link":linked,"nickel_without_declared_link":names.len()-linked,"diagnostics":diagnostics,"semantic_equivalence":"conditional declared relations; not full object conversion"}),
    )
}

fn checked_entries(
    manifest: &Value,
    declared: &BTreeSet<String>,
) -> Result<BTreeMap<String, String>, Error> {
    let mut entries = BTreeMap::new();
    let mut modules = BTreeSet::new();
    for entry in array(&manifest["entries"])? {
        let alias = entry["yaml"]
            .as_str()
            .filter(|v| !v.is_empty())
            .ok_or_else(|| invalid("missing correspondence alias"))?;
        let module = entry["entry"]
            .as_str()
            .ok_or_else(|| invalid("missing correspondence module"))?;
        if !declared.contains(module)
            || entries
                .insert(alias.to_owned(), module.to_owned())
                .is_some()
            || !modules.insert(module.to_owned())
        {
            return Err(invalid(
                "undeclared or duplicate correspondence module/alias",
            ));
        }
    }
    if &modules != declared {
        return Err(invalid(
            "correspondence manifest does not cover catalogue ownership",
        ));
    }
    Ok(entries)
}

pub fn audit(root: &Path, evaluator: &Path, output: &Path) -> Result<Value, Error> {
    audit_for_release(root, evaluator, output, OcsfRelease::V1_9_0, false)
}

/// Audit with at most two concurrent native preparation processes.
pub fn audit_parallel_native(root: &Path, evaluator: &Path, output: &Path) -> Result<Value, Error> {
    audit_for_release(root, evaluator, output, OcsfRelease::V1_9_0, true)
}

/// Audit structural correspondence paths using independently pinned release inputs.
pub fn audit_for_release(
    root: &Path,
    evaluator: &Path,
    output: &Path,
    release: OcsfRelease,
    parallel_native: bool,
) -> Result<Value, Error> {
    EcsReference::check_root(root)?;
    let inputs = crate::snapshot::capture(root)?;
    let source_identity = scope::source_identity(release, &inputs)?;
    let source = release.load(root)?;
    let delivery_scope = scope::DeliveryScope::new(&source, release)?;
    fs::create_dir(output)?;
    let registry = root.join("correspondences");
    let catalogue = root.join("catalogue");
    let load = |name: &str| evaluated(evaluator, &registry.join(format!("{name}.ncl")));
    let metadata = load("metadata")?;
    if metadata["ocsf_version"] != OcsfRelease::V1_9_0.version() {
        return Err(invalid("unrecognized historical correspondence source"));
    }
    let rows = load("fields")?;
    let mut rows = array(&rows)?.clone();
    let mut delivery_groups = BTreeMap::<String, bool>::new();
    for row in &mut rows {
        row["source_resolution"] = json!(resolve_source(&source, text(&row["source"])).ok());
        delivery_scope.annotate(row);
        *delivery_groups
            .entry(text(&row["group"]).into())
            .or_default() |= row["delivery_in_scope"] == true;
    }
    let manifest = load("catalogue_manifest")?;
    let loaded_catalogue = crate::catalogue::Catalogue::load(root)?;
    let declared = loaded_catalogue
        .entries()
        .map(|e| e.module.to_string_lossy().into_owned())
        .collect();
    let entries = checked_entries(&manifest, &declared)?;
    let native = EcsReference::load()?;
    let class_report = classification(
        &source,
        &delivery_scope,
        &load("classes")?,
        &entries,
        &catalogue,
        evaluator,
    )?;
    let observable_report = observable_links(
        &source,
        &load("observables")?,
        &evaluated(evaluator, &catalogue.join("observables/main.ncl"))?,
    )?;
    let mut targets = BTreeMap::<String, (String, BTreeSet<String>)>::new();
    let mut definitions = 0;
    for (_, module) in entries
        .iter()
        .filter(|(_, module)| module.starts_with("objects/"))
    {
        let value = evaluated(evaluator, &catalogue.join(module))?;
        definitions += 1;
        let mut declared = Vec::new();
        if let Some(fields) = value["fields"].as_array() {
            for field in fields {
                declared.push((
                    text(&field["path"]).to_owned(),
                    text(&field["type"]).to_owned(),
                ));
            }
        }
        if let Some(roles) = value["ecs_fields"].as_object() {
            for paths in roles.values() {
                for path in strings(paths) {
                    let kind = native
                        .field_type(path)
                        .ok_or_else(|| invalid(format!("missing native reference {path}")))?;
                    declared.push((path.into(), kind.into()));
                }
            }
        }
        for (path, kind) in declared {
            let entry = targets
                .entry(path.clone())
                .or_insert_with(|| (kind.clone(), BTreeSet::new()));
            if entry.0 != kind {
                return Err(invalid(format!("conflicting Nickel type {path}")));
            }
            entry.1.insert(module.clone());
        }
    }
    let group_index = load("groups")?;
    let audits = load("audits")?;
    let mut group_diagnostics = BTreeMap::<String, Vec<String>>::new();
    let mut auxiliary = BTreeMap::<String, Vec<(String, String, String)>>::new();
    for (id, group) in object(&group_index)? {
        let errors = group_diagnostics.entry(id.clone()).or_default();
        let declaration = audits
            .get(text(&group["audit"]))
            .and_then(|a| a.pointer(text(&group["pointer"])))
            .ok_or_else(|| invalid(format!("missing declaration {id}")))?;
        if group["pin_status"] != "verified" && group["pin_status"] != "no_audit_hash" {
            errors.push("unverified audit pin".into());
        }
        // Preserve the declaration and pin diagnostics, but an excluded-only
        // group imposes no target/auxiliary requirements on this delivery.
        // Unreferenced and mixed groups retain their shared requirements.
        if delivery_groups.get(id) == Some(&false) {
            continue;
        }
        let selected_definition = declaration.get("target_definition").and_then(Value::as_str);
        if let Some(definition) = selected_definition {
            if let Some(pointers) = declaration["target_schema_pointers"].as_object() {
                for (path, pointer) in pointers {
                    auxiliary.entry(definition.into()).or_default().push((
                        id.clone(),
                        path.clone(),
                        text(pointer).into(),
                    ));
                }
            } else {
                errors.push("missing exact schema pointers".into());
            }
        }
        for key in [
            "label_path",
            "unmapped_path",
            "decimal",
            "indicator_target",
            "native_paths",
        ] {
            if let Some(value) = declaration.get(key) {
                let paths: Vec<_> = if value.is_string() {
                    vec![text(value)]
                } else {
                    strings(value)
                };
                if (!value.is_string() && !value.is_array())
                    || value.as_array().is_some_and(|a| a.len() != paths.len())
                {
                    errors.push(format!("invalid auxiliary {key}"));
                }
                for path in paths {
                    if selected_definition.is_some() {
                        if declaration["target_schema_pointers"].get(path).is_none() {
                            errors.push(format!("unselected auxiliary {path}"));
                        }
                    } else if !targets.contains_key(path) {
                        errors.push(format!("unregistered auxiliary {path}"));
                    }
                }
            }
        }
    }
    let mut group_csv = BufWriter::new(File::create(output.join("correspondence-groups.csv"))?);
    csv::groups(&mut group_csv, &group_index, &audits, &delivery_groups)?;
    drop(audits);
    let mut selected = BTreeMap::<usize, Check<Value>>::new();
    let mut by_definition = BTreeMap::<String, Vec<usize>>::new();
    for (i, row) in rows.iter().enumerate() {
        if row["delivery_in_scope"] == false {
            continue;
        }
        if let Some(def) = row["target_context"]["definition"].as_str() {
            by_definition.entry(def.into()).or_default().push(i);
        }
    }
    for definition in auxiliary.keys() {
        by_definition.entry(definition.clone()).or_default();
    }
    for (definition, indices) in &by_definition {
        let module = entries
            .get(definition)
            .ok_or_else(|| invalid(format!("missing Nickel entry {definition}")))?;
        let value = evaluated(evaluator, &catalogue.join(module))?;
        for i in indices {
            let row = &rows[*i];
            selected.insert(
                *i,
                schema_selection(
                    &value,
                    text(&row["target"]),
                    text(&row["target_context"]["pointer"]),
                ),
            );
        }
        for (group, path, pointer) in auxiliary.get(definition).into_iter().flatten() {
            if let Err(reason) = schema_selection(&value, path, pointer) {
                group_diagnostics
                    .entry(group.clone())
                    .or_default()
                    .push(format!("auxiliary {path}: {reason}"));
            }
        }
    }
    let mut checked = Vec::new();
    let mut groups = BTreeMap::<String, bool>::new();
    for (i, row) in rows.iter().enumerate() {
        let mut diagnostics = group_diagnostics
            .get(text(&row["group"]))
            .cloned()
            .unwrap_or_else(|| vec!["unknown correspondence group".into()]);
        let resolved = resolve_source(&source, text(&row["source"]));
        if let Ok(value) = &resolved {
            if value["canonical"] != row["canonical"]
                || value["arrays"] != row["source_arrays"]
                || value["profiles"] != row["source_profiles"]
            {
                diagnostics.push("source descriptor differs from historical export".into());
            }
        } else if let Err(reason) = &resolved {
            diagnostics.push(reason.clone());
        }
        let path = text(&row["target"]);
        let mut kind = targets
            .get(path)
            .map(|v| v.0.as_str())
            .or_else(|| native.field_type(path));
        if let Some(selection) = selected.get(&i) {
            match selection {
                Ok(context) => {
                    if context["arrays"] != row["target_context"]["arrays"]
                        || context["branches"] != row["target_context"]["branches"]
                    {
                        diagnostics.push("target array/variant context differs".into());
                    }
                    if let Some(raw) = context["rule"]["raw_type"].as_str() {
                        kind = Some(raw);
                    }
                    if kind.is_none() && targets.keys().any(|p| p.starts_with(&format!("{path}.")))
                    {
                        kind = Some("object");
                    }
                }
                Err(reason) => diagnostics.push(reason.clone()),
            }
        }
        if kind != Some(text(&row["target_type"])) || kind == Some("") {
            diagnostics.push("target type absent or changed in Nickel".into());
        }
        if row["historical_status"] != "verified_paths" {
            diagnostics.push("historical declaration still requires review".into());
        }
        let in_scope = resolved.is_ok();
        let mut modules = Vec::new();
        for original in strings(&row["target_definitions"]) {
            if let Some(module) = entries.get(original) {
                if original.starts_with("schema/objects/")
                    && !targets
                        .get(path)
                        .is_some_and(|(_, owners)| owners.contains(module))
                {
                    diagnostics.push(format!("field absent from declared Nickel object {module}"));
                }
                modules.push(module);
            } else {
                diagnostics.push(format!("missing Nickel definition {original}"));
            }
        }
        let valid = diagnostics.is_empty();
        let group = text(&row["group"]).to_owned();
        if row["delivery_in_scope"] == true {
            *groups.entry(group.clone()).or_insert(true) &= valid && in_scope;
        }
        checked.push(json!({"id":i,"legacy_pin_status":group_index[&group]["pin_status"],"group":group,"source":row["source"],"canonical":row["canonical"],"source_resolution":resolved.ok(),"target":path,"target_type":kind,"nickel_definitions":modules,"target_context":row["target_context"],"in_scope":in_scope,"path_verified":valid,"diagnostics":diagnostics,"semantic_equivalence":"not_certified"}));
    }
    for row in &mut checked {
        row["origin"] = json!("legacy_import");
        row["legacy_source_version"] = metadata["ocsf_version"].clone();
    }
    let mut native_links = native::collect(
        &loaded_catalogue,
        &source,
        checked.len(),
        evaluator,
        &inputs,
        release,
        parallel_native,
    )?;
    standalone_objects::append(
        &loaded_catalogue,
        &source,
        &inputs,
        checked.len(),
        &mut native_links,
        release,
    )?;
    let native_mapping_rows = native_links.rows.len();
    let mut selected_modules = native_links.selected_modules;
    for definition in by_definition.keys() {
        if let Some(module) = entries.get(definition) {
            selected_modules.insert(module.clone());
        }
    }
    for group in &native_links.groups {
        let id = text(&group["id"]);
        if groups.insert(id.into(), true).is_some() || group_index.get(id).is_some() {
            return Err(invalid(
                "native and historical correspondence groups collide",
            ));
        }
        group_diagnostics.insert(id.into(), Vec::new());
    }
    for row in &native_links.rows {
        *delivery_groups
            .entry(text(&row["group"]).into())
            .or_default() |= delivery_scope.row_reason(row).is_none();
    }
    csv::native_groups(&mut group_csv, &native_links.groups, &delivery_groups)?;
    group_csv.flush()?;
    checked.extend(native_links.rows);
    let mut references = BTreeMap::<String, Vec<usize>>::new();
    let mut inherited_references = BTreeMap::<String, Vec<usize>>::new();
    let mut reverse = BTreeMap::<String, Vec<usize>>::new();
    let mut verified = 0;
    let mut rejected = 0;
    let mut excluded_rows = 0;
    for row in &mut checked {
        let group_ok = groups.get(text(&row["group"])).copied().unwrap_or(false);
        row["group_verified"] = json!(group_ok);
        delivery_scope.annotate(row);
        if row["delivery_in_scope"] == false {
            excluded_rows += 1;
        } else if group_ok && row["in_scope"] == true {
            verified += 1;
            let id = row["id"]
                .as_u64()
                .ok_or_else(|| invalid("missing row id"))? as usize;
            references
                .entry(text(&row["canonical"]).into())
                .or_default()
                .push(id);
            if row["path_verified"] == true
                && let Some(inherited) = row["source_resolution"]["inherited_attributes"].as_array()
            {
                for attribute in inherited {
                    let canonical = text(&attribute["canonical"]);
                    inherited_references
                        .entry(canonical.into())
                        .or_default()
                        .push(id);
                }
            }
            reverse
                .entry(text(&row["target"]).into())
                .or_default()
                .push(id);
        } else {
            rejected += 1;
        }
    }
    let mut inventory_report =
        inventory_with_inheritance(&source, &references, &inherited_references, &delivery_scope)?;
    let remaining = inventory_report["unlinked_attributes"]
        .as_u64()
        .ok_or_else(|| invalid("missing unlinked count"))?;
    let historically_excluded = inventory_report["historically_excluded_attributes"]
        .as_u64()
        .ok_or_else(|| invalid("missing historical count"))?;
    let inventory: Vec<Value> =
        serde_json::from_value(inventory_report["source_inventory"].take())?;
    let coverage: Vec<Value> = serde_json::from_value(inventory_report["coverage"].take())?;
    let review_families: Vec<Value> =
        serde_json::from_value(inventory_report["review_families"].take())?;
    let mut backward = Vec::new();
    for (path, (kind, modules)) in &targets {
        backward.push(json!({"nickel_field":path,"type":kind,"definitions":modules,"inventory_scope":"object_library","mapping_rows":reverse.get(path),"status":if reverse.contains_key(path){"documented_source_paths"}else{"no_verified_source_link"}}));
    }
    let mut scoped_only = BTreeMap::<String, BTreeSet<String>>::new();
    for row in &checked {
        let path = text(&row["target"]);
        let id = row["id"]
            .as_u64()
            .ok_or_else(|| invalid("missing row id"))? as usize;
        if row["delivery_in_scope"] == true
            && !targets.contains_key(path)
            && row["target_type"].is_string()
            && (selected.get(&id).is_some_and(Result::is_ok)
                || (row["origin"] == "native_nickel"
                    && row["path_verified"] == true
                    && row["group_verified"] == true
                    && row["in_scope"] == true))
        {
            scoped_only.entry(path.into()).or_default().extend(
                strings(&row["nickel_definitions"])
                    .into_iter()
                    .map(str::to_owned),
            );
        }
    }
    for (path, modules) in &scoped_only {
        backward.push(json!({"nickel_field":path,"definitions":modules,"inventory_scope":"selected_schema_target","mapping_rows":reverse.get(path),"status":if reverse.contains_key(path){"documented_source_paths"}else{"no_verified_source_link"}}));
    }
    let mut fields_csv = BufWriter::new(File::create(output.join("field-correspondences.csv"))?);
    csv::fields(&mut fields_csv, &checked, &inventory)?;
    fields_csv.flush()?;
    let mut class_csv = BufWriter::new(File::create(output.join("class-correspondences.csv"))?);
    csv::classes(&mut class_csv, &class_report)?;
    class_csv.flush()?;
    for (name, value) in [
        ("fields", json!(checked)),
        ("source_inventory", json!(inventory)),
        ("nickel_inventory", json!(backward)),
        ("coverage", json!(coverage)),
        ("review_families", json!(review_families)),
        ("class_routes", class_report.clone()),
        ("observable_links", observable_report.clone()),
        ("group_diagnostics", json!(group_diagnostics)),
        ("native_correspondences", json!(native_links.groups)),
    ] {
        let mut writer = BufWriter::new(File::create(output.join(format!("{name}.json")))?);
        serde_json::to_writer(&mut writer, &value)?;
        writer.flush()?;
    }
    let known_groups: BTreeSet<_> = object(&group_index)?
        .keys()
        .map(String::as_str)
        .chain(native_links.groups.iter().map(|group| text(&group["id"])))
        .collect();
    let retained_group_count = known_groups
        .iter()
        .filter(|id| delivery_groups.get(**id) == Some(&true))
        .count();
    let excluded_group_count = known_groups
        .iter()
        .filter(|id| delivery_groups.get(**id) == Some(&false))
        .count();
    let unreferenced_group_count = known_groups
        .iter()
        .filter(|id| !delivery_groups.contains_key(**id))
        .count();
    let unregistered_group_count = delivery_groups
        .keys()
        .filter(|id| !known_groups.contains(id.as_str()))
        .count();
    let summary = json!({"ocsf_version":release.version(),"ocsf_source":source_identity,"legacy_correspondence_version":metadata["ocsf_version"],"source_classes":object(&source["classes"])?.len(),"source_objects":object(&source["objects"])?.len(),"source_attributes":inventory.len(),"in_scope_attributes":inventory_report["in_scope_attributes"],"linked_attributes":inventory_report["linked_attributes"],"unlinked_attributes":remaining,"excluded_attributes":inventory_report["excluded_attributes"],"in_scope_mapping_rows":checked.len()-excluded_rows,"excluded_mapping_rows":excluded_rows,"historically_excluded_attributes":historically_excluded,"mapping_rows":checked.len(),"historical_mapping_rows":rows.len(),"native_mapping_rows":native_mapping_rows,"compiled_native_projection_groups":native_links.groups.len(),"verified_rows":verified,"review_rows":rejected,"groups":known_groups.len(),"in_scope_groups":retained_group_count,"excluded_groups":excluded_group_count,"unreferenced_groups":unreferenced_group_count,"unregistered_mapping_groups":unregistered_group_count,"verified_groups":groups.iter().filter(|(id,valid)|**valid && delivery_groups.get(*id)==Some(&true)).count(),"nickel_object_definitions":definitions,"nickel_fields":targets.len(),"nickel_fields_with_source_links":reverse.len(),"selected_schema_definitions":selected_modules.len(),"review_families":review_families.len(),"class_routes":class_report,"observable_links":observable_report,"semantic_equivalence":"not_certified","runtime_inputs":"evaluated Nickel only; no catalogue YAML or JSON Schema loader","scope":"finite class/object attribute declarations; not recursively expanded event occurrences","legacy_counts":metadata["legacy_counts"]});
    if inputs != crate::snapshot::capture(root)? {
        return Err(invalid(
            "Nickel sources changed during correspondence audit",
        ));
    }
    fs::write(output.join("inputs.json"), serde_json::to_vec(&inputs)?)?;
    fs::write(
        output.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    #[test]
    fn review_reference_caption_substitution_cannot_keep_the_original_pin() -> Result<(), Error> {
        let original =
            br#"{ enum = { "2" = { caption = "Kerberos", description = "Original meaning" } } }"#;
        let replacement = br#"{ enum = { "2" = { caption = "Changed caption", description = "Changed meaning" } } }"#;
        let pin = crate::conversion::hash(original);
        let admitted = crate::conversion::evaluate_verified(original, &pin)?;
        assert_eq!(admitted["enum"]["2"]["caption"], "Kerberos");
        let replaced = crate::conversion::evaluate_verified(replacement, &pin);
        assert!(
            replaced.is_err(),
            "changed reference accepted under the original pin"
        );
        assert_eq!(admitted["enum"]["2"]["description"], "Original meaning");
        Ok(())
    }

    #[test]
    fn correspondence_manifest_cannot_escape_or_drop_ownership() -> Result<(), Error> {
        let declared = BTreeSet::from(["objects/example/main.ncl".to_owned()]);
        let valid = json!({"entries":[{"yaml":"schema/objects/example.yml","entry":"objects/example/main.ncl"}]});
        checked_entries(&valid, &declared)?;
        for path in ["../outside.ncl", "/outside.ncl", "missing.ncl"] {
            let bad = json!({"entries":[{"yaml":"schema/objects/example.yml","entry":path}]});
            assert!(checked_entries(&bad, &declared).is_err());
        }
        assert!(checked_entries(&json!({"entries":[]}), &declared).is_err());
        let entry = valid["entries"][0].clone();
        assert!(checked_entries(&json!({"entries":[entry,entry]}), &declared).is_err());
        Ok(())
    }
    use super::*;
    #[test]
    fn complete_inventory_retains_exclusions_outside_delivery_denominator() -> Result<(), Error> {
        let source = json!({"classes":{
            "inside":{"attributes":{"x":{"type":"string_t"}}},
            "outside":{"category":"unmanned_systems","attributes":{"a":{"type":"object_t","object_type":"point"}}}},
            "objects":{"point":{"attributes":{"b":{"type":"long_t"}}}}});
        let references = BTreeMap::from([("classes.outside.attributes.a".into(), vec![0])]);
        let report = inventory_source(&source, &references)?;
        assert_eq!(report["source_inventory"].as_array().map(Vec::len), Some(3));
        assert_eq!(report["unlinked_attributes"], 1);
        assert_eq!(report["historically_excluded_attributes"], 2);
        assert_eq!(report["excluded_attributes"], 2);
        assert_eq!(report["in_scope_attributes"], 1);
        assert_eq!(report["source_inventory"][1]["status"], "excluded");
        assert_eq!(report["source_inventory"][2]["status"], "excluded");
        Ok(())
    }
    #[test]
    fn excluded_root_does_not_exclude_shared_or_unreachable_objects() -> Result<(), Error> {
        let child = |name: &str| json!({"attributes":{"child":{"object_type":name}}});
        let source = json!({"classes":{"inside":child("shared"),"outside":{"category":"unmanned_systems","attributes":{"a":{"object_type":"shared"},"b":{"object_type":"only_outside"}}}},"objects":{"shared":child("shared"),"only_outside":{"attributes":{}},"unreachable":{"attributes":{}}}});
        assert_eq!(
            scope::DeliveryScope::new(&source, OcsfRelease::V1_9_0)?.definitions,
            BTreeSet::from([
                ("classes".into(), "outside".into()),
                ("objects".into(), "only_outside".into())
            ])
        );
        Ok(())
    }
    #[test]
    fn source_resolution_preserves_array_owner_and_refuses_ambiguous_roots() {
        let source = json!({"classes":{"a":{"attributes":{"users":{"type":"object_t","object_type":"user","is_array":true}}}},"objects":{"user":{"attributes":{"name":{"type":"string_t"}}},"a":{"attributes":{}}}});
        let result = resolve_source(&source, "class:a.users[].name");
        assert!(result.is_ok());
        if let Ok(v) = result {
            assert_eq!(v["canonical"], "objects.user.attributes.name");
            assert_eq!(v["arrays"], json!(["users"]));
        }
        assert!(resolve_source(&source, "a.users.name").is_err());
        assert!(resolve_source(&source, "object:user.name[]").is_err());
        assert!(resolve_source(&source, "class:a.users.password").is_err());
    }
    #[test]
    fn schema_selection_rejects_forbidden_or_wrong_branch() {
        let d = json!({"schema":{"fields":{"x":{"cardinality":"array","variant":{"field":"kind","cases":{"a":{"fields":{"name":{}}},"b":{"forbidden":["name"],"fields":{"name":{}}}}}}}}});
        let good = schema_selection(&d, "x.name", "/schema/fields/x/variant/cases/a/fields/name");
        assert!(good.is_ok());
        if let Ok(v) = good {
            assert_eq!(v["arrays"], json!(["x"]));
            assert_eq!(v["branches"], json!([{"field":"x.kind","equals":"a"}]));
        }
        assert!(
            schema_selection(&d, "x.name", "/schema/fields/x/variant/cases/b/fields/name").is_err()
        );
        assert!(
            schema_selection(
                &d,
                "other.name",
                "/schema/fields/x/variant/cases/a/fields/name"
            )
            .is_err()
        );
    }
}

#[cfg(test)]
mod scope_tests;
