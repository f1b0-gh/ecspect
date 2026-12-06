#![cfg(feature = "antalya")]
use antalya_rs::{AuthorizationContext, Outcome, RemoteTermination};
use ecspect_core::{
    analytics::observations::{PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    antalya::readback::{
        ReadbackAdmission,
        owner::{ReadbackExecution, ReadbackStep},
    },
    definition::{Definition, TableIdentity},
    rows::{FrameLimits, InsertCommand},
};
use std::sync::atomic::Ordering;
#[path = "native_observation_fixtures/query.rs"]
mod fixtures;
#[path = "native_observation_fixtures/read_owner_server.rs"]
mod server;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn identity(table: &Table) -> Result<TableIdentity> {
    Ok(table.check_definition(&[Definition {
        uuid: "12345678-1234-1234-1234-123456789abc",
        matches_expected: true,
        dependencies_database: &[],
        dependencies_table: &[],
    }])?)
}
fn frame(table: &Table) -> Result<InsertCommand> {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &["answer"]).is_err());
    assert!(!fixtures::PID.is_empty());
    let doc = RawDocument::parse(fixtures::DNS)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    table
        .insert_commands(&batch, FrameLimits::default())?
        .pop()
        .ok_or("missing command".into())
}
fn admission(server: &server::Server, id: &str) -> ReadbackAdmission {
    ReadbackAdmission {
        endpoint: server.endpoint.clone(),
        query_id: id.into(),
        authorization: AuthorizationContext {
            receipt_id: "task-original-grant".into(),
            expected_principal: "fixture".into(),
        },
    }
}

fn server(name: &str) -> Result<server::Server> {
    let manifest: serde_json::Value = serde_json::from_str(include_str!(
        "native_observation_fixtures/read_owner/manifest.json"
    ))?;
    let spec = manifest
        .as_array()
        .ok_or("fixture manifest")?
        .iter()
        .find(|v| v["name"] == name)
        .ok_or("fixture name")?;
    let bytes: &[u8] = match name {
        "good" => include_bytes!("native_observation_fixtures/read_owner/good.arrow"),
        "conflict" => include_bytes!("native_observation_fixtures/read_owner/conflict.arrow"),
        "missing" => include_bytes!("native_observation_fixtures/read_owner/missing.arrow"),
        "schema" => include_bytes!("native_observation_fixtures/read_owner/schema.arrow"),
        "duplicates" => include_bytes!("native_observation_fixtures/read_owner/duplicates.arrow"),
        _ => return Err("unknown fixture".into()),
    };
    Ok(server::Server::new(
        bytes.to_vec(),
        usize::try_from(spec["first_batch_end"].as_u64().ok_or("split")?)?,
        spec["rows"].as_u64().ok_or("rows")?,
    )?)
}
async fn owner(server: &server::Server) -> Result<ReadbackExecution> {
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let operation = table
        .prepare_readback(
            &client,
            &identity(&table)?,
            &frame(&table)?,
            admission(server, "read-owner-original"),
        )
        .await?;
    let marker = operation.recovery().marker().to_owned();
    let bound = operation.recovery().log_since();
    let execution = operation.start()?;
    assert_eq!(execution.recovery().marker(), marker);
    assert_eq!(execution.recovery().log_since(), bound);
    assert_eq!(execution.table(), &identity(&table)?);
    assert_eq!(execution.authorization_receipt(), "task-original-grant");
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| r.contains("currentUser() AS principal"))
    );
    Ok(execution)
}
fn one_read(server: &server::Server) -> Result {
    let requests = server.requests()?;
    assert_eq!(
        requests
            .iter()
            .filter(|r| r.contains("AS representative_row"))
            .count(),
        1
    );
    assert!(!requests.iter().any(|r| r.contains("INSERT INTO")));
    Ok(())
}

#[tokio::test]
async fn exact_read_finishes_only_after_all_batches_and_original_terminal_proof() -> Result {
    let server = server("good")?;
    let mut execution = owner(&server).await?;
    for _ in 0..2 {
        assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
        assert_eq!(execution.transport_outcome(), Outcome::Running);
    }
    assert!(
        !server
            .requests()?
            .iter()
            .any(|r| r.contains("system.query_log"))
    );
    let ReadbackStep::Complete(report) = execution.advance().await? else {
        return Err("missing completion".into());
    };
    assert_eq!(report.expected_rows(), 2);
    assert_eq!(report.physical_copies(), 2);
    assert_eq!(report.excess_copies(), 0);
    assert_eq!(report.row_range(), 0..2);
    assert_eq!(execution.transport_outcome(), Outcome::Succeeded);
    assert!(execution.advance().await.is_err());
    one_read(&server)?;
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn identical_physical_duplicates_are_reported_not_discarded() -> Result {
    let server = server("duplicates")?;
    let mut execution = owner(&server).await?;
    for _ in 0..2 {
        assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
    }
    let ReadbackStep::Complete(report) = execution.advance().await? else {
        return Err("missing completion".into());
    };
    assert_eq!(report.physical_copies(), 4);
    assert_eq!(report.excess_copies(), 2);
    one_read(&server)?;
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn missing_content_stays_failed_after_remote_success_and_reconciliation() -> Result {
    let server = server("missing")?;
    let mut execution = owner(&server).await?;
    assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
    assert!(execution.advance().await.is_err());
    assert_eq!(execution.transport_outcome(), Outcome::Succeeded);
    assert_eq!(
        execution.confirm_termination().await?,
        RemoteTermination::Succeeded
    );
    assert!(execution.advance().await.is_err());
    one_read(&server)?;
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn conflict_and_bad_schema_permanently_refuse_content_without_resend() -> Result {
    for name in ["conflict", "schema"] {
        let server = server(name)?;
        let mut execution = owner(&server).await?;
        if name == "conflict" {
            assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
        }
        assert!(execution.advance().await.is_err());
        assert_eq!(
            execution.confirm_termination().await?,
            RemoteTermination::Succeeded
        );
        assert!(execution.advance().await.is_err());
        one_read(&server)?;
        server.finish()?;
    }
    Ok(())
}

#[tokio::test]
async fn matching_content_cannot_override_failed_or_mismatched_terminal_proof() -> Result {
    for failed in [false, true] {
        let server = server("good")?;
        if failed {
            server.state.proof.store(2, Ordering::Release);
        } else {
            server.state.rows.store(3, Ordering::Release);
        }
        let mut execution = owner(&server).await?;
        for _ in 0..2 {
            assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
        }
        assert!(execution.advance().await.is_err());
        assert_ne!(execution.transport_outcome(), Outcome::Succeeded);
        server.state.proof.store(1, Ordering::Release);
        server.state.rows.store(2, Ordering::Release);
        assert_eq!(
            execution.confirm_termination().await?,
            RemoteTermination::Succeeded
        );
        assert!(execution.advance().await.is_err());
        one_read(&server)?;
        server.finish()?;
    }
    Ok(())
}

#[tokio::test]
async fn cancelled_data_poll_retains_original_execution_and_partial_verification() -> Result {
    let server = server("good")?;
    server.state.block_data.store(true, Ordering::Release);
    let mut execution = owner(&server).await?;
    assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
    let marker = execution.recovery().marker().to_owned();
    {
        use std::{future::Future, task::Poll};
        let mut pending = Box::pin(execution.advance());
        std::future::poll_fn(|cx| match pending.as_mut().poll(cx) {
            Poll::Pending => Poll::Ready(Ok::<(), Box<dyn std::error::Error>>(())),
            Poll::Ready(_) => Poll::Ready(Err("blocked data poll unexpectedly completed".into())),
        })
        .await?;
        // Drop only the borrowed polling future; retain its original owner.
    }
    assert_eq!(execution.transport_outcome(), Outcome::Running);
    server.state.block_data.store(false, Ordering::Release);
    assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
    let ReadbackStep::Complete(report) = execution.advance().await? else {
        return Err("missing resumed completion".into());
    };
    assert_eq!(report.physical_copies(), 2);
    assert_eq!(execution.recovery().marker(), marker);
    one_read(&server)?;
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn cancelled_terminal_poll_retains_all_checked_content_without_another_read() -> Result {
    let server = server("good")?;
    let mut execution = owner(&server).await?;
    for _ in 0..2 {
        assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
    }
    server.state.block_proof.store(true, Ordering::Release);
    {
        let mut pending = Box::pin(execution.advance());
        let proof_started = async {
            while !server.state.proof_started.load(Ordering::Acquire) {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        };
        tokio::select! {
            _ = &mut pending => return Err("unconfirmed read completed".into()),
            observed = tokio::time::timeout(std::time::Duration::from_secs(2), proof_started) => { observed?; }
        }
        // Cancellation occurs only after the fixture observes the proof query.
    }
    assert!(server.state.proof_started.load(Ordering::Acquire));
    assert_eq!(execution.transport_outcome(), Outcome::Running);
    server.state.block_proof.store(false, Ordering::Release);
    let ReadbackStep::Complete(report) = execution.advance().await? else {
        return Err("missing resumed completion".into());
    };
    assert_eq!(report.physical_copies(), 2);
    one_read(&server)?;
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn explicit_cancel_invalidates_content_even_if_remote_query_later_succeeded() -> Result {
    let server = server("good")?;
    let mut execution = owner(&server).await?;
    assert!(matches!(execution.advance().await?, ReadbackStep::Batch));
    server.state.proof.store(3, Ordering::Release);
    let _ = execution.cancel().await;
    server.state.proof.store(1, Ordering::Release);
    assert_eq!(
        execution.confirm_termination().await?,
        RemoteTermination::Succeeded
    );
    assert!(execution.advance().await.is_err());
    assert!(server.requests()?.iter().any(|r| r.contains("KILL QUERY")));
    one_read(&server)?;
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn absent_arrow_data_never_finishes_despite_remote_success() -> Result {
    let server = server::Server::new(Vec::new(), 0, 0)?;
    let mut execution = owner(&server).await?;
    assert!(execution.advance().await.is_err());
    assert_eq!(
        execution.confirm_termination().await?,
        RemoteTermination::Succeeded
    );
    assert!(execution.advance().await.is_err());
    one_read(&server)?;
    server.finish()?;
    Ok(())
}
