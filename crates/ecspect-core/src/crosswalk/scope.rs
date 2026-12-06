//! Delivery scope is independent of source-path resolution and semantic proof.
use super::{Error, invalid, object, text};
use crate::{conversion::OcsfRelease, snapshot::Snapshot};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn policy_source(release: OcsfRelease) -> (&'static str, &'static str) {
    match release {
        OcsfRelease::V1_9_0 => (
            "crates/ecspect-core/reference/ocsf-scope.ncl",
            include_str!("../../reference/ocsf-scope.ncl"),
        ),
        OcsfRelease::V1_10_0 => (
            "crates/ecspect-core/reference/ocsf-scope-1.10.0.ncl",
            include_str!("../../reference/ocsf-scope-1.10.0.ncl"),
        ),
    }
}

/// Identify independently admitted source and scope bytes within this audit snapshot.
pub(crate) fn source_identity(release: OcsfRelease, inputs: &Snapshot) -> Result<Value, Error> {
    let path = release.reference_path();
    let (scope_path, scope_bytes) = policy_source(release);
    let scope_sha = crate::conversion::hash(scope_bytes.as_bytes());
    if inputs.files.get(path).map(String::as_str) != Some(release.nickel_sha256())
        || inputs.files.get(scope_path) != Some(&scope_sha)
    {
        return Err(invalid(
            "selected OCSF reference or scope differs from its release pin",
        ));
    }
    Ok(
        json!({"path":path,"sha256":release.nickel_sha256(),"scope_path":scope_path,"scope_sha256":scope_sha}),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    format_version: u32,
    ocsf_version: String,
    excluded_categories: BTreeSet<String>,
    excluded_shared_attributes: BTreeSet<String>,
}

pub(crate) struct DeliveryScope {
    pub definitions: BTreeSet<(String, String)>,
    fields: BTreeSet<String>,
}

fn load_policy(release: OcsfRelease) -> Result<Policy, Error> {
    let (_, bytes) = policy_source(release);
    let policy: Policy = serde_json::from_value(crate::evaluate_expression(bytes)?)?;
    if policy.format_version != 1 || policy.ocsf_version != release.version() {
        return Err(invalid("unsupported OCSF scope policy"));
    }
    Ok(policy)
}

pub(crate) fn excluded_shared_ocsf_attributes_for_release(
    release: OcsfRelease,
) -> Result<BTreeSet<String>, Error> {
    Ok(load_policy(release)?.excluded_shared_attributes)
}

impl DeliveryScope {
    pub fn new(source: &Value, release: OcsfRelease) -> Result<Self, Error> {
        let policy = load_policy(release)?;
        let mut definitions = BTreeSet::new();
        let mut owners = BTreeMap::<String, BTreeSet<String>>::new();
        let mut excluded_classes = BTreeSet::new();
        for (name, class) in object(&source["classes"])? {
            if policy
                .excluded_categories
                .contains(text(&class["category"]))
            {
                excluded_classes.insert(name.clone());
                definitions.insert(("classes".into(), name.clone()));
            }
            let mut pending = vec![class];
            let mut visited = BTreeSet::new();
            while let Some(node) = pending.pop() {
                for field in object(&node["attributes"])?.values() {
                    let child = text(&field["object_type"]);
                    if let Some(def) = source["objects"].get(child)
                        && visited.insert(child)
                    {
                        owners.entry(child.into()).or_default().insert(name.clone());
                        pending.push(def);
                    }
                }
            }
        }
        for (name, classes) in owners {
            if classes.is_subset(&excluded_classes) {
                definitions.insert(("objects".into(), name));
            }
        }
        Ok(Self {
            definitions,
            fields: policy.excluded_shared_attributes,
        })
    }

    pub fn attribute_reason(&self, canonical: &str) -> Option<&'static str> {
        if let Some((owner, _)) = canonical.split_once(".attributes.")
            && let Some((kind, name)) = owner.split_once('.')
            && self.definitions.contains(&(kind.into(), name.into()))
        {
            return Some("unmanned_systems_class_or_exclusive_object");
        }
        self.fields
            .contains(canonical)
            .then_some("aviation_specific_shared_attribute")
    }

    pub fn row_reason(&self, row: &Value) -> Option<&'static str> {
        // A historical descriptor can be wrong. Only the resolved owner can
        // exclude a shared attribute; keep descriptor mismatches reviewable.
        if let Some(canonical) = row["source_resolution"]["canonical"].as_str()
            && let Some(reason) = self.attribute_reason(canonical)
        {
            return Some(reason);
        }
        let owner = &row["source_resolution"]["owners"][0];
        let class = if owner[0] == "classes" {
            owner[1].as_str()
        } else {
            text(&row["source"])
                .strip_prefix("class:")
                .map(|p| p.split('.').next().unwrap_or(p))
        };
        class
            .filter(|name| {
                self.definitions
                    .contains(&("classes".into(), (*name).into()))
            })
            .map(|_| "unmanned_systems_class_context")
    }

    pub fn annotate(&self, row: &mut Value) {
        let reason = self.row_reason(row);
        row["delivery_in_scope"] = json!(reason.is_none());
        row["exclusion_reason"] = json!(reason);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excluded_context_cannot_credit_a_shared_attribute() -> Result<(), Error> {
        let source = json!({"classes": {
            "air": {"category": "unmanned_systems", "attributes": {"user": {"object_type": "user"}}},
            "inside": {"attributes": {"user": {"object_type": "user"}}}},
            "objects": {"user": {"attributes": {"name": {"type": "string_t"}}}}});
        let scope = DeliveryScope::new(&source, OcsfRelease::V1_9_0)?;
        for (path, excluded) in [
            ("class:air.user.name", true),
            ("air.user.name", true),
            ("class:inside.user.name", false),
            ("object:user.name", false),
        ] {
            let resolved = super::super::resolve_source(&source, path).map_err(invalid)?;
            let mut row = json!({"canonical": "objects.user.attributes.name", "source": path,
                                 "source_resolution": resolved, "in_scope": true});
            scope.annotate(&mut row);
            assert_eq!(row["delivery_in_scope"], !excluded, "{path}");
            assert_eq!(row["in_scope"], true);
            assert_eq!(row["exclusion_reason"].is_null(), !excluded);
        }
        Ok(())
    }

    #[test]
    fn cycles_preserve_shared_and_unreachable_objects() -> Result<(), Error> {
        let source = json!({"classes": {
            "air": {"category": "unmanned_systems", "attributes": {"child": {"object_type": "a"}}},
            "inside": {"attributes": {"child": {"object_type": "b"}}}},
            "objects": {
                "a": {"attributes": {"child": {"object_type": "b"}}},
                "b": {"attributes": {"child": {"object_type": "a"}}},
                "orphan": {"attributes": {"name": {"type": "string_t"}}}}});
        let scope = DeliveryScope::new(&source, OcsfRelease::V1_9_0)?;
        assert_eq!(
            scope.definitions,
            BTreeSet::from([("classes".into(), "air".into())])
        );
        assert!(
            scope
                .attribute_reason("objects.orphan.attributes.name")
                .is_none()
        );
        assert!(
            scope
                .attribute_reason("classes.air_extra.attributes.child")
                .is_none()
        );
        Ok(())
    }
}
