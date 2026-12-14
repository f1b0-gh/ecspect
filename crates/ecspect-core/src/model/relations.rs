//! Typed Nickel declaration grammar. Decoding is not semantic admission.
use super::present;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum LinkTargetSpec {
    Root(String),
    Options(LinkTargetOptions),
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkTargetOptions {
    pub root: String,
    #[serde(default, deserialize_with = "present")]
    pub dictionary: Option<DictionarySelection>,
    #[serde(default, deserialize_with = "present")]
    pub predicates: Option<TargetPredicates>,
    #[serde(default, deserialize_with = "present")]
    pub value_type: Option<ValueType>,
    #[serde(default, deserialize_with = "present")]
    pub alternatives: Option<Vec<LinkTargetOptions>>,
    #[serde(default, deserialize_with = "present")]
    pub variant: Option<LinkVariantSpec>,
    #[serde(default)]
    pub unique: bool,
    #[serde(default)]
    pub descend: Vec<LinkDescentSpec>,
    #[serde(default, deserialize_with = "present")]
    pub within: Option<String>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkDescentSpec {
    pub field: String,
    #[serde(default, deserialize_with = "present")]
    pub variant: Option<LinkVariantSpec>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum LinkVariantSpec {
    Name(String),
    Selection(LinkVariantSelection),
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkVariantSelection {
    #[serde(default)]
    pub cases: Vec<String>,
    #[serde(default)]
    pub untagged: bool,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum ValueType {
    String,
    Number,
    DateText,
    Boolean,
    Json,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TargetPredicates {
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_values: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub lexical: Option<ValueLexical>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub numeric: Option<NumericPredicate>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub forbidden_fields: Option<Vec<String>>,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum ValueLexical {
    Uuid,
    IntegerDecimal,
    LongDecimal,
    OcsfEmail,
    CanonicalMac48,
    Ipv6Address,
    AlgorithmPrefixedHash,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum NumericPredicate {
    ExactFloat32Integer,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum DictionarySelection {
    Keys,
    Values,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Within {
    SourceRoot {},
    SourceAncestor {
        depth: usize,
    },
    SourceReference {
        field: String,
    },
    SourceAncestorReference {
        field: String,
        depth: usize,
        target_field: String,
    },
    SourceAncestorSelection {
        field: String,
        depth: usize,
        cases: Vec<SelectionCase>,
    },
    SourceAncestorDictionaryReference {
        field: String,
        depth: usize,
        target_field: String,
    },
    SourceAncestorReferenceFields {
        field: String,
        depth: usize,
        target_fields: Vec<String>,
    },
    SourceEntryReference {
        field: String,
        depth: usize,
    },
    TargetReference {
        field: String,
    },
    TargetAncestorReference {
        field: String,
        depth: usize,
    },
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum NativeGeoPointRepresentation {
    #[serde(rename = "coordinates_2")]
    Coordinates2,
    NumericPoint,
    Geohash,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionCase {
    pub selectors: BTreeMap<String, SelectorMatch>,
    pub target_field: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub index: Option<usize>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub selection: Option<Selection>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum Selection {
    UntaggedField,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SelectorMatch {
    Values(Vec<String>),
    Absent(AbsentSelector),
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AbsentSelector {
    pub absent: bool,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceSpec {
    pub source: LinkTargetSpec,
    pub target: LinkTargetSpec,
    #[serde(default, deserialize_with = "present")]
    pub within: Option<Within>,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default, deserialize_with = "present")]
    pub mirror: Option<ReferenceMirror>,
    #[serde(default, deserialize_with = "present")]
    pub target_geo_point: Option<NativeGeoPointRepresentation>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceMirror {
    pub source_reference: String,
    pub target_reference: String,
    #[serde(default, deserialize_with = "present")]
    pub projection_reference: Option<String>,
    pub source: LinkTargetSpec,
    pub target: LinkTargetSpec,
    pub field: String,
    pub fields: Vec<String>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeSpec {
    pub nodes: TreeNodes,
    pub roots: Vec<TreeRoot>,
    pub children: TreeChildren,
}
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum TreeRoot {
    Fixed(String),
    Routed(Box<TreeRootSource>),
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeRootSource {
    pub source: LinkTargetSpec,
    #[serde(default, deserialize_with = "present")]
    pub value_scope: Option<TreeValueScope>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeValueScope {
    pub pool: String,
    pub variants: BTreeMap<String, Vec<Vec<LinkDescentSpec>>>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeNodes {
    pub root: String,
    pub variant: LinkVariantSpec,
    #[serde(default, deserialize_with = "nonempty_descent")]
    pub descend: Vec<LinkDescentSpec>,
}
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum TreeChildren {
    Legacy(String),
    Typed(BTreeMap<String, TreeChild>),
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeChild {
    pub variant: String,
    #[serde(default, deserialize_with = "present")]
    pub mirror: Option<TreeMirror>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreeMirror {
    pub field: String,
    pub fields: Vec<String>,
    #[serde(default)]
    pub first: bool,
    #[serde(default, deserialize_with = "present")]
    pub unless: Option<String>,
    #[serde(default)]
    pub on_target: bool,
    #[serde(default)]
    pub array_values: bool,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphSpec {
    pub owner: LinkTargetSpec,
    pub nodes: String,
    pub key: String,
    pub edges: String,
    pub source: String,
    pub target: String,
    #[serde(default)]
    pub endpoints_are_keys: bool,
    #[serde(default, deserialize_with = "present")]
    pub native: Option<GraphNative>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphNative {
    pub owners: Vec<LinkTargetSpec>,
    pub node_reference: String,
    pub identity_reference: String,
    pub label_reference: String,
    pub edge_kind: String,
    pub edge_reference: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentBinding {
    pub owner: LinkTargetSpec,
    pub values: String,
    pub counts: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JsonTextSource {
    pub source: LinkTargetSpec,
    #[serde(default)]
    pub mode: JsonTextMode,
}

/// Exact parsing is opt-in; the object mode additionally restricts the root kind.
#[derive(Debug, Default, Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub enum JsonTextMode {
    #[default]
    Syntax,
    ObjectExact,
    ValueExact,
}

super::string_enum!(JsonTextMode {
    Syntax => "syntax",
    ObjectExact => "object_exact",
    ValueExact => "value_exact",
});

fn nonempty_descent<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<LinkDescentSpec>, D::Error> {
    let values = Vec::<LinkDescentSpec>::deserialize(d)?;
    if values.is_empty() {
        return Err(serde::de::Error::custom(
            "explicit descent must not be empty",
        ));
    }
    Ok(values)
}

super::string_enum!(ValueType {
    String => "string",
    Number => "number",
    DateText => "date_text",
    Boolean => "boolean",
    Json => "json",
});

super::string_enum!(ValueLexical {
    Uuid => "uuid",
    IntegerDecimal => "integer_decimal",
    LongDecimal => "long_decimal",
    OcsfEmail => "ocsf_email",
    CanonicalMac48 => "canonical_mac48",
    Ipv6Address => "ipv6_address",
    AlgorithmPrefixedHash => "algorithm_prefixed_hash",
});

super::string_enum!(NumericPredicate {
    ExactFloat32Integer => "exact_float32_integer",
});

super::string_enum!(DictionarySelection {
    Keys => "keys",
    Values => "values",
});

super::string_enum!(NativeGeoPointRepresentation {
    Coordinates2 => "coordinates_2",
    NumericPoint => "numeric_point",
    Geohash => "geohash",
});

super::string_enum!(Selection {
    UntaggedField => "untagged_field",
});
