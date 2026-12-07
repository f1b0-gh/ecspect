//! Immutable shared matchers compiled once from the packaged Nickel registry.
use super::*;
use crate::{evaluate_expression, model::fields::LexicalPattern};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    format_version: u32,
    rules: BTreeMap<String, Definition>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    pattern: String,
    #[serde(default)]
    lowercase: bool,
    #[serde(default)]
    integer_range: Option<[i64; 2]>,
}
pub(super) struct Registry {
    rules: BTreeMap<String, Arc<Rule>>,
}
pub(crate) struct Rule {
    pattern: regex::Regex,
    lowercase: bool,
    integer_range: Option<[i64; 2]>,
    admits_integer_decimal: bool,
}
impl Registry {
    pub(super) fn load() -> Result<Self, Error> {
        let policy: Policy = serde_json::from_value(evaluate_expression(include_str!(
            "../../reference/lexical-policy.ncl"
        ))?)?;
        if policy.format_version != 1 || policy.rules.is_empty() {
            return Err(invalid("lexical policy", "unsupported or empty registry"));
        }
        let rules = policy
            .rules
            .into_iter()
            .map(|(name, definition)| {
                if definition
                    .integer_range
                    .is_some_and(|[low, high]| low > high)
                {
                    return Err(invalid(&name, "unordered lexical integer bounds"));
                }
                let rule = Rule {
                    pattern: regex::Regex::new(&definition.pattern).map_err(Error::Regex)?,
                    lowercase: definition.lowercase,
                    integer_range: definition.integer_range,
                    // These packaged lexical languages contain every canonical
                    // signed integer string; bounded/nonnegative kinds do not.
                    admits_integer_decimal: matches!(
                        name.as_str(),
                        "integer_decimal" | "json_number"
                    ) && definition.integer_range.is_none(),
                };
                Ok((name, Arc::new(rule)))
            })
            .collect::<Result<_, Error>>()?;
        Ok(Self { rules })
    }
    pub(super) fn get(&self, kind: &LexicalPattern) -> Result<Arc<Rule>, Error> {
        let name = serde_json::to_value(kind)?;
        name.as_str()
            .and_then(|s| self.rules.get(s))
            .map(Arc::clone)
            .ok_or_else(|| {
                invalid(
                    "lexical policy",
                    "declared lexical kind has no pinned matcher",
                )
            })
    }
}
impl Rule {
    pub(super) fn admits_integer_decimal(&self) -> bool {
        self.admits_integer_decimal
    }
    pub(crate) fn ocsf_email() -> Result<Arc<Self>, Error> {
        Registry::load()?.get(&LexicalPattern::OcsfEmail)
    }

    pub(crate) fn matches(&self, text: &str) -> bool {
        self.pattern.is_match(text)
            && (!self.lowercase
                || text
                    .chars()
                    .all(|c| c.to_lowercase().eq(std::iter::once(c))))
            && self
                .integer_range
                .is_none_or(|[low, high]| text.parse::<i64>().is_ok_and(|n| n >= low && n <= high))
    }
}

// The exact Rust matcher is native metadata, not a portable JSON Schema pattern.
impl Serialize for Rule {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut descriptor = serializer.serialize_struct("NativeLexicalRule", 3)?;
        descriptor.serialize_field("pattern", self.pattern.as_str())?;
        descriptor.serialize_field("lowercase", &self.lowercase)?;
        descriptor.serialize_field("integer_range", &self.integer_range)?;
        descriptor.end()
    }
}
