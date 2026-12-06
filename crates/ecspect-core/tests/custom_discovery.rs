use ecspect_core::{
    compatibility::{Compatibility, Finding},
    model::definitions::{FieldDef, ObjectDef},
};
use std::sync::OnceLock;

use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
};

fn object(name: &str, entity: &str, within: &[&str], path: &str) -> ObjectDef {
    ObjectDef {
        name: name.into(),
        instantiated_as: entity.into(),
        within: within.iter().map(|name| (*name).into()).collect(),
        roles: vec!["target".into()],
        state_graph: false,
        identity_fields: BTreeMap::new(),
        ecs_fields: BTreeMap::new(),
        fields: vec![FieldDef {
            ecs_reuse: None,
            path: path.into(),
            description: None,
            deprecated: false,
            kind: "keyword".into(),
            allowed_values: vec![],
            substring_searchable: false,
        }],
    }
}

fn pair(kind: &str) -> Result<(ObjectDef, ObjectDef), Box<dyn Error>> {
    let (parent, child, entity, parent_leaf, leaf) = match kind {
        "query" => (
            "query_metadata",
            "query_evidence_source_context",
            "source_evidence",
            "result_label",
            "child",
        ),
        "startup" => (
            "startup_metadata",
            "startup_source_child_context",
            "source_child",
            "source_start_type_label",
            "kind",
        ),
        _ => return Err("finite source association kind".into()),
    };
    Ok((
        object(
            parent,
            kind,
            &[],
            &format!("ecspect.target.{kind}.{parent_leaf}"),
        ),
        object(
            child,
            entity,
            &[parent],
            &format!("ecspect.target.{kind}.{entity}.{leaf}"),
        ),
    ))
}

fn check(objects: &[ObjectDef]) -> Result<Vec<Finding>, Box<dyn Error>> {
    static CHECKER: OnceLock<Result<Compatibility, ecspect_core::Error>> = OnceLock::new();
    let checker = CHECKER
        .get_or_init(Compatibility::load)
        .as_ref()
        .map_err(|e| e.to_string())?;
    let objects = objects
        .iter()
        .enumerate()
        .map(|(i, o)| (format!("objects/{i}"), o.clone()))
        .collect();
    Ok(checker.check_objects(&objects))
}

fn code_at(findings: &[Finding], code: &str, path: &str) {
    assert!(
        findings.iter().any(|f| f.code == code && f.subject == path),
        "missing {code} at {path}: {findings:?}"
    );
}

#[test]
fn exact_metadata_chains_admit_associations() -> Result<(), Box<dyn Error>> {
    let mut all_findings = Vec::new();
    for kind in ["query", "startup"] {
        let (parent, mut child) = pair(kind)?;
        let leaves: &[&str] = if kind == "query" {
            &[
                "child",
                "reported_type_id",
                "reported_type_label",
                "connection_info_ref",
                "file_ref",
                "folder_ref",
                "group_ref",
                "job_ref",
                "kernel_ref",
                "module_ref",
                "peripheral_device_ref",
                "process_ref",
                "reg_key_ref",
                "reg_value_ref",
                "session_ref",
                "startup_item_ref",
                "user_ref",
                "job_metadata_ref",
                "session_metadata_ref",
                "network_interface_refs",
                "session_empty",
            ]
        } else {
            &[
                "kind",
                "subject_ref",
                "driver_file_ref",
                "process_ref",
                "win_service_ref",
            ]
        };
        let template = child.fields[0].clone();
        child.fields = leaves
            .iter()
            .map(|leaf| {
                let mut field = template.clone();
                field.path = format!("ecspect.target.{kind}.{}.{leaf}", child.instantiated_as);
                field.kind = match *leaf {
                    "reported_type_id" => "long",
                    "session_empty" => "boolean",
                    _ => "keyword",
                }
                .into();
                field
            })
            .collect();
        all_findings.extend(check(&[parent, child])?);
    }
    assert!(all_findings.is_empty(), "{all_findings:?}");
    Ok(())
}

#[test]
fn association_metadata_requires_exact_owners_and_parents() -> Result<(), Box<dyn Error>> {
    for kind in ["query", "startup"] {
        let (parent, child) = pair(kind)?;
        code_at(
            &check(std::slice::from_ref(&child))?,
            "I5",
            &child.fields[0].path,
        );
        for (key, value) in [
            ("name", json!("renamed_association")),
            ("instantiated_as", json!("other_association")),
            ("within", json!([])),
            ("within", json!(["missing_parent"])),
            ("within", json!([child.name.clone()])),
            ("within", json!([parent.name.clone(), parent.name.clone()])),
        ] {
            let mut altered = serde_json::to_value(&child)?;
            altered[key] = value;
            code_at(
                &check(&[parent.clone(), serde_json::from_value(altered)?])?,
                "I5",
                &child.fields[0].path,
            );
        }
        for mutate_child in [false, true] {
            for (key, value) in [
                ("roles", json!(["actor"])),
                ("roles", json!(["target", "actor"])),
                ("state_graph", json!(true)),
                ("identity_fields", json!({"target":"entity.id"})),
                ("ecs_fields", json!({"target":["entity.id"]})),
            ] {
                let mut objects = serde_json::to_value([parent.clone(), child.clone()])?;
                objects[usize::from(mutate_child)][key] = value;
                code_at(
                    &check(&serde_json::from_value::<Vec<ObjectDef>>(objects)?)?,
                    "I5",
                    &child.fields[0].path,
                );
            }
        }
        for (key, value) in [
            ("name", json!("renamed_parent")),
            ("instantiated_as", json!("other_parent")),
            ("within", json!(["missing_ancestor"])),
        ] {
            let mut altered = serde_json::to_value(&parent)?;
            altered[key] = value;
            code_at(
                &check(&[serde_json::from_value(altered)?, child.clone()])?,
                "I5",
                &child.fields[0].path,
            );
        }
        let mut empty_parent = parent.clone();
        empty_parent.fields.clear();
        code_at(
            &check(&[empty_parent, child.clone()])?,
            "I5",
            &child.fields[0].path,
        );
        for path in [
            format!("ecspect.actor.{kind}.{}.kind", child.instantiated_as),
            format!("ecspect.target.{kind}.{}.extra.kind", child.instantiated_as),
            format!("event.ecspect.{kind}.{}.kind", child.instantiated_as),
            format!("ecspect.target.{kind}.unreviewed_sibling.kind"),
        ] {
            let mut altered = child.clone();
            altered.fields[0].path = path.clone();
            code_at(&check(&[parent.clone(), altered])?, "I5", &path);
        }
    }
    Ok(())
}

#[test]
fn association_metadata_preserves_entity_leaves_and_containers() -> Result<(), Box<dyn Error>> {
    let reference = ecspect_core::ecs::EcsReference::load()?;
    let paths = reference.paths();
    let mut vocabulary = BTreeSet::new();
    for path in paths.keys().filter_map(|path| path.strip_prefix("entity.")) {
        vocabulary.extend(path.split('.').next());
    }
    for kind in ["query", "startup"] {
        let (parent, child) = pair(kind)?;
        for leaf in &vocabulary {
            for field_kind in ["keyword", "flattened", "boolean"] {
                let mut altered = child.clone();
                let path = format!("ecspect.target.{kind}.{}.{leaf}", child.instantiated_as);
                altered.fields[0].path = path.clone();
                altered.fields[0].kind = field_kind.into();
                code_at(&check(&[parent.clone(), altered])?, "I2", &path);
            }
        }
    }
    Ok(())
}

#[test]
fn association_metadata_rejects_unreviewed_leaves_and_empty_contract_escapes()
-> Result<(), Box<dyn Error>> {
    for kind in ["query", "startup"] {
        let (parent, child) = pair(kind)?;
        for (leaf, field_kind) in [
            ("ip", "ip"),
            ("hash", "flattened"),
            ("innocuous_new_leaf", "keyword"),
        ] {
            let mut altered = child.clone();
            let path = format!("ecspect.target.{kind}.{}.{leaf}", child.instantiated_as);
            altered.fields[0].path = path.clone();
            altered.fields[0].kind = field_kind.into();
            code_at(&check(&[parent.clone(), altered])?, "I5", &path);
        }
        for prefix in ["ecspect.target", "event.ecspect"] {
            let mut altered = child.clone();
            altered.within.clear();
            let path = format!(
                "{prefix}.{}.{}",
                child.instantiated_as,
                if kind == "query" {
                    "reported_type_label"
                } else {
                    "kind"
                }
            );
            altered.fields[0].path = path.clone();
            code_at(&check(&[parent.clone(), altered])?, "I5", &path);
        }
        let mut empty = child.clone();
        empty.fields.clear();
        assert!(check(&[parent.clone(), empty.clone()])?.is_empty());
        empty.within.clear();
        code_at(&check(&[parent.clone(), empty.clone()])?, "I5", &child.name);
        empty.within = child.within.clone();
        code_at(&check(&[empty.clone()])?, "I5", &child.name);
        for (key, value) in [
            ("roles", json!(["actor"])),
            ("state_graph", json!(true)),
            ("ecs_fields", json!({"target":["entity.id"]})),
            ("identity_fields", json!({"target":"entity.id"})),
        ] {
            let mut altered = serde_json::to_value(&empty)?;
            altered[key] = value;
            code_at(
                &check(&[parent.clone(), serde_json::from_value(altered)?])?,
                "I5",
                &child.name,
            );
        }
    }
    Ok(())
}
