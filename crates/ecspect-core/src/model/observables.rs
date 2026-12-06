//! Observable declaration grammar. Decoding does not admit recipes or values.
//! Reference schemas are explicit identifiers; a resolver must supply their plans.
use super::present;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObservableCatalogue {
    pub format_version: u32,
    pub observables: BTreeMap<String, ObservableDef>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObservableDef {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub role: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub value_type: Option<ValueType>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<ObservableField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_observables: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional_observables: Vec<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub algorithm: Option<HashAlgorithm>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub linked_fields: Option<Vec<LinkedFields>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub associations: Option<Vec<Association>>,
}

pub type LinkedFields = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum ValueType {
    Ip,
    Port,
    Integer,
    Cidr,
    GeoPoint,
    String,
}
string_enum!(ValueType { Ip => "ip", Port => "port", Integer => "integer", Cidr => "cidr", GeoPoint => "geo_point", String => "string" });

/// Specialization labels, not an algorithm implementation interface.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "String")]
pub enum HashAlgorithm {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
}
string_enum!(HashAlgorithm { Md5 => "md5", Sha1 => "sha1", Sha256 => "sha256", Sha384 => "sha384", Sha512 => "sha512" });

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct ObservableField {
    pub path: String,
    pub owner: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub selector: Option<ValueSelector>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum AssociationRelation {
    #[default]
    SameOccurrence,
    NetworkFlow,
}
string_enum!(AssociationRelation { SameOccurrence => "same_occurrence", NetworkFlow => "network_flow" });

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum StringComparison {
    #[default]
    Exact,
    AsciiCaseInsensitive,
}
string_enum!(StringComparison { Exact => "exact", AsciiCaseInsensitive => "ascii_case_insensitive" });

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct FieldCondition {
    pub field: String,
    pub equals: String,
    #[serde(default)]
    pub comparison: StringComparison,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Association {
    pub fields: LinkedFields,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub optional_fields: LinkedFields,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<FieldCondition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context_fields: Vec<ObservableField>,
    #[serde(default)]
    pub relation: AssociationRelation,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum MailboxPart {
    Address,
    DisplayName,
}
string_enum!(MailboxPart { Address => "address", DisplayName => "display_name" });

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum HeaderPart {
    Text,
    MessageIds,
    IpLiteral,
}
string_enum!(HeaderPart { Text => "text", MessageIds => "message_ids", IpLiteral => "ip_literal" });

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum SpfIdentity {
    MailFrom,
    Helo,
}
string_enum!(SpfIdentity { MailFrom => "mail_from", Helo => "helo" });

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ValueSelector {
    Header {
        name: String,
        part: HeaderPart,
    },
    HeaderParameter {
        name: String,
        parameter: String,
    },
    Mailbox {
        part: MailboxPart,
    },
    SpfIdentity {
        identity: SpfIdentity,
    },
    Reference {
        schema: String,
        binding: String,
        target: String,
    },
}
