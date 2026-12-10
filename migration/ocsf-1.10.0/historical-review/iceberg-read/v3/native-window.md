# Native v3 publication and full-event windows

The qualification submits the unchanged five-row SDK Parquet file to a local Ursus SQL catalog through `create`, `prepare` and `commit`. It appends a second file through the same protocol. The second file spans two seconds and contains a true empty list. The original contains null lists and an integer of 9,007,199,254,740,993. Both snapshots must remain readable after the second commit. Preparation keeps the old head visible, and retrying a commit returns its original receipt.

The reference query reads all columns with a timestamp predicate through DuckDB's `iceberg_scan`. The window reader projects the children of the timestamp structures explicitly. A matching timestamp text implies both parent structs are present, so the complete event can be reconstructed without changing their nullability for any selected row. The same Iceberg scan applies the predicate, snapshot schema and deletes. The tests compare exact rows including duplicate multiplicity and profile the number of files opened by the operator.

## Local result

DuckDB 2.0.0, one thread, 15 warm trials per method, 65,536 nested events in eight files. The inputs occupy 356,528 compressed bytes. Times are medians in milliseconds on a shared workstation.

| Window | Rows | Files opened, reference → window | Reference | Reused reader | One-shot reader |
| --- | ---: | ---: | ---: | ---: | ---: |
| Outside the snapshot | 0 | 8 → 0 | 22.56 | 10.02 | 11.94 |
| One file | 8,192 | 8 → 1 | 41.25 | 26.90 | 30.00 |
| Full interval | 65,536 | 8 → 8 | 124.75 | 127.04 | 138.99 |

The one-file window cut median latency by 35% with a reused reader. For the full interval the reader opened all eight files and took 2.28 ms longer than the reference. On the original five-row window the data reader opened one of two files, with 30.11 ms against 27.51 ms for the reference. Fixed query costs matter on small inputs. [Machine-readable measurements](native-window.json)

## Reproduce

The measured Ursus source is commit `cd12b970b5719258c4dde8f828c312de7262c61c`. Build it with `cargo build --locked --manifest-path tools/iceberg-v3/Cargo.toml --bin ursus-iceberg-v3`. Use DuckDB 2.0.0 with its matching Iceberg extension, PyArrow 24.0.0 and PyIceberg 0.12.0 with SQLite and Arrow support. From this directory run the following command with a writable receipt path.

```sh
python -B native_window.py "$URSUS_ICEBERG_V3_BIN" receipt.json --repeats 15
```

The timing includes query execution and materialization as an Arrow table on a local filesystem with one DuckDB thread. The two-file checks compare every returned event with the source. The eight-file check groups full events with their multiplicities and compares both readers. Each file in that check contains 8,192 rows derived from the historical fixture at one UTC instant. The benchmark warms both queries, rotates their order and records medians. A reused reader binds the schema once per snapshot. One-shot timings include that binding for every read.

The standalone reader regression also creates a v3 table with Apache Iceberg Java 1.12.0, adds a nested field, and commits a Puffin deletion vector. It checks matching rows on three snapshots and repeats selective reads with unrelated files physically unavailable. Supply the verified JARs described in the [historical v3 procedure](README.md) to enable those cases.

```sh
ECSPECT_ICEBERG_JARS="$jars" python -B -m unittest discover -s tools/iceberg -v
```

Run the test command from the ECSpect repository root. [Window reader](../../../../../tools/iceberg/README.md)
