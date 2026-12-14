//! Typed Nickel declaration grammar. Decoding is not semantic admission.
use super::fields::FieldSchema;
use super::present;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventSchema {
    pub class: String,
    pub domain: String,
    #[serde(default, rename = "deprecated")]
    pub deprecated: bool,
    #[serde(default, rename = "compatible_event_category")]
    pub compatible_event_category: Vec<String>,
    /// Trusted authoring justification when no ECS category fits this class.
    /// This is metadata, not a value inferred from an incoming event.
    #[serde(default, deserialize_with = "present")]
    pub uncategorized_reason: Option<String>,
    #[serde(default, rename = "activities")]
    pub activities: Vec<ActivityDef>,
    #[serde(default, deserialize_with = "present")]
    pub schema: Option<FieldSchema>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityDef {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectDef {
    pub name: String,
    pub instantiated_as: String,
    /// Explicit enclosing additive object definitions, outermost first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub within: Vec<String>,
    pub roles: Vec<String>,
    #[serde(default)]
    pub state_graph: bool,
    #[serde(default)]
    pub identity_fields: BTreeMap<String, String>,
    #[serde(default)]
    pub ecs_fields: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub fields: Vec<FieldDef>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDef {
    pub path: String,
    /// Exact ECS source for an explicitly authorized extension placement.
    /// This does not make the extension path a native ECS field.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub ecs_reuse: Option<String>,
    /// Authored meaning; documentation does not establish a source mapping.
    #[serde(
        default,
        deserialize_with = "field_description",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(default)]
    pub deprecated: bool,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub allowed_values: Vec<String>,
    #[serde(default)]
    pub substring_searchable: bool,
}

fn field_description<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    let description = String::deserialize(deserializer)?;
    if description.trim().is_empty() {
        return Err(serde::de::Error::custom(
            "field description must not be blank",
        ));
    }
    Ok(Some(description))
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileDef {
    pub name: String,
    pub requirements: Requirements,
    #[serde(default, deserialize_with = "present")]
    pub classes: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    pub schema: Option<FieldSchema>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateDef {
    pub name: String,
    #[serde(default)]
    pub deprecated: bool,
    pub event_kind: String,
    pub requirements: Requirements,
    #[serde(default, deserialize_with = "present")]
    pub schema: Option<FieldSchema>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordSchema {
    pub record: String,
    #[serde(default)]
    pub deprecated: bool,
    pub schema: FieldSchema,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    pub format_version: u32,
    pub domain: String,
    #[serde(default)]
    pub fields: BTreeMap<String, FieldRequirement>,
    #[serde(default)]
    pub any_of: Vec<BTreeMap<String, FieldRequirement>>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldRequirement {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub allowed_values: Vec<Value>,
    #[serde(default)]
    pub semantics: Option<SemanticNeed>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SemanticNeed {
    pub role: Option<SemanticRole>,
    pub nature: Option<Nature>,
    pub identity_kind: Option<String>,
    #[serde(default)]
    pub stable: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum SemanticRole {
    Actor,
    Target,
    Subject,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum Nature {
    Request,
    Succeeded,
    Failed,
    ObservedState,
}

super::string_enum!(SemanticRole {
    Actor => "actor",
    Target => "target",
    Subject => "subject",
});

super::string_enum!(Nature {
    Request => "request",
    Succeeded => "succeeded",
    Failed => "failed",
    ObservedState => "observed_state",
});
