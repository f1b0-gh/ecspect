//! Source shape admission for reference-routed exact integers.
use super::{Error, ObjectIntegerFallbackRule, SourceObjectSelector, invalid};
use serde_json::Value;

pub(super) fn check_source<'a>(
    r: &ObjectIntegerFallbackRule,
    source: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let path = r.object_path().collect::<Vec<_>>();
    let selector = SourceObjectSelector::from_reference(source, class, &path)?;
    if selector.object_type() != r.source_object || !selector.is_singleton() {
        return Err(invalid("integer source owner/cardinality differs"));
    }
    let mut attrs = &source["classes"][class]["attributes"];
    for step in &path {
        let attr = &attrs[*step];
        if !matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        ) {
            return Err(invalid("integer source path requires explicit presence"));
        }
        let owner = attr["object_type"]
            .as_str()
            .ok_or_else(|| invalid("integer source object missing"))?;
        attrs = &source["objects"][owner]["attributes"];
    }
    let attr = &attrs[&r.source_value_field];
    if !matches!(attr["type"].as_str(), Some("integer_t" | "long_t"))
        || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        || attr.get("enum").is_some()
        || !matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
    {
        return Err(invalid(
            "object integer fallback requires a scalar non-enumerated integer with explicit presence",
        ));
    }
    Ok(attr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn source_integer_admission_preserves_type_presence_and_owner_constraints() -> Result<(), Error>
    {
        let rule: ObjectIntegerFallbackRule = serde_json::from_value(json!({
            "association_id":"limit","source_field":"idp","source_descend":["scim"],
            "source_object":"scim","source_value_field":"rate_limit",
            "target_path":"event.ecspect.identity_configuration.rate_limit",
            "target_decimal_path":"event.ecspect.identity_configuration.rate_limit_decimal",
            "max_decimal_bytes":32766,"target_object":"objects/extensions/identity_configuration",
            "meaning":"exact reported request count; time frame unspecified",
            "reference_route":{"anchor":"ecspect.target.idp_source","owner_field":"rate_limit","links":[],"identity":[]}
        }))?;
        let source = json!({"classes":{"inventory":{"uid":5023,"attributes":{"idp":{"type":"object_t","object_type":"idp","requirement":"optional"}}}},
            "objects":{"idp":{"attributes":{"scim":{"type":"object_t","object_type":"scim","requirement":"optional"}}},
            "scim":{"attributes":{"rate_limit":{"type":"integer_t","requirement":"optional"}}}}});
        for kind in ["integer_t", "long_t"] {
            let mut valid = source.clone();
            valid["objects"]["scim"]["attributes"]["rate_limit"]["type"] = json!(kind);
            assert!(check_source(&rule, &valid, "inventory").is_ok());
        }
        for delta in [
            json!({"type":"boolean_t"}),
            json!({"type":"string_t"}),
            json!({"type":"float_t"}),
            json!({"is_array":true}),
            json!({"enum":{"0":{"caption":"Unknown"}}}),
            json!({"requirement":null}),
        ] {
            let mut changed = source.clone();
            changed["objects"]["scim"]["attributes"]["rate_limit"]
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
        let mut wrong = rule;
        wrong.source_object = "other".into();
        assert!(check_source(&wrong, &source, "inventory").is_err());
        Ok(())
    }
}
