//! Compiled, source-bound field-family projections. Caller context is independent
//! input, not facts derived by this projection. Full OCSF admission is not claimed.
pub(crate) mod cloud_origin;

pub(crate) mod dhcp_relay_correspondences;
pub(crate) mod finding_anomaly_analysis_correspondences;
pub(crate) mod finding_anomaly_analysis_transaction;
mod finding_anomaly_pattern_projection;
mod finding_attack_graph_projection;
mod finding_attack_graph_records;
pub(crate) mod finding_attack_graph_registry;
mod finding_attack_graph_topology;
mod finding_reported_product;
mod finding_reported_product_projection;
pub(crate) mod fresh_records;
mod iam_accessor_projection;
mod iam_analysis_identity;
mod iam_capability_identity;
mod iam_capability_privileges;
mod iam_privilege_anchor;
mod iam_privilege_event;
mod iam_privilege_transaction;
mod iam_privilege_values;
mod patch_state_device_os;
mod patch_state_device_os_write;
mod peer_records;
mod reported_analytic_sensor_anchor;
mod reported_analytic_sensor_transaction;
mod reported_cis_benchmark_transaction;
pub(crate) mod reported_dhcp_relay_transaction;
mod reported_interface_port_projection;
pub(crate) mod reported_proxy_constructor;
pub(crate) mod reported_tunnel_interface_ports;
mod reported_windows_service_transaction;
pub(crate) mod tunnel_interface_port_correspondences;
pub use cloud_origin::{CloudOriginGroup, CloudOriginResult};
pub use fresh_records::{FreshRecordGroup, FreshRecordGroupResult};
pub use peer_records::{PeerRecordGroup, PeerRecordResult};
mod source_owned;
mod source_owned_groups;
pub use source_owned::{SourceAdvisory, SourceOwnedRecordPlan, SourceOwnedRecordResult};
pub use source_owned_groups::{
    OwnerIdentityProof, SourceOwnedGroup, SourceOwnedGroupPlan, SourceOwnedGroupResult,
    SourceOwnedOwner, SourceOwnedOwnerResult, SourceOwnedParent, SourceOwnedRoot,
    SourceOwnedRootResult,
};
mod associations;
pub use associations::{
    AssociationDeclaration, AssociationVerification, ObjectAssociationPlan, OccurrencePair,
    ParentReferenceOrder, ParentReferenceVerification, ReferenceTarget, ReferenceVerification,
    ReferenceWitness, SourceFieldPresenceVerification, TargetParentReference,
    TargetScopeVerification, TargetTextScope, TextWitness,
};
mod occurrences;
pub use occurrences::{SourceObjectOccurrence, SourceObjectSelection, SourceObjectSelector};

#[cfg(test)]
mod batch_tests;
mod context_identity;
mod contract;
#[cfg(test)]
mod whois_class_routes;
pub use context_identity::{
    ContextIdentity, IdentityComparison, IdentityFailure, IdentityReason, IdentityVerification,
    IdentityWitness,
};
mod anchored_records;
mod dns_response;
mod enumeration;
mod fingerprint;
mod guarded_integer;
mod object_boolean;
mod object_enumeration;
mod object_geographic;
mod object_integer;
mod object_integer_fallback;
mod object_string;
mod object_text;
mod reported_hassh_rule;
pub(crate) use anchored_records::process_ancestry_projection;
pub(crate) use anchored_records::process_container_projection;
pub(crate) use anchored_records::process_environment_projection;
pub use anchored_records::{
    AnchoredChildCollection, AnchoredIntegerDecimal, AnchoredLinkedBoolean, AnchoredLinkedConstant,
    AnchoredLinkedDatePair, AnchoredLinkedEnumeration, AnchoredLinkedGeographic,
    AnchoredLinkedIdentity, AnchoredLinkedInteger, AnchoredLinkedRecord, AnchoredRecordContext,
    AnchoredRecordGroup, AnchoredRecordInteger, AnchoredRecordReference, AnchoredRecordResult,
    AnchoredRecordSingleton, AnchoredRecordUrl, AssociatedLinkedRecordPlan,
    AssociatedLinkedRecordResult, FreshLinkedRecordPlan, FreshLinkedRecordResult,
    FreshRecordPreconditions, IdentityRepresentation,
};
mod object_timestamp;
mod reference_text;
pub use reference_text::{
    ReferenceAnchor, ReferenceSourceIdentity, ReferenceTextIdentity, ReferenceTextRoute,
    ReferenceUidEncoding, ReferenceUidNumeric,
};
mod preparation;
mod release;
pub use release::OcsfRelease;
mod reference_value_groups;
pub use reference_value_groups::{
    ReferenceValueEffect, ReferenceValueFieldResult, ReferenceValueGroup,
    ReferenceValueGroupResult, ReferenceValueIdentity, ReferenceValueMember, ReferenceValuePool,
    ReferenceValuePoolKind, ReferenceValueRoleResult, ValueEncoding, ValueMembership,
};
mod record_groups;
pub use record_groups::{
    CreatedParent, CreatedRecord, RecordField, RecordFieldResult, RecordGroup, RecordGroupResult,
    RecordParent, RecordPartition, RecordSingleton, RecordTargetResult, RecordTimestamp,
};
mod projection;
use preparation::{Preparation, decode_spec};
mod lowercase_text;
mod object_uid_pair;
mod singleton_geographic;
mod singleton_integer;
mod singleton_presence;
mod singleton_string;
mod source_agreement;
mod source_presence;
pub(crate) mod startup_item_projection;
pub use source_agreement::SourceTextAgreement;
mod source_text;
mod temporal;
pub(crate) mod temporal_values;
mod timezone;
mod uid_pair;
pub use object_integer::{AssociationResult, OccurrenceResult};
pub(crate) mod registry;
use crate::{
    Error,
    catalogue::Catalogue,
    ecs::EcsReference,
    model::Definition,
    packages::{ObservationState, capture, retirement::observe},
    raw_document::{Kind, Limits, RawDocument},
    snapshot,
    validation::{ValidationPlan, ValidationReport},
};
pub use contract::{
    BooleanRule, ByteCountRule, ContextGuard, DnsResponseCodeRule, DurationRule, EnumDetail,
    EnumValue, EnumerationAuxiliaryFields, EnumerationLabelPolicy, EnumerationRule,
    FingerprintComponent, GuardedIntegerRule, IntegerEnumerationFallback, IntegerEnumerationRule,
    IntegerFallbackRule, IntegerRule, ObjectBooleanRule, ObjectEnumerationRule,
    ObjectGeographicRule, ObjectIntegerFallbackRule, ObjectIntegerRule, ObjectJsonRule,
    ObjectStringRule, ObjectTextRule, ObjectTextSourceEncoding, ObjectTextTargetKind,
    ObjectTimestampPairRule, ObjectTimestampRule, ObjectUidPairRule, Operation, OwnerTextWitness,
    RawFingerprintRule, Route, Rule, SingletonGeographicRule, SingletonIntegerRule,
    SingletonStringRule, SingletonUidPairRule, Source, StringRule, TargetValidation,
    TemporalCondition, TimestampRule, TimezoneRule,
};
pub use reported_hassh_rule::ReportedHasshRule;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
const SOURCE_SHA: &str = OcsfRelease::V1_9_0.nickel_sha256();
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
pub(crate) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Evaluate exactly the captured buffer. Callers provide an independently approved
/// pin for trusted standalone Nickel; no pathname is reopened during evaluation.
pub(crate) fn evaluate_verified(
    bytes: &[u8],
    expected_sha256: &str,
) -> Result<serde_json::Value, Error> {
    if hash(bytes) != expected_sha256 {
        return Err(invalid("captured Nickel differs from the pinned content"));
    }
    let source =
        std::str::from_utf8(bytes).map_err(|_| invalid("captured Nickel must be UTF-8"))?;
    crate::evaluate_expression(source)
}

/// Content identities, not signatures or producer attestations.
#[derive(Debug, Serialize)]
pub struct ProjectionIdentity {
    pub id: String,
    pub rule_sha256: String,
    pub catalogue_sha256: String,
    pub source: Source,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    Association,
    SourceHeader,
    SourceContextIdentity,
    ContextShape,
    ContextAction,
    ContextRequirement,
    SourceValue,
    TargetWithoutSource,
    TargetConflict,
    Representation,
    TargetInvalid,
    OutputLimit,
    SourceTimeConflict,
    SourceTimePrecision,
    SourceTimeOffset,
    SourceTimeRange,
    SourceTimeLeapSecond,
    DurationOverflow,
    SourceWindowOrder,
    SourceWindowDuration,
    SourceAggregationCountMissing,
    SourceAggregationCountInvalid,
    SourceNotAggregate,
    SourceAggregationTimeMissing,
    SourceAggregationTimeConflict,
}
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Absent,
    Copy,
    AlreadyPresent,
    Map,
    Project,
    /// A supplied ECS fact was retained, not inferred from the source status.
    ContextPreserved,
}
#[derive(Debug, Serialize)]
pub struct RuleResult<'a> {
    pub rule: &'a Rule,
    pub effect: Effect,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<TargetResult<'a>>,
}
#[derive(Debug, Serialize)]
pub struct TargetResult<'a> {
    pub target_path: &'a str,
    pub effect: Effect,
}
/// Keeps input values out of projection diagnostics. Native validation may report
/// document field paths; this is not a field-name redaction boundary.
#[derive(Debug, Serialize)]
pub struct ProjectionReport<'a> {
    pub identity: &'a ProjectionIdentity,
    pub source_sha256: String,
    pub context_sha256: String,
    pub candidate_sha256: Option<String>,
    pub route: Option<&'a Route>,
    pub refusal: Option<Refusal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_failure: Option<IdentityFailure<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub identity_verifications: Vec<IdentityVerification<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused_rule: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused_record_group: Option<&'a str>,
    /// Known source member responsible for a refusal; never an observed value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused_source_path: Option<&'a str>,
    /// Proposed effects until a validated candidate is returned.
    pub rules: Vec<RuleResult<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub object_associations: Vec<AssociationResult>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub object_occurrences: Vec<OccurrenceResult>,
    /// Nonblocking source discrepancies; no observed values are included.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_advisories: Vec<SourceAdvisory>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub record_groups: Vec<RecordGroupResult>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reference_value_groups: Vec<ReferenceValueGroupResult>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub anchored_record_groups: Vec<AnchoredRecordResult>,
    pub source_owned_groups: Vec<SourceOwnedGroupResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fresh_records: Option<FreshRecordGroupResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_records: Option<ConnectionRecordGroupResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_records: Option<PeerRecordResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloud_origin: Option<CloudOriginResult>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "connection_groups::serialize_error"
    )]
    pub connection_failure: Option<Error>,
    pub refused_source_owned_group: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused_anchored_record_group: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused_reference_value_group: Option<&'a str>,
    pub target_validation: Option<ValidationReport<'a>>,
    pub unconverted_source_attributes: Vec<String>,
    pub unrecognized_source_key_count: usize,
    /// False when source-header admission prevented attribution to this vocabulary.
    /// Zero counts then mean unavailable, not that every source field was converted.
    pub source_inventory_available: bool,
    /// Always false for this field-family plan, even when all selected facts pass.
    pub complete_source_conversion: bool,
}
/// Originals are borrowed intact. No candidate is exposed on any refusal.
pub struct Projection<'plan, 'data> {
    pub original: &'data [u8],
    pub context: &'data [u8],
    pub candidate: Option<String>,
    pub report: ProjectionReport<'plan>,
}
pub struct ConversionPlan {
    identity: ProjectionIdentity,
    category_uid: u64,
    routes: Vec<Route>,
    rules: Vec<Rule>,
    record_groups: Vec<RecordGroup>,
    reference_value_groups: Vec<ReferenceValueGroup>,
    anchored_record_groups: Vec<AnchoredRecordGroup>,
    source_owned_groups: Vec<SourceOwnedGroup>,
    fresh_records: Option<FreshRecordGroup>,
    connection_records: Option<ConnectionRecordGroup>,
    peer_records: Option<PeerRecordGroup>,
    prepared_peer_records: Option<Vec<peer_records::Prepared>>,
    prepared_cloud_origin: Option<cloud_origin::Prepared>,
    cloud_origin: Option<CloudOriginGroup>,
    prepared_connection_records: Option<connection_groups::Prepared>,
    prepared_fresh_records: Option<fresh_records::Prepared>,
    prepared_source_owned_groups: Vec<source_owned_groups::Prepared>,
    prepared_anchored_groups: Vec<anchored_records::Prepared>,
    prepared_value_groups: Vec<reference_value_groups::Prepared>,
    prepared_groups: Vec<record_groups::Prepared>,
    timestamps: Vec<Option<temporal::Prepared>>,
    enumerations: Vec<Option<enumeration::Prepared>>,
    object_enumerations: Vec<Option<object_enumeration::Prepared>>,
    singletons: Vec<Option<singleton_integer::Prepared>>,
    singleton_strings: Vec<Option<singleton_string::Prepared>>,
    uid_pairs: Vec<Option<uid_pair::Prepared>>,
    object_strings: Vec<Option<object_string::Prepared>>,
    object_texts: Vec<Option<object_text::Prepared>>,
    object_timestamps: Vec<Option<object_timestamp::Prepared>>,
    object_timestamp_pairs: Vec<Option<object_timestamp::PreservedPrepared>>,
    object_geographics: Vec<Option<object_geographic::Prepared>>,
    singleton_geographics: Vec<Option<singleton_geographic::Prepared>>,
    fingerprints: Vec<Option<fingerprint::Prepared>>,
    plans: Vec<ValidationPlan>,
    context_identities: Vec<Vec<context_identity::Plan>>,
    object_plans: Vec<Vec<Option<reference_text::ObjectPlan>>>,
    activity_routes: BTreeMap<u64, usize>,
    source_attributes: BTreeSet<String>,
    required_scalars: BTreeSet<String>,
    port_scalars: BTreeSet<String>,
    source_descriptions: BTreeMap<String, String>,
}
impl ConversionPlan {
    /// Load a stable ID from the bounded native Nickel correspondence registry.
    ///
    /// # Errors
    /// Refuses unknown/duplicate identities, unsafe paths, registry drift and all
    /// declaration failures documented by [`Self::compile`].
    pub fn load(catalogue: &Catalogue, id: &str) -> Result<Self, Error> {
        Self::load_for_release(catalogue, id, OcsfRelease::V1_9_0)
    }

    /// Load a registered declaration from the selected published source.
    ///
    /// # Errors
    /// Refuses registry or declaration drift and a source version or pin mismatch.
    pub fn load_for_release(
        catalogue: &Catalogue,
        id: &str,
        release: OcsfRelease,
    ) -> Result<Self, Error> {
        Self::load_many_for_release(catalogue, &[id], release)?
            .pop()
            .ok_or_else(|| invalid("missing conversion plan"))
    }

    /// Load one to four distinct registry IDs in input order with shared preparation.
    ///
    /// Each returned plan remains independent and reusable. All bindings and the
    /// final source snapshot must pass before any plan is returned. The caller
    /// owns the plans; the per-call limit does not bound concurrent calls or the
    /// total memory retained by the caller. Catalogue preparation is scoped to
    /// this call; the existing immutable ECS reference cache is shared.
    ///
    /// # Errors
    /// Refuses an empty batch, more than four IDs, duplicate IDs, and all failures
    /// documented by [`Self::load`]. An error never returns a partial batch.
    ///
    /// # Examples
    /// ```no_run
    /// # use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
    /// # fn prepare(catalogue: &Catalogue) -> Result<Vec<ConversionPlan>, Error> {
    /// ConversionPlan::load_many(catalogue, &[
    ///     "ocsf.network_activity.traffic",
    ///     "ocsf.network_activity.cumulative_traffic",
    ///     "ocsf.network_activity.proxy_traffic",
    /// ])
    /// # }
    /// ```
    pub fn load_many(catalogue: &Catalogue, ids: &[&str]) -> Result<Vec<Self>, Error> {
        registry::load_many(catalogue, ids)
    }

    /// Prepare a bounded batch from a single release-specific registry.
    ///
    /// # Errors
    /// Refuses the same failures as [`Self::load_many`] and a mismatched release.
    pub fn load_many_for_release(
        catalogue: &Catalogue,
        ids: &[&str],
        release: OcsfRelease,
    ) -> Result<Vec<Self>, Error> {
        registry::load_many_for_release(catalogue, ids, release)
    }

    /// Compile bounded standalone trusted Nickel and all native target routes.
    /// Imports are refused; event data never enters the Nickel interpreter.
    ///
    /// # Errors
    /// Refuses pin/type/coverage drift, unsupported declarations and unclassified
    /// routes that would invent known activities. The declaration selects the source release.
    pub fn compile(catalogue: &Catalogue, nickel: &[u8]) -> Result<Self, Error> {
        // Declaration refusals precede catalogue preparation, as in the single path.
        let spec = decode_spec(nickel)?;
        let root = catalogue.repository_root()?;
        let before = snapshot::capture(root)?;
        let fresh = Catalogue::load(root)?;
        Preparation::new(&fresh, &before, OcsfRelease::parse(&spec.source.version)?)
            .compile(nickel, spec)
    }
    pub fn identity(&self) -> &ProjectionIdentity {
        &self.identity
    }
    pub fn routes(&self) -> &[Route] {
        &self.routes
    }
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }
    pub fn anchored_record_groups(&self) -> &[AnchoredRecordGroup] {
        &self.anchored_record_groups
    }
    pub fn connection_records(&self) -> Option<&ConnectionRecordGroup> {
        self.connection_records.as_ref()
    }
    pub fn peer_records(&self) -> Option<&PeerRecordGroup> {
        self.peer_records.as_ref()
    }
    pub fn cloud_origin(&self) -> Option<&CloudOriginGroup> {
        self.cloud_origin.as_ref()
    }
    pub fn fresh_records(&self) -> Option<&FreshRecordGroup> {
        self.fresh_records.as_ref()
    }
    pub fn source_owned_groups(&self) -> &[SourceOwnedGroup] {
        &self.source_owned_groups
    }
    pub fn record_groups(&self) -> &[RecordGroup] {
        &self.record_groups
    }
    pub fn reference_value_groups(&self) -> &[ReferenceValueGroup] {
        &self.reference_value_groups
    }
    pub fn source_descriptions(&self) -> &BTreeMap<String, String> {
        &self.source_descriptions
    }

    /// Project this family into independently supplied normalized context, preserving
    /// absent/false and known/unmapped/label-only distinctions. Equal values are
    /// idempotent; differing
    /// or source-less managed targets refuse the whole candidate.
    ///
    /// # Errors
    /// Malformed/over-limit JSON is a technical input error with no payload echo.
    /// Schema/type/route refusals are explicit reports without a candidate.
    pub fn project<'p, 'd>(
        &'p self,
        source: &'d [u8],
        context: &'d [u8],
    ) -> Result<Projection<'p, 'd>, Error> {
        self.project_with_associations(source, context, &BTreeMap::new())
    }
    /// Project with exhaustive explicit object associations keyed by authored ID.
    /// Identity, witnesses and cross-rule parent coherence are checked against the
    /// original context before any candidate is published. No association is inferred.
    ///
    /// # Errors
    /// Malformed/over-limit JSON returns an error; ordinary admission failures
    /// return a refusal report with intact originals and no candidate.
    pub fn project_with_associations<'p, 'd>(
        &'p self,
        source: &'d [u8],
        context: &'d [u8],
        associations: &BTreeMap<String, AssociationDeclaration>,
    ) -> Result<Projection<'p, 'd>, Error> {
        self.project_with_evidence(source, context, associations, None)
    }
    /// Fresh allocations require caller-supplied hashes of the original inputs.
    /// Existing association declarations remain independent evidence for other rules.
    pub fn project_with_evidence<'p, 'd>(
        &'p self,
        source: &'d [u8],
        context: &'d [u8],
        associations: &BTreeMap<String, AssociationDeclaration>,
        fresh_preconditions: Option<&FreshRecordPreconditions>,
    ) -> Result<Projection<'p, 'd>, Error> {
        let input = RawDocument::parse(source)
            .map_err(|_| invalid("invalid or over-limit OCSF source JSON"))?;
        let base = RawDocument::parse(context)
            .map_err(|_| invalid("invalid or over-limit normalized context JSON"))?;
        let mut result = Projection {
            original: source,
            context,
            candidate: None,
            report: ProjectionReport {
                identity: &self.identity,
                source_sha256: hash(source),
                context_sha256: hash(context),
                candidate_sha256: None,
                route: None,
                refusal: None,
                identity_failure: None,
                identity_verifications: Vec::new(),
                refused_rule: None,
                refused_record_group: None,
                refused_source_path: None,
                rules: Vec::new(),
                object_associations: Vec::new(),
                object_occurrences: Vec::new(),
                source_advisories: Vec::new(),
                record_groups: Vec::new(),
                anchored_record_groups: Vec::new(),
                source_owned_groups: Vec::new(),
                fresh_records: None,
                connection_records: None,
                peer_records: None,
                cloud_origin: None,
                connection_failure: None,
                refused_source_owned_group: None,
                refused_anchored_record_group: None,
                reference_value_groups: Vec::new(),
                refused_reference_value_group: None,
                target_validation: None,
                unconverted_source_attributes: Vec::new(),
                unrecognized_source_key_count: 0,
                source_inventory_available: false,
                complete_source_conversion: false,
            },
        };
        let root = input.root();
        let class = root
            .get("class_uid")
            .and_then(|v| v.number())
            .and_then(|n| n.as_u64());
        let activity = root
            .get("activity_id")
            .and_then(|v| v.number())
            .and_then(|n| n.as_u64());
        let expected_type = class
            .and_then(|uid| uid.checked_mul(100))
            .zip(activity)
            .and_then(|(base, action)| base.checked_add(action));
        let type_valid = root.get("type_uid").is_none_or(|value| {
            expected_type.is_some() && value.number().and_then(|n| n.as_u64()) == expected_type
        });
        let category_valid = root
            .get("category_uid")
            .is_none_or(|value| value.number().and_then(|n| n.as_u64()) == Some(self.category_uid));
        let route = activity
            .and_then(|id| self.activity_routes.get(&id))
            .copied();
        if class != Some(self.identity.source.class_uid)
            || !release::accepts_metadata(root, &self.identity.source.version)
            || !type_valid
            || !category_valid
            || route.is_none()
        {
            result.report.refusal = Some(Refusal::SourceHeader);
            return Ok(result);
        }
        let index = route.ok_or_else(|| invalid("missing admitted route"))?;
        result.report.route = Some(&self.routes[index]);
        if let Some(members) = root.members() {
            for (key, _) in members {
                if !matches!(key, "class_uid" | "activity_id")
                    && !self.rules.iter().any(|r| {
                        !matches!(
                            r,
                            Rule::ObjectNonnegativeInteger(_)
                                | Rule::ObjectGeographic(_)
                                | Rule::SingletonGeographic(_)
                                | Rule::ObjectString(_)
                                | Rule::ObjectText(_)
                                | Rule::ObjectPairedTimestampMillis(_)
                                | Rule::ObjectPreservedTimestampPair(_)
                                | Rule::ObjectBoolean(_)
                                | Rule::ObjectSignedIntegerOrDecimal(_)
                                | Rule::SingletonNonnegativeInteger(_)
                                | Rule::SingletonString(_)
                                | Rule::SingletonUidPair(_)
                                | Rule::ObjectUidPair(_)
                                | Rule::ObjectPairedEnumeration(_)
                        ) && r.source_fields().any(|field| field == key)
                    })
                {
                    if let Some(name) = self.source_attributes.get(key) {
                        result
                            .report
                            .unconverted_source_attributes
                            .push(name.clone());
                    } else {
                        result.report.unrecognized_source_key_count += 1;
                    }
                }
            }
        }
        result.report.source_inventory_available = true;
        if (self.fresh_records.is_some() || self.connection_records.is_some())
            && fresh_preconditions.is_none_or(|p| {
                p.source_sha256 != result.report.source_sha256
                    || p.context_sha256 != result.report.context_sha256
            })
        {
            result.report.refusal = Some(Refusal::Association);
            return Ok(result);
        }
        if base.root().kind() != Kind::Object {
            result.report.refusal = Some(Refusal::ContextShape);
            return Ok(result);
        }
        if let Some(action) = &self.routes[index].context_action {
            let actual = observe(base.root(), &["event", "action"]);
            if actual.observation.state != ObservationState::Present
                || actual.node.and_then(|v| v.string()) != Some(action.as_str())
            {
                result.report.refusal = Some(Refusal::ContextAction);
                return Ok(result);
            }
        }
        for guard in &self.routes[index].context {
            let path: Vec<_> = guard.path().split('.').collect();
            let actual = observe(base.root(), &path);
            if actual.observation.state != ObservationState::Present
                || !actual
                    .node
                    .and_then(|node| node.string())
                    .is_some_and(|value| guard.accepts(value))
            {
                result.report.refusal = Some(Refusal::ContextRequirement);
                return Ok(result);
            }
        }
        for identity in &self.context_identities[index] {
            match identity.verify(&input, &base) {
                Ok(Some(verification)) => result.report.identity_verifications.push(verification),
                Ok(None) => {}
                Err(failure) => {
                    result.report.refusal = Some(Refusal::SourceContextIdentity);
                    result.report.identity_failure = Some(failure);
                    return Ok(result);
                }
            }
        }
        for (rule, prepared) in self.rules.iter().zip(&self.uid_pairs) {
            if matches!(rule, Rule::ObjectUidPair(_))
                && prepared
                    .as_ref()
                    .is_some_and(|p| p.validate_occurrences(input.root()).is_err())
            {
                result.report.refusal = Some(Refusal::SourceValue);
                return Ok(result);
            }
        }
        for (rule_index, prepared) in self.object_geographics.iter().enumerate() {
            if let Some(prepared) = prepared
                && let Err(field) = prepared.validate(&input)
            {
                result.report.refusal = Some(Refusal::SourceValue);
                result.report.refused_rule = Some(rule_index);
                result.report.refused_source_path = field;
                return Ok(result);
            }
        }
        for (index, prepared) in self.object_timestamps.iter().enumerate() {
            if let Some(prepared) = prepared
                && let Err(reason) = prepared.validate(input.root())
            {
                result.report.refusal = Some(reason);
                result.report.refused_rule = Some(index);
                return Ok(result);
            }
        }
        for prepared in self.object_texts.iter().flatten() {
            if prepared.validate(input.root()).is_err() {
                result.report.refusal = Some(Refusal::SourceValue);
                return Ok(result);
            }
        }
        for prepared in self.object_strings.iter().flatten() {
            if prepared.validate(input.root()).is_err() {
                result.report.refusal = Some(Refusal::SourceValue);
                return Ok(result);
            }
        }
        for plan in self.object_plans[index].iter().flatten() {
            if plan.validate_source(&input).is_err() {
                result.report.refusal = Some(Refusal::SourceValue);
                return Ok(result);
            }
        }
        if !object_integer::verify(
            self,
            index,
            source,
            context,
            associations,
            &mut result.report,
        ) {
            return Ok(result);
        }
        let Some(mut candidate) = projection::candidate(self, &input, &base, &mut result.report)?
        else {
            return Ok(result);
        };
        // Each applicable stage keeps its ordering and atomic refusal behavior.
        // Avoid a full parse/render when no verified rule uses that stage.
        if result.report.object_associations.iter().any(|association| {
            !matches!(
                self.rules[association.rule_index],
                Rule::ObjectPairedEnumeration(_) | Rule::ObjectGeographic(_)
            )
        }) {
            let Some(scalar) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            let Some(projected) =
                object_integer::project(self, &input, &base, &scalar, &mut result.report)?
            else {
                return Ok(result);
            };
            candidate = projected;
        }
        if result.report.object_associations.iter().any(|association| {
            matches!(
                self.rules[association.rule_index],
                Rule::ObjectPairedEnumeration(_)
            )
        }) {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            let Some(projected) = object_enumeration::project(
                self,
                index,
                &input,
                &base,
                &staged,
                &mut result.report,
            )?
            else {
                return Ok(result);
            };
            candidate = projected;
        }
        if result
            .report
            .object_associations
            .iter()
            .any(|a| matches!(self.rules[a.rule_index], Rule::ObjectGeographic(_)))
        {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            let Some(projected) =
                object_geographic::project(self, &input, &base, &staged, &mut result.report)?
            else {
                return Ok(result);
            };
            candidate = projected;
        }
        if self.singleton_geographics.iter().any(Option::is_some) {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            let Some(projected) =
                singleton_geographic::project(self, &input, &base, &staged, &mut result.report)?
            else {
                return Ok(result);
            };
            candidate = projected;
        }
        for (group, prepared) in self.record_groups.iter().zip(&self.prepared_groups) {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            match prepared.project(group, &input, &staged) {
                Ok((projected, report)) => {
                    candidate = projected;
                    result.report.record_groups.push(report);
                }
                Err(refusal) => {
                    result.report.refused_record_group = Some(&group.id);
                    result.report.refusal = Some(refusal);
                    return Ok(result);
                }
            }
        }
        for (group, prepared) in self
            .reference_value_groups
            .iter()
            .zip(&self.prepared_value_groups)
        {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            match prepared.project(group, index, &input, &base, &staged) {
                Ok((projected, report)) => {
                    candidate = projected;
                    result.report.reference_value_groups.push(report);
                }
                Err(refusal) => {
                    result.report.refused_reference_value_group = Some(&group.id);
                    result.report.refusal = Some(refusal);
                    return Ok(result);
                }
            }
        }
        for (group, prepared) in self
            .anchored_record_groups
            .iter()
            .zip(&self.prepared_anchored_groups)
        {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            match prepared.project(group, (index, &self.plans[index]), &input, &base, &staged) {
                Ok((projected, mut report)) => {
                    if let Err(refusal) = SourceAdvisory::append_bounded(
                        &mut result.report.source_advisories,
                        std::mem::take(&mut report.source_advisories),
                    ) {
                        result.report.refused_anchored_record_group = Some(&group.id);
                        result.report.refusal = Some(refusal);
                        return Ok(result);
                    }
                    candidate = projected;
                    result.report.anchored_record_groups.push(report);
                }
                Err(refusal) => {
                    result.report.refused_anchored_record_group = Some(&group.id);
                    result.report.refusal = Some(refusal);
                    return Ok(result);
                }
            }
        }
        for (group, prepared) in self
            .source_owned_groups
            .iter()
            .zip(&self.prepared_source_owned_groups)
        {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            let originals = source_owned_groups::Originals {
                source_bytes: source,
                context_bytes: context,
                source: &input,
                context: &base,
            };
            match prepared.project(
                group,
                (index, &self.plans[index]),
                &originals,
                &staged,
                associations,
            ) {
                Ok((projected, report)) => {
                    candidate = projected;
                    result.report.source_owned_groups.push(report);
                }
                Err(refusal) => {
                    result.report.refused_source_owned_group = Some(&group.id);
                    result.report.refusal = Some(refusal);
                    return Ok(result);
                }
            }
        }
        if let (Some(group), Some(prepared)) = (&self.fresh_records, &self.prepared_fresh_records) {
            let Some(preconditions) = fresh_preconditions else {
                result.report.refusal = Some(Refusal::Association);
                return Ok(result);
            };
            match prepared.project(
                group,
                (index, &self.plans[index]),
                (source, context),
                &candidate,
                preconditions,
                associations,
            ) {
                Ok((projected, mut report)) => {
                    if let Err(refusal) = SourceAdvisory::append_bounded(
                        &mut result.report.source_advisories,
                        std::mem::take(&mut report.source_advisories),
                    ) {
                        result.report.refused_record_group = Some(&group.id);
                        result.report.refusal = Some(refusal);
                        return Ok(result);
                    }
                    candidate = projected;
                    result.report.fresh_records = Some(report);
                }
                Err(refusal) => {
                    result.report.refused_record_group = Some(&group.id);
                    result.report.refusal = Some(refusal);
                    return Ok(result);
                }
            }
        }
        if let (Some(group), Some(prepared)) =
            (&self.connection_records, &self.prepared_connection_records)
        {
            let Some(preconditions) = fresh_preconditions else {
                result.report.refusal = Some(Refusal::Association);
                return Ok(result);
            };
            match prepared.project(
                group,
                (index, &self.plans[index]),
                (source, context),
                &candidate,
                preconditions,
            ) {
                Ok((projected, report)) => {
                    candidate = projected;
                    result.report.connection_records = Some(report);
                }
                Err(failure) => {
                    result.report.refused_record_group = Some(&group.id);
                    result.report.refusal = Some(failure.reason);
                    result.report.connection_failure = failure.cause;
                    return Ok(result);
                }
            }
        }
        if let (Some(group), Some(plans)) = (&self.peer_records, &self.prepared_peer_records) {
            let plan = plans
                .get(index)
                .ok_or_else(|| invalid("missing prepared peer route"))?;
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            match plan.project_bound(
                &input,
                &staged,
                &self.plans[index],
                (source, context),
                associations.get(&group.id),
            ) {
                Ok(peer_records::Projection {
                    candidate: projected,
                    pairs,
                    unconverted,
                    unrecognized_members,
                }) => {
                    candidate = projected;
                    result.report.unconverted_source_attributes.retain(|field| {
                        !group.fields.contains(field) || input.root().get(field).is_none()
                    });
                    result.report.peer_records = Some(PeerRecordResult {
                        pairs,
                        unconverted,
                        unrecognized_members,
                    });
                }
                Err(refusal) => {
                    result.report.refused_record_group = Some(&group.id);
                    result.report.refusal = Some(refusal);
                    return Ok(result);
                }
            }
        }
        let mut pending_cloud_origin = None;
        if let Some(plan) = &self.prepared_cloud_origin {
            let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                return Ok(result);
            };
            match plan.project(&input, &staged) {
                Ok(Some((projected, report))) => {
                    candidate = projected;
                    pending_cloud_origin = Some(report);
                }
                Ok(None) => {}
                Err(refusal) => {
                    result.report.refused_record_group = Some(cloud_origin::GROUP);
                    result.report.refusal = Some(refusal);
                    return Ok(result);
                }
            }
        }
        for (rule_index, rule) in self.rules.iter().enumerate() {
            if matches!(rule, Rule::DnsResponseCode(_)) {
                let Some(staged) = staged_document(candidate.as_bytes(), &mut result.report) else {
                    return Ok(result);
                };
                let Some(projected) = dns_response::project(
                    self,
                    index,
                    rule_index,
                    &input,
                    &base,
                    &staged,
                    &mut result.report,
                )?
                else {
                    return Ok(result);
                };
                candidate = projected;
            }
        }
        let Some(document) = staged_document(candidate.as_bytes(), &mut result.report) else {
            return Ok(result);
        };
        let validation = self.plans[index].validate(&document);
        let valid = validation.structure_valid();
        result.report.target_validation = Some(validation);
        if valid {
            if let Some(report) = pending_cloud_origin {
                if report.unconverted_source_paths.is_empty() && report.unrecognized_members == 0 {
                    result
                        .report
                        .unconverted_source_attributes
                        .retain(|path| path != cloud_origin::ROOT);
                }
                result.report.cloud_origin = Some(report);
            }
            result.report.unconverted_source_attributes.retain(|field| {
                !self
                    .source_owned_groups
                    .iter()
                    .zip(&result.report.source_owned_groups)
                    .any(|(group, report)| {
                        if report.roots.is_empty() {
                            report.present && group.source_field == *field
                        } else {
                            report
                                .roots
                                .iter()
                                .any(|root| root.present && root.source_field == *field)
                        }
                    })
            });
            if let Some(group) = &self.connection_records
                && result
                    .report
                    .connection_records
                    .as_ref()
                    .is_some_and(|report| !report.roots.is_empty())
            {
                let source = group.scope()?.source;
                result
                    .report
                    .unconverted_source_attributes
                    .retain(|field| field != source);
            }
            result.report.candidate_sha256 = Some(hash(candidate.as_bytes()));
            result.candidate = Some(candidate);
        } else {
            result.report.refusal = Some(Refusal::TargetInvalid);
        }
        Ok(result)
    }
}

/// Generated stages share the final admission bounds and refusal behavior.
/// Source/context parse errors remain errors; no partially rendered candidate
/// escapes when an intermediate result exceeds those bounds.
fn staged_document<'a>(
    bytes: &'a [u8],
    report: &mut ProjectionReport<'_>,
) -> Option<RawDocument<'a>> {
    match RawDocument::parse_with_limits(bytes, Limits::default()) {
        Ok(document) => Some(document),
        Err(_) => {
            report.refusal = Some(Refusal::OutputLimit);
            None
        }
    }
}

pub(crate) fn peer_record_descriptions(
    group: Option<&PeerRecordGroup>,
    reference: &serde_json::Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let mut descriptions = BTreeMap::new();
    if let Some(group) = group {
        let describe = |node: &serde_json::Value| {
            node["description"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| invalid("peer source description missing"))
        };
        for (field, _) in group.roles() {
            let attribute = if field == PeerRecordGroup::DOWNLOAD_SOURCE {
                &reference["objects"]["download_info"]["attributes"]["src_endpoint"]
            } else if let Some(leaf) = field.strip_prefix("evidences.") {
                &reference["objects"]["evidences"]["attributes"][leaf]
            } else {
                &reference["classes"][class]["attributes"][field]
            };
            descriptions.insert(field.into(), describe(attribute)?);
            for member in PeerRecordGroup::members()
                .map(|(member, _, _)| member)
                .chain(group.detail_members().map(|(member, _)| member))
            {
                let mut definition = &reference["objects"]["network_endpoint"];
                let mut parts = member.split('.').peekable();
                while let Some(part) = parts.next() {
                    let name = part.strip_suffix("[]").unwrap_or(part);
                    let attribute = &definition["attributes"][name];
                    if parts.peek().is_none() {
                        descriptions.insert(format!("{field}.{member}"), describe(attribute)?);
                        break;
                    }
                    let owner = attribute["object_type"]
                        .as_str()
                        .ok_or_else(|| invalid("missing peer child object"))?;
                    definition = &reference["objects"][owner];
                }
            }
        }
    }
    Ok(descriptions)
}

/// Complete authored meanings, shared by compilation and independent receipt checks.
pub(crate) fn declaration_descriptions(
    rules: &[Rule],
    groups: &[RecordGroup],
    source: &serde_json::Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let mut result = source_descriptions(rules, source, class)?;
    for group in groups {
        for partition in &group.partitions {
            let path: Vec<_> = partition.source_path.split('.').collect();
            if partition.parent_tag.is_some()
                && let Some(parent) = &group.parent
            {
                for child in &parent.singletons {
                    let child_path = [path[0], child.source_field.as_str()];
                    let selected =
                        SourceObjectSelector::from_reference(source, class, &child_path)?;
                    if selected.object_type() != child.source_object {
                        return Err(invalid("singleton meaning owner differs"));
                    }
                    for field in child.source_fields() {
                        let attr = &source["objects"][&child.source_object]["attributes"][field];
                        let meaning = attr["description"]
                            .as_str()
                            .ok_or_else(|| invalid("singleton source meaning missing"))?;
                        result.insert(
                            format!("{}.{}.{field}", path[0], child.source_field),
                            meaning.into(),
                        );
                    }
                }
            }
            for pair in &group.timestamps {
                let attrs = source["objects"][&group.source_object]["attributes"]
                    .as_object()
                    .ok_or_else(|| invalid("owned timestamp meaning owner missing"))?;
                temporal::source_pair(attrs, &pair.source_field, &pair.source_datetime_field)?;
                for field in pair.sources() {
                    let meaning = attrs[field]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("owned timestamp source meaning missing"))?;
                    result.insert(format!("{}.{field}", partition.source_path), meaning.into());
                }
            }
            for field in &group.fields {
                let attribute = object_text::check_source_field(
                    &path,
                    &group.source_object,
                    &field.source,
                    field.source_encoding,
                    source,
                    class,
                )?;
                let meaning = attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source-owned field meaning missing"))?;
                result.insert(
                    format!("{}.{}", partition.source_path, field.source),
                    meaning.into(),
                );
            }
        }
    }
    Ok(result)
}

/// Pinned collection and member meanings shared with the audit receipt verifier.
pub(crate) fn anchored_record_descriptions(
    groups: &[AnchoredRecordGroup],
    source: &serde_json::Value,
) -> Result<BTreeMap<String, String>, Error> {
    anchored_records::descriptions(groups, source)
}

/// Resolve coordinated value meanings independently from the pinned source owner.
pub(crate) fn reference_value_descriptions(
    groups: &[ReferenceValueGroup],
    source: &serde_json::Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let mut result = BTreeMap::new();
    for group in groups {
        group.check()?;
        let path: Vec<_> = group.source_path.split('.').collect();
        let selected = SourceObjectSelector::from_reference(source, class, &path)?;
        if selected.object_type() != group.source_object {
            return Err(invalid("reference value meaning owner differs"));
        }
        for member in &group.members {
            let attr = &source["objects"][&group.source_object]["attributes"][&member.source];
            let meaning = attr["description"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| invalid("reference value source meaning missing"))?;
            result.insert(
                format!("{}.{}", group.source_path, member.source),
                meaning.into(),
            );
        }
    }
    Ok(result)
}

/// Same pinned meanings in compiler and short-lived correspondence workers.
pub(crate) fn source_descriptions(
    rules: &[Rule],
    source: &serde_json::Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let mut result = BTreeMap::new();
    for rule in rules {
        if let Rule::ObjectNonnegativeInteger(r) = rule {
            let attribute = object_integer::check_source(r, source, class)?;
            result.insert(
                r.source_path(),
                attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source meaning missing"))?
                    .to_owned(),
            );
        } else if let Rule::ObjectBoolean(r) = rule {
            let attribute = object_boolean::check_source(r, source, class)?;
            result.insert(
                r.source_path(),
                attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source meaning missing"))?
                    .to_owned(),
            );
        } else if let Rule::ObjectSignedIntegerOrDecimal(r) = rule {
            let attribute = object_integer_fallback::check_source(r, source, class)?;
            result.insert(
                r.source_path(),
                attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source meaning missing"))?
                    .to_owned(),
            );
        } else if let Rule::ObjectGeographic(r) = rule {
            let attrs = object_geographic::check_source(r, source, class)?;
            for member in ["coordinates", "lat", "long"] {
                result.insert(
                    r.source_path(member),
                    attrs[member]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("geographic source meaning missing"))?
                        .to_owned(),
                );
            }
        } else if let Rule::SingletonGeographic(r) = rule {
            let attrs = singleton_geographic::check_source(r, source, class)?;
            for member in ["coordinates", "lat", "long"] {
                result.insert(
                    r.source_path(member),
                    attrs[member]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("geographic source meaning missing"))?
                        .to_owned(),
                );
            }
        } else if let Rule::ObjectPairedTimestampMillis(r) = rule {
            let attrs = object_timestamp::attributes(r, source, class)?;
            for field in [&r.source_value_field, &r.source_datetime_field] {
                result.insert(
                    r.source_path(field),
                    attrs[field]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("source timestamp meaning missing"))?
                        .to_owned(),
                );
            }
        } else if let Rule::ObjectPreservedTimestampPair(r) = rule {
            let attrs = &source["objects"][&r.source_object]["attributes"];
            for field in [&r.source_value_field, &r.source_datetime_field] {
                result.insert(
                    r.source_path(field),
                    attrs[field]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("source timestamp meaning missing"))?
                        .to_owned(),
                );
            }
        } else if let Rule::ObjectText(r) = rule {
            let attribute = object_text::check_source(r, source, class)?;
            result.insert(
                r.source_path(),
                attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source meaning missing"))?
                    .to_owned(),
            );
        } else if let Rule::ObjectString(r) = rule {
            let attribute = object_string::check_source(r, source, class)?;
            result.insert(
                r.source_path(),
                attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source meaning missing"))?
                    .to_owned(),
            );
        } else if let Rule::ObjectPairedEnumeration(r) = rule {
            let attrs = object_enumeration::attributes(r, source, class)?;
            for member in [&r.source_id_field, &r.source_label_field] {
                result.insert(
                    r.source_path(member),
                    attrs.get(member).ok_or_else(|| invalid("unknown object enumeration source member"))?["description"]
                        .as_str()
                        .ok_or_else(|| invalid("enumeration source meaning missing"))?
                        .to_owned(),
                );
            }
        } else if let Rule::ObjectUidPair(r) = rule {
            let attrs = object_uid_pair::check_source(r, source, class)?;
            for member in ["uid", "uid_numeric"] {
                result.insert(
                    r.source_path(member),
                    attrs[member]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("UID source meaning missing"))?
                        .to_owned(),
                );
            }
        } else if let Rule::SingletonUidPair(r) = rule {
            let attrs = uid_pair::check_source(r, source, class)?;
            for member in ["uid", "uid_numeric"] {
                result.insert(
                    r.source_path(member),
                    attrs[member]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("UID source meaning missing"))?
                        .to_owned(),
                );
            }
        } else if let Rule::SingletonString(r) = rule {
            let attribute = singleton_string::check_source(r, source, class)?;
            result.insert(
                r.source_path(),
                attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source meaning missing"))?
                    .to_owned(),
            );
        } else if let Rule::SingletonNonnegativeInteger(r) = rule {
            let attribute = singleton_integer::check_source(r, source, class)?;
            result.insert(
                r.source_path(),
                attribute["description"]
                    .as_str()
                    .ok_or_else(|| invalid("source meaning missing"))?
                    .to_owned(),
            );
        } else {
            for field in rule.source_fields() {
                result.insert(
                    field.to_owned(),
                    source["classes"][class]["attributes"][field]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("source meaning missing"))?
                        .to_owned(),
                );
            }
        }
        if let Rule::ReportedHassh(r) = rule {
            for field in ["algorithm", "fingerprint"] {
                let description = source["objects"]["hassh"]["attributes"][field]["description"]
                    .as_str()
                    .ok_or_else(|| invalid("HASSH member meaning missing"))?;
                result.insert(format!("{}.{field}", r.source_field), description.into());
            }
            for member in fingerprint::MEMBERS {
                let description =
                    source["objects"]["fingerprint"]["attributes"][member]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("HASSH fingerprint member meaning missing"))?;
                result.insert(
                    format!("{}.fingerprint.{member}", r.source_field),
                    description.into(),
                );
            }
        }
        if let Rule::RawDataFingerprint(r) = rule {
            for member in fingerprint::MEMBERS {
                let description =
                    source["objects"][&r.source_object]["attributes"][member]["description"]
                        .as_str()
                        .ok_or_else(|| invalid("fingerprint member meaning missing"))?;
                result.insert(
                    format!("{}.{member}", r.source_field),
                    description.to_owned(),
                );
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, path::PathBuf};

    struct OwnedDirectory(PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn review_evaluation_cannot_substitute_a_reference_or_rule_after_capture() -> Result<(), Error>
    {
        let parent = env::var_os("ECSPECT_TEST_RUN").ok_or_else(|| invalid("test run required"))?;
        let directory = OwnedDirectory(
            PathBuf::from(parent).join(format!("verified-nickel-{}", std::process::id())),
        );
        fs::create_dir(&directory.0)?;
        for name in ["source-reference.ncl", "conversion-rule.ncl"] {
            let path = directory.0.join(name);
            let captured = b"{ description = \"admitted meaning\" }";
            fs::write(&path, captured)?;
            let pin = hash(captured);
            // Deterministic replacement after the caller has captured/pinned bytes.
            fs::write(&path, b"{ description = \"replacement meaning\" }")?;
            let evaluated = evaluate_verified(captured, &pin)?;
            assert_eq!(evaluated["description"], "admitted meaning");
            assert!(evaluate_verified(b"{ description = \"replacement meaning\" }", &pin).is_err());
        }
        Ok(())
    }
}

#[cfg(test)]
mod raw_fingerprint_family;

/// Describe only the source obligations checked by the UID projection.
pub(crate) fn uid_presence_metadata(
    reference: &serde_json::Value,
    owner: &str,
) -> Result<serde_json::Value, Error> {
    Ok(
        source_presence::Plan::compile(&reference["objects"], owner, &["uid", "uid_numeric"])?
            .describe(),
    )
}

pub mod geographic;

#[cfg(test)]
mod finding_assessment_tests;

#[cfg(test)]
mod finding_window_tests;

#[cfg(test)]
#[path = "../tests/support/finding_context.rs"]
mod finding_test_context;

#[cfg(test)]
mod finding_score_tests;

#[cfg(test)]
mod finding_note_times_tests;

#[cfg(test)]
mod finding_legacy_comment_tests;

pub(crate) fn source_owned_descriptions(
    groups: &[SourceOwnedGroup],
    source: &serde_json::Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    for group in groups {
        group.check()?;
    }
    source_owned_groups::descriptions(groups, source, class)
}

#[cfg(test)]
mod attack_class_tests;

pub(crate) fn fresh_record_descriptions(
    group: Option<&FreshRecordGroup>,
    reference: &serde_json::Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    fresh_records::descriptions(group, reference, class)
}

mod connection_groups;
pub use connection_groups::{ConnectionRecordGroup, ConnectionRecordGroupResult};
mod connection_input;
pub use connection_input::ConnectionInputPlan;

mod connection_records;
mod connection_scope;
pub use connection_records::{
    ConnectionRecordFailure, ConnectionRecordPlan, ConnectionRecordResult, ConnectionReference,
};
pub(crate) use connection_scope::{EVIDENCE_LINK, EVIDENCE_OWNER};

pub(crate) fn connection_record_descriptions(
    group: Option<&ConnectionRecordGroup>,
    reference: &serde_json::Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    connection_groups::descriptions(group, reference, class)
}

pub(crate) mod config_state_device;
pub(crate) mod reported_device_bootstrap;
pub(crate) mod reported_device_fresh_host;
pub(crate) mod reported_device_group_project;
pub(crate) mod reported_device_imei_project;
pub(crate) mod reported_device_type;
pub(crate) mod reported_device_type_edit;

pub(crate) mod network_proxy_reported_agents;
pub mod network_proxy_reported_context_attachments;
pub(crate) mod network_proxy_reported_hardware;
pub(crate) mod network_proxy_reported_location;
pub mod network_proxy_reported_owner_groups;

pub mod network_proxy_reported_owner_organization;

pub use source_owned::proxy_directory_fields::ProxyDirectoryFields;

pub use source_owned::ProxyManagerAttachments;
