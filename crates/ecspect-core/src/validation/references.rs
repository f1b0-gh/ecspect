//! Inline source strings select explicit typed occurrences in the same record.
use super::*;
use crate::model::relations::{
    DictionarySelection, LinkTargetSpec, NativeGeoPointRepresentation, ValueType,
};
#[derive(Serialize)]
pub(super) struct Reference {
    name: String,
    source: routes::Route,
    targets: Vec<Target>,
    requires: Vec<String>,
    ownership: Option<reference_ownership::Ownership>,
    #[serde(serialize_with = "serialize_geo")]
    geo: Option<(NativeGeoPointRepresentation, geo::Geo)>,
    mirror: Option<reference_mirrors::Mirror>,
}
/// Original-context source applicability and ownership, independent of the
/// terminal value that a projection is allowed to fill. Full target, predicate,
/// mirror and publication validation still applies to the completed candidate.
pub(super) struct SourceAuthority {
    source: routes::Route,
    ownership: Option<reference_ownership::Ownership>,
}
struct InsertionAuthority {
    source: routes::Route,
    target: routes::Route,
}
/// Target-index allocation exhausted the caller's aggregate budget.
pub(crate) struct InsertionTargetLimit;
pub(crate) struct ReferenceInsertionPlan {
    authorities: Vec<InsertionAuthority>,
}
impl ReferenceInsertionPlan {
    pub(super) fn new() -> Self {
        Self {
            authorities: Vec::new(),
        }
    }
    pub(super) fn extend_fields(
        &mut self,
        fields: &SchemaPlan,
        binding: &str,
    ) -> Result<(), Error> {
        fields.reference_insertion_conditions(binding)?;
        for reference in fields.references.iter().filter(|r| r.name() == binding) {
            let target = reference
                .targets
                .first()
                .ok_or_else(|| invalid(binding, "reference insertion target missing"))?;
            self.authorities.push(InsertionAuthority {
                source: reference.source.clone(),
                target: target.route.clone(),
            });
        }
        Ok(())
    }
    /// Admit creation beneath an already identified object, retaining both
    /// source and target branch conditions without requiring the new leaves.
    pub(super) fn extend_record_owner(
        &mut self,
        fields: &SchemaPlan,
        binding: &str,
        owner: &str,
    ) -> Result<(), Error> {
        fields.reference_insertion_conditions(binding)?;
        let additions = fields
            .references
            .iter()
            .filter(|r| r.name() == binding)
            .map(|reference| {
                let target = reference
                    .targets
                    .first()
                    .ok_or_else(|| invalid(binding, "record origin target missing"))?;
                Ok(InsertionAuthority {
                    source: reference.source.record_insertion_owner(owner)?,
                    target: target.route.record_insertion_owner(owner)?,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        self.authorities.extend(additions);
        Ok(())
    }
    /// Explicit admission for references generated inside a newly constructed
    /// owner. The constructor must only emit descendants of that exact owner;
    /// the finished document supplies its branch tags and still validates fully.
    /// This does not authorize insertion into an original-context owner.
    pub(super) fn extend_constructed_record_owner(
        &mut self,
        fields: &SchemaPlan,
        binding: &str,
        owner: &str,
    ) -> Result<Vec<String>, Error> {
        let mut conditions = Vec::new();
        for reference in fields.references.iter().filter(|r| r.name() == binding) {
            let depth = reference
                .source
                .owner_depth(owner)
                .ok_or_else(|| invalid(binding, "constructed reference owner is missing"))?;
            if !reference
                .ownership
                .as_ref()
                .is_some_and(|o| o.is_exact_ancestor(depth))
                || reference.mirror.is_some()
                || reference.geo.is_some()
                || reference.targets.len() != 1
                || !reference.requires.is_empty()
            {
                return Err(invalid(
                    binding,
                    "constructed origins require an exact ancestor without additional authority",
                ));
            }
            let target = reference
                .targets
                .first()
                .ok_or_else(|| invalid(binding, "constructed origin target missing"))?;
            conditions.extend(reference.source.condition_fields());
            conditions.extend(target.route.condition_fields());
            self.authorities.push(InsertionAuthority {
                source: reference.source.record_insertion_owner(owner)?,
                target: target.route.record_insertion_owner(owner)?,
            });
        }
        Ok(conditions)
    }
    /// Enumerate once per active declaration, with the same intersection and
    /// original-context applicability as `allows`. An inactive or malformed
    /// route admits no targets. Only allocation exhaustion returns an error.
    pub(crate) fn allowed_targets(
        &self,
        document: &crate::raw_document::RawDocument<'_>,
        field: &str,
        budget: &mut usize,
    ) -> Result<BTreeSet<String>, InsertionTargetLimit> {
        let mut admitted: Option<BTreeSet<String>> = None;
        let mut issues = Vec::new();
        for authority in &self.authorities {
            let mut source_active = false;
            authority
                .source
                .visit_insertions(document.root(), &mut issues, |p| {
                    source_active |= p == field;
                });
            if !issues.is_empty() {
                return Ok(BTreeSet::new());
            }
            if !source_active {
                continue;
            }
            let mut targets = BTreeSet::new();
            let mut exhausted = false;
            authority
                .target
                .visit_target_insertions(document.root(), &mut issues, |p| {
                    if exhausted || targets.contains(p) {
                        return;
                    }
                    // Charge the owned pointer and tree-entry overhead before insertion.
                    if let Some(remaining) = budget.checked_sub(p.len().saturating_add(64)) {
                        *budget = remaining;
                        targets.insert(p.to_owned());
                    } else {
                        exhausted = true;
                    }
                });
            if exhausted {
                return Err(InsertionTargetLimit);
            }
            if !issues.is_empty() {
                return Ok(BTreeSet::new());
            }
            if let Some(previous) = &mut admitted {
                previous.retain(|p| targets.contains(p));
            } else {
                admitted = Some(targets);
            }
        }
        Ok(admitted.unwrap_or_default())
    }
    pub(crate) fn allows(
        &self,
        document: &crate::raw_document::RawDocument<'_>,
        field: &str,
        target: &str,
    ) -> bool {
        let mut active = false;
        let mut issues = Vec::new();
        for authority in &self.authorities {
            let mut source_active = false;
            authority
                .source
                .visit_insertions(document.root(), &mut issues, |p| {
                    source_active |= p == field;
                });
            if source_active {
                active = true;
                let mut target_active = false;
                authority
                    .target
                    .visit_target_insertions(document.root(), &mut issues, |p| {
                        target_active |= p == target;
                    });
                if !target_active {
                    return false;
                }
            }
        }
        active && issues.is_empty()
    }
}
impl SourceAuthority {
    pub(super) fn is_same_root(&self) -> bool {
        self.ownership
            .as_ref()
            .is_some_and(reference_ownership::Ownership::is_source_root)
    }

    pub(super) fn is_unconditional_scalar_string(&self, path: &str) -> bool {
        self.source.is_unconditional_scalar_string(path)
    }
    pub(super) fn condition_fields(&self) -> Vec<String> {
        self.source.condition_fields()
    }
    /// None means this declaration is inactive at the consumed source pointer.
    pub(super) fn authorizes(
        &self,
        root: RawNode<'_>,
        source: &str,
        selected: &str,
    ) -> Option<bool> {
        let mut result = None;
        self.source.visit_owned(
            root,
            self.ownership
                .as_ref()
                .map(reference_ownership::Ownership::depth),
            &mut Vec::new(),
            |node, path, owner, _| {
                if path == source {
                    result = Some(
                        node.string() == Some(selected)
                            && self.ownership.as_ref().is_none_or(|rule| {
                                owner.is_some_and(|owner| rule.contains(root, owner, selected))
                            }),
                    );
                }
            },
        );
        result
    }
}
#[derive(Serialize)]
struct Target {
    route: routes::Route,
    kind: Option<ValueType>,
    predicate: Option<links::Predicate>,
}
fn kind(spec: &LinkTargetSpec) -> Option<ValueType> {
    match spec {
        LinkTargetSpec::Root(_) => None,
        LinkTargetSpec::Options(o) => o.value_type,
    }
}
pub(super) fn compile(
    compiler: &SchemaCompiler,
    schema: &FieldSchema,
) -> Result<Vec<Reference>, Error> {
    if schema.record_references.is_empty() {
        return Ok(Vec::new());
    }
    let date_rules = dates::collect(schema)?;
    let references: Vec<Reference> = schema
        .record_references
        .iter()
        .map(|(name, spec)| {
            if name.is_empty() || name.chars().any(char::is_control) {
                return Err(invalid(
                    name,
                    "nonempty reference name without controls required",
                ));
            }
            if spec.requires.iter().collect::<BTreeSet<_>>().len() != spec.requires.len()
                || (kind(&spec.target).is_some() && !spec.requires.is_empty())
            {
                return Err(invalid(name, "distinct requires fields are object-only"));
            }
            let source = compiler.source_text_route(schema, &spec.source)?;
            let compile_target = |target: &LinkTargetSpec| -> Result<Target, Error> {
                if kind(target) == Some(ValueType::DateText) {
                    date_rules.check_text_route(target)?;
                }
                for field in &spec.requires {
                    compiler.required_target_field(schema, target, field)?;
                }
                if spec.target_geo_point.is_some() {
                    compiler.inline_geo_target(schema, target)?;
                }
                let route = compiler.inline_target_route(schema, target)?;
                if kind(target) == Some(ValueType::Json)
                    && !reference_ownership::valid_json_owner(&route, spec.within.as_ref())
                {
                    return Err(invalid(
                        name,
                        "whole JSON target requires exact native owner raw slot",
                    ));
                }
                Ok(Target {
                    route,
                    kind: kind(target),
                    predicate: links::compile_predicate(compiler, schema, target)?,
                })
            };
            let mut targets = vec![compile_target(&spec.target)?];
            if let LinkTargetSpec::Options(o) = &spec.target
                && let Some(alternatives) = &o.alternatives
            {
                if alternatives.is_empty() {
                    return Err(invalid(name, "nonempty inline alternatives required"));
                }
                for alternative in alternatives {
                    if alternative.alternatives.is_some() || alternative.value_type != o.value_type
                    {
                        return Err(invalid(
                            name,
                            "matching alternative types without nested alternatives required",
                        ));
                    }
                    let spec =
                        LinkTargetSpec::Options(crate::model::relations::LinkTargetOptions {
                            root: alternative.root.clone(),
                            variant: alternative.variant.clone(),
                            descend: alternative.descend.clone(),
                            value_type: alternative.value_type,
                            predicates: alternative.predicates.clone(),
                            unique: alternative.unique,
                            within: alternative.within.clone(),
                            alternatives: None,
                            dictionary: alternative.dictionary,
                        });
                    let target = compile_target(&spec)?;
                    if targets
                        .iter()
                        .any(|prior| !prior.route.disjoint_from(&target.route))
                    {
                        return Err(invalid(name, "inline alternatives must be disjoint"));
                    }
                    targets.push(target);
                }
            }
            let ownership = spec
                .within
                .as_ref()
                .map(|within| {
                    reference_ownership::Ownership::compile(
                        compiler,
                        schema,
                        within,
                        &spec.source,
                        &spec.target,
                        &source,
                        &targets.iter().map(|t| &t.route).collect::<Vec<_>>(),
                    )
                })
                .transpose()?;
            let mirror = spec
                .mirror
                .as_ref()
                .map(|mirror| reference_mirrors::Mirror::compile(compiler, schema, spec, mirror))
                .transpose()?;
            Ok(Reference {
                mirror,
                geo: spec
                    .target_geo_point
                    .map(|kind| geo::Geo::new().map(|geo| (kind, geo)))
                    .transpose()?,
                ownership,
                name: name.clone(),
                source,
                targets,
                requires: spec.requires.clone(),
            })
        })
        .collect::<Result<_, Error>>()?;
    for reference in &references {
        if let Some((depth, field)) = reference
            .ownership
            .as_ref()
            .and_then(reference_ownership::Ownership::entry)
            && reference
                .targets
                .iter()
                .all(|t| t.route.dictionary().is_none())
            && !references.iter().any(|owner| {
                owner
                    .source
                    .validates_entry_owner(&reference.source, depth, field)
                    && owner.targets.len() == 1
                    && owner.targets[0].kind == Some(ValueType::String)
                    && owner.targets[0].route.dictionary().is_none()
                    && owner
                        .ownership
                        .as_ref()
                        .and_then(reference_ownership::Ownership::entry)
                        .is_none()
            })
        {
            return Err(invalid(
                &reference.name,
                "primitive entry value requires a validated owner reference",
            ));
        }
    }
    Ok(references)
}
impl Target {
    fn accepts(&self, node: RawNode<'_>) -> bool {
        let typed = match self.kind {
            None => node.kind() == Kind::Object,
            Some(ValueType::String | ValueType::DateText) => node.string().is_some(),
            Some(ValueType::Number) => node.number().is_some(),
            Some(ValueType::Boolean) => node.boolean().is_some(),
            Some(ValueType::Json) => true,
        };
        typed && self.predicate.as_ref().is_none_or(|p| p.matches(node))
    }
}
impl Reference {
    pub(super) fn targets_object_collection(&self, path: &str) -> bool {
        self.targets.iter().any(|target| {
            target.kind.is_none() && target.route.observable_path().as_deref() == Some(path)
        })
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }
    pub(super) fn observable_suffix(
        &self,
        input: &str,
        output: &str,
        expected: ValueType,
    ) -> Result<String, Error> {
        let [target] = self.targets.as_slice() else {
            return Err(invalid(
                &self.name,
                "observable target alternatives are not supported",
            ));
        };
        if self.source.observable_path().as_deref() != Some(input) {
            return Err(invalid(
                &self.name,
                "exact observable source route required",
            ));
        }
        let path = target
            .route
            .observable_path()
            .ok_or_else(|| invalid(&self.name, "named observable target required"))?;
        match target.kind {
            Some(kind) if kind == expected && path == output => Ok(String::new()),
            None => output
                .strip_prefix(&path)
                .and_then(|rest| rest.strip_prefix('.'))
                .filter(|rest| !rest.is_empty())
                .map(|rest| pointer("", rest))
                .ok_or_else(|| {
                    invalid(
                        &self.name,
                        "strict native descendant of object target required",
                    )
                }),
            _ => Err(invalid(
                &self.name,
                "exact observable target route and scalar domain required",
            )),
        }
    }
    pub(super) fn validate(&self, root: RawNode<'_>, out: &mut Vec<Diagnostic>) {
        self.check_with_matches(root, out, |_, _| {}, |_| {});
    }
    pub(super) fn check_with_matches(
        &self,
        root: RawNode<'_>,
        out: &mut Vec<Diagnostic>,
        mut found: impl FnMut(&str, &str),
        mut guard_failed: impl FnMut(&str),
    ) {
        let mut candidates: Option<BTreeSet<String>> = None;
        let mut mirror_index = None;
        self.source.visit_owned(
            root,
            self.ownership
                .as_ref()
                .map(reference_ownership::Ownership::depth),
            out,
            |node, path, owner, out| {
                let selected = node.string();
                let valid = selected.is_some_and(|selected| {
                    let candidates = candidates.get_or_insert_with(|| {
                        let mut result = BTreeSet::new();
                        for target in &self.targets {
                            target.route.visit(root, &mut Vec::new(), |node, path, _| {
                                if let Some(selection) = target.route.dictionary() {
                                    if let Some(members) = node.members() {
                                        for (key, value) in members {
                                            let path = format!(
                                                "{path}/{}",
                                                key.replace('~', "~0").replace('/', "~1")
                                            );
                                            if value.string().is_some() {
                                                result.insert(path);
                                            } else if value.items().is_some_and(|mut items| {
                                                items.all(|v| v.string().is_some())
                                            }) {
                                                if selection == DictionarySelection::Keys {
                                                    result.insert(path);
                                                } else if let Some(items) = value.items() {
                                                    for (i, _) in items.enumerate() {
                                                        result.insert(format!("{path}/{i}"));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if target.accepts(node)
                                    && self.geo.as_ref().is_none_or(|(representation, geo)| {
                                        node.get("location").is_some_and(|p| {
                                            geo.valid(p)
                                                && match representation {
                                                    NativeGeoPointRepresentation::Coordinates2 => {
                                                        p.items().is_some_and(|i| i.count() == 2)
                                                    }
                                                    NativeGeoPointRepresentation::NumericPoint => {
                                                        p.string().is_none()
                                                    }
                                                    NativeGeoPointRepresentation::Geohash => {
                                                        p.string().is_some()
                                                    }
                                                }
                                        })
                                    })
                                    && self.requires.iter().all(|field| {
                                        lookup(node, field)
                                            .ok()
                                            .flatten()
                                            .and_then(RawNode::string)
                                            .is_some()
                                    })
                                {
                                    result.insert(path.into());
                                }
                            });
                        }
                        result
                    });
                    candidates.contains(selected)
                        && self.ownership.as_ref().is_none_or(|rule| {
                            owner.is_some_and(|owner| rule.contains(root, owner, selected))
                        })
                });
                if valid {
                    let before = out.len();
                    if let (Some(mirror), Some(owner), Some(target)) =
                        (&self.mirror, owner, selected)
                    {
                        let index = mirror_index.get_or_insert_with(|| mirror.index(root));
                        mirror.check(root, owner, target, index, out);
                    }
                    if out.len() == before
                        && let Some(target) = selected
                    {
                        found(path, target);
                    } else if out.len() != before {
                        guard_failed(path);
                    }
                } else {
                    diagnostic(
                        out,
                        "reference",
                        path,
                        &format!("{}: unresolved typed target", self.name),
                    );
                }
            },
        );
    }
}

// Only the declared representation is data; Geo is the fixed native validator.
fn serialize_geo<S: serde::Serializer>(
    value: &Option<(NativeGeoPointRepresentation, geo::Geo)>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    value
        .as_ref()
        .map(|(representation, _)| representation)
        .serialize(serializer)
}

impl Reference {
    pub(super) fn check_inline_record_list(
        &self,
        source: &str,
        target: &str,
        inverse: Option<&str>,
        select_alternative: bool,
    ) -> Result<(), Error> {
        self.check_binding(source, target, None, select_alternative)?;
        let owner = source.rsplit_once('.').map(|(owner, _)| owner);
        // The fresh writer verifies every published pointer against this binding.
        // A selected scalar owner cannot combine separate source occurrences.
        let source_allowed = self.source.is_unconditional_string_occurrence(source)
            || (self.ownership.is_none() && self.source.is_single_variant_string_list());
        if !source_allowed
            || owner.and_then(|owner| self.source.owner_depth(owner)) != Some(0)
            || self.mirror.is_some()
        {
            return Err(invalid(
                &self.name,
                "reference list requires one supported source owner",
            ));
        }
        match (&self.ownership, inverse) {
            (None, None) => Ok(()),
            (Some(owner), Some(path))
                if !select_alternative && owner.is_direct_target_reference(path) =>
            {
                Ok(())
            }
            _ => Err(invalid(
                &self.name,
                "reference list backlink must match native ownership",
            )),
        }
    }

    pub(super) fn check_target_backlink(
        &self,
        source: &str,
        target: &str,
        backlink: &str,
        select_alternative: bool,
    ) -> Result<(), Error> {
        self.check_binding(source, target, None, select_alternative)?;
        if !self
            .ownership
            .as_ref()
            .is_some_and(|owner| owner.is_direct_target_reference(backlink))
        {
            return Err(invalid(
                &self.name,
                "native reference requires an owned target backlink",
            ));
        }
        Ok(())
    }

    pub(super) fn check_selected_inline_record_target(
        &self,
        source: &str,
        target: &str,
    ) -> Result<(), Error> {
        self.check_binding(source, target, None, self.targets.len() > 1)
    }

    pub(super) fn check_image_tag_reference(
        &self,
        source: &str,
        dictionary: DictionarySelection,
    ) -> Result<(), Error> {
        let [target] = self.targets.as_slice() else {
            return Err(invalid(
                &self.name,
                "Image tag reference requires a single dictionary target",
            ));
        };
        let owns = self
            .ownership
            .as_ref()
            .is_some_and(|authority| match dictionary {
                DictionarySelection::Keys => authority.is_direct_source_reference("native_ref"),
                DictionarySelection::Values => authority.entry() == Some((2, "key_ref")),
            });
        if self.source.observable_path().as_deref() != Some(source)
            || target.route.static_path() != "/container/labels"
            || target.route.dictionary() != Some(dictionary)
            || target.kind != Some(ValueType::String)
            || !owns
            || !self.requires.is_empty()
            || self.geo.is_some()
            || self.mirror.is_some()
        {
            return Err(invalid(
                &self.name,
                "Image tag reference differs from its owned dictionary role",
            ));
        }
        Ok(())
    }

    pub(super) fn check_root_container_tag_reference(
        &self,
        source: &str,
        dictionary: DictionarySelection,
    ) -> Result<(), Error> {
        let [target] = self.targets.as_slice() else {
            return Err(invalid(
                &self.name,
                "Container tags require one dictionary target",
            ));
        };
        let owns = match dictionary {
            DictionarySelection::Keys => self.ownership.is_none(),
            DictionarySelection::Values => {
                self.ownership
                    .as_ref()
                    .and_then(reference_ownership::Ownership::entry)
                    == Some((1, "key_ref"))
            }
        };
        if self.source.observable_path().as_deref() != Some(source)
            || target.route.static_path() != "/labels"
            || target.route.dictionary() != Some(dictionary)
            || target.kind != Some(ValueType::String)
            || !owns
            || !self.requires.is_empty()
            || self.geo.is_some()
            || self.mirror.is_some()
        {
            return Err(invalid(
                &self.name,
                "Container tag must use its root dictionary and exact key",
            ));
        }
        Ok(())
    }

    fn check_binding(
        &self,
        source: &str,
        target: &str,
        kind: Option<ValueType>,
        select_alternative: bool,
    ) -> Result<(), Error> {
        let declared = if select_alternative {
            if self.targets.len() < 2 {
                return Err(invalid(
                    &self.name,
                    "explicit alternative selection requires multiple native targets",
                ));
            }
            let mut matching = self
                .targets
                .iter()
                .filter(|candidate| candidate.route.observable_path().as_deref() == Some(target));
            let selected = matching
                .next()
                .ok_or_else(|| invalid(&self.name, "requested native alternative target absent"))?;
            if matching.next().is_some() {
                return Err(invalid(
                    &self.name,
                    "native alternative target path is ambiguous",
                ));
            }
            selected
        } else {
            let [declared] = self.targets.as_slice() else {
                return Err(invalid(
                    &self.name,
                    "one exact native target required; alternatives need explicit admission",
                ));
            };
            declared
        };
        if self.source.observable_path().as_deref() != Some(source)
            || declared.route.observable_path().as_deref() != Some(target)
            || declared.kind != kind
        {
            return Err(invalid(
                &self.name,
                "native reference source, target or value domain differs",
            ));
        }
        Ok(())
    }
}
impl SchemaPlan {
    /// Check an exact already-compiled native reference declaration, including
    /// conditional routes. This does not establish an occurrence or authorize a
    /// write: branch, ownership, predicate, lifecycle and whole-event checks remain.
    ///
    /// # Errors
    /// Refuses missing bindings, alternative targets and mismatched paths/domains.
    pub fn check_reference_binding(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        kind: Option<ValueType>,
    ) -> Result<(), Error> {
        if self.check_reference_binding_candidate(binding, source, target, kind, false)? {
            Ok(())
        } else {
            Err(invalid(binding, "native reference binding absent"))
        }
    }
    pub(super) fn reference_insertion_conditions(
        &self,
        binding: &str,
    ) -> Result<Vec<String>, Error> {
        let mut conditions = Vec::new();
        for reference in self.references.iter().filter(|r| r.name() == binding) {
            if reference.ownership.is_some()
                || reference.mirror.is_some()
                || reference.geo.is_some()
                || reference.targets.len() != 1
            {
                return Err(invalid(
                    binding,
                    "primitive insertion does not support ownership, mirrors, geo or alternatives",
                ));
            }
            conditions.extend(reference.source.condition_fields());
            for target in &reference.targets {
                conditions.extend(target.route.condition_fields());
            }
        }
        Ok(conditions)
    }
    pub(super) fn reference_sources(&self, binding: &str) -> Vec<SourceAuthority> {
        self.references
            .iter()
            .filter(|reference| reference.name() == binding)
            .map(|reference| SourceAuthority {
                source: reference.source.clone(),
                ownership: reference.ownership.clone(),
            })
            .collect()
    }
    pub(super) fn check_reference_binding_candidate(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        kind: Option<ValueType>,
        select_alternative: bool,
    ) -> Result<bool, Error> {
        let mut found = false;
        for reference in self.references.iter().filter(|r| r.name() == binding) {
            reference.check_binding(source, target, kind, select_alternative)?;
            found = true;
        }
        Ok(found)
    }
}

#[cfg(test)]
mod insertion_tests {
    use super::*;
    use crate::raw_document::RawDocument;
    use serde_json::json;

    #[test]
    fn insertion_requires_active_source_and_target_even_for_empty_lists() -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let schema = compiler.compile(serde_json::from_value(json!({"format_version":1,
            "fields":{
                "event":{"cardinality":"scalar", "fields":{"action":{"cardinality":"scalar"},"original":{"cardinality":"array"}},
                    "variant":{"field":"action","cases":{"selected":{}}}},
                "url":{"cardinality":"scalar", "fields":{"scheme":{"cardinality":"scalar"},"full":{"cardinality":"array"}},
                    "variant":{"field":"scheme","cases":{"https":{}}}}
            },
            "record_references":{"role":{
                "source":{"root":"event","variant":"selected","descend":[{"field":"original"}]},
                "target":{"root":"url","variant":"https","descend":[{"field":"full"}],"value_type":"string"}
            }}
        }))?)?;
        let mut plan = ReferenceInsertionPlan::new();
        plan.extend_fields(&schema, "role")?;
        for (source, target, expected) in [
            ("selected", "https", true),
            ("other", "https", false),
            ("selected", "http", false),
        ] {
            for empty in [false, true] {
                let mut value = json!({"event":{"action":source},"url":{"scheme":target}});
                if empty {
                    value["event"]["original"] = json!([]);
                    value["url"]["full"] = json!([]);
                }
                let bytes = serde_json::to_vec(&value)?;
                let original = RawDocument::parse(&bytes)?;
                assert_eq!(
                    plan.allows(&original, "/event/original", "/url/full"),
                    expected,
                    "source={source}, target={target}, empty={empty}"
                );
                assert!(!plan.allows(&original, "/event/other", "/url/full"));
                assert!(!plan.allows(&original, "/event/original", "/url/other"));
            }
        }
        Ok(())
    }
    #[test]
    fn indexed_insertion_targets_intersect_authorities_and_bound_allocations() -> Result<(), Error>
    {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let mut declaration = json!({"format_version":1,
            "fields":{
                "event":{"cardinality":"scalar", "fields":{"action":{"cardinality":"scalar"},"original":{"cardinality":"array"}},
                    "variant":{"field":"action","cases":{"selected":{}}}},
                "url":{"cardinality":"array", "fields":{"scheme":{"cardinality":"scalar"},"full":{"cardinality":"array"}},
                    "variant":{"field":"scheme","cases":{"https":{}}}}
            },
            "record_references":{"role":{
                "source":{"root":"event","variant":"selected","descend":[{"field":"original"}]},
                "target":{"root":"url","descend":[{"field":"full"}],"value_type":"string"}
            }}
        });
        let all = compiler.compile(serde_json::from_value(declaration.clone())?)?;
        declaration["record_references"]["role"]["target"]["variant"] = json!("https");
        let https = compiler.compile(serde_json::from_value(declaration)?)?;
        let mut plan = ReferenceInsertionPlan::new();
        plan.extend_fields(&all, "role")?;
        plan.extend_fields(&https, "role")?;
        for empty in [false, true] {
            let mut value = json!({"event":{"action":"selected"},"url":[{"scheme":"http"},{"scheme":"https"},{"scheme":"https"}]});
            if empty {
                value["event"]["original"] = json!([]);
                value["url"][1]["full"] = json!([]);
            }
            let bytes = serde_json::to_vec(&value)?;
            let original = RawDocument::parse(&bytes)?;
            let mut budget = 4096;
            let targets = plan
                .allowed_targets(&original, "/event/original", &mut budget)
                .map_err(|_| Error::Invalid("unexpected target-index budget refusal".into()))?;
            assert_eq!(
                targets,
                BTreeSet::from(["/url/1/full".into(), "/url/2/full".into()])
            );
            assert!(budget < 4096);
            for path in ["/url/0/full", "/url/1/full", "/url/2/full", "/url/2/other"] {
                assert_eq!(
                    targets.contains(path),
                    plan.allows(&original, "/event/original", path)
                );
            }
            let mut budget = 0;
            assert!(
                plan.allowed_targets(&original, "/event/original", &mut budget)
                    .is_err()
            );
            let mut budget = 4096;
            assert!(
                plan.allowed_targets(&original, "/event/other", &mut budget)
                    .map_err(|_| Error::Invalid("inactive source consumed target budget".into()))?
                    .is_empty()
            );
        }
        let bad = RawDocument::parse(
            br#"{"event":{"action":"selected"},"url":[{"scheme":"https"},42]}"#,
        )?;
        let mut budget = 4096;
        assert!(
            plan.allowed_targets(&bad, "/event/original", &mut budget)
                .map_err(|_| Error::Invalid("shape diagnostic consumed target budget".into()))?
                .is_empty()
        );
        Ok(())
    }
}

#[cfg(test)]
#[path = "record_origin_tests.rs"]
mod record_origin_tests;
