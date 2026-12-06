//! Explicit fresh root allocation followed by the shared linked-record transaction.
use super::{process_direct_parent_projection as direct_parent, *};
use crate::conversion::{ObjectTextSourceEncoding, RecordTimestamp, hash, source_presence};
use crate::{raw_document::RawNode, validation::LinkedRecordValue};
#[path = "reported_databucket_type.rs"]
mod databucket;
mod identity_layout;
#[path = "fresh_inline_text_records.rs"]
mod inline_text_records;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FreshRecordPreconditions {
    pub source_sha256: String,
    pub context_sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    source_path: Vec<String>,
    source_object: String,
    #[serde(default)]
    require_source: bool,
    #[serde(default)]
    nested_source_root: Option<String>,
    #[serde(default)]
    nested_source_target: Option<String>,
    #[serde(default)]
    nested_objects: BTreeMap<String, String>,
    #[serde(default)]
    project_parent_root: bool,
    #[serde(default)]
    source_presence: fields::PresenceCoverage,
    target_collection: String,
    /// This producer owns the complete target collection for the event.
    #[serde(default)]
    require_absent_target: bool,
    #[serde(default)]
    compose_registry_value_path: bool,
    #[serde(default)]
    registry_default_value_marker: bool,
    #[serde(default)]
    target_shape: RootShape,
    #[serde(default)]
    allow_flat_scalar_owner: bool,
    fields: Vec<RecordField>,
    #[serde(default)]
    databucket_type: bool,
    #[serde(default)]
    databucket_addresses: bool,
    #[serde(default)]
    email_address_roles: bool,
    #[serde(default)]
    inline_text_records: Option<inline_text_records::Rule>,
    #[serde(default)]
    inline_children: Vec<AnchoredChildCollection>,
    #[serde(default)]
    literal_text_enums: Vec<String>,
    #[serde(default)]
    booleans: Vec<AnchoredLinkedBoolean>,
    #[serde(default)]
    integers: Vec<AnchoredRecordInteger>,
    #[serde(default)]
    environment: Option<super::process_environment_projection::EnvironmentProjection>,
    #[serde(default)]
    direct_parent: Option<direct_parent::Parent>,
    #[serde(default)]
    container_projection: Option<process_container_projection::Rule>,
    #[serde(default)]
    container_fingerprint: Option<crate::conversion::RawFingerprintRule>,
    #[serde(default)]
    ancestry: Option<super::process_ancestry_projection::Ancestry>,
    /// Target paths whose scalar source text is emitted as a one-element text array.
    #[serde(default)]
    singleton_text_arrays: Vec<String>,
    #[serde(default)]
    prepend_scalar_text: Option<PrependScalarText>,
    #[serde(default)]
    enumerations: Vec<AnchoredLinkedEnumeration>,
    #[serde(default)]
    date_pairs: Vec<AnchoredLinkedDatePair>,
    #[serde(default)]
    timestamps: Vec<RecordTimestamp>,
    linked_records: Vec<AnchoredLinkedRecord>,
    #[serde(default)]
    identity: Option<AnchoredLinkedIdentity>,
    #[serde(default)]
    identity_layout: Option<identity_layout::Layout>,
    #[serde(default)]
    scope: Option<(String, String)>,
    #[serde(default)]
    presence_constants: Vec<AnchoredLinkedConstant>,
    #[serde(default)]
    root_reference: Option<RootReference>,
    #[serde(default)]
    root_reference_list: Option<RootReferenceList>,
    #[serde(default)]
    source_reference_witness: Option<SourceReferenceWitness>,
    /// Markers deliberately omitted by the complete fresh root writer.
    #[serde(default)]
    untagged_selectors: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PrependScalarText {
    source: String,
    target: String,
}

impl PrependScalarText {
    fn check(&self, declaration: &Declaration, reference: &Value) -> Result<(), Error> {
        let list = declaration
            .fields
            .iter()
            .find(|field| {
                field.target == self.target
                    && matches!(field.source_encoding, ObjectTextSourceEncoding::TextArray)
            })
            .ok_or_else(|| invalid("legacy scalar text requires a mapped text array"))?;
        let source = fields::attribute(reference, &declaration.source_object, &self.source)?;
        if !source["@deprecated"]["superseded_by"]
            .as_array()
            .is_some_and(|members| {
                members
                    .iter()
                    .any(|member| member.as_str() == Some(list.source.as_str()))
            })
        {
            return Err(invalid(
                "legacy scalar text must name the mapped source replacement",
            ));
        }
        Ok(())
    }

    fn write(
        &self,
        record: RawNode<'_>,
        pointers: (&str, &str),
        values: &mut Map<String, Value>,
        pairs: &mut Vec<RecordPair>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        let Some(value) = fields::lookup(record, &self.source)? else {
            return Ok(());
        };
        let text = value.string().ok_or(Refusal::SourceValue)?;
        charge(budget, text.len() + 64)?;
        linked::identity::add_pair(
            &self.source,
            &format!("{}/0", self.target),
            pointers,
            pairs,
            budget,
        )?;
        let list = values
            .entry(self.target.clone())
            .or_insert_with(|| Value::Array(Vec::new()));
        list.as_array_mut()
            .ok_or(Refusal::Representation)?
            .insert(0, Value::String(text.into()));
        Ok(())
    }
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum RootShape {
    #[default]
    Array,
    Scalar,
}

// Root selection is explicit and local to fresh-record construction. Shared
// anchored references keep their existing exact-target contract.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootReference {
    binding: String,
    field: String,
    #[serde(default)]
    select_alternative: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootReferenceList {
    binding: String,
    field: String,
    inverse_field: Option<String>,
    #[serde(default)]
    select_alternative: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceReferenceWitness {
    source: String,
    reference: String,
    targets: Vec<SourceReferenceTarget>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceReferenceTarget {
    binding: String,
    target: String,
}

impl SourceReferenceWitness {
    fn check<'a>(
        &self,
        source: RawNode<'_>,
        context: RawNode<'a>,
        native: &ValidationPlan,
    ) -> Result<(&str, &'a str), Refusal> {
        let expected = source
            .get(&self.source)
            .and_then(RawNode::string)
            .ok_or(Refusal::SourceValue)?;
        let path = self.reference.split('.').collect::<Vec<_>>();
        let source_pointer = format!("/{}", path.join("/"));
        let target = observe(context, &path)
            .node
            .and_then(RawNode::string)
            .ok_or(Refusal::Association)?;
        if resolve_pointer(context, target).and_then(RawNode::string) != Some(expected) {
            return Err(Refusal::Association);
        }
        let binding = self
            .targets
            .iter()
            .find(|candidate| {
                native.named_reference_matches(context, &candidate.binding, &source_pointer, target)
            })
            .ok_or(Refusal::Association)?;
        Ok((&binding.binding, target))
    }
}

impl RootReferenceList {
    fn prior<'a>(
        &self,
        original: crate::raw_document::RawNode<'a>,
        staged: crate::raw_document::RawNode<'_>,
    ) -> Result<Option<crate::raw_document::RawNode<'a>>, Refusal> {
        let path = self.field.split('.').collect::<Vec<_>>();
        let original = observe(original, &path);
        let staged = observe(staged, &path);
        match (original.observation.state, staged.observation.state) {
            (ObservationState::Absent, ObservationState::Absent) => Ok(None),
            (ObservationState::Present, ObservationState::Present) => {
                let previous = original.node.ok_or(Refusal::TargetConflict)?;
                let current = staged.node.ok_or(Refusal::TargetConflict)?;
                if previous.kind() != Kind::Array || !previous.same_value(current) {
                    return Err(Refusal::TargetConflict);
                }
                Ok(Some(previous))
            }
            _ => Err(Refusal::TargetConflict),
        }
    }

    fn publish(
        &self,
        previous: Option<crate::raw_document::RawNode<'_>>,
        roots: &[RecordPair],
        candidate: &str,
        native: &ValidationPlan,
        budget: &mut usize,
    ) -> Result<(String, Vec<RecordPair>), Refusal> {
        let previous_count = previous.map_or(0, |node| node.items().map_or(0, |items| items.len()));
        if previous_count + roots.len() > 4096 {
            return Err(Refusal::OutputLimit);
        }
        let mut values = Vec::with_capacity(previous_count + roots.len());
        if let Some(previous) = previous {
            for item in previous.items().ok_or(Refusal::TargetConflict)? {
                let value = item.string().ok_or(Refusal::TargetConflict)?;
                charge(budget, value.len() + 32)?;
                values.push(value);
            }
        }
        let prefix = format!("/{}", self.field.replace('.', "/"));
        let mut references = Vec::with_capacity(roots.len());
        for (index, root) in roots.iter().enumerate() {
            charge(
                budget,
                root.source.len() + root.target.len() + prefix.len() + 96,
            )?;
            values.push(root.target.as_str());
            references.push(RecordPair {
                source: root.source.clone(),
                target: format!("{prefix}/{}", previous_count + index),
            });
        }
        let value = serde_json::to_vec(&values).map_err(|_| Refusal::Representation)?;
        charge(budget, value.len())?;
        let value = RawDocument::parse(&value).map_err(|_| Refusal::Representation)?;
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::Representation)?;
        let path = self.field.split('.').map(Segment::Key).collect::<Vec<_>>();
        let edits = [LocatedEdit {
            value: value.root(),
            target: &path,
        }];
        let candidate = if previous.is_some() {
            edit::render_text_appends_at(document.root(), &edits)
        } else {
            edit::render_at(document.root(), &edits)
        }
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)?;
        charge(budget, candidate.len())?;
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::Representation)?;
        let expected = references
            .iter()
            .zip(roots)
            .map(|(reference, root)| (reference.target.as_str(), root.target.as_str()))
            .collect::<Vec<_>>();
        native
            .verify_constructed_inline_links(&self.binding, &expected, &document)
            .map_err(|_| Refusal::TargetInvalid)?;
        Ok((candidate, references))
    }
}

impl Declaration {
    fn root_tag_roles(&self) -> [bool; 2] {
        [
            self.container_projection.as_ref(),
            self.direct_parent
                .as_ref()
                .and_then(|parent| parent.container_projection.as_ref()),
        ]
        .map(|rule| rule.is_some_and(|rule| rule.root_tags))
    }

    fn has_container_projection(&self) -> bool {
        self.container_projection.is_some()
            || self
                .direct_parent
                .as_ref()
                .is_some_and(|parent| parent.container_projection.is_some())
    }

    fn parent_links(&self) -> &[AnchoredLinkedRecord] {
        self.direct_parent
            .as_ref()
            .map_or(&[], |parent| &parent.linked_records)
    }

    fn linked_descendants(&self) -> Vec<&AnchoredLinkedRecord> {
        let mut descendants = Vec::new();
        for record in self.linked_records.iter().chain(self.parent_links()) {
            record.descendants(&mut descendants);
        }
        for child in &self.inline_children {
            child.linked_declarations(&mut descendants);
        }
        descendants
    }
    fn check_nested_objects(
        &self,
        members: &[&str],
        targets: &[&str],
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<(), Error> {
        if self.nested_objects.is_empty() {
            return Ok(());
        }
        if self.nested_objects.len() > 8 {
            return Err(invalid("fresh nested object declarations exceed eight"));
        }
        let empty = RawDocument::parse(b"{}")?;
        let mut validated = BTreeSet::new();
        for (source, target) in &self.nested_objects {
            let attr = fields::attribute(reference, &self.source_object, source)?;
            let child = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("fresh nested object source has no declared owner"))?;
            let source_prefix = format!("{source}.");
            let target_prefix = format!("{target}.");
            if !path(source)
                || !path(target)
                || !validated.insert(target)
                || self
                    .nested_source_target
                    .as_deref()
                    .is_some_and(|existing| super::super::record_groups::overlaps(existing, target))
                || attr["type"] != "object_t"
                || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("optional" | "recommended")
                )
                || !members
                    .iter()
                    .any(|field| field.starts_with(&source_prefix))
                || !self.fields.iter().any(|field| {
                    field.source.starts_with(&source_prefix)
                        && field.target.starts_with(&target_prefix)
                })
                || targets.iter().any(|field| {
                    super::super::record_groups::overlaps(target, field)
                        && !field.starts_with(&target_prefix)
                })
                || reference["objects"][child]["constraints"]["at_least_one"].is_array()
                || reference["objects"][child]["attributes"]
                    .as_object()
                    .is_none_or(|attributes| {
                        attributes
                            .values()
                            .any(|member| member["requirement"] == "required")
                    })
            {
                return Err(invalid(
                    "fresh nested object needs a mapped optional singleton admitting an empty object",
                ));
            }
            self.check_value(
                native,
                None,
                target,
                LinkedRecordValue::EmptyObject(empty.root()),
            )?;
        }
        for (source, target) in &self.nested_objects {
            for (other_source, other_target) in &self.nested_objects {
                let below = |parent: &str, child: &str| {
                    child
                        .strip_prefix(parent)
                        .is_some_and(|suffix| suffix.starts_with('.'))
                };
                if below(source, other_source) != below(target, other_target) {
                    return Err(invalid(
                        "fresh nested object ancestry differs between source and target",
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_untagged_selectors(&self, targets: &[&str]) -> Result<(), Error> {
        let selectors = self
            .untagged_selectors
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        if selectors.len() > 16
            || !distinct(&selectors)
            || selectors.iter().any(|selector| {
                !path(selector)
                    || targets
                        .iter()
                        .any(|target| super::super::record_groups::overlaps(selector, target))
            })
        {
            return Err(invalid(
                "untagged fresh selectors must be bounded distinct unwritten paths",
            ));
        }
        Ok(())
    }

    fn compile_literal_text_enums(
        &self,
        reference: &Value,
    ) -> Result<BTreeMap<String, BTreeSet<String>>, Error> {
        let mut enums = BTreeMap::new();
        let attributes = &reference["objects"][&self.source_object]["attributes"];
        for source in &self.literal_text_enums {
            if !name(source)
                || !self.fields.iter().any(|field| {
                    field.source == *source
                        && matches!(field.source_encoding, ObjectTextSourceEncoding::Text)
                })
                || enums.contains_key(source)
            {
                return Err(invalid(
                    "literal text enums require distinct direct text projections",
                ));
            }
            let attribute = &attributes[source];
            if !crate::conversion::source_text::text_type(reference, attribute)
                || !matches!(attribute.get("is_array"), None | Some(Value::Bool(false)))
                || !matches!(
                    attribute["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "literal text enum requires a declared scalar source text member",
                ));
            }
            let vocabulary = attribute["enum"]
                .as_object()
                .filter(|values| !values.is_empty() && values.len() <= 128)
                .ok_or_else(|| invalid("bounded pinned text enum required"))?;
            if vocabulary
                .keys()
                .any(|key| key.is_empty() || key.len() > 256 || key.chars().any(char::is_control))
            {
                return Err(invalid("invalid pinned text enum member"));
            }
            enums.insert(source.clone(), vocabulary.keys().cloned().collect());
        }
        Ok(enums)
    }

    fn required_root(&self, reference: &Value, class: &str) -> bool {
        let attrs = &reference["classes"][class]["attributes"];
        match self.source_path.as_slice() {
            [root] if !self.project_parent_root => attrs[root]["requirement"] == "required",
            [root, child] if self.project_parent_root => {
                let parent = &attrs[root];
                let Some(owner) = parent["object_type"].as_str() else {
                    return false;
                };
                let parent_shape = &reference["objects"][owner];
                let Some(members) = parent_shape["attributes"].as_object() else {
                    return false;
                };
                parent["requirement"] == "required"
                    && members
                        .get(child)
                        .is_some_and(|attr| attr["requirement"] == "required")
                    && members
                        .iter()
                        .all(|(name, attr)| name == child || attr["requirement"] != "required")
                    && parent_shape
                        .get("constraints")
                        .is_none_or(|value| value.as_object().is_some_and(Map::is_empty))
            }
            _ => false,
        }
    }

    fn members(&self) -> Vec<&str> {
        self.fields
            .iter()
            .map(|f| f.source.as_str())
            .chain(
                self.prepend_scalar_text
                    .iter()
                    .map(|rule| rule.source.as_str()),
            )
            .chain(
                self.databucket_type
                    .then_some(["type_id", "type"])
                    .into_iter()
                    .flatten(),
            )
            .chain(
                self.inline_text_records
                    .iter()
                    .map(|rule| rule.source.as_str()),
            )
            .chain(
                self.databucket_addresses
                    .then_some(["hostname", "ip"])
                    .into_iter()
                    .flatten(),
            )
            .chain(
                self.inline_children
                    .iter()
                    .flat_map(AnchoredChildCollection::source_fields),
            )
            .chain(self.compose_registry_value_path.then_some("path"))
            .chain(self.booleans.iter().map(|f| f.source.as_str()))
            .chain(self.direct_parent.iter().map(|_| direct_parent::SOURCE))
            .chain(
                self.container_projection
                    .iter()
                    .map(|_| process_container_projection::SOURCE),
            )
            .chain(
                self.ancestry
                    .iter()
                    .map(|_| super::process_ancestry_projection::SOURCE),
            )
            .chain(self.integers.iter().map(|f| f.source.as_str()))
            .chain(
                self.environment
                    .iter()
                    .map(|environment| environment.source.as_str()),
            )
            .chain(
                self.enumerations
                    .iter()
                    .flat_map(|e| [e.source.as_str(), e.source_label.as_str()]),
            )
            .chain(self.identity.iter().flat_map(|identity| {
                ["uid", "uid_numeric"]
                    .into_iter()
                    .chain(identity.alternate())
            }))
            .chain(
                self.identity_layout
                    .iter()
                    .flat_map(|layout| layout.members().into_iter().map(|(source, _)| source)),
            )
            .chain(
                self.date_pairs
                    .iter()
                    .flat_map(AnchoredLinkedDatePair::sources),
            )
            .chain(self.timestamps.iter().flat_map(RecordTimestamp::sources))
            .chain(self.linked_records.iter().map(|r| r.source.as_str()))
            .collect()
    }
    fn targets(&self) -> Vec<&str> {
        self.fields
            .iter()
            .map(|f| f.target.as_str())
            .chain(
                self.databucket_type
                    .then_some([
                        "sub_type",
                        databucket::KIND_REF,
                        databucket::LABEL_REF,
                        databucket::UNMAPPED_CODE,
                    ])
                    .into_iter()
                    .flatten(),
            )
            .chain(
                self.inline_text_records
                    .iter()
                    .map(|rule| rule.target.as_str()),
            )
            .chain(
                self.databucket_addresses
                    .then_some([
                        databucket::ADDRESS_REF,
                        databucket::HOSTNAME_REF,
                        databucket::IP_REF,
                    ])
                    .into_iter()
                    .flatten(),
            )
            .chain(
                self.inline_children
                    .iter()
                    .flat_map(AnchoredChildCollection::targets),
            )
            .chain(self.compose_registry_value_path.then_some("path"))
            .chain(self.booleans.iter().map(|f| f.target.as_str()))
            .chain(self.direct_parent.iter().map(|_| direct_parent::TARGET))
            .chain(
                self.ancestry
                    .iter()
                    .map(|ancestry| ancestry.target.as_str()),
            )
            .chain(
                self.integers
                    .iter()
                    .flat_map(|f| f.targets().map(String::as_str)),
            )
            .chain(
                self.enumerations
                    .iter()
                    .flat_map(AnchoredLinkedEnumeration::targets),
            )
            .chain(
                self.identity
                    .iter()
                    .flat_map(AnchoredLinkedIdentity::targets),
            )
            .chain(
                self.identity_layout
                    .iter()
                    .flat_map(identity_layout::Layout::targets),
            )
            .chain(self.environment.iter().flat_map(|environment| {
                [
                    environment.values.as_str(),
                    environment.separators.as_str(),
                    environment.capture_field.as_str(),
                ]
            }))
            .chain(self.scope.iter().map(|(path, _)| path.as_str()))
            .chain(self.date_pairs.iter().map(|pair| pair.target.as_str()))
            .chain(self.timestamps.iter().flat_map(RecordTimestamp::targets))
            .chain(self.presence_constants.iter().map(|c| c.target.as_str()))
            .chain(
                self.root_reference_list
                    .iter()
                    .filter_map(|r| r.inverse_field.as_deref()),
            )
            .chain(self.linked_records.iter().filter_map(|child| {
                child
                    .inline_reference
                    .as_ref()?
                    .member(&self.target_collection)
            }))
            .collect()
    }
    fn selectors_for(&self, source: Option<&str>) -> Vec<(&str, Option<&str>)> {
        self.scope
            .iter()
            .map(|(path, value)| (path.as_str(), Some(value.as_str())))
            .chain(
                self.presence_constants
                    .iter()
                    .filter(|constant| Some(constant.source.as_str()) == source)
                    .filter_map(|constant| {
                        constant
                            .value
                            .as_str()
                            .map(|value| (constant.target.as_str(), Some(value)))
                    }),
            )
            .chain(
                self.untagged_selectors
                    .iter()
                    .map(|path| (path.as_str(), None)),
            )
            .collect()
    }
    fn check_value(
        &self,
        native: &ValidationPlan,
        source: Option<&str>,
        target: &str,
        kind: LinkedRecordValue<'_>,
    ) -> Result<(), Error> {
        if !native.linked_record_value(
            &self.target_collection,
            target,
            &self.selectors_for(source),
            kind,
        ) {
            return Err(invalid(format!(
                "fresh root target {}.{target} must admit the declared native value",
                self.target_collection
            )));
        }
        Ok(())
    }
}
/// Creates distinct roots with optional identity and an explicit singleton reference.
/// Original-input hashes are transaction preconditions, not signatures or publication receipts.
pub struct FreshLinkedRecordPlan<'a> {
    prepared: Prepared,
    native: &'a ValidationPlan,
}
pub(in crate::conversion) struct Prepared {
    declaration: Declaration,
    flat_owner: bool,
    selector: SourceObjectSelector,
    fields: fields::Prepared,
    databucket_type: Option<databucket::DatabucketType>,
    inline_text_records: Option<inline_text_records::Prepared>,
    inline_children: Vec<children::Prepared>,
    literal_text_enums: BTreeMap<String, BTreeSet<String>>,
    email_addresses: Option<std::sync::Arc<crate::validation::lexical::Rule>>,
    enumerations: Vec<linked::enumerations::Prepared>,
    date_pairs: Vec<linked::PreparedDatePair>,
    timestamps: Vec<fields::ScopedTimestamp>,
    presence: source_presence::Plan,
    linked: Vec<linked::Prepared>,
    identity_required: (bool, bool, bool),
    direct_parent: Option<direct_parent::Prepared>,
    container_fingerprint: Option<process_container_fingerprint_projection::Prepared>,
}
#[derive(Debug, Serialize)]
pub struct FreshLinkedRecordResult {
    pub candidate: String,
    pub source_sha256: String,
    pub context_sha256: String,
    pub candidate_sha256: String,
    pub roots: Vec<RecordPair>,
    pub fields: Vec<RecordPair>,
    pub references: Vec<RecordPair>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub source_advisories: Vec<SourceAdvisory>,
    /// Original context owners moved to the first element of a newly extended pool.
    /// Reference strings are never rewritten; invalid resulting relations refuse the candidate.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub context_relocations: Vec<RecordPair>,
    pub unconverted_source_paths: Vec<String>,
    pub absent: Vec<String>,
    pub empty_collections: Vec<String>,
}
fn distinct(paths: &[&str]) -> bool {
    paths.iter().enumerate().all(|(i, p)| {
        paths[..i]
            .iter()
            .all(|other| !super::super::record_groups::overlaps(p, other))
    })
}
impl Prepared {
    pub(in crate::conversion) fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        super::super::source_owned::declaration_budget(declaration, 0, &mut 4096)?;
        let declaration: Declaration = serde_json::from_value(declaration.clone())?;
        let members = declaration.members();
        let targets = declaration.targets();
        declaration.check_untagged_selectors(&targets)?;
        const MAX_FIELDS: usize = 128;
        if declaration.source_path.is_empty()
            || declaration.source_path.len() > 16
            || declaration.source_path.iter().any(|p| !name(p))
            || !(name(&declaration.source_object)
                || declaration
                    .source_object
                    .split_once('/')
                    .is_some_and(|(extension, object)| name(extension) && name(object)))
            || !path(&declaration.target_collection)
            || members.is_empty()
            || members.len() > MAX_FIELDS
            || targets.len() > MAX_FIELDS
            || declaration.date_pairs.len() + declaration.timestamps.len() > 12
            || members.iter().any(|p| !path(p))
            || targets.iter().any(|p| !path(p))
            || !distinct(&members)
            || !distinct(&targets)
            || declaration.fields.iter().any(|f| {
                !matches!(
                    f.source_encoding,
                    ObjectTextSourceEncoding::Text
                        | ObjectTextSourceEncoding::TextArray
                        | ObjectTextSourceEncoding::JsonValue { .. }
                )
            })
        {
            return Err(invalid(
                "fresh roots require bounded distinct typed fields and sources",
            ));
        }
        if declaration.inline_children.iter().any(|child| {
            child
                .linked_records
                .iter()
                .any(|link| link.inline_reference.is_none())
                || child.uses_urls()
        }) {
            return Err(invalid(
                "fresh inline children require typed members or direct inline bindings",
            ));
        }
        declaration.check_nested_objects(&members, &targets, reference, native)?;
        children::check_fresh(&declaration.inline_children)?;
        linked::identity::check(declaration.identity.as_ref())?;
        for rule in &declaration.integers {
            integers::check_decimal_limit(rule)?;
        }
        if declaration
            .scope
            .as_ref()
            .is_some_and(|(_, value)| value.trim().is_empty() || value.len() > 256)
            || declaration.presence_constants.iter().any(|constant| {
                !path(&constant.source)
                    || !members.contains(&constant.source.as_str())
                    || !(constant.value.is_boolean()
                        || constant
                            .value
                            .as_str()
                            .is_some_and(|v| !v.trim().is_empty() && v.len() <= 256))
            })
        {
            return Err(invalid(
                "fresh constants require bounded values and mapped source members",
            ));
        }
        if let Some(rule) = &declaration.prepend_scalar_text {
            rule.check(&declaration, reference)?;
        }
        let singletons = &declaration.singleton_text_arrays;
        if singletons.len() > 32
            || singletons.iter().collect::<BTreeSet<_>>().len() != singletons.len()
            || singletons.iter().any(|target| {
                !declaration.fields.iter().any(|f| {
                    f.target == *target
                        && matches!(f.source_encoding, ObjectTextSourceEncoding::Text)
                })
            })
        {
            return Err(invalid(
                "singleton text arrays require distinct scalar-text field targets",
            ));
        }
        let source = declaration.source_path.join(".");
        let source_path: Vec<_> = source.split('.').collect();
        let selector = SourceObjectSelector::from_reference(reference, class, &source_path)?;
        if selector.object_type() != declaration.source_object {
            return Err(invalid("fresh roots require the declared source object"));
        }
        let required_array = declaration.source_path.len() == 1
            && declaration.target_shape == RootShape::Array
            && declaration.root_reference.is_none()
            && declaration.root_reference_list.is_none()
            && declaration.source_reference_witness.is_none();
        if (declaration.project_parent_root && !declaration.require_source)
            || (declaration.require_source
                && (!declaration.required_root(reference, class)
                    || !(selector.is_singleton() || required_array)))
        {
            return Err(invalid(
                "required fresh root needs a pinned required singleton or direct object collection",
            ));
        }
        if let Some(witness) = &declaration.source_reference_witness {
            let member = &reference["classes"][class]["attributes"][&witness.source];
            if !declaration.require_source
                || !name(&witness.source)
                || !path(&witness.reference)
                || !native.singleton_scalar(&witness.reference, true)
                || member["requirement"] != "required"
                || !crate::conversion::source_text::scalar(reference, member)
            {
                return Err(invalid(
                    "fresh context witness requires a pinned source text and native reference",
                ));
            }
            let names: BTreeSet<_> = witness
                .targets
                .iter()
                .map(|target| &target.binding)
                .collect();
            if names.is_empty() || names.len() > 16 || names.len() != witness.targets.len() {
                return Err(invalid(
                    "fresh context witness requires bounded distinct reference bindings",
                ));
            }
            for target in &witness.targets {
                native.check_reference_binding(
                    &target.binding,
                    &witness.reference,
                    &target.target,
                    Some(crate::model::relations::ValueType::String),
                )?;
            }
        }
        if declaration.nested_source_target.is_some() && declaration.nested_source_root.is_none() {
            return Err(invalid("a nested target requires a pinned source object"));
        }
        if let Some(child) = &declaration.nested_source_root {
            let attr = fields::attribute(reference, &declaration.source_object, child)?;
            let prefix = format!("{child}.");
            let child_owner = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("fresh nested source root needs a pinned object type"))?;
            let explicit_target = declaration.nested_source_target.as_deref();
            let valid_presence = if explicit_target.is_some() {
                matches!(
                    attr["requirement"].as_str(),
                    Some("optional" | "recommended")
                )
            } else {
                declaration.require_source && attr["requirement"] == "required"
            };
            if !valid_presence
                || !name(child)
                || attr["type"] != "object_t"
                || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                || !members.iter().any(|member| member.starts_with(&prefix))
            {
                return Err(invalid(
                    "fresh nested source root needs a declared mapped singleton",
                ));
            }
            fields::require_members(
                &members,
                &reference["objects"][child_owner],
                &prefix,
                fields::PresenceCoverage::ProjectAll,
            )?;
            if let Some(target) = explicit_target {
                let target_prefix = format!("{target}.");
                let anchored = declaration
                    .fields
                    .iter()
                    .filter(|field| field.source.starts_with(&prefix))
                    .any(|field| field.target.starts_with(&target_prefix));
                if !path(target)
                    || !anchored
                    || targets.iter().any(|written| {
                        super::super::record_groups::overlaps(written, target)
                            && !written.starts_with(&target_prefix)
                    })
                {
                    return Err(invalid(
                        "nested source projection needs an exclusive native object",
                    ));
                }
                let empty = RawDocument::parse(b"{}")?;
                declaration.check_value(
                    native,
                    None,
                    target,
                    LinkedRecordValue::EmptyObject(empty.root()),
                )?;
            }
        }
        if declaration.compose_registry_value_path {
            if !declaration.require_source
                || declaration.target_shape != RootShape::Scalar
                || declaration.source_object != "win/reg_value"
                || declaration.target_collection != "registry"
                || !declaration.fields.iter().any(|field| {
                    field.source == "name"
                        && field.target == "value"
                        && matches!(field.source_encoding, ObjectTextSourceEncoding::Text)
                })
            {
                return Err(invalid(
                    "Registry value path requires the current scalar value owner and name",
                ));
            }
            crate::conversion::object_text::check_source_field(
                &source_path,
                &declaration.source_object,
                "path",
                ObjectTextSourceEncoding::Text,
                reference,
                class,
            )?;
            declaration.check_value(native, None, "path", LinkedRecordValue::Text)?;
        }
        if declaration.registry_default_value_marker
            && (!declaration.compose_registry_value_path
                || !native.context_witness_scalar(
                    super::registry_value_full_path::DEFAULT_MARKER,
                    "boolean",
                ))
        {
            return Err(invalid(
                "Registry default marker requires a declared scalar Boolean target",
            ));
        }
        if declaration.allow_flat_scalar_owner
            && (declaration.target_shape != RootShape::Scalar
                || !declaration.require_source
                || members.len() != declaration.fields.len()
                || targets.len() != declaration.fields.len()
                || declaration.root_reference.is_some()
                || declaration.root_reference_list.is_some()
                || declaration.source_reference_witness.is_some()
                || declaration.nested_source_root.is_some()
                || !declaration.singleton_text_arrays.is_empty()
                || declaration.fields.iter().any(|field| {
                    !name(&field.target)
                        || !matches!(field.source_encoding, ObjectTextSourceEncoding::Text)
                }))
        {
            return Err(invalid(
                "implicit fresh owner requires a required singleton with direct text members",
            ));
        }
        let flat_markers: Vec<_> = declaration
            .untagged_selectors
            .iter()
            .map(|marker| format!("{}.{marker}", declaration.target_collection))
            .collect();
        let flat_selectors: Vec<_> = flat_markers
            .iter()
            .map(|marker| (marker.as_str(), None))
            .collect();
        let flat_owner = declaration.allow_flat_scalar_owner
            && native.implicit_scalar_text_owner(
                &declaration.target_collection,
                &targets,
                &flat_selectors,
            )?;
        if !flat_owner {
            let native_root = native.object_selector(&declaration.target_collection)?;
            match declaration.target_shape {
                RootShape::Array if !native_root.admits_root_array() => {
                    return Err(invalid("fresh roots require a native root array"));
                }
                RootShape::Scalar
                    if !selector.is_singleton() || !native_root.admits_scalar_path() =>
                {
                    return Err(invalid(
                        "scalar fresh roots require a singleton source and native scalar owner",
                    ));
                }
                _ => {}
            }
        }
        let permits_untagged = |marker: &str| {
            if declaration.allow_flat_scalar_owner {
                native.linked_record_accepts_untagged(&declaration.target_collection, marker)
            } else {
                native.linked_record_optional_selector(&declaration.target_collection, marker)
            }
        };
        if !flat_owner
            && declaration
                .untagged_selectors
                .iter()
                .any(|marker| !permits_untagged(marker))
        {
            return Err(invalid(
                "omitted fresh marker must be a native optional selector on this owner",
            ));
        }
        let mut remaining = linked::MAX_DECLARATIONS;
        linked::check(
            &declaration.linked_records,
            &mut BTreeSet::new(),
            0,
            &mut remaining,
        )?;
        linked::check(
            declaration.parent_links(),
            &mut BTreeSet::new(),
            1,
            &mut remaining,
        )?;
        let descendants = declaration.linked_descendants();
        if descendants.len() > linked::MAX_DECLARATIONS {
            return Err(invalid(
                "fresh linked records exceed the shared declaration limit",
            ));
        }
        linked::check_writers(&descendants, &declaration.target_collection)?;
        if let Some(reference) = &declaration.root_reference_list {
            if declaration.root_reference.is_some()
                || selector.is_singleton()
                || !name(&reference.binding)
                || reference
                    .inverse_field
                    .as_deref()
                    .is_some_and(|field| !name(field))
                || !path(&reference.field)
                || super::super::record_groups::overlaps(
                    &reference.field,
                    &declaration.target_collection,
                )
                || descendants
                    .iter()
                    .flat_map(|r| r.owned_paths())
                    .any(|path| super::super::record_groups::overlaps(&reference.field, &path))
            {
                return Err(invalid(
                    "fresh reference list requires a distinct singleton owner and source array",
                ));
            }
            native.check_inline_record_list(
                &reference.binding,
                &reference.field,
                &declaration.target_collection,
                reference.inverse_field.as_deref(),
                reference.select_alternative,
            )?;
            if let Some(inverse) = &reference.inverse_field {
                let (owner, _) = reference
                    .field
                    .rsplit_once('.')
                    .ok_or_else(|| invalid("fresh reference list owner missing"))?;
                let pointer = serde_json::to_vec(&format!("/{}", owner.replace('.', "/")))?;
                let raw = RawDocument::parse(&pointer)?;
                declaration.check_value(
                    native,
                    None,
                    inverse,
                    LinkedRecordValue::Constant(raw.root()),
                )?;
            }
        }
        if let Some(reference) = &declaration.root_reference {
            if !name(&reference.binding)
                || !path(&reference.field)
                || !selector.is_singleton()
                || reference.field.rsplit_once('.').is_none()
                // A declared dotted leaf may have implicit scalar object prefixes.
                // This proves the entire path without demanding synthetic owner fields.
                || !native.singleton_scalar(&reference.field, true)
                || super::super::record_groups::overlaps(
                    &reference.field,
                    &declaration.target_collection,
                )
                || descendants
                    .iter()
                    .flat_map(|r| r.owned_paths())
                    .any(|path| super::super::record_groups::overlaps(&reference.field, &path))
            {
                return Err(invalid(
                    "fresh root reference requires distinct singleton source and native field",
                ));
            }
            native.check_inline_record_construction(
                &reference.binding,
                &reference.field,
                &declaration.target_collection,
                reference.select_alternative,
            )?;
        }
        if let Some((path, value)) = &declaration.scope {
            let encoded = serde_json::to_vec(value)?;
            let document = RawDocument::parse(&encoded)?;
            declaration.check_value(
                native,
                None,
                path,
                LinkedRecordValue::Constant(document.root()),
            )?;
        }
        for constant in &declaration.presence_constants {
            let encoded = serde_json::to_vec(&constant.value)?;
            let document = RawDocument::parse(&encoded)?;
            declaration.check_value(
                native,
                Some(&constant.source),
                &constant.target,
                LinkedRecordValue::Constant(document.root()),
            )?;
        }
        linked::identity::check_targets(
            declaration.identity.as_ref(),
            native,
            &declaration.target_collection,
            &declaration.selectors_for(None),
        )?;
        if let Some(layout) = &declaration.identity_layout {
            layout.check(&declaration, native)?;
        }
        let email_addresses = if declaration.email_address_roles {
            let attrs = &reference["objects"][&declaration.source_object]["attributes"];
            let from = &attrs["from"];
            let to = &attrs["to"];
            if declaration.source_object != "email"
                || !declaration.require_source
                || declaration.target_collection != "email"
                || from["type"] != "email_t"
                || from["is_array"] == true
                || to["type"] != "email_t"
                || to["is_array"] != true
                || !declaration
                    .singleton_text_arrays
                    .iter()
                    .any(|path| path == "from.address")
                || !declaration.fields.iter().any(|field| {
                    field.source == "from"
                        && field.target == "from.address"
                        && matches!(field.source_encoding, ObjectTextSourceEncoding::Text)
                })
                || !declaration.fields.iter().any(|field| {
                    field.source == "to"
                        && field.target == "to.address"
                        && matches!(field.source_encoding, ObjectTextSourceEncoding::TextArray)
                })
            {
                return Err(invalid(
                    "Email address roles require the pinned scalar From and ordered To mappings",
                ));
            }
            Some(crate::validation::lexical::Rule::ocsf_email()?)
        } else {
            None
        };
        let literal_text_enums = declaration.compile_literal_text_enums(reference)?;
        let fields = fields::Prepared::compile_members_and_scalars(
            declaration
                .fields
                .iter()
                .filter(|field| !literal_text_enums.contains_key(&field.source)),
            &declaration
                .booleans
                .iter()
                .map(|field| (field.source.as_str(), fields::MemberEncoding::Boolean))
                .chain(declaration.prepend_scalar_text.iter().map(|rule| {
                    (
                        rule.source.as_str(),
                        fields::MemberEncoding::Text(ObjectTextSourceEncoding::Text),
                    )
                }))
                .chain(
                    declaration
                        .integers
                        .iter()
                        .map(AnchoredRecordInteger::member_encoding),
                )
                .chain(
                    declaration
                        .identity_layout
                        .iter()
                        .flat_map(identity_layout::Layout::members),
                )
                .chain(
                    declaration
                        .timestamps
                        .iter()
                        .filter(|pair| {
                            pair.source_field.contains('.')
                                || pair.source_datetime_field.contains('.')
                        })
                        .flat_map(|pair| {
                            [
                                (
                                    pair.source_field.as_str(),
                                    fields::MemberEncoding::Timestamp,
                                ),
                                (
                                    pair.source_datetime_field.as_str(),
                                    fields::MemberEncoding::Datetime,
                                ),
                            ]
                        }),
                )
                .collect::<Vec<_>>(),
            &declaration.source_object,
            &source,
            (&members, declaration.source_presence),
            reference,
            class,
        )?;
        for field in &declaration.fields {
            let kind = if matches!(field.source_encoding, ObjectTextSourceEncoding::TextArray)
                || declaration.singleton_text_arrays.contains(&field.target)
            {
                LinkedRecordValue::TextArray
            } else if matches!(field.source_encoding, ObjectTextSourceEncoding::Text) {
                LinkedRecordValue::TextOrRawKeyword
            } else {
                LinkedRecordValue::Text
            };
            if flat_owner {
                let owner = &declaration.target_collection;
                let absolute = format!("{owner}.{}", field.target);
                if !native.linked_record_value(
                    "",
                    &absolute,
                    &flat_selectors,
                    LinkedRecordValue::Text,
                ) {
                    return Err(invalid(format!(
                        "implicit fresh member {absolute} is not admitted"
                    )));
                }
            } else {
                declaration.check_value(native, Some(&field.source), &field.target, kind)?;
            }
            if let ObjectTextSourceEncoding::JsonValue { object_only, .. } = field.source_encoding
                && !native.admits_owner_json_value(
                    &declaration.target_collection,
                    &field.target,
                    &declaration.selectors_for(Some(&field.source)),
                    object_only,
                )
            {
                return Err(invalid(
                    "fresh JSON target requires an applicable native JSON-text binding",
                ));
            }
        }
        for field in &declaration.booleans {
            declaration.check_value(
                native,
                Some(&field.source),
                &field.target,
                LinkedRecordValue::Boolean,
            )?;
        }
        let attrs = &reference["objects"][&declaration.source_object]["attributes"];
        for rule in &declaration.integers {
            let attr = fields::attribute(reference, &declaration.source_object, &rule.source)?;
            integers::prepare_field(rule, attr)?;
            declaration.check_value(
                native,
                Some(&rule.source),
                &rule.target,
                LinkedRecordValue::Integer,
            )?;
            if let Some(decimal) = &rule.decimal {
                declaration.check_value(
                    native,
                    Some(&rule.source),
                    &decimal.target,
                    LinkedRecordValue::IntegerDecimal {
                        max_bytes: decimal.max_bytes,
                    },
                )?;
            }
        }
        if let Some(ancestry) = &declaration.ancestry {
            ancestry.check(
                reference,
                &declaration.source_object,
                &declaration.target_collection,
                native,
            )?;
        }
        if declaration.has_container_projection() {
            if declaration.source_object != "process"
                || declaration.source_path != ["process"]
                || declaration.target_collection != "process"
                || declaration.target_shape != RootShape::Scalar
                || descendants
                    .iter()
                    .flat_map(|record| record.owned_paths())
                    .any(|path| {
                        [
                            process_container_projection::POOL,
                            process_container_projection::OBSERVATION,
                        ]
                        .into_iter()
                        .any(|pool| crate::conversion::record_groups::overlaps(pool, &path))
                    })
            {
                return Err(invalid(
                    "Process container requires independent native pools under a scalar Process selection",
                ));
            }
            if let Some(container) = &declaration.container_projection {
                container.check(reference, "process", native)?;
            }
        }
        let container_fingerprint = declaration
            .container_fingerprint
            .as_ref()
            .map(|rule| {
                if declaration.container_projection.is_none()
                    || !declaration
                        .direct_parent
                        .as_ref()
                        .is_some_and(|parent| parent.container_projection.is_some())
                {
                    return Err(invalid(
                        "Fingerprints require both native Process container roles",
                    ));
                }
                process_container_fingerprint_projection::Prepared::compile(rule, reference, native)
            })
            .transpose()?;
        let direct_parent = declaration
            .direct_parent
            .as_ref()
            .map(|parent| {
                if declaration.source_object != "process"
                    || declaration.source_path != ["process"]
                    || declaration.target_collection != "process"
                    || declaration.target_shape != RootShape::Scalar
                {
                    return Err(invalid("a direct parent requires the scalar Process owner"));
                }
                parent.compile(reference, class, native)
            })
            .transpose()?;
        if let Some(environment) = &declaration.environment {
            environment.check(
                reference,
                &declaration.source_object,
                &declaration.target_collection,
                native,
                &declaration.selectors_for(None),
            )?;
        }
        let identity_required =
            linked::identity::required(declaration.identity.as_ref(), attrs, reference)?;
        let mut enumerations = Vec::new();
        for rule in &declaration.enumerations {
            rule.check()?;
            let compiled = if rule.source.contains('.') || rule.source_label.contains('.') {
                linked::enumerations::Prepared::compile_linked(
                    rule,
                    reference,
                    &declaration.source_object,
                )?
            } else {
                linked::enumerations::Prepared::compile(rule, attrs)?
            };
            enumerations.push(compiled);
            rule.check_targets(
                native,
                &declaration.target_collection,
                &declaration.selectors_for(Some(&rule.source)),
                &declaration.selectors_for(Some(&rule.source_label)),
            )?;
        }
        let date_pairs = declaration
            .date_pairs
            .iter()
            .map(|pair| {
                for source in pair.sources() {
                    declaration.check_value(
                        native,
                        Some(source),
                        &pair.target,
                        LinkedRecordValue::NativeDatePair,
                    )?;
                }
                pair.compile(reference, &declaration.source_object)
            })
            .collect::<Result<_, Error>>()?;
        let timestamps = declaration
            .timestamps
            .iter()
            .map(|pair| {
                let selectors = declaration.selectors_for(Some(&pair.source_field));
                let exact_epoch = [LinkedRecordValue::Timestamp, LinkedRecordValue::Integer]
                    .into_iter()
                    .any(|kind| {
                        native.linked_record_value(
                            &declaration.target_collection,
                            &pair.target_millis,
                            &selectors,
                            kind,
                        )
                    });
                if !exact_epoch {
                    return Err(invalid(
                        "fresh epoch target requires a scalar date or signed long",
                    ));
                }
                declaration.check_value(
                    native,
                    Some(&pair.source_datetime_field),
                    &pair.target_datetime,
                    LinkedRecordValue::Text,
                )?;
                fields::ScopedTimestamp::compile(pair, reference, &declaration.source_object)
            })
            .collect::<Result<_, _>>()?;
        let presence = source_presence::Plan::compile_with_record_domains(
            reference,
            &declaration.source_object,
        )?;
        let linked = declaration
            .linked_records
            .iter()
            .map(|record| {
                linked::Prepared::compile_fresh(
                    record,
                    (&declaration.source_object, &source),
                    (
                        &declaration.target_collection,
                        &declaration.selectors_for(None),
                    ),
                    reference,
                    class,
                    std::slice::from_ref(native),
                )
            })
            .collect::<Result<_, _>>()?;
        let databucket_type = if declaration.databucket_type {
            if declaration.source_path != ["databucket"]
                || declaration.source_object != "databucket"
                || declaration.target_collection != "entity.target"
                || declaration.target_shape != RootShape::Array
                || !declaration.scope.as_ref().is_some_and(|(path, value)| {
                    path == "ecspect.context.role" && value == "databucket"
                })
            {
                return Err(invalid(
                    "Databucket type requires the reported bucket occurrence",
                ));
            }
            declaration.check_value(native, None, "sub_type", LinkedRecordValue::Text)?;
            for (name, field) in [
                (
                    "resource_source_entity_databucket_type_kind_ref",
                    databucket::KIND_REF,
                ),
                (
                    "resource_source_entity_databucket_type_label_ref",
                    databucket::LABEL_REF,
                ),
            ] {
                declaration.check_value(native, None, field, LinkedRecordValue::Text)?;
                native.check_reference_binding(
                    name,
                    &format!("entity.target.{field}"),
                    "entity.target.sub_type",
                    Some(crate::model::relations::ValueType::String),
                )?;
            }
            for code in [b"0".as_slice(), b"99"] {
                let raw = RawDocument::parse(code)?;
                declaration.check_value(
                    native,
                    None,
                    databucket::UNMAPPED_CODE,
                    LinkedRecordValue::LongConstant(raw.root()),
                )?;
            }
            Some(databucket::DatabucketType::compile(reference)?)
        } else {
            None
        };
        if declaration.databucket_addresses {
            if !declaration.databucket_type
                || !native.object_selector("related")?.admits_root_array()
            {
                return Err(invalid(
                    "Databucket addresses require fresh occurrence and related array",
                ));
            }
            for (field, kind) in [("hostname", "hostname_t"), ("ip", "ip_t")] {
                let attr = fields::attribute(reference, "databucket", field)?;
                if attr["type"] != kind
                    || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                {
                    return Err(invalid(
                        "Databucket address requires the pinned scalar source domain",
                    ));
                }
            }
            for (name, field, target, kind) in [
                ("address", databucket::ADDRESS_REF, "related", None),
                (
                    "hostname_ref",
                    databucket::HOSTNAME_REF,
                    "related.hosts",
                    Some(crate::model::relations::ValueType::String),
                ),
                (
                    "ip_ref",
                    databucket::IP_REF,
                    "related.ip",
                    Some(crate::model::relations::ValueType::String),
                ),
            ] {
                declaration.check_value(native, None, field, LinkedRecordValue::Text)?;
                native.check_reference_binding(
                    &format!("resource_source_entity_databucket_{name}"),
                    &format!("entity.target.{field}"),
                    target,
                    kind,
                )?;
            }
        }
        let inline_text_records = declaration
            .inline_text_records
            .as_ref()
            .map(|rule| rule.compile(&declaration, reference, class, native))
            .transpose()?;
        let inline_children = declaration
            .inline_children
            .iter()
            .map(|child| {
                children::Prepared::compile_fresh(
                    child,
                    (&declaration.source_object, &source),
                    &declaration.target_collection,
                    &declaration.selectors_for(None),
                    reference,
                    class,
                    std::slice::from_ref(native),
                )
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            declaration,
            flat_owner,
            selector,
            fields,
            databucket_type,
            inline_text_records,
            inline_children,
            literal_text_enums,
            email_addresses,
            enumerations,
            date_pairs,
            timestamps,
            presence,
            linked,
            identity_required,
            direct_parent,
            container_fingerprint,
        })
    }
    /// Append a new native root for every selected occurrence. Retrying the same
    /// original inputs is deterministic; a modified context requires a new explicit request.
    /// This does not deduplicate publications or authenticate the supplied vocabulary.
    pub(in crate::conversion) fn project(
        &self,
        source: &[u8],
        context: &[u8],
        staged_context: &str,
        preconditions: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        self.project_staged(
            source,
            context,
            staged_context,
            preconditions,
            native,
            false,
        )
    }

    pub(in crate::conversion) fn project_staged(
        &self,
        source: &[u8],
        context: &[u8],
        staged_context: &str,
        preconditions: &FreshRecordPreconditions,
        native: &ValidationPlan,
        defer_reference: bool,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        if source.len() > BUDGET || context.len() > BUDGET || staged_context.len() > BUDGET {
            return Err(Refusal::OutputLimit);
        }
        let source_sha256 = hash(source);
        let context_sha256 = hash(context);
        if preconditions.source_sha256 != source_sha256
            || preconditions.context_sha256 != context_sha256
        {
            return Err(Refusal::Association);
        }
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged =
            RawDocument::parse(staged_context.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        let target = &self.declaration.target_collection;
        let target_path = target.split('.').collect::<Vec<_>>();
        let seen = observe(original.root(), &target_path);
        if self.declaration.require_absent_target
            && (seen.observation.state != ObservationState::Absent
                || observe(staged.root(), &target_path).observation.state
                    != ObservationState::Absent)
        {
            return Err(Refusal::TargetConflict);
        }
        let pointer = format!("/{}", target.replace('.', "/"));
        // Permit only presence that the planned root can satisfy. In particular,
        // no pre-existing invalid relation may capture a future object.
        let missing_root =
            (seen.observation.state == ObservationState::Absent).then_some(target.as_str());
        // The plan owns this single reference and will produce it together
        // with the new root. Existing refs and unrelated requirements stay
        // subject to the normal context checks.
        let root_reference = self
            .declaration
            .root_reference
            .as_ref()
            .filter(|_| !defer_reference);
        let missing_reference = root_reference.and_then(|reference| {
            let path = reference.field.split('.').collect::<Vec<_>>();
            (observe(original.root(), &path).observation.state == ObservationState::Absent)
                .then(|| format!("/{}", path.join("/")))
        });
        if native
            .validate_fresh_context(&original, missing_root)
            .diagnostics
            .iter()
            .any(|d| {
                let issue = &d.diagnostic;
                let owned_presence = (missing_root.is_some() && issue.path == pointer)
                    || (missing_root == Some("registry")
                        && self.declaration.compose_registry_value_path
                        && issue.path == "/registry/value")
                    || missing_reference.as_deref() == Some(issue.path.as_str());
                issue.code != "required" || !owned_presence
            })
        {
            return Err(Refusal::ContextShape);
        }
        if let Some(witness) = &self.declaration.source_reference_witness {
            let before = witness.check(input.root(), original.root(), native)?;
            let after = witness.check(input.root(), staged.root(), native)?;
            if before != after {
                return Err(Refusal::Association);
            }
        }
        let selection = self
            .selector
            .select(&input)
            .map_err(|_| Refusal::SourceValue)?;
        if self.declaration.require_source && !selection.absent.is_empty() {
            return Err(Refusal::SourceValue);
        }
        let root_list = self
            .declaration
            .root_reference_list
            .as_ref()
            .filter(|_| !selection.occurrences.is_empty());
        let source_list = root_list
            .map(|reference| reference.prior(original.root(), staged.root()))
            .transpose()?
            .flatten();
        let owner = root_list
            .and_then(|reference| reference.field.rsplit_once('.'))
            .map(|(owner, _)| format!("/{}", owner.replace('.', "/")));
        if !selection.occurrences.is_empty()
            && let Some(reference) = root_reference
        {
            if selection.occurrences.len() != 1 {
                return Err(Refusal::SourceValue);
            }
            for document in [&original, &staged] {
                let seen = observe(
                    document.root(),
                    &reference.field.split('.').collect::<Vec<_>>(),
                );
                if seen.observation.state != ObservationState::Absent {
                    return Err(Refusal::TargetConflict);
                }
            }
        }
        let mut budget = BUDGET;
        let fingerprint_context = match (
            &self.container_fingerprint,
            &self.declaration.container_fingerprint,
            selection.occurrences.first(),
        ) {
            (Some(prepared), Some(rule), Some(process)) => {
                prepared.prepare(rule, process.value, staged.root(), &mut budget)?
            }
            _ => None,
        };
        let (hash_context, [mut fingerprint, mut parent_fingerprint]) = match fingerprint_context {
            Some(candidate) => (Some(candidate.context), candidate.reports),
            None => (None, [None, None]),
        };
        let merged_context = hash_context.as_deref().unwrap_or(staged_context);
        let fingerprint_document = hash_context
            .as_ref()
            .map(|candidate| {
                RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::ContextShape)
            })
            .transpose()?;
        let staged = fingerprint_document.as_ref().unwrap_or(&staged);
        let tag_context = if let Some(process) = selection.occurrences.first() {
            process_container_root_tag_projection::prepare(
                self.declaration.root_tag_roles(),
                process.value,
                staged.root(),
                &mut budget,
            )?
        } else {
            None
        };
        let (tag_context, [mut tags, mut parent_tags]) =
            tag_context.map_or((None, [None, None]), |edit| (edit.context, edit.rows));
        let merged_context = tag_context.as_deref().unwrap_or(merged_context);
        let tag_document = tag_context
            .as_ref()
            .map(|candidate| {
                RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::ContextShape)
            })
            .transpose()?;
        let staged = tag_document.as_ref().unwrap_or(staged);
        let declarations = self.declaration.linked_descendants();
        let linked = linked::Construction::new_fresh(declarations, native, &original, staged)?;
        let mut work = children::Construction::new(linked);
        if self.declaration.require_source && !selection.empty_collections.is_empty() {
            work.linked.construct_empty_collection(target)?;
        }
        if self.declaration.project_parent_root
            && let [parent, child] = self.declaration.source_path.as_slice()
        {
            let owner = input.root().get(parent).ok_or(Refusal::SourceValue)?;
            fields::unconverted_members(
                &[child.as_str()],
                owner,
                "",
                &format!("/{parent}"),
                &mut work.unconverted,
                &mut budget,
            )?;
        }
        let scalar_root = self.declaration.target_shape == RootShape::Scalar;
        let mut roots = Vec::new();
        let mut fields = Vec::new();
        let mut default_registry_value = None;
        for occurrence in &selection.occurrences {
            work.remaining_records = work
                .remaining_records
                .checked_sub(1)
                .ok_or(Refusal::OutputLimit)?;
            self.presence
                .validate(occurrence.value)
                .map_err(|_| Refusal::SourceValue)?;
            if let Some(matcher) = &self.email_addresses {
                if let Some(from) = occurrence.value.get("from")
                    && !from.string().is_some_and(|text| matcher.matches(text))
                {
                    return Err(Refusal::SourceValue);
                }
                if let Some(to) = occurrence.value.get("to")
                    && !to.items().is_some_and(|mut items| {
                        items.all(|item| item.string().is_some_and(|text| matcher.matches(text)))
                    })
                {
                    return Err(Refusal::SourceValue);
                }
            }
            for (member, allowed) in &self.literal_text_enums {
                if let Some(value) = occurrence.value.get(member)
                    && !value.string().is_some_and(|text| allowed.contains(text))
                {
                    return Err(Refusal::SourceValue);
                }
            }
            let destination = if scalar_root {
                pointer.clone()
            } else {
                work.linked.next_pointer(target)?
            };
            charge(
                &mut budget,
                occurrence.pointer.len() + destination.len() + 64,
            )?;
            let pointers = (occurrence.pointer.as_str(), destination.as_str());
            let mut values = Map::new();
            let field_start = fields.len();
            self.fields.build_fields(
                &self.declaration.fields,
                occurrence.value,
                pointers,
                (&mut values, &mut fields),
                &mut budget,
            )?;
            if let Some(rule) = &self.declaration.prepend_scalar_text {
                rule.write(
                    occurrence.value,
                    pointers,
                    &mut values,
                    &mut fields,
                    &mut budget,
                )?;
            }
            if let Some((rule, plan)) = self
                .declaration
                .inline_text_records
                .as_ref()
                .zip(self.inline_text_records.as_ref())
            {
                rule.build(
                    plan,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields, &mut work.unconverted),
                    &mut budget,
                )?;
            }
            for (child, prepared) in self
                .declaration
                .inline_children
                .iter()
                .zip(&self.inline_children)
            {
                prepared.build(
                    child,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut work,
                    &mut budget,
                )?;
            }
            if let Some(plan) = &self.databucket_type {
                let projected = plan.project(occurrence.value, &destination)?;
                let known = projected.fields.contains_key(databucket::KIND_REF);
                for (field, value) in projected.fields {
                    let source = if field == databucket::LABEL_REF || field == "sub_type" && !known
                    {
                        "type"
                    } else {
                        "type_id"
                    };
                    charge(&mut budget, value.as_str().map_or(0, str::len))?;
                    linked::identity::add_pair(source, &field, pointers, &mut fields, &mut budget)?;
                    values.insert(field, value);
                }
                if projected.unconverted_label {
                    charge(&mut budget, occurrence.pointer.len() + 40)?;
                    work.unconverted
                        .push(format!("{}/type", occurrence.pointer));
                }
            }
            if self.declaration.databucket_addresses
                && let Some(address) = databucket::ReportedAddress::read(occurrence.value)?
            {
                let related = work.linked.next_pointer("related")?;
                let mut record = Map::new();
                for (member, text, field, reference) in [
                    (
                        "hostname",
                        address.hostname,
                        "hosts",
                        databucket::HOSTNAME_REF,
                    ),
                    ("ip", address.ip, "ip", databucket::IP_REF),
                ] {
                    if let Some(text) = text {
                        let pointer = format!("{related}/{field}/0");
                        charge(&mut budget, text.len() + pointer.len() + 96)?;
                        record.insert(field.to_owned(), serde_json::json!([text]));
                        fields.push(RecordPair {
                            source: format!("{}/{member}", occurrence.pointer),
                            target: pointer.clone(),
                        });
                        values.insert(reference.into(), Value::String(pointer));
                    }
                }
                let encoded = encode(&record, None, &mut budget)?;
                work.linked.append("related", encoded)?;
                values.insert(databucket::ADDRESS_REF.into(), Value::String(related));
            }
            if self.declaration.compose_registry_value_path {
                use super::registry_value_full_path::{
                    RegistryPathError, registry_value_full_path,
                };
                let key = occurrence
                    .value
                    .get("path")
                    .and_then(|node| node.string())
                    .ok_or(Refusal::SourceValue)?;
                let name = occurrence
                    .value
                    .get("name")
                    .and_then(|node| node.string())
                    .ok_or(Refusal::SourceValue)?;
                charge(&mut budget, 32)?;
                let path =
                    registry_value_full_path(key, name, budget).map_err(|error| match error {
                        RegistryPathError::EmptyKey => Refusal::SourceValue,
                        RegistryPathError::OutputLimit => Refusal::OutputLimit,
                    })?;
                charge(&mut budget, path.len())?;
                for source in ["path", "name"] {
                    linked::identity::add_pair(source, "path", pointers, &mut fields, &mut budget)?;
                }
                values.insert("path".into(), Value::String(path));
                if self.declaration.registry_default_value_marker {
                    default_registry_value = Some((occurrence.pointer.as_str(), name.is_empty()));
                }
            }
            if let Some(layout) = &self.declaration.identity_layout {
                layout.write(
                    occurrence.value,
                    pointers,
                    &mut values,
                    &mut fields,
                    &mut budget,
                )?;
            }
            for field in &self.declaration.booleans {
                fields::write_boolean(
                    field,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            for rule in &self.declaration.integers {
                integers::build(
                    rule,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            if let Some(ancestry) = &self.declaration.ancestry {
                ancestry.write(
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            if let Some(environment) = &self.declaration.environment {
                environment.write(
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            for target in &self.declaration.singleton_text_arrays {
                if let Some(value) = values.remove(target) {
                    charge(&mut budget, target.len() + destination.len() + 66)?;
                    values.insert(target.clone(), Value::Array(vec![value]));
                    let pointer = format!("{destination}/{}", target.replace('.', "/"));
                    for pair in &mut fields[field_start..] {
                        if pair.target == pointer {
                            charge(&mut budget, 2)?;
                            pair.target.push_str("/0");
                        }
                    }
                }
            }
            for (rule, prepared) in self.declaration.enumerations.iter().zip(&self.enumerations) {
                if let Some(code) = prepared.build(
                    rule,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut budget,
                )? {
                    work.source_advisories
                        .push(SourceAdvisory::enum_label_difference(
                            &self.declaration.source_object,
                            &rule.source,
                            &rule.source_label,
                            code,
                            pointers.0,
                            &mut budget,
                        )?);
                }
            }
            for (pair, prepared) in self.declaration.timestamps.iter().zip(&self.timestamps) {
                prepared.write(
                    pair,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            for (pair, prepared) in self.declaration.date_pairs.iter().zip(&self.date_pairs) {
                pair.write(
                    prepared,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields),
                    &mut budget,
                )?;
            }
            if let Some((path, value)) = &self.declaration.scope {
                charge(&mut budget, path.len() + value.len() + 48)?;
                values.insert(path.clone(), Value::String(value.clone()));
            }
            for constant in &self.declaration.presence_constants {
                if fields::lookup(occurrence.value, &constant.source)?.is_some() {
                    charge(&mut budget, constant.target.len() + 304)?;
                    values.insert(constant.target.clone(), constant.value.clone());
                    linked::identity::add_pair(
                        &constant.source,
                        &constant.target,
                        pointers,
                        &mut fields,
                        &mut budget,
                    )?;
                }
            }
            if let (Some(inverse), Some(owner)) = (
                root_list.and_then(|reference| reference.inverse_field.as_ref()),
                &owner,
            ) {
                charge(&mut budget, inverse.len() + owner.len() + 48)?;
                values.insert(inverse.clone(), Value::String(owner.clone()));
            }
            if let Some((parent, prepared)) = self
                .declaration
                .direct_parent
                .as_ref()
                .zip(self.direct_parent.as_ref())
            {
                parent.write(
                    prepared,
                    occurrence.value,
                    pointers,
                    (&mut values, &mut fields, &mut work.unconverted),
                    &mut budget,
                )?;
            }
            let numeric = linked::identity::write(
                self.declaration.identity.as_ref(),
                self.identity_required,
                occurrence.value,
                pointers,
                (&mut values, &mut fields),
                &mut budget,
            )?;
            if let Some((source, target)) = self
                .declaration
                .nested_source_root
                .as_deref()
                .zip(self.declaration.nested_source_target.as_deref())
                && let Some(nested) = occurrence.value.get(source)
            {
                if nested.kind() != crate::raw_document::Kind::Object {
                    return Err(Refusal::SourceValue);
                }
                let prefix = format!("{target}.");
                if !values.keys().any(|path| path.starts_with(&prefix)) {
                    values.insert(target.to_owned(), Value::Object(Map::new()));
                }
                linked::identity::add_pair(source, target, pointers, &mut fields, &mut budget)?;
            }
            for (source, target) in self.declaration.nested_objects.iter().rev() {
                if let Some(nested) = fields::lookup(occurrence.value, source)? {
                    if nested.kind() != crate::raw_document::Kind::Object {
                        return Err(Refusal::SourceValue);
                    }
                    if !values.keys().any(|field| {
                        field
                            .strip_prefix(target)
                            .is_some_and(|suffix| suffix.starts_with('.'))
                    }) {
                        values.insert(target.clone(), Value::Object(Map::new()));
                    }
                    linked::identity::add_pair(source, target, pointers, &mut fields, &mut budget)?;
                }
            }
            let extended = self.flat_owner
                && numeric.is_none()
                && work.linked.extend_implicit_scalar(
                    target,
                    &self.declaration.fields,
                    &self.declaration.untagged_selectors,
                    &values,
                    &mut budget,
                )?;
            if !extended {
                let encoded = encode(&values, numeric, &mut budget)?;
                if scalar_root {
                    work.linked.construct_scalar(target, encoded)?;
                } else {
                    work.linked.append(target, encoded)?;
                }
            }
            for (record, prepared) in self.declaration.linked_records.iter().zip(&self.linked) {
                prepared.build(
                    record,
                    occurrence.value,
                    pointers,
                    &mut fields,
                    &mut work,
                    &mut budget,
                )?;
            }
            if let Some(container) = &self.declaration.container_projection {
                container.write(
                    occurrence.value,
                    (fingerprint.take(), tags.take()),
                    pointers,
                    &mut fields,
                    &mut work,
                    &mut budget,
                )?;
            }
            if let Some(parent) = occurrence.value.get(direct_parent::SOURCE)
                && let Some(prepared_parent) = &self.direct_parent
            {
                let source = format!("{}/{}", pointers.0, direct_parent::SOURCE);
                let destination = format!("{}/{}", pointers.1, direct_parent::TARGET);
                if let Some(container) = self
                    .declaration
                    .direct_parent
                    .as_ref()
                    .and_then(|rule| rule.container_projection.as_ref())
                {
                    container.write(
                        parent,
                        (parent_fingerprint.take(), parent_tags.take()),
                        (&source, &destination),
                        &mut fields,
                        &mut work,
                        &mut budget,
                    )?;
                }
                for (record, prepared) in self
                    .declaration
                    .parent_links()
                    .iter()
                    .zip(&prepared_parent.linked_records)
                {
                    prepared.build(
                        record,
                        parent,
                        (&source, &destination),
                        &mut fields,
                        &mut work,
                        &mut budget,
                    )?;
                }
            }
            fields::unconverted_members(
                &self.declaration.members(),
                occurrence.value,
                "",
                &occurrence.pointer,
                &mut work.unconverted,
                &mut budget,
            )?;
            if !extended {
                roots.push(RecordPair {
                    source: occurrence.pointer.clone(),
                    target: destination,
                });
            }
        }
        let context_relocations = work.linked.context_relocations(&mut budget)?;
        let mut candidate = work.linked.publish(native, merged_context.to_owned())?;
        if let Some((source, unnamed)) = default_registry_value {
            candidate =
                super::registry_value_full_path::mark_default(candidate, unnamed, &mut budget)?;
            if unnamed {
                let target = super::registry_value_full_path::DEFAULT_MARKER_POINTER;
                charge(&mut budget, source.len() + target.len() + 64)?;
                fields.push(RecordPair {
                    source: format!("{source}/name"),
                    target: target.into(),
                });
            }
        }
        if let Some(reference) = root_list {
            let (updated, references) =
                reference.publish(source_list, &roots, &candidate, native, &mut budget)?;
            candidate = updated;
            work.linked.references.extend(references);
        }
        if let (Some(reference), Some(root)) = (root_reference, roots.first()) {
            candidate =
                reference.attach(&candidate, root, &mut work.linked.references, &mut budget)?;
        }
        if candidate.len() > BUDGET {
            return Err(Refusal::OutputLimit);
        }
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if let (Some(reference), Some(root)) = (root_reference, roots.first()) {
            reference.verify(native, root, &document, &mut budget)?;
        }
        work.validate(0, &candidate)?;
        if !defer_reference && !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        Ok(FreshLinkedRecordResult {
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            source_sha256,
            context_sha256,
            roots,
            fields,
            references: work.linked.references,
            source_advisories: work.source_advisories,
            context_relocations,
            unconverted_source_paths: work.unconverted,
            absent: selection.absent,
            empty_collections: selection.empty_collections,
        })
    }
    pub(in crate::conversion) fn bind_joint_references(
        roots: &[Self],
        result: &mut FreshLinkedRecordResult,
        native: &ValidationPlan,
    ) -> Result<(), Refusal> {
        let complete = roots.len() == result.roots.len();
        let mut budget = BUDGET;
        if complete {
            for (prepared, root) in roots.iter().zip(&result.roots) {
                let reference = prepared
                    .declaration
                    .root_reference
                    .as_ref()
                    .ok_or(Refusal::Representation)?;
                result.candidate = reference.attach(
                    &result.candidate,
                    root,
                    &mut result.references,
                    &mut budget,
                )?;
            }
        }
        let document =
            RawDocument::parse(result.candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if complete {
            for (prepared, root) in roots.iter().zip(&result.roots) {
                prepared
                    .declaration
                    .root_reference
                    .as_ref()
                    .ok_or(Refusal::Representation)?
                    .verify(native, root, &document, &mut budget)?;
            }
        }
        if !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        result.candidate_sha256 = hash(result.candidate.as_bytes());
        Ok(())
    }
}

impl RootReference {
    fn attach(
        &self,
        candidate: &str,
        root: &RecordPair,
        references: &mut Vec<RecordPair>,
        budget: &mut usize,
    ) -> Result<String, Refusal> {
        let value = serde_json::to_vec(&root.target).map_err(|_| Refusal::Representation)?;
        charge(
            budget,
            self.field.len() + value.len() + root.source.len() + 96,
        )?;
        let value = RawDocument::parse(&value).map_err(|_| Refusal::Representation)?;
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::Representation)?;
        let paths: Vec<_> = self.field.split('.').collect();
        if observe(document.root(), &paths).observation.state != ObservationState::Absent {
            return Err(Refusal::TargetConflict);
        }
        let path: Vec<_> = paths.into_iter().map(Segment::Key).collect();
        let completed = edit::render_at(
            document.root(),
            &[LocatedEdit {
                value: value.root(),
                target: &path,
            }],
        )
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)?;
        charge(budget, completed.len())?;
        references.push(RecordPair {
            source: root.source.clone(),
            target: format!("/{}", self.field.replace('.', "/")),
        });
        Ok(completed)
    }

    fn verify(
        &self,
        native: &ValidationPlan,
        root: &RecordPair,
        document: &RawDocument<'_>,
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        charge(budget, self.field.len() + 1)?;
        let pointer = format!("/{}", self.field.replace('.', "/"));
        native
            .verify_constructed_inline_links(
                &self.binding,
                &[(pointer.as_str(), root.target.as_str())],
                document,
            )
            .map_err(|_| Refusal::TargetInvalid)
    }
}

pub(super) fn encode(
    values: &Map<String, Value>,
    numeric: Option<(&str, &str)>,
    budget: &mut usize,
) -> Result<String, Refusal> {
    let mut encoded = values
        .iter()
        .map(|(path, value)| {
            let value = super::super::reference_value_groups::bounded_json(value, *budget)?;
            charge(budget, path.len() + value.len() + 48)?;
            Ok((value, path.split('.').map(Segment::Key).collect::<Vec<_>>()))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    if let Some((path, token)) = numeric {
        charge(budget, path.len() + token.len() + 48)?;
        encoded.push((
            token.to_owned(),
            path.split('.').map(Segment::Key).collect(),
        ));
    }
    let documents = encoded
        .iter()
        .map(|(value, _)| RawDocument::parse(value.as_bytes()).map_err(|_| Refusal::OutputLimit))
        .collect::<Result<Vec<_>, _>>()?;
    let edits = encoded
        .iter()
        .zip(&documents)
        .map(|((_, path), doc)| LocatedEdit {
            value: doc.root(),
            target: path,
        })
        .collect::<Vec<_>>();
    let empty = RawDocument::parse(b"{}").map_err(|_| Refusal::Representation)?;
    let output = edit::render_at(empty.root(), &edits)
        .map_err(|_| Refusal::Representation)?
        .ok_or(Refusal::OutputLimit)?;
    charge(budget, output.len())?;
    Ok(output)
}

impl<'a> FreshLinkedRecordPlan<'a> {
    pub fn compile(
        declaration: &Value,
        reference: &Value,
        class: &str,
        native: &'a ValidationPlan,
    ) -> Result<Self, Error> {
        Ok(Self {
            prepared: Prepared::compile(declaration, reference, class, native)?,
            native,
        })
    }
    pub fn project(
        &self,
        source: &[u8],
        context: &[u8],
        preconditions: &FreshRecordPreconditions,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        let staged = std::str::from_utf8(context).map_err(|_| Refusal::ContextShape)?;
        self.prepared
            .project(source, context, staged, preconditions, self.native)
    }
}

pub(in crate::conversion) use identity_layout::csv_placements;

pub(in crate::conversion) fn paths(value: &Value) -> Result<(String, Vec<String>, usize), Error> {
    super::super::source_owned::declaration_budget(value, 0, &mut 4096)?;
    let declaration: Declaration = serde_json::from_value(value.clone())?;
    let descendants = declaration.linked_descendants();
    let targets = std::iter::once(declaration.target_collection.clone())
        .chain(descendants.iter().flat_map(|r| r.owned_paths()))
        .chain(
            declaration
                .has_container_projection()
                .then_some([
                    process_container_projection::POOL,
                    process_container_projection::OBSERVATION,
                ])
                .into_iter()
                .flatten()
                .map(str::to_owned),
        )
        .chain(
            declaration
                .container_fingerprint
                .iter()
                .map(|_| process_container_fingerprint_projection::NATIVE_VALUES.to_owned()),
        )
        .chain(
            [
                declaration.container_projection.as_ref(),
                declaration
                    .direct_parent
                    .as_ref()
                    .and_then(|parent| parent.container_projection.as_ref()),
            ]
            .into_iter()
            .flatten()
            .any(|rule| rule.orchestrator_projection)
            .then(|| "orchestrator".to_owned()),
        )
        .chain(
            declaration
                .root_tag_roles()
                .into_iter()
                .any(|enabled| enabled)
                .then(|| process_container_root_tag_projection::POOL.to_owned()),
        )
        .chain(
            declaration
                .registry_default_value_marker
                .then(|| super::registry_value_full_path::DEFAULT_MARKER.to_owned()),
        )
        .chain(declaration.root_reference.iter().map(|r| r.field.clone()))
        .chain(
            declaration
                .root_reference_list
                .iter()
                .map(|r| r.field.clone()),
        )
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    Ok((
        declaration.source_path.join("."),
        targets,
        descendants.len(),
    ))
}

pub(in crate::conversion) fn descriptions(
    value: &Value,
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    let declaration: Declaration = serde_json::from_value(value.clone())?;
    let mut result = BTreeMap::new();
    let mut owner = &reference["classes"][class];
    let mut path = String::new();
    for part in &declaration.source_path {
        if !path.is_empty() {
            path.push('.');
        }
        path.push_str(part);
        let attr = &owner["attributes"][part];
        let description = attr["description"]
            .as_str()
            .ok_or_else(|| invalid("fresh root source meaning missing"))?;
        result.insert(path.clone(), description.into());
        let object = attr["object_type"]
            .as_str()
            .ok_or_else(|| invalid("fresh root object missing"))?;
        owner = &reference["objects"][object];
    }
    if let Some(child) = &declaration.nested_source_root {
        let attr = fields::attribute(reference, &declaration.source_object, child)?;
        let description = attr["description"]
            .as_str()
            .ok_or_else(|| invalid("fresh nested owner source meaning missing"))?;
        result.insert(format!("{path}.{child}"), description.into());
    }
    for member in declaration
        .members()
        .into_iter()
        .chain(declaration.nested_objects.keys().map(String::as_str))
    {
        linked::describe(
            reference,
            &declaration.source_object,
            member,
            format!("{path}.{member}"),
            &mut result,
        )?;
    }
    children::descriptions(
        &declaration.inline_children,
        &declaration.source_object,
        &path,
        reference,
        &mut result,
    )?;
    if let Some(rule) = &declaration.inline_text_records {
        let attr = fields::attribute(reference, &declaration.source_object, &rule.source)?;
        let object = attr["object_type"]
            .as_str()
            .ok_or_else(|| invalid("inline record source owner missing"))?;
        for field in &rule.fields {
            let item = fields::attribute(reference, object, &field.source)?;
            let meaning = item["description"]
                .as_str()
                .ok_or_else(|| invalid("inline record source meaning missing"))?;
            result.insert(
                format!("{path}.{}[].{}", rule.source, field.source),
                meaning.into(),
            );
        }
    }
    if let Some(ancestry) = &declaration.ancestry {
        for field in &ancestry.fields {
            let description =
                reference["objects"]["process_entity"]["attributes"][&field.source]["description"]
                    .as_str()
                    .ok_or_else(|| invalid("Process Entity member source meaning missing"))?;
            let source = super::process_ancestry_projection::SOURCE;
            result.insert(
                format!("{path}.{source}[].{}", field.source),
                description.into(),
            );
        }
    }
    if let Some(parent) = &declaration.direct_parent {
        for member in parent.members() {
            let attr = fields::attribute(reference, "process", member)?;
            let description = attr["description"]
                .as_str()
                .ok_or_else(|| invalid("direct Process parent member source meaning missing"))?;
            result.insert(
                format!("{path}.{}.{member}", direct_parent::SOURCE),
                description.into(),
            );
        }
    }
    for (enabled, owner) in [
        (declaration.container_projection.is_some(), path.clone()),
        (
            declaration
                .direct_parent
                .as_ref()
                .is_some_and(|parent| parent.container_projection.is_some()),
            format!("{path}.{}", direct_parent::SOURCE),
        ),
    ] {
        if enabled {
            for member in [
                "uid",
                "name",
                "runtime",
                "network_driver",
                "size",
                "labels",
                "tag",
            ] {
                linked::describe(
                    reference,
                    "container",
                    member,
                    format!("{owner}.container.{member}"),
                    &mut result,
                )?;
            }
        }
    }
    for (rule, owner) in [
        (declaration.container_projection.as_ref(), path.clone()),
        (
            declaration
                .direct_parent
                .as_ref()
                .and_then(|parent| parent.container_projection.as_ref()),
            format!("{path}.{}", direct_parent::SOURCE),
        ),
    ] {
        if let Some(rule) = rule.filter(|rule| rule.image_projection) {
            let image = format!("{owner}.container.image");
            linked::describe(reference, "container", "image", image.clone(), &mut result)?;
            for member in ["uid", "uid_numeric", "name", "tag", "labels"]
                .into_iter()
                .chain(rule.image_path.then_some("path"))
                .chain(rule.image_tags.then_some("tags"))
            {
                linked::describe(
                    reference,
                    "image",
                    member,
                    format!("{image}.{member}"),
                    &mut result,
                )?;
            }
            if rule.image_tags {
                for member in ["name", "value", "values"] {
                    linked::describe(
                        reference,
                        "key_value_object",
                        member,
                        format!("{image}.tags[].{member}"),
                        &mut result,
                    )?;
                }
            }
        }
    }
    for (rule, owner) in [
        (declaration.container_projection.as_ref(), path.clone()),
        (
            declaration
                .direct_parent
                .as_ref()
                .and_then(|parent| parent.container_projection.as_ref()),
            format!("{path}.{}", direct_parent::SOURCE),
        ),
    ] {
        if rule.is_some_and(|rule| rule.orchestrator_projection) {
            use process_container_projection::process_container_orchestrator_projection::
                process_container_orchestrator_facts::MEMBERS;
            for (member, _, _, _) in MEMBERS {
                linked::describe(
                    reference,
                    "container",
                    member,
                    format!("{owner}.container.{member}"),
                    &mut result,
                )?;
            }
        }
    }
    for (rule, owner) in [
        (declaration.container_projection.as_ref(), path.clone()),
        (
            declaration
                .direct_parent
                .as_ref()
                .and_then(|parent| parent.container_projection.as_ref()),
            format!("{path}.{}", direct_parent::SOURCE),
        ),
    ] {
        let Some(rule) = rule else {
            continue;
        };
        let source = format!("{owner}.container");
        if rule.root_tags {
            linked::describe(
                reference,
                "container",
                "tags",
                format!("{source}.tags"),
                &mut result,
            )?;
            for member in ["name", "value", "values"] {
                linked::describe(
                    reference,
                    "key_value_object",
                    member,
                    format!("{source}.tags[].{member}"),
                    &mut result,
                )?;
            }
        }
        if let Some(fingerprint) = &declaration.container_fingerprint {
            linked::describe(
                reference,
                "container",
                "hash",
                format!("{source}.hash"),
                &mut result,
            )?;
            linked::describe(
                reference,
                "fingerprint",
                "value",
                format!("{source}.hash.value"),
                &mut result,
            )?;
            for (id, label, _) in fingerprint.components() {
                for member in [id, label] {
                    linked::describe(
                        reference,
                        "fingerprint",
                        member,
                        format!("{source}.hash.{member}"),
                        &mut result,
                    )?;
                }
            }
        }
    }
    linked::descriptions(
        declaration.parent_links(),
        "process",
        &format!("{path}.{}", direct_parent::SOURCE),
        reference,
        &mut result,
    )?;
    if let Some(environment) = &declaration.environment {
        for member in ["name", "value"] {
            let description = reference["objects"][&environment.source_object]["attributes"]
                [member]["description"]
                .as_str()
                .ok_or_else(|| invalid("environment entry source meaning missing"))?;
            result.insert(
                format!("{path}.{}[].{member}", environment.source),
                description.into(),
            );
        }
    }
    linked::descriptions(
        &declaration.linked_records,
        &declaration.source_object,
        &path,
        reference,
        &mut result,
    )?;
    Ok(result)
}

#[cfg(test)]
mod untagged_selector_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fresh_untagged_selectors_cannot_be_written_or_duplicated() -> Result<(), Error> {
        let raw = json!({
            "source_path":["cloud"],"source_object":"cloud","target_collection":"cloud.target",
            "fields":[{"source":"project_uid","target":"project.id"}],"linked_records":[],
            "untagged_selectors":["ecspect.project_account.id_layout"]
        });
        let admitted: Declaration = serde_json::from_value(raw.clone())?;
        admitted.check_untagged_selectors(&admitted.targets())?;
        for field in ["ecspect", "ecspect.project_account.id_layout"] {
            let mut changed = raw.clone();
            changed["fields"][0]["target"] = json!(field);
            let conflict: Declaration = serde_json::from_value(changed)?;
            assert!(
                conflict
                    .check_untagged_selectors(&conflict.targets())
                    .is_err()
            );
        }
        let mut duplicate = raw;
        duplicate["untagged_selectors"] = json!(["ecspect.kind", "ecspect.kind"]);
        let duplicate: Declaration = serde_json::from_value(duplicate)?;
        assert!(
            duplicate
                .check_untagged_selectors(&duplicate.targets())
                .is_err()
        );
        Ok(())
    }
}

#[cfg(test)]
mod assignee_root_staging_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn staging_cannot_replace_assignment_and_empty_pool_allocates_first_root() -> Result<(), Error>
    {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let fixture: Value = serde_json::from_slice(&std::fs::read(
            root.join("fixtures/conversion/assignee-group/fixture.json"),
        )?)?;
        let selection = serde_json::from_value(fixture["selection"].clone())?;
        let native = ValidationPlan::compile(&Catalogue::load(&root)?, &selection)?;
        let reference = crate::evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
        let prepared = Prepared::compile(
            &fixture["declaration"],
            &reference,
            "detection_finding",
            &native,
        )?;
        let source = serde_json::to_vec(&fixture["source"])?;
        let context = serde_json::to_vec(&fixture["context"])?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        for value in [json!("/group/0"), json!("/group/1"), Value::Null] {
            let mut staged = fixture["context"].clone();
            staged["event"]["ecspect"]["finding_context"]["assignee_group_ref"] = value;
            let staged = serde_json::to_string(&staged)?;
            assert!(matches!(
                prepared.project(&source, &context, &staged, &proof, &native),
                Err(Refusal::TargetConflict)
            ));
        }
        let mut malformed = fixture["context"].clone();
        malformed["event"]["ecspect"]["finding_context"] = json!("not an object");
        assert!(
            prepared
                .project(
                    &source,
                    &context,
                    &serde_json::to_string(&malformed)?,
                    &proof,
                    &native
                )
                .is_err()
        );
        // A dangling original link must never capture the newly allocated group.
        let mut original = fixture["context"].clone();
        original["event"]["ecspect"]["finding_context"]["assignee_group_ref"] = json!("/group/1");
        let original = serde_json::to_vec(&original)?;
        let guard = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&original),
        };
        assert!(matches!(
            prepared.project(
                &source,
                &original,
                std::str::from_utf8(&original).map_err(|e| invalid(format!("test JSON: {e}")))?,
                &guard,
                &native
            ),
            Err(Refusal::ContextShape)
        ));
        let mut empty = fixture["context"].clone();
        empty
            .as_object_mut()
            .ok_or_else(|| invalid("test context"))?
            .remove("group");
        let context = serde_json::to_vec(&empty)?;
        let guard = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        let out = prepared
            .project(
                &source,
                &context,
                std::str::from_utf8(&context).map_err(|e| invalid(format!("test JSON: {e}")))?,
                &guard,
                &native,
            )
            .map_err(|e| invalid(format!("first root refused: {e:?}")))?;
        let mut expected = fixture["expected"].clone();
        expected["group"] = json!([fixture["expected"]["group"][1]]);
        expected["event"]["ecspect"]["finding_context"]["assignee_group_ref"] = json!("/group/0");
        assert_eq!(serde_json::from_str::<Value>(&out.candidate)?, expected);
        assert!(out.context_relocations.is_empty());
        assert_eq!(out.roots[0].target, "/group/0");
        let mut array_source = reference.clone();
        array_source["classes"]["detection_finding"]["attributes"]["assignee_group"]["is_array"] =
            json!(true);
        assert!(
            Prepared::compile(
                &fixture["declaration"],
                &array_source,
                "detection_finding",
                &native
            )
            .is_err()
        );
        let mut no_reference = fixture["declaration"].clone();
        no_reference
            .as_object_mut()
            .ok_or_else(|| invalid("declaration"))?
            .remove("root_reference");
        Prepared::compile(&no_reference, &array_source, "detection_finding", &native)?;
        Ok(())
    }
}

#[cfg(test)]
mod policy_admission_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn policy_root_requires_explicit_native_alternative_and_typed_members() -> Result<(), Error> {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let declaration = crate::evaluate(
            &root.join("fixtures/conversion/policy/declaration.ncl"),
            None,
        )?;
        let reference = crate::evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
        let selection = serde_json::from_value(declaration["routes"][0]["target"].clone())?;
        let native = ValidationPlan::compile(&Catalogue::load(&root)?, &selection)?;
        let records = &declaration["fresh_records"]["records"];
        Prepared::compile(records, &reference, "user_access", &native)?;
        for explicit in [None, Some(false)] {
            let mut changed = records.clone();
            let object = changed["root_reference"]
                .as_object_mut()
                .ok_or_else(|| invalid("reference missing"))?;
            match explicit {
                None => {
                    object.remove("select_alternative");
                }
                Some(value) => {
                    object.insert("select_alternative".into(), json!(value));
                }
            }
            let error = Prepared::compile(&changed, &reference, "user_access", &native)
                .err()
                .ok_or_else(|| invalid("implicit alternative accepted"))?;
            assert!(
                error
                    .to_string()
                    .contains("alternatives need explicit admission"),
                "{error}"
            );
        }
        for (pointer, value) in [
            (
                "/root_reference/binding",
                json!("security_control_firewall_rule_ref"),
            ),
            (
                "/root_reference/field",
                json!("event.ecspect.security_control.firewall_rule_ref"),
            ),
            ("/root_reference/select_alternative", Value::Null),
            ("/target_collection", json!("group")),
            ("/scope/1", json!("generating_analytic")),
            ("/booleans/0/target", json!("name")),
            ("/booleans/0/source", json!("name")),
            ("/fields/4/target", json!("ecspect.definition.is_applied")),
            ("/fields/4/source", json!("name")),
        ] {
            let mut changed = records.clone();
            *changed
                .pointer_mut(pointer)
                .ok_or_else(|| invalid("test mutation missing"))? = value;
            assert!(
                Prepared::compile(&changed, &reference, "user_access", &native).is_err(),
                "accepted {pointer}"
            );
        }
        // Removing desc isolates JSON authority from ordinary target-collision checks.
        let mut ordinary_text = records.clone();
        let members = ordinary_text["fields"]
            .as_array_mut()
            .ok_or_else(|| invalid("fields missing"))?;
        members.retain(|field| field["source"] != "desc");
        let data = members
            .iter_mut()
            .find(|field| field["source"] == "data")
            .ok_or_else(|| invalid("data missing"))?;
        data["target"] = json!("description");
        assert!(
            Prepared::compile(&ordinary_text, &reference, "user_access", &native).is_err(),
            "JSON payload admitted without its native JSON-text binding"
        );
        Ok(())
    }
}

#[cfg(test)]
mod policy_recursive_scope_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn linked_parent_proves_nested_inline_scope_and_rejects_foreign_scope_or_writer()
    -> Result<(), Error> {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let fixture: Value = serde_json::from_slice(&std::fs::read(
            root.join("fixtures/conversion/policy/fixture.json"),
        )?)?;
        let declaration = crate::evaluate(
            &root.join("fixtures/conversion/policy/declaration.ncl"),
            None,
        )?;
        let reference = crate::evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
        let native = ValidationPlan::compile(
            &Catalogue::load(&root)?,
            &serde_json::from_value(declaration["routes"][0]["target"].clone())?,
        )?;
        let payload = &declaration["fresh_records"]["records"];
        let records = json!({
            "source_path":["authorizations"],"source_object":"authorization",
            "target_collection":"event.ecspect.security_control.authorizations",
            "fields":[{"source":"decision","target":"decision"}],
            "linked_records":[{
                "source":"policy","source_record":"policy","target_collection":"rule",
                "scope":["ecspect.analytic.context","generating_policy"],
                "binding":"security_control_authorization_policy",
                "inline_reference":{"source":"event.ecspect.security_control.authorizations.policy_ref","select_alternative":true},
                "fields":[{"source":"name","target":"name"},{"source":"type","target":"ecspect.definition.type"}],
                "identity":payload["identity"],
                "linked_records":[{
                    "source":"group","source_record":"group","target_collection":"group",
                    "scope":["ecspect.context.role","policy_group"],"binding":"generating_policy_group",
                    "inline_reference":{"source":"rule.ecspect.definition.group_ref"},
                    "fields":[{"source":"name","target":"name"}],
                    "identity":payload["linked_records"][0]["identity"]
                }]
            }]
        });
        let prepared = Prepared::compile(&records, &reference, "user_access", &native)?;
        let source = serde_json::to_vec(
            &json!({"class_uid":3005,"activity_id":1,"authorizations":[{"decision":"permit","policy":{"name":"p","group":{"name":"g"}}}]}),
        )?;
        let context = serde_json::to_vec(&fixture["context"])?;
        let proof = FreshRecordPreconditions {
            source_sha256: hash(&source),
            context_sha256: hash(&context),
        };
        let actual = prepared
            .project(
                &source,
                &context,
                &serde_json::to_string(&fixture["context"])?,
                &proof,
                &native,
            )
            .map_err(|e| invalid(format!("recursive policy: {e:?}")))?;
        let mut expected = fixture["context"].clone();
        expected["rule"] = json!([fixture["context"]["rule"],{"name":"p","ecspect":{"analytic":{"context":"generating_policy"},"definition":{"group_ref":"/group/0"}}}]);
        expected["group"] = json!([{"name":"g","ecspect":{"context":{"role":"policy_group"}}}]);
        expected["event"]["ecspect"] = json!({"security_control":{"authorizations":[{"decision":"permit","policy_ref":"/rule/1"}]}});
        assert_eq!(serde_json::from_str::<Value>(&actual.candidate)?, expected);
        let mut foreign = records.clone();
        foreign["linked_records"][0]["scope"][1] = json!("generating_analytic");
        assert!(Prepared::compile(&foreign, &reference, "user_access", &native).is_err());
        let mut overlap = records.clone();
        overlap["linked_records"][0]["fields"]
            .as_array_mut()
            .ok_or_else(|| invalid("fields missing"))?
            .push(json!({"source":"desc","target":"ecspect.definition.group_ref"}));
        assert!(Prepared::compile(&overlap, &reference, "user_access", &native).is_err());
        Ok(())
    }
}
