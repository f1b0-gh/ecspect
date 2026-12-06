//! Authorized native physical reads, prepared without dispatch. The host owns
//! journal protection, current authority and original command/read termination.
use super::super::{
    Table,
    definition::TableIdentity,
    readback::{ReadbackError, ReadbackPlan},
    rows::InsertCommand,
};
use antalya_rs::{
    AntalyaClient, AuthorizationContext, AuthorizedRequest, Endpoint, Format, PreparedExecution,
    Query, RecoveryReceipt,
};
use std::{error::Error, fmt};

/// Host-approved read metadata. This carries no credential or grant issuance.
pub struct ReadbackAdmission {
    pub endpoint: Endpoint,
    pub query_id: String,
    pub authorization: AuthorizationContext,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum ReadPreparationError {
    Identity,
    Authority,
    Plan(ReadbackError),
    Client(antalya_rs::Error),
}
impl fmt::Display for ReadPreparationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Identity => f.write_str("readback table identity or configuration differs"),
            Self::Authority => f.write_str("invalid readback authorization metadata"),
            Self::Plan(e) => write!(f, "readback plan: {e}"),
            Self::Client(e) => write!(f, "readback client: {e}"),
        }
    }
}
impl Error for ReadPreparationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Plan(e) => Some(e),
            Self::Client(e) => Some(e),
            _ => None,
        }
    }
}
impl From<antalya_rs::Error> for ReadPreparationError {
    fn from(error: antalya_rs::Error) -> Self {
        Self::Client(error)
    }
}

/// Owns one prepared client slot and the exact expected content plan. Preparation
/// is not evidence of successful publication. Retain the original append intent,
/// table identity, this read receipt (including log_since) and approval metadata
/// in protected host custody before dispatch. Do not persist only the query ID.
#[must_use]
pub struct PreparedReadback {
    table: TableIdentity,
    plan: ReadbackPlan,
    recovery: RecoveryReceipt,
    authorization_receipt: String,
    execution: PreparedExecution,
}
impl PreparedReadback {
    pub fn table(&self) -> &TableIdentity {
        &self.table
    }
    pub fn plan(&self) -> &ReadbackPlan {
        &self.plan
    }
    pub fn recovery(&self) -> &RecoveryReceipt {
        &self.recovery
    }
    pub fn authorization_receipt(&self) -> &str {
        &self.authorization_receipt
    }
    /// Transfer to the host owner after journaling and rechecking current authority
    /// and table identity. This transfer sends no query. Keep the original client
    /// execution for terminal confirmation or reconciliation; an unknown result
    /// never authorizes another append. Feed every batch into the plan's checker
    /// and discard it on any data/terminal error. Content alone proves no write.
    pub fn into_parts(self) -> (ReadbackPlan, PreparedExecution) {
        (self.plan, self.execution)
    }
}

impl Table {
    /// Prepare the exact scoped Arrow query derived from this admitted frame.
    /// The client verifies the expected principal; no data SELECT is dispatched.
    /// The supplied identity must come from complete terminal metadata preflight.
    /// Matching it locally neither locks the table nor proves its current state.
    ///
    /// # Errors
    /// Foreign identity/configuration/frame and malformed grant metadata fail
    /// before client I/O. Client endpoint, principal and resource failures propagate.
    pub async fn prepare_readback(
        &self,
        client: &AntalyaClient,
        identity: &TableIdentity,
        frame: &InsertCommand,
        admission: ReadbackAdmission,
    ) -> Result<PreparedReadback, ReadPreparationError> {
        if !identity.belongs_to(self) {
            return Err(ReadPreparationError::Identity);
        }
        let approval = &admission.authorization.receipt_id;
        if approval.len() > 1024
            || approval.trim().is_empty()
            || approval.chars().any(char::is_control)
        {
            return Err(ReadPreparationError::Authority);
        }
        let authorization_receipt = approval.clone();
        let plan = self
            .readback_plan(frame)
            .map_err(ReadPreparationError::Plan)?;
        let mut query =
            Query::new(plan.statement().sql(), admission.query_id)?.database(&self.database)?;
        for (name, value) in plan.statement().parameters() {
            query = query.parameter(name, value.as_str())?;
        }
        let request = AuthorizedRequest::new(
            query,
            admission.endpoint,
            Format::ArrowStream,
            admission.authorization,
        )?;
        let execution = client.prepare_authorized_arrow(request).await?;
        let recovery = execution.recovery_receipt()?;
        Ok(PreparedReadback {
            table: identity.clone(),
            plan,
            recovery,
            authorization_receipt,
            execution,
        })
    }
}

pub mod owner;
