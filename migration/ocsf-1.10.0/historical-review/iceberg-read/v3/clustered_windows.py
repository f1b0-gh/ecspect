#!/usr/bin/env python3
"""Compare committed SDK layouts and split DuckDB cost on small full-event windows."""

import argparse
from collections import Counter
from datetime import datetime, timedelta, timezone
import hashlib
import json
import os
from math import ceil
from pathlib import Path
import platform
import statistics
import subprocess
from tempfile import TemporaryDirectory
from time import perf_counter_ns

import duckdb
import pyarrow as pa
import pyarrow.parquet as pq
import pyiceberg
from pyiceberg.io.pyarrow import _pyarrow_to_schema_without_ids
from pyiceberg.schema import assign_fresh_schema_ids

from matched_window_bench import compare as compare_matched
from native_window import BASELINE, WindowReader
from v3_interop import FIXTURE, T0, T1, T2, T3, classpath, row_bag, sha
from window_io import metadata_io


HERE = Path(__file__).resolve().parent
EPOCH = datetime(2026, 1, 1, tzinfo=timezone.utc)


def instant(seconds):
    return (EPOCH + timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%SZ")


def publish(work, jars, batches):
    first = batches[0]
    path = next(first.glob("*.parquet")) if first.is_dir() else first
    schema = assign_fresh_schema_ids(_pyarrow_to_schema_without_ids(pq.read_schema(path)))
    schema_file = work / "schema.json"
    schema_file.write_text(schema.model_dump_json(by_alias=True))
    table = work / "table"
    run = subprocess.run(["java", "-XX:ActiveProcessorCount=1", "-Xmx256m", "-cp", jars, HERE / "NestedV3.java",
                          schema_file, table, *batches], check=True, stdout=subprocess.PIPE, text=True, timeout=180)
    snapshots = [int(line.split("\t")[3]) for line in run.stdout.splitlines()]
    metadata = table / f"metadata/v{len(batches) + 1}.metadata.json"
    recorded = json.loads(metadata.read_text())
    assert recorded["format-version"] == 3
    assert snapshots == [snapshot["snapshot-id"] for snapshot in recorded["snapshots"]]
    return metadata, snapshots


def quantiles(ns):
    return {"p50": round(statistics.median(ns) / 1e6, 3),
            "p95": round(sorted(ns)[ceil(0.95 * len(ns)) - 1] / 1e6, 3)}


def read(relation_factory):
    start = perf_counter_ns()
    relation = relation_factory()
    bound = perf_counter_ns()
    with relation.to_arrow_reader() as stream:
        ready = perf_counter_ns()
        table = stream.read_all()
    end = perf_counter_ns()
    return table, {"relation": bound - start, "submit_to_reader": ready - bound,
                   "drain_close": end - ready, "total": end - start}


def resident_arrow(relation, repeats):
    with relation.to_arrow_reader() as stream:
        schema = stream.schema
        batches = list(stream)
    samples = []
    for trial in range(repeats + 1):
        start = perf_counter_ns()
        with pa.RecordBatchReader.from_batches(schema, batches) as stream:
            table = stream.read_all()
        elapsed = perf_counter_ns() - start
        if trial:
            samples.append(elapsed)
    return {"record_batches": len(batches), "rows": table.num_rows,
            "p50_us": round(statistics.median(samples) / 1000, 1),
            "p95_us": round(sorted(samples)[ceil(len(samples) * 0.95) - 1] / 1000, 1)}


def engine_profile(db, query, params):
    raw = json.loads(db.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + query, params).fetchone()[1])
    pending = list(raw["operator"])
    files = 0
    scan_ms = 0
    while pending:
        node = pending.pop()
        pending.extend(node.get("children", []))
        if node["type"] == "TABLE_SCAN":
            assert node["extra_info"]["Function"] == "ICEBERG_SCAN"
            files += int(node["extra_info"]["Total Files Read"])
            scan_ms += node["timing"] * 1000
    return {"files_opened": files, "row_groups": raw["query"]["total_row_groups_scanned"],
            "binding_ms": round(raw["planner"]["binding_time"] * 1000, 3),
            "planner_ms": round(raw["planner"]["total_time"] * 1000, 3),
            "optimizer_ms": round(raw["optimizer"]["total_time"] * 1000, 3),
            "physical_planner_ms": round(raw["physical_planner"]["total_time"] * 1000, 3),
            "scan_operator_ms": round(scan_ms, 3)}


def filtered_rows(files, lo, hi):
    bag = Counter()
    intersecting = 0
    for path in files:
        rows = pq.ParquetFile(path).read().to_pylist()
        stamps = [r["@timestamp"]["value"]["text"] for r in rows]
        if min(stamps) < hi and lo <= max(stamps):
            intersecting += 1
            bag.update(row_bag(row for row, stamp in zip(rows, stamps, strict=True) if lo <= stamp < hi))
    return bag, intersecting


def qualify_snapshot(db, metadata, sid, files):
    # Compare complete event values and multiplicities against the physical SDK rows on each snapshot.
    source = Counter()
    for path in files:
        source.update(row_bag(pq.ParquetFile(path).read().to_pylist()))
    actual = Counter()
    scan = db.sql("SELECT * FROM iceberg_scan(?, snapshot_from_id=?)", params=[str(metadata), sid])
    with scan.to_arrow_reader(batch_size=1024) as batches:
        for batch in batches:
            actual.update(row_bag(batch.to_pylist()))
    assert actual == source
    return {"snapshot_id": sid, "source_files": len(files), "rows": source.total(),
            "distinct_events": len(source)}, source


def benchmark(db, pins, lo, hi, repeats, *, detail=False):
    # Interleave both layouts and all methods so changes in machine load affect each one.
    methods = []
    output = {}
    common = None
    for label, (metadata, sid, files) in pins.items():
        expected, intersections = filtered_rows(files, lo, hi)
        if common is not None:
            assert expected == common
        common = expected
        params = [str(metadata), sid, lo, hi]
        reader = WindowReader(db, metadata, sid)
        bound = reader.prepare(lo, hi)
        def ref(params=params):
            return db.sql(BASELINE, params=params)

        queries = {"reference": ref, "window": lambda r=reader: r.prepare(lo, hi), "prepared": lambda r=bound: r}
        if detail:
            queries["one_shot"] = lambda pin=metadata, snapshot=sid: WindowReader(db, pin, snapshot).prepare(lo, hi)
        profiles = {"reference": engine_profile(db, BASELINE, params),
                    "window": engine_profile(db, reader._query, params)}
        assert profiles["window"]["files_opened"] == intersections
        ref_schema = ref().to_arrow_table().schema
        result = {"rows": expected.total(), "reference_files": profiles["reference"]["files_opened"],
                  "window_files": intersections, "window_row_groups": profiles["window"]["row_groups"], "ms": {}}
        if detail:
            result["explain_analyze"] = profiles["window"]
            result["resident_arrow_assembly"] = resident_arrow(bound, repeats)
            result["stages_ms"] = {}
        output[label] = result
        for name, run in queries.items():
            table, _ = read(run)
            assert table.schema == ref_schema and row_bag(table.to_pylist()) == expected
            methods.append((name, run, result, []))
    for i in range(repeats):
        # Alternate traversal direction as well as the first method.
        sequence = methods[i % len(methods):] + methods[:i % len(methods)]
        for name, run, result, samples in sequence[::1 if i % 2 == 0 else -1]:
            table, durations = read(run)
            assert table.num_rows == result["rows"]
            samples.append(durations)
    for name, run, result, samples in methods:
        result["ms"][name] = quantiles([s["total"] for s in samples])
        if detail:
            result["stages_ms"][name] = {k: quantiles([s[k] for s in samples]) for k in samples[0] if k != "total"}
    return output


def measure_layouts(db, work, jars, dataset, repeats):
    layouts = {}
    phases = {"initial": {}, "after_late": {}}
    source_bags = {}
    for layout in ("arrival", "clustered"):
        folder = work / layout
        folder.mkdir()
        batches = [dataset / layout / batch for batch in ("initial", "late")]
        metadata, (early, late) = publish(folder, jars, batches)
        files = []
        layouts[layout] = {}
        for phase, batch, sid in zip(phases, batches, (early, late), strict=True):
            files = [*files, *sorted(batch.glob("*.parquet"))]
            phases[phase][layout] = metadata, sid, files
            summary, source = qualify_snapshot(db, metadata, sid, files)
            expected_files = 32 if phase == "initial" else 34
            assert len(files) == expected_files and summary["rows"] == expected_files * 1024
            entries = [f"{sha(path)}  {path.relative_to(dataset / layout)}\n" for path in files]
            summary["file_manifest_sha256"] = hashlib.sha256("".join(entries).encode()).hexdigest()
            if layout == "arrival":
                source_bags[phase] = source
            else:
                assert source == source_bags.pop(phase)
            layouts[layout][phase] = summary
    windows = {}
    for phase, label, lo, hi, count in [("initial", "before_late", 16384, 16385, 1), ("after_late", "one", 1, 2, 1),
                                        ("after_late", "with_late", 16384, 16385, 2),
                                        ("after_late", "range", 1024, 1280, 272),
                                        ("after_late", "outside", 32768, 32769, 0)]:
        cases = benchmark(db, phases[phase], instant(lo), instant(hi), repeats)
        assert all(result["rows"] == count for result in cases.values())
        windows[label] = {"start": instant(lo), "end_exclusive": instant(hi), "layouts": cases}
    metadata, sid, _ = phases["after_late"]["clustered"]
    matched = compare_matched(db, metadata, sid, instant(0), instant(32768), 34816, min(7, repeats))
    return {"snapshots": layouts, "windows": windows, "matched_events": matched}


def fresh_connections(metadata, snapshot, windows, files, repeats):
    expected = {name: filtered_rows(files, lo, hi)[0] for name, lo, hi in windows}
    samples = {name: [] for name, _, _ in windows}
    for i in range(repeats):
        for name, lo, hi in windows[::1 if i % 2 == 0 else -1]:
            start = perf_counter_ns()
            with duckdb.connect(config={"threads": "1"}) as fresh:
                connected = perf_counter_ns()
                fresh.execute("LOAD iceberg")
                loaded = perf_counter_ns()
                reader = WindowReader(fresh, metadata, snapshot)
                initialized = perf_counter_ns()
                table, stages = read(lambda: reader.prepare(lo, hi))
                end = perf_counter_ns()
            assert row_bag(table.to_pylist()) == expected[name]
            samples[name].append({"connect": connected - start, "load_iceberg": loaded - connected,
                                  "reader_setup": initialized - loaded, "first_bind": stages["relation"],
                                  "submit_to_reader": stages["submit_to_reader"], "drain_close": stages["drain_close"],
                                  "first_read": end - initialized, "connect_to_full_table": end - start})
    return {"repeats": repeats, "ms": {name: {stage: quantiles([t[stage] for t in trials])
            for stage in trials[0]} for name, trials in samples.items()}}


def measure_native(db, work, jars, repeats):
    work.mkdir()
    fixture = HERE.parents[1] / "finding-3dd586f1.parquet"
    assert sha(fixture) == FIXTURE
    original = pq.ParquetFile(fixture)
    rows = original.read().to_pylist()
    for i, row in enumerate(rows):
        row["@timestamp"]["value"]["text"] = T1 if i < 3 else T2
    rows[0]["event"]["value"]["sequence"] = {"state": 3, "value": None, "items": []}
    shifted = work / "shifted.parquet"
    pq.write_table(pa.Table.from_pylist(rows, schema=original.schema_arrow), shifted, compression="zstd",
                   store_schema=False, row_group_size=3)
    files = [fixture, shifted]
    metadata, (_, sid) = publish(work, jars, files)
    windows = {}
    bounds = [("five", T0, T1), ("empty", T3, "2026-11-20T12:00:04Z")]
    for label, lo, hi in bounds:
        result = benchmark(db, {"native": (metadata, sid, files)}, lo, hi, repeats, detail=True)["native"]
        result["metadata_trace"] = metadata_io(db, metadata, sid, lo, hi, repeats)
        windows[label] = result
    return {"fixture_sha256": FIXTURE, "snapshot_id": sid, "windows": windows,
            "fresh_connections": fresh_connections(metadata, sid, bounds, files, min(repeats, 5))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dataset", type=Path, help="also qualify both layouts from native_cluster_workload")
    parser.add_argument("jars", type=Path, help="verified JARs used by v3_interop.py")
    parser.add_argument("receipt", type=Path)
    parser.add_argument("--repeats", type=int, default=21)
    args = parser.parse_args()
    if args.repeats < 1:
        parser.error("--repeats must be positive")
    jars = classpath(args.jars.resolve(), fetch=False)
    with TemporaryDirectory(prefix="clustered-windows-") as temp, duckdb.connect(config={"threads": "1"}) as db:
        db.execute("LOAD iceberg")
        db.execute("SET temp_directory = ?", [str(Path(temp) / "spill")])
        out = {"host_load_1m_start": os.getloadavg()[0], "duckdb": duckdb.__version__, "pyarrow": pa.__version__, "pyiceberg": pyiceberg.__version__,
               "python": platform.python_version(), "platform": platform.platform(), "threads": 1,
               "iceberg_java": "1.12.0", "repeats": args.repeats,
               "iceberg_extension": db.execute("SELECT extension_version FROM duckdb_extensions() "
                                              "WHERE extension_name = 'iceberg'").fetchone()[0],
               "native": measure_native(db, Path(temp) / "native", jars, args.repeats)}
        if args.dataset is not None:
            out["sdk"] = measure_layouts(db, Path(temp), jars, args.dataset.resolve(), args.repeats)
        out["host_load_1m_end"] = os.getloadavg()[0]
        args.receipt.write_text(json.dumps(out, indent=2) + "\n")


if __name__ == "__main__":
    main()
