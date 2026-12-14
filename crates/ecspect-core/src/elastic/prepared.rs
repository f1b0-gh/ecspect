//! Immutable destination preparation bound to native dataset admission.
mod recovery;
pub use recovery::RecoveredCreate;

use super::{Plan, invalid};
use crate::{Error, dataset::DatasetPlan, publication, raw_document::RawDocument};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// A prepared create, never a publication acknowledgement.
///
/// Owns exactly the request whose identity and content are used by its receipt
/// methods. The sidecar records source identities; it is not an authorization
/// token or proof of the destination's installed mapping.
pub struct PreparedCreate {
    index: String,
    id: String,
    request: String,
    document_start: usize,
    receipt: Value,
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl Plan {
    /// Admit the full native dataset selection, then the destination contract.
    ///
    /// The input must already use the desired representation. Flat-key
    /// compatibility is an explicit earlier adaptation, never an implicit
    /// transformation performed during publication.
    pub fn prepare_dataset_create(
        &self,
        dataset: &DatasetPlan,
        selection: &str,
        index: &str,
        id: &str,
        document: &RawDocument<'_>,
    ) -> Result<PreparedCreate, Error> {
        if !dataset.validate(selection, document)?.structure_valid() {
            return Err(invalid("native dataset admission refused the document"));
        }
        let request = self.bulk_create_document(index, id, document)?;
        PreparedCreate::from_request(
            dataset,
            selection,
            index,
            id,
            request,
            json!({"destination_definition_sha256":self.compatibility()["definition_sha256"]}),
        )
    }
}
impl PreparedCreate {
    pub(super) fn from_request(
        dataset: &DatasetPlan,
        selection: &str,
        index: &str,
        id: &str,
        request: String,
        destination: Value,
    ) -> Result<Self, Error> {
        let document_start = request
            .find('\n')
            .and_then(|position| position.checked_add(1))
            .ok_or_else(|| invalid("prepared create has no action boundary"))?;
        let document_bytes = request
            .get(document_start..)
            .and_then(|tail| tail.strip_suffix('\n'))
            .ok_or_else(|| invalid("prepared create has no document boundary"))?;
        // A caller may have parsed with wider custom limits. Retained documents
        // must also fit the standard bounds used after restart/readback.
        RawDocument::parse(document_bytes.as_bytes())?;
        let mut receipt = json!({
            "status":"prepared",
            "format":"ecspect-elastic-preparation-v1",
            "index":index,
            "id":id,
            "dataset":dataset.config().dataset,
            "selection":selection,
            "dataset_source_sha256":dataset.source_fingerprint(),
            "catalogue_sha256":dataset.catalogue_fingerprint(),
            "catalogue_version":dataset.release().version(),
            "ecs_version":dataset.release().ecs_version(),

            "document_sha256":sha256(document_bytes.as_bytes()),
            "request_sha256":sha256(request.as_bytes())
        });
        let fields = destination
            .as_object()
            .ok_or_else(|| invalid("destination identity must be an object"))?;
        for (key, value) in fields {
            receipt[key] = value.clone();
        }
        Ok(PreparedCreate {
            index: index.into(),
            id: id.into(),
            request,
            document_start,
            receipt,
        })
    }
}

impl PreparedCreate {
    /// Exact action/document NDJSON bytes; a transport must not rewrite them.
    pub fn request(&self) -> &str {
        &self.request
    }

    /// Stable preparation metadata, independent of subsequent response states.
    pub fn receipt(&self) -> &Value {
        &self.receipt
    }

    /// Interpret one create response using only the retained request identity.
    pub fn assess(&self, response: Option<(u16, &[u8])>) -> Value {
        publication::assess_bulk_raw(&[(&self.index, &self.id)], response)
            .into_iter()
            .next()
            .unwrap_or_else(|| json!({"status":"unknown","reason":"missing-item-assessment"}))
    }

    /// Compare a GET readback with the exact admitted document retained here.
    /// A conflict or unknown state is never permission to issue a second write.
    pub fn reconcile(&self, response: Option<(u16, &[u8])>) -> Result<Value, Error> {
        let source = self
            .request
            .get(self.document_start..)
            .and_then(|tail| tail.strip_suffix('\n'))
            .ok_or_else(|| invalid("prepared document boundary is invalid"))?;
        let expected = RawDocument::parse(source.as_bytes())?;
        // The GET envelope adds one level and metadata around the admitted
        // document. Its separate budget must not reduce the source's domain.
        let limits = crate::raw_document::Limits {
            max_bytes: 2 * 1024 * 1024,
            max_depth: 65,
            max_nodes: 131_072,
        };
        Ok(publication::reconcile_raw_with_limits(
            &self.index,
            &self.id,
            &expected,
            response,
            limits,
        ))
    }
}
