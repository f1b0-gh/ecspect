use super::{
    Error, ReferenceWitness, TargetParentReference, TargetTextScope, TextWitness, invalid,
};
use crate::validation::Selection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spec {
    pub format_version: u32,
    pub id: String,
    pub source: Source,
    pub routes: Vec<Route>,
    pub rules: Vec<Rule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub record_groups: Vec<super::RecordGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_value_groups: Vec<super::ReferenceValueGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchored_record_groups: Vec<super::AnchoredRecordGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_owned_groups: Vec<super::SourceOwnedGroup>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "super::fresh_records::optional_group"
    )]
    pub fresh_records: Option<super::FreshRecordGroup>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "super::connection_groups::optional_group"
    )]
    pub connection_records: Option<super::ConnectionRecordGroup>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "super::peer_records::optional_group"
    )]
    pub peer_records: Option<super::PeerRecordGroup>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "super::cloud_origin::optional_group"
    )]
    pub cloud_origin: Option<super::CloudOriginGroup>,
}
/// Exact source vocabulary selected by an authored conversion declaration.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub version: String,
    pub nickel_sha256: String,
    pub class: String,
    pub class_uid: u64,
}
/// Explicit source activity IDs and their native target validation selection.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub source_activities: Vec<u64>,
    pub target: Selection,
    /// For states, the independently supplied scalar event.action must match.
    /// This is an authored correspondence, never inferred from an activity name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_action: Option<String>,
    /// Independent facts required to distinguish source routes sharing a target.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context: Vec<ContextGuard>,
    /// Source/native identity obligations, checked on original inputs before writing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_identities: Vec<super::ContextIdentity>,
}
/// Bounded predicates over independently supplied text, with declared ECS/native type authority.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "predicate", rename_all = "snake_case", deny_unknown_fields)]
pub enum ContextGuard {
    NonemptyText { path: String },
    TextEquals { path: String, value: String },
}
impl ContextGuard {
    pub fn path(&self) -> &str {
        match self {
            Self::NonemptyText { path } | Self::TextEquals { path, .. } => path,
        }
    }
    pub(super) fn accepts(&self, value: &str) -> bool {
        match self {
            Self::NonemptyText { .. } => !value.trim().is_empty(),
            Self::TextEquals {
                value: expected, ..
            } => value == expected,
        }
    }
}
/// Operation kind; the authored rule carries its typed operands.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    IdentityBoolean,
    IdentityString,
    LowercaseString,
    SingletonString,
    SingletonUidPair,
    ObjectUidPair,
    ObjectString,
    ObjectText,
    ObjectPairedTimestampMillis,
    ObjectPreservedTimestampPair,
    ObjectBoolean,
    ObjectSignedIntegerOrDecimal,
    IdentityByteCount,
    IdentityNonnegativeInteger,
    GuardedSignedInteger,
    SignedIntegerOrDecimal,
    ObjectNonnegativeInteger,
    ObjectGeographic,
    SingletonGeographic,
    SingletonNonnegativeInteger,
    ObjectToJsonText,
    PairedEnumeration,
    PairedIntegerEnumeration,
    DnsResponseCode,
    ObjectPairedEnumeration,
    PairedTimestampMillis,
    DurationMillisToNanos,
    TimezoneOffsetMinutes,
    RawDataFingerprint,
    ReportedHassh,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BooleanRule {
    pub source_field: String,
    pub target_path: String,
    pub target_object: String,
    pub meaning: String,
}
/// Scalar text operands; the operation selects exact copy or Unicode lowercase.
/// Neither operation parses, trims or infers semantics.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StringRule {
    pub source_field: String,
    pub target_path: String,
    /// Exact target text type; absent declarations retain their keyword contract.
    #[serde(default, skip_serializing_if = "ObjectTextTargetKind::is_keyword")]
    pub target_kind: ObjectTextTargetKind,
    /// Verify the original scalar under a same-path guard before projection.
    /// This never creates or repairs a route's independent classification fact.
    #[serde(default, skip_serializing_if = "is_false")]
    pub verify_guarded_target: bool,
    /// Copy an ordered array of reported strings without a scalar transformation.
    #[serde(default, skip_serializing_if = "is_false")]
    pub source_array: bool,
    /// Native owner; omitted only when the target has direct ECS authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_object: Option<String>,
    pub meaning: String,
}
/// A source-reported byte count, never a size computed from the output document.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ByteCountRule {
    pub source_field: String,
    pub target_path: String,
    pub target_object: String,
    pub meaning: String,
}
/// Exact nonnegative integer projection; units and meaning belong to the binding.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntegerRule {
    pub source_field: String,
    pub target_path: String,
    pub target_object: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enum_codes: Vec<i64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub source_array: bool,
    pub meaning: String,
}
/// Exact signed scalar, requiring an independent owner identity and an authored activity.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GuardedIntegerRule {
    pub source_field: String,
    pub source_activities: Vec<u64>,
    pub source_owner: Vec<String>,
    pub source_object: String,
    pub source_identity: String,
    pub target_identity: String,
    pub target_path: String,
    pub target_object: String,
    pub meaning: String,
}
/// Exact signed source integer, with an exclusive bounded decimal text fallback.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntegerFallbackRule {
    pub source_field: String,
    pub target_path: String,
    pub target_decimal_path: String,
    pub target_object: String,
    /// Maximum canonical ASCII text bytes, including a possible minus sign.
    pub max_decimal_bytes: usize,
    pub meaning: String,
}
/// Coordinates of an explicitly associated OCSF geographic object.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectGeographicRule {
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub target_path: String,
    pub target_latitude_path: String,
    pub target_longitude_path: String,
    pub target_object: String,
    pub witnesses: Vec<TextWitness>,
    pub meaning: String,
}
impl ObjectGeographicRule {
    pub fn source_path(&self, member: &str) -> String {
        self.object_path()
            .chain(std::iter::once(member))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}

/// Coordinates of one statically bound scalar OCSF owner; arrays are refused.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SingletonGeographicRule {
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub target_path: String,
    pub target_latitude_path: String,
    pub target_longitude_path: String,
    pub target_object: String,
    pub meaning: String,
}
impl SingletonGeographicRule {
    pub fn source_path(&self, member: &str) -> String {
        self.object_path()
            .chain(std::iter::once(member))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}

/// Count at an explicitly associated source/target object occurrence.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectIntegerRule {
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub target_path: String,
    pub target_object: String,
    pub witnesses: Vec<TextWitness>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_witnesses: Vec<ReferenceWitness>,
    pub forbidden_target_fields: Vec<String>,
    /// Optional singleton projection whose owner is independently identified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_route: Option<super::reference_text::ReferenceTextRoute>,
    /// Keep unrelated native owners when both independent identities match.
    #[serde(default, skip_serializing_if = "is_false")]
    pub preserve_unmatched_targets: bool,
    pub meaning: String,
}
impl ObjectIntegerRule {
    pub fn source_path(&self) -> String {
        self.object_path()
            .chain(std::iter::once(self.source_value_field.as_str()))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}
/// Count inside one statically bound object; every source and target parent is scalar.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SingletonIntegerRule {
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub target_path: String,
    pub target_object: String,
    pub meaning: String,
}
impl SingletonIntegerRule {
    pub fn source_path(&self) -> String {
        self.object_path()
            .chain(std::iter::once(self.source_value_field.as_str()))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}
/// Independent identity of an existing scalar owner.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerTextWitness {
    pub source_field: String,
    pub target_field: String,
}
/// Exact text in a scalar owner; existing facts require an independent witness.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SingletonStringRule {
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub target_path: String,
    pub target_object: String,
    pub owner_witness: OwnerTextWitness,
    pub meaning: String,
}
impl SingletonStringRule {
    pub fn source_path(&self) -> String {
        self.object_path()
            .chain(std::iter::once(self.source_value_field.as_str()))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}
/// Reported scalar UID pair. Numeric presence requires UID; no decimal equivalence inferred.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SingletonUidPairRule {
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub target_path: String,
    pub target_numeric_path: String,
    pub target_object: String,
    pub meaning: String,
}
impl SingletonUidPairRule {
    /// The optional numeric carrier is a direct ECS raw object on the UID owner.
    pub(crate) fn raw_carrier(&self) -> Option<&str> {
        let owner = self.target_path.strip_suffix(".id")?;
        let carrier = self.target_numeric_path.strip_suffix(".uid_numeric")?;
        (carrier.strip_suffix(".raw")? == owner).then_some(carrier)
    }

    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
    pub fn source_path(&self, member: &str) -> String {
        self.object_path()
            .chain(std::iter::once(member))
            .collect::<Vec<_>>()
            .join(".")
    }
}
/// UID pair at explicitly associated source and native object occurrences.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectUidPairRule {
    pub association_id: String,
    pub witnesses: Vec<TextWitness>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_witnesses: Vec<ReferenceWitness>,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub target_path: String,
    pub target_numeric_path: String,
    pub target_object: String,
    pub meaning: String,
}
impl ObjectUidPairRule {
    pub(super) fn scalar_spec(&self) -> SingletonUidPairRule {
        SingletonUidPairRule {
            source_field: self.source_field.clone(),
            source_descend: self.source_descend.clone(),
            source_object: self.source_object.clone(),
            target_path: self.target_path.clone(),
            target_numeric_path: self.target_numeric_path.clone(),
            target_object: self.target_object.clone(),
            meaning: self.meaning.clone(),
        }
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
    pub fn source_path(&self, member: &str) -> String {
        self.object_path()
            .chain(std::iter::once(member))
            .collect::<Vec<_>>()
            .join(".")
    }
}
/// Exact text at an explicitly associated owner, with checked reference identity.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectStringRule {
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub target_path: String,
    pub target_object: String,
    pub witnesses: Vec<TextWitness>,
    pub reference_witnesses: Vec<ReferenceWitness>,
    /// Keep unrelated native owners when both independent identities match.
    #[serde(default, skip_serializing_if = "is_false")]
    pub preserve_unmatched_targets: bool,
    pub meaning: String,
}
impl ObjectStringRule {
    pub fn source_path(&self) -> String {
        self.object_path()
            .chain(std::iter::once(self.source_value_field.as_str()))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}
/// Authored encoding: preserve a scalar/list, or wrap one scalar in a list.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TextEncoding {
    Scalar,
    SingletonArray,
    /// Preserve an ordered source array without wrapping or deduplication.
    Array,
}
impl TextEncoding {
    pub(crate) fn is_array(self) -> bool {
        matches!(self, Self::SingletonArray | Self::Array)
    }
}
/// Explicit source-to-text encoding; the default preserves existing declarations.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ObjectTextSourceEncoding {
    #[default]
    Text,
    /// Preserve an ordered array whose every element is text.
    TextArray,
    IntegerDecimal {
        max_bytes: usize,
    },
    /// Preserve exact JSON in text without interpreting opaque keys.
    JsonValue {
        max_bytes: usize,
        /// Restrict the source to an untyped OCSF object and require an object value.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        object_only: bool,
    },
}
impl ObjectTextSourceEncoding {
    pub(crate) fn is_text(&self) -> bool {
        matches!(self, Self::Text)
    }
    pub(super) fn valid(self) -> bool {
        match self {
            Self::Text | Self::TextArray => true,
            Self::IntegerDecimal { max_bytes } => (1..=32_766).contains(&max_bytes),
            Self::JsonValue { max_bytes, .. } => (1..=1_048_576).contains(&max_bytes),
        }
    }
}
/// An exact native/official ECS text type, never inferred from an observed value.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectTextTargetKind {
    #[default]
    Keyword,
    Wildcard,
}
impl ObjectTextTargetKind {
    fn is_keyword(&self) -> bool {
        matches!(self, Self::Keyword)
    }
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Keyword => "keyword",
            Self::Wildcard => "wildcard",
        }
    }
}
/// Exact boolean projection through independently declared native object references.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectBooleanRule {
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub target_path: String,
    pub target_object: String,
    pub reference_route: super::reference_text::ReferenceTextRoute,
    pub meaning: String,
}
impl ObjectBooleanRule {
    pub fn source_path(&self) -> String {
        self.object_path()
            .chain(std::iter::once(self.source_value_field.as_str()))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}
/// Exact signed integer projection with an exclusive decimal fallback through independently declared native object references.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectIntegerFallbackRule {
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub target_path: String,
    pub target_decimal_path: String,
    pub max_decimal_bytes: usize,
    pub target_object: String,
    pub reference_route: super::reference_text::ReferenceTextRoute,
    pub meaning: String,
}
impl ObjectIntegerFallbackRule {
    pub fn source_path(&self) -> String {
        self.object_path()
            .chain(std::iter::once(self.source_value_field.as_str()))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}
/// Partial encoded text projection into explicitly associated object occurrences.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectTextRule {
    /// Same-owner scalar whose supplied value must occur in the supplied array.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_array_member: Option<String>,
    #[serde(default)]
    pub target_kind: ObjectTextTargetKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_route: Option<super::reference_text::ReferenceTextRoute>,
    #[serde(default, skip_serializing_if = "ObjectTextSourceEncoding::is_text")]
    pub source_encoding: ObjectTextSourceEncoding,
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub target_path: String,
    pub target_object: String,
    pub witnesses: Vec<TextWitness>,
    pub target_validation: TargetValidation,
    pub target_encoding: TextEncoding,
    #[serde(default)]
    pub target_wrapper_per_source: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_scope: Option<TargetTextScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_parent_reference: Option<TargetParentReference>,
    pub meaning: String,
}
impl ObjectTextRule {
    pub fn source_path(&self) -> String {
        self.object_path()
            .chain(std::iter::once(self.source_value_field.as_str()))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
}
/// Preserve an opaque source object as exact JSON, without normalizing its keys.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectJsonRule {
    pub source_field: String,
    pub target_path: String,
    pub target_object: String,
    /// Admit any exact JSON value for a source field declared as json_t.
    #[serde(default, skip_serializing_if = "is_false")]
    pub any_json_value: bool,
    pub meaning: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnumValue {
    pub source_id: u64,
    pub target_value: String,
}
/// A bounded source requirement, applied only when a temporal leaf is present.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TemporalCondition {
    Aggregate,
}
/// Exact instant in one independently associated source-object occurrence.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectTimestampRule {
    /// Associate a flat source owner with one distinct native wrapper.
    #[serde(default, skip_serializing_if = "is_false")]
    pub target_wrapper_per_source: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_route: Option<super::reference_text::ReferenceTextRoute>,
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub source_datetime_field: String,
    pub target_path: String,
    pub target_object: String,
    pub witnesses: Vec<TextWitness>,
    pub meaning: String,
}
impl ObjectTimestampRule {
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
    pub(crate) fn source_path(&self, field: &str) -> String {
        self.object_path()
            .chain(std::iter::once(field))
            .collect::<Vec<_>>()
            .join(".")
    }
}
/// Preserve each supplied representation; never synthesize a missing sibling.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectTimestampPairRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_route: Option<super::reference_text::ReferenceTextRoute>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub witnesses: Vec<TextWitness>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_witnesses: Vec<ReferenceWitness>,
    pub association_id: String,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_value_field: String,
    pub source_datetime_field: String,
    pub target_path: String,
    pub target_datetime_path: String,
    pub target_object: String,
    pub meaning: String,
}
impl ObjectTimestampPairRule {
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
    pub(crate) fn source_path(&self, field: &str) -> String {
        self.object_path()
            .chain(std::iter::once(field))
            .collect::<Vec<_>>()
            .join(".")
    }
}
/// Epoch milliseconds and its explicit datetime profile alias share one instant.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TimestampRule {
    pub source_field: String,
    pub source_datetime_field: String,
    pub target_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_object: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_condition: Option<TemporalCondition>,
    pub meaning: String,
}
/// Explicit source timezone offset projected to the official ECS differential.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TimezoneRule {
    pub source_field: String,
    pub target_path: String,
    pub meaning: String,
}
/// Exact duration scaling with official ECS or explicit native ownership.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DurationRule {
    pub source_field: String,
    pub target_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_object: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_condition: Option<TemporalCondition>,
    pub meaning: String,
}
/// Source statuses outside the ECS target vocabulary retain their native detail.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnumDetail {
    pub target_path: String,
    pub known_values: Vec<EnumValue>,
}
/// Finite-value admission never replaces validation of the whole candidate.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetValidation {
    /// Conservatively admit each value through every conditional branch.
    #[default]
    AllContexts,
    /// Check common domains now and context-dependent constraints at projection.
    SuppliedContext,
}
impl TargetValidation {
    pub(super) fn is_all_contexts(&self) -> bool {
        matches!(self, Self::AllContexts)
    }
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntegerEnumerationFallback {
    pub target_path: String,
    pub source_codes: Vec<u64>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntegerEnumerationRule {
    pub source_field: String,
    pub source_label_field: String,
    pub target_path: String,
    pub target_label_path: String,
    pub source_codes: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_object: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<IntegerEnumerationFallback>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub require_other_label: bool,
    pub meaning: String,
}
impl IntegerEnumerationRule {
    pub(crate) fn fallback_contains(&self, code: u64) -> bool {
        self.fallback
            .as_ref()
            .is_some_and(|fallback| fallback.source_codes.contains(&code))
    }

    pub(crate) fn code_target(&self, code: u64) -> &str {
        match &self.fallback {
            Some(fallback) if fallback.source_codes.contains(&code) => &fallback.target_path,
            _ => &self.target_path,
        }
    }
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnumerationAuxiliaryFields {
    pub unmapped_object: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_object: Option<String>,
    #[serde(default, skip_serializing_if = "ObjectTextTargetKind::is_keyword")]
    pub label_kind: ObjectTextTargetKind,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DnsResponseCodeRule {
    pub source_field: String,
    pub source_label_field: String,
    pub target_path: String,
    pub target_label_path: String,
    pub target_group_path: String,
    pub target_unmapped_path: String,
    pub target_object: String,
    pub anchor_reference: String,
    pub anchor_source: String,
    pub anchor_target: String,
    pub known_values: Vec<EnumValue>,
    pub grouped_values: Vec<EnumValue>,
    pub unmapped_codes: Vec<u64>,
    pub meaning: String,
}
impl DnsResponseCodeRule {
    pub(crate) fn codes(&self) -> impl Iterator<Item = u64> + '_ {
        self.known_values
            .iter()
            .chain(&self.grouped_values)
            .map(|value| value.source_id)
            .chain(self.unmapped_codes.iter().copied())
    }
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnumerationRule {
    pub source_field: String,
    pub source_label_field: String,
    pub target_path: String,
    pub target_label_path: String,
    pub target_unmapped_path: String,
    pub target_object: String,
    pub known_values: Vec<EnumValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auxiliary_fields: Option<EnumerationAuxiliaryFields>,
    /// When present, unselected ECS values remain independent context facts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_detail: Option<EnumDetail>,
    /// The authored source contract requires a nonempty label for Other (99).
    #[serde(default, skip_serializing_if = "is_false")]
    pub require_other_label: bool,
    #[serde(default, skip_serializing_if = "TargetValidation::is_all_contexts")]
    pub target_validation: TargetValidation,
    pub meaning: String,
}
impl EnumerationRule {
    pub(crate) fn label_kind(&self) -> &'static str {
        self.auxiliary_fields
            .as_ref()
            .map_or("keyword", |fields| fields.label_kind.as_str())
    }
    pub(crate) fn target_owner(&self, path: &str) -> &str {
        match &self.auxiliary_fields {
            Some(fields) if path == self.target_unmapped_path => &fields.unmapped_object,
            Some(fields) if path == self.target_label_path => fields
                .label_object
                .as_deref()
                .unwrap_or(&self.target_object),
            _ => &self.target_object,
        }
    }

    pub(crate) fn known_branches(&self) -> impl Iterator<Item = (&str, &[EnumValue])> {
        std::iter::once((self.target_path.as_str(), self.known_values.as_slice())).chain(
            self.native_detail
                .as_ref()
                .map(|v| (v.target_path.as_str(), v.known_values.as_slice())),
        )
    }
    pub(crate) fn values(&self) -> impl Iterator<Item = &EnumValue> {
        self.known_branches().flat_map(|(_, values)| values)
    }
    /// Source zero may be a declared value (for example TSIG NoError).
    /// Other remains unmapped; an undeclared zero retains the ordinary fallback.
    pub(crate) fn is_unmapped(&self, id: u64) -> bool {
        id == 99 || id == 0 && !self.values().any(|value| value.source_id == 0)
    }
    pub(crate) fn unmapped_codes(&self) -> impl Iterator<Item = u64> + '_ {
        [0, 99].into_iter().filter(|id| self.is_unmapped(*id))
    }
}
/// Whether a reported sibling must match the pinned enum caption.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EnumerationLabelPolicy {
    #[default]
    RequireCaption,
    /// Preserve the observed label separately and warn on known-caption differences.
    /// The numeric code alone determines normalized meaning.
    PreserveReported,
}
impl EnumerationLabelPolicy {
    pub(crate) fn requires_caption(&self) -> bool {
        matches!(self, Self::RequireCaption)
    }
}
/// Finite enumeration at explicitly associated object occurrences.
/// Only supplied-context target validation is supported; the whole candidate is checked.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectEnumerationRule {
    pub association_id: String,
    /// Optional independent identity verification through declared native references.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_route: Option<super::reference_text::ReferenceTextRoute>,
    /// Construct a named native reference to the independently associated anchor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constructed_anchor_reference: Option<super::ReferenceAnchor>,
    /// Associate each flat source object with a distinct declared target wrapper.
    #[serde(default, skip_serializing_if = "is_false")]
    pub target_wrapper_per_source: bool,
    pub source_field: String,
    pub source_descend: Vec<String>,
    pub source_object: String,
    pub source_id_field: String,
    pub source_label_field: String,
    #[serde(
        default,
        skip_serializing_if = "EnumerationLabelPolicy::requires_caption"
    )]
    pub label_policy: EnumerationLabelPolicy,
    #[serde(default, skip_serializing_if = "is_false")]
    pub allow_label_without_id: bool,
    pub target_path: String,
    pub target_label_path: String,
    pub target_unmapped_path: String,
    pub target_object: String,
    pub witnesses: Vec<TextWitness>,
    pub known_values: Vec<EnumValue>,
    pub require_other_label: bool,
    pub target_validation: TargetValidation,
    pub meaning: String,
}
impl ObjectEnumerationRule {
    pub(super) fn object_path(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field.as_str())
            .chain(self.source_descend.iter().map(String::as_str))
    }
    pub fn source_path(&self, member: &str) -> String {
        self.object_path()
            .chain(std::iter::once(member))
            .collect::<Vec<_>>()
            .join(".")
    }
    pub(crate) fn scalar_spec(&self) -> EnumerationRule {
        EnumerationRule {
            source_field: self.source_id_field.clone(),
            source_label_field: self.source_label_field.clone(),
            target_path: self.target_path.clone(),
            target_label_path: self.target_label_path.clone(),
            target_unmapped_path: self.target_unmapped_path.clone(),
            target_object: self.target_object.clone(),
            known_values: self.known_values.clone(),
            auxiliary_fields: None,
            native_detail: None,
            require_other_label: self.require_other_label,
            target_validation: self.target_validation.clone(),
            meaning: self.meaning.clone(),
        }
    }
}
fn is_false(value: &bool) -> bool {
    !*value
}
/// One explicit fingerprint vocabulary and its observed label/code fallbacks.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FingerprintComponent {
    pub target_path: String,
    pub target_label_path: String,
    pub target_unmapped_path: String,
    pub known_values: Vec<EnumValue>,
}
impl FingerprintComponent {
    pub fn targets(&self) -> impl Iterator<Item = (&str, &str)> {
        [
            (self.target_path.as_str(), "keyword"),
            (self.target_label_path.as_str(), "wildcard"),
            (self.target_unmapped_path.as_str(), "long"),
        ]
        .into_iter()
    }
}
/// Reported fingerprint of the original event; never recomputed or certified.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawFingerprintRule {
    pub source_field: String,
    pub source_object: String,
    pub target_path: String,
    pub metadata_object: String,
    pub unmapped_object: String,
    pub algorithm: FingerprintComponent,
    pub encoding: FingerprintComponent,
    pub serialization: FingerprintComponent,
    pub meaning: String,
}
impl RawFingerprintRule {
    pub fn components(&self) -> [(&str, &str, &FingerprintComponent); 3] {
        [
            ("algorithm_id", "algorithm", &self.algorithm),
            ("encoding_id", "encoding", &self.encoding),
            ("serialization_id", "serialization", &self.serialization),
        ]
    }
    /// Each extension field keeps its distinct native owner; event.hash is ECS.
    pub fn owner(&self, target: &str) -> Option<&str> {
        if target == self.target_path {
            return None;
        }
        self.components().into_iter().find_map(|(_, _, component)| {
            if target == component.target_path {
                Some(self.metadata_object.as_str())
            } else if target == component.target_label_path
                || target == component.target_unmapped_path
            {
                Some(self.unmapped_object.as_str())
            } else {
                None
            }
        })
    }
    fn check(&self) -> Result<(), Error> {
        if self.source_field != "raw_data_hash"
            || self.source_object != "fingerprint"
            || self.target_path != "event.hash"
            || [&self.metadata_object, &self.unmapped_object]
                .into_iter()
                .any(|s| s.is_empty() || s.len() > 512)
        {
            return Err(invalid(
                "raw fingerprint requires its original-event source, ECS destination and native owners",
            ));
        }
        for (_, _, component) in self.components() {
            let mut ids = BTreeSet::new();
            let mut values = BTreeSet::new();
            if component.known_values.is_empty()
                || component.known_values.len() > 256
                || component.known_values.iter().any(|v| {
                    matches!(v.source_id, 0 | 99)
                        || !ids.insert(v.source_id)
                        || !name(&v.target_value)
                        || !values.insert(&v.target_value)
                })
            {
                return Err(invalid("invalid fingerprint enumeration table"));
            }
        }
        Ok(())
    }
}
/// Authored semantic decisions; matching names/types alone are insufficient.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum Rule {
    IdentityBoolean(BooleanRule),
    IdentityString(StringRule),
    LowercaseString(StringRule),
    SingletonString(SingletonStringRule),
    SingletonUidPair(SingletonUidPairRule),
    ObjectUidPair(ObjectUidPairRule),
    ObjectString(ObjectStringRule),
    ObjectText(ObjectTextRule),
    ObjectPairedTimestampMillis(ObjectTimestampRule),
    ObjectPreservedTimestampPair(ObjectTimestampPairRule),
    ObjectBoolean(ObjectBooleanRule),
    ObjectSignedIntegerOrDecimal(ObjectIntegerFallbackRule),
    IdentityByteCount(ByteCountRule),
    IdentityNonnegativeInteger(IntegerRule),
    GuardedSignedInteger(GuardedIntegerRule),
    SignedIntegerOrDecimal(IntegerFallbackRule),
    ObjectNonnegativeInteger(ObjectIntegerRule),
    ObjectGeographic(ObjectGeographicRule),
    SingletonGeographic(SingletonGeographicRule),
    SingletonNonnegativeInteger(SingletonIntegerRule),
    ObjectToJsonText(ObjectJsonRule),
    PairedEnumeration(EnumerationRule),
    PairedIntegerEnumeration(IntegerEnumerationRule),
    DnsResponseCode(DnsResponseCodeRule),
    ObjectPairedEnumeration(ObjectEnumerationRule),
    PairedTimestampMillis(TimestampRule),
    DurationMillisToNanos(DurationRule),
    TimezoneOffsetMinutes(TimezoneRule),
    RawDataFingerprint(Box<RawFingerprintRule>),
    ReportedHassh(Box<super::ReportedHasshRule>),
}
impl Rule {
    pub(super) fn association_id(&self) -> Option<&str> {
        match self {
            Self::ObjectNonnegativeInteger(r) => Some(&r.association_id),
            Self::ObjectGeographic(r) => Some(&r.association_id),
            Self::ObjectString(r) => Some(&r.association_id),
            Self::ObjectText(r) => Some(&r.association_id),
            Self::ObjectPairedTimestampMillis(r) => Some(&r.association_id),
            Self::ObjectPreservedTimestampPair(r) => Some(&r.association_id),
            Self::ObjectBoolean(r) => Some(&r.association_id),
            Self::ObjectSignedIntegerOrDecimal(r) => Some(&r.association_id),
            Self::ObjectUidPair(r) => Some(&r.association_id),
            Self::ObjectPairedEnumeration(r) => Some(&r.association_id),
            _ => None,
        }
    }
    pub fn source_field(&self) -> &str {
        match self {
            Self::IdentityBoolean(r) => &r.source_field,
            Self::IdentityString(r) | Self::LowercaseString(r) => &r.source_field,
            Self::SingletonString(r) => &r.source_field,
            Self::SingletonUidPair(r) => &r.source_field,
            Self::ObjectUidPair(r) => &r.source_field,
            Self::ObjectString(r) => &r.source_field,
            Self::ObjectText(r) => &r.source_field,
            Self::ObjectPairedTimestampMillis(r) => &r.source_field,
            Self::ObjectPreservedTimestampPair(r) => &r.source_field,
            Self::ObjectBoolean(r) => &r.source_field,
            Self::ObjectSignedIntegerOrDecimal(r) => &r.source_field,
            Self::IdentityByteCount(r) => &r.source_field,
            Self::IdentityNonnegativeInteger(r) => &r.source_field,
            Self::GuardedSignedInteger(r) => &r.source_field,
            Self::SignedIntegerOrDecimal(r) => &r.source_field,
            Self::ObjectNonnegativeInteger(r) => &r.source_field,
            Self::ObjectGeographic(r) => &r.source_field,
            Self::SingletonGeographic(r) => &r.source_field,
            Self::SingletonNonnegativeInteger(r) => &r.source_field,
            Self::ObjectToJsonText(r) => &r.source_field,
            Self::PairedEnumeration(r) => &r.source_field,
            Self::PairedIntegerEnumeration(r) => &r.source_field,
            Self::DnsResponseCode(r) => &r.source_field,
            Self::ObjectPairedEnumeration(r) => &r.source_field,
            Self::PairedTimestampMillis(r) => &r.source_field,
            Self::DurationMillisToNanos(r) => &r.source_field,
            Self::TimezoneOffsetMinutes(r) => &r.source_field,
            Self::RawDataFingerprint(r) => &r.source_field,
            Self::ReportedHassh(r) => &r.source_field,
        }
    }
    pub fn source_fields(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.source_field()).chain(match self {
            Self::IdentityBoolean(_)
            | Self::IdentityString(_)
            | Self::LowercaseString(_)
            | Self::SingletonString(_)
            | Self::SingletonUidPair(_)
            | Self::ObjectUidPair(_)
            | Self::ObjectPairedEnumeration(_)
            | Self::ObjectString(_)
            | Self::ObjectText(_)
            | Self::ObjectPairedTimestampMillis(_)
            | Self::ObjectPreservedTimestampPair(_)
            | Self::ObjectBoolean(_)
            | Self::ObjectSignedIntegerOrDecimal(_)
            | Self::IdentityByteCount(_)
            | Self::IdentityNonnegativeInteger(_)
            | Self::GuardedSignedInteger(_)
            | Self::SignedIntegerOrDecimal(_)
            | Self::SingletonNonnegativeInteger(_)
            | Self::ObjectNonnegativeInteger(_)
            | Self::ObjectGeographic(_)
            | Self::SingletonGeographic(_)
            | Self::ObjectToJsonText(_)
            | Self::DurationMillisToNanos(_)
            | Self::TimezoneOffsetMinutes(_)
            | Self::RawDataFingerprint(_)
            | Self::ReportedHassh(_) => None,
            Self::PairedEnumeration(r) => Some(r.source_label_field.as_str()),
            Self::PairedIntegerEnumeration(r) => Some(r.source_label_field.as_str()),
            Self::DnsResponseCode(r) => Some(r.source_label_field.as_str()),
            Self::PairedTimestampMillis(r) => Some(r.source_datetime_field.as_str()),
        })
    }
    pub fn target_path(&self) -> &str {
        match self {
            Self::IdentityBoolean(r) => &r.target_path,
            Self::IdentityString(r) | Self::LowercaseString(r) => &r.target_path,
            Self::SingletonString(r) => &r.target_path,
            Self::SingletonUidPair(r) => &r.target_path,
            Self::ObjectUidPair(r) => &r.target_path,
            Self::ObjectString(r) => &r.target_path,
            Self::ObjectText(r) => &r.target_path,
            Self::ObjectPairedTimestampMillis(r) => &r.target_path,
            Self::ObjectPreservedTimestampPair(r) => &r.target_path,
            Self::ObjectBoolean(r) => &r.target_path,
            Self::ObjectSignedIntegerOrDecimal(r) => &r.target_path,
            Self::IdentityByteCount(r) => &r.target_path,
            Self::IdentityNonnegativeInteger(r) => &r.target_path,
            Self::GuardedSignedInteger(r) => &r.target_path,
            Self::SignedIntegerOrDecimal(r) => &r.target_path,
            Self::ObjectNonnegativeInteger(r) => &r.target_path,
            Self::ObjectGeographic(r) => &r.target_path,
            Self::SingletonGeographic(r) => &r.target_path,
            Self::SingletonNonnegativeInteger(r) => &r.target_path,
            Self::ObjectToJsonText(r) => &r.target_path,
            Self::PairedEnumeration(r) => &r.target_path,
            Self::PairedIntegerEnumeration(r) => &r.target_path,
            Self::DnsResponseCode(r) => &r.target_path,
            Self::ObjectPairedEnumeration(r) => &r.target_path,
            Self::PairedTimestampMillis(r) => &r.target_path,
            Self::DurationMillisToNanos(r) => &r.target_path,
            Self::TimezoneOffsetMinutes(r) => &r.target_path,
            Self::RawDataFingerprint(r) => &r.target_path,
            Self::ReportedHassh(r) => &r.target_path,
        }
    }
    /// Single native authority, absent for ECS-only or explicitly multi-owner rules.
    pub fn target_object(&self) -> Option<&str> {
        match self {
            Self::IdentityBoolean(r) => Some(&r.target_object),
            Self::IdentityString(r) | Self::LowercaseString(r) => r.target_object.as_deref(),
            Self::SingletonString(r) => Some(&r.target_object),
            Self::SingletonUidPair(r) => Some(&r.target_object),
            Self::ObjectUidPair(r) => Some(&r.target_object),
            Self::ObjectString(r) => Some(&r.target_object),
            Self::ObjectText(r) => Some(&r.target_object),
            Self::ObjectPairedTimestampMillis(r) => Some(&r.target_object),
            Self::ObjectPreservedTimestampPair(r) => Some(&r.target_object),
            Self::ObjectBoolean(r) => Some(&r.target_object),
            Self::ObjectSignedIntegerOrDecimal(r) => Some(&r.target_object),
            Self::IdentityByteCount(r) => Some(&r.target_object),
            Self::IdentityNonnegativeInteger(r) => Some(&r.target_object),
            Self::GuardedSignedInteger(r) => Some(&r.target_object),
            Self::SignedIntegerOrDecimal(r) => Some(&r.target_object),
            Self::ObjectNonnegativeInteger(r) => Some(&r.target_object),
            Self::ObjectGeographic(r) => Some(&r.target_object),
            Self::SingletonGeographic(r) => Some(&r.target_object),
            Self::SingletonNonnegativeInteger(r) => Some(&r.target_object),
            Self::ObjectToJsonText(r) => Some(&r.target_object),
            Self::PairedEnumeration(r) => Some(&r.target_object),
            Self::DnsResponseCode(r) => Some(&r.target_object),
            Self::PairedIntegerEnumeration(r) => r.target_object.as_deref(),
            Self::ObjectPairedEnumeration(r) => Some(&r.target_object),
            Self::PairedTimestampMillis(r) => r.target_object.as_deref(),
            Self::DurationMillisToNanos(r) => r.target_object.as_deref(),
            Self::TimezoneOffsetMinutes(_)
            | Self::RawDataFingerprint(_)
            | Self::ReportedHassh(_) => None,
        }
    }
    pub fn meaning(&self) -> &str {
        match self {
            Self::IdentityBoolean(r) => &r.meaning,
            Self::IdentityString(r) | Self::LowercaseString(r) => &r.meaning,
            Self::SingletonString(r) => &r.meaning,
            Self::SingletonUidPair(r) => &r.meaning,
            Self::ObjectUidPair(r) => &r.meaning,
            Self::ObjectString(r) => &r.meaning,
            Self::ObjectText(r) => &r.meaning,
            Self::ObjectPairedTimestampMillis(r) => &r.meaning,
            Self::ObjectPreservedTimestampPair(r) => &r.meaning,
            Self::ObjectBoolean(r) => &r.meaning,
            Self::ObjectSignedIntegerOrDecimal(r) => &r.meaning,
            Self::IdentityByteCount(r) => &r.meaning,
            Self::IdentityNonnegativeInteger(r) => &r.meaning,
            Self::GuardedSignedInteger(r) => &r.meaning,
            Self::SignedIntegerOrDecimal(r) => &r.meaning,
            Self::ObjectNonnegativeInteger(r) => &r.meaning,
            Self::ObjectGeographic(r) => &r.meaning,
            Self::SingletonGeographic(r) => &r.meaning,
            Self::SingletonNonnegativeInteger(r) => &r.meaning,
            Self::ObjectToJsonText(r) => &r.meaning,
            Self::PairedEnumeration(r) => &r.meaning,
            Self::PairedIntegerEnumeration(r) => &r.meaning,
            Self::DnsResponseCode(r) => &r.meaning,
            Self::ObjectPairedEnumeration(r) => &r.meaning,
            Self::PairedTimestampMillis(r) => &r.meaning,
            Self::DurationMillisToNanos(r) => &r.meaning,
            Self::TimezoneOffsetMinutes(r) => &r.meaning,
            Self::RawDataFingerprint(r) => &r.meaning,
            Self::ReportedHassh(r) => &r.meaning,
        }
    }
    pub fn operation(&self) -> Operation {
        match self {
            Self::IdentityBoolean(_) => Operation::IdentityBoolean,
            Self::IdentityString(_) => Operation::IdentityString,
            Self::LowercaseString(_) => Operation::LowercaseString,
            Self::SingletonString(_) => Operation::SingletonString,
            Self::SingletonUidPair(_) => Operation::SingletonUidPair,
            Self::ObjectUidPair(_) => Operation::ObjectUidPair,
            Self::ObjectString(_) => Operation::ObjectString,
            Self::ObjectText(_) => Operation::ObjectText,
            Self::ObjectPairedTimestampMillis(_) => Operation::ObjectPairedTimestampMillis,
            Self::ObjectPreservedTimestampPair(_) => Operation::ObjectPreservedTimestampPair,
            Self::ObjectBoolean(_) => Operation::ObjectBoolean,
            Self::ObjectSignedIntegerOrDecimal(_) => Operation::ObjectSignedIntegerOrDecimal,
            Self::IdentityByteCount(_) => Operation::IdentityByteCount,
            Self::IdentityNonnegativeInteger(_) => Operation::IdentityNonnegativeInteger,
            Self::GuardedSignedInteger(_) => Operation::GuardedSignedInteger,
            Self::SignedIntegerOrDecimal(_) => Operation::SignedIntegerOrDecimal,
            Self::ObjectNonnegativeInteger(_) => Operation::ObjectNonnegativeInteger,
            Self::ObjectGeographic(_) => Operation::ObjectGeographic,
            Self::SingletonGeographic(_) => Operation::SingletonGeographic,
            Self::SingletonNonnegativeInteger(_) => Operation::SingletonNonnegativeInteger,
            Self::ObjectToJsonText(_) => Operation::ObjectToJsonText,
            Self::PairedEnumeration(_) => Operation::PairedEnumeration,
            Self::PairedIntegerEnumeration(_) => Operation::PairedIntegerEnumeration,
            Self::DnsResponseCode(_) => Operation::DnsResponseCode,
            Self::ObjectPairedEnumeration(_) => Operation::ObjectPairedEnumeration,
            Self::PairedTimestampMillis(_) => Operation::PairedTimestampMillis,
            Self::DurationMillisToNanos(_) => Operation::DurationMillisToNanos,
            Self::TimezoneOffsetMinutes(_) => Operation::TimezoneOffsetMinutes,
            Self::RawDataFingerprint(_) => Operation::RawDataFingerprint,
            Self::ReportedHassh(_) => Operation::ReportedHassh,
        }
    }
    pub(crate) fn target_object_at(&self, path: &str) -> Option<&str> {
        match self {
            Self::PairedEnumeration(rule) => Some(rule.target_owner(path)),
            _ => self.target_object(),
        }
    }
    /// Types are fixed by the operation and verified against the current owner.
    /// Every output write, including references whose authority is native schema.
    /// Value-target metadata remains separate from reference construction.
    pub(crate) fn written_paths(&self) -> impl Iterator<Item = &str> {
        self.targets().map(|(path, _)| path).chain(match self {
            Self::ObjectPairedEnumeration(r) => r
                .constructed_anchor_reference
                .as_ref()
                .map(|reference| reference.source.as_str()),
            _ => None,
        })
    }
    pub fn targets(&self) -> impl Iterator<Item = (&str, &str)> {
        let (kind, label, code) = match self {
            Self::ObjectGeographic(r) => (
                "geo_point",
                Some((r.target_latitude_path.as_str(), "keyword")),
                Some((r.target_longitude_path.as_str(), "keyword")),
            ),
            Self::SingletonGeographic(r) => (
                "geo_point",
                Some((r.target_latitude_path.as_str(), "keyword")),
                Some((r.target_longitude_path.as_str(), "keyword")),
            ),
            Self::IdentityBoolean(_) => ("boolean", None, None),
            Self::IdentityString(r) | Self::LowercaseString(r) => {
                (r.target_kind.as_str(), None, None)
            }
            Self::SingletonString(_) => ("keyword", None, None),
            Self::SingletonUidPair(r) => (
                "keyword",
                None,
                Some((r.target_numeric_path.as_str(), "long")),
            ),
            Self::ObjectUidPair(r) => (
                "keyword",
                None,
                Some((r.target_numeric_path.as_str(), "long")),
            ),
            Self::ObjectString(_) => ("keyword", None, None),
            Self::ObjectText(r) => (r.target_kind.as_str(), None, None),
            Self::ObjectPairedTimestampMillis(_) => ("date", None, None),
            Self::ObjectPreservedTimestampPair(r) => (
                "long",
                Some((r.target_datetime_path.as_str(), "keyword")),
                None,
            ),
            Self::ObjectBoolean(_) => ("boolean", None, None),
            Self::ObjectSignedIntegerOrDecimal(r) => (
                "long",
                Some((r.target_decimal_path.as_str(), "keyword")),
                None,
            ),
            Self::SignedIntegerOrDecimal(r) => (
                "long",
                Some((r.target_decimal_path.as_str(), "keyword")),
                None,
            ),
            Self::IdentityByteCount(_)
            | Self::IdentityNonnegativeInteger(_)
            | Self::GuardedSignedInteger(_)
            | Self::SingletonNonnegativeInteger(_)
            | Self::ObjectNonnegativeInteger(_)
            | Self::DurationMillisToNanos(_) => ("long", None, None),
            Self::PairedTimestampMillis(_) => ("date", None, None),
            Self::TimezoneOffsetMinutes(_) | Self::RawDataFingerprint(_) => ("keyword", None, None),
            Self::ReportedHassh(_) => ("wildcard", None, None),
            Self::ObjectToJsonText(_) => ("match_only_text", None, None),
            Self::ObjectPairedEnumeration(r) => (
                "keyword",
                Some((r.target_label_path.as_str(), "keyword")),
                Some((r.target_unmapped_path.as_str(), "long")),
            ),
            Self::DnsResponseCode(r) => (
                "keyword",
                Some((r.target_label_path.as_str(), "keyword")),
                Some((r.target_unmapped_path.as_str(), "long")),
            ),
            Self::PairedIntegerEnumeration(r) => (
                "long",
                Some((r.target_label_path.as_str(), "keyword")),
                r.fallback
                    .as_ref()
                    .map(|fallback| (fallback.target_path.as_str(), "long")),
            ),
            Self::PairedEnumeration(r) => (
                "keyword",
                Some((r.target_label_path.as_str(), r.label_kind())),
                Some((r.target_unmapped_path.as_str(), "long")),
            ),
        };
        std::iter::once((self.target_path(), kind))
            .chain(label)
            .chain(code)
            .chain(match self {
                Self::DnsResponseCode(r) => Some((r.target_group_path.as_str(), "keyword")),
                _ => None,
            })
            .chain(match self {
                Self::ReportedHassh(r) => Some((r.fingerprint.target_path.as_str(), "keyword")),
                _ => None,
            })
            .chain(match self {
                Self::PairedEnumeration(r) => r
                    .native_detail
                    .as_ref()
                    .map(|v| (v.target_path.as_str(), "keyword")),
                _ => None,
            })
            .chain(
                match self {
                    Self::RawDataFingerprint(r) => Some(r.components()),
                    Self::ReportedHassh(r) => Some(r.fingerprint.components()),
                    _ => None,
                }
                .into_iter()
                .flatten()
                .flat_map(|(_, _, c)| c.targets()),
            )
    }
}
pub(super) fn name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
impl Spec {
    pub(super) fn check(&self) -> Result<(), Error> {
        if self.format_version != 1
            || self.id.is_empty()
            || self.id.len() > 256
            || self.id.chars().any(char::is_control)
            || super::OcsfRelease::parse(&self.source.version).is_err()
            // Canonical reference keys may be namespaced (e.g. win/...); they
            // are looked up in the pinned map, never resolved as file paths.
            || self.source.class.len() > 256
            || self.source.class.split('/').count() > 2
            || !self.source.class.split('/').all(name)
            || (self.rules.is_empty() && self.record_groups.is_empty() && self.reference_value_groups.is_empty() && self.anchored_record_groups.is_empty() && self.source_owned_groups.is_empty() && self.fresh_records.is_none() && self.connection_records.is_none() && self.peer_records.is_none() && self.cloud_origin.is_none())
            || self.rules.len().saturating_add(self.record_groups.len()).saturating_add(self.reference_value_groups.len()).saturating_add(self.anchored_record_groups.len()).saturating_add(self.source_owned_groups.len()).saturating_add(usize::from(self.fresh_records.is_some())).saturating_add(usize::from(self.connection_records.is_some())).saturating_add(usize::from(self.peer_records.is_some())).saturating_add(usize::from(self.cloud_origin.is_some())) > 64
            || self.routes.is_empty()
            || self.routes.len() > 64
        {
            return Err(invalid("unsupported conversion declaration or bounds"));
        }
        let mut fields = Vec::<String>::new();
        let mut associations = BTreeSet::new();
        let mut targets = Vec::<&str>::new();
        let mut writers = Vec::<(&str, &Rule)>::new();
        let mut activities = BTreeSet::new();
        for rule in &self.rules {
            if let Rule::IdentityNonnegativeInteger(r) = rule
                && (r.source_array && r.enum_codes.is_empty()
                    || r.enum_codes.len() > 256
                    || r.enum_codes.first().is_some_and(|code| *code < 0)
                    || r.enum_codes.windows(2).any(|pair| pair[0] >= pair[1]))
            {
                return Err(invalid(
                    "reported codes require a bounded, ordered set of nonnegative codes",
                ));
            }
            if let Rule::IdentityString(r) | Rule::LowercaseString(r) = rule
                && r.source_array
                && (r.verify_guarded_target || matches!(rule, Rule::LowercaseString(_)))
            {
                return Err(invalid("ordered text requires unconditional exact copying"));
            }
            if let Rule::GuardedSignedInteger(r) = rule {
                super::guarded_integer::check_declaration(r)?;
            }
            if let Rule::SignedIntegerOrDecimal(r) = rule
                && !(1..=32_766).contains(&r.max_decimal_bytes)
            {
                return Err(invalid(
                    "integer decimal fallback requires a byte limit from 1 to 32766",
                ));
            }
            if let Rule::RawDataFingerprint(r) = rule {
                r.check()?;
            }
            if let Rule::ReportedHassh(r) = rule {
                r.check()?;
            }
            if rule
                .target_object()
                .is_some_and(|id| id.is_empty() || id.len() > 512)
                || rule.meaning().trim().is_empty()
                || rule.meaning().len() > 4096
            {
                return Err(invalid("invalid conversion owner or meaning"));
            }
            let sources = if let Rule::ObjectNonnegativeInteger(r) = rule {
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || (r.preserve_unmatched_targets && r.reference_witnesses.is_empty())
                    || r.reference_witnesses.len() > 32
                    || (!r.reference_witnesses.is_empty() && r.reference_route.is_some())
                    || r.forbidden_target_fields.len() > 16
                    || r.forbidden_target_fields.iter().any(|s| !name(s))
                    || r.forbidden_target_fields
                        .iter()
                        .collect::<BTreeSet<_>>()
                        .len()
                        != r.forbidden_target_fields.len()
                    || r.target_path
                        .rsplit('.')
                        .next()
                        .is_some_and(|leaf| r.forbidden_target_fields.iter().any(|s| s == leaf))
                {
                    return Err(invalid("invalid object integer declaration"));
                }
                vec![r.source_path()]
            } else if let Rule::ObjectBoolean(r) = rule {
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() != 1
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || r.reference_route.owner_field.is_none()
                {
                    return Err(invalid("invalid referenced object boolean declaration"));
                }
                vec![r.source_path()]
            } else if let Rule::ObjectSignedIntegerOrDecimal(r) = rule {
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || r.reference_route.owner_field.is_none()
                    || !(1..=32_766).contains(&r.max_decimal_bytes)
                {
                    return Err(invalid(
                        "invalid referenced object integer fallback declaration",
                    ));
                }
                vec![r.source_path()]
            } else if let Rule::SingletonGeographic(r) = rule {
                if r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                {
                    return Err(invalid("invalid singleton geographic declaration"));
                }
                ["coordinates", "lat", "long"]
                    .into_iter()
                    .map(|member| r.source_path(member))
                    .collect()
            } else if let Rule::ObjectGeographic(r) = rule {
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || r.witnesses.is_empty()
                    || r.witnesses.len() > 32
                {
                    return Err(invalid("invalid geographic object declaration"));
                }
                ["coordinates", "lat", "long"]
                    .into_iter()
                    .map(|member| r.source_path(member))
                    .collect()
            } else if let Rule::ObjectText(r) = rule {
                if !r.source_encoding.valid()
                    || !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || r.target_validation.is_all_contexts()
                {
                    return Err(invalid("invalid object text declaration"));
                }
                vec![r.source_path()]
            } else if let Rule::ObjectString(r) = rule {
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || r.reference_witnesses.is_empty()
                    || r.reference_witnesses.len() > 32
                {
                    return Err(invalid("invalid referenced object string declaration"));
                }
                vec![r.source_path()]
            } else if let Rule::ObjectPairedEnumeration(r) = rule {
                let mut ids = BTreeSet::new();
                let mut values = BTreeSet::new();
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_id_field)
                    || !name(&r.source_label_field)
                    || r.source_id_field == r.source_label_field
                    || (r.allow_label_without_id
                        && r.label_policy != EnumerationLabelPolicy::PreserveReported)
                    || (r.constructed_anchor_reference.is_some() && r.reference_route.is_none())
                    || r.target_validation.is_all_contexts()
                    || r.known_values.is_empty()
                    || r.known_values.len() > 256
                    || r.known_values.iter().any(|v| {
                        v.source_id == 99
                            || !ids.insert(v.source_id)
                            || v.target_value.trim().is_empty()
                            || v.target_value.len() > 256
                            || v.target_value.chars().any(char::is_control)
                            || !values.insert(&v.target_value)
                    })
                {
                    return Err(invalid("invalid associated enumeration declaration"));
                }
                vec![
                    r.source_path(&r.source_id_field),
                    r.source_path(&r.source_label_field),
                ]
            } else if let Rule::ObjectPairedTimestampMillis(r) = rule {
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || (r.target_wrapper_per_source && r.reference_route.is_some())
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || !name(&r.source_datetime_field)
                    || r.source_value_field == r.source_datetime_field
                {
                    return Err(invalid("invalid associated timestamp declaration"));
                }
                vec![
                    r.source_path(&r.source_value_field),
                    r.source_path(&r.source_datetime_field),
                ]
            } else if let Rule::ObjectPreservedTimestampPair(r) = rule {
                let direct = !r.witnesses.is_empty() || !r.reference_witnesses.is_empty();
                if direct == r.reference_route.is_some()
                    || !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || !name(&r.source_datetime_field)
                    || r.source_value_field == r.source_datetime_field
                {
                    return Err(invalid("invalid associated timestamp declaration"));
                }
                vec![
                    r.source_path(&r.source_value_field),
                    r.source_path(&r.source_datetime_field),
                ]
            } else if let Rule::ObjectUidPair(r) = rule {
                if !name(&r.association_id)
                    || !associations.insert(&r.association_id)
                    || r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                {
                    return Err(invalid("invalid object UID pair declaration"));
                }
                vec![r.source_path("uid"), r.source_path("uid_numeric")]
            } else if let Rule::SingletonUidPair(r) = rule {
                if r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                {
                    return Err(invalid("invalid scalar UID pair declaration"));
                }
                vec![r.source_path("uid"), r.source_path("uid_numeric")]
            } else if let Rule::SingletonString(r) = rule {
                if r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                    || !name(&r.owner_witness.source_field)
                    || !name(&r.owner_witness.target_field)
                    || r.owner_witness.source_field == r.source_value_field
                    || r.target_path.rsplit('.').next()
                        == Some(r.owner_witness.target_field.as_str())
                {
                    return Err(invalid("invalid singleton string declaration"));
                }
                vec![r.source_path()]
            } else if let Rule::SingletonNonnegativeInteger(r) = rule {
                if r.source_descend.len() > 31
                    || !r.object_path().all(name)
                    || !name(&r.source_object)
                    || !name(&r.source_value_field)
                {
                    return Err(invalid("invalid singleton integer declaration"));
                }
                vec![r.source_path()]
            } else {
                if rule.source_fields().any(|source| !name(source)) {
                    return Err(invalid("invalid conversion source field"));
                }
                rule.source_fields().map(str::to_owned).collect()
            };
            for source in sources {
                if fields.iter().any(|prior| {
                    prior == &source
                        || prior
                            .strip_prefix(&source)
                            .is_some_and(|s| s.starts_with('.'))
                        || source
                            .strip_prefix(prior)
                            .is_some_and(|s| s.starts_with('.'))
                }) {
                    return Err(invalid("duplicate or overlapping conversion source field"));
                }
                fields.push(source);
            }
            for target in rule.written_paths() {
                if target.len() > 1024
                    || target.split('.').count() > 32
                    || !(target.split('.').all(name)
                        || target == "@timestamp" && matches!(rule, Rule::PairedTimestampMillis(_)))
                    || writers.iter().any(|(p, prior)| {
                        (*p == target && !super::reference_text::separate_routes(prior, rule))
                            || p.strip_prefix(target).is_some_and(|s| s.starts_with('.'))
                            || target.strip_prefix(*p).is_some_and(|s| s.starts_with('.'))
                    })
                {
                    return Err(invalid(
                        "invalid, duplicate or overlapping conversion target",
                    ));
                }
                targets.push(target);
                writers.push((target, rule));
            }
            if let Rule::DnsResponseCode(r) = rule {
                super::dns_response::check(r)?;
            }
            if let Rule::PairedIntegerEnumeration(r) = rule {
                super::enumeration::check_integer_codes(r)?;
            }
            if let Rule::PairedEnumeration(r) = rule {
                let mut ids = BTreeSet::new();
                let mut values = BTreeSet::new();
                if r.known_branches().any(|(_, values)| values.is_empty())
                    || r.values().count() > 256
                    || r.values().any(|v| {
                        v.source_id == 99
                            || !ids.insert(v.source_id)
                            || !name(&v.target_value)
                            || !values.insert(&v.target_value)
                    })
                {
                    return Err(invalid("invalid, duplicate or unbounded enumeration table"));
                }
            }
        }
        let mut groups = BTreeSet::new();
        for group in &self.record_groups {
            group.check()?;
            if !groups.insert(&group.id) {
                return Err(invalid("duplicate source-owned group identity"));
            }
            for source in group.source_paths() {
                if fields
                    .iter()
                    .any(|prior| super::record_groups::overlaps(prior, &source))
                {
                    return Err(invalid("source-owned group overlaps another source writer"));
                }
                fields.push(source);
            }
            for target in group.owned_paths() {
                if targets
                    .iter()
                    .any(|prior| super::record_groups::overlaps(prior, target))
                {
                    return Err(invalid("source-owned group overlaps another target writer"));
                }
                targets.push(target);
            }
        }
        let mut linked_remaining = super::anchored_records::MAX_LINKED_DECLARATIONS;
        for group in &self.anchored_record_groups {
            group.check()?;
            linked_remaining = linked_remaining
                .checked_sub(group.linked_declaration_count())
                .ok_or_else(|| invalid("conversion link declaration limit exceeds sixteen"))?;
            if !groups.insert(&group.id) {
                return Err(invalid("duplicate anchored record group"));
            }
            for source in group.source_paths() {
                if fields
                    .iter()
                    .any(|p| super::record_groups::overlaps(p, &source))
                {
                    return Err(invalid(
                        "anchored collection overlaps another source writer",
                    ));
                }
                fields.push(source);
            }
        }
        for group in &self.source_owned_groups {
            group.check()?;
            if !groups.insert(&group.id) {
                return Err(invalid("duplicate source-owned group"));
            }
            for source in group.source_paths() {
                if fields
                    .iter()
                    .any(|field| super::record_groups::overlaps(field, &source))
                {
                    return Err(invalid("overlapping source-owned collection"));
                }
                fields.push(source);
            }
            for owner in &group.owners {
                if !associations.insert(&owner.association_id) {
                    return Err(invalid("duplicate source-owned association ID"));
                }
            }
        }
        let mut fresh_targets = Vec::new();
        if let Some(group) = &self.fresh_records {
            let links = group.check()?;
            if links > linked_remaining {
                return Err(invalid("conversion link declaration limit exceeds sixteen"));
            }
            linked_remaining -= links;
            if !groups.insert(&group.id) {
                return Err(invalid("duplicate fresh record group"));
            }
            if let Some(id) = group.association_id()
                && !associations.insert(id)
            {
                return Err(invalid("duplicate fresh-record association ID"));
            }
            let (sources, owned) = group.paths()?;
            for source in sources {
                if fields
                    .iter()
                    .any(|p| super::record_groups::overlaps(p, &source))
                {
                    return Err(invalid("fresh root overlaps another source writer"));
                }
                fields.push(source);
            }
            fresh_targets = owned;
        }
        if let Some(group) = &self.connection_records {
            if group.check()? > linked_remaining {
                return Err(invalid("conversion link declaration limit exceeds sixteen"));
            }
            group.check_routes(&self.source.class, &self.routes)?;
            if !groups.insert(&group.id) {
                return Err(invalid("duplicate connection record group"));
            }
            let scope = group.scope()?;
            let source = if scope.is_evidence() {
                "query_evidence"
            } else {
                scope.source
            };
            if fields
                .iter()
                .any(|p| super::record_groups::overlaps(p, source))
            {
                return Err(invalid("connection root overlaps another source writer"));
            }
            fields.push(source.into());
            fresh_targets.extend(group.owned_paths()?);
        }
        if let Some(group) = &self.peer_records {
            group.check()?;
            if !groups.insert(&group.id) {
                return Err(invalid("duplicate peer group"));
            }
            if let Some(id) = group.association_id()
                && (self
                    .rules
                    .iter()
                    .filter_map(Rule::association_id)
                    .any(|other| other == id)
                    || self
                        .source_owned_groups
                        .iter()
                        .flat_map(|g| &g.owners)
                        .any(|owner| owner.association_id == id))
            {
                return Err(invalid("peer association identity overlaps another group"));
            }
            for field in &group.fields {
                if fields
                    .iter()
                    .any(|prior| super::record_groups::overlaps(prior, field))
                {
                    return Err(invalid("peer source overlaps another writer"));
                }
                fields.push(field.clone());
            }
        }
        if let Some(group) = &self.cloud_origin {
            group.check()?;
            if !groups.insert(&group.id)
                || fields
                    .iter()
                    .any(|path| super::record_groups::overlaps(path, super::cloud_origin::ROOT))
            {
                return Err(invalid("cloud origin overlaps another source writer"));
            }
            fields.push(super::cloud_origin::ROOT.into());
            fresh_targets.push(super::cloud_origin::ROOT.into());
        }
        let value_targets: Vec<String> = self
            .reference_value_groups
            .iter()
            .flat_map(|g| g.owned_paths())
            .chain(
                self.anchored_record_groups
                    .iter()
                    .flat_map(|g| g.owned_paths()),
            )
            .chain(
                self.source_owned_groups
                    .iter()
                    .flat_map(|g| g.owned_paths()),
            )
            .chain(self.peer_records.iter().flat_map(|g| g.owned_paths()))
            .collect();
        for group in &self.reference_value_groups {
            group.check()?;
            if !groups.insert(&group.id) {
                return Err(invalid("duplicate conversion group identity"));
            }
            for source in group.source_paths() {
                if fields
                    .iter()
                    .any(|p| super::record_groups::overlaps(p, &source))
                {
                    return Err(invalid("reference value source overlaps another writer"));
                }
                fields.push(source);
            }
        }
        for target in value_targets.iter().chain(&fresh_targets) {
            if targets
                .iter()
                .any(|p| super::record_groups::overlaps(p, target))
            {
                return Err(invalid("reference value target overlaps another writer"));
            }
            targets.push(target);
        }
        for group in &self.reference_value_groups {
            let mut protected = vec![format!(
                "{}.{}",
                group.anchor, group.identity_link.reference
            )];
            if let Some(field) = &group.identity_link.field {
                protected.push(format!("{}.{}", group.identity_link.owner, field));
            }
            if let Some((field, _)) = &group.identity_link.scope {
                protected.push(format!("{}.{}", group.identity_link.owner, field));
            }
            if protected
                .iter()
                .any(|p| targets.iter().any(|t| super::record_groups::overlaps(p, t)))
            {
                return Err(invalid(
                    "reference value identity must remain independent of every writer",
                ));
            }
        }
        for route in &self.routes {
            if route.source_activities.is_empty()
                || route.source_activities.len() > 256
                || route
                    .source_activities
                    .iter()
                    .any(|id| !activities.insert(*id))
            {
                return Err(invalid("empty or duplicate activity route"));
            }
            if route.source_identities.len() > 16 {
                return Err(invalid("at most 16 source/context identities per route"));
            }
            let mut identity_owners = BTreeSet::new();
            for identity in &route.source_identities {
                identity.check()?;
                for witness in &identity.witnesses {
                    let protected = format!("{}.{}", identity.target_owner, witness.target_field);
                    if value_targets
                        .iter()
                        .any(|t| super::record_groups::overlaps(t, &protected))
                    {
                        return Err(invalid(
                            "reference value group overlaps route identity evidence",
                        ));
                    }
                }
                if !identity_owners.insert((&identity.source_path, &identity.target_owner)) {
                    return Err(invalid("duplicate source/context identity owner pair"));
                }
            }
            if route.context.len() > 16 {
                return Err(invalid("at most 16 context predicates per route"));
            }
            let mut guarded = BTreeSet::new();
            for guard in &route.context {
                let path = guard.path();
                if path == "event.action"
                    && route
                        .context_action
                        .as_ref()
                        .is_some_and(|action| !guard.accepts(action))
                {
                    return Err(invalid("context predicate contradicts the state action"));
                }
                if path.len() > 1024
                    || path.split('.').count() > 32
                    || !path.split('.').all(name)
                    || !guarded.insert(path)
                {
                    return Err(invalid("invalid or duplicate context path"));
                }
                let verify_existing = self.rules.iter().any(|rule| {
                    matches!(rule,
                        Rule::IdentityString(r) | Rule::LowercaseString(r)
                        if r.verify_guarded_target && r.target_path == path)
                });
                // Guards are evaluated on the original context before any rule runs.
                // Both scalar guard predicates still require an independently present
                // value; the explicit mode only verifies equality to transformed source.
                // Ancestor/descendant overlap and all other ownership remain refused.
                let preserves_http_method = self.source.class == "http_activity"
                    && path == "http.request.method"
                    && matches!(&route.target, Selection::Event { definition, .. } if definition == "events/network/http")
                    && matches!(guard, ContextGuard::TextEquals { .. })
                    && self
                        .fresh_records
                        .as_ref()
                        .map(|group| group.reported_http_request())
                        .transpose()?
                        .flatten()
                        == Some(
                            super::fresh_records::reported_proxy_http_request::Placement::Event,
                        );
                if targets.iter().any(|target| {
                    (*target == path
                        || target
                            .strip_prefix(path)
                            .is_some_and(|s| s.starts_with('.'))
                        || path
                            .strip_prefix(*target)
                            .is_some_and(|s| s.starts_with('.')))
                        && !(*target == path && verify_existing
                            || *target == "http" && preserves_http_method)
                }) {
                    return Err(invalid("guarded fields must come from independent context"));
                }
                if let ContextGuard::TextEquals { value, .. } = guard
                    && (value.trim().is_empty()
                        || value.len() > 512
                        || value.chars().any(char::is_control))
                {
                    return Err(invalid("invalid exact context value"));
                }
            }
            match (&route.target, &route.context_action) {
                (Selection::State { .. }, Some(action)) if name(action) => {
                    if targets.iter().any(|path| {
                        *path == "event.action"
                            || path.starts_with("event.action.")
                            || "event.action"
                                .strip_prefix(*path)
                                .is_some_and(|s| s.starts_with('.'))
                    }) {
                        return Err(invalid("state action must come from independent context"));
                    }
                }
                (Selection::Event { .. } | Selection::Record { .. }, None) => {}
                _ => {
                    return Err(invalid(
                        "only state routes require an explicit context action",
                    ));
                }
            }
            match &route.target {
                Selection::Event { .. } | Selection::State { .. }
                    if route
                        .source_activities
                        .iter()
                        .all(|id| !matches!(id, 0 | 99)) => {}
                Selection::Record { .. }
                    if route
                        .source_activities
                        .iter()
                        .all(|id| matches!(id, 0 | 99)) => {}
                _ => {
                    return Err(invalid(
                        "Unknown/Other require an unclassified record; known activities require an event or explicit state",
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod guarded_target_tests;

#[cfg(test)]
mod linked_budget_tests;
