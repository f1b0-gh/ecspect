//! Source shape admission for reference-routed exact booleans.
use super::{Error, ObjectBooleanRule, SourceObjectSelector, invalid};
use serde_json::Value;

pub(super) fn check_source<'a>(
    r: &ObjectBooleanRule,
    source: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let path = r.object_path().collect::<Vec<_>>();
    let selector = SourceObjectSelector::from_reference(source, class, &path)?;
    if selector.object_type() != r.source_object || !selector.is_singleton() {
        return Err(invalid("boolean source owner/cardinality differs"));
    }
    let mut attrs = &source["classes"][class]["attributes"];
    for step in &path {
        let attr = &attrs[*step];
        if !matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        ) {
            return Err(invalid("boolean source path requires explicit presence"));
        }
        let owner = attr["object_type"]
            .as_str()
            .ok_or_else(|| invalid("boolean source object missing"))?;
        attrs = &source["objects"][owner]["attributes"];
    }
    let attr = &attrs[&r.source_value_field];
    if attr["type"] != "boolean_t"
        || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        || attr.get("enum").is_some()
        || !matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
    {
        return Err(invalid(
            "object boolean requires a scalar non-enumerated boolean with explicit presence",
        ));
    }
    Ok(attr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn boolean_source_admission_requires_exact_owner_scalar_type_and_explicit_presence()
    -> Result<(), Error> {
        let rule: ObjectBooleanRule = serde_json::from_value(json!({
            "association_id":"flag","source_field":"idp","source_descend":["scim"],
            "source_object":"scim","source_value_field":"enabled", "target_path":"event.ecspect.identity_configuration.group_provisioning_enabled",
            "target_object":"objects/extensions/identity_configuration", "meaning":"reported configuration",
            "reference_route":{"anchor":"ecspect.target.idp_source","owner_field":"group_provisioning_enabled","links":[],"identity":[]}
        }))?;
        let source = json!({"classes":{"inventory":{"uid":5023,"attributes":{"idp":{"type":"object_t","object_type":"idp","requirement":"optional"}}}},
            "objects":{"idp":{"attributes":{"scim":{"type":"object_t","object_type":"scim","requirement":"optional"}}},
            "scim":{"attributes":{"enabled":{"type":"boolean_t","requirement":"optional"}}}}});
        assert!(check_source(&rule, &source, "inventory").is_ok());
        for delta in [
            json!({"type":"string_t"}),
            json!({"type":"integer_t"}),
            json!({"is_array":true}),
            json!({"enum":{"0":{"caption":"No"}}}),
            json!({"requirement":null}),
        ] {
            let mut changed = source.clone();
            changed["objects"]["scim"]["attributes"]["enabled"]
                .as_object_mut()
                .ok_or_else(|| invalid("fixture attribute missing"))?
                .extend(
                    delta
                        .as_object()
                        .ok_or_else(|| invalid("fixture delta missing"))?
                        .clone(),
                );
            assert!(check_source(&rule, &changed, "inventory").is_err());
        }
        let mut changed = source.clone();
        changed["classes"]["inventory"]["attributes"]["idp"]["is_array"] = json!(true);
        assert!(check_source(&rule, &changed, "inventory").is_err());
        changed = source.clone();
        changed["objects"]["idp"]["attributes"]["scim"]["requirement"] = Value::Null;
        assert!(check_source(&rule, &changed, "inventory").is_err());
        let mut wrong_owner = rule;
        wrong_owner.source_object = "other".into();
        assert!(check_source(&wrong_owner, &source, "inventory").is_err());
        Ok(())
    }
}
