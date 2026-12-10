# Reading ECSpect finding data from Iceberg

This benchmark compares a native nested dataset with a reversible projection to flat primitive columns. It measures read cost on the checked-in, five-event historical-review fixture. The generator expands five synthetic findings into a controlled physical workload. It adds two occasional physical controls for a null parent, null versus empty lists, duplicate list elements and the signed 64-bit endpoints. It assigns an occurrence ID and a distinct UTC timestamp in the original timestamp text slot. This distribution and its compressibility describe the fixture.

The benchmark tables are **derived analytical projections**. Even the nested case adds an occurrence ID and rewrites the fixture's rows against an Iceberg-registered schema. The ECSpect SDK file writer uses Zstandard, PLAIN encoding with dictionaries disabled, bounded batch/column/page sizes and statistics, and the descriptor, selection and layout metadata keys. Here PyArrow enables dictionary encoding, writes its standard column statistics and records the Iceberg field IDs. The source fixture remains the canonical SDK file. ECSpect SDK admission and reconstruction of these generated table files have not been qualified.

[Measured latencies, read volume and reader compatibility](RESULTS.md)

## Reproduce

Use Python 3.12 with PyArrow 24.0.0, PyIceberg 0.12.0, SQLAlchemy 2.1.10, NumPy 2.5.5 and DuckDB 2.0.0. Install the matching signed DuckDB `avro` and `iceberg` extensions in the reader's extension cache first, or pass their directory with `--runtime`. Both drivers run offline once the dependencies and fixture are present.

```sh
python prepare.py path/to/finding-3dd586f1.parquet /tmp/ecspect-iceberg-read
python read.py /tmp/ecspect-iceberg-read result.json --threads 2 --repeats 7
```

Choose a fresh workspace for each generation. The SQL catalogue and manifests contain absolute file URIs. Reading the tables on another machine requires mounting the generated workspace at its original path. The reader opens each head and historical snapshot by its pinned ID and metadata path. The SQLite catalogue creates the registrations during preparation. Its restart guarantees are covered separately by ECSpect's native SQL-host test.

## Data layout and queries

- The nested table contains all four original root structs with the 47 physical Parquet leaves and one occurrence ID. The flat parent table has one primitive column per scalar, a Boolean validity flag per optional struct and a nullable length per list. The flat child table stores occurrence ID, list ID, position and typed string or signed integer and token fields. Null length denotes an undefined list. Zero denotes an empty list. A full logical read joins and orders the children before restoring the original structs and lists. A caller publishing these as two tables must separately coordinate their snapshots.
- Each layout uses unpartitioned Iceberg v2 tables with IDs assigned from its registered schema, two snapshots, Zstandard level 3, 32,768 parent rows per file and row groups of 4,096. Sorted and shuffled layouts have identical logical input. Shuffling uses NumPy seed 10873. Child records use the same parent file ranges and row-group bound. The fixture uses an unpartitioned table to isolate the effect of row order.
- The projection reads occurrence ID, exact signed score, decimal fallback and Unicode risk detail. The time query reads those same fields for a narrow half-open interval using the actual timestamp text column. The full logical read hashes every reconstructed root for every occurrence. Each query also counts the selected rows. The expected full checksum agrees across both layouts and both physical orders. A Python oracle independently checks complete reconstructed sample rows including all original and control patterns.
- Each pair uses a fresh DuckDB connection for both scans, disables its external file cache, and times execution through fetching the aggregate. Before the first scan the driver syncs and requests eviction of only the fixture files. The immediate second scan can reuse the OS cache. Filesystem read bytes accompany the timings so an eviction request is distinguishable from measured disk I/O. The randomized cell order and alternating first model keep the two layouts paired within each repetition. Both use the same reader thread limit.
- DuckDB profiling and Parquet footer eligibility are computed outside the timed interval. The profiling output identifies the actual row groups scanned and reported files per operator. DuckDB's `EXPLAIN (ANALYZE, FORMAT JSON)` reports `io.total_bytes_read` for the whole query. This measures bytes accounted to the reader. Timed samples separately record the Linux process's `/proc/self/io:read_bytes` delta, which reflects storage-layer reads charged to the process and may stay at zero when data are cached. Candidate files identified from footer min/max values are a separate measurement. The measured queries run through DuckDB's Iceberg reader; direct file scans, remote object storage and other readers are outside this run.

## Optional UTC access column

```sh
python time_access.py prepare /tmp/ecspect-iceberg-read /tmp/ecspect-utc-access
python time_access.py read /tmp/ecspect-iceberg-read /tmp/ecspect-utc-access \
  --output time-result.json --threads 2 --repeats 7
```

This separate case adds an optional top-level Iceberg timestamp with timezone (`event_time_us`) to each native table. It assigns the new ID through Iceberg schema evolution before the first append and preserves the original field IDs. It parses every UTC timestamp from its native text, checks it against the occurrence's expected epoch microseconds and compares all compressed column chunks common to the old and new files. It reopens both snapshots, verifies the full original row hash, and runs the same half-open range through three predicates across the original and augmented tables. The extra column has no write or retention qualification. The conversion applies to the canonical, exactly microsecond-representable UTC strings in this fixture.

## Original timestamp and exact manifest bounds

```sh
python manifest_bounds.py /tmp/ecspect-iceberg-read /tmp/ecspect-nested-bounds manifest-bounds.json
python time_access.py read /tmp/ecspect-iceberg-read /tmp/ecspect-utc-access \
  --bounds /tmp/ecspect-nested-bounds --output bounds-time.json --threads 2 --repeats 7
```

This control reuses every existing nested Parquet file by URI. It checks their SHA-256 values before and after registration in isolated comparison tables. The property control creates a table with `write.metadata.metrics.column.@timestamp.value.text=full` and uses PyIceberg's normal `add_files` path. The exact-bounds control resolves the timestamp's Iceberg field ID from the registered schema, checks Parquet row-group min/max against all source values in each file, keeps the original descriptor metrics and supplies the verified UTF-8 limits to a new Iceberg manifest. It performs two normal append transactions per table. In this fixed UTC corpus, the chronological and string orders agree.

The control reopens the manifests, records each file's bounds, and runs an actual DuckDB Iceberg scan and the PyIceberg file planner. At every file boundary, the reader compares all returned occurrence IDs with the independent expected interval. The test includes a single point at each extreme, a crossing interval, an empty range, ranges entirely outside the dataset and full coverage. The complete scan uses the source-text half-open predicate throughout. The test refers to a local unpartitioned v2 warehouse and to the named reader versions. Publishing these metrics with the production writer requires reproducing those checks against its registered schema and supported source representations. [Iceberg file-level bounds](https://iceberg.apache.org/spec/#field-level-metrics-and-statistics)

## Read the unchanged SDK file

The frozen historical file has no Iceberg field IDs. The probe registers a v2 name mapping and records verified bounds under the timestamp field ID assigned by that table. It compares all five native rows through both readers and verifies the original file digest after the scan. Run from this directory with the matching DuckDB extensions installed. [Reader comparison](original-file.json)

```sh
python original_file.py ../finding-3dd586f1.parquet original-file.json
```
