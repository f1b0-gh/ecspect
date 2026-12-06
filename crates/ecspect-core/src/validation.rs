//! Reusable native FieldSchema constraints. Unsupported grammar is refused at
//! compilation. This field plan alone does not certify an event class/publication.
pub(crate) mod selection;
pub use selection::{
    DefinitionSource, EmbeddedAuthority, Selection, SemanticStatus, SourceDiagnostic,
    ValidationPlan, ValidationReport,
};
mod conditional;
mod dates;
pub(crate) mod domain;
mod ecs_event;
mod environment;
mod events;
mod flat_keys;
pub use events::EventPlan;
pub use flat_keys::{CompatibleValidation, PreparedValidation};
mod records;
pub use records::RecordPlan;
mod requirements;
pub use requirements::RequirementsPlan;
pub(crate) mod geo;
mod graphs;
mod json_text;
mod linked_record_domains;
pub(crate) use linked_record_domains::LinkedRecordValue;
mod object_selection;
mod observable_projection;
mod observable_references;
mod occurrence;
pub use object_selection::{NativeObjectOccurrence, NativeObjectSelection, NativeObjectSelector};
mod owned_selection;
mod presence;
mod projection_domains;
mod reference_mirrors;
mod reference_ownership;
pub(crate) use reference_ownership::resolve as resolve_pointer;
mod references;
pub(crate) use observable_references::ReferenceContext;
pub use observable_references::{ReferencePlan, ReferenceReport, ReferenceValue};
pub(crate) use references::ReferenceInsertionPlan;
mod representation;
mod routes;
mod source;
mod tree_mirrors;
mod tree_value_scope;
mod trees;
use representation::Representation;
pub(crate) use trees::TreeConstruction;
pub(crate) mod mapping_shape;
pub use mapping_shape::{MappingCardinality, MappingField, MappingRepresentation, MappingShape};
pub(crate) mod lexical;
mod links;
pub use links::{NativeLinkedRecord, NativeRecordLinkGroups, NativeRecordLinkIndex};
mod values;
use crate::{
    Error,
    compatibility::Compatibility,
    ecs::EcsReference,
    model::{
        definitions::{FieldDef, ObjectDef},
        fields::{Cardinality, FieldRule, FieldSchema},
    },
    raw_document::{KeyBoundary, Kind, RawDocument, RawNode},
};
use conditional::Variant;
use domain::{Domain, Literal, decimal};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use values::ValueDependencyPlan;

pub struct SchemaCompiler {
    reference: EcsReference,
    extensions: BTreeMap<String, FieldDef>,
    lexical: lexical::Registry,
    field_policy: source::Policy,
}
/// A reusable component that checks its declared field constraints and relations.
///
/// This plan does not add checks for every other ECS field in the input. Use
/// [`ValidationPlan`] for a complete selection and [`crate::dataset::DatasetPlan`]
/// for admission tied to a source contract. Neither proves producer semantics
/// or confirms publication to a destination.
pub struct SchemaPlan {
    body: Body,
    json_text: Vec<json_text::Source>,
    environment: Vec<environment::Binding>,
    graphs: Vec<graphs::Graph>,
    links: Vec<links::Collection>,
    references: Vec<references::Reference>,
    trees: Vec<trees::Tree>,
}
impl SchemaPlan {
    fn covers_exact_json_value(&self, path: &str) -> bool {
        self.json_text
            .iter()
            .any(|source| source.covers_exact_json_value(path))
    }
    fn covers_exact_json_object(&self, path: &str) -> bool {
        self.json_text
            .iter()
            .any(|source| source.covers_exact_json_object(path))
    }

    /// Conservative coverage for identity migration: unconditional native fields
    /// only. Conditional/variant-only and raw representations are not proof.
    fn covers_native_field(&self, path: &str) -> bool {
        fn covered(body: &Body, path: &str) -> bool {
            body.fields.iter().any(|(name, field)| {
                field.native_predicate
                    && (name == path
                        || path
                            .strip_prefix(name)
                            .and_then(|s| s.strip_prefix('.'))
                            .zip(field.body.as_ref())
                            .is_some_and(|(rest, child)| covered(child, rest)))
            })
        }
        covered(&self.body, path)
    }
}
#[derive(Debug, Serialize)]
pub struct Diagnostic {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}
#[derive(Default)]
struct Body {
    fields: BTreeMap<String, Field>,
    any_of: Vec<Vec<String>>,
    one_of: Vec<Vec<String>>,
    not_together: Vec<Vec<String>>,
    dependencies: BTreeMap<String, Vec<Vec<String>>>,
    variants: Vec<Variant>,
    when_present: Vec<(String, Body)>,
    value_dependencies: Vec<ValueDependencyPlan>,
    forbidden: Vec<ForbiddenField>,
}
struct ForbiddenField {
    path: String,
    key_boundary: KeyBoundary,
}
struct Field {
    kind: &'static str,
    key_boundary: KeyBoundary,
    dictionary_parent: bool,
    required: bool,
    selector: bool,
    native_predicate: bool,
    raw_slot: bool,
    value_refinement: bool,
    predicate_owner: bool,
    cardinality: Cardinality,
    representation: Representation,
    lexical: Option<std::sync::Arc<lexical::Rule>>,
    shape: Shape,
    domain: Domain,
    minimum: Option<crate::json_number::ExactDecimal>,
    maximum: Option<crate::json_number::ExactDecimal>,
    min_length: Option<u64>,
    max_length: Option<u64>,
    min_items: Option<u64>,
    max_items: Option<u64>,
    values: Vec<Literal>,
    contains: Option<Vec<Literal>>,
    body: Option<Body>,
    counts: Vec<occurrence::CaseCount>,
    presence: Option<std::sync::Arc<presence::Selection>>,
    owns_presence: bool,
}
#[derive(PartialEq)]
enum Shape {
    Scalar,
    Array,
    Either,
}
fn invalid(path: &str, reason: &str) -> Error {
    Error::Invalid(format!("{path}: {reason}"))
}
fn full(prefix: &str, relative: &str) -> String {
    if prefix.is_empty() {
        relative.into()
    } else {
        format!("{prefix}.{relative}")
    }
}
fn pointer(prefix: &str, route: &str) -> String {
    let mut path = prefix.to_string();
    for part in route.split('.') {
        path.push('/');
        path.push_str(&part.replace('~', "~0").replace('/', "~1"));
    }
    path
}
fn diagnostic(out: &mut Vec<Diagnostic>, code: &'static str, path: &str, message: &str) {
    out.push(Diagnostic {
        code,
        path: path.into(),
        message: message.into(),
    });
}
impl SchemaCompiler {
    pub(crate) fn observable_fields(&self) -> crate::observables::NativeFields<'_> {
        crate::observables::NativeFields {
            native: &self.reference,
            additive: &self.extensions,
        }
    }
    /// Load the pinned ECS/policy once and admit custom definitions before use.
    pub fn new(objects: BTreeMap<String, ObjectDef>) -> Result<Self, Error> {
        let checker = Compatibility::load()?;
        let findings = checker.check_objects(&objects);
        if !findings.is_empty() {
            return Err(invalid(
                "objects",
                &format!("invalid custom definitions: {findings:?}"),
            ));
        }
        Ok(Self {
            reference: checker.into_reference(),
            lexical: lexical::Registry::load()?,
            field_policy: source::Policy::load()?,
            extensions: objects
                .into_values()
                .flat_map(|o| o.fields.into_iter().map(|f| (f.path.clone(), f)))
                .collect(),
        })
    }
    pub fn compile(&self, schema: FieldSchema) -> Result<SchemaPlan, Error> {
        if schema.format_version != 1 || schema.fields.is_empty() {
            return Err(invalid(
                "schema",
                "format 1 and nonempty explicit fields required",
            ));
        }
        dates::check(&schema)?;
        let json_text = json_text::compile(self, &schema)?;
        let environment = environment::compile(self, &schema)?;
        let graphs = graphs::compile(self, &schema)?;
        let links = links::compile(self, &schema)?;
        let references = references::compile(self, &schema)?;
        let trees = trees::compile(self, &schema)?;
        let mut scope = CompileScope::default();
        let fields = self.fields("", schema.fields, &mut scope)?;
        let mut body = Body {
            fields,
            any_of: schema.any_of,
            one_of: schema.one_of,
            not_together: schema.not_together,
            dependencies: schema.dependent_any_of,
            ..Body::default()
        };
        body.check_groups("")?;
        if let Some(variant) = schema.variant {
            body.variants
                .push(self.variant("", variant, &body, &scope)?);
        }
        let variants = self.value_variants("", schema.value_variants, &body, &scope)?;
        body.variants.extend(variants);
        body.when_present = self.presence_conditions(schema.if_present, &body, &scope)?;
        body.value_dependencies = values::compile(schema.dependent_values, &body)?;
        Ok(SchemaPlan {
            body,
            json_text,
            environment,
            graphs,
            links,
            references,
            trees,
        })
    }
    fn checked_route(
        &self,
        prefix: &str,
        relative: &str,
        scope: &CompileScope,
    ) -> Result<String, Error> {
        let path = full(prefix, relative);
        if relative.split('.').any(str::is_empty) {
            return Err(invalid(&path, "empty field route"));
        }
        let mut ancestor = prefix.to_string();
        let parts: Vec<_> = relative.split('.').collect();
        for part in &parts[..parts.len() - 1] {
            ancestor = full(&ancestor, part);
            if scope.arrays.contains(&ancestor)
                || self.reference.fields.get(&ancestor).is_some_and(|f| {
                    f.many && matches!(f.kind.as_str(), "object" | "nested" | "flattened")
                })
            {
                return Err(invalid(
                    &path,
                    "declare array owners and per-element fields explicitly",
                ));
            }
        }
        Ok(path)
    }
    fn fields(
        &self,
        prefix: &str,
        rules: BTreeMap<String, FieldRule>,
        scope: &mut CompileScope,
    ) -> Result<BTreeMap<String, Field>, Error> {
        presence::markers(&rules)?;
        scope.collect_arrays(prefix, &rules);
        rules
            .into_iter()
            .map(|(relative, rule)| {
                let path = self.checked_route(prefix, &relative, scope)?;
                if !scope.seen.insert(path.clone()) {
                    return Err(invalid(&path, "duplicate field route"));
                }
                Ok((relative, self.field(&path, rule, scope)?))
            })
            .collect()
    }
    fn field(&self, path: &str, rule: FieldRule, scope: &mut CompileScope) -> Result<Field, Error> {
        let (kind, many, allowed) = if let Some(kind) = self.source_kind(path, &rule)? {
            (kind, false, &[][..])
        } else if let Some(native) = self.reference.fields.get(path) {
            (native.kind.as_str(), native.many, native.values.as_slice())
        } else if let Some(custom) = self.extensions.get(path) {
            (
                custom.kind.as_str(),
                false,
                custom.allowed_values.as_slice(),
            )
        } else {
            let prefix = format!("{path}.");
            if self
                .reference
                .fields
                .range(prefix.clone()..)
                .next()
                .is_some_and(|(p, _)| p.starts_with(&prefix))
                || self
                    .extensions
                    .range(prefix.clone()..)
                    .next()
                    .is_some_and(|(p, _)| p.starts_with(&prefix))
            {
                ("object", false, &[][..])
            } else {
                return Err(invalid(path, "unknown ECS/custom field"));
            }
        };
        let kind = mapping_shape::retained_kind(kind)
            .ok_or_else(|| invalid(path, "unsupported retained native type"))?;
        if kind == "flattened" && !self.reference.fields.contains_key(path) {
            return Err(invalid(path, "flattened objects require a native parent"));
        }
        let representation = self.representation(path, kind, many, allowed, &rule)?;
        let key_boundary = match kind {
            "json" => KeyBoundary::Opaque,
            "flattened" => KeyBoundary::Dictionary,
            "object"
                if self
                    .reference
                    .fields
                    .get(path)
                    .is_some_and(|field| field.object_type.as_deref() == Some("keyword")) =>
            {
                KeyBoundary::Dictionary
            }
            "object" | "nested" => KeyBoundary::Structural,
            _ => KeyBoundary::Leaf,
        };
        let dictionary_parent = rule.flattened_value.is_some();
        let domain = if kind == "geo_point" {
            Domain::GeoPoint(Box::new(geo::Geo::new()?))
        } else {
            Domain::from_kind(kind).ok_or_else(|| invalid(path, "unsupported native type"))?
        };
        let lexical = rule
            .lexical
            .as_ref()
            .map(|kind| self.lexical.get(kind))
            .transpose()?;
        if lexical.is_some() && !domain.is_string() {
            return Err(invalid(
                path,
                "lexical constraints require a native string domain",
            ));
        }
        let object = domain.is_object();
        let presence = presence::compile(path, &rule, object)?;
        let owns_presence = presence.is_some();
        let predicate_owner = rule.cardinality == Cardinality::Scalar
            && rule.variant.is_none()
            && rule.raw_type.is_none();
        let value_refinement = rule.raw_type.is_none()
            && rule.flattened_value.is_none()
            && !matches!(kind, "object" | "nested" | "json");
        let native_predicate =
            rule.raw_type.is_none() && rule.flattened_value.is_none() && kind != "flattened";
        let selector = native_predicate
            && matches!(kind, "keyword" | "constant_keyword")
            && rule.cardinality == Cardinality::Scalar;
        if many && rule.cardinality == Cardinality::Scalar {
            return Err(invalid(path, "ECS requires an array"));
        }
        if rule.cardinality == Cardinality::ScalarOrArray
            && (!object || many || rule.min_items.is_some() || rule.max_items.is_some())
        {
            return Err(invalid(
                path,
                "scalar_or_array requires a non-native-array object without collection bounds",
            ));
        }
        let shape = if rule.cardinality == Cardinality::ScalarOrArray
            || (!object && !many && rule.cardinality == Cardinality::Native)
        {
            Shape::Either
        } else if many || rule.cardinality == Cardinality::Array {
            Shape::Array
        } else {
            Shape::Scalar
        };
        let counts = occurrence::counts(path, &rule, object, shape != Shape::Scalar)?;
        if rule
            .min_items
            .zip(rule.max_items)
            .is_some_and(|(a, b)| a > b)
            || rule
                .min_length
                .zip(rule.max_length)
                .is_some_and(|(a, b)| a > b)
            || (shape == Shape::Scalar && (rule.min_items.is_some() || rule.max_items.is_some()))
        {
            return Err(invalid(path, "invalid collection/string bounds"));
        }
        if !domain.nonempty_integer_domain(rule.minimum.as_ref(), rule.maximum.as_ref())? {
            return Err(invalid(
                path,
                "bounds leave no integer in the native domain",
            ));
        }
        let minimum = rule.minimum.as_ref().map(decimal).transpose()?;
        let maximum = rule.maximum.as_ref().map(decimal).transpose()?;
        if minimum
            .as_ref()
            .zip(maximum.as_ref())
            .is_some_and(|(a, b)| a > b)
            || (!domain.is_numeric() && (minimum.is_some() || maximum.is_some()))
            || (!domain.is_string() && (rule.min_length.is_some() || rule.max_length.is_some()))
        {
            return Err(invalid(
                path,
                "constraints conflict with native type or bounds",
            ));
        }
        let values = rule
            .allowed_values
            .iter()
            .map(Literal::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        if rule.allowed_values.iter().zip(&values).any(|(source, v)| {
            !domain.source_valid(source) || (!allowed.is_empty() && !v.in_strings(allowed))
        }) {
            return Err(invalid(path, "enum conflicts with native type/vocabulary"));
        }
        let values = if values.is_empty() {
            allowed.iter().cloned().map(Literal::String).collect()
        } else {
            values
        };
        let contains = rule
            .contains_any
            .as_ref()
            .map(|v| {
                v.iter()
                    .map(Literal::from_value)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        if let Some(required) = &contains
            && (object
                || rule.date_pair
                || rule.keyword_tuple.is_some()
                || rule.contains_any.as_ref().is_some_and(|values| {
                    values.iter().any(|v| {
                        !(v.is_string() || v.is_boolean() || v.is_number())
                            || !domain.source_valid(v)
                    })
                })
                || required.is_empty()
                || required.iter().enumerate().any(|(i, v)| {
                    !domain.literal_valid(v)
                        || required[..i].contains(v)
                        || (!values.is_empty() && !values.contains(v))
                }))
        {
            return Err(invalid(
                path,
                "contains_any requires unique compatible primitive values",
            ));
        }
        let body = if object {
            if !values.is_empty() {
                return Err(invalid(path, "scalar enum on object"));
            }
            let mut body = Body {
                fields: self.fields(path, rule.fields, scope)?,
                any_of: rule.any_of,
                one_of: rule.one_of,
                not_together: rule.not_together,
                dependencies: rule.dependent_any_of,
                forbidden: self.forbidden(path, rule.forbidden, scope)?,
                ..Body::default()
            };
            body.check_groups(path)?;
            if let Some(variant) = rule.variant {
                body.variants
                    .push(self.variant(path, variant, &body, scope)?);
            }
            body.value_dependencies = values::compile(rule.dependent_values, &body)?;
            let variants = self.value_variants(path, rule.value_variants, &body, scope)?;
            body.variants.extend(variants);
            Some(body)
        } else {
            if !rule.dependent_values.is_empty()
                || rule.variant.is_some()
                || !rule.value_variants.is_empty()
                || !rule.forbidden.is_empty()
                || !rule.fields.is_empty()
                || !rule.any_of.is_empty()
                || !rule.one_of.is_empty()
                || !rule.not_together.is_empty()
                || !rule.dependent_any_of.is_empty()
            {
                return Err(invalid(path, "object constraints on scalar"));
            }
            None
        };
        Ok(Field {
            kind,
            key_boundary,
            dictionary_parent,
            required: rule.required,
            selector,
            native_predicate,
            raw_slot: rule.raw_type.is_some(),
            value_refinement,
            predicate_owner,
            cardinality: rule.cardinality,
            representation,
            lexical,
            shape,
            domain,
            minimum,
            maximum,
            min_length: rule.min_length,
            max_length: rule.max_length,
            min_items: rule.min_items,
            max_items: rule.max_items,
            values,
            contains,
            counts,
            presence,
            owns_presence,
            body,
        })
    }
}
fn lookup<'a>(mut node: RawNode<'a>, path: &str) -> Result<Option<RawNode<'a>>, ()> {
    for part in path.split('.') {
        if node.kind() != Kind::Object {
            return Err(());
        }
        let Some(child) = node.get(part) else {
            return Ok(None);
        };
        node = child;
    }
    Ok(Some(node))
}
impl Body {
    fn check_groups(&self, path: &str) -> Result<(), Error> {
        for groups in [&self.any_of, &self.one_of, &self.not_together]
            .into_iter()
            .chain(self.dependencies.values())
        {
            for group in groups {
                let names: BTreeSet<_> = group.iter().collect();
                if group.is_empty()
                    || names.len() != group.len()
                    || group
                        .iter()
                        .any(|p| values::scalar_field(self, p).is_none())
                {
                    return Err(invalid(
                        path,
                        "presence groups require unique declared paths through common scalar owners",
                    ));
                }
            }
        }
        for groups in [&self.one_of, &self.not_together] {
            let mut seen = BTreeSet::new();
            if groups
                .iter()
                .any(|group| !seen.insert(group.iter().collect::<BTreeSet<_>>()))
            {
                return Err(invalid(path, "duplicate exclusive/prohibited group"));
            }
        }
        if self.not_together.iter().any(|group| group.len() < 2) {
            return Err(invalid(path, "not_together requires at least two fields"));
        }
        if self
            .dependencies
            .iter()
            .any(|(p, g)| values::scalar_field(self, p).is_none() || g.is_empty())
        {
            return Err(invalid(
                path,
                "dependency needs a declared trigger and alternatives",
            ));
        }
        Ok(())
    }
    fn validate(&self, node: RawNode<'_>, path: &str, out: &mut Vec<Diagnostic>) {
        self.validate_presence(node, path, out, None);
    }

    fn validate_presence(
        &self,
        node: RawNode<'_>,
        path: &str,
        out: &mut Vec<Diagnostic>,
        fresh_root: Option<&str>,
    ) {
        if node.kind() != Kind::Object {
            diagnostic(out, "type", path, "expected object");
            return;
        }
        for (relative, field) in &self.fields {
            let pointer = pointer(path, relative);
            match lookup(node, relative) {
                Ok(Some(value)) => {
                    field.validate(value, &pointer, out);
                    if field.required && field.presence.is_some() && !self.present(node, relative) {
                        diagnostic(
                            out,
                            "required",
                            &pointer,
                            "required source occurrence missing",
                        );
                    }
                }
                Ok(None) if field.required => {
                    diagnostic(out, "required", &pointer, "required field missing")
                }
                Err(()) => diagnostic(out, "type", &pointer, "field ancestor must be an object"),
                _ => {}
            }
        }
        for (name, field) in &self.fields {
            if field.owns_presence
                && let Some(selection) = &field.presence
            {
                selection.check(node, name, path, out);
            }
        }
        for forbidden in &self.forbidden {
            let forbidden = &forbidden.path;
            match lookup(node, forbidden) {
                Ok(Some(_)) => diagnostic(
                    out,
                    "forbidden",
                    &pointer(path, forbidden),
                    "field forbidden in this branch",
                ),
                Err(()) => diagnostic(
                    out,
                    "type",
                    &pointer(path, forbidden),
                    "field ancestor must be an object",
                ),
                _ => {}
            }
        }
        for dependency in &self.value_dependencies {
            dependency.validate(self, node, path, out);
        }
        for (trigger, body) in &self.when_present {
            if self.present(node, trigger) {
                body.validate(node, path, out);
            }
        }
        for variant in &self.variants {
            variant.validate(node, path, out, fresh_root);
        }
        let present = |p: &String| self.present(node, p);
        let matches =
            |groups: &[Vec<String>]| groups.iter().filter(|g| g.iter().all(present)).count();
        if !self.any_of.is_empty()
            && matches(&self.any_of) == 0
            && !fresh_root.is_some_and(|root| {
                self.any_of
                    .iter()
                    .any(|group| matches!(group.as_slice(), [member] if member == root))
            })
        {
            diagnostic(out, "any_of", path, "no complete presence alternative");
        }
        if !self.one_of.is_empty() && matches(&self.one_of) != 1 {
            diagnostic(
                out,
                "one_of",
                path,
                "exactly one complete presence alternative required",
            );
        }
        if matches(&self.not_together) > 0 {
            diagnostic(
                out,
                "not_together",
                path,
                "prohibited fields present together",
            );
        }
        for (trigger, groups) in &self.dependencies {
            if present(trigger) && matches(groups) == 0 {
                diagnostic(
                    out,
                    "dependent_any_of",
                    &pointer(path, trigger),
                    "trigger requires a complete alternative",
                );
            }
        }
    }
}
impl Field {
    fn validate(&self, node: RawNode<'_>, path: &str, out: &mut Vec<Diagnostic>) {
        for count in &self.counts {
            count.validate(node, path, out);
        }
        if matches!(self.domain, Domain::Json) {
            self.scalar(node, path, out);
            return;
        }
        if self.special(node, path, out) {
            return;
        }
        // A point's coordinate array is itself a scalar. Explicit arrays still
        // require each item to be a point; native cardinality accepts either form.
        if self.shape != Shape::Array
            && matches!(self.domain, Domain::GeoPoint(_))
            && self.domain.valid(node)
        {
            self.scalar(node, path, out);
            if self
                .contains
                .as_ref()
                .is_some_and(|values| !values.iter().any(|v| v.matches(node)))
            {
                diagnostic(out, "contains_any", path, "point is not a required value");
            }
            return;
        }
        if let Some(items) = node.items() {
            if self.shape == Shape::Scalar {
                diagnostic(out, "cardinality", path, "scalar required");
                return;
            }
            let items: Vec<_> = items.collect();
            let len = items.len() as u64;
            if self.min_items.is_some_and(|n| len < n) || self.max_items.is_some_and(|n| len > n) {
                diagnostic(out, "items", path, "collection size outside bounds");
            }
            if let Some(values) = &self.contains
                && !items.iter().any(|n| values.iter().any(|v| v.matches(*n)))
            {
                diagnostic(
                    out,
                    "contains_any",
                    path,
                    "collection has no required value",
                );
            }
            for (i, item) in items.into_iter().enumerate() {
                self.scalar(item, &format!("{path}/{i}"), out);
            }
        } else {
            if self.shape == Shape::Array {
                diagnostic(out, "cardinality", path, "array required");
                return;
            }
            self.scalar(node, path, out);
            if let Some(values) = &self.contains
                && !values.iter().any(|v| v.matches(node))
            {
                diagnostic(out, "contains_any", path, "scalar is not a required value");
            }
        }
    }
    fn scalar(&self, node: RawNode<'_>, path: &str, out: &mut Vec<Diagnostic>) {
        if !self.domain.valid(node)
            || (matches!(self.representation, Representation::EpochMillis)
                && node.kind() != Kind::Number)
        {
            diagnostic(
                out,
                "native_type",
                path,
                "value outside native ECS type/domain",
            );
            return;
        }
        if !self.values.is_empty() && !self.values.iter().any(|v| v.matches(node)) {
            diagnostic(out, "enum", path, "value outside vocabulary");
        }
        if let Some(value) = node.number()
            && (self.minimum.as_ref().is_some_and(|n| value < n)
                || self.maximum.as_ref().is_some_and(|n| value > n))
        {
            diagnostic(out, "bounds", path, "number outside bounds");
        }
        if let Some(value) = node.string() {
            if self
                .lexical
                .as_ref()
                .is_some_and(|rule| !rule.matches(value))
            {
                diagnostic(
                    out,
                    "lexical",
                    path,
                    "string outside declared lexical domain",
                );
            }
            let len = value.chars().count() as u64;
            if self.min_length.is_some_and(|n| len < n) || self.max_length.is_some_and(|n| len > n)
            {
                diagnostic(out, "length", path, "string length outside bounds");
            }
        }
        if let Some(body) = &self.body {
            body.validate(node, path, out);
        }
    }
}
impl SchemaPlan {
    /// Reuse without Nickel evaluation. Only this plan's declared constraints are
    /// applied; class selection and publication admission are separate gates.
    pub fn validate(&self, document: &RawDocument<'_>) -> Vec<Diagnostic> {
        self.validate_fresh_context(document, None)
    }

    fn validate_fresh_context(
        &self,
        document: &RawDocument<'_>,
        fresh_root: Option<&str>,
    ) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        self.body
            .validate_presence(document.root(), "", &mut out, fresh_root);
        for source in &self.json_text {
            source.validate(document.root(), &mut out);
        }
        for binding in &self.environment {
            binding.validate(document.root(), &mut out);
        }
        for graph in &self.graphs {
            graph.validate(document.root(), &mut out);
        }
        for links in &self.links {
            links.validate(document.root(), &mut out);
        }
        for reference in &self.references {
            reference.validate(document.root(), &mut out);
        }
        for tree in &self.trees {
            tree.validate(document.root(), &mut out);
        }
        out
    }
}

#[derive(Default)]
struct CompileScope {
    seen: BTreeSet<String>,
    arrays: BTreeSet<String>,
}
impl CompileScope {
    fn branch(&self) -> Self {
        Self {
            seen: BTreeSet::new(),
            arrays: self.arrays.clone(),
        }
    }
    fn collect_arrays(&mut self, prefix: &str, rules: &BTreeMap<String, FieldRule>) {
        for (relative, rule) in rules {
            let path = full(prefix, relative);
            if matches!(
                rule.cardinality,
                Cardinality::Array | Cardinality::ScalarOrArray
            ) {
                self.arrays.insert(path.clone());
            }
            self.collect_arrays(&path, &rule.fields);
        }
    }
}

mod json_schema_export;

mod reference_chain;
pub use reference_chain::{
    NativeAnchorReference, NativeReferenceChain, NativeReferenceLink, ResolvedNativeReference,
};

#[cfg(test)]
mod fresh_root_presence_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_fresh_root_defers_only_its_singleton_presence_alternative() -> Result<(), Error> {
        let schema = serde_json::from_value(json!({
            "format_version":1,
            "fields":{
                "file":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}},
                "url":{"cardinality":"array","fields":{"original":{"cardinality":"scalar"}}},
                "process":{"cardinality":"scalar","fields":{
                    "pid":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}
                },"any_of":[["pid"],["name"]]}
            },
            "any_of":[["file"],["url"]]
        }))?;
        let native = SchemaCompiler::new(BTreeMap::new())?.compile(schema)?;
        let empty = RawDocument::parse(b"{}")?;
        assert_eq!(native.validate(&empty)[0].code, "any_of");
        assert!(
            native
                .validate_fresh_context(&empty, Some("file"))
                .is_empty()
        );
        assert!(
            !native
                .validate_fresh_context(&empty, Some("process"))
                .is_empty()
        );
        let nested = RawDocument::parse(br#"{"process":{}}"#)?;
        let diagnostics = native.validate_fresh_context(&nested, Some("file"));
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].path, "/process");
        Ok(())
    }
}
