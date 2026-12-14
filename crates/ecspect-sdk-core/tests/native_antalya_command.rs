#![cfg(feature = "antalya")]
use antalya_rs::{AuthorizationContext, Outcome, RecoveryReceipt};
use ecspect_core::{
    analytics::observations::{PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    antalya::AppendAdmission,
    definition::{Definition, TableIdentity},
    rows::{FrameLimits, InsertCommand},
};
use std::sync::atomic::Ordering;
#[path = "native_observation_fixtures/query.rs"]
mod fixtures;
#[path = "native_observation_fixtures/antalya_server.rs"]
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
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &["pid"]).is_err());
    assert!(!fixtures::DNS.is_empty());
    let doc = RawDocument::parse(fixtures::PID)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    table
        .insert_commands(&batch, FrameLimits::default())?
        .pop()
        .ok_or("missing command".into())
}
fn admission(server: &server::Server, id: &str) -> AppendAdmission {
    AppendAdmission {
        endpoint: server.endpoint.clone(),
        query_id: id.into(),
        authorization: AuthorizationContext {
            receipt_id: "task-original-grant".into(),
            expected_principal: "fixture".into(),
        },
    }
}

#[tokio::test]
async fn preparation_retains_exact_frame_table_and_recovery_before_dispatch() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let identity = identity(&table)?;
    let frame = frame(&table)?;
    let original = frame.statement().to_owned();
    let prepared = table
        .prepare_append(&client, &identity, frame, admission(&server, "prepared-1"))
        .await?;
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| !r.contains("INSERT INTO"))
    );
    let intent = prepared.intent();
    assert_eq!(intent.table(), &identity);
    assert_eq!(intent.frame().statement(), original);
    assert_eq!(intent.frame().row_range(), 0..1);
    assert!(original.contains("9007199254740993.0"));
    assert_eq!(intent.authorization_receipt(), "task-original-grant");
    assert_eq!(intent.recovery().query_id(), "prepared-1");
    assert_eq!(intent.recovery().principal(), "fixture");
    assert!(intent.recovery().log_since().is_some());
    let (intent, command) = prepared.into_parts();
    assert_eq!(
        intent.recovery().marker(),
        command.recovery_receipt()?.marker()
    );
    drop(command);
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| !r.contains("INSERT INTO"))
    );
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn foreign_table_identity_configuration_and_frame_are_refused_before_io() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let foreign = Table::new("db.other")?;
    assert!(
        table
            .prepare_append(
                &client,
                &identity(&foreign)?,
                frame(&table)?,
                admission(&server, "foreign-identity")
            )
            .await
            .is_err()
    );
    assert!(
        table
            .prepare_append(
                &client,
                &identity(&table)?,
                frame(&foreign)?,
                admission(&server, "foreign-frame")
            )
            .await
            .is_err()
    );
    let iceberg = Table::iceberg_local("db.obs", "/tmp/owned-iceberg")?;
    assert!(
        table
            .prepare_append(
                &client,
                &identity(&iceberg)?,
                frame(&table)?,
                admission(&server, "foreign-configuration")
            )
            .await
            .is_err()
    );
    assert!(server.requests()?.is_empty());
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn empty_oversized_and_control_authority_are_refused_before_io() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    for value in [String::new(), "x".repeat(1025), "grant\nforged".into()] {
        let mut admission = admission(&server, "invalid-grant");
        admission.authorization.receipt_id = value;
        assert!(
            table
                .prepare_append(&client, &identity(&table)?, frame(&table)?, admission)
                .await
                .is_err()
        );
    }
    assert!(server.requests()?.is_empty());
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn original_command_is_sent_once_and_unknown_reconciles_without_another_insert() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let prepared = table
        .prepare_append(
            &client,
            &identity(&table)?,
            frame(&table)?,
            admission(&server, "unknown-1"),
        )
        .await?;
    let (intent, command) = prepared.into_parts();
    // Model restoration from the host's trusted durable journal, preserving the
    // original partition bound. This fixture does not qualify host durability.
    let receipt = intent.recovery();
    let restored = RecoveryReceipt::restore(
        server.endpoint.clone(),
        receipt.query_id().into(),
        receipt.marker().into(),
        receipt.principal().into(),
    )?;
    let restored = if let Some(since) = receipt.log_since() {
        restored.with_log_since(since)?
    } else {
        restored
    };
    assert_eq!(restored.log_since(), receipt.log_since());
    let mut execution = command.start()?;
    assert_eq!(execution.run().await?.outcome, Outcome::Unknown);
    assert_eq!(execution.run().await?.outcome, Outcome::Unknown);
    server.state.proof.store(1, Ordering::Release);
    assert_eq!(execution.reconcile().await?.outcome, Outcome::Succeeded);
    assert_eq!(execution.recovery_receipt()?.marker(), restored.marker());
    let requests = server.requests()?;
    let inserts: Vec<_> = requests
        .iter()
        .filter(|r| r.contains("INSERT INTO"))
        .collect();
    assert_eq!(inserts.len(), 1);
    assert!(inserts[0].contains(intent.frame().statement()));
    assert_eq!(inserts[0].matches("FORMAT JSONEachRow").count(), 1);
    server.finish()?;
    Ok(())
}

async fn check_synchronous_append(table: Table, iceberg: bool) -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    server.state.proof.store(1, Ordering::Release);
    let prepared = table
        .prepare_append(
            &client,
            &identity(&table)?,
            frame(&table)?,
            admission(&server, "sync-append"),
        )
        .await?;
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| !r.contains("INSERT INTO"))
    );
    let (intent, command) = prepared.into_parts();
    let mut execution = command.start()?;
    assert_eq!(execution.run().await?.outcome, Outcome::Succeeded);
    let requests = server.requests()?;
    let inserts: Vec<_> = requests
        .iter()
        .filter(|r| r.contains("INSERT INTO"))
        .collect();
    assert_eq!(inserts.len(), 1);
    assert!(inserts[0].contains(intent.frame().statement()));
    let target = inserts[0]
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .ok_or("request target")?;
    let query = target.split_once('?').ok_or("query settings")?.1;
    let settings: Vec<_> = query.split('&').collect();
    assert_eq!(
        settings
            .iter()
            .filter(|s| s.starts_with("async_insert="))
            .copied()
            .collect::<Vec<_>>(),
        vec!["async_insert=0"],
        "synchronous insertion must be query-local"
    );
    let write_setting: Vec<_> = settings
        .iter()
        .filter(|s| s.starts_with("allow_experimental_insert_into_iceberg="))
        .copied()
        .collect();
    assert_eq!(
        write_setting,
        if iceberg {
            vec!["allow_experimental_insert_into_iceberg=1"]
        } else {
            vec![]
        }
    );
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn merge_tree_append_explicitly_disables_async_buffering() -> Result {
    check_synchronous_append(Table::new("db.obs")?, false).await
}

#[tokio::test]
async fn iceberg_append_disables_async_buffering_and_retains_write_setting() -> Result {
    check_synchronous_append(Table::iceberg_local("db.obs", "/tmp/owned-iceberg")?, true).await
}
