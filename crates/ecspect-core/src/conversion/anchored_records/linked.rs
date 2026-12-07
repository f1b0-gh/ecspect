//! Source-owned singleton records attached to their occurrence by native links.
use super::*;
use crate::{
    conversion::{ObjectTextSourceEncoding, RecordTimestamp, record_groups::timestamps, uid_pair},
    model::fields::KeywordKind,
    raw_document::RawNode,
    validation::LinkedRecordValue,
};

pub(in crate::conversion) mod enumerations;
pub use enumerations::AnchoredLinkedEnumeration;
mod geography;
pub use geography::AnchoredLinkedGeographic;
mod construction;
pub(in crate::conversion::anchored_records) mod identity;
mod inline_replay;
pub(super) use construction::Construction;

pub(in crate::conversion) const MAX_DECLARATIONS: usize = 16;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredLinkedRecord {
    pub source: String,
    pub source_record: String,
    /// A secondary link can project disjoint fields of the parent's source object.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared_source: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub source_array: bool,
    /// Construct one binding row per fresh owner, with ordered target pointers.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub grouped_target_refs: bool,
    pub target_collection: String,
    /// The native selector and its value. Null selects an admitted untagged branch.
    pub scope: (String, Option<String>),
    pub binding: String,
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "endpoint"
    )]
    pub owner_endpoint: String,
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "endpoint"
    )]
    pub target_endpoint: String,
    /// Attach child occurrences to a freshly constructed owner by native references.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "inline_reference"
    )]
    pub inline_reference: Option<InlineRecordReference>,
    pub fields: Vec<RecordField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub booleans: Vec<AnchoredLinkedBoolean>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub integers: Vec<AnchoredLinkedInteger>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<super::urls::AnchoredRecordUrl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation_path: Option<LinkedInstallationPath>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<super::children::AnchoredChildCollection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub geographics: Vec<AnchoredLinkedGeographic>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enumerations: Vec<AnchoredLinkedEnumeration>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timestamps: Vec<RecordTimestamp>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub date_pairs: Vec<AnchoredLinkedDatePair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<AnchoredLinkedIdentity>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presence_constants: Vec<AnchoredLinkedConstant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked_records: Vec<Self>,
}

/// Retain the reported path in a native observed file and prove both references.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedInstallationPath {
    pub source: String,
    pub installation_reference: String,
    pub installation_binding: String,
    pub path_reference: String,
    pub path_binding: String,
}

impl LinkedInstallationPath {
    fn references(&self) -> [(&str, &str); 2] {
        [
            (&self.installation_reference, &self.installation_binding),
            (&self.path_reference, &self.path_binding),
        ]
    }

    fn valid_paths(&self) -> bool {
        name(&self.source)
            && self
                .references()
                .into_iter()
                .all(|(reference, binding)| name(reference) && name(binding))
            && self.installation_binding != self.path_binding
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredLinkedDatePair {
    pub source_millis: String,
    pub source_datetime: String,
    pub target: String,
}

pub(super) struct PreparedDatePair {
    source: fields::SourcePair,
    values: timestamps::Prepared,
}

impl AnchoredLinkedDatePair {
    pub(crate) fn sources(&self) -> [&str; 2] {
        [&self.source_millis, &self.source_datetime]
    }

    pub(super) fn compile(
        &self,
        reference: &Value,
        source: &str,
    ) -> Result<PreparedDatePair, Error> {
        let pair = fields::SourcePair::parse(self.sources())?;
        let owner = pair.object(reference, source)?;
        let values = timestamps::Prepared::compile_sources(pair.members(), reference, owner)?;
        Ok(PreparedDatePair {
            source: pair,
            values,
        })
    }

    pub(super) fn write(
        &self,
        prepared: &PreparedDatePair,
        record: RawNode<'_>,
        pointers: (&str, &str),
        output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        charge(budget, self.target.len() + 256)?;
        let Some(owner) = prepared.source.node(record)? else {
            return Ok(());
        };
        let supplied = prepared.values.supplied(prepared.source.members(), owner)?;
        for (source, value) in self.sources().into_iter().zip(&supplied) {
            if value.is_some() {
                construction::add_pair(source, &self.target, pointers, output.1, budget)?;
            }
        }
        let value = match supplied {
            [Some(epoch), Some(datetime)] => Some(Value::Array(vec![epoch, datetime])),
            [epoch, datetime] => epoch.or(datetime),
        };
        if let Some(value) = value {
            output.0.insert(self.target.clone(), value);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InlineRecordReference {
    /// Full native path to a reference or reference list below its owning record.
    pub source: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub select_alternative: bool,
    /// Choose this declared collection on both fixed and alternative routes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub select_named_target: bool,
    /// Native member on a new child that points to the exact owner occurrence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_backlink: Option<String>,
    /// Replay an array through the original owner's ordered references.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replay_original_list: bool,
    /// Replay a singleton through the original owner's scalar reference.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replay_original_scalar: bool,
}

impl InlineRecordReference {
    pub(super) fn replays_original(&self) -> bool {
        self.replay_original_list || self.replay_original_scalar
    }

    // The owner is supplied by the construction tree, never inferred from the
    // final dot: a native leaf may itself contain scalar object prefixes.
    pub(super) fn member<'a>(&'a self, owner: &str) -> Option<&'a str> {
        self.source.strip_prefix(owner)?.strip_prefix('.')
    }
}

fn endpoint<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let value = String::deserialize(deserializer)?;
    if value.is_empty() {
        return Err(serde::de::Error::custom(
            "explicit empty endpoint is not an absent endpoint",
        ));
    }
    Ok(value)
}

fn inline_reference<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<InlineRecordReference>, D::Error> {
    InlineRecordReference::deserialize(deserializer).map(Some)
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredLinkedInteger {
    pub source: String,
    pub target: String,
    /// Exact decimal text for integer_t values outside the native long range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimal: Option<super::integers::AnchoredIntegerDecimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<LinkedIntegerSelection>,
}

/// Select the target using a discriminator emitted by this linked record.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedIntegerSelection {
    pub discriminator: String,
    pub equals: String,
    pub otherwise: String,
}

impl AnchoredLinkedInteger {
    fn targets(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.target.as_str())
            .chain(self.decimal.iter().map(|d| d.target.as_str()))
            .chain(
                self.selection
                    .iter()
                    .map(|branch| branch.otherwise.as_str()),
            )
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredLinkedBoolean {
    pub source: String,
    pub target: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredLinkedConstant {
    pub source: String,
    pub target: String,
    pub value: Value,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AnchoredLinkedIdentity {
    Separate {
        target: String,
        numeric_target: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        modeled_numeric: bool,
    },
    Tuple {
        target: String,
        layout: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alternate: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        alternate_uuid: bool,
        tags: BTreeMap<IdentityRepresentation, String>,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum IdentityRepresentation {
    Producer,
    Alternate,
    ProducerAlternate,
    ProducerNumeric,
    ProducerAlternateNumeric,
}

impl IdentityRepresentation {
    const ALL: [Self; 5] = [
        Self::Producer,
        Self::Alternate,
        Self::ProducerAlternate,
        Self::ProducerNumeric,
        Self::ProducerAlternateNumeric,
    ];

    fn slots(self, alternate_uuid: bool) -> &'static [KeywordKind] {
        use KeywordKind::{LongDecimal, String, Uuid};
        match (self, alternate_uuid) {
            (Self::Producer | Self::Alternate, false) | (Self::Producer, true) => &[String],
            (Self::Alternate, true) => &[Uuid],
            (Self::ProducerAlternate, false) => &[String, String],
            (Self::ProducerAlternate, true) => &[String, Uuid],
            (Self::ProducerNumeric, _) => &[String, LongDecimal],
            (Self::ProducerAlternateNumeric, false) => &[String, String, LongDecimal],
            (Self::ProducerAlternateNumeric, true) => &[String, Uuid, LongDecimal],
        }
    }
}

impl AnchoredLinkedIdentity {
    pub(super) fn alternate(&self) -> Option<&str> {
        match self {
            Self::Separate { .. } => None,
            Self::Tuple { alternate, .. } => alternate.as_deref(),
        }
    }

    pub(super) fn targets(&self) -> [&str; 2] {
        match self {
            Self::Separate {
                target,
                numeric_target,
                ..
            } => [target, numeric_target],
            Self::Tuple { target, layout, .. } => [target, layout],
        }
    }
}

impl AnchoredLinkedRecord {
    pub(super) fn owned_paths(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.target_collection.clone()).chain(
            self.inline_reference
                .is_none()
                .then(|| self.binding.clone()),
        )
    }

    fn valid_attachment(&self) -> bool {
        if self.grouped_target_refs && (!self.source_array || self.inline_reference.is_some()) {
            return false;
        }
        match &self.inline_reference {
            Some(reference) => {
                self.owner_endpoint.is_empty()
                    && self.target_endpoint.is_empty()
                    && (!reference.replay_original_list || self.source_array)
                    && (!reference.replay_original_scalar || !self.source_array)
                    && reference
                        .target_backlink
                        .as_ref()
                        .is_none_or(|member| path(member))
                    && path(&reference.source)
                    && reference.source.rsplit_once('.').is_some()
            }
            None => {
                name(&self.owner_endpoint)
                    && name(&self.target_endpoint)
                    && self.owner_endpoint != self.target_endpoint
            }
        }
    }

    pub(crate) fn value_sources(&self) -> impl Iterator<Item = &str> {
        self.fields
            .iter()
            .map(|f| f.source.as_str())
            .chain(self.booleans.iter().map(|f| f.source.as_str()))
            .chain(self.integers.iter().map(|f| f.source.as_str()))
            .chain(self.urls.iter().map(|url| url.source.as_str()))
            .chain(
                self.installation_path
                    .iter()
                    .map(|rule| rule.source.as_str()),
            )
            .chain(
                self.geographics
                    .iter()
                    .flat_map(AnchoredLinkedGeographic::sources),
            )
            .chain(
                self.enumerations
                    .iter()
                    .flat_map(|e| [e.source.as_str(), e.source_label.as_str()]),
            )
            .chain(self.timestamps.iter().flat_map(RecordTimestamp::sources))
            .chain(
                self.date_pairs
                    .iter()
                    .flat_map(AnchoredLinkedDatePair::sources),
            )
            .chain(self.identity.iter().flat_map(|identity| {
                ["uid", "uid_numeric"]
                    .into_iter()
                    .chain(identity.alternate())
            }))
    }

    fn members(&self) -> impl Iterator<Item = &str> {
        self.value_sources()
            .chain(
                self.children
                    .iter()
                    .flat_map(super::children::AnchoredChildCollection::source_fields),
            )
            .chain(
                self.linked_records
                    .iter()
                    .filter(|record| !record.shared_source)
                    .map(|record| record.source.as_str()),
            )
            .chain(
                self.linked_records
                    .iter()
                    .filter(|record| record.shared_source)
                    .flat_map(Self::value_sources),
            )
    }

    fn managed_targets(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.scope.0.as_str())
            .chain(
                self.inline_reference
                    .iter()
                    .filter_map(|reference| reference.target_backlink.as_deref()),
            )
            .chain(self.fields.iter().map(|f| f.target.as_str()))
            .chain(self.booleans.iter().map(|f| f.target.as_str()))
            .chain(
                self.integers
                    .iter()
                    .flat_map(AnchoredLinkedInteger::targets),
            )
            .chain(
                self.geographics
                    .iter()
                    .flat_map(AnchoredLinkedGeographic::targets),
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
            .chain(self.urls.iter().map(|rule| rule.reference.as_str()))
            .chain(self.installation_path.iter().flat_map(|rule| {
                rule.references()
                    .into_iter()
                    .map(|(reference, _)| reference)
            }))
            .chain(
                self.children
                    .iter()
                    .flat_map(super::children::AnchoredChildCollection::targets),
            )
            .chain(self.presence_constants.iter().map(|c| c.target.as_str()))
            .chain(self.timestamps.iter().flat_map(RecordTimestamp::targets))
            .chain(self.date_pairs.iter().map(|pair| pair.target.as_str()))
            .chain(self.linked_records.iter().filter_map(|child| {
                child
                    .inline_reference
                    .as_ref()?
                    .member(&self.target_collection)
            }))
    }

    pub(super) fn descendants<'a>(&'a self, output: &mut Vec<&'a Self>) {
        output.push(self);
        for child in &self.children {
            child.linked_declarations(output);
        }
        for child in &self.linked_records {
            child.descendants(output);
        }
    }
}

pub(super) fn check<'a>(
    records: &'a [AnchoredLinkedRecord],
    sources: &mut BTreeSet<&'a String>,
    depth: usize,
    remaining: &mut usize,
) -> Result<(), Error> {
    if !records.is_empty() && depth > 4 {
        return Err(invalid("linked record depth exceeds four"));
    }
    for record in records {
        *remaining = remaining
            .checked_sub(1)
            .ok_or_else(|| invalid("linked record declaration limit exceeds sixteen"))?;
        if !name(&record.source)
            || !name(&record.source_record)
            || !path(&record.target_collection)
            || !path(&record.binding)
            || !record.valid_attachment()
            || record.shared_source
                && (record.source_array
                    || record.inline_reference.is_some()
                    || !record.linked_records.is_empty()
                    || record.value_sources().any(|member| !name(member)))
            || record.scope.1.as_deref().is_some_and(|value| !label(value))
            || record.scope.1.is_none() && record.inline_reference.is_none()
            || !sources.insert(&record.source)
        {
            return Err(invalid("invalid or overlapping linked record declaration"));
        }
        super::urls::check(&record.urls, &mut BTreeSet::new(), &mut BTreeSet::new())?;
        if record
            .installation_path
            .as_ref()
            .is_some_and(|rule| !rule.valid_paths())
        {
            return Err(invalid("invalid linked installation path declaration"));
        }
        super::children::check(
            &record.children,
            &mut BTreeSet::new(),
            &mut BTreeSet::new(),
            depth + 1,
            remaining,
        )?;
        if (!record.urls.is_empty()
            || record.installation_path.is_some()
            || !record.children.is_empty())
            && record
                .inline_reference
                .as_ref()
                .is_some_and(InlineRecordReference::replays_original)
        {
            return Err(invalid(
                "linked children and text references require new record construction",
            ));
        }
        let members: Vec<_> = record.members().collect();
        let targets: Vec<_> = record.managed_targets().collect();
        // A structured KB record includes duration and platform members.
        if members.len() > 48
            || members.is_empty()
            || targets.len() > 56
            || record.booleans.iter().any(|field| !path(&field.source))
            || record.integers.iter().any(|field| {
                !path(&field.source)
                    || field
                        .decimal
                        .as_ref()
                        .is_some_and(|d| !(1..=32_766).contains(&d.max_bytes))
            })
            || record.timestamps.len() + record.date_pairs.len() > 8
            || record
                .timestamps
                .iter()
                .flat_map(RecordTimestamp::sources)
                .any(|field| !path(field))
            || record
                .date_pairs
                .iter()
                .flat_map(AnchoredLinkedDatePair::sources)
                .any(|field| !name(field))
            || targets.iter().any(|field| !path(field))
            || has_overlap(&members)
            || has_overlap(&targets)
            || record.fields.iter().any(|field| {
                !path(&field.source)
                    || !field.source_encoding.valid()
                    || matches!(
                        field.source_encoding,
                        ObjectTextSourceEncoding::IntegerDecimal { .. }
                    )
            })
        {
            return Err(invalid("invalid or overlapping linked record members"));
        }
        for geographic in &record.geographics {
            geographic.check()?;
        }
        for enumeration in &record.enumerations {
            enumeration.check()?;
        }
        let value_sources: BTreeSet<_> = record.members().collect();
        if record.presence_constants.iter().any(|constant| {
            !name(&constant.source)
                || !value_sources.contains(constant.source.as_str())
                || !(constant.value.as_str().is_some_and(label) || constant.value.is_boolean())
        }) {
            return Err(invalid(
                "linked presence constants require a mapped direct source member",
            ));
        }
        identity::check(record.identity.as_ref())?;
        check(
            &record.linked_records,
            &mut BTreeSet::new(),
            depth + 1,
            remaining,
        )?;
    }
    Ok(())
}

fn has_overlap(paths: &[&str]) -> bool {
    paths.iter().enumerate().any(|(index, path)| {
        paths[..index]
            .iter()
            .any(|other| super::super::record_groups::overlaps(path, other))
    })
}

pub(super) fn label(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 256
}

fn scalar_source(attr: &Value, kind: &str) -> bool {
    attr["type"] == kind
        && matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        && attr.get("enum").is_none()
        && matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
}

struct LinkedTimestamp {
    source: fields::SourcePair,
    values: timestamps::Prepared,
}

impl LinkedTimestamp {
    fn compile(pair: &RecordTimestamp, reference: &Value, record: &str) -> Result<Self, Error> {
        let source = fields::SourcePair::parse(pair.sources())?;
        let object = source.object(reference, record)?;
        let values = timestamps::Prepared::compile_sources(source.members(), reference, object)?;
        Ok(Self { source, values })
    }

    fn supplied(&self, record: RawNode<'_>) -> Result<[Option<Value>; 2], Refusal> {
        match self.source.node(record)? {
            Some(owner) => self.values.supplied(self.source.members(), owner),
            None => Ok([None, None]),
        }
    }
}

pub(super) struct Prepared {
    fields: fields::Prepared,
    enumerations: Vec<enumerations::Prepared>,
    timestamps: Vec<LinkedTimestamp>,
    date_pairs: Vec<PreparedDatePair>,
    geographics: Vec<geography::Prepared>,
    presence: super::super::source_presence::Plan,
    children: Vec<Self>,
    embedded: Vec<super::children::Prepared>,
    inline_member: Option<String>,
    uid_required: bool,
    numeric_required: bool,
    alternate_required: bool,
}

impl Prepared {
    pub(super) fn compile(
        g: &AnchoredLinkedRecord,
        source_parent: (&str, &str),
        target_owner: &str,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        Self::compile_scoped(
            g,
            source_parent,
            (target_owner, &[]),
            reference,
            class,
            plans,
        )
    }

    pub(super) fn compile_scoped(
        g: &AnchoredLinkedRecord,
        source_parent: (&str, &str),
        target_owner: (&str, &[(&str, Option<&str>)]),
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let mut declarations = Vec::new();
        g.descendants(&mut declarations);
        if declarations.iter().any(|record| record.grouped_target_refs) {
            return Err(invalid(
                "grouped references require fresh record construction",
            ));
        }
        if declarations.iter().any(|record| {
            !record.urls.is_empty()
                || record.installation_path.is_some()
                || !record.children.is_empty()
        }) {
            return Err(invalid(
                "linked children and text references require fresh record construction",
            ));
        }
        Self::compile_fresh(g, source_parent, target_owner, reference, class, plans)
    }

    pub(super) fn compile_fresh(
        g: &AnchoredLinkedRecord,
        source_parent: (&str, &str),
        target_owner: (&str, &[(&str, Option<&str>)]),
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        Self::compile_declaration(
            g,
            source_parent,
            target_owner,
            reference,
            class,
            plans,
            None,
        )
    }

    fn compile_declaration(
        g: &AnchoredLinkedRecord,
        source_parent: (&str, &str),
        target_owner: (&str, &[(&str, Option<&str>)]),
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
        shared_members: Option<&[&str]>,
    ) -> Result<Self, Error> {
        let (parent_record, source_path) = source_parent;
        if g.shared_source {
            if shared_members.is_none() || g.source_record != parent_record {
                return Err(invalid("shared linked source requires its parent's object"));
            }
        } else {
            let object = fields::attribute(reference, parent_record, &g.source)?;
            if object["type"] != "object_t"
                || object["object_type"] != g.source_record
                || object.get("enum").is_some()
                || !matches!(
                    object["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
                || if g.source_array {
                    object["is_array"] != true
                } else {
                    !matches!(object.get("is_array"), None | Some(Value::Bool(false)))
                }
            {
                return Err(invalid(
                    "linked source cardinality must match the declared object",
                ));
            }
        }
        let attrs = &reference["objects"][&g.source_record]["attributes"];
        let enumerations = g
            .enumerations
            .iter()
            .map(|e| enumerations::Prepared::compile_linked(e, reference, &g.source_record))
            .collect::<Result<_, _>>()?;
        let timestamps = g
            .timestamps
            .iter()
            .map(|pair| LinkedTimestamp::compile(pair, reference, &g.source_record))
            .collect::<Result<_, _>>()?;
        let date_pairs = g
            .date_pairs
            .iter()
            .map(|pair| pair.compile(reference, &g.source_record))
            .collect::<Result<_, _>>()?;
        let required = identity::required(g.identity.as_ref(), attrs, reference)?;
        let source = if g.shared_source {
            source_path.to_owned()
        } else {
            format!("{source_path}.{}", g.source)
        };
        for url in &g.urls {
            let field = &attrs[&url.source];
            if field["type"] != "url_t" || !super::super::source_text::scalar(reference, field) {
                return Err(invalid(
                    "linked URL requires a declared scalar url_t member",
                ));
            }
        }
        if let Some(path) = &g.installation_path {
            let field = &attrs[&path.source];
            if field["type"] != "string_t" || !super::super::source_text::scalar(reference, field) {
                return Err(invalid(
                    "linked installation requires a declared scalar string path",
                ));
            }
        }
        for field in &g.integers {
            if field.decimal.is_some()
                && fields::attribute(reference, &g.source_record, &field.source)?["type"]
                    != "integer_t"
            {
                return Err(invalid(
                    "linked integer decimal fallback requires an integer_t source",
                ));
            }
        }
        let members: Vec<_> = g.members().collect();
        let geographics = g
            .geographics
            .iter()
            .map(|rule| geography::Prepared::compile(rule, g, &source, reference, class))
            .collect::<Result<Vec<_>, _>>()?;
        let presence_members: Vec<_> = shared_members
            .unwrap_or(&members)
            .iter()
            .copied()
            .chain(
                geographics
                    .iter()
                    .filter_map(|plan| plan.refused_source.as_deref()),
            )
            .collect();
        let fields = fields::Prepared::compile_members_and_scalars(
            &g.fields,
            &g.integers
                .iter()
                .map(|field| (field.source.as_str(), fields::MemberEncoding::Integer))
                .chain(
                    g.booleans
                        .iter()
                        .map(|field| (field.source.as_str(), fields::MemberEncoding::Boolean)),
                )
                .chain(g.timestamps.iter().flat_map(|pair| {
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
                }))
                .chain(g.enumerations.iter().flat_map(|rule| {
                    [
                        (
                            rule.source.as_str(),
                            fields::MemberEncoding::EnumerationCode,
                        ),
                        (
                            rule.source_label.as_str(),
                            fields::MemberEncoding::EnumerationLabel,
                        ),
                    ]
                }))
                .collect::<Vec<_>>(),
            &g.source_record,
            &source,
            (&presence_members, fields::PresenceCoverage::ProjectAll),
            reference,
            class,
        )?;
        let presence = super::super::source_presence::Plan::compile_with_record_domains(
            reference,
            &g.source_record,
        )?;
        for plan in plans {
            g.check_targets(plan, target_owner.0, target_owner.1)?;
        }
        let children = g
            .linked_records
            .iter()
            .map(|child| {
                Self::compile_declaration(
                    child,
                    (&g.source_record, &source),
                    (&g.target_collection, &[(&g.scope.0, g.scope.1.as_deref())]),
                    reference,
                    class,
                    plans,
                    child.shared_source.then_some(members.as_slice()),
                )
            })
            .collect::<Result<_, _>>()?;
        let embedded = g
            .children
            .iter()
            .map(|child| {
                super::children::Prepared::compile(
                    child,
                    &g.source_record,
                    &source,
                    &g.target_collection,
                    reference,
                    class,
                    plans,
                )
            })
            .collect::<Result<_, _>>()?;
        let inline_member = g
            .inline_reference
            .as_ref()
            .map(|reference| {
                reference
                    .member(target_owner.0)
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("inline reference is outside its owner"))
            })
            .transpose()?;
        Ok(Self {
            inline_member,
            fields,
            enumerations,
            timestamps,
            date_pairs,
            geographics,
            presence,
            children,
            embedded,
            uid_required: required.0,
            numeric_required: required.1,
            alternate_required: required.2,
        })
    }
}

impl AnchoredLinkedRecord {
    fn check_targets(
        &self,
        plan: &ValidationPlan,
        owner: &str,
        owner_selectors: &[(&str, Option<&str>)],
    ) -> Result<(), Error> {
        if !plan
            .object_selector(&self.target_collection)?
            .admits_root_array()
        {
            return Err(invalid(
                "linked native pool and binding require root-addressable arrays",
            ));
        }
        if let Some(reference) = &self.inline_reference {
            let member = reference
                .member(owner)
                .ok_or_else(|| invalid("inline reference is outside its owner"))?;
            let shape = if self.source_array {
                LinkedRecordValue::TextArray
            } else {
                LinkedRecordValue::Text
            };
            if !plan.linked_record_value(owner, member, owner_selectors, shape) {
                return Err(invalid(
                    "inline reference cardinality differs from its exact owner's declaration",
                ));
            }
            if reference.select_named_target {
                if reference.select_alternative || reference.target_backlink.is_some() {
                    return Err(invalid(
                        "named inline target requires one forward reference mode",
                    ));
                }
                plan.check_selected_inline_record_target(
                    &self.binding,
                    &reference.source,
                    &self.target_collection,
                )?;
            } else if let Some(backlink) = &reference.target_backlink {
                plan.check_inline_record_backlink(
                    &self.binding,
                    &reference.source,
                    &self.target_collection,
                    backlink,
                    reference.select_alternative,
                )?;
                let scope = [(&*self.scope.0, self.scope.1.as_deref())];
                self.check_value(plan, &scope, backlink, LinkedRecordValue::Text)?;
            } else {
                plan.check_inline_record_construction(
                    &self.binding,
                    &reference.source,
                    &self.target_collection,
                    reference.select_alternative,
                )?;
            }
        } else {
            if !plan.object_selector(&self.binding)?.admits_root_array() {
                return Err(invalid(
                    "linked native binding requires a root-addressable array",
                ));
            }
            let from = (&*self.owner_endpoint, owner);
            let to = (&*self.target_endpoint, &*self.target_collection);
            let value =
                self.scope.1.as_deref().ok_or_else(|| {
                    invalid("table bindings require a concrete linked record scope")
                })?;
            let scope = (&*self.scope.0, value);
            if self.grouped_target_refs {
                plan.check_grouped_record_link_construction(&self.binding, from, to, scope)?;
            } else {
                plan.check_record_link_construction(
                    &self.binding,
                    from,
                    to,
                    scope,
                    self.source_array,
                )?;
            }
        }
        let scope = [(&*self.scope.0, self.scope.1.as_deref())];
        if let Some(value) = self.scope.1.as_deref() {
            self.check_constant(plan, &scope, &self.scope.0, value)?;
        } else if !plan.linked_record_accepts_untagged(&self.target_collection, &self.scope.0) {
            return Err(invalid(
                "linked record target does not admit an omitted selector",
            ));
        }
        for field in &self.fields {
            let kind = match field.source_encoding {
                ObjectTextSourceEncoding::Text => LinkedRecordValue::TextOrRawKeyword,
                ObjectTextSourceEncoding::JsonValue { .. } => LinkedRecordValue::Text,
                ObjectTextSourceEncoding::TextArray => LinkedRecordValue::TextArray,
                ObjectTextSourceEncoding::IntegerDecimal { .. } => {
                    return Err(invalid("unsupported linked record codec"));
                }
            };
            let selectors = self.selectors_for(&field.source);
            self.check_value(plan, &selectors, &field.target, kind)?;
        }
        for field in &self.booleans {
            let selectors = self.selectors_for(&field.source);
            self.check_value(plan, &selectors, &field.target, LinkedRecordValue::Boolean)?;
        }
        for field in &self.integers {
            let selectors = self.selectors_for(&field.source);
            if let Some(branch) = &field.selection {
                self.check_integer_selection(plan, field, branch, &selectors)?;
            } else {
                self.check_value(plan, &selectors, &field.target, LinkedRecordValue::Integer)?;
            }
            if let Some(decimal) = &field.decimal {
                self.check_value(
                    plan,
                    &selectors,
                    &decimal.target,
                    LinkedRecordValue::IntegerDecimal {
                        max_bytes: decimal.max_bytes,
                    },
                )?;
            }
        }
        for url in &self.urls {
            if !plan.object_selector("url")?.admits_array_leaf()
                || !plan.occurrence_scalar("url.original", true)
                || !plan.occurrence_scalar("url.ecspect.context.role", true)
            {
                return Err(invalid(
                    "linked URL requires an appendable observed URL pool",
                ));
            }
            self.check_value(
                plan,
                &self.selectors_for(&url.source),
                &url.reference,
                LinkedRecordValue::Text,
            )?;
            plan.check_inline_text_construction(
                &url.binding,
                &format!("{}.{}", self.target_collection, url.reference),
                "url.original",
            )?;
        }
        if let Some(path) = &self.installation_path {
            let observed_scope = [("ecspect.context.role", Some("observable_file"))];
            let role = RawDocument::parse(br#""observable_file""#)?;
            if !plan.object_selector("file")?.admits_root_array()
                || !plan.linked_record_value(
                    "file",
                    "ecspect.context.role",
                    &observed_scope,
                    LinkedRecordValue::Constant(role.root()),
                )
                || !plan.linked_record_value(
                    "file",
                    "path",
                    &observed_scope,
                    LinkedRecordValue::Text,
                )
            {
                return Err(invalid(
                    "linked installation requires an appendable observed file pool",
                ));
            }
            let selectors = self.selectors_for(&path.source);
            for (reference, _) in path.references() {
                self.check_value(plan, &selectors, reference, LinkedRecordValue::Text)?;
            }
            plan.check_inline_record_construction(
                &path.installation_binding,
                &format!("{}.{}", self.target_collection, path.installation_reference),
                "file",
                true,
            )?;
            plan.check_inline_text_alternative(
                &path.path_binding,
                &format!("{}.{}", self.target_collection, path.path_reference),
                "file.path",
            )?;
        }
        for geographic in &self.geographics {
            for (index, target) in geographic.targets().into_iter().enumerate() {
                let selectors = self.selectors_for(geographic.sources()[index]);
                self.check_value(
                    plan,
                    &selectors,
                    target,
                    if index == 0 {
                        LinkedRecordValue::GeoPoint
                    } else {
                        LinkedRecordValue::Text
                    },
                )?;
            }
        }
        for enumeration in &self.enumerations {
            enumeration.check_targets(
                plan,
                &self.target_collection,
                &self.selectors_for(&enumeration.source),
                &self.selectors_for(&enumeration.source_label),
            )?;
        }
        for pair in &self.timestamps {
            for (source, target) in pair.sources().into_iter().zip(pair.targets()) {
                self.check_value(
                    plan,
                    &self.selectors_for(source),
                    target,
                    LinkedRecordValue::Timestamp,
                )?;
            }
        }
        for pair in &self.date_pairs {
            self.check_value(
                plan,
                &self.selectors_for(&pair.source_millis),
                &pair.target,
                LinkedRecordValue::NativeDatePair,
            )?;
            self.check_value(
                plan,
                &self.selectors_for(&pair.source_datetime),
                &pair.target,
                LinkedRecordValue::NativeDatePair,
            )?;
        }
        for constant in &self.presence_constants {
            let selectors = self.selectors_for(&constant.source);
            let encoded = serde_json::to_vec(&constant.value)?;
            let document = RawDocument::parse(&encoded)?;
            self.check_value(
                plan,
                &selectors,
                &constant.target,
                LinkedRecordValue::Constant(document.root()),
            )?;
        }

        identity::check_targets(
            self.identity.as_ref(),
            plan,
            &self.target_collection,
            &scope,
        )?;
        Ok(())
    }

    fn check_integer_selection(
        &self,
        plan: &ValidationPlan,
        field: &AnchoredLinkedInteger,
        branch: &LinkedIntegerSelection,
        selectors: &[(&str, Option<&str>)],
    ) -> Result<(), Error> {
        let discriminator = branch.discriminator.as_str();
        let enumeration = self
            .enumerations
            .iter()
            .find(|enumeration| enumeration.target == discriminator)
            .ok_or_else(|| invalid("linked integer requires a locally emitted enumeration"))?;
        if field.decimal.is_some()
            || selectors.iter().any(|(path, _)| *path == discriminator)
            || !enumeration
                .known_values
                .iter()
                .any(|value| value.target_value == branch.equals)
        {
            return Err(invalid("invalid linked integer selection"));
        }
        let mut outcomes = BTreeSet::from([None]);
        outcomes.extend(
            enumeration
                .known_values
                .iter()
                .map(|value| Some(value.target_value.as_str())),
        );
        for outcome in outcomes {
            let mut selected = selectors.to_vec();
            selected.push((discriminator, outcome));
            let target = if outcome == Some(branch.equals.as_str()) {
                &field.target
            } else {
                &branch.otherwise
            };
            self.check_value(plan, &selected, target, LinkedRecordValue::Integer)?;
        }
        Ok(())
    }

    fn selectors_for(&self, source: &str) -> Vec<(&str, Option<&str>)> {
        std::iter::once((self.scope.0.as_str(), self.scope.1.as_deref()))
            .chain(
                self.presence_constants
                    .iter()
                    .filter(|constant| constant.source == source)
                    .filter_map(|constant| {
                        constant
                            .value
                            .as_str()
                            .map(|value| (constant.target.as_str(), Some(value)))
                    }),
            )
            .collect()
    }

    fn check_constant(
        &self,
        plan: &ValidationPlan,
        selectors: &[(&str, Option<&str>)],
        target: &str,
        value: &str,
    ) -> Result<(), Error> {
        let encoded = serde_json::to_vec(value)?;
        let document = RawDocument::parse(&encoded)?;
        self.check_value(
            plan,
            selectors,
            target,
            LinkedRecordValue::Constant(document.root()),
        )
    }

    fn check_value(
        &self,
        plan: &ValidationPlan,
        selectors: &[(&str, Option<&str>)],
        target: &str,
        kind: LinkedRecordValue<'_>,
    ) -> Result<(), Error> {
        if !plan.linked_record_value(&self.target_collection, target, selectors, kind) {
            return Err(invalid(format!(
                "linked native target {}.{} does not admit its declared value",
                self.target_collection, target,
            )));
        }
        Ok(())
    }
}

pub(super) fn descriptions(
    groups: &[AnchoredLinkedRecord],
    parent: &str,
    source_path: &str,
    reference: &Value,
    result: &mut BTreeMap<String, String>,
) -> Result<(), Error> {
    for record in groups {
        let path = if record.shared_source {
            source_path.to_owned()
        } else {
            let path = format!("{source_path}.{}", record.source);
            describe(reference, parent, &record.source, path.clone(), result)?;
            path
        };
        for member in record.value_sources() {
            describe(
                reference,
                &record.source_record,
                member,
                format!("{path}.{member}"),
                result,
            )?;
        }
        super::children::descriptions(
            &record.children,
            &record.source_record,
            &path,
            reference,
            result,
        )?;
        descriptions(
            &record.linked_records,
            &record.source_record,
            &path,
            reference,
            result,
        )?;
    }
    Ok(())
}

pub(super) fn describe(
    reference: &Value,
    owner: &str,
    member: &str,
    path: String,
    result: &mut BTreeMap<String, String>,
) -> Result<(), Error> {
    let mut member = member;
    let mut path = path;
    loop {
        let meaning = fields::attribute(reference, owner, member)?["description"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| invalid("linked source member meaning missing"))?;
        result.insert(path.clone(), meaning.into());
        let Some((parent, _)) = member.rsplit_once('.') else {
            break;
        };
        member = parent;
        path = path
            .rsplit_once('.')
            .map(|(parent, _)| parent.to_owned())
            .ok_or_else(|| invalid("linked description parent path missing"))?;
    }
    Ok(())
}

pub(super) fn check_writers(
    descendants: &[&AnchoredLinkedRecord],
    target_owner: &str,
) -> Result<(), Error> {
    use super::super::record_groups::overlaps;
    for (pool, needed) in [
        (
            "url",
            descendants.iter().any(|record| {
                !record.urls.is_empty()
                    || record
                        .children
                        .iter()
                        .any(super::children::AnchoredChildCollection::uses_urls)
            }),
        ),
        (
            "file",
            descendants
                .iter()
                .any(|record| record.installation_path.is_some()),
        ),
    ] {
        if needed
            && (overlaps(pool, target_owner)
                || descendants
                    .iter()
                    .any(|record| record.owned_paths().any(|path| overlaps(pool, &path))))
        {
            return Err(invalid("linked value pool overlaps another record writer"));
        }
    }
    let mut bindings = BTreeMap::new();
    for record in descendants {
        if let Some(previous) = bindings.insert(record.binding.as_str(), *record)
            && (record.inline_reference.is_some()
                || serde_json::to_value(previous)? != serde_json::to_value(record)?)
        {
            return Err(invalid(
                "linked writers disagree on a shared binding declaration",
            ));
        }
        if record
            .owned_paths()
            .any(|writer| super::super::record_groups::overlaps(&writer, target_owner))
            || record.inline_reference.is_none()
                && descendants.iter().any(|other| {
                    super::super::record_groups::overlaps(&record.binding, &other.target_collection)
                        || other.inline_reference.is_none()
                            && record.binding != other.binding
                            && super::super::record_groups::overlaps(
                                &record.binding,
                                &other.binding,
                            )
                })
        {
            return Err(invalid(
                "linked writers overlap owner identity, pools or bindings",
            ));
        }
    }
    Ok(())
}
