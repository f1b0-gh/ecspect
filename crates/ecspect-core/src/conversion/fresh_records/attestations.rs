//! Per-occurrence construction of reported attestations and their native hash references.
use super::super::{
    EnumValue, Error, FreshRecordPreconditions, Refusal, SourceObjectSelector, enumeration, hash,
    invalid,
};
use crate::{
    conversion::anchored_records::{FreshLinkedRecordResult, RecordPair},
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{
            LocatedEdit, Segment, render_at, render_at_and_append_objects, render_text_appends_at,
        },
    },
    raw_document::{Kind, RawDocument, RawNode},
    validation::ValidationPlan,
};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const SOURCE: &str = "attestation_list";
pub(super) const TARGET: &str = "event.ecspect.attestations";
pub(super) const HASHES: &str = "related.hash";
const TARGET_POINTER: &str = "/event/ecspect/attestations";
const ATTESTATIONS: &[&str] = &["event", "ecspect", "attestations"];
const RELATED_HASHES: &[&str] = &["related", "hash"];
const IDENTITY: [&str; 3] = ["uid", "authority_uid", "chain_uid"];
const FINGERPRINT: &str = "attestation_fingerprint_value";
const DIGEST: &str = "attestation_signature_digest_value";
const MAX_BYTES: usize = 1024 * 1024;
const MAX_OCCURRENCES: usize = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Declaration {
    fingerprint_algorithms: Vec<EnumValue>,
    signature_algorithms: Vec<EnumValue>,
}

struct Algorithms {
    source: enumeration::Prepared,
    known: BTreeMap<u64, String>,
}

impl Algorithms {
    fn compile(reference: &Value, object: &str, table: Vec<EnumValue>) -> Result<Self, Error> {
        let fields = reference["objects"][object]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("attestation algorithm owner absent from source reference"))?;
        let mut known = BTreeMap::new();
        let mut tokens = BTreeSet::new();
        for row in table {
            if matches!(row.source_id, 0 | 99)
                || !tokens.insert(row.target_value.clone())
                || known.insert(row.source_id, row.target_value).is_some()
            {
                return Err(invalid("duplicate or reserved attestation algorithm"));
            }
        }
        if fields["algorithm_id"]["requirement"] != "required" {
            return Err(invalid("attestation algorithm ID must be required"));
        }
        let source = enumeration::Prepared::compile_pair(
            fields,
            "algorithm_id",
            "algorithm",
            known.keys().copied().chain([0, 99]).collect(),
            false,
        )?;
        Ok(Self { source, known })
    }

    fn native(&self, plan: &ValidationPlan, base: &str) -> Result<(), Error> {
        for (field, values) in [
            (
                "algorithm",
                self.known
                    .values()
                    .map(|value| Value::String(value.clone()))
                    .collect::<Vec<_>>(),
            ),
            (
                "unmapped_algorithm_code",
                vec![Value::from(0), Value::from(99)],
            ),
        ] {
            let path = format!("{base}.{field}");
            for value in values {
                let bytes = serde_json::to_vec(&value)?;
                let raw = RawDocument::parse(&bytes)?;
                if !plan.replacement_is_current_base_field(&path)
                    || !plan.admits_projection_occurrence(&path, raw.root())
                {
                    return Err(invalid(format!(
                        "attestation algorithm destination not admitted: {path}"
                    )));
                }
            }
        }
        Ok(())
    }

    fn build(&self, object: RawNode<'_>) -> Result<Map<String, Value>, Refusal> {
        let code = object
            .get("algorithm_id")
            .and_then(|value| value.number())
            .and_then(|number| number.as_u64())
            .ok_or(Refusal::SourceValue)?;
        let label = option_text(object, "algorithm")?;
        self.source.check_pair(Some(code), label)?;
        let mut values = Map::new();
        if let Some(algorithm) = self.known.get(&code) {
            values.insert("algorithm".into(), Value::String(algorithm.clone()));
        } else {
            values.insert("unmapped_algorithm_code".into(), Value::from(code));
        }
        if let Some(label) = label {
            values.insert("algorithm_label".into(), Value::String(label.into()));
        }
        Ok(values)
    }
}

pub(in crate::conversion) struct Prepared {
    source: SourceObjectSelector,
    fingerprint: Algorithms,
    signature: Algorithms,
}

pub(super) fn descriptions(
    reference: &Value,
    class: &str,
) -> Result<BTreeMap<String, String>, Error> {
    [
        "",
        "uid",
        "authority_uid",
        "chain_uid",
        "fingerprint",
        "fingerprint.algorithm_id",
        "fingerprint.algorithm",
        "fingerprint.value",
        "signatures",
        "signatures.algorithm_id",
        "signatures.algorithm",
        "signatures.digest",
        "signatures.digest.algorithm_id",
        "signatures.digest.algorithm",
        "signatures.digest.value",
    ]
    .into_iter()
    .map(|suffix| {
        let mut path = SOURCE.to_owned();
        let mut field = &reference["classes"][class]["attributes"][SOURCE];
        for member in suffix.split('.').filter(|member| !member.is_empty()) {
            let owner = field["object_type"]
                .as_str()
                .ok_or_else(|| invalid("pinned attestation source owner missing"))?;
            field = &reference["objects"][owner]["attributes"][member];
            path.push('.');
            path.push_str(member);
        }
        let text = field["description"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| invalid("pinned attestation source meaning missing"))?;
        Ok((path, text.to_owned()))
    })
    .collect()
}

impl Prepared {
    pub(super) fn compile(
        group: Declaration,
        reference: &Value,
        class: &str,
        plans: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let source = SourceObjectSelector::from_reference(reference, class, &[SOURCE])?;
        let attr = &reference["objects"]["attestation"]["attributes"];
        let value = &reference["objects"]["fingerprint"]["attributes"]["value"];
        if source.is_singleton()
            || source.object_type() != "attestation"
            || reference["objects"]["attestation"]["constraints"]["at_least_one"]
                != serde_json::json!(["fingerprint", "signatures"])
            || attr["fingerprint"]["object_type"] != "fingerprint"
            || attr["fingerprint"]["is_array"] == true
            || attr["signatures"]["object_type"] != "digital_signature"
            || attr["signatures"]["is_array"] != true
            || reference["objects"]["digital_signature"]["attributes"]["digest"]["object_type"]
                != "fingerprint"
            || value["type"] != "file_hash_t"
            || value["requirement"] != "required"
            || value["is_array"] == true
            || IDENTITY
                .iter()
                .any(|name| attr[*name]["type"] != "string_t" || attr[*name]["is_array"] == true)
        {
            return Err(invalid("pinned attestation proof alternatives changed"));
        }
        let fingerprint =
            Algorithms::compile(reference, "fingerprint", group.fingerprint_algorithms)?;
        let signature =
            Algorithms::compile(reference, "digital_signature", group.signature_algorithms)?;
        for plan in plans {
            if !plan.occurrence_text_array(HASHES) {
                return Err(invalid(
                    "attestation requires an admitted related hash array",
                ));
            }
            plan.check_inline_text_construction(
                FINGERPRINT,
                &format!("{TARGET}.fingerprint.value_ref"),
                HASHES,
            )?;
            plan.check_inline_text_construction(
                DIGEST,
                &format!("{TARGET}.signatures.digest.value_ref"),
                HASHES,
            )?;
            fingerprint.native(plan, &format!("{TARGET}.fingerprint"))?;
            fingerprint.native(plan, &format!("{TARGET}.signatures.digest"))?;
            signature.native(plan, &format!("{TARGET}.signatures"))?;
        }
        Ok(Self {
            source,
            fingerprint,
            signature,
        })
    }

    pub(super) fn project(
        &self,
        (source, context): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        if source.len().max(context.len()).max(staged.len()) > MAX_BYTES {
            return Err(Refusal::OutputLimit);
        }
        if proof.source_sha256 != hash(source) || proof.context_sha256 != hash(context) {
            return Err(Refusal::Association);
        }
        let input = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if !native.validate(&original).structure_valid() {
            return Err(Refusal::ContextShape);
        }
        let old_roots = existing_array(original.root(), staged.root(), ATTESTATIONS)?;
        // Preserve the selected record form. For an existing related-object
        // array, allocate another owner instead of rebinding a prior offset.
        let related_index = if original
            .root()
            .get("related")
            .is_some_and(|value| value.kind() == Kind::Array)
        {
            let existing = existing_array(original.root(), staged.root(), &["related"])?
                .ok_or(Refusal::ContextShape)?;
            let index = existing.items().ok_or(Refusal::ContextShape)?.count();
            if index >= MAX_OCCURRENCES {
                return Err(Refusal::OutputLimit);
            }
            Some(index)
        } else {
            None
        };
        let old_hashes = if related_index.is_none() {
            existing_array(original.root(), staged.root(), RELATED_HASHES)?
        } else {
            None
        };
        let prior_roots = old_roots
            .and_then(|value| value.items())
            .map_or(0, Iterator::count);
        let mut work = Work {
            budget: MAX_BYTES,
            hash_prefix: related_index.map_or_else(
                || "/related/hash".into(),
                |index| format!("/related/{index}/hash"),
            ),
            ..Work::default()
        };
        if let Some(items) = old_hashes.and_then(|value| value.items()) {
            for item in items {
                work.push_hash(item.string().ok_or(Refusal::ContextShape)?)?;
            }
        }
        let prior_hashes = work.hashes.len();
        let selected = self
            .source
            .select(&input)
            .map_err(|_| Refusal::SourceValue)?;
        if prior_roots.saturating_add(selected.occurrences.len()) > MAX_OCCURRENCES {
            return Err(Refusal::OutputLimit);
        }
        let mut records = Vec::new();
        let mut roots = Vec::new();
        for (index, occurrence) in selected.occurrences.iter().enumerate() {
            let target = format!("{TARGET_POINTER}/{}", prior_roots + index);
            records.push(self.record(&mut work, occurrence.value, &occurrence.pointer, &target)?);
            work.charge(occurrence.pointer.len() + target.len() + 64)?;
            roots.push(RecordPair {
                source: occurrence.pointer.clone(),
                target,
            });
        }

        let mut candidate = staged
            .write_compact()
            .map_err(|_| Refusal::Representation)?;
        if !records.is_empty() {
            candidate = append_records(&staged, records, old_roots.is_some())?;
        }
        if work.hashes.len() > prior_hashes {
            let bytes = if related_index.is_some() {
                serde_json::to_vec(&serde_json::json!({"hash": work.hashes}))
            } else {
                serde_json::to_vec(&work.hashes)
            }
            .map_err(|_| Refusal::Representation)?;
            let array = RawDocument::parse(&bytes).map_err(|_| Refusal::OutputLimit)?;
            let partial =
                RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
            let field = [Segment::Key("related"), Segment::Key("hash")];
            let path = if related_index.is_some() {
                &field[..1]
            } else {
                &field[..]
            };
            let edits = [LocatedEdit {
                value: array.root(),
                target: path,
            }];
            candidate = if related_index.is_some() {
                render_at_and_append_objects(partial.root(), &[], &edits)
            } else if old_hashes.is_some() {
                render_text_appends_at(partial.root(), &edits)
            } else {
                render_at(partial.root(), &edits)
            }
            .map_err(|_| Refusal::Representation)?
            .ok_or(Refusal::OutputLimit)?;
        }
        if candidate.len() > MAX_BYTES {
            return Err(Refusal::OutputLimit);
        }
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        for binding in [FINGERPRINT, DIGEST] {
            let links = work
                .links
                .iter()
                .filter(|link| link.binding == binding)
                .map(|link| (link.reference.as_str(), link.hash.as_str()))
                .collect::<Vec<_>>();
            if !links.is_empty() {
                native
                    .verify_constructed_inline_links(binding, &links, &document)
                    .map_err(|_| Refusal::TargetInvalid)?;
            }
        }
        work.unconverted.sort_unstable();
        Ok(FreshLinkedRecordResult {
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            roots,
            fields: work.fields,
            references: work
                .links
                .into_iter()
                .map(|link| RecordPair {
                    source: link.source,
                    target: link.reference,
                })
                .collect(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: work.unconverted,
            absent: selected.absent,
            empty_collections: selected.empty_collections,
        })
    }

    fn record(
        &self,
        work: &mut Work,
        record: RawNode<'_>,
        source: &str,
        target: &str,
    ) -> Result<Value, Refusal> {
        let mut values = Map::new();
        for key in IDENTITY {
            if let Some(text) = option_text(record, key)? {
                work.field(format!("{source}/{key}"), format!("{target}/{key}"))?;
                values.insert(key.into(), Value::String(text.into()));
            }
        }
        let fingerprint = record.get("fingerprint");
        let signatures = record.get("signatures");
        if fingerprint.is_none() && signatures.is_none() {
            return Err(Refusal::SourceValue);
        }
        if let Some(fingerprint) = fingerprint {
            values.insert(
                "fingerprint".into(),
                self.build_fingerprint(
                    work,
                    fingerprint,
                    &format!("{source}/fingerprint"),
                    &format!("{target}/fingerprint"),
                    FINGERPRINT,
                )?,
            );
        }
        if let Some(signatures) = signatures {
            let mut items = Vec::new();
            for (index, signature) in signatures.items().ok_or(Refusal::SourceValue)?.enumerate() {
                work.count()?;
                let source = format!("{source}/signatures/{index}");
                let target = format!("{target}/signatures/{index}");
                let mut values = self.signature.build(signature)?;
                work.algorithm_fields(&values, &source, &target)?;
                if let Some(digest) = signature.get("digest") {
                    values.insert(
                        "digest".into(),
                        self.build_fingerprint(
                            work,
                            digest,
                            &format!("{source}/digest"),
                            &format!("{target}/digest"),
                            DIGEST,
                        )?,
                    );
                }
                work.omissions(signature, &source, &["algorithm_id", "algorithm", "digest"])?;
                items.push(Value::Object(values));
            }
            if items.is_empty() {
                return Err(Refusal::SourceValue);
            }
            values.insert("signatures".into(), Value::Array(items));
        }
        work.omissions(
            record,
            source,
            &[
                "uid",
                "authority_uid",
                "chain_uid",
                "fingerprint",
                "signatures",
            ],
        )?;
        Ok(Value::Object(values))
    }

    fn build_fingerprint(
        &self,
        work: &mut Work,
        object: RawNode<'_>,
        source: &str,
        target: &str,
        binding: &'static str,
    ) -> Result<Value, Refusal> {
        work.count()?;
        let mut values = self.fingerprint.build(object)?;
        work.algorithm_fields(&values, source, target)?;
        let hash = option_text(object, "value")?.ok_or(Refusal::SourceValue)?;
        let pointer = format!("{}/{}", work.hash_prefix, work.hashes.len());
        work.push_hash(hash)?;
        let reference = format!("{target}/value_ref");
        let source_value = format!("{source}/value");
        work.charge(reference.len() + source_value.len() + pointer.len() + 96)?;
        values.insert("value_ref".into(), Value::String(pointer.clone()));
        work.links.push(Link {
            binding,
            source: source_value,
            reference,
            hash: pointer,
        });
        work.omissions(object, source, &["algorithm_id", "algorithm", "value"])?;
        Ok(Value::Object(values))
    }
}

fn option_text<'a>(object: RawNode<'a>, field: &str) -> Result<Option<&'a str>, Refusal> {
    object
        .get(field)
        .map(|value| value.string().ok_or(Refusal::SourceValue))
        .transpose()
}

fn existing_array<'a>(
    original: RawNode<'a>,
    staged: RawNode<'_>,
    path: &[&str],
) -> Result<Option<RawNode<'a>>, Refusal> {
    let original = observe(original, path);
    let staged = observe(staged, path);
    match (original.observation.state, staged.observation.state) {
        (ObservationState::Absent, ObservationState::Absent) => Ok(None),
        (ObservationState::Present, ObservationState::Present) => {
            let value = original.node.ok_or(Refusal::ContextShape)?;
            if value.kind() != Kind::Array
                || !staged.node.is_some_and(|other| other.same_value(value))
            {
                return Err(Refusal::TargetConflict);
            }
            Ok(Some(value))
        }
        _ => Err(Refusal::TargetConflict),
    }
}

fn append_records(
    staged: &RawDocument<'_>,
    records: Vec<Value>,
    exists: bool,
) -> Result<String, Refusal> {
    let path = [
        Segment::Key("event"),
        Segment::Key("ecspect"),
        Segment::Key("attestations"),
    ];
    let records = if exists {
        records
    } else {
        vec![Value::Array(records)]
    };
    let raw = records
        .iter()
        .map(serde_json::to_vec)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Refusal::Representation)?;
    let documents = raw
        .iter()
        .map(|value| RawDocument::parse(value))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Refusal::OutputLimit)?;
    let edits = documents
        .iter()
        .map(|document| LocatedEdit {
            value: document.root(),
            target: &path,
        })
        .collect::<Vec<_>>();
    if exists {
        render_at_and_append_objects(staged.root(), &[], &edits)
    } else {
        render_at(staged.root(), &edits)
    }
    .map_err(|_| Refusal::Representation)?
    .ok_or(Refusal::OutputLimit)
}

struct Link {
    binding: &'static str,
    source: String,
    reference: String,
    hash: String,
}

#[derive(Default)]
struct Work {
    budget: usize,
    count: usize,
    hash_prefix: String,
    hashes: Vec<String>,
    fields: Vec<RecordPair>,
    links: Vec<Link>,
    unconverted: Vec<String>,
}
impl Work {
    fn charge(&mut self, amount: usize) -> Result<(), Refusal> {
        self.budget = self
            .budget
            .checked_sub(amount)
            .ok_or(Refusal::OutputLimit)?;
        Ok(())
    }
    fn count(&mut self) -> Result<(), Refusal> {
        self.count += 1;
        if self.count > MAX_OCCURRENCES {
            return Err(Refusal::OutputLimit);
        }
        Ok(())
    }
    fn push_hash(&mut self, value: &str) -> Result<(), Refusal> {
        if self.hashes.len() >= MAX_OCCURRENCES {
            return Err(Refusal::OutputLimit);
        }
        self.charge(value.len() + 32)?;
        self.hashes.push(value.into());
        Ok(())
    }
    fn field(&mut self, source: String, target: String) -> Result<(), Refusal> {
        self.charge(source.len() + target.len() + 64)?;
        self.fields.push(RecordPair { source, target });
        Ok(())
    }
    fn algorithm_fields(
        &mut self,
        values: &Map<String, Value>,
        source: &str,
        target: &str,
    ) -> Result<(), Refusal> {
        for key in values.keys() {
            self.field(
                format!(
                    "{source}/{}",
                    if key == "algorithm_label" {
                        "algorithm"
                    } else {
                        "algorithm_id"
                    }
                ),
                format!("{target}/{key}"),
            )?;
        }
        Ok(())
    }
    fn omissions(
        &mut self,
        value: RawNode<'_>,
        source: &str,
        projected: &[&str],
    ) -> Result<(), Refusal> {
        for (key, _) in value.members().ok_or(Refusal::SourceValue)? {
            if !projected.contains(&key) {
                let pointer = format!("{source}/{}", key.replace('~', "~0").replace('/', "~1"));
                self.charge(pointer.len() + 32)?;
                self.unconverted.push(pointer);
            }
        }
        Ok(())
    }
}
