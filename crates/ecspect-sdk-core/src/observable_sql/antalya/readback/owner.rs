//! Persistent original execution plus exact content verification. Cancelling a
//! borrowed poll does not drop this owner or restart its comparison state.
use super::super::super::{
    definition::TableIdentity,
    readback::{ReadbackAccumulator, ReadbackError, ReadbackReport},
};
use super::PreparedReadback;
use antalya_rs::{Execution, Outcome, RecoveryReceipt, RemoteTermination};
use std::{error::Error, fmt};

#[derive(Debug)]
#[non_exhaustive]
pub enum ReadExecutionError {
    Closed,
    Unconfirmed,
    Content(ReadbackError),
    Client(antalya_rs::Error),
}
impl fmt::Display for ReadExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => f.write_str("readback content verification is closed"),
            Self::Unconfirmed => f.write_str("original read termination is not confirmed"),
            Self::Content(e) => write!(f, "readback content: {e}"),
            Self::Client(e) => write!(f, "readback transport: {e}"),
        }
    }
}
impl Error for ReadExecutionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Content(e) => Some(e),
            Self::Client(e) => Some(e),
            _ => None,
        }
    }
}
impl From<antalya_rs::Error> for ReadExecutionError {
    fn from(error: antalya_rs::Error) -> Self {
        Self::Client(error)
    }
}

/// A provisional checked batch or a complete, terminally confirmed read.
/// Neither variant proves that the original append succeeded or authorizes retry.
#[must_use]
pub enum ReadbackStep {
    Batch,
    Complete(ReadbackReport),
}

/// The host retains this owner across cancellation of borrowed polling futures.
/// Keep the original append/read identities in protected custody before start;
/// recheck current authority and destination identity/concurrency protection.
/// Dropping this owner is not proof of remote cancellation or successful delivery.
#[must_use]
pub struct ReadbackExecution {
    table: TableIdentity,
    recovery: RecoveryReceipt,
    authorization_receipt: String,
    execution: Execution,
    checker: Option<ReadbackAccumulator<'static>>,
}
impl PreparedReadback {
    /// Transfer preparation into one persistent reader. Sends no data SELECT.
    /// The host must already have journaled identities and rechecked authority.
    /// # Errors
    /// Propagates the client's original deadline and cursor preparation refusal.
    pub fn start(self) -> Result<ReadbackExecution, ReadExecutionError> {
        let execution = self.execution.start()?;
        Ok(ReadbackExecution {
            table: self.table,
            recovery: self.recovery,
            authorization_receipt: self.authorization_receipt,
            execution,
            checker: Some(self.plan.into_accumulator()),
        })
    }
}
impl ReadbackExecution {
    pub fn table(&self) -> &TableIdentity {
        &self.table
    }
    pub fn recovery(&self) -> &RecoveryReceipt {
        &self.recovery
    }
    pub fn authorization_receipt(&self) -> &str {
        &self.authorization_receipt
    }
    /// Transport status alone says nothing about exact expected content. It can
    /// be Succeeded while the content checker has refused missing/conflicting rows.
    pub fn transport_outcome(&self) -> Outcome {
        self.execution.outcome()
    }

    /// Borrow this owner for one incremental step. Cancellation while awaiting
    /// the client preserves its cursor and all previously checked content. There
    /// is no await between receiving a batch and validating/releasing its buffers.
    /// Complete is returned once, only after original client termination succeeds.
    /// # Errors
    /// Any client/content failure permanently closes verification. Retain the
    /// owner for cancellation/remote reconciliation; no failure issues another read.
    pub async fn advance(&mut self) -> Result<ReadbackStep, ReadExecutionError> {
        if self.checker.is_none() {
            return Err(ReadExecutionError::Closed);
        }
        let batch = match self.execution.next_batch().await {
            Ok(batch) => batch,
            Err(error) => {
                self.checker = None;
                return Err(ReadExecutionError::Client(error));
            }
        };
        if let Some(batch) = batch {
            let result = self
                .checker
                .as_mut()
                .ok_or(ReadExecutionError::Closed)?
                .push_arrow(&batch);
            drop(batch);
            if let Err(error) = result {
                self.checker = None;
                return Err(ReadExecutionError::Content(error));
            }
            return Ok(ReadbackStep::Batch);
        }
        if self.execution.outcome() != Outcome::Succeeded {
            self.checker = None;
            return Err(ReadExecutionError::Unconfirmed);
        }
        let checker = self.checker.take().ok_or(ReadExecutionError::Closed)?;
        let report = checker.finish().map_err(ReadExecutionError::Content)?;
        Ok(ReadbackStep::Complete(report))
    }

    /// Invalidate pending content before awaiting cancellation of the original
    /// query. Cancelling this future cannot reopen content verification.
    /// # Errors
    /// Propagates cancellation/confirmation failures; retain original recovery
    /// identity for later observation. No returned outcome is a content report.
    pub async fn cancel(&mut self) -> Result<Outcome, ReadExecutionError> {
        self.checker = None;
        self.execution
            .cancel()
            .await
            .map_err(ReadExecutionError::Client)
    }

    /// Observe the original query without reissuing it or changing content state.
    /// A positive remote result cannot repair partial, missing or malformed data.
    /// # Errors
    /// Propagates unavailable, ambiguous or invalid original terminal evidence.
    pub async fn confirm_termination(&mut self) -> Result<RemoteTermination, ReadExecutionError> {
        self.execution
            .confirm_termination()
            .await
            .map_err(ReadExecutionError::Client)
    }
}
