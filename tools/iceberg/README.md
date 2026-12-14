# Read a full ECSpect event window

`window_read.py` returns the complete nested rows in a half-open interval of `@timestamp.value.text`. Supply a versioned Iceberg metadata JSON location, its snapshot ID, an inclusive start and an exclusive end. Use fixed-width whole-second UTC text for chronological windows on the Ursus timestamp profile.

```sh
python tools/iceberg/window_read.py "$metadata" "$snapshot_id" \
  2026-11-20T12:00:00Z 2026-11-20T12:01:00Z > findings.arrow
```

The command writes an Arrow IPC stream. Add `--profile` to print the number of rows, data files opened and row groups scanned. The qualified environment uses DuckDB 2.0.0, its Iceberg extension and PyArrow 24.0.0. Install the matching Iceberg extension with `INSTALL iceberg` in DuckDB.

For repeated windows, create one `WindowReader(connection, metadata, snapshot_id)` and call `read(start, end)` on it. Use the same connection that already has permission to read the table. The reader binds the shape of the timestamp struct once. The scan uses the pinned Iceberg snapshot, its manifests and its delete files. DuckDB can skip files when their bounds exclude the window. A row inside a retained file still has to satisfy the predicate.

[Native publication and read measurements](../../migration/ocsf-1.10.0/historical-review/iceberg-read/v3/native-window.md)

For several reads of the **same bounds** on that snapshot, bind the window once. Each call to `to_arrow_reader()` executes the Iceberg scan on the original connection and returns a fresh Arrow stream. Keep the connection open while the stream is in use.

```python
reader = WindowReader(connection, metadata, snapshot_id)
window = reader.prepare(start, end)
with window.to_arrow_reader() as batches:
    for batch in batches:
        consume(batch)
```

A different interval needs its own `prepare(start, end)` call. `read()` and `batches()` include this step for callers reading each interval once. [Clustered files and small-window timings](../../migration/ocsf-1.10.0/historical-review/iceberg-read/v3/clustered-windows.md)

For a detector with known field dependencies, `reader.read_matched(start, end, fields, evaluate)` projects only the named scalar leaves and the Iceberg v3 lineage ID for the first pass. Return an Arrow Boolean mask per batch. The second pass retrieves complete rows by their selected lineage IDs through the same snapshot and time predicate. This preserves duplicates even when two events have identical values. Include the native presence tag in the detector's inputs whenever missing and null have different meanings. The analytical reader requires the caller's authorized DuckDB connection.

```python
import pyarrow.compute as pc

events = reader.read_matched(start, end,
    {"sequence": ("event", "value", "sequence", "value", "value")},
    lambda batch: pc.greater(batch["sequence"], 1000))
```
