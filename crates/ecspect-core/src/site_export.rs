//! Derived documentation from a completed source-bound structural audit.
//! An audit is trusted local evidence, not a signature or semantic certificate.
mod authority;
mod correspondences;
mod downloads;
mod inherited;
mod observables;
mod package_docs;

use crate::{
    Error,
    catalogue::Catalogue,
    conversion::OcsfRelease,
    crosswalk::scope::{self, DeliveryScope},
    snapshot::{self, Snapshot},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn read(directory: &Path, name: &str) -> Result<Value, Error> {
    Ok(serde_json::from_slice(&fs::read(directory.join(name))?)?)
}
fn array(value: &Value) -> Result<&Vec<Value>, Error> {
    value
        .as_array()
        .ok_or_else(|| invalid("expected audit array"))
}
fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .ok_or_else(|| invalid("expected audit string"))
}
fn count(value: &Value) -> Result<u64, Error> {
    value
        .as_u64()
        .ok_or_else(|| invalid("expected audit count"))
}
// Literal text in Markdown, including table cells, headings and link labels.
fn escape(value: &str) -> String {
    let mut out = String::new();
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' | '\r' => out.push(' '),
            '\\' | '`' | '*' | '_' | '[' | ']' | '(' | ')' | '#' | '!' | '|' => {
                out.push_str(&format!("&#{};", c as u32));
            }
            _ => out.push(c),
        }
    }
    out
}
fn check_scope(value: &Value, reason: Option<&str>) -> Result<(), Error> {
    if value["delivery_in_scope"] != reason.is_none() || value["exclusion_reason"] != json!(reason)
    {
        return Err(invalid(
            "audit exclusion differs from the pinned OCSF policy",
        ));
    }
    Ok(())
}
fn unique_refs(value: &Value) -> Result<BTreeSet<u64>, Error> {
    let refs = array(value)?;
    let set = refs.iter().map(count).collect::<Result<BTreeSet<_>, _>>()?;
    if set.len() != refs.len() {
        return Err(invalid("duplicate row reference"));
    }
    Ok(set)
}
fn portable(name: &str) -> Result<(), Error> {
    if name.is_empty()
        || name.split('/').any(|part| {
            part.is_empty()
                || !part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
    {
        return Err(invalid(format!("nonportable document ID: {name}")));
    }
    Ok(())
}
fn page(title: &str, body: &str) -> String {
    // JSON strings are valid YAML quoted scalars. Metadata is derived presentation.
    format!(
        "---\ntype: reference\ntitle: {}\n---\n\n# {}\n\n{}\n",
        Value::String(title.into()),
        escape(title),
        body
    )
}

/// Export only into a fresh directory after checking the source and audit links.
/// Missing mappings stay visible. Structural checks never imply semantic parity.
pub fn export(root: &Path, audit: &Path, output: &Path) -> Result<Value, Error> {
    export_selected(root, audit, output, None)
}

/// Require a particular release when publishing source-bound audit documents.
pub fn export_for_release(
    root: &Path,
    audit: &Path,
    output: &Path,
    release: OcsfRelease,
) -> Result<Value, Error> {
    export_selected(root, audit, output, Some(release))
}

fn export_selected(
    root: &Path,
    audit: &Path,
    output: &Path,
    requested: Option<OcsfRelease>,
) -> Result<Value, Error> {
    if output.symlink_metadata().is_ok() {
        return Err(invalid("export destination already exists"));
    }
    let inputs: Snapshot = serde_json::from_value(read(audit, "inputs.json")?)?;
    if snapshot::capture(root)? != inputs {
        return Err(invalid("audit does not match current Nickel sources"));
    }
    let summary = read(audit, "summary.json")?;
    let release = OcsfRelease::parse(text(&summary["ocsf_version"])?)?;
    if requested.is_some_and(|expected| expected != release)
        || summary["semantic_equivalence"] != "not_certified"
    {
        return Err(invalid(
            "audit release or qualification differs from requested export",
        ));
    }
    let source_identity = scope::source_identity(release, &inputs)?;
    // Historical 1.9.0 receipts predate the separate OCSF identity. Their
    // snapshot still carries the independently checked reference and scope pins.
    match summary.get("ocsf_source") {
        Some(identity) if identity == &source_identity => {}
        None if release == OcsfRelease::V1_9_0 => {}
        _ => {
            return Err(invalid(
                "audit OCSF reference or scope identity differs from release",
            ));
        }
    }
    let source = release.load(root)?;
    let scope = DeliveryScope::new(&source, release)?;
    let composition = crate::packages::verify(root)?;
    let catalogue = Catalogue::load(root)?;
    let inventory = read(audit, "source_inventory.json")?;
    let inventory = array(&inventory)?;
    let fields = read(audit, "fields.json")?;
    let fields = array(&fields)?;
    let reverse = read(audit, "nickel_inventory.json")?;
    let reverse = array(&reverse)?;
    let modules: BTreeMap<_, _> = catalogue
        .entries()
        .map(|e| (e.module.to_string_lossy().into_owned(), e.id.as_str()))
        .collect();
    let mut indexed = BTreeMap::new();
    let mut linked = 0_u64;
    let mut excluded = 0_u64;
    for item in inventory {
        let canonical = text(&item["canonical"])?;
        if indexed.insert(canonical, item).is_some() {
            return Err(invalid("duplicate source inventory item"));
        }
        let refs = array(&item["mapping_rows"])?;
        let reason = scope.attribute_reason(canonical);
        check_scope(item, reason)?;
        let expected_status = if reason.is_some() {
            excluded += 1;
            if !refs.is_empty() {
                return Err(invalid("excluded inventory item has verified links"));
            }
            "excluded"
        } else if refs.is_empty() {
            "unlinked"
        } else {
            linked += 1;
            "paths_verified"
        };
        if item["status"] != expected_status {
            return Err(invalid("inventory status disagrees with links"));
        }
    }
    let in_scope = inventory.len() as u64 - excluded;
    let unlinked = in_scope - linked;
    let ecs = if fields.iter().any(|row| row["origin"] == "native_nickel") {
        crate::ecs::EcsReference::check_root(root)?;
        Some(crate::ecs::EcsReference::load()?)
    } else {
        None
    };
    let mut ecs_authorities = BTreeMap::new();
    let mut placement_objects = BTreeMap::new();
    let mut excluded_rows = 0_u64;
    for (index, row) in fields.iter().enumerate() {
        if count(&row["id"])? != index as u64 || row["semantic_equivalence"] != "not_certified" {
            return Err(invalid("invalid mapping identity or qualification"));
        }
        let reason = scope.row_reason(row);
        check_scope(row, reason)?;
        if reason.is_some() {
            excluded_rows += 1;
            continue;
        }
        text(&row["target"])?;
        for module in array(&row["nickel_definitions"])? {
            if !modules.contains_key(text(module)?) {
                return Err(invalid("mapping references an undeclared Nickel module"));
            }
        }
        if row["origin"] == "native_nickel" {
            let reference = ecs
                .as_ref()
                .ok_or_else(|| invalid("missing ECS reference"))?;
            let field = text(&row["target"])?;
            match reference.field_provenance(field, &inputs)? {
                Some(authority) => {
                    if row["target_context"]["ecs_reference"] != authority
                        || row["target_type"] != authority["type"]
                    {
                        return Err(invalid(
                            "native mapping ECS authority differs from reference",
                        ));
                    }
                    authority::check_owners(
                        row,
                        &catalogue,
                        &modules,
                        &mut placement_objects,
                        reference,
                    )?;
                    ecs_authorities.insert(field, authority);
                }
                None if row["target_context"].get("ecs_reference").is_some() => {
                    return Err(invalid("extension mapping claims ECS definition authority"));
                }
                None => {}
            }
        }
    }
    let mut expected_source = BTreeMap::<&str, BTreeSet<u64>>::new();
    let mut expected_inherited = BTreeMap::new();
    let mut expected_target = BTreeMap::<&str, BTreeSet<u64>>::new();
    let mut verified = 0_u64;
    for row in fields {
        if correspondences::verified(row) {
            verified += 1;
            inherited::collect(row, &source, &scope, &mut expected_inherited)?;
            expected_source
                .entry(text(&row["canonical"])?)
                .or_default()
                .insert(count(&row["id"])?);
            expected_target
                .entry(text(&row["target"])?)
                .or_default()
                .insert(count(&row["id"])?);
        }
    }
    for (canonical, item) in &indexed {
        inherited::check_links(
            item,
            expected_source.remove(canonical).unwrap_or_default(),
            expected_inherited.remove(canonical).unwrap_or_default(),
        )?;
    }
    if !expected_source.is_empty() || !expected_inherited.is_empty() {
        return Err(invalid("verified source absent from inventory"));
    }
    let mut reverse_names = BTreeSet::new();
    for item in reverse {
        let name = text(&item["nickel_field"])?;
        if !reverse_names.insert(name) {
            return Err(invalid("duplicate reverse inventory field"));
        }
        let actual = if item["mapping_rows"].is_null() {
            BTreeSet::new()
        } else {
            unique_refs(&item["mapping_rows"])?
        };
        if actual != expected_target.remove(name).unwrap_or_default() {
            return Err(invalid("reverse inventory omits verified links"));
        }
    }
    if !expected_target.is_empty() {
        return Err(invalid("verified targets absent from reverse inventory"));
    }
    let in_scope_rows = fields.len() as u64 - excluded_rows;
    let review_rows = in_scope_rows - verified;
    for (name, actual) in [
        ("source_attributes", inventory.len() as u64),
        ("in_scope_attributes", in_scope),
        ("linked_attributes", linked),
        ("unlinked_attributes", unlinked),
        ("excluded_attributes", excluded),
        ("mapping_rows", fields.len() as u64),
        ("in_scope_mapping_rows", in_scope_rows),
        ("excluded_mapping_rows", excluded_rows),
        ("verified_rows", verified),
        ("review_rows", review_rows),
    ] {
        if count(&summary[name])? != actual {
            return Err(invalid(format!("invalid summary count: {name}")));
        }
    }
    if let Some(value) = summary.get("nickel_fields") {
        let actual = reverse
            .iter()
            .filter(|r| r["inventory_scope"] == "object_library")
            .count();
        if count(value)? != actual as u64 {
            return Err(invalid("reverse object inventory count mismatch"));
        }
    }
    let correspondence_pages = correspondences::Documents::new(fields, &inputs.sha256)?;
    let mut pages = BTreeMap::<String, String>::new();
    let mut index_body = format!(
        "Catalogue ECSpect en reconstruction. **Équivalence sémantique non certifiée.**\n\nOCSF {} → ECS {} : **{} / {} attributs dans le périmètre** avec lien structurel vérifié ; **{} à établir**, **{} hors périmètre**. Un lien de chemin ne certifie ni conversion, ni cardinalité, ni unité.\n\nSources Nickel : `{}`.\n\n[Définitions Nickel](catalogue.md) · [Champs cibles](targets.md) · [Correspondances](correspondences.md) · [Observables](observables.md) · [Sources et exports](sources.md) · [Packages et dépréciations](packages.md)\n\n",
        release.version(),
        catalogue.ecs_version(),
        linked,
        in_scope,
        unlinked,
        excluded,
        inputs.sha256
    );
    let mut visited = BTreeSet::new();
    for namespace in ["classes", "objects"] {
        let definitions = source[namespace]
            .as_object()
            .ok_or_else(|| invalid("missing pinned OCSF namespace"))?;
        index_body.push_str(&format!("## {}\n\n", escape(namespace)));
        for (name, definition) in definitions {
            portable(name)?;
            let path = format!("{namespace}/{name}.md");
            let definition_excluded = scope
                .definitions
                .contains(&(namespace.into(), name.clone()));
            if !definition_excluded {
                index_body.push_str(&format!("- [{}]({path})\n", escape(name)));
            }
            let prefix = "../".repeat(name.split('/').count());
            let mut body = format!(
                "[Catalogue]({prefix}index.md)\n\n{}\n\n**Équivalence sémantique non certifiée.**\n\n| Attribut OCSF | Type | Champ ECSpect | État | Description |\n| --- | --- | --- | --- | --- |\n",
                escape(definition["caption"].as_str().unwrap_or(name))
            );
            let attributes = definition["attributes"]
                .as_object()
                .ok_or_else(|| invalid("missing OCSF attributes"))?;
            for (attribute, details) in attributes {
                let canonical = format!("{namespace}.{name}.attributes.{attribute}");
                let item = indexed
                    .get(canonical.as_str())
                    .ok_or_else(|| invalid(format!("source missing from audit: {canonical}")))?;
                visited.insert(canonical.clone());
                if item["delivery_in_scope"] == false {
                    continue;
                }
                let review_rows = correspondence_pages.source_reviews(&canonical);
                let refs = array(&item["mapping_rows"])?;
                let targets = refs
                    .iter()
                    .map(|r| {
                        let i = usize::try_from(count(r)?)
                            .map_err(|_| invalid("row index overflow"))?;
                        let row = &fields[i];
                        let link = correspondence_pages.row_link(row, &prefix)?;
                        let direct = text(&row["canonical"])?;
                        Ok(if direct == canonical {
                            link
                        } else {
                            format!("{link} (via {})", escape(direct))
                        })
                    })
                    .collect::<Result<BTreeSet<_>, Error>>()?
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(", ");
                let review_links = review_rows
                    .iter()
                    .map(|row| correspondence_pages.row_link(row, &prefix))
                    .collect::<Result<Vec<_>, Error>>()?
                    .join(", ");
                let targets = if review_links.is_empty() {
                    targets
                } else {
                    format!("{targets} · À revoir : {review_links}")
                };
                let state = if refs.is_empty() {
                    "À établir"
                } else {
                    "Chemins vérifiés ; sens à qualifier"
                };
                body.push_str(&format!(
                    "| {} | {} | {} | {state} | {} |\n",
                    escape(attribute),
                    escape(details["type"].as_str().unwrap_or("—")),
                    targets,
                    escape(details["description"].as_str().unwrap_or(""))
                ));
            }
            if !definition_excluded {
                pages.insert(path, page(&format!("OCSF {namespace} / {name}"), &body));
            }
        }
        index_body.push('\n');
    }
    if visited.len() != indexed.len() {
        return Err(invalid(
            "audit inventory contains unknown source attributes",
        ));
    }
    let mut catalogue_body = String::from(
        "[Catalogue](index.md)\n\nDéfinitions déclarées dans le manifeste Nickel. Validation complète du catalogue encore en qualification.\n\n| Identifiant | Module Nickel | Type |\n| --- | --- | --- |\n",
    );
    for entry in catalogue.entries() {
        catalogue_body.push_str(&format!(
            "| {} | [{}]({}) | {} |\n",
            escape(&entry.id),
            escape(&entry.module.to_string_lossy()),
            downloads::link(&format!("catalogue/{}", entry.module.to_string_lossy())),
            escape(&serde_json::to_value(entry.kind)?.to_string())
        ));
    }
    let available_fields: BTreeSet<String> = reverse
        .iter()
        .map(|row| Ok(text(&row["nickel_field"])?.to_owned()))
        .collect::<Result<_, Error>>()?;
    let mut target_body = String::from(
        "[Catalogue](index.md)\n\nInventaire inverse des champs, sans certification de conversion.\n\n| Champ | Type | Définitions Nickel | Relations structurelles |\n| --- | --- | --- | --- |\n",
    );
    for field in reverse {
        let owners = array(&field["definitions"])?;
        for owner in owners {
            if !modules.contains_key(text(owner)?) {
                return Err(invalid("reverse inventory references unknown module"));
            }
        }
        let refs = match &field["mapping_rows"] {
            Value::Null => &[][..],
            value => array(value)?.as_slice(),
        };
        for r in refs {
            let i = usize::try_from(count(r)?).map_err(|_| invalid("row index overflow"))?;
            if !fields.get(i).is_some_and(|row| {
                row["target"] == field["nickel_field"] && correspondences::verified(row)
            }) {
                return Err(invalid("invalid reverse mapping reference"));
            }
        }
        let mut definition_names = owners
            .iter()
            .map(|v| text(v).map(escape))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(authority) = ecs_authorities.get(text(&field["nickel_field"])?) {
            definition_names.push(format!(
                "ECS {} ({})",
                escape(text(&authority["version"])?),
                escape(text(&authority["reference"])?)
            ));
        }
        target_body.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            escape(text(&field["nickel_field"])?),
            escape(field["type"].as_str().unwrap_or("selon contexte")),
            definition_names.join(", "),
            correspondence_pages.target_link(text(&field["nickel_field"])?, refs.len())
        ));
    }
    pages.insert(
        "catalogue.md".into(),
        page("Définitions Nickel", &catalogue_body),
    );
    pages.insert("targets.md".into(), page("Champs ECSpect", &target_body));
    pages.insert(
        "index.md".into(),
        format!("# ECSpect — correspondances OCSF\n\n{index_body}"),
    );
    let observable_summary = observables::append(
        root,
        &catalogue,
        &source,
        &inputs.sha256,
        &available_fields,
        &mut pages,
    )?;
    if snapshot::capture(root)? != inputs {
        return Err(invalid("Nickel sources changed during site export"));
    }
    crate::packages::check_sources(root, composition.as_ref())?;
    let package_summary = package_docs::append(composition.as_ref(), &mut pages)?;
    correspondence_pages.append(&available_fields, &mut pages)?;
    downloads::append(&inputs, &mut pages)?;
    // The completion receipt is written last. A failed publication keeps its
    // directory so the next attempt must use a fresh destination.
    fs::create_dir(output)?;
    for (path, contents) in &pages {
        let destination = output.join("knowledge").join(path);
        let parent = destination
            .parent()
            .ok_or_else(|| invalid("missing output parent"))?;
        fs::create_dir_all(parent)?;
        fs::write(destination, contents)?;
    }
    let mut files: BTreeMap<_, String> = pages
        .iter()
        .map(|(name, body)| {
            (
                name.clone(),
                Sha256::digest(body.as_bytes())
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect(),
            )
        })
        .collect();
    files.extend(downloads::copy(root, &inputs, output)?);
    if snapshot::capture(root)? != inputs {
        return Err(invalid(
            "Nickel sources changed during source download publication",
        ));
    }
    crate::packages::check_sources(root, composition.as_ref())?;
    let checked_summary = json!({
        "ocsf_version":release.version(),"ocsf_source":source_identity,
        "source_attributes":inventory.len(),"in_scope_attributes":in_scope,
        "linked_attributes":linked,"unlinked_attributes":unlinked,"excluded_attributes":excluded,
        "mapping_rows":fields.len(),"in_scope_mapping_rows":in_scope_rows,
        "excluded_mapping_rows":excluded_rows,"verified_rows":verified,"review_rows":review_rows,
        "semantic_equivalence":"not_certified",
    });
    let receipt = json!({"format_version":2,"source_sha256":inputs.sha256,"source_files":inputs.files.len(),"source_bytes":inputs.bytes,"pages":pages.len(),"files":files,"summary":checked_summary,"observables":observable_summary,"packages":package_summary,"qualification":"structural documentation; semantic equivalence not certified"});
    fs::write(
        output.join("export.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    Ok(receipt)
}
