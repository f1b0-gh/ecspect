//! Statically bound 0..1 object counts, never positional matching of arrays.
use super::{Error, Refusal, SingletonIntegerRule, SourceObjectSelector, invalid};
use crate::{
    raw_document::{Kind, RawNode},
    validation::ValidationPlan,
};
use serde_json::Value;

pub(super) fn check_source<'a>(
    r: &SingletonIntegerRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let path = r.object_path().collect::<Vec<_>>();
    let selector = SourceObjectSelector::from_reference(reference, class, &path)?;
    if !selector.is_singleton() || selector.object_type() != r.source_object {
        return Err(invalid(
            "singleton source requires the declared scalar object on every step",
        ));
    }
    let leaf = &reference["objects"][&r.source_object]["attributes"][&r.source_value_field];
    if !matches!(leaf["type"].as_str(), Some("integer_t" | "long_t"))
        || !matches!(leaf.get("is_array"), None | Some(Value::Bool(false)))
        || leaf.get("enum").is_some()
    {
        return Err(invalid(
            "singleton count requires a scalar integer without enum",
        ));
    }
    Ok(leaf)
}

pub(super) fn check_target(r: &SingletonIntegerRule, plan: &ValidationPlan) -> Result<(), Error> {
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("singleton target owner missing"))?;
    if !plan.object_selector(owner)?.is_singleton()
        || !plan.occurrence_scalar(&r.target_path, false)
    {
        return Err(invalid(
            "singleton target requires unconditional scalar owners and integer leaf",
        ));
    }
    Ok(())
}

pub(super) struct Prepared {
    path: Vec<String>,
    leaf: String,
    value_required: bool,
    presence: super::singleton_presence::Presence,
}
impl Prepared {
    pub(super) fn compile(
        r: &SingletonIntegerRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        let leaf = check_source(r, reference, class)?;
        let object = &reference["objects"][&r.source_object];
        let presence =
            super::singleton_presence::Presence::compile(object, &[&r.source_value_field])?;
        Ok(Self {
            path: r.object_path().map(str::to_owned).collect(),
            leaf: r.source_value_field.clone(),
            value_required: leaf["requirement"] == "required",
            presence,
        })
    }

    pub(super) fn value<'a>(&self, mut owner: RawNode<'a>) -> Result<Option<RawNode<'a>>, Refusal> {
        for key in &self.path {
            if owner.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            let Some(child) = owner.get(key) else {
                return Ok(None);
            };
            if child.kind() != Kind::Object {
                return Err(Refusal::SourceValue);
            }
            owner = child;
        }
        self.presence.validate(owner)?;
        let value = owner.get(&self.leaf);
        if (self.value_required && value.is_none())
            || value.is_some_and(|v| !v.number().and_then(|n| n.as_i64()).is_some_and(|n| n >= 0))
        {
            return Err(Refusal::SourceValue);
        }
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw_document::RawDocument;
    use serde_json::json;

    fn inputs() -> Result<(SingletonIntegerRule, Value), Error> {
        let rule = serde_json::from_value(json!({
            "source_field":"area","source_descend":[],"source_object":"area","source_value_field":"count",
            "target_path":"event.ecspect.area.count","target_object":"objects/area","meaning":"area count"
        }))?;
        let reference = json!({"classes":{"event":{"uid":42,"attributes":{"area":{"type":"object_t","object_type":"area"}}}},
            "objects":{"area":{"attributes":{"count":{"type":"integer_t","requirement":"required"},
                "label":{"type":"string_t","requirement":"required"},"city":{"type":"string_t"},"region":{"type":"string_t"}},
                "constraints":{"at_least_one":["city","region"]}}}});
        Ok((rule, reference))
    }
    #[test]
    fn required_fields_and_presence_alternatives_are_checked_without_coercion() -> Result<(), Error>
    {
        let (r, source) = inputs()?;
        let plan = Prepared::compile(&r, &source, "event")?;
        let valid = RawDocument::parse(br#"{"area":{"label":"zone","region":"r","count":1e3}}"#)?;
        assert_eq!(
            plan.value(valid.root())
                .ok()
                .flatten()
                .and_then(|v| v.number())
                .and_then(|n| n.as_i64()),
            Some(1000)
        );
        for invalid in [
            br#"{"area":{"region":"r","count":1}}"#.as_slice(),
            br#"{"area":{"label":"zone","region":"r"}}"#,
            br#"{"area":{"label":"zone","count":1}}"#,
            br#"{"area":{"label":true,"region":"r","count":1}}"#,
            br#"{"area":{"label":"zone","region":"r","city":[],"count":1}}"#,
        ] {
            let document = RawDocument::parse(invalid)?;
            assert!(plan.value(document.root()).is_err());
        }
        Ok(())
    }
    #[test]
    fn unsupported_owner_constraints_and_required_domains_refuse_preparation() -> Result<(), Error>
    {
        let (r, reference) = inputs()?;
        for constraints in [
            json!({"just_one":["city","region"]}),
            json!({"at_least_one":[]}),
            json!({"at_least_one":["missing"]}),
            json!({"at_least_one":["region","region"]}),
            json!(null),
        ] {
            let mut source = reference.clone();
            source["objects"]["area"]["constraints"] = constraints;
            assert!(Prepared::compile(&r, &source, "event").is_err());
        }
        for field in [
            json!({"type":"integer_t","requirement":"required"}),
            json!({"type":"string_t","requirement":"required","is_array":true}),
            json!({"type":"string_t","requirement":"required","enum":{"a":{}}}),
        ] {
            let mut source = reference.clone();
            source["objects"]["area"]["attributes"]["label"] = field;
            assert!(Prepared::compile(&r, &source, "event").is_err());
        }
        Ok(())
    }
}
