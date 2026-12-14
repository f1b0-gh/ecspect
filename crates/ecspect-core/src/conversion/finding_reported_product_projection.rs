//! Guard allocation of a reported product in the primary Finding's product pool.
use super::{FreshRecordPreconditions, Refusal, SourceObjectSelector, hash, invalid};
use super::{
    anchored_records::{FreshLinkedRecordResult, RecordPair},
    finding_reported_product::{OWNER, Product},
};
use crate::{
    Error,
    packages::transition::edit::{LocatedEdit, Segment, render_at_and_append_objects},
    raw_document::{Limits, RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;

pub(crate) fn source_owner(class: &str) -> &'static str {
    if class == "security_finding" {
        "finding"
    } else {
        "finding_info"
    }
}
pub(crate) const POOL: &str = "event.ecspect.collection_product";
pub(crate) const LINK: &str = "event.ecspect.finding_product_context.primary_product_ref";
const POOL_POINTER: &str = "/event/ecspect/collection_product";
const LINK_POINTER: &str = "/event/ecspect/finding_product_context/primary_product_ref";
const POOL_PATH: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("collection_product"),
];
const LINK_PATH: &[Segment<'_>] = &[
    Segment::Key("event"),
    Segment::Key("ecspect"),
    Segment::Key("finding_product_context"),
    Segment::Key("primary_product_ref"),
];

pub(crate) struct Prepared {
    source: SourceObjectSelector,
    class: String,
}

impl Prepared {
    pub(crate) fn compile(
        reference: &Value,
        class: &str,
        targets: &[ValidationPlan],
    ) -> Result<Self, Error> {
        let owner = source_owner(class);
        let source = SourceObjectSelector::from_reference(reference, class, &[owner])?;
        let info = &reference["objects"][owner]["attributes"];
        if !source.is_singleton()
            || source.object_type() != owner
            || reference["classes"][class]["attributes"][owner]["requirement"] != "required"
            || owner == "finding"
                && (info["title"]["type"] != "string_t"
                    || info["title"]["requirement"] != "required")
            || info["uid"]["type"] != "string_t"
            || info["uid"]["requirement"] != "required"
            || info["product_uid"]["type"] != "string_t"
            || info["product"]["type"] != "object_t"
            || info["product"]["object_type"] != "product"
            || !matches!(
                info["product"].get("is_array"),
                None | Some(Value::Bool(false))
            )
            || targets.is_empty()
        {
            return Err(invalid(
                "Unexpected reported Finding product source or route",
            ));
        }
        for target in targets {
            if !target.object_selector(POOL)?.admits_root_array() {
                return Err(invalid(
                    "Finding product pool requires addressable occurrences",
                ));
            }
            target.check_inline_record_backlink(
                "source_primary_finding_product",
                LINK,
                POOL,
                "parent_ref",
                false,
            )?;
        }
        Ok(Self {
            source,
            class: class.into(),
        })
    }

    pub(crate) fn project(
        &self,
        (source, context): (&[u8], &[u8]),
        staged: &str,
        proof: &FreshRecordPreconditions,
        native: &ValidationPlan,
    ) -> Result<FreshLinkedRecordResult, Refusal> {
        if source.len().max(context.len()).max(staged.len()) > Limits::default().max_bytes {
            return Err(Refusal::OutputLimit);
        }
        if hash(source) != proof.source_sha256 || hash(context) != proof.context_sha256 {
            return Err(Refusal::Association);
        }
        let raw = RawDocument::parse(source).map_err(|_| Refusal::SourceValue)?;
        let original = RawDocument::parse(context).map_err(|_| Refusal::ContextShape)?;
        let staged = RawDocument::parse(staged.as_bytes()).map_err(|_| Refusal::ContextShape)?;
        if !original.root().same_value(staged.root())
            || !native.validate(&original).structure_valid()
        {
            return Err(Refusal::ContextShape);
        }
        let selected = self.source.select(&raw).map_err(|_| Refusal::SourceValue)?;
        let [finding] = selected.occurrences.as_slice() else {
            return Err(Refusal::SourceValue);
        };
        if source_owner(&self.class) == "finding"
            && finding
                .value
                .get("title")
                .and_then(RawNode::string)
                .is_none()
        {
            return Err(Refusal::SourceValue);
        }
        let product = Product::read(finding.value)?;
        let mut result = FreshLinkedRecordResult {
            source_sha256: proof.source_sha256.clone(),
            context_sha256: proof.context_sha256.clone(),
            candidate_sha256: String::new(),
            candidate: String::new(),
            roots: Vec::new(),
            fields: Vec::new(),
            references: Vec::new(),
            source_advisories: Vec::new(),
            context_relocations: Vec::new(),
            unconverted_source_paths: Vec::new(),
            absent: Vec::new(),
            empty_collections: Vec::new(),
        };
        if let Some(product) = product {
            product.require_finding(original.root(), &self.class)?;
            if resolve_pointer(original.root(), LINK_POINTER).is_some() {
                return Err(Refusal::TargetConflict);
            }
            let index = resolve_pointer(staged.root(), POOL_POINTER)
                .map(|value| {
                    value
                        .items()
                        .map(|rows| rows.len())
                        .ok_or(Refusal::ContextShape)
                })
                .transpose()?
                .unwrap_or(0);
            let occurrence = format!("{POOL_POINTER}/{index}");
            let record = product.native_record()?;
            let payload =
                serde_json::to_vec(&record.record).map_err(|_| Refusal::Representation)?;
            let payload = RawDocument::parse(&payload).map_err(|_| Refusal::OutputLimit)?;
            let reference = serde_json::to_vec(&occurrence).map_err(|_| Refusal::Representation)?;
            let reference = RawDocument::parse(&reference).map_err(|_| Refusal::Representation)?;
            result.candidate = render_at_and_append_objects(
                staged.root(),
                &[LocatedEdit {
                    value: reference.root(),
                    target: LINK_PATH,
                }],
                &[LocatedEdit {
                    value: payload.root(),
                    target: POOL_PATH,
                }],
            )
            .map_err(|_| Refusal::TargetConflict)?
            .ok_or(Refusal::OutputLimit)?;
            let candidate = RawDocument::parse(result.candidate.as_bytes())
                .map_err(|_| Refusal::OutputLimit)?;
            if !native.validate(&candidate).structure_valid() {
                return Err(Refusal::TargetInvalid);
            }
            if product.uses_legacy_uid {
                result.fields.push(pair(
                    format!("{}/product_uid", finding.pointer),
                    format!("{occurrence}/product_uid"),
                ));
            }
            if let Some(details) = product.details {
                let root = format!("{}/product", finding.pointer);
                result.roots.push(pair(root.clone(), occurrence.clone()));
                result.unconverted_source_paths.extend(
                    record
                        .unconverted
                        .into_iter()
                        .map(|path| format!("{root}/{path}")),
                );
                result
                    .fields
                    .extend(field_evidence(details, &root, &occurrence));
            }
            result.references.extend([
                pair(LINK_POINTER.into(), occurrence.clone()),
                pair(format!("{occurrence}/parent_ref"), OWNER.into()),
            ]);
        } else {
            result.candidate = staged
                .write_compact()
                .map_err(|_| Refusal::Representation)?;
            result.absent.extend(
                ["product", "product_uid"].map(|name| format!("{}/{name}", finding.pointer)),
            );
        }
        result.candidate_sha256 = hash(result.candidate.as_bytes());
        Ok(result)
    }
}

fn pair(source: String, target: String) -> RecordPair {
    RecordPair { source, target }
}

fn field_evidence(source: RawNode<'_>, root: &str, occurrence: &str) -> Vec<RecordPair> {
    let mut fields = Vec::new();
    for (from, to) in [
        ("uid", "product_uid"),
        ("uid_numeric", "uid_numeric"),
        ("name", "definition_name"),
        ("version", "definition_version"),
        ("vendor_name", "product_vendor"),
        ("cpe_name", "product_cpe"),
        ("lang", "product_language"),
    ] {
        if source.get(from).is_some() {
            fields.push(pair(format!("{root}/{from}"), format!("{occurrence}/{to}")));
        }
    }
    if let Some(feature) = source.get("feature") {
        for (from, to) in [
            ("uid", "feature_uid"),
            ("uid_numeric", "uid_numeric"),
            ("name", "feature_name"),
            ("version", "feature_version"),
        ] {
            if feature.get(from).is_some() {
                fields.push(pair(
                    format!("{root}/feature/{from}"),
                    format!("{occurrence}/feature/{to}"),
                ));
            }
        }
    }
    fields
}
