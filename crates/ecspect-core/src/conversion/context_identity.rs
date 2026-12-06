//! Source/native singleton identity is a precondition, never an inferred projection.
use super::{Rule, SourceObjectSelector, invalid, object_integer, record_groups};
use crate::{
    Error,
    ecs::EcsReference,
    packages::{ObservationState, retirement::observe},
    raw_document::{Kind, RawDocument, RawNode},
    validation::{NativeObjectSelector, ValidationPlan},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeSet, net::IpAddr};

/// Equality semantics are authored; no DNS lookup, NAT inference or string repair.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityComparison {
    Ip,
    Port,
    Text,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityWitness {
    pub source_field: String,
    pub target_field: String,
    pub comparison: IdentityComparison,
    /// At least one non-port witness must match; other supplied witnesses also agree.
    pub anchor: bool,
}

/// Named singleton owners, not an automatic search for a matching occurrence.
/// If any selected source attribute is present, identity must be proven before
/// writing. Missing or malformed evidence refuses the whole projection.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContextIdentity {
    pub source_path: Vec<String>,
    pub source_object: String,
    pub target_owner: String,
    pub when_present: Vec<String>,
    pub witnesses: Vec<IdentityWitness>,
    pub meaning: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityReason {
    Missing,
    SourceMalformed,
    ContextMalformed,
    Conflict,
}

/// Declared paths only; observed values are deliberately absent from diagnostics.
#[derive(Debug, Serialize)]
pub struct IdentityFailure<'a> {
    pub source_path: &'a str,
    pub target_path: &'a str,
    pub reason: IdentityReason,
}

#[derive(Debug, Serialize)]
pub struct IdentityVerification<'a> {
    pub declaration: &'a ContextIdentity,
    pub matched_witnesses: Vec<&'a IdentityWitness>,
}

pub(super) struct Plan {
    declaration: ContextIdentity,
    source: SourceObjectSelector,
    target: NativeObjectSelector,
    source_owner_path: String,
    witness_paths: Vec<(String, String)>,
}

fn name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

impl ContextIdentity {
    pub(super) fn check(&self) -> Result<(), Error> {
        if self.source_path.is_empty()
            || self.source_path.len() > 8
            || !self.source_path.iter().all(|part| name(part))
            || !name(&self.source_object)
            || self.target_owner.split('.').count() > 8
            || !self.target_owner.split('.').all(name)
            || self.when_present.is_empty()
            || self.when_present.len() > 16
            || self
                .when_present
                .iter()
                .any(|field| field.split('.').count() > 9 || !field.split('.').all(name))
            || self.when_present.iter().collect::<BTreeSet<_>>().len() != self.when_present.len()
            || self.witnesses.is_empty()
            || self.witnesses.len() > 8
            || self.meaning.trim().is_empty()
            || self.meaning.len() > 4096
        {
            return Err(invalid("identity declaration or bounds invalid"));
        }
        let mut sources = BTreeSet::new();
        let mut targets = BTreeSet::new();
        let mut anchor = false;
        for witness in &self.witnesses {
            if !name(&witness.source_field)
                || !name(&witness.target_field)
                || !sources.insert(&witness.source_field)
                || !targets.insert(&witness.target_field)
                || witness.anchor && matches!(witness.comparison, IdentityComparison::Port)
            {
                return Err(invalid(
                    "identity witness invalid, duplicated or port-only anchor",
                ));
            }
            anchor |= witness.anchor;
        }
        if !anchor {
            return Err(invalid("identity requires a declared non-port anchor"));
        }
        Ok(())
    }
}

// Preserve semantic source aliases before following them to their primitive.
// In particular, ip_t -> string_t must never enable a plain-text witness.
fn source_type_matches(comparison: IdentityComparison, reference: &Value, attr: &Value) -> bool {
    let Some(mut kind) = attr["type"].as_str() else {
        return false;
    };
    for _ in 0..16 {
        match kind {
            "ip_t" => return matches!(comparison, IdentityComparison::Ip),
            "port_t" => return matches!(comparison, IdentityComparison::Port),
            "string_t" => return matches!(comparison, IdentityComparison::Text),
            _ => match reference["dictionary"]["types"]["attributes"][kind]["type"].as_str() {
                Some(parent) => kind = parent,
                None => return false,
            },
        }
    }
    false
}

type RecordWriters<'a> = (
    &'a [super::RecordGroup],
    &'a [super::SourceOwnedGroup],
    Option<&'a super::ConnectionRecordGroup>,
    &'a (Vec<String>, Vec<String>),
);

impl Plan {
    pub(super) fn compile(
        declaration: &ContextIdentity,
        source_reference: &Value,
        class: &str,
        target_reference: &EcsReference,
        target_plan: &ValidationPlan,
        rules: &[Rule],
        (groups, source_owned_groups, connection_group, fresh_paths): RecordWriters<'_>,
    ) -> Result<Self, Error> {
        declaration.check()?;
        let connection_scope = connection_group
            .map(super::ConnectionRecordGroup::scope)
            .transpose()?;
        let connection_targets = connection_group
            .map(super::ConnectionRecordGroup::owned_paths)
            .transpose()?
            .unwrap_or_default();
        let source_owner_path = declaration.source_path.join(".");
        for field in &declaration.when_present {
            if let Some((owner, member)) = field.rsplit_once('.') {
                let attribute =
                    &source_reference["objects"][&declaration.source_object]["attributes"][member];
                if owner != source_owner_path
                    || !fresh_paths.0.contains(field)
                    || attribute["type"] != "object_t"
                    || attribute["is_array"] != true
                {
                    return Err(invalid(
                        "nested identity trigger requires an exact selected fresh array",
                    ));
                }
                continue;
            }
            let attr = &source_reference["classes"][class]["attributes"][field];
            let selected = if attr["type"] == "object_t" {
                attr.get("enum").is_none()
                    && attr["object_type"].as_str().is_some_and(|object| {
                        (connection_scope
                            .as_ref()
                            .is_some_and(|scope| scope.source == field.as_str())
                            && object == "network_connection_info")
                            || source_owned_groups.iter().any(|group| {
                                group.records["source_object"].as_str() == Some(object)
                                    && ((group.source_field == *field
                                        && group.records["source_array"] == false)
                                        || group.roots.iter().any(|root| {
                                            root.source_field == *field && !root.source_array
                                        }))
                            })
                    })
            } else {
                attr["type"].is_string()
                    && rules
                        .iter()
                        .any(|rule| rule.source_fields().any(|name| name == field))
            };
            if !selected || !matches!(attr.get("is_array"), None | Some(Value::Bool(false))) {
                return Err(invalid(
                    "identity trigger requires a selected scalar source attribute or record root",
                ));
            }
        }
        let path: Vec<_> = declaration.source_path.iter().map(String::as_str).collect();
        let source = SourceObjectSelector::from_reference(source_reference, class, &path)?;
        if !source.is_singleton() || source.object_type() != declaration.source_object {
            return Err(invalid(
                "identity source requires the declared singleton owner",
            ));
        }
        let target = target_plan.object_selector(&declaration.target_owner)?;
        if !target.admits_scalar_path() {
            return Err(invalid(
                "identity witness requires scalar-capable native owners",
            ));
        }
        let mut witness_paths = Vec::new();
        for witness in &declaration.witnesses {
            let attr = &source_reference["objects"][&declaration.source_object]["attributes"]
                [&witness.source_field];
            let source_type = source_type_matches(witness.comparison, source_reference, attr);
            if !source_type
                || attr.get("enum").is_some()
                || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "identity witness source type/cardinality/presence differs",
                ));
            }
            let path = target.child_path(0, &witness.target_field)?;
            let kind = match witness.comparison {
                IdentityComparison::Ip => "ip",
                IdentityComparison::Port => "long",
                IdentityComparison::Text => "keyword",
            };
            let declared_type = match witness.comparison {
                IdentityComparison::Ip => target_reference.field_type(&path) == Some("ip"),
                IdentityComparison::Port => target_reference.field_type(&path) == Some("long"),
                // The admitted plan proves its native string domain, including
                // ECS text/wildcard and additive keyword fields.
                IdentityComparison::Text => true,
            };
            if !declared_type || !target_plan.context_witness_scalar(&path, kind) {
                return Err(invalid(
                    "identity witness requires scalar-capable typed native coverage",
                ));
            }
            object_integer::independent(&path, rules)?;
            if groups
                .iter()
                .flat_map(super::RecordGroup::owned_paths)
                .any(|owned| record_groups::overlaps(owned, &path))
                || source_owned_groups
                    .iter()
                    .flat_map(super::SourceOwnedGroup::owned_paths)
                    .chain(connection_targets.iter().cloned())
                    .chain(fresh_paths.1.iter().cloned())
                    .any(|owned| record_groups::overlaps(&owned, &path))
            {
                return Err(invalid(
                    "identity witness overlaps a source-owned record writer",
                ));
            }
            witness_paths.push((
                format!(
                    "{}.{}",
                    declaration.source_path.join("."),
                    witness.source_field
                ),
                path,
            ));
        }
        Ok(Self {
            declaration: declaration.clone(),
            source,
            target,
            source_owner_path,
            witness_paths,
        })
    }

    pub(super) fn verify<'a>(
        &'a self,
        source: &RawDocument<'_>,
        context: &RawDocument<'_>,
    ) -> Result<Option<IdentityVerification<'a>>, IdentityFailure<'a>> {
        if !self.declaration.when_present.iter().any(|field| {
            field
                .split('.')
                .try_fold(source.root(), |node, key| node.get(key))
                .is_some()
        }) {
            return Ok(None);
        }
        let failure = |reason| IdentityFailure {
            source_path: &self.source_owner_path,
            target_path: &self.declaration.target_owner,
            reason,
        };
        let selected = self
            .source
            .select(source)
            .map_err(|_| failure(IdentityReason::SourceMalformed))?;
        let source_owner = match selected.occurrences.as_slice() {
            [] => return Err(failure(IdentityReason::Missing)),
            [one] => one.value,
            _ => return Err(failure(IdentityReason::SourceMalformed)),
        };
        // A permissive schema may also admit arrays; this declaration deliberately
        // names one scalar owner and never chooses one array element by position.
        let path: Vec<_> = self.declaration.target_owner.split('.').collect();
        let observed = observe(context.root(), &path);
        if observed.observation.state != ObservationState::Present {
            let reason = if observed.observation.state == ObservationState::Absent {
                IdentityReason::Missing
            } else {
                IdentityReason::ContextMalformed
            };
            return Err(failure(reason));
        }
        if observed.node.is_none_or(|node| node.kind() != Kind::Object) {
            return Err(failure(IdentityReason::ContextMalformed));
        }
        let selected = self
            .target
            .select(context)
            .map_err(|_| failure(IdentityReason::ContextMalformed))?;
        let target_owner = match selected.occurrences.as_slice() {
            [one] => one.value,
            _ => return Err(failure(IdentityReason::ContextMalformed)),
        };
        let mut matched_witnesses = Vec::new();
        let mut anchored = false;
        for (witness, (source_path, target_path)) in
            self.declaration.witnesses.iter().zip(&self.witness_paths)
        {
            let matched = compare_values(
                witness.comparison,
                source_owner.get(&witness.source_field),
                target_owner.get(&witness.target_field),
            )
            .map_err(|reason| IdentityFailure {
                source_path,
                target_path,
                reason,
            })?;
            if matched {
                anchored |= witness.anchor;
                matched_witnesses.push(witness);
            }
        }
        if !anchored {
            return Err(failure(IdentityReason::Missing));
        }
        Ok(Some(IdentityVerification {
            declaration: &self.declaration,
            matched_witnesses,
        }))
    }
}

#[derive(PartialEq, Eq)]
enum WitnessValue<'a> {
    Ip(IpAddr),
    Port(u16),
    Text(&'a str),
}
fn value(comparison: IdentityComparison, node: RawNode<'_>) -> Option<WitnessValue<'_>> {
    match comparison {
        IdentityComparison::Ip => node.string()?.parse().ok().map(WitnessValue::Ip),
        IdentityComparison::Port => node
            .number()?
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .map(WitnessValue::Port),
        IdentityComparison::Text => node
            .string()
            .filter(|text| !text.trim().is_empty())
            .map(WitnessValue::Text),
    }
}
fn compare_values(
    comparison: IdentityComparison,
    source: Option<RawNode<'_>>,
    target: Option<RawNode<'_>>,
) -> Result<bool, IdentityReason> {
    let left = source
        .map(|node| value(comparison, node).ok_or(IdentityReason::SourceMalformed))
        .transpose()?;
    let right = target
        .map(|node| value(comparison, node).ok_or(IdentityReason::ContextMalformed))
        .transpose()?;
    match (left, right) {
        (None, None) => Ok(false),
        (Some(left), Some(right)) if left == right => Ok(true),
        (Some(_), Some(_)) => Err(IdentityReason::Conflict),
        _ => Err(IdentityReason::Missing),
    }
}

#[cfg(test)]
#[path = "context_identity_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "context_identity_group_tests.rs"]
mod group_tests;
