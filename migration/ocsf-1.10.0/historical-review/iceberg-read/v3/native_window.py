#!/usr/bin/env python3
"""Qualify native v3 append and full-event window reads against the frozen SDK file."""

import argparse
import hashlib
import json
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path
from tempfile import TemporaryDirectory

import duckdb
import pyarrow as pa
import pyarrow.parquet as pq
import pyiceberg
from pyiceberg.io.pyarrow import _pyarrow_to_schema_without_ids
from pyiceberg.schema import assign_fresh_schema_ids
from pyiceberg.table import StaticTable

from v3_interop import FIELD, FIXTURE, T0, T1, T2, T3, local, row_bag, sha

sys.path.insert(0, str(Path(__file__).resolve().parents[5] / "tools" / "iceberg"))
from window_read import WindowReader


BASELINE = ('SELECT * FROM iceberg_scan(?, snapshot_from_id=?) '
            'WHERE "@timestamp"."value"."text" >= ? AND "@timestamp"."value"."text" < ?')


def catalog(directory, binary, table_name):
    warehouse = directory / "warehouse"
    warehouse.mkdir(exist_ok=True)
    env = {"URSUS_ICEBERG_WAREHOUSE": str(warehouse),
           "URSUS_ICEBERG_SQL_URI": f"sqlite://{directory}/catalog.db?mode=rwc",
           "URSUS_ICEBERG_CATALOG": "local"}

    def request(action, **fields):
        payload = {"action": action, "identifier": ["demo", table_name], **fields}
        run = subprocess.run([binary], input=json.dumps(payload), env=env, text=True,
                             capture_output=True, timeout=60)
        if run.returncode:
            raise RuntimeError(f"{action} failed: {run.stderr.strip()}")
        return json.loads(run.stdout)

    return request


def create(request, original):
    schema = assign_fresh_schema_ids(_pyarrow_to_schema_without_ids(original.schema_arrow))
    head = request("create", schema=schema.model_dump(by_alias=True),
                   properties={f"write.metadata.metrics.column.{FIELD}": "full"})
    assert head["format_version"] == 3 and head["snapshot_id"] is None
    data = local(head["location"]) / "data"
    data.mkdir(exist_ok=True)
    return head, data


def publish(directory, binary, fixture, original):
    request = catalog(directory, binary, "findings")
    head, data = create(request, original)
    native = data / "native.parquet"
    shutil.copyfile(fixture, native)
    assert sha(native) == FIXTURE

    control = data / "shifted.parquet"
    shifted = original.read().to_pylist()
    for i, row in enumerate(shifted):
        row["@timestamp"]["value"]["text"] = T1 if i < 3 else T2
    # Native presence tag 3 selects the list arm, which distinguishes [] from null.
    shifted[0]["event"]["value"]["sequence"] = {"state": 3, "value": None, "items": []}
    pq.write_table(pa.Table.from_pylist(shifted, schema=original.schema_arrow), control,
                   compression="zstd", store_schema=False, row_group_size=3)
    assert pq.read_table(control).to_pylist() == shifted
    snapshots = []
    for path in (native, control):
        ticket = request("prepare", table_uuid=head["table_uuid"], base_metadata=head["base_metadata"],
                         operation=sha(path), files=[path.as_uri()])
        assert request("inspect")["snapshot_id"] == head["snapshot_id"]
        receipt = request("commit", ticket=ticket)
        assert request("commit", ticket=ticket) == receipt
        assert receipt["first_row_id"] == len(snapshots) * 5 and receipt["added_rows"] == 5
        head = request("inspect")
        assert head["snapshot_id"] == receipt["snapshot_id"]
        snapshots.append(head["snapshot_id"])
    assert head["next_row_id"] == 10
    table = StaticTable.from_metadata(head["base_metadata"])
    assert table.format_version == 3 and table.name_mapping() is not None
    assert [s.snapshot_id for s in table.snapshots()] == snapshots
    field_id = table.schema().find_field(FIELD).field_id
    intervals = {}
    for task in table.scan(snapshot_id=snapshots[-1]).plan_files():
        desc = task.file
        intervals[local(desc.file_path).name] = [desc.lower_bounds[field_id].decode(),
                                                  desc.upper_bounds[field_id].decode()]
    assert intervals == {"native.parquet": [T0, T0], "shifted.parquet": [T1, T2]}
    assert sha(native) == sha(fixture) == FIXTURE
    return head["base_metadata"], snapshots, shifted, {"metric_field_id": field_id, "bounds": intervals,
            "first_row_ids": [s.first_row_id for s in table.snapshots()],
            "next_row_id": head["next_row_id"], "native_sha256": FIXTURE}


def full_profile(db, args):
    raw = db.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + BASELINE, args).fetchone()[1]
    pending = list(json.loads(raw)["operator"])
    files = 0
    while pending:
        node = pending.pop()
        pending.extend(node.get("children", []))
        if node["type"] == "TABLE_SCAN":
            assert node["extra_info"]["Function"] == "ICEBERG_SCAN"
            files += int(node["extra_info"]["Total Files Read"])
    return files


def measure(db, metadata, sid, lo, hi, wanted, needed, repeats):
    args = [metadata, sid, lo, hi]

    def baseline():
        return db.sql(BASELINE, params=args).to_arrow_table()

    reader = WindowReader(db, metadata, sid)

    def optimized():
        return reader.read(lo, hi)

    expected = row_bag(wanted)
    assert row_bag(baseline().to_pylist()) == row_bag(optimized().to_pylist()) == expected
    profile = reader.profile(lo, hi)
    assert profile["files_opened"] == needed, (args, profile, needed)
    samples = {"full": [], "window": []}
    for i in range(repeats):
        order = [("full", baseline), ("window", optimized)]
        for label, fn in order[::1 if i % 2 == 0 else -1]:
            start = time.perf_counter_ns()
            result = fn()
            samples[label].append((time.perf_counter_ns() - start) / 1e6)
            assert result.num_rows == len(wanted)
    return {"start": lo, "end_exclusive": hi, "rows": len(wanted),
            "baseline_files_opened": full_profile(db, args), "window_files_opened": needed,
            "window_row_groups": profile["row_groups_scanned"],
            "median_ms": {key: round(statistics.median(vals), 3) for key, vals in samples.items()}}


def distinct_events(db, table):
    """Count complete event values, keeping duplicate multiplicity without expanding them in Python."""
    return row_bag(db.from_arrow(table).query(
        "events", "SELECT *, count(*) AS occurrences FROM events GROUP BY ALL"
    ).to_arrow_table().to_pylist())


def measure_scale(directory, binary, original, db, rows_per_file, repeats):
    request = catalog(directory, binary, "scale")
    head, data = create(request, original)
    paths = []
    instants = [f"2026-11-20T12:00:0{i}Z" for i in range(9)]
    for i, instant in enumerate(instants[:-1]):
        rows = original.read().to_pylist()
        for row in rows:
            row["@timestamp"]["value"]["text"] = instant
        template = pa.Table.from_pylist(rows, schema=original.schema_arrow)
        indices = pa.array([r % len(rows) for r in range(rows_per_file)], type=pa.int32())
        path = data / f"part-{i}.parquet"
        pq.write_table(template.take(indices), path, row_group_size=2048, store_schema=False,
                       compression="zstd")
        paths.append(path)
    operation = hashlib.sha256("".join(sha(path) for path in paths).encode()).hexdigest()
    ticket = request("prepare", table_uuid=head["table_uuid"], base_metadata=head["base_metadata"],
                     operation=operation, files=[path.as_uri() for path in paths])
    assert request("commit", ticket=ticket)["added_rows"] == rows_per_file * len(paths)
    end = request("inspect")
    args = [end["base_metadata"], end["snapshot_id"]]
    bind_start = time.perf_counter_ns()
    reader = WindowReader(db, *args)
    bind_ms = (time.perf_counter_ns() - bind_start) / 1e6
    checks = {}
    for label, lo, hi, needed in (("outside", instants[8], "2026-11-20T12:00:09Z", 0),
                                  ("one", instants[2], instants[3], 1),
                                  ("all", instants[0], instants[8], 8)):
        params = [*args, lo, hi]

        def full():
            return db.sql(BASELINE, params=params).to_arrow_table()

        def window():
            return reader.read(lo, hi)

        def one_shot():
            return WindowReader(db, *args).read(lo, hi)

        assert distinct_events(db, full()) == distinct_events(db, window())
        profile = reader.profile(lo, hi)
        assert profile["files_opened"] == needed and profile["rows"] == needed * rows_per_file
        samples = {"full": [], "window": [], "window_one_shot": []}
        methods = [("full", full), ("window", window), ("window_one_shot", one_shot)]
        for trial in range(repeats):
            offset = trial % len(methods)
            for name, run in methods[offset:] + methods[:offset]:
                start = time.perf_counter_ns()
                result = run()
                samples[name].append((time.perf_counter_ns() - start) / 1e6)
                assert result.num_rows == needed * rows_per_file
                del result
        checks[label] = {"baseline_files_opened": full_profile(db, params),
                         "window_files_opened": needed, "rows": profile["rows"],
                         "median_ms": {k: round(statistics.median(v), 3) for k, v in samples.items()}}
    return {"files": len(paths), "rows_per_file": rows_per_file,
            "compressed_bytes": sum(p.stat().st_size for p in paths),
            "reader_bind_ms": round(bind_ms, 3), "windows": checks}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ursus_publisher", type=Path)
    parser.add_argument("receipt", type=Path)
    parser.add_argument("--repeats", type=int, default=15)
    parser.add_argument("--scale-rows-per-file", type=int, default=8192)
    args = parser.parse_args()
    if args.repeats < 1:
        parser.error("--repeats must be positive")
    if not 1 <= args.scale_rows_per_file <= 32768:
        parser.error("--scale-rows-per-file must be between 1 and 32768")
    fixture = Path(__file__).resolve().parents[2] / "finding-3dd586f1.parquet"
    binary = args.ursus_publisher.resolve(strict=True)
    assert sha(fixture) == FIXTURE
    original = pq.ParquetFile(fixture)
    native = original.read().to_pylist()
    assert len(native) == 5 and original.metadata.num_columns == 47
    assert native[0]["event"]["value"]["sequence"]["value"]["value"] == 9007199254740993
    with TemporaryDirectory(prefix="native-window-") as temp, duckdb.connect() as db:
        db.execute("LOAD iceberg")
        db.execute("SET threads=1")
        db.execute("SET temp_directory = ?", [str(Path(temp) / "duckdb-spill")])
        metadata, (old, cur), shifted, publication = publish(Path(temp), binary, fixture, original)
        windows = {}
        for label, sid, lo, hi, wanted, needed in (
            ("native_only", cur, T0, T1, native, 1),
            ("shifted_lower", cur, T1, T2, shifted[:3], 1),
            ("shifted_upper", cur, T2, T3, shifted[3:], 1),
            ("outside", cur, T3, "2026-11-20T12:00:04Z", [], 0),
            ("both", cur, T0, T3, native + shifted, 2),
            ("first_snapshot", old, T0, T3, native, 1),
            ("absent_in_first", old, T1, T3, [], 0),
        ):
            windows[label] = measure(db, metadata, sid, lo, hi, wanted, needed, args.repeats)
        scale = measure_scale(Path(temp), binary, original, db, args.scale_rows_per_file, args.repeats)
    result = {"scale": scale, "versions": {"duckdb": duckdb.__version__, "pyarrow": pa.__version__,
                           "pyiceberg": pyiceberg.__version__, "ursus_binary_sha256": sha(binary)},
              "publication": publication, "threads": 1, "warm_repeats_per_method": args.repeats,
              "windows": windows}
    args.receipt.write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
