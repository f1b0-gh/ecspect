#![cfg(feature = "antalya")]
use antalya_rs::{AuthorizationContext, Endpoint};
use ecspect_core::{
    analytics::observations::{PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    antalya::{
        AppendAdmission, PreparedAppend,
        recovery::{AppendReceipt, ReceiptError},
    },
    definition::{Definition, TableIdentity},
    rows::{FrameLimits, InsertCommand},
};
use serde_json::{Value, json};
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

async fn prepare() -> Result<(server::Server, Table, PreparedAppend)> {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let prepared = table
        .prepare_append(
            &client,
            &identity(&table)?,
            frame(&table)?,
            admission(&server, "receipt-origin"),
        )
        .await?;
    Ok((server, table, prepared))
}

fn scope() -> AuthorizationContext {
    AuthorizationContext {
        receipt_id: "task-original-grant".into(),
        expected_principal: "fixture".into(),
    }
}

#[tokio::test]
async fn compact_receipt_round_trip_preserves_every_original_recovery_field() -> Result {
    let (server, table, prepared) = prepare().await?;
    let receipt = prepared.intent().receipt()?;
    let bytes = receipt.encode()?;
    assert!(bytes.len() < 2048);
    let json: Value = serde_json::from_slice(&bytes)?;
    assert_eq!(json["format"], "ecspect-native-append-receipt-v1");
    assert_eq!(json["row_start"], 0);
    assert_eq!(json["row_end"], 1);
    assert_eq!(
        json["frame_sha256"].as_str(),
        Some(receipt.frame_fingerprint())
    );
    assert!(!String::from_utf8(bytes.clone())?.contains("9007199254740993"));
    let restored = AppendReceipt::restore(&bytes)?;
    restored.check_expected(
        &identity(&table)?,
        prepared.intent().frame(),
        &server.endpoint,
        &scope(),
    )?;
    let original = prepared.intent().recovery();
    let recovered = restored.recovery();
    assert_eq!(recovered.endpoint(), original.endpoint());
    assert_eq!(recovered.query_id(), original.query_id());
    assert_eq!(recovered.marker(), original.marker());
    assert_eq!(recovered.principal(), original.principal());
    assert_eq!(recovered.log_since(), original.log_since());
    assert_eq!(restored.encode()?, bytes);
    drop(prepared);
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
async fn table_uuid_configuration_frame_and_scope_must_match_trusted_inputs() -> Result {
    let (server, table, prepared) = prepare().await?;
    let receipt = prepared.intent().receipt()?;
    let frame = prepared.intent().frame();
    let replaced = table.check_definition(&[Definition {
        uuid: "22345678-1234-1234-1234-123456789abc",
        matches_expected: true,
        dependencies_database: &[],
        dependencies_table: &[],
    }])?;
    let iceberg = Table::iceberg_local("db.obs", "/tmp/owned-iceberg")?;
    for different in [
        identity(&Table::new("db.other")?)?,
        replaced,
        identity(&iceberg)?,
    ] {
        assert!(matches!(
            receipt.check_expected(&different, frame, &server.endpoint, &scope()),
            Err(ReceiptError::Mismatch(_))
        ));
    }
    let mut value: Value = serde_json::from_slice(&receipt.encode()?)?;
    for field in ["frame_sha256", "configuration_sha256"] {
        let saved = value[field].clone();
        value[field] = json!("0".repeat(64));
        let changed = AppendReceipt::restore(&serde_json::to_vec(&value)?)?;
        assert!(matches!(
            changed.check_expected(&identity(&table)?, frame, &server.endpoint, &scope()),
            Err(ReceiptError::Mismatch(_))
        ));
        value[field] = saved;
    }
    value["row_start"] = json!(1);
    value["row_end"] = json!(2);
    let changed = AppendReceipt::restore(&serde_json::to_vec(&value)?)?;
    assert!(
        changed
            .check_expected(&identity(&table)?, frame, &server.endpoint, &scope())
            .is_err()
    );
    for bad in [
        AuthorizationContext {
            receipt_id: "other".into(),
            ..scope()
        },
        AuthorizationContext {
            expected_principal: "other".into(),
            ..scope()
        },
    ] {
        assert!(matches!(
            receipt.check_expected(&identity(&table)?, frame, &server.endpoint, &bad),
            Err(ReceiptError::Mismatch(_))
        ));
    }
    assert!(
        receipt
            .check_expected(
                &identity(&table)?,
                frame,
                &Endpoint::parse("http://127.0.0.1:1")?,
                &scope()
            )
            .is_err()
    );
    drop(prepared);
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn unknown_missing_duplicate_fields_and_oversized_receipts_are_refused() -> Result {
    let (server, _, prepared) = prepare().await?;
    let bytes = prepared.intent().receipt()?.encode()?;
    let value: Value = serde_json::from_slice(&bytes)?;
    for name in value.as_object().ok_or("receipt object")?.keys() {
        let mut changed = value.clone();
        changed
            .as_object_mut()
            .ok_or("receipt object")?
            .remove(name);
        assert!(
            AppendReceipt::restore(&serde_json::to_vec(&changed)?).is_err(),
            "accepted missing {name}"
        );
    }
    let mut extra = value.clone();
    extra["future_field"] = json!(true);
    assert!(AppendReceipt::restore(&serde_json::to_vec(&extra)?).is_err());
    let original = String::from_utf8(bytes)?;
    let duplicate = original.replacen('{', "{\"query_id\":\"forged\",", 1);
    assert!(AppendReceipt::restore(duplicate.as_bytes()).is_err());
    let mut oversized = vec![b' '; 2048];
    oversized.extend_from_slice(original.as_bytes());
    assert!(AppendReceipt::restore(&oversized).is_err());
    drop(prepared);
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn invalid_versions_types_ids_ranges_and_partition_bounds_are_refused() -> Result {
    let (server, _, prepared) = prepare().await?;
    let value: Value = serde_json::from_slice(&prepared.intent().receipt()?.encode()?)?;
    for (field, bad) in [
        ("format", json!("ecspect-native-append-receipt-v0")),
        ("table", json!("")),
        ("table_uuid", json!("00000000-0000-0000-0000-000000000000")),
        ("table_uuid", json!("not-a-uuid")),
        ("query_id", json!("unsafe/query")),
        ("marker", json!("not-a-marker")),
        ("principal", json!("")),
        ("authorization_receipt", json!("\n")),
        ("endpoint", json!("http://user:password@127.0.0.1")),
        ("configuration_sha256", json!("A".repeat(64))),
        ("frame_sha256", json!("a".repeat(63))),
        ("row_start", json!(-1)),
        ("row_start", json!(1)),
        ("row_end", json!(0)),
        ("row_end", json!(501)),
        ("row_end", json!("1")),
        ("row_end", json!(1.0)),
        ("log_since", json!(4294967296u64)),
        ("log_since", json!(-1)),
        ("log_since", json!("1")),
    ] {
        let mut changed = value.clone();
        changed[field] = bad;
        assert!(
            AppendReceipt::restore(&serde_json::to_vec(&changed)?).is_err(),
            "accepted invalid {field}"
        );
    }
    let mut null = value.clone();
    null["log_since"] = Value::Null;
    assert_eq!(
        AppendReceipt::restore(&serde_json::to_vec(&null)?)?
            .recovery()
            .log_since(),
        None
    );
    null["log_since"] = json!(0);
    assert_eq!(
        AppendReceipt::restore(&serde_json::to_vec(&null)?)?
            .recovery()
            .log_since(),
        Some(0)
    );
    drop(prepared);
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn record_token_changes_are_not_hidden_by_numeric_equivalence() -> Result {
    let (server, table, prepared) = prepare().await?;
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let raw = std::str::from_utf8(fixtures::PID)?.replace("9007199254740993.0", "9007199254740993");
    let doc = RawDocument::parse(raw.as_bytes())?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let changed = table
        .insert_commands(&batch, FrameLimits::default())?
        .pop()
        .ok_or("missing frame")?;
    assert!(
        prepared
            .intent()
            .receipt()?
            .check_expected(&identity(&table)?, &changed, &server.endpoint, &scope())
            .is_err()
    );
    drop(prepared);
    server.finish()?;
    Ok(())
}

#[tokio::test]
async fn encoded_metadata_limit_includes_json_escaping_before_handoff() -> Result {
    let server = server::Server::new()?;
    let client = server.client()?;
    let table = Table::new("db.obs")?;
    let mut approval = admission(&server, "oversized-journal");
    approval.authorization.receipt_id = "\"".repeat(1024);
    let prepared = table
        .prepare_append(&client, &identity(&table)?, frame(&table)?, approval)
        .await?;
    assert!(matches!(
        prepared.intent().receipt(),
        Err(ReceiptError::Limit)
    ));
    drop(prepared);
    assert!(
        server
            .requests()?
            .iter()
            .all(|r| !r.contains("INSERT INTO"))
    );
    server.finish()?;
    Ok(())
}

#[test]
fn retained_receipt_is_read_in_a_new_process_and_foreign_frame_digest_refuses() -> Result {
    use std::{fs, path::PathBuf, process::Command};
    let work = PathBuf::from(std::env::var_os("ECSPECT_TEST_RUN").ok_or("test directory")?)
        .join(format!("append-receipt-process-{}", std::process::id()));
    fs::create_dir(&work)?;
    let executable = std::env::current_exe()?;
    let invoke = |mode: &str| -> Result<std::process::Output> {
        Ok(Command::new(&executable)
            .args(["--exact", "receipt_process_worker", "--test-threads=1"])
            .env("ECSPECT_RECEIPT_CHILD", mode)
            .env("ECSPECT_RECEIPT_DIRECTORY", &work)
            .output()?)
    };
    for mode in ["write", "read"] {
        let output = invoke(mode)?;
        fs::write(work.join(format!("{mode}.stdout")), &output.stdout)?;
        fs::write(work.join(format!("{mode}.stderr")), &output.stderr)?;
        assert!(
            output.status.success(),
            "child {mode} failed: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    let mut value: Value = serde_json::from_slice(&fs::read(work.join("intent.json"))?)?;
    value["frame_sha256"] = json!("0".repeat(64));
    fs::write(work.join("intent.json"), serde_json::to_vec(&value)?)?;
    let output = invoke("read")?;
    fs::write(work.join("mismatch.stdout"), &output.stdout)?;
    fs::write(work.join("mismatch.stderr"), &output.stderr)?;
    assert_eq!(output.status.code(), Some(101));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Mismatch"));
    Ok(())
}

#[test]
fn receipt_process_worker() -> Result {
    use std::{
        fs::{self, File, OpenOptions},
        io::Write,
        path::PathBuf,
    };
    let Some(mode) = std::env::var_os("ECSPECT_RECEIPT_CHILD") else {
        assert!(AppendReceipt::restore(b"{}").is_err());
        return Ok(());
    };
    let work =
        PathBuf::from(std::env::var_os("ECSPECT_RECEIPT_DIRECTORY").ok_or("child directory")?);
    if mode == "write" {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async {
            let (server, _, prepared) = prepare().await?;
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(work.join("intent.json"))?;
            output.write_all(&prepared.intent().receipt()?.encode()?)?;
            output.sync_all()?;
            fs::write(
                work.join("endpoint.txt"),
                prepared.intent().recovery().endpoint(),
            )?;
            File::open(work.join("endpoint.txt"))?.sync_all()?;
            File::open(&work)?.sync_all()?;
            drop(prepared);
            assert!(
                server
                    .requests()?
                    .iter()
                    .all(|r| !r.contains("INSERT INTO"))
            );
            server.finish()?;
            Ok::<_, Box<dyn std::error::Error>>(())
        })?;
    } else if mode == "read" {
        let receipt = AppendReceipt::restore(&fs::read(work.join("intent.json"))?)?;
        let table = Table::new("db.obs")?;
        let endpoint = Endpoint::parse(&fs::read_to_string(work.join("endpoint.txt"))?)?;
        receipt.check_expected(&identity(&table)?, &frame(&table)?, &endpoint, &scope())?;
        assert_eq!(receipt.recovery().query_id(), "receipt-origin");
        assert!(receipt.recovery().log_since().is_some());
    } else {
        return Err("unknown receipt child mode".into());
    }
    Ok(())
}
