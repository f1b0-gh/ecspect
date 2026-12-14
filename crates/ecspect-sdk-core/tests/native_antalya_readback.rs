#![cfg(feature = "antalya")]
use antalya_rs::{AuthorizationContext, Outcome};
use ecspect_core::{
    analytics::observations::{PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    antalya::readback::ReadbackAdmission,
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

#[tokio::test]
async fn preparation_retains_original_read_identity_without_dispatch() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let identity = identity(&table)?;
    let frame = frame(&table)?;
    let expected = table.readback_plan(&frame)?;
    let prepared = table
        .prepare_readback(
            &client,
            &identity,
            &frame,
            admission(&server, "read-original"),
        )
        .await?;
    assert_eq!(prepared.table(), &identity);
    assert_eq!(prepared.authorization_receipt(), "task-original-grant");
    assert_eq!(
        prepared.plan().statement().sql(),
        expected.statement().sql()
    );
    assert_eq!(
        prepared.plan().statement().parameters(),
        expected.statement().parameters()
    );
    let original = prepared.recovery().clone();
    assert_eq!(original.query_id(), "read-original");
    assert_eq!(original.principal(), "fixture");
    assert!(original.log_since().is_some());
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| r.contains("currentUser() AS principal"))
    );
    let (plan, operation) = prepared.into_parts();
    assert_eq!(plan.statement().sql(), expected.statement().sql());
    assert_eq!(operation.recovery_receipt()?.marker(), original.marker());
    assert_eq!(
        operation.recovery_receipt()?.log_since(),
        original.log_since()
    );
    let execution = operation.start()?;
    assert_eq!(execution.query_id(), "read-original");
    assert_eq!(execution.outcome(), Outcome::Running);
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| r.contains("currentUser() AS principal"))
    );
    drop(execution);
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn dropping_undispatched_preparation_releases_its_admission_slot() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    for id in ["read-one", "read-two"] {
        let operation = table
            .prepare_readback(&client, &identity(&table)?, &frame, admission(&server, id))
            .await?;
        assert_eq!(operation.recovery().query_id(), id);
        drop(operation);
    }
    assert_eq!(server.requests()?.len(), 2);
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| r.contains("currentUser() AS principal"))
    );
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn foreign_identity_configuration_and_frame_fail_before_io() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let other = Table::new("db.other")?;
    let iceberg = Table::iceberg_local("db.obs", "/tmp/owned-iceberg")?;
    for wrong in [&other, &iceberg] {
        assert!(
            table
                .prepare_readback(
                    &client,
                    &identity(wrong)?,
                    &frame(&table)?,
                    admission(&server, "bad-identity")
                )
                .await
                .is_err()
        );
    }
    assert!(
        table
            .prepare_readback(
                &client,
                &identity(&table)?,
                &frame(&other)?,
                admission(&server, "bad-frame")
            )
            .await
            .is_err()
    );
    assert!(server.requests()?.is_empty());
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn invalid_admission_metadata_query_id_and_endpoint_fail_before_io() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    for value in [
        String::new(),
        " ".into(),
        "x".repeat(1025),
        "grant\nforged".into(),
    ] {
        let mut grant = admission(&server, "invalid-grant");
        grant.authorization.receipt_id = value;
        assert!(
            table
                .prepare_readback(&client, &identity(&table)?, &frame, grant)
                .await
                .is_err()
        );
    }
    let mut grant = admission(&server, "valid-id");
    grant.endpoint = antalya_rs::Endpoint::parse("http://127.0.0.1:1")?;
    assert!(
        table
            .prepare_readback(&client, &identity(&table)?, &frame, grant)
            .await
            .is_err()
    );
    for id in ["", "forged query", "read;drop"] {
        assert!(
            table
                .prepare_readback(&client, &identity(&table)?, &frame, admission(&server, id))
                .await
                .is_err()
        );
    }
    assert!(server.requests()?.is_empty());
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn different_principal_refuses_preparation_without_data_query() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let mut grant = admission(&server, "wrong-principal");
    grant.authorization.expected_principal = "another-user".into();
    assert!(
        table
            .prepare_readback(&client, &identity(&table)?, &frame(&table)?, grant)
            .await
            .is_err()
    );
    assert_eq!(server.requests()?.len(), 1);
    assert!(server.requests()?[0].contains("currentUser() AS principal"));
    server.finish()?;
    Ok(())
}

fn decode_component(value: &str) -> Result<String> {
    let mut decoded = Vec::new();
    let mut bytes = value.bytes();
    while let Some(byte) = bytes.next() {
        decoded.push(match byte {
            b'+' => b' ',
            b'%' => {
                let hi = bytes.next().ok_or("percent escape")?;
                let lo = bytes.next().ok_or("percent escape")?;
                u8::from_str_radix(std::str::from_utf8(&[hi, lo])?, 16)?
            }
            value => value,
        });
    }
    Ok(String::from_utf8(decoded)?)
}
// Adapted from the published clickhouse 0.15.3 multipart fixture. Keep exact
// field bytes and duplicates visible; do not flatten them into a losing map.
fn multipart_fields<'a>(headers: &str, body: &'a str) -> Result<Vec<(&'a str, &'a str)>> {
    let types: Vec<_> = headers
        .lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-type")
                .then_some(value.trim())
        })
        .collect();
    if types.len() != 1 {
        return Err("content type population".into());
    }
    let boundary = types[0]
        .strip_prefix("multipart/form-data; boundary=")
        .ok_or("multipart content type")?;
    let opening = format!("--{boundary}\r\n");
    let marker = format!("\r\n--{boundary}");
    let mut input = body.strip_prefix(&opening).ok_or("opening boundary")?;
    let mut fields = Vec::new();
    loop {
        let (header, tail) = input.split_once("\r\n\r\n").ok_or("field headers")?;
        let name = header
            .strip_prefix("Content-Disposition: form-data; name=\"")
            .and_then(|h| h.strip_suffix('"'))
            .ok_or("field name")?;
        let (value, tail) = tail.split_once(&marker).ok_or("field boundary")?;
        fields.push((name, value));
        if tail == "--\r\n" {
            return Ok(fields);
        }
        input = tail.strip_prefix("\r\n").ok_or("boundary terminator")?;
    }
}

async fn exact_wire_query(table: Table) -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    server.state.proof.store(1, Ordering::Release);
    let prepared = table
        .prepare_readback(
            &client,
            &identity(&table)?,
            &frame(&table)?,
            admission(&server, "wire-read"),
        )
        .await?;
    let (plan, operation) = prepared.into_parts();
    let mut execution = operation.start()?;
    // The test server deliberately returns no Arrow stream. Even a successful
    // remote query-log record must not turn missing data into a usable result.
    assert!(execution.next_batch().await.is_err());
    assert_ne!(execution.outcome(), Outcome::Succeeded);
    assert!(execution.next_batch().await.is_err());
    let requests = server.requests()?;
    assert!(requests.iter().all(|r| !r.contains("INSERT INTO")));
    let reads: Vec<_> = requests
        .iter()
        .filter(|r| r.contains("AS representative_row"))
        .collect();
    assert_eq!(reads.len(), 1, "failed read must not be silently reissued");
    let (headers, body) = reads[0].split_once("\r\n\r\n").ok_or("HTTP body")?;
    let fields = multipart_fields(headers, body)?;
    assert_eq!(fields.len(), plan.statement().parameters().len() + 1);
    assert_eq!(
        fields
            .iter()
            .filter(|(k, _)| *k == "query")
            .map(|(_, v)| *v)
            .collect::<Vec<_>>(),
        vec![format!("{}\n", plan.statement().sql())]
    );
    let target = headers
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .ok_or("target")?;
    let pairs: Vec<(String, String)> = target
        .split_once('?')
        .ok_or("query")?
        .1
        .split('&')
        .map(|p| -> Result<_> {
            let (k, v) = p.split_once('=').ok_or("parameter")?;
            Ok((decode_component(k)?, decode_component(v)?))
        })
        .collect::<Result<_>>()?;
    for (name, value) in plan.statement().parameters() {
        assert_eq!(
            fields
                .iter()
                .filter(|(k, _)| *k == format!("param_{name}"))
                .map(|(_, v)| *v)
                .collect::<Vec<_>>(),
            vec![value.as_str()]
        );
    }
    assert_eq!(
        pairs
            .iter()
            .filter(|(k, _)| k == "database")
            .map(|(_, v)| v.as_str())
            .collect::<Vec<_>>(),
        vec!["db"]
    );
    assert_eq!(
        pairs
            .iter()
            .filter(|(k, _)| k == "query_id")
            .map(|(_, v)| v.as_str())
            .collect::<Vec<_>>(),
        vec!["wire-read"]
    );
    assert_eq!(
        pairs
            .iter()
            .filter(|(k, _)| k == "default_format")
            .map(|(_, v)| v.as_str())
            .collect::<Vec<_>>(),
        vec!["ArrowStream"]
    );
    assert!(!pairs.iter().any(|(k, _)| k.starts_with("param_")));
    assert!(
        !pairs
            .iter()
            .any(|(k, _)| k == "allow_experimental_insert_into_iceberg" || k == "async_insert")
    );
    server.finish()?;
    Ok(())
}
#[tokio::test]
async fn merge_tree_read_sends_exact_scoped_arrow_query_once() -> Result {
    exact_wire_query(Table::new("db.obs")?).await
}
#[tokio::test]
async fn iceberg_read_sends_exact_scoped_arrow_query_without_write_flags() -> Result {
    exact_wire_query(Table::iceberg_local("db.obs", "/tmp/owned-iceberg")?).await
}
