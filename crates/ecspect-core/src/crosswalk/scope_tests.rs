use super::*;

#[test]
fn excluded_class_routes_need_no_native_target_and_are_not_missing() -> Result<(), Error> {
    let source = json!({"classes": {
        "air": {"uid": 2,"category": "unmanned_systems","attributes": {}},
        "air_without_row": {"uid": 3,"category": "unmanned_systems","attributes": {}},
        "inside": {"uid": 1,"attributes": {}}, "missing": {"uid": 4,"attributes": {}}},
        "objects": {}});
    let rows = json!([
        {"ocsf_classe": "air", "ocsf_class_uid": "2", "ecspect_definition": "removed/aviation",
         "statut_correspondance_ocsf_vers_ecspect": "historical", "ecspect_cible": "air"},
        {"ocsf_classe": "inside", "ocsf_class_uid": "1", "ecspect_definition": ""}]);
    let result = classification(
        &source,
        &scope::DeliveryScope::new(&source, OcsfRelease::V1_9_0)?,
        &rows,
        &BTreeMap::new(),
        Path::new("absent-catalogue"),
        Path::new("absent-cli"),
    )?;
    assert_eq!(result["classes_accounted"], 2);
    assert_eq!(result["in_scope_classes_accounted"], 1);
    assert_eq!(result["missing_classes"], json!(["missing"]));
    assert_eq!(
        result["excluded_classes"],
        json!(["air", "air_without_row"])
    );
    assert_eq!(result["rows"][0]["delivery_in_scope"], false);
    assert_eq!(result["rows"][0]["verified_declared_routes"], false);
    assert_eq!(result["rows"][0]["diagnostics"], json!([]));
    assert_eq!(result["rows"][0]["status"], "historical");
    assert_eq!(result["rows"][1]["delivery_in_scope"], true);
    Ok(())
}

#[test]
fn csv_distinguishes_exclusions_from_review_and_preserves_provenance() -> Result<(), Error> {
    let excluded = json!({"id": 1,"canonical": "objects.user.attributes.name",
        "source": "class:air.user.name","target": "user.name","in_scope": true,
        "path_verified": true,"group_verified": true,"delivery_in_scope": false,
        "exclusion_reason": "unmanned_systems_class_context","provenance": {"pin": "retained"}});
    let retained = json!({"id": 2,"canonical": "objects.user.attributes.name",
        "source": "class:inside.user.name","target": "user.name","in_scope": true,
        "path_verified": true,"group_verified": true,"delivery_in_scope": true});
    let inventory = vec![
        json!({"canonical":"objects.location.attributes.aerial_height",
        "status":"excluded","delivery_in_scope":false,
        "exclusion_reason":"aviation_specific_shared_attribute"}),
    ];
    let mut bytes = Vec::new();
    csv::fields(&mut bytes, &[excluded, retained], &inventory)?;
    let output = String::from_utf8(bytes).map_err(|e| invalid(e.to_string()))?;
    assert_eq!(output.lines().count(), 4);
    let mapping = output
        .lines()
        .find(|line| line.starts_with("\"mapping\",\"1\""))
        .ok_or_else(|| invalid("missing excluded CSV mapping"))?;
    assert!(mapping.contains("\"excluded\""));
    assert!(!mapping.contains("\"review_required\""));
    assert!(!mapping.contains("\"paths_verified\""));
    assert!(mapping.contains("retained"));
    assert!(output.contains("\"source_excluded\""));
    assert!(output.contains("\"delivery_in_scope\",\"exclusion_reason\""));
    assert_eq!(output.matches("\"paths_verified\"").count(), 1);
    assert_eq!(output.matches("\"not_certified\"").count(), 3);
    Ok(())
}

#[test]
fn source_inheritance_preserves_concrete_owner_and_requires_equal_descriptors() -> Result<(), Error>
{
    let source = json!({
        "classes": {"traffic": {"attributes": {
            "peers": {"type": "object_t", "object_type":"peer", "is_array":true}
        }}},
        "objects": {
            "peer": {"extends":"endpoint","attributes":{"id":{"type":"string_t"}}},
            "endpoint": {"extends":"entity","attributes":{"id":{"type":"string_t"}}},
            "entity": {"attributes":{"id":{"type":"string_t"}}}
        }
    });
    let resolve =
        |reference: &Value| resolve_source(reference, "class:traffic.peers[].id").map_err(invalid);
    let resolved = resolve(&source)?;
    assert_eq!(resolved["canonical"], "objects.peer.attributes.id");
    assert_eq!(resolved["arrays"], json!(["peers"]));
    assert_eq!(
        resolved["inherited_attributes"],
        json!([
            {"canonical":"objects.endpoint.attributes.id","via":["peer","endpoint"]},
            {"canonical":"objects.entity.attributes.id","via":["peer","endpoint","entity"]}
        ])
    );

    let mut overridden = source.clone();
    overridden["objects"]["endpoint"]["attributes"]["id"]["description"] =
        json!("Independent identifier");
    assert!(resolve(&overridden)?.get("inherited_attributes").is_none());

    let mut cycle = source;
    cycle["objects"]["entity"]["extends"] = json!("peer");
    assert!(resolve(&cycle)?.get("inherited_attributes").is_none());
    Ok(())
}

#[test]
fn inherited_inventory_rows_preserve_direct_links_and_respect_scope() -> Result<(), Error> {
    let source = json!({
        "classes": {},
        "objects": {
            "endpoint": {"attributes":{"id":{"type":"string_t"}}},
            "location": {"attributes":{"aerial_height":{"type":"float_t"}}}
        }
    });
    let endpoint = "objects.endpoint.attributes.id";
    let aviation = "objects.location.attributes.aerial_height";
    let direct = BTreeMap::from([(endpoint.into(), vec![4])]);
    let inherited = BTreeMap::from([(endpoint.into(), vec![2, 4]), (aviation.into(), vec![2])]);
    let report = inventory_with_inheritance(
        &source,
        &direct,
        &inherited,
        &scope::DeliveryScope::new(&source, OcsfRelease::V1_9_0)?,
    )?;
    assert_eq!(report["linked_attributes"], 1);
    assert_eq!(report["excluded_attributes"], 1);
    let entries = array(&report["source_inventory"])?;
    let inherited_entry = entries
        .iter()
        .find(|row| row["canonical"] == endpoint)
        .ok_or_else(|| invalid("missing in-scope parent"))?;
    assert_eq!(inherited_entry["mapping_rows"], json!([2, 4]));
    assert_eq!(inherited_entry["direct_mapping_rows"], json!([4]));
    assert_eq!(inherited_entry["inherited_mapping_rows"], json!([2, 4]));
    let excluded_entry = entries
        .iter()
        .find(|row| row["canonical"] == aviation)
        .ok_or_else(|| invalid("missing excluded attribute"))?;
    assert_eq!(excluded_entry["mapping_rows"], json!([]));
    assert!(excluded_entry.get("inherited_mapping_rows").is_none());
    Ok(())
}
