# Reading a native ECSpect Parquet file through Iceberg v3

For the subsequent native Rust importer and full-event DuckDB reader, see the [native publication and window qualification](native-window.md).

The released Ursus importer accepts a five-row flat control and rejects the original nested ECSpect file. Apache Iceberg Java 1.12.0 can append that same file without rewriting a byte. DuckDB 2.0.0 reads every original value and can skip the other file when a query selects a primitive leaf. Selecting all columns changes file pruning on the same predicate.

## Scope and evidence

The input contains five historical-review findings, four top-level structures and 47 physical Parquet leaves. It retains all three ECSpect metadata keys and has no physical Iceberg field IDs. Its 9,620 bytes have SHA-256 `044926c18fd6efeb04e7cb14a7a0d354e74eced4f96a2c35dde647381678ba9d`. The control file is a PyArrow rewrite of the same records with only the timestamp changed by one second. The five original rows contain null lists, nonempty lists, nullable structures and the integer 9,007,199,254,740,993. They contain no defined empty list. This test measures value fidelity and file selection on two local files.

| Path | Observed result |
| --- | --- |
| Ursus `demo.flat` | `writer_target`, `prepare` and `commit` succeed. DuckDB returns all five expected timestamp/sequence pairs. |
| Ursus `demo.nested` | The second table in the same SQLite catalogue has four structures. Its writer target rejects the missing Polars field mapping. Preparing the byte-identical native Parquet fails with `expected a flat Parquet schema`. The table stays at zero snapshots and next row ID zero. PyIceberg 0.12.0 also rejects writing its v3 manifest. |
| Apache Java `HadoopTables` | An independent local v3 table registers the recursive name mapping. Java reads the Parquet footers using `ParquetUtil.fileMetrics` with full metrics on `@timestamp.value.text`. Field ID 9 records each file's exact timestamp. Two genuine v3 appends create row ID ranges 0–4 and 5–9. The test checks the Avro format version in every manifest and manifest list. |
| DuckDB `iceberg_scan` | The complete first snapshot returns five records identical to the native Parquet. The second returns all ten expected records. The script compares complete row multisets and separately checks the integer leaf. |
| PyIceberg reader | Its manifest planner selects exactly the required files for all four windows. Its Arrow reader turns the original `event.value.sequence.items` null into an empty list in all five rows. |

Both files have one row group. Each query applies the same half-open interval to the source string `@timestamp.value.text`. DuckDB's `EXPLAIN ANALYZE` reports these file and row-group counts.

| Time window (UTC) | Expected rows | PyIceberg planned files | DuckDB sequence leaf, files / groups | DuckDB all columns, files / groups |
| --- | ---: | ---: | ---: | ---: |
| 12:00:00–12:00:01 | 5 | 1 | 1 / 1 | 2 / 1 |
| 12:00:01–12:00:02 | 5 | 1 | 1 / 1 | 2 / 1 |
| 12:00:02–12:00:03 | 0 | 0 | 0 / 0 | 2 / 0 |
| 12:00:00–12:00:02 | 10 | 2 | 2 / 2 | 2 / 2 |

The leaf projection pushes the nested timestamp predicate down as a field path. The full projection expresses that predicate with nested `struct_extract` calls, opens both files and skips row groups outside the interval. The machine-readable result includes software versions, checksums, snapshot IDs and both query profiles. [Qualification receipt](v3-interop.json)

## Reproduce

Use x86-64 Linux, Python 3.12 and a JDK 21 with Java source-file mode. Place `v3_interop.py` and `NestedV3.java` together. Supply the original native Parquet and a path for the output receipt. The working catalogue, Java table, control file and optional downloaded JARs live in an automatically removed temporary directory.

The example below uses an isolated Python environment and the signed-in GitHub CLI for the Ursus release asset. Install the matching DuckDB Iceberg extension once or supply it in DuckDB's existing extension cache. Runtime downloads require access to the named distribution services. To retain downloaded JARs between runs, pass `--fetch-jars /path/to/cache`. The driver verifies each complete download before making it available there. Running the command again resumes with the first missing JAR. A checksum mismatch on a cached file stops the run and preserves its contents for inspection. For an offline replay, pass `--jars /path/to/verified-jars` with the five files listed in the receipt.

```bash
# Run in Bash from the directory containing the two drivers.
set -euo pipefail
fixture="$(realpath ../../finding-3dd586f1.parquet)"
receipt="$PWD/local-v3-interop.json"
scratch="$(mktemp -d)"
trap 'rm -rf -- "$scratch"' EXIT
uv venv --python 3.12 "$scratch/venv"
py="$scratch/venv/bin/python"
uv pip install --python "$py" 'pyiceberg[sql-sqlite,pyarrow]==0.12.0' 'pyarrow==24.0.0' 'duckdb==2.0.0'
"$py" -c 'import duckdb; duckdb.connect().execute("INSTALL iceberg")'
gh api -H 'Accept: application/octet-stream' repos/f1b0-gh/ursus/releases/assets/836767913 > "$scratch/ursus.tar.gz"
printf '%s  %s\n' be140fe5989eee7ab375e6377feff7bd529e91e6669b811c29668a2fe4215b6c "$scratch/ursus.tar.gz" | sha256sum --check
tar -xzf "$scratch/ursus.tar.gz" -C "$scratch" bin/ursus-iceberg-v3
"$py" v3_interop.py "$fixture" "$scratch/bin/ursus-iceberg-v3" "$receipt" --download-jars
```

The driver verifies the fixture, the extracted Ursus executable and each Maven JAR before use. Snapshot identifiers vary between runs. Java contributes the format writer and Parquet footer reader from the Apache Iceberg runtime JAR. The test runs one local JVM with a 256 MiB heap and one active processor. [Ursus release](https://github.com/f1b0-gh/ursus/releases/tag/ursus-page-v0.1.0) · [Apache Iceberg Java runtime](https://repo.maven.apache.org/maven2/org/apache/iceberg/iceberg-spark-runtime-3.5_2.12/1.12.0/)

## Native publication boundary

The executed Ursus release is `ursus-page-v0.1.0`, commit `6cdb6d3f7ae99db349a63b83abc8fe95ec4ec397`. An independent source review at Ursus main `e7254d196b60198eae4136077491e18c6162b845` on 2026-12-10 locates the same restrictions.

- Table creation generates a name mapping only when all top-level fields are primitive. The writer target verifies that mapping and admits a bounded set of nullable primitive field types. [Table creation](https://github.com/f1b0-gh/ursus/blob/e7254d196b60198eae4136077491e18c6162b845/tools/iceberg-v3/src/lib.rs#L87-L115) · [Writer target](https://github.com/f1b0-gh/ursus/blob/e7254d196b60198eae4136077491e18c6162b845/tools/iceberg-v3/src/publication/writer_target.rs#L43-L79)
- The footer validator rejects a descendant group. The importer then checks primitive fields and resolves IDs at the top level. [Footer gate](https://github.com/f1b0-gh/ursus/blob/e7254d196b60198eae4136077491e18c6162b845/tools/iceberg-v3/src/import/compact.rs#L37-L49) · [Import checks](https://github.com/f1b0-gh/ursus/blob/e7254d196b60198eae4136077491e18c6162b845/tools/iceberg-v3/src/import.rs#L132-L201)
- The metrics collector selects top-level primitives and expects a single path component and one physical value per table row. [Metrics policy](https://github.com/f1b0-gh/ursus/blob/e7254d196b60198eae4136077491e18c6162b845/tools/iceberg-v3/src/import/metrics.rs#L26-L56) · [Footer metrics](https://github.com/f1b0-gh/ursus/blob/e7254d196b60198eae4136077491e18c6162b845/tools/iceberg-v3/src/import/metrics.rs#L112-L140)
