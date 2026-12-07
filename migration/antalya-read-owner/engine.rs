//! Run the actual SDK readback checker against the pinned engine's SELECT output.
use ecspect_core::{
    analytics::observations::{PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    readback::ReadbackRow,
    rows::{FrameLimits, InsertCommand},
};
use serde_json::{Value, json};
use std::{error::Error, path::Path};
#[path = "query.rs"]
mod fixtures;
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;
const CASES: [&str; 7] = [
    "exact",
    "duplicate",
    "missing",
    "index-conflict",
    "number-spelling",
    "foreign-tenant",
    "hostile-text",
];
fn prepared(name: &str) -> Result<(Table, InsertCommand)> {
    let p = fixtures::plans()?;
    let table = Table::new("default.observations")?;
    let observable = if name == "number-spelling" {
        "pid"
    } else {
        "answer"
    };
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &[observable]).is_err());
    let hostile = serde_json::to_vec(
        &json!({"event":{"dataset":"test.raw","action":"observed"},"dns":{"answers":[{"name":"a\"; DROP TABLE observations; --\n\\é🦀\u{0000}","data":"x"}]}}),
    )?;
    let raw = if name == "number-spelling" {
        fixtures::PID
    } else if name == "hostile-text" {
        &hostile
    } else {
        fixtures::DNS
    };
    let names = [observable];
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &names)?;
    let doc = RawDocument::parse(raw)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let command = table
        .insert_commands(&batch, FrameLimits::default())?
        .pop()
        .ok_or("frame")?;
    Ok((table, command))
}
fn main() -> Result {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 1 {
        let mut cases = Vec::new();
        for name in CASES {
            let (table, frame) = prepared(name)?;
            let plan = table.readback_plan(&frame)?;
            let (header, body) = frame
                .statement()
                .split_once("FORMAT JSONEachRow\n")
                .ok_or("body")?;
            let mut rows = body
                .lines()
                .map(serde_json::from_str::<Value>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            match name {
                "duplicate" => rows.extend(rows.clone()),
                "missing" => {
                    rows.pop();
                }
                "index-conflict" => {
                    let mut altered = rows[0].clone();
                    altered["members"][0]["equality"] = json!("corrupt-index");
                    rows.push(altered);
                }
                "number-spelling" => {
                    let text = rows[0]["record"]
                        .as_str()
                        .ok_or("record")?
                        .replace("9007199254740993.0", "9007199254740993");
                    rows[0]["record"] = json!(text);
                }
                "foreign-tenant" => {
                    rows[0]["tenant"] = json!("other-tenant");
                }
                _ => {}
            }
            let mut command = format!("{header}FORMAT JSONEachRow\n");
            for row in rows {
                command.push_str(&serde_json::to_string(&row)?);
                command.push('\n');
            }
            cases.push(json!({"name":name,"ddl":table.setup_statement(),"command":command,"sql":plan.statement().sql(),"parameters":plan.statement().parameters()}));
        }
        println!("{}", serde_json::to_string(&cases)?);
        return Ok(());
    }
    if args.len() != 3 || !CASES.contains(&args[1].as_str()) {
        return Err("expected case and response path".into());
    }
    let name = args[1].as_str();
    let (table, frame) = prepared(name)?;
    let plan = table.readback_plan(&frame)?;
    let raw = std::fs::read_to_string(Path::new(&args[2]))?;
    let values = raw
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let count = |v: &Value| -> Result<u64> {
        v.as_u64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            .ok_or("count".into())
    };
    let rows = values
        .iter()
        .map(|v| {
            Ok(ReadbackRow {
                id: v["id"].as_str().ok_or("id")?,
                representative_row: v["representative_row"].as_str().ok_or("image")?,
                physical_copies: count(&v["physical_copies"])?,
                physical_variants: count(&v["physical_variants"])?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut stream = plan.accumulator();
    let accepted = rows
        .iter()
        .try_for_each(|row| stream.push_rows(std::slice::from_ref(row)));
    let checked = accepted.and_then(|()| stream.finish());
    if matches!(name, "exact" | "duplicate" | "hostile-text") {
        let report = checked?;
        let expected = if name == "hostile-text" { 1 } else { 2 };
        assert_eq!(report.expected_rows(), expected);
        assert_eq!(
            report.excess_copies(),
            if name == "duplicate" { 2 } else { 0 }
        );
        assert_eq!(
            report.physical_copies(),
            if name == "duplicate" {
                4
            } else {
                expected as u64
            }
        );
        println!(
            "{}",
            json!({"case":name,"accepted":true,"physical":report.physical_copies(),"excess":report.excess_copies()})
        );
    } else {
        assert!(
            checked.is_err(),
            "altered or missing physical rows accepted"
        );
        if name == "index-conflict" {
            assert!(rows.iter().any(|r| r.physical_variants == 2));
        }
        println!("{}", json!({"case":name,"accepted":false}));
    }
    Ok(())
}
