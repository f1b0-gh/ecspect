#![cfg(all(feature = "analytics", target_os = "linux"))]
#[path = "support/native_parquet.rs"]
mod fixture;

use ecspect_sdk_core::{
    Error,
    analytics::DatasetDescriptor,
    descriptor_store::DescriptorRegistry,
    parquet_native::{
        ParquetDataset,
        clustering::{BatchOrder, ClusteringPolicy},
    },
};
use fixture::{Fixture, compiled};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

const ROWS_PER_FILE: usize = 1024;
const INITIAL: usize = 32768;
const LATE: usize = 2048;
const BASE_EPOCH_SECONDS: i64 = 1767225600;
const SEED: u64 = 0x6a09_e667_f3bc_c909;

struct Append {
    name: &'static str,
    documents: Vec<String>,
    times: Vec<i64>,
}
impl Append {
    fn new(name: &'static str, rows: usize, first_id: usize, step: usize) -> Self {
        let mut order = (0..rows).collect::<Vec<_>>();
        let mut state = SEED;
        for i in (1..rows).rev() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            order.swap(i, (state % (i as u64 + 1)) as usize);
        }
        let mut documents = Vec::with_capacity(rows);
        let mut times = Vec::with_capacity(rows);
        for ordinal in order {
            let second = ordinal * step;
            let stamp = format!(
                "2026-01-01T{:02}:{:02}:{:02}Z",
                second / 3600,
                second / 60 % 60,
                second % 60
            );
            documents.push(format!(
                r#"{{"@timestamp":"{stamp}","event":{{"action":"observe","dataset":"test.raw"}},"process":{{"pid":{}}}}}"#,
                first_id + ordinal
            ));
            times.push((BASE_EPOCH_SECONDS + second as i64) * 1_000_000);
        }
        Self {
            name,
            documents,
            times,
        }
    }
    fn write(
        &self,
        writer: &ParquetDataset<'_>,
        registry: &DescriptorRegistry,
        layout: &str,
        root: &Path,
    ) -> Result<Value, Error> {
        let order = if layout == "arrival" {
            BatchOrder::Arrival {
                rows_per_file: ROWS_PER_FILE,
            }
        } else {
            BatchOrder::EventTime {
                policy: ClusteringPolicy::new(ROWS_PER_FILE, None)?,
                event_micros: &self.times,
            }
        };
        let docs = self
            .documents
            .iter()
            .map(|d| d.as_bytes())
            .collect::<Vec<_>>();
        let start = Instant::now();
        let paths = writer.write_batch(&root.join(self.name), registry, "raw", &docs, order)?;
        let elapsed = start.elapsed();
        assert_eq!(paths.len(), docs.len().div_ceil(ROWS_PER_FILE));
        let bytes = paths
            .iter()
            .map(|p| fs::metadata(p).map(|m| m.len()))
            .sum::<Result<u64, _>>()?;
        Ok(json!({
            "append": self.name, "rows": docs.len(), "files": paths.len(), "parquet_bytes": bytes,
            "write_ms": elapsed.as_secs_f64()*1000.0,
        }))
    }
}

#[test]
#[ignore = "writes native shuffled initial and late appends for the Iceberg window benchmark"]
fn export_cluster_workload() -> Result<(), Error> {
    let output = std::env::var_os("ECSPECT_CLUSTER_BENCH_OUTPUT")
        .map(PathBuf::from)
        .ok_or_else(|| {
            Error::Invalid("set ECSPECT_CLUSTER_BENCH_OUTPUT to a new directory".into())
        })?;
    let fixture = Fixture::new()?;
    fs::write(
        fixture.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"@timestamp"={required=true,cardinality="scalar"},"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=0}}}}"#,
    )?;
    let plan = compiled(&fixture)?;
    let writer = ParquetDataset::compile(&plan)?;
    let appends = [
        Append::new("initial", INITIAL, 0, 1),
        Append::new("late", LATE, INITIAL, 16),
    ];
    fs::create_dir(&output)?;
    let result = (|| {
        let (_, registry) = fixture::registry(&output)?;
        registry.publish(&DatasetDescriptor::from_dataset(&plan)?)?;
        let mut trials = Vec::new();
        // Alternate the layout written first. Only the first pair is retained.
        for trial in 0..4 {
            let order = if trial % 2 == 0 {
                ["arrival", "clustered"]
            } else {
                ["clustered", "arrival"]
            };
            for layout in order {
                let root = if trial == 0 {
                    output.join(layout)
                } else {
                    output.join(format!(".timing-{layout}"))
                };
                fs::create_dir(&root)?;
                let mut writes = Vec::new();
                for append in &appends {
                    writes.push(append.write(&writer, &registry, layout, &root)?);
                }
                trials.push(json!({"trial": trial, "layout": layout, "appends": writes}));
                if trial != 0 {
                    fs::remove_dir_all(&root)?;
                }
            }
        }
        let receipt = json!({
            "rows_per_file": ROWS_PER_FILE, "dataset": "test.raw", "selection": "raw",
            "seed_xorshift64": format!("{SEED:016x}"), "initial_rows": INITIAL, "late_rows": LATE,
            "epoch_utc": "2026-01-01T00:00:00Z", "late_stride_seconds": 16,
            "output_pattern": "{layout}/{append}/part-{index:04}.parquet",
            "profile": if cfg!(debug_assertions) { "debug assertions enabled" } else { "debug assertions disabled" },
            "timed": "write_batch wall time including admission, planning, encoding, descriptor confirmation and durable local batch installation",
            "trials": trials
        });
        fs::write(
            output.join("writes.json"),
            serde_json::to_vec_pretty(&receipt)?,
        )?;
        Ok(())
    })();
    if result.is_err() {
        fs::remove_dir_all(&output)?;
    }
    result
}
