//! Reference-routed object text reuses the ordinary atomic projection/publication gate.
use super::associations::ReferenceVerification;
#[path = "reference_uid.rs"]
mod numeric_identity;
use super::{
    AssociationDeclaration, AssociationVerification, Error, ObjectAssociationPlan,
    ObjectBooleanRule, ObjectEnumerationRule, ObjectIntegerFallbackRule, ObjectIntegerRule,
    ObjectTextRule, ObjectTextSourceEncoding, ObjectTimestampRule, OccurrencePair, Rule,
    SourceObjectSelector, hash, invalid, object_boolean, object_enumeration, object_integer,
    object_integer_fallback, object_text, object_timestamp, source_agreement, source_presence,
    source_text,
};
use crate::{
    raw_document::{RawDocument, RawNode},
    validation::{
        NativeAnchorReference, NativeObjectSelector, NativeReferenceChain, NativeReferenceLink,
        ValidationPlan,
    },
};
pub use numeric_identity::{ReferenceUidEncoding, ReferenceUidNumeric};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceTextIdentity {
    pub source_field: String,
    pub links: Vec<NativeReferenceLink>,
}
/// Select the independent source evidence used by a reference projection.
/// The default preserves the complete declared parent-presence alternatives.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceSourceIdentity {
    #[default]
    ParentPresence,
    /// Partial root-object text projection: at least one independent nonblank
    /// text witness is mandatory; all supplied declared witnesses must agree.
    /// This does not validate other members or the object's whole OCSF contract.
    SelectedObject,
    /// A singleton text child with independent identity inside that child and
    /// an explicit reference to the anchor in the original context.
    SelectedChildObject,
    /// Local text with source presence constraints separate from independent witnesses.
    SelectedObjectWithPresence,
}
impl ReferenceSourceIdentity {
    fn is_parent(&self) -> bool {
        matches!(self, Self::ParentPresence)
    }
    fn is_selected(self) -> bool {
        matches!(
            self,
            Self::SelectedObject | Self::SelectedObjectWithPresence | Self::SelectedChildObject
        )
    }
    fn is_child(self) -> bool {
        matches!(self, Self::SelectedChildObject)
    }
    fn path_len(self) -> usize {
        match self {
            Self::ParentPresence | Self::SelectedChildObject => 2,
            Self::SelectedObject | Self::SelectedObjectWithPresence => 1,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceAnchor {
    pub binding: String,
    pub source: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceTextRoute {
    #[serde(default, skip_serializing_if = "ReferenceSourceIdentity::is_parent")]
    pub source_identity: ReferenceSourceIdentity,
    pub anchor: String,
    /// A repeated local anchor needs a unique original same-root identity.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeated_local_anchor: bool,
    /// Optional named reference in the original context selecting this anchor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_reference: Option<ReferenceAnchor>,
    pub links: Vec<NativeReferenceLink>,
    /// Explicit projection inside the referenced object, separate from reference authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_field: Option<String>,
    /// All supplied source alternatives must match, not only the first present one.
    pub identity: Vec<ReferenceTextIdentity>,
    /// Optional source members that this local route explicitly refuses to lose.
    /// Presence is refused even for null; omission is allowed. UID companions
    /// must be refused together when the source declares both representations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forbidden_source_fields: Vec<String>,
    /// Optional exact numeric companion agreement; requires independent uid evidence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uid_numeric_identity: Option<ReferenceUidNumeric>,
    /// Explicit source consistency. Child-object routes resolve these paths
    /// against the source parent, so legacy and current fields can be compared.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_text_agreements: Vec<source_agreement::SourceTextAgreement>,
}
impl ReferenceTextRoute {
    fn parent_owner_chain(&self) -> bool {
        !self.links.is_empty()
            && self.owner_field.is_some()
            && self.source_identity == ReferenceSourceIdentity::ParentPresence
    }
}

#[derive(Debug, Serialize)]
pub struct ReferenceChainVerification {
    pub source: String,
    pub anchor: String,
    pub references: Vec<String>,
    pub target: Option<String>,
}

pub(super) fn separate_routes(a: &Rule, b: &Rule) -> bool {
    let (Rule::ObjectText(a), Rule::ObjectText(b)) = (a, b) else {
        return false;
    };
    let (Some(x), Some(y)) = (&a.reference_route, &b.reference_route) else {
        return false;
    };
    let (Some((last_x, prefix_x)), Some((last_y, prefix_y))) =
        (x.links.split_last(), y.links.split_last())
    else {
        return false;
    };
    a.target_object == b.target_object
        && a.target_kind.as_str() == b.target_kind.as_str()
        && a.source_field == b.source_field
        && a.source_descend == b.source_descend
        && x.anchor == y.anchor
        && x.repeated_local_anchor == y.repeated_local_anchor
        && x.anchor_reference == y.anchor_reference
        && x.source_identity == y.source_identity
        && x.identity == y.identity
        && x.forbidden_source_fields == y.forbidden_source_fields
        && x.uid_numeric_identity == y.uid_numeric_identity
        && x.source_text_agreements == y.source_text_agreements
        && x.owner_field == y.owner_field
        && prefix_x == prefix_y
        && last_x.owner == last_y.owner
        && last_x.field == last_y.field
        && last_x.binding != last_y.binding
        && last_x.reference != last_y.reference
}

pub(super) enum ObjectPlan {
    Direct(Box<ObjectAssociationPlan>),
    References(Box<Prepared>),
}
impl ObjectPlan {
    pub(super) fn verify_output_anchor(
        &self,
        document: &RawDocument<'_>,
        selected: &str,
    ) -> Result<(), Error> {
        let Self::References(prepared) = self else {
            return Err(invalid(
                "constructed reference requires independent reference identities",
            ));
        };
        prepared
            .constructed_reference
            .as_ref()
            .ok_or_else(|| invalid("constructed reference authority missing"))?
            .verify(document, selected)
    }
    pub(super) fn admits_scoped_target(&self, path: &str) -> bool {
        matches!(self, Self::References(p) if p.scoped_targets.iter().any(|target| target == path))
    }
    pub(super) fn admits_scoped_json_value(&self, path: &str) -> bool {
        matches!(self, Self::References(p) if p.chain.is_some()
            && matches!(p.kind, ValueKind::Json) && self.admits_scoped_target(path))
    }
    pub(super) fn validate_source(&self, source: &RawDocument<'_>) -> Result<(), Error> {
        match self {
            Self::Direct(_) => Ok(()),
            Self::References(p) => p.validate_source(source),
        }
    }
    pub(super) fn verify(
        &self,
        source: &[u8],
        context: &[u8],
        declaration: &AssociationDeclaration,
    ) -> Result<AssociationVerification, Error> {
        match self {
            Self::Direct(p) => p.verify(source, context, declaration),
            Self::References(p) => p.verify(source, context, declaration),
        }
    }
}
#[derive(Clone, Copy)]
enum ValueKind {
    Text,
    TextArray,
    Boolean,
    Integer,
    Json,
    Timestamp,
}
struct ProjectionOperands<'a> {
    path: Vec<&'a str>,
    route: &'a ReferenceTextRoute,
    source_field: &'a str,
    target_path: &'a str,
    kind: ValueKind,
}
pub(super) struct Prepared {
    source: SourceObjectSelector,
    parent: SourceObjectSelector,
    parent_presence: Option<source_presence::Plan>,
    source_presence: Option<source_presence::Plan>,
    source_agreements: source_agreement::Plan,
    source_identity: ReferenceSourceIdentity,
    anchor: NativeObjectSelector,
    repeated_local_anchor: bool,
    anchor_reference: Option<NativeAnchorReference>,
    constructed_reference: Option<NativeAnchorReference>,
    /// None projects into the anchor itself; identity chains remain mandatory.
    chain: Option<NativeReferenceChain>,
    identities: Vec<(String, NativeReferenceChain)>,
    forbidden_source_fields: Vec<String>,
    numeric_identity: Option<numeric_identity::Prepared>,
    source_field: String,
    target_field: String,
    scoped_targets: Vec<String>,
    alternate_source_field: Option<String>,
    kind: ValueKind,
    parent_required: bool,
    child_required: bool,
}
fn direct(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn controls(
    plan: &ValidationPlan,
    anchor: &str,
    links: &[NativeReferenceLink],
    rules: &[Rule],
    identity: bool,
    owner_field: Option<&str>,
    kind: ValueKind,
) -> Result<NativeReferenceChain, Error> {
    let chain = match owner_field {
        Some(field) => match kind {
            ValueKind::Text | ValueKind::Json => {
                NativeReferenceChain::compile_owner_field(plan, anchor, links, field)?
            }
            ValueKind::Integer => {
                NativeReferenceChain::compile_owner_integer(plan, anchor, links, field)?
            }
            ValueKind::Boolean => {
                NativeReferenceChain::compile_owner_boolean(plan, anchor, links, field)?
            }
            ValueKind::TextArray | ValueKind::Timestamp => {
                return Err(invalid(
                    "text array and timestamp projection require anchor-local ownership",
                ));
            }
        },
        None if identity && matches!(kind, ValueKind::Integer) => {
            NativeReferenceChain::compile_number(plan, anchor, links)?
        }
        None => NativeReferenceChain::compile(plan, anchor, links)?,
    };
    for field in chain.source_condition_fields() {
        object_integer::independent(&field, rules)?;
    }
    let mut owner = anchor;
    for link in links {
        object_integer::independent(&format!("{owner}.{}", link.reference), rules)?;
        if let Some((field, _)) = &link.scope {
            let scope = format!("{}.{field}", link.owner);
            if !plan.occurrence_scalar(&scope, true) {
                return Err(invalid(
                    "reference role requires a current native text discriminator",
                ));
            }
            object_integer::independent(&scope, rules)?;
        }
        if identity && let Some(field) = &link.field {
            let target = format!("{}.{field}", link.owner);
            if !matches!(kind, ValueKind::Integer) && !plan.reference_text_value(&target) {
                return Err(invalid(
                    "reference identity requires current native scalar text",
                ));
            }
            object_integer::independent(&target, rules)?;
        }
        owner = &link.owner;
    }
    Ok(chain)
}
impl Prepared {
    fn admit_scoped_sibling(
        &mut self,
        plan: &ValidationPlan,
        route: &ReferenceTextRoute,
        rules: &[Rule],
        path: &str,
        kind: ValueKind,
    ) -> Result<(), Error> {
        let terminal = route
            .links
            .last()
            .ok_or_else(|| invalid("reference sibling needs an explicit owner chain"))?;
        let (owner, field) = path
            .rsplit_once('.')
            .ok_or_else(|| invalid("reference sibling lacks a native owner"))?;
        if owner != terminal.owner {
            return Err(invalid("reference siblings require the same native owner"));
        }
        controls(
            plan,
            &route.anchor,
            &route.links,
            rules,
            false,
            Some(field),
            kind,
        )?;
        self.scoped_targets.push(path.into());
        Ok(())
    }

    pub(super) fn compile_enumeration(
        r: &ObjectEnumerationRule,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        let route = r
            .reference_route
            .as_ref()
            .ok_or_else(|| invalid("enumeration reference route missing"))?;
        let scoped = route.parent_owner_chain();
        if !r.witnesses.is_empty()
            || r.target_wrapper_per_source
            || (!scoped
                && (!route.links.is_empty()
                    || route.source_identity != ReferenceSourceIdentity::SelectedObject))
            || (scoped && r.constructed_anchor_reference.is_some())
        {
            return Err(invalid(
                "referenced enumeration requires a local singleton and independent reference identities",
            ));
        }
        // Retain admission for all three enum leaves, not just the known value.
        // Reference preparation replaces only its occurrence/identity proof.
        if !scoped {
            object_enumeration::check_target_leaves(r, plan)?;
        }
        let mut prepared = Self::compile_projection(
            ProjectionOperands {
                path: r.object_path().collect(),
                route,
                source_field: &r.source_id_field,
                target_path: &r.target_path,
                kind: ValueKind::Text,
            },
            reference,
            class,
            plan,
            rules,
        )?;
        prepared.alternate_source_field = Some(r.source_label_field.clone());
        if scoped {
            prepared.admit_scoped_sibling(
                plan,
                route,
                rules,
                &r.target_label_path,
                ValueKind::Text,
            )?;
            prepared.admit_scoped_sibling(
                plan,
                route,
                rules,
                &r.target_unmapped_path,
                ValueKind::Integer,
            )?;
        }
        if let Some(reference) = &r.constructed_anchor_reference {
            prepared.constructed_reference = Some(NativeAnchorReference::compile(
                plan,
                &reference.binding,
                &reference.source,
                &route.anchor,
            )?);
        }
        Ok(prepared)
    }
    pub(super) fn compile(
        r: &ObjectTextRule,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        object_text::check_source(r, reference, class)?;
        let route = r
            .reference_route
            .as_ref()
            .ok_or_else(|| invalid("reference route missing"))?;
        let path = r.object_path().collect::<Vec<_>>();
        if path.len() != route.source_identity.path_len()
            || !matches!(
                r.source_encoding,
                ObjectTextSourceEncoding::Text
                    | ObjectTextSourceEncoding::TextArray
                    | ObjectTextSourceEncoding::JsonValue { .. }
            )
            || matches!(
                r.target_encoding,
                super::contract::TextEncoding::SingletonArray
            )
            || !r.witnesses.is_empty()
            || r.target_scope.is_some()
            || r.target_parent_reference.is_some()
            || r.target_wrapper_per_source
            || route.identity.is_empty()
            || route.identity.len() > 8
        {
            return Err(invalid(
                "reference text requires the declared singleton root/parent shape, admitted text encoding and one to eight independent reference identities",
            ));
        }
        if matches!(
            r.source_encoding,
            ObjectTextSourceEncoding::JsonValue { .. }
        ) && let Some(terminal) = route.links.last()
        {
            let field = route
                .owner_field
                .as_deref()
                .ok_or_else(|| invalid("referenced JSON requires a leaf on its exact owner"))?;
            if !route.parent_owner_chain()
                || !plan.covers_exact_owner_json_value(
                    &terminal.owner,
                    field,
                    terminal.scope.as_ref(),
                )
            {
                return Err(invalid(
                    "referenced JSON requires exact-value validation on its native owner",
                ));
            }
        }
        Self::compile_projection(
            ProjectionOperands {
                path,
                route,
                source_field: &r.source_value_field,
                target_path: &r.target_path,
                kind: if matches!(
                    r.source_encoding,
                    ObjectTextSourceEncoding::JsonValue { .. }
                ) {
                    ValueKind::Json
                } else if matches!(r.source_encoding, ObjectTextSourceEncoding::TextArray) {
                    ValueKind::TextArray
                } else {
                    ValueKind::Text
                },
            },
            reference,
            class,
            plan,
            rules,
        )
    }
    pub(super) fn compile_preserved_timestamp(
        r: &super::ObjectTimestampPairRule,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        let route = r
            .reference_route
            .as_ref()
            .ok_or_else(|| invalid("preserved timestamp reference route missing"))?;
        let (owner, _) = r
            .target_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("time owner missing"))?;
        let (other_owner, _) = r
            .target_datetime_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("datetime owner missing"))?;
        let scoped = route.parent_owner_chain();
        if owner != other_owner
            || (!scoped
                && (!route.links.is_empty()
                    || route.source_identity != ReferenceSourceIdentity::SelectedObject
                    || !plan.occurrence_scalar(&r.target_datetime_path, true)))
            || route
                .identity
                .iter()
                .any(|id| id.source_field == r.source_datetime_field)
            || route
                .forbidden_source_fields
                .contains(&r.source_datetime_field)
        {
            return Err(invalid(
                "preserved time pair requires local singleton leaves and independent identities",
            ));
        }
        let mut prepared = Self::compile_projection(
            ProjectionOperands {
                path: r.object_path().collect(),
                route,
                source_field: &r.source_value_field,
                target_path: &r.target_path,
                kind: ValueKind::Integer,
            },
            reference,
            class,
            plan,
            rules,
        )?;
        prepared.alternate_source_field = Some(r.source_datetime_field.clone());
        if scoped {
            prepared.admit_scoped_sibling(
                plan,
                route,
                rules,
                &r.target_datetime_path,
                ValueKind::Text,
            )?;
        } else {
            prepared.scoped_targets.push(r.target_datetime_path.clone());
        }
        Ok(prepared)
    }
    pub(super) fn compile_timestamp(
        r: &ObjectTimestampRule,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        object_timestamp::attributes(r, reference, class)?;
        if !r.witnesses.is_empty() {
            return Err(invalid(
                "reference timestamp requires independent reference identities only",
            ));
        }
        let route = r
            .reference_route
            .as_ref()
            .ok_or_else(|| invalid("timestamp reference route missing"))?;
        Self::compile_projection(
            ProjectionOperands {
                path: r.object_path().collect(),
                route,
                source_field: &r.source_value_field,
                target_path: &r.target_path,
                kind: ValueKind::Timestamp,
            },
            reference,
            class,
            plan,
            rules,
        )
    }
    pub(super) fn compile_boolean(
        r: &ObjectBooleanRule,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        object_boolean::check_source(r, reference, class)?;
        if r.reference_route.owner_field.is_none() {
            return Err(invalid(
                "boolean projection requires explicit object-owner authority",
            ));
        }
        Self::compile_projection(
            ProjectionOperands {
                path: r.object_path().collect(),
                route: &r.reference_route,
                source_field: &r.source_value_field,
                target_path: &r.target_path,
                kind: ValueKind::Boolean,
            },
            reference,
            class,
            plan,
            rules,
        )
    }
    pub(super) fn compile_nonnegative_integer(
        r: &ObjectIntegerRule,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        object_integer::check_source(r, reference, class)?;
        let route = r
            .reference_route
            .as_ref()
            .ok_or_else(|| invalid("integer reference route missing"))?;
        if route.source_identity != ReferenceSourceIdentity::SelectedObject
            || !route.links.is_empty()
            || route.owner_field.is_none()
            || !r.witnesses.is_empty()
            || !r.forbidden_target_fields.is_empty()
        {
            return Err(invalid(
                "referenced nonnegative integer requires a local selected-object owner and independent reference identities only",
            ));
        }
        Self::compile_projection(
            ProjectionOperands {
                path: r.object_path().collect(),
                route,
                source_field: &r.source_value_field,
                target_path: &r.target_path,
                kind: ValueKind::Integer,
            },
            reference,
            class,
            plan,
            rules,
        )
    }
    pub(super) fn compile_integer(
        r: &ObjectIntegerFallbackRule,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        object_integer_fallback::check_source(r, reference, class)?;
        let (owner, _) = r
            .target_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("integer target owner missing"))?;
        let (decimal_owner, decimal_field) = r
            .target_decimal_path
            .rsplit_once('.')
            .ok_or_else(|| invalid("decimal target owner missing"))?;
        if owner != decimal_owner || r.reference_route.owner_field.is_none() {
            return Err(invalid(
                "integer alternatives require the same explicit referenced owner",
            ));
        }
        let mut prepared = Self::compile_projection(
            ProjectionOperands {
                path: r.object_path().collect(),
                route: &r.reference_route,
                source_field: &r.source_value_field,
                target_path: &r.target_path,
                kind: ValueKind::Integer,
            },
            reference,
            class,
            plan,
            rules,
        )?;
        // Both leaves use the same immutable object route. The second check admits
        // its text domain without changing object-reference authority or identity.
        if r.reference_route.links.is_empty() {
            // A root-selected owner is already independently verified by
            // compile_projection. Its sibling is local, not a zero-hop chain.
            if !plan.occurrence_scalar(&r.target_decimal_path, true) {
                return Err(invalid(
                    "local decimal fallback requires an unconditional scalar text sibling",
                ));
            }
        } else {
            controls(
                plan,
                &r.reference_route.anchor,
                &r.reference_route.links,
                rules,
                false,
                Some(decimal_field),
                ValueKind::Text,
            )?;
        }
        prepared.scoped_targets.push(r.target_decimal_path.clone());
        Ok(prepared)
    }
    fn compile_projection(
        operands: ProjectionOperands<'_>,
        reference: &Value,
        class: &str,
        plan: &ValidationPlan,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        let ProjectionOperands {
            path,
            route,
            source_field,
            target_path,
            kind,
        } = operands;
        let selected_object = route.source_identity.is_selected();
        let selected_child = route.source_identity.is_child();
        let separate_presence =
            route.source_identity == ReferenceSourceIdentity::SelectedObjectWithPresence;
        let local = route.links.is_empty();
        if route.repeated_local_anchor
            && (!local
                || !matches!(
                    route.source_identity,
                    ReferenceSourceIdentity::SelectedObject
                        | ReferenceSourceIdentity::SelectedObjectWithPresence
                )
                || route.identity.len() != 1
                || route.anchor_reference.is_some()
                || route.uid_numeric_identity.is_some())
        {
            return Err(invalid(
                "repeated local anchor requires one selected-object same-root identity",
            ));
        }
        if selected_child
            && (local
                || !matches!(kind, ValueKind::Text)
                || route.anchor_reference.is_none()
                || route.uid_numeric_identity.is_some())
        {
            return Err(invalid(
                "child object requires an original-context anchor, a remote text target and scalar text witnesses",
            ));
        }
        if separate_presence
            && (!local
                || !matches!(kind, ValueKind::Text | ValueKind::TextArray)
                || !route.forbidden_source_fields.is_empty()
                || route.uid_numeric_identity.is_some()
                || !route.source_text_agreements.is_empty())
        {
            return Err(invalid(
                "separate source presence requires local text and independent text identities without overrides",
            ));
        }
        if path.len() != route.source_identity.path_len()
            || route.identity.is_empty()
            || route.identity.len() > 8
            || (selected_object
                && !matches!(
                    kind,
                    ValueKind::Text | ValueKind::TextArray | ValueKind::Json | ValueKind::Timestamp
                )
                && !(local && matches!(kind, ValueKind::Integer)))
            || (local && !selected_object)
            || (!local && matches!(kind, ValueKind::TextArray | ValueKind::Timestamp))
            || (!local && matches!(kind, ValueKind::Json) && !route.parent_owner_chain())
        {
            return Err(invalid(
                "reference projection requires the declared singleton root/parent shape and one to eight independent identities; selected-object mode supports text and local JSON, timestamps or integers",
            ));
        }
        let source = SourceObjectSelector::from_reference(reference, class, &path)?;
        let parent = SourceObjectSelector::from_reference(reference, class, &path[..1])?;
        if !source.is_singleton()
            || !parent.is_singleton()
            || (route.owner_field.is_none() && !plan.reference_text_value(target_path))
        {
            return Err(invalid(
                "reference text source must be singleton and target current scalar text",
            ));
        }
        let terminal = route.links.last();
        let field = match (
            route.owner_field.as_ref(),
            terminal.and_then(|link| link.field.as_ref()),
        ) {
            (Some(field), None) | (None, Some(field)) => field,
            _ => {
                return Err(invalid(
                    "exactly one owner or referenced terminal field required",
                ));
            }
        };
        let owner = terminal.map_or(route.anchor.as_str(), |link| link.owner.as_str());
        if (local && !direct(field)) || format!("{owner}.{field}") != target_path {
            return Err(invalid(
                "reference route terminal differs from projected target",
            ));
        }
        if local {
            let admitted = match kind {
                ValueKind::Text | ValueKind::Json => plan.occurrence_scalar(target_path, true),
                ValueKind::TextArray => plan.occurrence_text_array(target_path),
                ValueKind::Timestamp => plan.occurrence_timestamp(target_path),
                ValueKind::Integer => plan.occurrence_scalar(target_path, false),
                ValueKind::Boolean => false,
            };
            if !admitted
                || (!route.repeated_local_anchor
                    && !plan.object_selector(&route.anchor)?.is_singleton())
            {
                return Err(invalid(
                    "anchor-local projection requires a singleton owner and unconditional native leaf",
                ));
            }
        }
        // SelectedObject deliberately validates only its selected text and the
        // independent witnesses below. Do not reinterpret heterogeneous actor
        // presence alternatives as interchangeable text identities.
        let parent_presence = if separate_presence {
            Some(source_presence::Plan::compile_with_text_collections(
                reference,
                parent.object_type(),
            )?)
        } else if selected_object && !local {
            None
        } else if selected_object {
            // Local selected owners retain all required/presence constraints,
            // including numeric and enum members checked by the existing record
            // domain plan. Identity alternatives are still exhaustive below.
            Some(source_presence::Plan::compile_with_record_domains(
                reference,
                parent.object_type(),
            )?)
        } else {
            Some(source_presence::Plan::compile(
                &reference["objects"],
                parent.object_type(),
                &[],
            )?)
        };
        let actual: BTreeSet<_> = route
            .identity
            .iter()
            .map(|w| w.source_field.as_str())
            .collect();
        if actual.len() != route.identity.len() {
            return Err(invalid("duplicate reference identity"));
        }
        let forbidden: BTreeSet<_> = route
            .forbidden_source_fields
            .iter()
            .map(String::as_str)
            .collect();
        if !forbidden.is_empty() {
            let attributes = reference["objects"][parent.object_type()]["attributes"]
                .as_object()
                .ok_or_else(|| invalid("source identity owner attributes missing"))?;
            if !selected_object
                || !local
                || forbidden.len() > 8
                || forbidden.len() != route.forbidden_source_fields.len()
                || forbidden.iter().any(|field| {
                    !direct(field)
                        || *field == source_field
                        || actual.contains(field)
                        || !attributes.get(*field).is_some_and(|attr| {
                            matches!(
                                attr["requirement"].as_str(),
                                Some("optional" | "recommended")
                            )
                        })
                })
                || (attributes.contains_key("uid")
                    && attributes.contains_key("uid_numeric")
                    && forbidden.contains("uid") != forbidden.contains("uid_numeric"))
            {
                return Err(invalid(
                    "source refusals require one to eight distinct optional local members, separate from projection and identity; UID companions must be refused together",
                ));
            }
        }
        if let Some(presence) = &parent_presence
            && !separate_presence
        {
            let described = presence.describe();
            let required = described["at_least_one"]
                .as_array()
                .ok_or_else(|| invalid("identity alternatives missing"))?;
            let expected: BTreeSet<_> = required.iter().filter_map(Value::as_str).collect();
            let admitted: BTreeSet<_> = expected.difference(&forbidden).copied().collect();
            // A repeated owner can have a mandatory identity such as Trace UID
            // without an at-least-one group. Its declared field is still checked
            // by the source plan and the same-root reference verifier.
            let mandatory_identity = route.repeated_local_anchor
                && expected.is_empty()
                && actual
                    .iter()
                    .all(|field| described["fields"][*field]["required"].as_bool() == Some(true));
            if !mandatory_identity && (expected.is_empty() || admitted != actual) {
                return Err(invalid(
                    "reference identities must cover all declared source presence alternatives not explicitly refused",
                ));
            }
        }
        let mut identities = Vec::new();
        let identity_owner = if selected_child { &source } else { &parent };
        for witness in &route.identity {
            let attr = &reference["objects"][identity_owner.object_type()]["attributes"]
                [&witness.source_field];
            if !direct(&witness.source_field)
                || !source_text::scalar(reference, attr)
                || (selected_object && witness.source_field == source_field)
            {
                return Err(invalid(
                    "independent identity requires declared scalar source text",
                ));
            }
            identities.push((
                witness.source_field.to_owned(),
                controls(
                    plan,
                    &route.anchor,
                    &witness.links,
                    rules,
                    true,
                    None,
                    ValueKind::Text,
                )?,
            ));
        }
        if route.repeated_local_anchor
            && !identities
                .iter()
                .all(|(_, chain)| chain.proves_same_root_identity())
        {
            return Err(invalid(
                "repeated local anchors require an original same-root identity binding",
            ));
        }
        let numeric_identity = route
            .uid_numeric_identity
            .as_ref()
            .map(|spec| {
                if (selected_object && matches!(source_field, "uid" | "uid_numeric"))
                    || !route
                        .identity
                        .iter()
                        .any(|identity| identity.source_field == "uid")
                {
                    return Err(invalid(
                        "numeric UID agreement requires independent uid identity",
                    ));
                }
                numeric_identity::Prepared::compile(
                    spec,
                    reference,
                    parent.object_type(),
                    plan,
                    &route.anchor,
                    rules,
                )
            })
            .transpose()?;
        let source_presence = if selected_object {
            None
        } else {
            Some(source_presence::Plan::compile(
                &reference["objects"],
                source.object_type(),
                &[],
            )?)
        };
        let agreement_owner = if selected_child { &parent } else { &source };
        let source_agreements = source_agreement::Plan::compile(
            reference,
            agreement_owner.object_type(),
            &route.source_text_agreements,
        )?;
        let anchor_reference = route
            .anchor_reference
            .as_ref()
            .map(|reference| {
                object_integer::independent(&reference.source, rules)?;
                NativeAnchorReference::compile(
                    plan,
                    &reference.binding,
                    &reference.source,
                    &route.anchor,
                )
            })
            .transpose()?;
        let parent_required =
            reference["classes"][class]["attributes"][path[0]]["requirement"] == "required";
        let child_required = path.get(1).is_some_and(|child| {
            reference["objects"][parent.object_type()]["attributes"][*child]["requirement"]
                == "required"
        });
        Ok(Self {
            kind,
            parent_required,
            child_required,
            source,
            parent,
            parent_presence,
            source_presence,
            source_agreements,
            source_identity: route.source_identity,
            anchor: plan.object_selector(&route.anchor)?,
            repeated_local_anchor: route.repeated_local_anchor,
            anchor_reference,
            constructed_reference: None,
            chain: if local {
                None
            } else {
                Some(controls(
                    plan,
                    &route.anchor,
                    &route.links,
                    rules,
                    false,
                    route.owner_field.as_deref(),
                    kind,
                )?)
            },
            identities,
            forbidden_source_fields: route.forbidden_source_fields.clone(),
            numeric_identity,
            source_field: source_field.to_owned(),
            target_field: field.clone(),
            scoped_targets: route
                .owner_field
                .iter()
                .map(|_| target_path.to_owned())
                .collect(),
            alternate_source_field: None,
        })
    }
    fn validate_source(&self, source: &RawDocument<'_>) -> Result<(), Error> {
        let parents = self.parent.select(source)?;
        let children = self.source.select(source)?;
        if self.parent_required && parents.occurrences.is_empty()
            || self.child_required
                && !parents.occurrences.is_empty()
                && children.occurrences.is_empty()
        {
            return Err(invalid("required source object missing"));
        }
        for occurrence in parents.occurrences {
            self.validate_forbidden(occurrence.value)?;
            if self.source_identity.is_child() {
                self.source_agreements.validate(occurrence.value)?;
            }
            if let Some(numeric) = &self.numeric_identity {
                numeric.validate_source(occurrence.value)?;
            }
            if let Some(presence) = &self.parent_presence {
                presence.validate(occurrence.value)?;
            }
        }
        for occurrence in children.occurrences {
            if !self.source_identity.is_child() {
                self.source_agreements.validate(occurrence.value)?;
            }
            if let Some(presence) = &self.source_presence {
                presence.validate(occurrence.value)?;
            }
            if matches!(self.kind, ValueKind::Integer)
                && occurrence
                    .value
                    .get(&self.source_field)
                    .is_some_and(|value| !value.number().is_some_and(|n| n.is_integer()))
            {
                return Err(invalid(
                    "source integer must be an exact integral JSON number",
                ));
            }
            if matches!(self.kind, ValueKind::Boolean)
                && occurrence
                    .value
                    .get(&self.source_field)
                    .is_some_and(|value| value.boolean().is_none())
            {
                return Err(invalid("source boolean must be a literal boolean"));
            }
        }
        Ok(())
    }
    fn validate_forbidden(&self, owner: RawNode<'_>) -> Result<(), Error> {
        if self
            .forbidden_source_fields
            .iter()
            .any(|field| owner.get(field).is_some())
        {
            return Err(invalid(
                "source member is explicitly unsupported by this reference route",
            ));
        }
        Ok(())
    }
    fn verify_identities(
        &self,
        parent: RawNode<'_>,
        parent_pointer: &str,
        target: &RawDocument<'_>,
        anchor: &str,
        result: &mut AssociationVerification,
    ) -> Result<(), Error> {
        self.validate_forbidden(parent)?;
        let mut supplied = false;
        for (field, chain) in &self.identities {
            if let Some(value) = parent.get(field) {
                supplied = true;
                if self.source_identity.is_selected()
                    && value.string().is_none_or(|text| text.trim().is_empty())
                {
                    return Err(invalid("selected source identity requires nonblank text"));
                }
                let identity = chain.resolve(target, anchor)?;
                if value.string().is_none()
                    || value.string() != identity.value.and_then(|v| v.string())
                {
                    return Err(invalid(
                        "reference identity does not match all supplied source facts",
                    ));
                }
                if self.repeated_local_anchor {
                    let uid = value
                        .string()
                        .ok_or_else(|| invalid("native anchor identity must be text"))?;
                    chain.require_unique_root_identity(target, uid)?;
                }
                for reference in identity.references {
                    result.references.push(ReferenceVerification {
                        source: format!("{}/{field}", parent_pointer),
                        reference,
                        target: identity.pointer.clone(),
                    });
                }
            }
        }
        if self.source_identity.is_selected() && !supplied {
            return Err(invalid("selected source identity evidence missing"));
        }
        if let Some(numeric) = &self.numeric_identity {
            numeric.verify(parent, parent_pointer, target, anchor, result)?;
        }
        Ok(())
    }
    fn verify(
        &self,
        source: &[u8],
        context: &[u8],
        declaration: &AssociationDeclaration,
    ) -> Result<AssociationVerification, Error> {
        let source_sha256 = hash(source);
        let context_sha256 = hash(context);
        if declaration.source_sha256 != source_sha256
            || declaration.context_sha256 != context_sha256
        {
            return Err(invalid("reference association input identities differ"));
        }
        let input = RawDocument::parse(source)?;
        let target = RawDocument::parse(context)?;
        self.validate_source(&input)?;
        let selected = self.source.select(&input)?;
        let anchors = self.anchor.select(&target)?;
        if declaration.pairs.len() != selected.occurrences.len() || selected.occurrences.len() > 1 {
            return Err(invalid(
                "reference association must explicitly pair the selected singleton source",
            ));
        }
        let mut result = AssociationVerification {
            source_field_presence: None,
            source_sha256,
            context_sha256,
            source_class: self.source.class().into(),
            source_vocabulary_sha256: Some(self.source.source_sha256()),
            pairs: Vec::new(),
            parents: Vec::new(),
            target_wrappers: Vec::new(),
            references: Vec::new(),
            reference_chains: Vec::new(),
            target_scope: None,
            parent_reference: None,
            source_absent: selected.absent,
            source_empty_collections: selected.empty_collections,
            target_absent: Vec::new(),
            target_empty_collections: Vec::new(),
            target_unmatched: Vec::new(),
        };
        let Some(source_owner) = selected.occurrences.first() else {
            if self.repeated_local_anchor {
                result.target_unmatched = anchors
                    .occurrences
                    .into_iter()
                    .map(|occurrence| occurrence.pointer)
                    .collect();
                return Ok(result);
            }
            // A missing optional child must not bypass an existing parent's identity.
            // Keep the historical text-only absence contract unchanged.
            let parents = self.parent.select(&input)?;
            for anchor in anchors.occurrences {
                if matches!(self.kind, ValueKind::Boolean | ValueKind::Integer)
                    && let Some(parent) = parents.occurrences.first()
                {
                    self.verify_identities(
                        parent.value,
                        &parent.pointer,
                        &target,
                        &anchor.pointer,
                        &mut result,
                    )?;
                    result.parents.push(OccurrencePair {
                        source: parent.pointer.clone(),
                        target: anchor.pointer.clone(),
                    });
                }
                if match &self.chain {
                    Some(chain) => chain.resolve_optional(&target, &anchor.pointer)?.is_some(),
                    None => true,
                } {
                    return Err(invalid("referenced target has no source owner"));
                }
            }
            return Ok(result);
        };
        let pair = declaration
            .pairs
            .first()
            .ok_or_else(|| invalid("reference association missing"))?;
        if pair.source != source_owner.pointer
            || !anchors.occurrences.iter().any(|a| a.pointer == pair.target)
        {
            return Err(invalid(
                "reference association source or canonical anchor differs",
            ));
        }
        if let Some(reference) = &self.anchor_reference {
            reference.verify(&target, &pair.target)?;
        }
        let parents = self.parent.select(&input)?;
        let parent = parents
            .occurrences
            .first()
            .filter(|p| match self.source_identity {
                ReferenceSourceIdentity::ParentPresence
                | ReferenceSourceIdentity::SelectedChildObject => {
                    source_owner.ancestors == [p.pointer.clone()]
                }
                ReferenceSourceIdentity::SelectedObject
                | ReferenceSourceIdentity::SelectedObjectWithPresence => {
                    source_owner.pointer == p.pointer
                }
            })
            .ok_or_else(|| invalid("reference association source parent differs"))?;
        result.parents.push(OccurrencePair {
            source: parent.pointer.clone(),
            target: pair.target.clone(),
        });
        let identity = if self.source_identity.is_child() {
            source_owner
        } else {
            parent
        };
        self.verify_identities(
            identity.value,
            &identity.pointer,
            &target,
            &pair.target,
            &mut result,
        )?;
        let source_pointer = format!("{}/{}", source_owner.pointer, self.source_field);
        let Some(chain) = &self.chain else {
            result.pairs.push(OccurrencePair {
                source: source_owner.pointer.clone(),
                target: pair.target.clone(),
            });
            result.reference_chains.push(ReferenceChainVerification {
                source: source_pointer,
                anchor: pair.target.clone(),
                references: Vec::new(),
                target: Some(format!("{}/{}", pair.target, self.target_field)),
            });
            return Ok(result);
        };
        let resolved = chain.resolve_optional(&target, &pair.target)?;
        let evidence = match resolved {
            Some(resolved) => {
                let suffix = format!("/{}", self.target_field);
                let owner = resolved
                    .pointer
                    .strip_suffix(&suffix)
                    .ok_or_else(|| invalid("reference target suffix differs"))?;
                result.pairs.push(OccurrencePair {
                    source: source_owner.pointer.clone(),
                    target: owner.into(),
                });
                ReferenceChainVerification {
                    source: source_pointer,
                    anchor: pair.target.clone(),
                    references: resolved.references,
                    target: Some(resolved.pointer),
                }
            }
            None => {
                if source_owner.value.get(&self.source_field).is_some()
                    || self
                        .alternate_source_field
                        .as_deref()
                        .is_some_and(|field| source_owner.value.get(field).is_some())
                {
                    return Err(invalid("present source value requires a target reference"));
                }
                result.source_absent.push(source_pointer.clone());
                ReferenceChainVerification {
                    source: source_pointer,
                    anchor: pair.target.clone(),
                    references: Vec::new(),
                    target: None,
                }
            }
        };
        result.reference_chains.push(evidence);
        Ok(result)
    }
}
