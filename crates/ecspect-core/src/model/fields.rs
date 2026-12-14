//! Typed Nickel declaration grammar. Decoding is not semantic admission.
use super::present;
use super::relations::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldSchema {
    pub format_version: u32,
    #[serde(default)]
    pub fields: BTreeMap<String, FieldRule>,
    #[serde(default)]
    pub any_of: Vec<Vec<String>>,
    #[serde(default)]
    pub one_of: Vec<Vec<String>>,
    #[serde(default)]
    pub not_together: Vec<Vec<String>>,
    #[serde(default)]
    pub dependent_any_of: BTreeMap<String, Vec<Vec<String>>>,
    #[serde(default)]
    pub dependent_values: Vec<ValueDependency>,
    #[serde(default, deserialize_with = "present")]
    pub variant: Option<TaggedVariant>,
    #[serde(default)]
    pub value_variants: Vec<TaggedVariant>,
    #[serde(default)]
    pub if_present: BTreeMap<String, ConditionalFields>,
    #[serde(default)]
    pub record_links: BTreeMap<String, BTreeMap<String, LinkTargetSpec>>,
    #[serde(default)]
    pub record_references: BTreeMap<String, ReferenceSpec>,
    #[serde(default)]
    pub record_trees: BTreeMap<String, TreeSpec>,
    #[serde(default)]
    pub record_environment_bindings: BTreeMap<String, EnvironmentBinding>,
    #[serde(default)]
    pub record_json_text: BTreeMap<String, JsonTextSource>,
    #[serde(default)]
    pub record_graphs: BTreeMap<String, GraphSpec>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldRule {
    #[serde(default, deserialize_with = "present")]
    pub dictionary_values: Option<ValueType>,
    #[serde(default, deserialize_with = "present")]
    pub flattened_value: Option<ValueType>,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub cardinality: Cardinality,
    #[serde(default)]
    pub date_pair: bool,
    #[serde(default, deserialize_with = "present")]
    pub date_encoding: Option<DateEncoding>,
    #[serde(default, deserialize_with = "present")]
    pub keyword_tuple: Option<Vec<KeywordSlot>>,
    #[serde(default, deserialize_with = "present")]
    pub raw_type: Option<RawType>,
    #[serde(default)]
    pub allowed_values: Vec<Value>,
    #[serde(default, deserialize_with = "present")]
    pub contains_any: Option<Vec<Value>>,
    #[serde(default, deserialize_with = "present")]
    pub lexical: Option<LexicalPattern>,
    #[serde(default, deserialize_with = "present")]
    pub minimum: Option<serde_json::Number>,
    #[serde(default, deserialize_with = "present")]
    pub maximum: Option<serde_json::Number>,
    #[serde(default, deserialize_with = "present")]
    pub min_length: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    pub max_length: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    pub min_items: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    pub max_items: Option<u64>,
    #[serde(default)]
    pub fields: BTreeMap<String, FieldRule>,
    #[serde(default)]
    pub forbidden: Vec<String>,
    #[serde(default)]
    pub any_of: Vec<Vec<String>>,
    #[serde(default)]
    pub one_of: Vec<Vec<String>>,
    #[serde(default)]
    pub not_together: Vec<Vec<String>>,
    #[serde(default)]
    pub dependent_any_of: BTreeMap<String, Vec<Vec<String>>>,
    #[serde(default)]
    pub dependent_values: Vec<ValueDependency>,
    #[serde(default, deserialize_with = "present")]
    pub variant: Option<TaggedVariant>,
    #[serde(default)]
    pub value_variants: Vec<TaggedVariant>,
    #[serde(default)]
    pub variant_counts: BTreeMap<String, OccurrenceBounds>,
    #[serde(default, deserialize_with = "present")]
    pub presence: Option<OccurrencePresence>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueDependency {
    pub field: String,
    #[serde(default, deserialize_with = "present")]
    pub equals: Option<Value>,
    #[serde(default, deserialize_with = "present")]
    pub contains: Option<ContainsValue>,
    pub any_of: Vec<Vec<String>>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContainsValue {
    #[serde(default, deserialize_with = "present")]
    pub field: Option<String>,
    pub equals: Value,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionalFields {
    pub fields: BTreeMap<String, FieldRule>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum LexicalPattern {
    Uuid,
    X509Serial,
    OcsfEmail,
    OcsfDatetime,
    OcsfMac,
    OcsfIp,
    OcsfBytestring,
    IntegerDecimal,
    LongDecimal,
    NonnegativeIntegerDecimal,
    JsonNumber,
    JsonObjectPrefix,
    EnvironmentBinding,
    DataStreamNamespace,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum DateEncoding {
    EpochMillis,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum RawType {
    Long,
    Keyword,
    Object,
    Json,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OccurrencePresence {
    #[serde(default)]
    pub untagged: bool,
    #[serde(default)]
    pub cases: Vec<String>,
    #[serde(default, deserialize_with = "present")]
    pub max_occurrences: Option<u64>,
    #[serde(default)]
    pub empty_array: bool,
    #[serde(default, deserialize_with = "present")]
    pub empty_marker: Option<String>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OccurrenceBounds {
    #[serde(default, deserialize_with = "present")]
    pub min: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    pub max: Option<u64>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaggedVariant {
    pub field: String,
    pub cases: BTreeMap<String, VariantCase>,
    #[serde(default = "required_variant")]
    pub required: bool,
    #[serde(default, deserialize_with = "present")]
    pub untagged: Option<VariantCase>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantCase {
    #[serde(default, deserialize_with = "present")]
    pub variant: Option<Box<TaggedVariant>>,
    #[serde(default)]
    pub fields: BTreeMap<String, FieldRule>,
    #[serde(default)]
    pub any_of: Vec<Vec<String>>,
    #[serde(default)]
    pub one_of: Vec<Vec<String>>,
    #[serde(default)]
    pub dependent_any_of: BTreeMap<String, Vec<Vec<String>>>,
    #[serde(default)]
    pub dependent_values: Vec<ValueDependency>,
    #[serde(default)]
    pub not_together: Vec<Vec<String>>,
    #[serde(default)]
    pub forbidden: Vec<String>,
}
#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum Cardinality {
    #[default]
    Native,
    Scalar,
    Array,
    ScalarOrArray,
}

fn required_variant() -> bool {
    true
}
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum KeywordSlot {
    Kind(KeywordKind),
    Choices(KeywordChoices),
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum KeywordKind {
    String,
    Uuid,
    LongDecimal,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeywordChoices {
    pub allowed_values: Vec<String>,
}

super::string_enum!(Cardinality {
    Native => "native",
    Scalar => "scalar",
    Array => "array",
    ScalarOrArray => "scalar_or_array",
});

super::string_enum!(DateEncoding {
    EpochMillis => "epoch_millis",
});

super::string_enum!(RawType {
    Long => "long",
    Keyword => "keyword",
    Object => "object",
    Json => "json",
});

super::string_enum!(LexicalPattern {
    Uuid => "uuid",
    X509Serial => "x509_serial",
    OcsfEmail => "ocsf_email",
    OcsfDatetime => "ocsf_datetime",
    OcsfMac => "ocsf_mac",
    OcsfIp => "ocsf_ip",
    OcsfBytestring => "ocsf_bytestring",
    IntegerDecimal => "integer_decimal",
    LongDecimal => "long_decimal",
    NonnegativeIntegerDecimal => "nonnegative_integer_decimal",
    JsonNumber => "json_number",
    JsonObjectPrefix => "json_object_prefix",
    EnvironmentBinding => "environment_binding",
    DataStreamNamespace => "data_stream_namespace",
});

super::string_enum!(KeywordKind {
    String => "string",
    Uuid => "uuid",
    LongDecimal => "long_decimal",
});
