use ecspect_core::{
    compatibility::{Compatibility, Finding},
    model::definitions::{FieldDef, ObjectDef},
};
use std::sync::OnceLock;

use serde_json::json;
use std::{collections::BTreeMap, error::Error};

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
            description: None,
            path: path.into(),
            deprecated: false,
            kind: "keyword".into(),
            allowed_values: vec![],
            substring_searchable: false,
        }],
    }
}

fn pair(root: &str) -> (ObjectDef, ObjectDef) {
    let parent = format!("{root}_observation");
    let child = format!("{root}_location_observation");
    (
        object(
            &parent,
            &parent,
            &[],
            &format!("ecspect.target.{parent}.native_ref"),
        ),
        object(
            &child,
            "location_observation",
            &[&parent],
            &format!("ecspect.target.{parent}.location_observation.city_ref"),
        ),
    )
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
fn exact_location_children_preserve_reference_and_source_only_leaves() -> Result<(), Box<dyn Error>>
{
    for root in ["endpoint", "host"] {
        let (parent, mut child) = pair(root);
        for (leaf, kind) in [
            ("city_ref", "keyword"),
            ("location_provider", "keyword"),
            ("is_on_premises", "boolean"),
            ("geodetic_altitude", "keyword"),
        ] {
            child.fields[0].path =
                format!("ecspect.target.{root}_observation.location_observation.{leaf}");
            child.fields[0].kind = kind.into();
            let findings = check(&[parent.clone(), child.clone()])?;
            assert!(findings.is_empty(), "{root}/{leaf}: {findings:?}");
        }
    }
    Ok(())
}

#[test]
fn location_children_require_exact_ancestors_and_metadata_only_shapes() -> Result<(), Box<dyn Error>>
{
    for root in ["endpoint", "host"] {
        let (parent, child) = pair(root);
        let path = child.fields[0].path.clone();
        code_at(&check(std::slice::from_ref(&child))?, "I5", &path);
        for (key, value) in [
            ("name", json!("renamed_location")),
            ("instantiated_as", json!("other_location")),
            ("within", json!([])),
            ("within", json!(["missing"])),
            ("within", json!([child.name.clone()])),
            ("within", json!([parent.name.clone(), parent.name.clone()])),
            ("within", json!([child.name.clone(), parent.name.clone()])),
        ] {
            let mut changed = serde_json::to_value(&child)?;
            changed[key] = value;
            code_at(
                &check(&[parent.clone(), serde_json::from_value(changed)?])?,
                "I5",
                &path,
            );
        }
        for child_changed in [false, true] {
            for (key, value) in [
                ("roles", json!([])),
                ("roles", json!(["actor"])),
                ("roles", json!(["target", "actor"])),
                ("state_graph", json!(true)),
                ("ecs_fields", json!({"target":["source.ip"]})),
                ("identity_fields", json!({"target":"source.ip"})),
            ] {
                let mut changed =
                    serde_json::to_value(if child_changed { &child } else { &parent })?;
                changed[key] = value;
                let changed = serde_json::from_value(changed)?;
                let objects = if child_changed {
                    vec![parent.clone(), changed]
                } else {
                    vec![changed, child.clone()]
                };
                code_at(&check(&objects)?, "I5", &path);
            }
        }
        for (key, value) in [
            ("name", json!("renamed_parent")),
            ("instantiated_as", json!("other_parent")),
            ("fields", json!([])),
            (
                "fields",
                json!([{"path":"ecspect.target.other.native_ref","type":"keyword"}]),
            ),
            (
                "fields",
                json!([{"path":format!("ecspect.target.{root}_observation.location_observation.city_ref"),"type":"keyword"}]),
            ),
            ("within", json!([child.name.clone()])),
        ] {
            let mut changed = serde_json::to_value(&parent)?;
            changed[key] = value;
            code_at(
                &check(&[serde_json::from_value(changed)?, child.clone()])?,
                "I5",
                &path,
            );
        }
        let mut renamed_parent = parent.clone();
        renamed_parent.name = "renamed_parent".into();
        let mut renamed_chain = child.clone();
        renamed_chain.within = vec![renamed_parent.name.clone()];
        code_at(&check(&[renamed_parent, renamed_chain])?, "I5", &path);
        let deep_path =
            format!("ecspect.target.{root}_observation.location_observation.details.value");
        let mut deep = object(
            "location_details",
            "details",
            &[&parent.name, &child.name],
            &deep_path,
        );
        code_at(
            &check(&[parent.clone(), child.clone(), deep.clone()])?,
            "I5",
            &deep_path,
        );
        deep.within = vec![child.name.clone()];
        code_at(
            &check(&[parent.clone(), child.clone(), deep])?,
            "I5",
            &deep_path,
        );
        for wrong_path in [
            format!("ecspect.actor.{root}_observation.location_observation.city_ref"),
            format!("ecspect.target.{root}_observation.other_location.city_ref"),
        ] {
            let mut changed = child.clone();
            changed.fields[0].path = wrong_path.clone();
            code_at(&check(&[parent.clone(), changed])?, "I5", &wrong_path);
        }
    }
    let (parent, _) = pair("endpoint");
    let sibling = object(
        "endpoint_details",
        "details",
        &[&parent.name],
        "ecspect.target.endpoint_observation.details.value",
    );
    code_at(
        &check(&[parent, sibling.clone()])?,
        "I5",
        &sibling.fields[0].path,
    );
    Ok(())
}

#[test]
fn location_children_reject_owner_and_geo_vocabulary_for_every_declared_type()
-> Result<(), Box<dyn Error>> {
    let reference = ecspect_core::ecs::EcsReference::load()?;
    let paths = reference.paths();
    for (root, scopes) in [
        (
            "host",
            ["host.geo", "host.target.geo", "host", "host.target"],
        ),
        (
            "endpoint",
            ["source.geo", "destination.geo", "source", "destination"],
        ),
    ] {
        let (parent, child) = pair(root);
        for scope in scopes {
            let prefix = format!("{scope}.");
            let mut leaves = paths
                .keys()
                .filter_map(|path| path.strip_prefix(&prefix))
                .filter(|leaf| !leaf.contains('.'))
                .map(str::to_owned)
                .collect::<Vec<_>>();
            assert!(
                !leaves.is_empty(),
                "missing pinned native vocabulary for {scope}"
            );
            for container in ["geo", "as", "nat", "os", "risk", "user", "model"] {
                if paths
                    .get(format!("{scope}.{container}").as_str())
                    .is_some_and(|p| p.is_implicit_container())
                {
                    leaves.push(container.into());
                }
            }
            for leaf in leaves {
                for kind in ["keyword", "long", "flattened"] {
                    let mut bad = child.clone();
                    bad.fields[0].path =
                        format!("ecspect.target.{root}_observation.location_observation.{leaf}");
                    bad.fields[0].kind = kind.into();
                    code_at(
                        &check(&[parent.clone(), bad.clone()])?,
                        "I2",
                        &bad.fields[0].path,
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn existing_nested_metadata_guards_remain_effective() -> Result<(), Box<dyn Error>> {
    for (parent_name, root, child_name, entity, safe, native) in [
        (
            "host_observation",
            "host_observation",
            "host_hardware",
            "hardware",
            "device_ref",
            "model",
        ),
        (
            "container_observation",
            "container_observation",
            "container_image",
            "image",
            "name_ref",
            "name",
        ),
        (
            "startup_metadata",
            "startup",
            "startup_run_mode_observation",
            "run_mode_observations",
            "kind",
            "id",
        ),
        (
            "connection_observation",
            "connection_observation",
            "connection_observation_session",
            "session",
            "uid_ref",
            "name",
        ),
    ] {
        let parent = object(
            parent_name,
            root,
            &[],
            &format!("ecspect.target.{root}.native_ref"),
        );
        let mut child = object(
            child_name,
            entity,
            &[parent_name],
            &format!("ecspect.target.{root}.{entity}.{safe}"),
        );
        let findings = check(&[parent.clone(), child.clone()])?;
        assert!(findings.is_empty(), "{child_name}: {findings:?}");
        child.fields[0].path = format!("ecspect.target.{root}.{entity}.{native}");
        code_at(
            &check(&[parent, child.clone()])?,
            "I2",
            &child.fields[0].path,
        );
    }
    let (parent, _) = pair("host");
    let other = object(
        "host_auxiliary",
        "auxiliary",
        &["host_observation"],
        "ecspect.target.host_observation.auxiliary.source_ref",
    );
    assert!(check(&[parent, other])?.is_empty());
    Ok(())
}

#[test]
fn reserved_children_cannot_become_flat_or_other_metadata_roots() -> Result<(), Box<dyn Error>> {
    for root in ["endpoint", "host"] {
        let (parent, child) = pair(root);
        for path in [
            "ecspect.target.location_observation.city_ref",
            "file.ecspect.location_observation.city_ref",
        ] {
            let mut changed = child.clone();
            changed.within.clear();
            changed.fields[0].path = path.into();
            code_at(&check(&[parent.clone(), changed])?, "I5", path);
        }
    }
    Ok(())
}

#[test]
fn reserved_empty_children_keep_their_exact_metadata_contract() -> Result<(), Box<dyn Error>> {
    for root in ["endpoint", "host"] {
        let (parent, mut child) = pair(root);
        child.fields.clear();
        assert!(check(&[parent.clone(), child.clone()])?.is_empty());
        code_at(&check(std::slice::from_ref(&child))?, "I5", &child.name);
        for (key, value) in [
            ("within", json!([])),
            ("within", json!(["missing"])),
            ("within", json!([parent.name.clone(), parent.name.clone()])),
            ("within", json!([child.name.clone()])),
            ("instantiated_as", json!("other_location")),
            ("roles", json!(["actor"])),
            ("roles", json!(["target", "actor"])),
            ("state_graph", json!(true)),
            ("ecs_fields", json!({"target":["source.ip"]})),
            ("identity_fields", json!({"target":"source.ip"})),
        ] {
            let mut changed = serde_json::to_value(&child)?;
            changed[key] = value;
            code_at(
                &check(&[parent.clone(), serde_json::from_value(changed)?])?,
                "I5",
                &child.name,
            );
        }
        // Empty fields cannot hide an invalid exact owner either.
        for (key, value) in [
            ("fields", json!([])),
            (
                "fields",
                json!([{"path":format!("ecspect.target.{root}_observation.location_observation.city_ref"),"type":"keyword"}]),
            ),
            ("instantiated_as", json!("other_parent")),
            ("roles", json!(["actor"])),
            ("state_graph", json!(true)),
            ("ecs_fields", json!({"target":["source.ip"]})),
            ("identity_fields", json!({"target":"source.ip"})),
        ] {
            let mut changed = serde_json::to_value(&parent)?;
            changed[key] = value;
            code_at(
                &check(&[serde_json::from_value(changed)?, child.clone()])?,
                "I5",
                &child.name,
            );
        }
        let mut renamed_parent = parent.clone();
        renamed_parent.name = "renamed_parent".into();
        let mut renamed_chain = child.clone();
        renamed_chain.within = vec![renamed_parent.name.clone()];
        code_at(&check(&[renamed_parent, renamed_chain])?, "I5", &child.name);
        // Existing unrelated empty declarations retain their prior grammar.
        let mut empty_parent = parent;
        empty_parent.fields.clear();
        let mut unrelated = object(
            "unrelated_metadata",
            "other_metadata",
            &[&empty_parent.name],
            "unused",
        );
        unrelated.fields.clear();
        assert!(check(&[empty_parent, unrelated])?.is_empty());
    }
    Ok(())
}
