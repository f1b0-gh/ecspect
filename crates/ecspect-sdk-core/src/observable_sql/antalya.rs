//! Prepare native append commands through the published Antalya client.
//!
//! The host owns grants, durable journaling, admission deadlines and retries.
//! Retain the original intent before dispatch and revalidate authority. Unknown
//! outcomes retain the original CommandExecution for reconciliation, never a new
//! append. Terminal command success still requires exact publication readback.
use super::{Table, definition::TableIdentity, rows::InsertCommand};
use antalya_rs::{
    AntalyaClient, AuthorizationContext, AuthorizedRequest, Endpoint, Format, PreparedCommand,
    Query, RecoveryReceipt,
};
use std::{error::Error, fmt};

/// Metadata supplied by the host after approving this exact operation. These
/// strings are not credentials or proof of permission; the SDK issues no grants.
pub struct AppendAdmission {
    pub endpoint: Endpoint,
    pub query_id: String,
    pub authorization: AuthorizationContext,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum AppendError {
    Identity,
    Frame,
    Authority,
    Client(antalya_rs::Error),
}
impl fmt::Display for AppendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Identity => f.write_str("append table identity or configuration differs"),
            Self::Frame => f.write_str("append frame belongs to another table"),
            Self::Authority => f.write_str("invalid append authorization metadata"),
            Self::Client(e) => write!(f, "append client: {e}"),
        }
    }
}
impl Error for AppendError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Client(e) => Some(e),
            _ => None,
        }
    }
}
impl From<antalya_rs::Error> for AppendError {
    fn from(error: antalya_rs::Error) -> Self {
        Self::Client(error)
    }
}

/// Immutable original expected write and recovery identity. The host must retain
/// the frame (or an immutable reference to its exact bytes), row range, table
/// UUID/configuration and authorization receipt together with every recovery field,
/// including log_since. Protect that journal and retain the source preparation
/// plan/admission receipts. RecoveryReceipt alone does not identify expected rows.
/// This is an intent, not evidence of durable retention or successful publication.
pub struct AppendIntent {
    table: TableIdentity,
    frame: InsertCommand,
    recovery: RecoveryReceipt,
    authorization_receipt: String,
}
impl AppendIntent {
    pub fn table(&self) -> &TableIdentity {
        &self.table
    }
    pub fn frame(&self) -> &InsertCommand {
        &self.frame
    }
    pub fn recovery(&self) -> &RecoveryReceipt {
        &self.recovery
    }
    pub fn authorization_receipt(&self) -> &str {
        &self.authorization_receipt
    }
}

/// Preparation holds one client admission slot, without dispatching an INSERT.
/// Frame the complete batch first, then prepare/journal/send one command at a
/// time: preparing all frames at once can deadlock a capacity-one client.
#[must_use]
pub struct PreparedAppend {
    intent: AppendIntent,
    command: PreparedCommand,
}
impl PreparedAppend {
    pub fn intent(&self) -> &AppendIntent {
        &self.intent
    }
    /// Transfer to the existing host/LO publication owner after durable retention.
    /// Neither this transfer nor PreparedCommand::start sends the command. The
    /// host must recheck expiry/revocation, destination UUID/configuration and its
    /// concurrency/retention protections before dispatch. Prefer the client's
    /// ready transport with receiver deadline admission when required by the host.
    pub fn into_parts(self) -> (AppendIntent, PreparedCommand) {
        (self.intent, self.command)
    }
}

impl Table {
    /// Prepare exactly one bounded, already validated native frame. Performs the
    /// client's principal/control checks but sends no INSERT. The supplied table
    /// identity must come from complete, terminally confirmed metadata preflight;
    /// a matching local token does not prove current server state or lock DDL.
    ///
    /// # Errors
    /// Refuses foreign identity/configuration/frame or malformed host metadata
    /// before client I/O. Propagates client admission, principal and timeout errors.
    pub async fn prepare_append(
        &self,
        client: &AntalyaClient,
        identity: &TableIdentity,
        frame: InsertCommand,
        admission: AppendAdmission,
    ) -> Result<PreparedAppend, AppendError> {
        if !identity.belongs_to(self) {
            return Err(AppendError::Identity);
        }
        let header = format!("INSERT INTO {} FORMAT JSONEachRow\n", self.sql());
        if !frame.statement().starts_with(&header) {
            return Err(AppendError::Frame);
        }
        let authorization_receipt = &admission.authorization.receipt_id;
        if authorization_receipt.len() > 1024
            || authorization_receipt.trim().is_empty()
            || authorization_receipt.chars().any(char::is_control)
        {
            return Err(AppendError::Authority);
        }
        let authorization_receipt = authorization_receipt.clone();
        // Preserve the synchronous contract regardless of the server profile.
        // Terminal command success still requires exact publication readback.
        let mut query = Query::new(frame.statement(), admission.query_id)?
            .database(&self.database)?
            .setting("async_insert", "0")?;
        if self.requires_iceberg_write_setting() {
            query = query.setting("allow_experimental_insert_into_iceberg", "1")?;
        }
        let request = AuthorizedRequest::new(
            query,
            admission.endpoint,
            Format::Json,
            admission.authorization,
        )?;
        let command = client.prepare_authorized_command(request).await?;
        let recovery = command.recovery_receipt()?;
        Ok(PreparedAppend {
            intent: AppendIntent {
                table: identity.clone(),
                frame,
                recovery,
                authorization_receipt,
            },
            command,
        })
    }
}

pub mod recovery;

pub mod readback;
