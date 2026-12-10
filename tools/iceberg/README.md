# Read a full ECSpect event window

`window_read.py` returns the complete nested rows in a half-open interval of `@timestamp.value.text`. Supply a versioned Iceberg metadata JSON location, its snapshot ID, an inclusive start and an exclusive end. Use fixed-width whole-second UTC text for chronological windows on the Ursus timestamp profile.

```sh
python tools/iceberg/window_read.py "$metadata" "$snapshot_id" \
  2026-11-20T12:00:00Z 2026-11-20T12:01:00Z > findings.arrow
```

The command writes an Arrow IPC stream. Add `--profile` to print the number of rows, data files opened and row groups scanned. The qualified environment uses DuckDB 2.0.0, its Iceberg extension and PyArrow 24.0.0. Install the matching Iceberg extension with `INSTALL iceberg` in DuckDB.

For repeated windows, create one `WindowReader(connection, metadata, snapshot_id)` and call `read(start, end)` on it. Use the same connection that already has permission to read the table. The reader binds the shape of the timestamp struct once. The scan uses the pinned Iceberg snapshot, its manifests and its delete files. DuckDB can skip files when their bounds exclude the window. A row inside a retained file still has to satisfy the predicate.

[Native publication and read measurements](../../migration/ocsf-1.10.0/historical-review/iceberg-read/v3/native-window.md)
