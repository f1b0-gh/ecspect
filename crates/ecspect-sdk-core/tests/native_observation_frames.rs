#![cfg(feature = "analytics")]
use ecspect_core::{
    analytics::observations::{ObservationSource, PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    rows::{FrameError, FrameLimits},
};
use serde_json::Value;
#[path = "native_observation_fixtures/records.rs"]
mod fixtures;
use fixtures::{DNS, PID, plans, source};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn decoded(command: &str) -> Result<Vec<Value>> {
    let (header, body) = command.split_once('\n').ok_or("input header missing")?;
    assert_eq!(header, "INSERT INTO `db`.`obs` FORMAT JSONEachRow");
    body.lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

#[test]
fn exact_original_numeric_token_and_source_identity_survive_framing() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &["pid"]).is_err());
    let doc = RawDocument::parse(PID)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let commands = Table::new("db.obs")?.insert_commands(&batch, FrameLimits::default())?;
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].row_range(), 0..1);
    let rows = decoded(commands[0].statement())?;
    let row = &rows[0];
    assert_eq!(row["tenant"], "tenant");
    assert_eq!(row["producer"], "producer");
    assert_eq!(row["preparation"], batch.plan_fingerprint());
    assert_eq!(row["id"], batch.records()[0].id());
    assert_eq!(
        row["record"].as_str().ok_or("record absent")?.as_bytes(),
        batch.records()[0].bytes()
    );
    assert!(
        row["record"]
            .as_str()
            .ok_or("record absent")?
            .contains("9007199254740993.0")
    );
    assert_eq!(row["members"][0]["kind"], "long");
    assert_eq!(
        row["members"][0]["equality"],
        batch.records()[0].members()[0].key()
    );
    assert!(
        row["members"][0]["ordering"]
            .as_str()
            .is_some_and(|s| s.starts_with("d1"))
    );
    assert!(row["members"][0]["text"].is_null());
    Ok(())
}

#[test]
fn composite_array_owners_stay_separate_and_split_ranges_are_contiguous() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let doc = RawDocument::parse(DNS)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let table = Table::new("db.obs")?;
    let commands = table.insert_commands(
        &batch,
        FrameLimits {
            rows_per_command: 1,
            ..Default::default()
        },
    )?;
    assert_eq!(commands.len(), 2);
    for (i, (name, data)) in [("a", "1"), ("b", "2")].into_iter().enumerate() {
        assert_eq!(commands[i].row_range(), i..i + 1);
        let rows = decoded(commands[i].statement())?;
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["owner"], format!("/dns/answers/{i}"));
        assert_eq!(row["members"].as_array().ok_or("members missing")?.len(), 2);
        for (key, value) in [("name", name), ("data", data)] {
            let member = row["members"]
                .as_array()
                .ok_or("members missing")?
                .iter()
                .find(|m| m["name"] == key)
                .ok_or("member missing")?;
            assert_eq!(member["text"], value);
            assert!(member["ordering"].is_null());
        }
    }
    Ok(())
}

#[test]
fn derived_ip_optional_members_and_context_are_indexed_without_crossing_alternatives() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(
        &p.dataset,
        &p.registry,
        "raw",
        &["endpoint", "origin", "timed"],
    )?;
    let doc=RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen","original":"X-Originating-IP: [192.0.2.1]\r\n"},"source":{"ip":"192.0.2.1","port":443,"domain":"a.example"},"destination":{"ip":"192.0.2.2"},"process":{"pid":42,"start":"2026-11-23T10:00:00.001Z"}}"#)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let commands = Table::new("db.obs")?.insert_commands(&batch, FrameLimits::default())?;
    let rows = decoded(commands[0].statement())?;
    assert_eq!(rows.len(), 4);
    let origin = rows
        .iter()
        .find(|r| r["definition"] == "origin")
        .ok_or("origin missing")?;
    assert!(
        origin["members"][0]["ordering"]
            .as_str()
            .is_some_and(|s| s.starts_with("p1"))
    );
    let endpoint = rows
        .iter()
        .filter(|r| r["definition"] == "endpoint")
        .collect::<Vec<_>>();
    assert_eq!(endpoint.len(), 2);
    assert_eq!(endpoint[0]["alternative"], 0);
    assert_eq!(endpoint[1]["alternative"], 1);
    assert_eq!(endpoint[1]["members"].as_array().ok_or("missing")?.len(), 1);
    let timed = rows
        .iter()
        .find(|r| r["definition"] == "timed")
        .ok_or("timed missing")?;
    let context = timed["members"]
        .as_array()
        .ok_or("missing")?
        .iter()
        .find(|m| m["scope"] == "context")
        .ok_or("context missing")?;
    assert!(
        context["ordering"]
            .as_str()
            .is_some_and(|s| s.starts_with("t1"))
    );
    Ok(())
}

#[test]
fn quotes_newlines_unicode_and_sql_tokens_remain_one_json_data_row() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let hostile = "a\"; DROP TABLE db.obs; --\n\\é🦀\u{0000}";
    let input = serde_json::to_vec(
        &serde_json::json!({"event":{"dataset":"test.raw","action":"seen"},"dns":{"answers":[{"name":hostile,"data":"x"}]}}),
    )?;
    let doc = RawDocument::parse(&input)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let commands = Table::new("db.obs")?.insert_commands(&batch, FrameLimits::default())?;
    assert_eq!(commands[0].statement().lines().count(), 2);
    let rows = decoded(commands[0].statement())?;
    let member = rows[0]["members"]
        .as_array()
        .ok_or("members absent")?
        .iter()
        .find(|m| m["name"] == "name")
        .ok_or("name absent")?;
    assert_eq!(member["text"], hostile);
    assert_eq!(
        rows[0]["record"]
            .as_str()
            .ok_or("record absent")?
            .as_bytes(),
        batch.records()[0].bytes()
    );
    Ok(())
}

#[test]
fn command_and_total_caps_include_headers_framing_and_escape_expansion() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let doc = RawDocument::parse(DNS)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let table = Table::new("db.obs")?;
    let commands = table.insert_commands(
        &batch,
        FrameLimits {
            rows_per_command: 1,
            ..Default::default()
        },
    )?;
    let total = commands.iter().map(|c| c.statement().len()).sum();
    let max = commands
        .iter()
        .map(|c| c.statement().len())
        .max()
        .ok_or("empty")?;
    let exact = FrameLimits {
        rows_per_command: 1,
        command_bytes: max,
        total_bytes: total,
    };
    assert_eq!(table.insert_commands(&batch, exact)?.len(), 2);
    for limits in [
        FrameLimits {
            total_bytes: total - 1,
            ..exact
        },
        FrameLimits {
            command_bytes: max - 1,
            ..exact
        },
    ] {
        assert!(matches!(
            table.insert_commands(&batch, limits),
            Err(FrameError::Limit(_))
        ));
    }
    Ok(())
}

#[test]
fn oversized_later_row_returns_no_partial_commands() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let input = serde_json::to_vec(
        &serde_json::json!({"event":{"dataset":"test.raw","action":"seen"},"dns":{"answers":[{"name":"short","data":"x"},{"name":"\\".repeat(2000),"data":"x"}]}}),
    )?;
    let doc = RawDocument::parse(&input)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let table = Table::new("db.obs")?;
    let commands = table.insert_commands(
        &batch,
        FrameLimits {
            rows_per_command: 1,
            ..Default::default()
        },
    )?;
    assert!(commands[1].statement().len() > commands[0].statement().len());
    let result = table.insert_commands(
        &batch,
        FrameLimits {
            command_bytes: commands[0].statement().len(),
            rows_per_command: 1,
            ..Default::default()
        },
    );
    assert!(matches!(result, Err(FrameError::Limit(_))));
    Ok(())
}

#[test]
fn framing_is_deterministic_distinguishes_source_occurrences_and_handles_empty_batches() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let doc = RawDocument::parse(DNS)?;
    let table = Table::new("db.obs")?;
    let a = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let b = plan.prepare(
        &ObservationSource::new("tenant", "producer", "other")?,
        &doc,
        StorageLimits::default(),
    )?;
    let a1 = table.insert_commands(&a, FrameLimits::default())?;
    let a2 = table.insert_commands(&a, FrameLimits::default())?;
    let other = table.insert_commands(&b, FrameLimits::default())?;
    assert_eq!(a1[0].statement(), a2[0].statement());
    assert_ne!(a1[0].statement(), other[0].statement());
    let empty_doc = RawDocument::parse(PID)?;
    let empty = plan.prepare(&source()?, &empty_doc, StorageLimits::default())?;
    assert!(
        table
            .insert_commands(&empty, FrameLimits::default())?
            .is_empty()
    );
    for limits in [
        FrameLimits {
            rows_per_command: 0,
            ..Default::default()
        },
        FrameLimits {
            rows_per_command: 501,
            ..Default::default()
        },
        FrameLimits {
            command_bytes: 512 * 1024 + 1,
            ..Default::default()
        },
        FrameLimits {
            total_bytes: 32 * 1024 * 1024 + 1,
            ..Default::default()
        },
    ] {
        assert!(matches!(
            table.insert_commands(&a, limits),
            Err(FrameError::Invalid(_))
        ));
    }
    Ok(())
}
