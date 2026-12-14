# Clustered SDK files and repeated full-event windows

## Native writes

Each value is the median of four release-mode SDK `write_batch` calls per layout. The clock covers event admission, layout planning, encoding, descriptor confirmation and durable local batch installation. Iceberg commits take place separately. The 68 Parquet files and the descriptor registry used for the read trials were byte-identical to their release-build counterparts. [Release writer measurements](clustered-writes.json)

| Append | Rows | Files | Arrival ms | Clustered ms | Arrival bytes | Clustered bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Initial | 32,768 | 32 | 651.777 | 645.299 | 277,328 | 146,347 |
| Late | 2,048 | 2 | 39.563 | 40.935 | 14,845 | 9,018 |

## Full-event reads on the SDK files

On the second snapshot, clustering reduced data files opened for the two-row central window from 34 to 2. A read with newly bound window parameters fell from 16.39 ms to 7.37 ms at the median. Both layouts held exactly the same 34,816 events. Ordering also reduced the total compressed file size from 292,173 to 155,365 bytes, so read times include both effects. [Two independent sets of timing and file-count measurements](clustered-windows.json)

| Window | Rows | Files, arrival → clustered | Arrival p50 / p95 ms | Clustered p50 / p95 ms |
| --- | ---: | ---: | ---: | ---: |
| Central second before late append | 1 | 32 → 1 | 14.31 / 56.63 | 5.88 / 6.67 |
| Second 1 after late append | 1 | 3 → 2 | 7.88 / 39.76 | 7.09 / 8.87 |
| Central second after late append | 2 | 34 → 2 | 16.39 / 56.24 | 7.37 / 38.97 |
| Seconds 1,024 to 1,280, end exclusive | 272 | 34 → 2 | 19.47 / 58.32 | 7.55 / 41.28 |
| Outside the last snapshot | 0 | 0 → 0 | 5.99 / 6.84 | 6.06 / 7.54 |

The central interval starts at `04:33:04Z`. After the late append, one matching event came from each batch. At second 1, the late file’s bounds intersected the window even though only an initial event matched. The `SELECT *` reference opened all 32 initial files or all 34 post-append files in each case. Both sets of trials produced identical file counts. Tail latency varied on the one-vCPU worker. For the central post-append read, clustered p50 was 7.25 ms in the earlier sample and 7.37 ms in the final sample, while p95 was 9.33 and 38.97 ms respectively.

## Projected evaluation and full-event retrieval

On the full final clustered snapshot, a predicate on the nested `process.pid` matched 272 of 34,816 events. The projected evaluator read PID and row lineage first, then fetched the full events by their matched row IDs. The full-width evaluator read the complete interval before applying the same Arrow predicate. Both returned the same schema and complete event multiset on every trial. The median ordering changed between the two independent seven-trial runs. The full-width method had the lower p95 in both. [Native evaluator benchmark](matched_window_bench.py)

| Sample | Full-width p50 / p95 ms | Projected then retrieved p50 / p95 ms |
| --- | ---: | ---: |
| Final | 46.59 / 54.18 | 39.27 / 74.27 |
| Earlier | 22.73 / 51.72 | 39.16 / 70.23 |

## Method

The SDK workload generates 32,768 initial events, one per second starting at `2026-01-01T00:00:00Z`. A later append adds 2,048 new events at every sixteenth second in that same interval. The generator supplies the matching epoch microseconds as each event’s clustering key. Both layouts contain the same full events. Each uses 32 initial files and two late files. Apache Iceberg Java 1.12.0 publishes each batch as one unpartitioned v3 snapshot and collects nested timestamp bounds from each native file. The qualification pins each read to the final metadata JSON and an explicit initial or post-append snapshot ID.

The harness checks the complete event multiset in every snapshot against its source Parquet files and against the other layout. For each timed window, it checks the Arrow schema and all rows against an independent unmodified `SELECT *` scan and the source rows in the half-open interval. Data file counts come from DuckDB's `ICEBERG_SCAN` operator and are compared with the number of source files whose timestamp bounds intersect the window.

The read trials ran on a separate Ursus-lab worker from the SDK build, with a one-vCPU limit and warm filesystem cache after the distributed workload had finished. All window latency figures include streaming the complete result into a PyArrow table on one DuckDB thread. Each method and layout receives a warm-up, followed by interleaved trials. The p50 is the median and p95 is the nearest-rank 95th percentile. The reference binds a plain `SELECT *` with the timestamp predicate for every read. The window reader projects the timestamp's children to enable nested manifest pruning. Both use `iceberg_scan` on the same pin. The prepared method calls `WindowReader.prepare(start, end)` once and requests a fresh Arrow stream from that relation for each trial. Its reported read latency excludes the up-front bind. Changing the bounds requires a new bind. On the historical inputs the one-shot method also includes constructing `WindowReader` and binding the snapshot schema. [Reader and API](../../../../../tools/iceberg/README.md)

## Small-window measurement

The historical two-file table contains the five unchanged SDK fixture events at one timestamp. The other file has three rows at the next second and two rows at the following second. One query returns the five original rows, another lies beyond both files. Java commits both files with the same nested timestamp bounding metric as the larger workload.

The Python clock splits each read at three API boundaries. Creating the relation includes parameter handling and a DuckDB bind. Submitting the relation until `to_arrow_reader()` returns includes engine planning and execution to stream readiness. Draining and closing the Arrow reader includes remaining scan work and materialization. A separate `EXPLAIN (ANALYZE, FORMAT JSON)` supplies engine planner, optimizer, physical planner and scan-operator times. Binding is included in planner time. These separate observations overlap. Stage percentiles can fall on different trials. A separate Arrow control rebuilds a stream from the already-resident result batches and drains it into a table. That control times PyArrow table assembly with the same rows and schema after DuckDB has exported the arrays.

A separate read uses DuckDB’s `FileSystem` logger to count opens, reads and bytes on the pinned JSON and manifest Avro files at the same API boundaries. A local control repeats the logged open, read length, offset and close sequence against the warmed files with Python `os.open`, `os.pread` and `os.close`. The resulting microseconds include Python overhead and exclude Iceberg decoding. Raw I/O replay, engine planning and Arrow stream times measure different operations. The operating system can serve these reads from its page cache.

### Warm reads and fresh connections

Each pair below gives p50 and p95 in milliseconds for the final 21 warm trials. The one-shot method constructs a window reader on an existing, extension-loaded connection. Reusing the bound relation for the five rows reduced median latency by 17% in the final run and 21% in the earlier run. For the empty window the reductions were 24% and 23% respectively. Each execution still consulted the pinned Iceberg metadata and took account of deletes. [Timing stages, engine profiles and filesystem access counts](clustered-windows.json)

| Rows | Data files, reference → window | Reference | One-shot reader | Existing reader, bind interval | Reuse bound interval |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 2 → 1 | 9.26 / 13.56 | 9.70 / 13.99 | 8.40 / 11.28 | 6.94 / 9.62 |
| 0 | 2 → 0 | 8.18 / 10.50 | 7.85 / 9.48 | 6.71 / 11.36 | 5.11 / 5.73 |

For the five-row read on an existing reader, median relation binding took 1.816 ms, submission through Arrow stream readiness took 6.055 ms and draining and closing took 0.652 ms. The corresponding empty-read medians were 1.567, 5.108 and 0.026 ms. DuckDB's separate five-row profile reported 1.130 ms of binding inside 1.194 ms of planning, 0.909 ms of optimization, 0.018 ms of physical planning and 1.304 ms in the scan operator. The empty scan operator reported 0.006 ms. Assembling the already-exported five rows with PyArrow took 1.4 µs at the median, or 1.0 µs for the empty table.

The relation bind opened the 15,745-byte metadata JSON once. Submission opened it again and read 32,332 bytes across three Avro files. Draining the stream recorded zero Iceberg metadata reads for both intervals. Reusing the relation eliminated the bind-phase JSON open. On the five-row case, independently replaying the warmed metadata operations took 12.0 µs for bind and 40.5 µs for submission at the median. These local replay costs exclude engine decoding, footer processing and Arrow export.

Five fresh in-memory databases per interval measured connection startup inside the same Python process with a warm filesystem. The harness closed each database after the first result and alternated interval order. The extension load occurred before specifying the window bounds. It accounted for the largest startup interval in both groups. With five samples the nearest-rank p95 is the slowest observation.

| Rows | Connect p50 ms | `LOAD iceberg` p50 ms | Reader setup p50 ms | First bind p50 ms | First read including bind p50 ms | Connect to full table p50 / p95 ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 16.60 | 486.08 | 2.13 | 2.13 | 11.92 | 521.99 / 613.79 |
| 0 | 14.78 | 376.99 | 1.98 | 1.98 | 20.12 | 477.38 / 516.37 |

## Reproduction

Use DuckDB 2.0.0, its Iceberg extension, PyArrow 24.0.0, PyIceberg 0.12.0 and the five checksum-verified Java dependencies listed in [the v3 procedure](README.md). From the repository root, specify an existing scratch directory and a new dataset output directory.

```sh
export ECSPECT_TEST_RUN="$scratch"
export ECSPECT_CLUSTER_BENCH_OUTPUT="$scratch/dataset"
cargo test --release --locked -p ecspect-sdk-core --features analytics --test native_cluster_workload \
  -- --ignored --exact export_cluster_workload
v3=migration/ocsf-1.10.0/historical-review/iceberg-read/v3
TMPDIR="$scratch" python -B "$v3/clustered_windows.py" "$jars" receipt.json \
  --dataset "$ECSPECT_CLUSTER_BENCH_OUTPUT" --repeats 21
```

Omit `--dataset` to reproduce just the historical two-file measurement. A second invocation rebuilds the v3 tables with new snapshot IDs for an independent timing sample. The retained receipt stores the earlier timings under `repeat_run`. The harness cleans its temporary tables and metadata after the run. The caller owns the generated SDK files and the receipt.
