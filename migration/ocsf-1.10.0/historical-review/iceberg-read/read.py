#!/usr/bin/env python3
"""Read pinned Iceberg snapshots with DuckDB; validate logical answers before timing."""

import argparse
import json
import os
import random
import resource
import statistics
import time
from pathlib import Path

import duckdb


def quote(text):
    return "'" + str(text).replace("'", "''") + "'"


def ident(text):
    return '"' + text.replace('"', '""') + '"'


def scan(table, previous=False):
    snapshot = table["snapshots"][0 if previous else -1]
    return f"iceberg_scan({quote(table['metadata'])}, snapshot_from_id={snapshot})"


def plans(inv, order, model):
    nodes = inv["schema"]
    paths = (
        "@timestamp.value.text",
        "event.value.ecspect.value.security_control.value.reported_risk_score.value.value",
        "event.value.ecspect.value.security_control.value.reported_risk_score_decimal.value",
        "event.value.ecspect.value.security_control.value.risk_details.value",
    )
    if model == "nested":
        leaves = ["p." + ".".join(ident(part) for part in path.split(".")) for path in paths]
        roots = ["p." + ident(key) for key in inv["roots"]]
    else:
        leaves = ["p." + ident(nodes[path]["leaf"]) for path in paths]
        roots = inv["reconstructed"]
    source = " FROM " + scan(inv["tables"][order + "_" + model]) + " AS p"
    if model == "flat":
        child = scan(inv["tables"][order + "_child"])
        join = (
            " LEFT JOIN (SELECT bench_id, "
            + inv["child_aggregation"]
            + " FROM "
            + child
            + " GROUP BY bench_id) a ON a.bench_id=p.bench_id"
        )
    else:
        join = ""
    low, high = inv["window"]
    projections = "SELECT count(*),sum(hash(p.bench_id," + ",".join(leaves[1:]) + "))"
    complete = "SELECT count(*),sum(hash(p.bench_id," + ",".join(roots) + "))"
    selectors = [str(int(x)) for x in inv["samples"]]
    samples = (
        "SELECT p.bench_id, "
        + ",".join(roots)
        + source
        + join
        + " WHERE p.bench_id IN ("
        + ",".join(selectors)
        + ")"
    )
    return {
        "project": projections + source,
        "window": projections
        + source
        + f" WHERE {leaves[0]}>={quote(low)} AND {leaves[0]}<{quote(high)}",
        "full": complete + source + join,
    }, samples


def connection(work, runtime, threads):
    conn = duckdb.connect(
        config={
            "threads": str(threads),
            "memory_limit": "1300MB",
            "temp_directory": str(work / "spill"),
            "autoinstall_known_extensions": "false",
            "autoload_known_extensions": "false",
            "enable_external_file_cache": "false",
        }
    )
    conn.execute("LOAD " + (quote(runtime / "avro.duckdb_extension") if runtime else "avro"))
    conn.execute("LOAD " + (quote(runtime / "iceberg.duckdb_extension") if runtime else "iceberg"))
    return conn


def disk_reads():
    try:
        values = dict(
            line.split(": ", 1) for line in Path("/proc/self/io").read_text().splitlines()
        )
        return int(values["read_bytes"])
    except (OSError, ValueError, KeyError):
        return None


def evict(paths):
    if not hasattr(os, "posix_fadvise"):
        return False
    for p in paths:
        with p.open("rb") as src:
            os.fsync(src.fileno())
            os.posix_fadvise(src.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument(
        "--runtime",
        type=Path,
        help="directory containing signed DuckDB avro and iceberg extensions, when outside the standard extension cache",
    )
    parser.add_argument("--threads", type=int, default=2)
    parser.add_argument("--repeats", type=int, default=5)
    parser.add_argument("--check-only", action="store_true")
    args = parser.parse_args()
    inv = json.loads((args.work / "inventory.json").read_text())
    kinds = ["nested", "flat"]
    orders = ["sorted", "shuffled"]
    modes = ["project", "window", "full"]
    case_queries = {}
    profiles = {}
    control = {}
    with connection(args.work, args.runtime, args.threads) as db:
        for order in orders:
            for model in kinds:
                queries, sample = plans(inv, order, model)
                actual = db.execute(sample).fetchall()
                expected = {str(k): v for k, v in inv["samples"].items()}
                observed = {str(row[0]): dict(zip(inv["roots"], row[1:])) for row in actual}
                if observed != expected:
                    for key in expected:
                        if observed.get(key) != expected[key]:
                            raise ValueError(
                                f"nested/flat reconstruction differs: {model} {order} row {key}: {observed.get(key)!r} expected {expected[key]!r}"
                            )
                    raise ValueError("unexpected sample cardinality")
                first = db.execute(
                    "SELECT count(bench_id),sum(hash(bench_id)) FROM "
                    + scan(inv["tables"][order + "_" + model], previous=True)
                ).fetchone()
                assert first[0] == inv["rows"] // 2
                for mode, q in queries.items():
                    case_queries[(order, model, mode)] = q
                    detailed = json.loads(
                        db.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + q).fetchone()[1]
                    )
                    operators = list(detailed["operator"])
                    scans = []
                    while operators:
                        op = operators.pop()
                        operators.extend(op.get("children", []))
                        if op.get("type") == "TABLE_SCAN":
                            scans.append(
                                {
                                    k: v
                                    for k, v in op.items()
                                    if k not in ("children", "timing", "intermediate_size_bytes")
                                }
                            )
                    profiles[order + "." + model + "." + mode] = {
                        "duckdb_io": detailed["io"],
                        "table_scan": scans,
                    }
                    answer = db.execute(q).fetchone()
                    if mode not in control:
                        control[mode] = answer
                    assert control[mode] == answer, (order, model, mode, answer, control[mode])
    assert control["project"][0] == control["full"][0] == inv["rows"]
    assert control["window"][0] == max(8, inv["rows"] // 1024)
    output = {
        "duckdb": duckdb.__version__,
        "fixture_sha256": inv["fixture_sha256"],
        "rows": inv["rows"],
        "threads": args.threads,
        "repeats": args.repeats,
        "layouts": [
            "required and optional native structs/lists",
            "primitive columns with parent validity, list length and typed ordered occurrence side table",
        ],
        "read_engine": "DuckDB iceberg_scan pinned to metadata and snapshot ID",
        "sql": {
            order + "." + model + "." + mode: q.replace(str(args.work), "WORK")
            for (order, model, mode), q in case_queries.items()
        },
        "oracle": {
            "reference_python_rows_exact": len(inv["samples"]),
            "historical_snapshots_reopened": 4,
            "full_hash_columns": "bench_id and all 4 reconstructed root structs",
            "answers": {k: [int(x) for x in v] for k, v in control.items()},
        },
        "footer_eligible": inv["time"],
        "tables": {
            k: {col: v[col] for col in ("rows", "data_bytes", "snapshots", "uuid")}
            for k, v in inv["tables"].items()
        },
        "profiles": profiles,
        "samples": [],
    }
    if not args.check_only:
        paths = [p for p in (args.work / "warehouse").rglob("*") if p.is_file()]
        perm = random.Random(92173)
        for rep in range(args.repeats):
            # Shuffle the cells, alternate the model that goes first in each matched pair.
            cells = [(order, mode) for order in orders for mode in modes]
            perm.shuffle(cells)
            for order, mode in cells:
                cell = orders.index(order) * len(modes) + modes.index(mode)
                models = kinds if (rep + cell) % 2 == 0 else kinds[::-1]
                for model in models:
                    advised = evict(paths)
                    for warmth in ("eviction-advised", "warm"):
                        with connection(args.work, args.runtime, args.threads) as db:
                            before = disk_reads()
                            cpu = time.process_time_ns()
                            begin = time.perf_counter_ns()
                            answer = db.execute(case_queries[(order, model, mode)]).fetchone()
                            wall = time.perf_counter_ns() - begin
                            cpu = time.process_time_ns() - cpu
                            after = disk_reads()
                            assert control[mode] == answer
                        result = {
                            "rep": rep,
                            "order": order,
                            "model": model,
                            "query": mode,
                            "cache": warmth,
                            "eviction_supported": advised,
                            "wall_ms": wall / 1e6,
                            "cpu_ms": cpu / 1e6,
                            "filesystem_read_bytes": None
                            if before is None or after is None
                            else after - before,
                        }
                        output["samples"].append(result)
    output["peak_rss_kib_process"] = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    output["medians_ms"] = {}
    for s in output["samples"]:
        key = ".".join(s[k] for k in ("order", "model", "query", "cache"))
        output["medians_ms"].setdefault(key, []).append(s["wall_ms"])
    output["medians_ms"] = {
        k: round(statistics.median(v), 3) for k, v in output["medians_ms"].items()
    }
    args.output.write_text(json.dumps(output, indent=2) + "\n")


if __name__ == "__main__":
    main()
