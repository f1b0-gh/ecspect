//! Shared bounded nonempty text presence checks for scalar source owners.
use super::{Error, Refusal, invalid};
use crate::raw_document::RawNode;
use serde_json::Value;
use std::collections::BTreeSet;
pub(super) struct Presence {
    text_fields: BTreeSet<String>,
    required: BTreeSet<String>,
    at_least_one: BTreeSet<String>,
}
impl Presence {
    pub(super) fn compile(object: &Value, excluded: &[&str]) -> Result<Self, Error> {
        let attrs = object["attributes"]
            .as_object()
            .ok_or_else(|| invalid("missing singleton attributes"))?;
        let mut required = BTreeSet::new();
        let mut at_least_one = BTreeSet::new();
        for (name, attr) in attrs {
            if attr["requirement"] == "required" && !excluded.contains(&name.as_str()) {
                required.insert(name.clone());
            }
        }
        if let Some(constraints) = object.get("constraints") {
            let constraints = constraints
                .as_object()
                .ok_or_else(|| invalid("unsupported singleton source constraints"))?;
            for (name, fields) in constraints {
                if name != "at_least_one" {
                    return Err(invalid("unsupported singleton source presence constraint"));
                }
                let fields = fields
                    .as_array()
                    .filter(|v| !v.is_empty() && v.len() <= 64)
                    .ok_or_else(|| invalid("bounded singleton presence fields required"))?;
                for value in fields {
                    let name = value
                        .as_str()
                        .ok_or_else(|| invalid("singleton constraint field must be text"))?;
                    if !at_least_one.insert(name.to_owned()) {
                        return Err(invalid("duplicate singleton presence field"));
                    }
                }
            }
        }
        let text_fields = required
            .union(&at_least_one)
            .cloned()
            .collect::<BTreeSet<_>>();
        if text_fields.len() > 64 {
            return Err(invalid("singleton required-field limit exceeded"));
        }
        for name in &text_fields {
            let attr = attrs
                .get(name)
                .ok_or_else(|| invalid("unknown singleton constraint field"))?;
            if attr["type"] != "string_t"
                || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || attr.get("enum").is_some()
            {
                return Err(invalid(
                    "singleton presence checks require scalar text without enum",
                ));
            }
        }
        Ok(Self {
            text_fields,
            required,
            at_least_one,
        })
    }
    pub(super) fn validate(&self, owner: RawNode<'_>) -> Result<(), Refusal> {
        for key in &self.text_fields {
            if let Some(value) = owner.get(key) {
                if !value.string().is_some_and(|s| !s.trim().is_empty()) {
                    return Err(Refusal::SourceValue);
                }
            } else if self.required.contains(key) {
                return Err(Refusal::SourceValue);
            }
        }
        if !self.at_least_one.is_empty()
            && !self.at_least_one.iter().any(|key| owner.get(key).is_some())
        {
            return Err(Refusal::SourceValue);
        }
        Ok(())
    }
}
