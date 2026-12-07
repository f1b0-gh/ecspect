//! Host-persisted native preparation. No I/O and no replay authority.
use super::PreparedCreate;
use crate::{
    Error,
    dataset::DatasetPlan,
    elastic::{NativeMapping, invalid},
    raw_document::{Limits, RawDocument},
};
use serde::Serialize;
use serde_json::Value;

const FORMAT: &str = "ecspect-elastic-recovery-v1";
const MAX_CHECKPOINT_BYTES: usize = 8 * 1024 * 1024;
const MAX_REQUEST_BYTES: usize = 1024 * 1024 + 4096;

/// An uncertain prior create restored for observation, never for dispatch.
///
/// No request accessor or conversion to PreparedCreate is supplied. The host
/// must authenticate the journal and bind the destination/cluster, principal
/// and authorization before consulting any response. A digest is not a MAC.
/// This type cannot prove fsync, exclusive ownership, or the installed mapping.
pub struct RecoveredCreate {
    preparation: PreparedCreate,
}

impl PreparedCreate {
    /// Encode a native preparation for a trusted host journal, before dispatch.
    ///
    /// Stores only one copy of the sent document. Persist atomically and durably
    /// with the host's destination/principal binding before obtaining transport
    /// effects. This method performs no I/O and does not acknowledge persistence.
    /// The input-document hash is provenance: pre-encoding bytes are not stored.
    pub fn checkpoint(&self) -> Result<Vec<u8>, Error> {
        if self.receipt.get("destination_mapping_sha256").is_none() {
            return Err(invalid("checkpoint requires a native dataset mapping"));
        }
        #[derive(Serialize)]
        struct Checkpoint<'a> {
            format: &'static str,
            receipt: &'a Value,
            request: &'a str,
        }
        let bytes = serde_json::to_vec(&Checkpoint {
            format: FORMAT,
            receipt: &self.receipt,
            request: &self.request,
        })?;
        if bytes.len() > MAX_CHECKPOINT_BYTES || self.request.len() > MAX_REQUEST_BYTES {
            return Err(invalid("checkpoint resource limit exceeded"));
        }
        Ok(bytes)
    }
}

impl NativeMapping {
    /// Restore a native preparation from a trusted, destination-bound journal.
    /// Revalidates the current dataset contract and mapping, and compares the
    /// exact canonical request and receipt identities. No backend is contacted.
    ///
    /// The original compact-input SHA256 remains journal provenance, because
    /// exact integer transport encoding may have changed the original spelling.
    /// Only its shape can be checked here. The host owns journal authenticity,
    /// original destination/principal binding and authorization for observation.
    /// Changed contracts require the original pinned plans, not silent migration.
    pub fn restore_dataset_create(
        &self,
        dataset: &DatasetPlan,
        checkpoint: &[u8],
    ) -> Result<RecoveredCreate, Error> {
        let parsed = RawDocument::parse_with_limits(
            checkpoint,
            Limits {
                max_bytes: MAX_CHECKPOINT_BYTES,
                max_depth: 8,
                max_nodes: 256,
            },
        )?;
        let saved = parsed.to_value_exact()?;
        let envelope = saved
            .as_object()
            .ok_or_else(|| invalid("checkpoint must be an object"))?;
        if envelope.len() != 3
            || saved["format"] != FORMAT
            || !envelope.contains_key("receipt")
            || !envelope.contains_key("request")
        {
            return Err(invalid("unsupported checkpoint envelope"));
        }
        let request = saved["request"]
            .as_str()
            .ok_or_else(|| invalid("checkpoint request must be a string"))?;
        if request.len() > MAX_REQUEST_BYTES {
            return Err(invalid("checkpoint request resource limit exceeded"));
        }
        let receipt = &saved["receipt"];
        let text = |key: &str| {
            receipt[key]
                .as_str()
                .ok_or_else(|| invalid(format!("checkpoint receipt requires {key}")))
        };
        let input_hash = text("input_document_sha256")?;
        if input_hash.len() != 64
            || !input_hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(invalid("invalid checkpoint input fingerprint"));
        }
        let source = request
            .split_once('\n')
            .and_then(|(_, tail)| tail.strip_suffix('\n'))
            .ok_or_else(|| invalid("invalid checkpoint NDJSON boundaries"))?;
        let document = RawDocument::parse(source.as_bytes())?;
        let mut preparation = self.prepare_dataset_create(
            dataset,
            text("selection")?,
            text("index")?,
            text("id")?,
            &document,
        )?;
        // Revalidation establishes current acceptance of the sent values. It
        // cannot reconstruct pre-encoding spelling; retain that journal claim.
        preparation.receipt["input_document_sha256"] = Value::String(input_hash.into());
        if preparation.request != request || preparation.receipt != *receipt {
            return Err(invalid(
                "checkpoint differs from admitted native preparation",
            ));
        }
        Ok(RecoveredCreate { preparation })
    }
}

impl RecoveredCreate {
    /// Original preparation provenance; never an acknowledgement of publication.
    pub fn receipt(&self) -> &Value {
        self.preparation.receipt()
    }

    /// Assess a late acknowledgement for the same identity. No retry is issued.
    pub fn assess(&self, response: Option<(u16, &[u8])>) -> Value {
        self.preparation.assess(response)
    }

    /// Observe exact content at the same destination/index/id after restart.
    /// Missing, conflicting or unknown observations never grant replay authority.
    pub fn reconcile(&self, response: Option<(u16, &[u8])>) -> Result<Value, Error> {
        self.preparation.reconcile(response)
    }
}
