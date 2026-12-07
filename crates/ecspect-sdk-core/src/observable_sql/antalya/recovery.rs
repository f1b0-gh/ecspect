//! Compact original-attempt metadata for the existing host/LO journal.
//! Receipt bytes are not authority. Protect their storage, retain the admitted
//! frame and source plan, check expected scope, then reconcile the original
//! attempt. This module cannot create a command or authorize another append.
use super::super::{
    definition::{TableIdentity, uuid},
    rows::InsertCommand,
};
use super::AppendIntent;
use antalya_rs::{AuthorizationContext, Endpoint, RecoveryReceipt};
use ecspect_core::raw_document::{Kind, Limits, RawDocument, RawNode};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{error::Error, fmt, ops::Range};

const FORMAT: &str = "ecspect-native-append-receipt-v1";
// Match the existing consumer's compact publication-argument envelope. Host
// task/origin wrapping may impose a stricter bound and must be checked there.
const MAX_BYTES: usize = 2048;
const FIELDS: [&str; 13] = [
    "format",
    "table",
    "table_uuid",
    "configuration_sha256",
    "frame_sha256",
    "row_start",
    "row_end",
    "endpoint",
    "query_id",
    "marker",
    "principal",
    "authorization_receipt",
    "log_since",
];

#[derive(Debug)]
#[non_exhaustive]
pub enum ReceiptError {
    Limit,
    Shape(&'static str),
    Mismatch(&'static str),
    Document(ecspect_core::Error),
    Encoding(serde_json::Error),
    Client(antalya_rs::Error),
}
impl fmt::Display for ReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Limit => f.write_str("append receipt exceeds the 2048-byte journal bound"),
            Self::Shape(reason) => write!(f, "invalid append receipt: {reason}"),
            Self::Mismatch(reason) => write!(f, "append receipt differs from expected {reason}"),
            Self::Document(e) => write!(f, "append receipt document: {e}"),
            Self::Encoding(e) => write!(f, "append receipt encoding: {e}"),
            Self::Client(e) => write!(f, "append recovery identity: {e}"),
        }
    }
}
impl Error for ReceiptError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Document(e) => Some(e),
            Self::Encoding(e) => Some(e),
            Self::Client(e) => Some(e),
            _ => None,
        }
    }
}

fn hash(domain: &[u8], bytes: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(domain);
    hash.update(bytes);
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn frame_hash(frame: &InsertCommand) -> String {
    hash(
        b"ecspect-native-append/frame/v1\0",
        frame.statement().as_bytes(),
    )
}
fn configuration_hash(table: &TableIdentity) -> String {
    hash(
        b"ecspect-native-append/configuration/v1\0",
        table.configuration().as_bytes(),
    )
}
fn string<'a>(root: RawNode<'a>, name: &'static str) -> Result<&'a str, ReceiptError> {
    root.get(name)
        .and_then(RawNode::string)
        .ok_or(ReceiptError::Shape(name))
}
fn integer(root: RawNode<'_>, name: &'static str) -> Result<u64, ReceiptError> {
    root.get(name)
        .and_then(RawNode::number_token)
        .and_then(|s| s.parse().ok())
        .ok_or(ReceiptError::Shape(name))
}
fn label(value: &str, maximum: usize) -> bool {
    !value.trim().is_empty() && value.len() <= maximum && !value.chars().any(char::is_control)
}
fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Content identities and original transport receipt, without a log payload copy.
/// Successful parsing proves only shape. The journal's integrity and provenance
/// remain host obligations; call check_expected before observing the attempt.
pub struct AppendReceipt {
    table: String,
    table_uuid: String,
    configuration_sha256: String,
    frame_sha256: String,
    rows: Range<u64>,
    authorization_receipt: String,
    recovery: RecoveryReceipt,
}
impl AppendIntent {
    /// Capture every original recovery field before transferring the command.
    ///
    /// # Errors
    /// Refuses metadata exceeding the compact journal envelope, including JSON
    /// escaping. No SQL is sent. Failure requires dropping the preparation or
    /// choosing supported metadata, never sending without a retained receipt.
    pub fn receipt(&self) -> Result<AppendReceipt, ReceiptError> {
        let rows = self.frame.row_range();
        let receipt = AppendReceipt {
            table: self.table.table().into(),
            table_uuid: self.table.uuid().into(),
            configuration_sha256: configuration_hash(&self.table),
            frame_sha256: frame_hash(&self.frame),
            rows: u64::try_from(rows.start).map_err(|_| ReceiptError::Shape("row_start"))?
                ..u64::try_from(rows.end).map_err(|_| ReceiptError::Shape("row_end"))?,
            authorization_receipt: self.authorization_receipt.clone(),
            recovery: self.recovery.clone(),
        };
        receipt.encode()?;
        Ok(receipt)
    }
}
impl AppendReceipt {
    /// Stable content key for a separately retained exact frame, not a grant.
    pub fn frame_fingerprint(&self) -> &str {
        &self.frame_sha256
    }
    pub fn recovery(&self) -> &RecoveryReceipt {
        &self.recovery
    }
    /// # Errors
    /// Refuses an encoded receipt above 2048 bytes; it never serializes the frame.
    pub fn encode(&self) -> Result<Vec<u8>, ReceiptError> {
        let bytes = serde_json::to_vec(&json!({
            "format": FORMAT, "table": self.table, "table_uuid": self.table_uuid,
            "configuration_sha256": self.configuration_sha256, "frame_sha256": self.frame_sha256,
            "row_start": self.rows.start, "row_end": self.rows.end,
            "authorization_receipt": self.authorization_receipt,
            "endpoint": self.recovery.endpoint(), "query_id": self.recovery.query_id(),
            "marker": self.recovery.marker(), "principal": self.recovery.principal(),
            "log_since": self.recovery.log_since(),
        }))
        .map_err(ReceiptError::Encoding)?;
        if bytes.len() > MAX_BYTES {
            return Err(ReceiptError::Limit);
        }
        Ok(bytes)
    }
    /// Decode only a trusted host journal entry; this does not verify its custody.
    /// No old-version fallback, omitted partition bound or fresh query ID is added.
    ///
    /// # Errors
    /// Refuses oversized/deep JSON, duplicate, missing or unknown keys, wrong
    /// types/version, invalid identifiers/hashes or out-of-range row/partition bounds.
    pub fn restore(bytes: &[u8]) -> Result<Self, ReceiptError> {
        if bytes.len() > MAX_BYTES {
            return Err(ReceiptError::Limit);
        }
        let document = RawDocument::parse_with_limits(
            bytes,
            Limits {
                max_bytes: MAX_BYTES,
                max_nodes: 32,
                max_depth: 2,
            },
        )
        .map_err(ReceiptError::Document)?;
        let root = document.root();
        let fields = root
            .members()
            .ok_or(ReceiptError::Shape("object required"))?;
        let mut count = 0;
        for (name, _) in fields {
            if !FIELDS.contains(&name) {
                return Err(ReceiptError::Shape("field population"));
            }
            count += 1;
        }
        if count != FIELDS.len() {
            return Err(ReceiptError::Shape("field population"));
        }
        if string(root, "format")? != FORMAT {
            return Err(ReceiptError::Shape("format"));
        }
        let table = string(root, "table")?;
        let table_uuid = string(root, "table_uuid")?;
        let configuration_sha256 = string(root, "configuration_sha256")?;
        let frame_sha256 = string(root, "frame_sha256")?;
        let authorization_receipt = string(root, "authorization_receipt")?;
        if !label(table, 263)
            || !uuid(table_uuid)
            || !digest(configuration_sha256)
            || !digest(frame_sha256)
            || !label(authorization_receipt, 1024)
        {
            return Err(ReceiptError::Shape("table, content identity or approval"));
        }
        let start = integer(root, "row_start")?;
        let end = integer(root, "row_end")?;
        if start >= end || end > 10_000 || end - start > 500 {
            return Err(ReceiptError::Shape("frame row range"));
        }
        let mut recovery = RecoveryReceipt::restore(
            Endpoint::parse(string(root, "endpoint")?).map_err(ReceiptError::Client)?,
            string(root, "query_id")?.into(),
            string(root, "marker")?.into(),
            string(root, "principal")?.into(),
        )
        .map_err(ReceiptError::Client)?;
        if root.get("log_since").is_none_or(|n| n.kind() != Kind::Null) {
            recovery = recovery
                .with_log_since(integer(root, "log_since")?)
                .map_err(ReceiptError::Client)?;
        }
        let result = Self {
            table: table.into(),
            table_uuid: table_uuid.into(),
            configuration_sha256: configuration_sha256.into(),
            frame_sha256: frame_sha256.into(),
            rows: start..end,
            authorization_receipt: authorization_receipt.into(),
            recovery,
        };
        // Canonical endpoint normalization must still fit the same envelope.
        result.encode()?;
        Ok(result)
    }
    /// Bind a decoded receipt to current trusted expectations before reconciliation.
    /// The caller obtains the table token from complete terminal metadata checks,
    /// retains the frame/source plan and revalidates current host authority. This
    /// comparison neither locks DDL nor grants permission to observe or write.
    ///
    /// # Errors
    /// Refuses a replacement/foreign table, altered supported configuration,
    /// different exact frame/range, endpoint, principal or host approval reference.
    pub fn check_expected(
        &self,
        table: &TableIdentity,
        frame: &InsertCommand,
        endpoint: &Endpoint,
        authorization: &AuthorizationContext,
    ) -> Result<(), ReceiptError> {
        if self.table != table.table()
            || self.table_uuid != table.uuid()
            || self.configuration_sha256 != configuration_hash(table)
        {
            return Err(ReceiptError::Mismatch("table identity/configuration"));
        }
        let rows = frame.row_range();
        if self.frame_sha256 != frame_hash(frame)
            || u64::try_from(rows.start).ok() != Some(self.rows.start)
            || u64::try_from(rows.end).ok() != Some(self.rows.end)
        {
            return Err(ReceiptError::Mismatch("exact frame/range"));
        }
        let expected = RecoveryReceipt::restore(
            endpoint.clone(),
            self.recovery.query_id().into(),
            self.recovery.marker().into(),
            authorization.expected_principal.clone(),
        )
        .map_err(ReceiptError::Client)?;
        if self.recovery.endpoint() != expected.endpoint()
            || self.recovery.principal() != authorization.expected_principal
            || self.authorization_receipt != authorization.receipt_id
        {
            return Err(ReceiptError::Mismatch("endpoint/principal/approval"));
        }
        Ok(())
    }
}
