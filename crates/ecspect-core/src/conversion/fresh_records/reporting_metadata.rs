//! Project one reporting envelope into the native schema and observer owners.
use super::super::{
    Error, FreshRecordPreconditions, Refusal, SourceObjectSelector, hash, invalid, source_presence,
    source_text, uid_pair,
};
use crate::{
    conversion::anchored_records::{FreshLinkedRecordResult, RecordPair},
    packages::{
        ObservationState,
        retirement::observe,
        transition::edit::{LocatedEdit, Segment, render_at},
    },
    raw_document::RawDocument,
    validation::ValidationPlan,
};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) const ROOT: &str = "metadata";
pub(crate) const SCHEMA: &str = "event.ecspect.source_schema";
pub(super) const TARGET_OWNERS: [&str; 3] = [SCHEMA, "observer", "ecspect.target.observer"];
const MAX_BYTES: usize = 1024 * 1024;
const PRODUCT: &str = "product";
const EXTENSION_OWNER: &[&str] = &["ecspect", "target", "observer"];
const UID: &str = "ecspect.target.observer.product_uid";

pub(crate) struct Member {
    pub source: &'static str,
    pub target: &'static str,
    pub kind: &'static str,
}
const MEMBERS: [Member; 6] = [
    Member {
        source: "version",
        target: "event.ecspect.source_schema.version",
        kind: "keyword",
    },
    Member {
        source: "product.name",
        target: "observer.product",
        kind: "keyword",
    },
    Member {
        source: "product.vendor_name",
        target: "observer.vendor",
        kind: "keyword",
    },
    Member {
        source: "product.version",
        target: "observer.version",
        kind: "keyword",
    },
    Member {
        source: "product.uid",
        target: UID,
        kind: "keyword",
    },
    Member {
        source: "product.uid_numeric",
        target: "ecspect.target.observer.product_uid_numeric",
        kind: "long",
    },
];

pub(crate) fn members(with_facility: bool) -> impl Iterator<Item = &'static Member> {
    MEMBERS.iter().chain(
        with_facility
            .then_some(&super::syslog_facility::MEMBERS)
            .into_iter()
            .flatten(),
    )
}

pub(in crate::conversion) struct Prepared {
    selector: SourceObjectSelector,
    with_facility: bool,
    presence: source_presence::Plan,
}

fn attribute<'a>(reference: &'a Value, member: &str) -> &'a Value {
    match member.strip_prefix("product.") {
        Some(leaf) => &reference["objects"][PRODUCT]["attributes"][leaf],
        None => &reference["objects"][ROOT]["attributes"][member],
    }
}

pub(super) fn descriptions(
    reference: &Value,
    class: &str,
    with_facility: bool,
) -> Result<BTreeMap<String, String>, Error> {
    std::iter::once((
        ROOT.to_owned(),
        &reference["classes"][class]["attributes"][ROOT],
    ))
    .chain(members(with_facility).map(|field| {
        (
            format!("{ROOT}.{}", field.source),
            attribute(reference, field.source),
        )
    }))
    .map(|(path, field)| {
        let meaning = field["description"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| invalid("missing pinned reporting metadata description"))?;
        Ok((path, meaning.to_owned()))
    })
    .collect()
}

impl Prepared {
    pub(super) fn compile(
        source: &Value,
        class: &str,
        plans: &[ValidationPlan],
        with_facility: bool,
    ) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(source, class, &[ROOT])?;
        let product = SourceObjectSelector::from_reference(source, class, &[ROOT, PRODUCT])?;
        if !selector.is_singleton()
            || selector.object_type() != ROOT
            || !product.is_singleton()
            || product.object_type() != PRODUCT
            || source["classes"][class]["attributes"][ROOT]["requirement"] != "required"
            || attribute(source, PRODUCT)["requirement"] != "required"
            || attribute(source, "version")["requirement"] != "required"
            || !uid_pair::pair_attributes(&source["objects"][PRODUCT]["attributes"])
            || source["objects"][PRODUCT]["constraints"]["at_least_one"]
                != serde_json::json!(["name", "uid"])
        {
            return Err(invalid(
                "reporting metadata source ownership or required presence changed",
            ));
        }
        if with_facility {
            super::syslog_facility::check(source)?;
        }
        for field in members(with_facility) {
            let attr = attribute(source, field.source);
            if field.kind == "keyword"
                && (!source_text::scalar(source, attr) || attr.get("enum").is_some())
            {
                return Err(invalid("reporting metadata requires scalar source text"));
            }
            if plans
                .iter()
                .any(|plan| !plan.context_witness_scalar(field.target, field.kind))
            {
                return Err(invalid(format!(
                    "reporting metadata target not admitted: {}",
                    field.target
                )));
            }
        }
        Ok(Self {
            selector,
            with_facility,
            presence: source_presence::Plan::compile_with_record_domains(source, ROOT)?,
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
        let selected = self
            .selector
            .select(&input)
            .map_err(|_| Refusal::SourceValue)?;
        let [occurrence] = selected.occurrences.as_slice() else {
            return Err(Refusal::SourceValue);
        };
        let metadata = occurrence.value;
        self.presence
            .validate(metadata)
            .map_err(|_| Refusal::SourceValue)?;
        let product = metadata.get(PRODUCT).ok_or(Refusal::SourceValue)?;
        let [uid, _] = uid_pair::checked_values(product, false, false)?;
        let bind_existing = uid.is_some_and(|source_uid| {
            source_uid
                .string()
                .is_some_and(|value| !value.trim().is_empty())
                && observe(original.root(), &UID.split('.').collect::<Vec<_>>())
                    .node
                    .is_some_and(|target| target.same_value(source_uid))
        });
        let prior_product = original.root().get("observer").is_some()
            || observe(original.root(), EXTENSION_OWNER).node.is_some();
        let facility =
            self.with_facility && super::syslog_facility::standard(metadata, original.root())?;
        let facts = members(facility)
            .filter_map(|field| {
                let value = match field.source.strip_prefix("product.") {
                    Some(member) => product.get(member),
                    None => metadata.get(field.source),
                }?;
                Some((field, value))
            })
            .collect::<Vec<_>>();
        let paths = facts
            .iter()
            .map(|(field, _)| field.target.split('.').collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let edits_at = paths
            .iter()
            .map(|path| path.iter().copied().map(Segment::Key).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut fields = Vec::new();
        let mut edits = Vec::new();
        let mut permitted_missing = Vec::new();
        for (((field, value), path), edit) in facts.into_iter().zip(&paths).zip(&edits_at) {
            if field.kind == "keyword" && value.string().is_none() {
                return Err(Refusal::SourceValue);
            }
            let before = observe(original.root(), path);
            let current = observe(staged.root(), path);
            let target = format!("/{}", path.join("/"));
            match (before.observation.state, current.observation.state) {
                (ObservationState::Absent, ObservationState::Absent) => {
                    if field.source.starts_with("product.") && prior_product && !bind_existing {
                        return Err(Refusal::ContextRequirement);
                    }
                    edits.push(LocatedEdit {
                        value,
                        target: edit,
                    });
                    permitted_missing.push(target.clone());
                }
                (ObservationState::Present, ObservationState::Present)
                    if before.node.is_some_and(|node| node.same_value(value))
                        && current.node.is_some_and(|node| node.same_value(value)) => {}
                _ => return Err(Refusal::TargetConflict),
            }
            fields.push(RecordPair {
                source: format!("/{ROOT}/{}", field.source.replace('.', "/")),
                target,
            });
        }
        let schema = format!("/{}", SCHEMA.replace('.', "/"));
        if native.validate(&original).diagnostics.iter().any(|item| {
            item.diagnostic.code != "required"
                || !(permitted_missing.contains(&item.diagnostic.path)
                    || (item.diagnostic.path == schema
                        && permitted_missing
                            .iter()
                            .any(|path| path.starts_with(&format!("{schema}/")))))
        }) {
            return Err(Refusal::ContextShape);
        }
        let candidate = render_at(staged.root(), &edits)
            .map_err(|_| Refusal::Representation)?
            .filter(|text| text.len() <= MAX_BYTES)
            .ok_or(Refusal::OutputLimit)?;
        let document =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::OutputLimit)?;
        if !native.validate(&document).structure_valid() {
            return Err(Refusal::TargetInvalid);
        }
        let mut unconverted_source_paths = Vec::new();
        let mut remaining = MAX_BYTES;
        for (owner, node) in [
            (format!("/{ROOT}"), metadata),
            (format!("/{ROOT}/{PRODUCT}"), product),
        ] {
            let product_owner = owner.ends_with("/product");
            for (name, _) in node.members().ok_or(Refusal::SourceValue)? {
                if (!product_owner
                    && (matches!(name, "product" | "version")
                        || (facility && matches!(name, "log_facility" | "log_facility_id"))))
                    || (product_owner
                        && MEMBERS
                            .iter()
                            .any(|field| field.source.strip_prefix("product.") == Some(name)))
                {
                    continue;
                }
                let path = format!("{owner}/{}", name.replace('~', "~0").replace('/', "~1"));
                remaining = remaining
                    .checked_sub(path.len() + 32)
                    .ok_or(Refusal::OutputLimit)?;
                unconverted_source_paths.push(path);
            }
        }
        unconverted_source_paths.sort_unstable();
        Ok(FreshLinkedRecordResult {
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: hash(candidate.as_bytes()),
            candidate,
            roots: vec![RecordPair {
                source: format!("/{ROOT}"),
                target: schema,
            }],
            fields,
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths,
            absent: Vec::new(),
            empty_collections: Vec::new(),
        })
    }
}
