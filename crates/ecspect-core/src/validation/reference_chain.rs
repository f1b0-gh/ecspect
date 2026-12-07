//! Declared reference chains retain source applicability and original ownership.
//! Target constraints and complete publication validation remain separate gates.
use super::projection_domains::OwnerValueKind;
use crate::{
    Error,
    model::relations::ValueType,
    raw_document::{Kind, RawDocument, RawNode},
    validation::{NativeObjectSelector, ValidationPlan},
};

struct Hop {
    pub reference: String,
    pub authorities: Vec<super::references::SourceAuthority>,
    pub owner: NativeObjectSelector,
    pub field: Option<Vec<String>>,
    pub scope: Option<(String, String)>,
}
pub struct NativeReferenceChain {
    anchor: NativeObjectSelector,
    hops: Vec<Hop>,
    owner_field: Option<String>,
}
pub struct ResolvedNativeReference<'a> {
    pub pointer: String,
    pub value: Option<RawNode<'a>>,
    pub references: Vec<String>,
}
/// A named original-context reference must select the same canonical anchor.
/// This checks source authority and occurrence identity, not complete publication.
pub struct NativeAnchorReference {
    source_pointer: String,
    authorities: Vec<super::references::SourceAuthority>,
    anchor: NativeObjectSelector,
}
impl NativeAnchorReference {
    pub fn compile(
        plan: &ValidationPlan,
        binding: &str,
        source: &str,
        anchor: &str,
    ) -> Result<Self, Error> {
        if binding.is_empty()
            || binding.len() > 256
            || binding.chars().any(char::is_control)
            || source.len() > 1024
            || !plan.occurrence_scalar(source, true)
        {
            return Err(invalid(
                "anchor reference requires a current bounded scalar text source",
            ));
        }
        let authorities = plan.check_reference_target(binding, source, anchor, None, false)?;
        if authorities
            .iter()
            .any(|authority| !authority.is_unconditional_scalar_string(source))
        {
            return Err(invalid(
                "anchor reference requires an unconditional scalar source path",
            ));
        }
        Ok(Self {
            source_pointer: super::reference_ownership::field_pointer(source)?,
            authorities,
            anchor: plan.object_selector(anchor)?,
        })
    }

    pub fn verify(&self, document: &RawDocument<'_>, selected: &str) -> Result<(), Error> {
        if !self
            .anchor
            .select(document)?
            .occurrences
            .iter()
            .any(|owner| owner.pointer == selected)
        {
            return Err(invalid(
                "anchor reference target is not a canonical selected owner",
            ));
        }
        let mut active = false;
        for authority in &self.authorities {
            match authority.authorizes(document.root(), &self.source_pointer, selected) {
                Some(true) => active = true,
                Some(false) => {
                    return Err(invalid(
                        "original context reference selects a different anchor",
                    ));
                }
                None => (),
            }
        }
        if !active {
            return Err(invalid(
                "original context anchor reference is absent or inactive",
            ));
        }
        Ok(())
    }

    /// Resolve the original reference through its compiled occurrence authority.
    pub(crate) fn resolve<'a>(&self, document: &'a RawDocument<'_>) -> Result<&'a str, Error> {
        let pointer = super::resolve_pointer(document.root(), &self.source_pointer)
            .and_then(|value| value.string())
            .ok_or_else(|| invalid("original context anchor reference requires a string"))?;
        self.verify(document, pointer)?;
        Ok(pointer)
    }
}
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
fn member(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 256
        && !name.contains('.')
        && !name.chars().any(char::is_control)
}
fn token(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}
fn read_field<'a>(mut node: RawNode<'a>, path: &[String]) -> Result<Option<RawNode<'a>>, Error> {
    for field in path {
        if node.kind() != Kind::Object {
            return Err(invalid(
                "reference field path requires object intermediates",
            ));
        }
        let Some(child) = node.get(field) else {
            return Ok(None);
        };
        node = child;
    }
    Ok(Some(node))
}
impl NativeReferenceChain {
    pub(crate) fn proves_same_root_identity(&self) -> bool {
        matches!(self.hops.as_slice(), [hop]
            if hop.field.is_some()
                && hop.scope.is_none()
                && !hop.authorities.is_empty()
                && hop.authorities.iter().all(super::references::SourceAuthority::is_same_root))
    }

    /// Check uniqueness across all selected native owners, including owners
    /// outside the destination association. Inspect each occurrence once.
    pub(crate) fn require_unique_root_identity(
        &self,
        document: &RawDocument<'_>,
        value: &str,
    ) -> Result<(), Error> {
        let [hop] = self.hops.as_slice() else {
            return Err(invalid(
                "unique root identity requires one native reference",
            ));
        };
        let field = hop
            .field
            .as_deref()
            .ok_or_else(|| invalid("unique root identity requires a native scalar field"))?;
        let mut found = false;
        for owner in hop.owner.select(document)?.occurrences {
            if read_field(owner.value, field)?.and_then(|node| node.string()) != Some(value) {
                continue;
            }
            if found {
                return Err(invalid("repeated native owner identity is ambiguous"));
            }
            found = true;
        }
        if found {
            Ok(())
        } else {
            Err(invalid("native owner identity is missing"))
        }
    }

    /// Projection writers may not turn an active source declaration inactive,
    /// including by filling an originally absent discriminator of an untagged route.
    pub(crate) fn source_condition_fields(&self) -> Vec<String> {
        self.hops
            .iter()
            .flat_map(|hop| &hop.authorities)
            .flat_map(super::references::SourceAuthority::condition_fields)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    fn new(
        anchor: NativeObjectSelector,
        hops: Vec<Hop>,
        owner_field: Option<String>,
    ) -> Result<Self, Error> {
        if owner_field.as_deref().is_some_and(|field| !member(field)) {
            return Err(invalid("owner projection requires a bounded direct field"));
        }
        if hops.is_empty() || hops.len() > 8 {
            return Err(invalid("reference chain requires one to eight hops"));
        }
        for (index, hop) in hops.iter().enumerate() {
            if !member(&hop.reference)
                || hop.field.is_some() != (index + 1 == hops.len() && owner_field.is_none())
                || hop.field.as_ref().is_some_and(|path| {
                    path.is_empty() || path.len() > 8 || path.iter().any(|field| !member(field))
                })
                || hop.scope.as_ref().is_some_and(|(field, value)| {
                    field.len() > 1024
                        || field.split('.').count() > 8
                        || !field.split('.').all(member)
                        || value.is_empty()
                        || value.len() > 1024
                        || value.chars().any(char::is_control)
                })
            {
                return Err(invalid(
                    "bounded direct members and a terminal field required",
                ));
            }
        }
        Ok(Self {
            anchor,
            hops,
            owner_field,
        })
    }
    pub fn resolve<'a>(
        &self,
        document: &'a RawDocument<'_>,
        anchor: &str,
    ) -> Result<ResolvedNativeReference<'a>, Error> {
        self.resolve_optional(document, anchor)?
            .ok_or_else(|| invalid("reference chain member is absent"))
    }
    /// Missing reference members remain absent; null and malformed pointers refuse.
    pub fn resolve_optional<'a>(
        &self,
        document: &'a RawDocument<'_>,
        anchor: &str,
    ) -> Result<Option<ResolvedNativeReference<'a>>, Error> {
        let start = self
            .anchor
            .select(document)?
            .occurrences
            .into_iter()
            .find(|owner| owner.pointer == anchor)
            .ok_or_else(|| invalid("reference chain anchor is not a selected native owner"))?;
        let mut current = start.value;
        let mut location = start.pointer;
        let mut visited = vec![location.clone()];
        let mut references = Vec::with_capacity(self.hops.len());
        for (index, hop) in self.hops.iter().enumerate() {
            let Some(reference) = current.get(&hop.reference) else {
                return Ok(None);
            };
            let pointer = reference
                .string()
                .filter(|pointer| pointer.len() <= 4096)
                .ok_or_else(|| invalid("bounded scalar reference required"))?;
            let source_pointer = format!("{}/{}", location, token(&hop.reference));
            let mut active = false;
            for authority in &hop.authorities {
                match authority.authorizes(document.root(), &source_pointer, pointer) {
                    Some(true) => active = true,
                    Some(false) => {
                        return Err(invalid(
                            "native reference ownership is not established in original context",
                        ));
                    }
                    None => (),
                }
            }
            if !active {
                return Err(invalid(
                    "named native reference binding is inactive at this occurrence",
                ));
            }
            let suffix = hop.field.as_deref().map(|path| {
                path.iter()
                    .map(|field| format!("/{}", token(field)))
                    .collect::<String>()
            });
            let owner_pointer = match &suffix {
                Some(suffix) => pointer.strip_suffix(suffix).ok_or_else(|| {
                    invalid("reference does not name the declared terminal field")
                })?,
                None => pointer,
            };
            let target = hop
                .owner
                .select(document)?
                .occurrences
                .into_iter()
                .find(|owner| owner.pointer == owner_pointer)
                .ok_or_else(|| invalid("reference is not a canonical selected native owner"))?;
            if let Some((field, expected)) = &hop.scope
                && super::lookup(target.value, field)
                    .ok()
                    .flatten()
                    .and_then(|value| value.string())
                    != Some(expected.as_str())
            {
                return Err(invalid("referenced owner has another or missing role"));
            }
            references.push(source_pointer);
            if let Some(field) = &hop.field {
                return Ok(Some(ResolvedNativeReference {
                    pointer: pointer.into(),
                    value: read_field(target.value, field)?,
                    references,
                }));
            }
            if visited.contains(&target.pointer) {
                return Err(invalid("reference chain revisits an owner"));
            }
            if index + 1 == self.hops.len()
                && let Some(field) = &self.owner_field
            {
                return Ok(Some(ResolvedNativeReference {
                    pointer: format!("{}/{}", target.pointer, token(field)),
                    value: target.value.get(field),
                    references,
                }));
            }
            visited.push(target.pointer.clone());
            current = target.value;
            location = target.pointer;
        }
        Err(invalid("reference chain has no terminal field"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct NativeReferenceLink {
    pub binding: String,
    pub reference: String,
    pub owner: String,
    /// Terminal direct member for text chains; numeric chains also admit a bounded
    /// dotted object path declared by the exact named reference binding.
    pub field: Option<String>,
    /// Exact text discriminator within the selected owner, using a bounded
    /// structural path when the role is nested.
    pub scope: Option<(String, String)>,
    /// Select this edge's unique target path from declared native alternatives.
    /// False retains the single-target contract. True requires multiple targets
    /// and does not waive predicates, ownership or whole-event validation.
    #[serde(default, skip_serializing_if = "is_false")]
    pub select_alternative: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

impl NativeReferenceChain {
    /// Compile native source/ownership authority and bounded target owner selectors.
    /// Source identity, lifecycle and whole-document validation remain caller obligations.
    pub fn compile(
        plan: &ValidationPlan,
        anchor: &str,
        links: &[NativeReferenceLink],
    ) -> Result<Self, Error> {
        Self::compile_target(plan, anchor, links, None, ValueType::String)
    }
    /// Compile a field-reference chain whose terminal authority declares a number.
    /// Raw numeric tokens remain exact. This checks reference source authority and
    /// ownership, not the resolved value's range, integrality or whole-event validity.
    /// A bounded dotted terminal path stays inside the selected owner and may
    /// traverse objects only, never arrays or dictionary entry selection.
    /// Text and numeric authorities are never interchangeable.
    pub fn compile_number(
        plan: &ValidationPlan,
        anchor: &str,
        links: &[NativeReferenceLink],
    ) -> Result<Self, Error> {
        Self::compile_target(plan, anchor, links, None, ValueType::Number)
    }
    /// Follow exact object bindings, then select one declared scalar text member.
    /// The object reference retains its authority and is never treated as a field reference.
    pub fn compile_owner_field(
        plan: &ValidationPlan,
        anchor: &str,
        links: &[NativeReferenceLink],
        field: &str,
    ) -> Result<Self, Error> {
        Self::compile_owner_member(plan, anchor, links, field, OwnerValueKind::Text)
    }
    /// Follow exact object bindings and select a declared boolean member.
    /// No text/number coercion or field-reference authority is introduced.
    /// Resolution preserves raw values; callers must still validate the document
    /// and the projected scalar before publication.
    pub fn compile_owner_boolean(
        plan: &ValidationPlan,
        anchor: &str,
        links: &[NativeReferenceLink],
        field: &str,
    ) -> Result<Self, Error> {
        Self::compile_owner_member(plan, anchor, links, field, OwnerValueKind::Boolean)
    }
    /// Follow exact object bindings and select a declared integer member.
    /// This admits the destination domain, not the resolved value or publication.
    /// Raw numeric tokens remain exact; range checks belong to native validation.
    pub fn compile_owner_integer(
        plan: &ValidationPlan,
        anchor: &str,
        links: &[NativeReferenceLink],
        field: &str,
    ) -> Result<Self, Error> {
        Self::compile_owner_member(plan, anchor, links, field, OwnerValueKind::Integer)
    }
    fn compile_owner_member(
        plan: &ValidationPlan,
        anchor: &str,
        links: &[NativeReferenceLink],
        field: &str,
        kind: OwnerValueKind,
    ) -> Result<Self, Error> {
        if !member(field) || links.iter().any(|link| link.field.is_some()) {
            return Err(invalid(
                "owner projection requires object-only reference hops",
            ));
        }
        let terminal = links
            .last()
            .ok_or_else(|| invalid("owner reference is missing"))?;
        if !plan.reference_owner_value(&terminal.owner, field, terminal.scope.as_ref(), kind) {
            return Err(invalid(match kind {
                OwnerValueKind::Text => "owner projection requires a declared scalar text field",
                OwnerValueKind::Integer => {
                    "owner projection requires a declared scalar integer field"
                }
                OwnerValueKind::Boolean => {
                    "owner projection requires a declared scalar boolean field"
                }
            }));
        }
        Self::compile_target(
            plan,
            anchor,
            links,
            Some(field.to_owned()),
            ValueType::String,
        )
    }
    fn compile_target(
        plan: &ValidationPlan,
        anchor: &str,
        links: &[NativeReferenceLink],
        owner_field: Option<String>,
        terminal_type: ValueType,
    ) -> Result<Self, Error> {
        if links.is_empty() || links.len() > 8 {
            return Err(Error::Invalid(
                "reference chain requires one to eight hops".into(),
            ));
        }
        let mut current = anchor;
        let mut hops = Vec::with_capacity(links.len());
        for link in links {
            let field = link
                .field
                .as_ref()
                .map(|field| {
                    if terminal_type == ValueType::Number {
                        if field.len() > 1024 {
                            return Err(invalid("numeric reference field path exceeds bounds"));
                        }
                        Ok(field.split('.').map(str::to_owned).collect())
                    } else if member(field) {
                        Ok(vec![field.clone()])
                    } else {
                        Err(invalid("text reference requires a bounded direct field"))
                    }
                })
                .transpose()?;
            let source = format!("{current}.{}", link.reference);
            let target = match &link.field {
                Some(field) => format!("{}.{field}", link.owner),
                None => link.owner.clone(),
            };
            let authorities = plan.check_reference_target(
                &link.binding,
                &source,
                &target,
                link.field.as_ref().map(|_| terminal_type),
                link.select_alternative,
            )?;
            hops.push(Hop {
                reference: link.reference.clone(),
                authorities,
                owner: plan.object_selector(&link.owner)?,
                field,
                scope: link.scope.clone(),
            });
            current = &link.owner;
        }
        Self::new(plan.object_selector(anchor)?, hops, owner_field)
    }
}
