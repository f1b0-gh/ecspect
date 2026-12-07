//! Explicit real-service qualification; run only inside the disposable fixture.
#![cfg(feature = "antalya")]
use antalya_rs::{
    AntalyaClient, AuthorizationContext, BudgetedBatch, Config, Credentials, Endpoint, Outcome,
    Query,
};
use arrow_array::{RecordBatch, UInt64Array};
use ecspect_core::{
    analytics::observations::{PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Statement, Table,
    antalya::{
        AppendAdmission,
        readback::{ReadbackAdmission, owner::ReadbackStep},
        recovery::AppendReceipt,
    },
    definition::TableIdentity,
};
use std::time::Duration;
#[path = "native_observation_fixtures/query.rs"]
mod fixtures;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn authority() -> AuthorizationContext {
    AuthorizationContext {
        receipt_id: "sdk-live-observations".into(),
        expected_principal: "fixture".into(),
    }
}

async fn command(client: &AntalyaClient, sql: &str, id: &str) -> Result {
    let report = client.execute_command(Query::new(sql, id)?).await?;
    assert_eq!(report.outcome, Outcome::Succeeded);
    Ok(())
}

async fn batches(client: &AntalyaClient, query: Query) -> Result<Vec<BudgetedBatch>> {
    let mut execution = client.fetch_arrow(query).await?;
    let mut result = Vec::new();
    let mut bytes = 0_usize;
    while let Some(batch) = execution.next_batch().await? {
        bytes = bytes
            .checked_add(batch.get_array_memory_size())
            .ok_or("size overflow")?;
        if result.len() >= 64 || bytes > 1_048_576 {
            execution.cancel().await?;
            return Err("bounded live metadata exceeded".into());
        }
        result.push(batch);
    }
    assert_eq!(execution.outcome(), Outcome::Succeeded);
    Ok(result)
}

async fn metadata(
    client: &AntalyaClient,
    statement: Statement,
    id: &str,
) -> Result<Vec<BudgetedBatch>> {
    let mut query = Query::new(statement.sql(), id)?
        .setting("output_format_arrow_string_as_string", "1")?
        .setting("output_format_arrow_low_cardinality_as_dictionary", "0")?;
    for (name, value) in statement.parameters() {
        query = query.parameter(name, value.as_str())?;
    }
    batches(client, query).await
}

async fn identity(client: &AntalyaClient, table: &Table, tag: &str) -> Result<TableIdentity> {
    let columns = metadata(client, table.columns_statement(), &format!("{tag}-columns")).await?;
    let properties = metadata(
        client,
        table.properties_statement(),
        &format!("{tag}-properties"),
    )
    .await?;
    let definitions = metadata(
        client,
        table.definition_statement(),
        &format!("{tag}-definition"),
    )
    .await?;
    // The SDK takes RecordBatch slices. Clone only Arrow handles and retain all
    // BudgetedBatch owners through validation so their byte leases stay charged.
    let view = |batches: &[BudgetedBatch]| -> Vec<RecordBatch> {
        batches.iter().map(|batch| (**batch).clone()).collect()
    };
    Ok(table.check_arrow_metadata(&view(&columns), &view(&properties), &view(&definitions))?)
}

async fn count(client: &AntalyaClient, table: &Table, id: &str) -> Result<u64> {
    let data = batches(
        client,
        Query::new(format!("SELECT count() AS n FROM {}", table.sql()), id)?,
    )
    .await?;
    let [batch] = data.as_slice() else {
        return Err("one count batch required".into());
    };
    assert_eq!(batch.num_rows(), 1);
    assert_eq!(batch.num_columns(), 1);
    let values = batch
        .column(0)
        .as_any()
        .downcast_ref::<UInt64Array>()
        .ok_or("UInt64 count required")?;
    use arrow_array::Array;
    assert!(!values.is_null(0));
    Ok(values.value(0))
}

#[tokio::test]
#[ignore = "requires the pinned disposable Antalya bearer fixture and ECSPECT_TEST_RUN"]
async fn real_metadata_append_and_readback_preserve_exact_native_occurrences() -> Result {
    // No fallback endpoint or credentials: this test cannot target production by default.
    let endpoint = Endpoint::parse(&std::env::var("ANTALYA_TEST_URL")?)?;
    let credentials = Credentials::bearer(&std::env::var("ANTALYA_TEST_TOKEN")?)?;
    let config = Config::new(endpoint.clone(), credentials).timeout(Duration::from_secs(30));
    let client = AntalyaClient::new(config.clone())?;
    // The append owner retains its admission slot before dispatch. Independent
    // inspection must not wait for that same slot in a capacity-one client.
    let observer = AntalyaClient::new(config)?;
    let database = format!("sdk_observations_{}", std::process::id());
    command(
        &client,
        &format!("CREATE DATABASE {database} ENGINE = Atomic"),
        "create-db",
    )
    .await?;
    let table = Table::new(&format!("{database}.observations"))?;
    command(&client, &table.setup_statement(), "create-table").await?;
    let original = identity(&client, &table, "original").await?;
    let plans = fixtures::plans()?;
    let mut total = 0;
    for (name, raw, rows) in [("pid", fixtures::PID, 1), ("answer", fixtures::DNS, 2)] {
        let plan = PreparationPlan::new(&plans.dataset, &plans.registry, "raw", &[name])?;
        assert!(PreparationPlan::new(&plans.dataset, &plans.foreign, "raw", &[name]).is_err());
        let batch = plan.prepare(
            &fixtures::source()?,
            &RawDocument::parse(raw)?,
            StorageLimits::default(),
        )?;
        let mut frames = table.insert_commands(&batch, Default::default())?;
        assert_eq!(frames.len(), 1);
        let frame = frames.pop().ok_or("missing frame")?;
        if name == "pid" {
            assert!(frame.statement().contains("9007199254740993.0"));
        }
        let prepared = table
            .prepare_append(
                &client,
                &original,
                frame,
                AppendAdmission {
                    endpoint: endpoint.clone(),
                    query_id: format!("append-{name}"),
                    authorization: authority(),
                },
            )
            .await?;
        let encoded = prepared.intent().receipt()?.encode()?;
        let receipt = AppendReceipt::restore(&encoded)?;
        receipt.check_expected(
            &original,
            prepared.intent().frame(),
            &endpoint,
            &authority(),
        )?;
        assert_eq!(
            count(&observer, &table, &format!("before-{name}")).await?,
            total
        );
        let (intent, prepared_command) = prepared.into_parts();
        let mut execution = prepared_command.start()?;
        assert_eq!(execution.run().await?.outcome, Outcome::Succeeded);
        assert_eq!(execution.run().await?.outcome, Outcome::Succeeded);
        total += rows;
        assert_eq!(
            count(&observer, &table, &format!("after-{name}")).await?,
            total
        );
        assert_eq!(
            identity(&observer, &table, &format!("before-read-{name}")).await?,
            original
        );
        let mut read = table
            .prepare_readback(
                &client,
                &original,
                intent.frame(),
                ReadbackAdmission {
                    endpoint: endpoint.clone(),
                    query_id: format!("read-{name}"),
                    authorization: authority(),
                },
            )
            .await?
            .start()?;
        loop {
            if let ReadbackStep::Complete(report) = read.advance().await? {
                assert_eq!(report.expected_rows(), usize::try_from(rows)?);
                assert_eq!(report.physical_copies(), rows);
                assert_eq!(report.excess_copies(), 0);
                break;
            }
        }
        assert_eq!(read.transport_outcome(), Outcome::Succeeded);
        assert!(read.advance().await.is_err());
        let mut foreign = authority();
        foreign.receipt_id = "different-host-approval".into();
        assert!(
            receipt
                .check_expected(&original, intent.frame(), &endpoint, &foreign)
                .is_err()
        );
        if name == "answer" {
            command(
                &client,
                &format!("DROP TABLE {} SYNC", table.sql()),
                "drop-original",
            )
            .await?;
            command(&client, &table.setup_statement(), "replace-table").await?;
            let replacement = identity(&client, &table, "replacement").await?;
            assert_ne!(replacement.uuid(), original.uuid());
            assert!(
                receipt
                    .check_expected(&replacement, intent.frame(), &endpoint, &authority())
                    .is_err()
            );
        }
    }
    command(
        &client,
        &format!("DROP DATABASE {database} SYNC"),
        "drop-db",
    )
    .await?;
    Ok(())
}
