#!/usr/bin/env python3
"""Compare Iceberg's default, configured and independently verified nested text bounds."""

import argparse
import datetime
from bisect import bisect_left
import hashlib
import json
from pathlib import Path
from urllib.parse import urlparse

import pyarrow.compute as pc
import pyarrow.parquet as pq
from pyiceberg.catalog.sql import SqlCatalog
from pyiceberg.expressions import And, GreaterThanOrEqual, LessThan
from pyiceberg.manifest import DATA_FILE_TYPE, DataFile

from read import connection, plans, scan

PATH = "@timestamp.value.text"


def hashes(paths):
    result = {}
    for uri in paths:
        p = Path(urlparse(uri).path)
        with p.open("rb") as src:
            result[p.name] = hashlib.file_digest(src, "sha256").hexdigest()
    return result


def checked_bounds(uri):
    p = Path(urlparse(uri).path)
    pf = pq.ParquetFile(p)
    index = next(i for i in range(len(pf.schema)) if pf.schema.column(i).path == PATH)
    stats = [pf.metadata.row_group(i).column(index).statistics for i in range(pf.num_row_groups)]
    low = min(s.min for s in stats)
    high = max(s.max for s in stats)
    text = pf.read(columns=[PATH]).column(0).combine_chunks().flatten()[0].flatten()[0]
    observed = pc.min_max(text).as_py()
    assert text.null_count == 0 and observed == {"min": low, "max": high}
    return low.encode("utf8"), high.encode("utf8")


def measured(table, inv, order, db):
    source = inv["tables"][order + "_nested"]
    field_id = table.schema().find_field(PATH).field_id
    target = {
        "snapshots": [s.snapshot_id for s in table.snapshots()],
        "metadata": urlparse(table.metadata_location).path,
    }
    assert len(target["snapshots"]) == 2
    files = list(table.scan().plan_files())
    ordered = sorted((f.file for f in files), key=lambda d: d.file_path)
    for d, expected in zip(ordered, source["files"], strict=True):
        assert Path(urlparse(d.file_path).path) == Path(expected)
    bounds = []
    for f in ordered:
        lower = f.lower_bounds.get(field_id)
        upper = f.upper_bounds.get(field_id)
        bounds.append(
            {
                "file": Path(urlparse(f.file_path).path).name,
                "lower": lower.decode() if lower is not None else None,
                "upper": upper.decode() if upper is not None else None,
            }
        )
    low, high = inv["window"]
    filtered = table.scan(row_filter=And(GreaterThanOrEqual(PATH, low), LessThan(PATH, high)))
    q = plans(inv, order, "nested")[0]["window"].replace(scan(source), scan(target))
    rows, signature = db.execute(q).fetchone()
    previous = db.execute(
        "SELECT count(bench_id),sum(hash(bench_id)) FROM " + scan(target, True)
    ).fetchone()
    explain = json.loads(db.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + q).fetchone()[1])
    ops = list(explain["operator"])
    while ops:
        o = ops.pop()
        ops.extend(o.get("children", []))
        if o.get("type") == "TABLE_SCAN":
            return {
                "field_id": field_id,
                "rows": rows,
                "signature": signature,
                "prior_snapshot": list(previous),
                "snapshots": target["snapshots"],
                "manifest_bounds": bounds,
                "pyiceberg_planned_files": len(list(filtered.plan_files())),
                "duckdb_files": int(o["extra_info"]["Total Files Read"]),
                "row_groups_scanned": o["row_groups_scanned"],
                "groups_in_opened_files": o["total_row_groups_to_scan"],
                "reader_bytes": explain["io"]["total_bytes_read"],
            }
    raise RuntimeError("missing Iceberg operator")


def boundary_oracle(table, source, inv, db):
    """Compare exact occurrence membership and ensure each necessary file is planned."""
    import numpy as np

    rows = inv["rows"]
    epoch = datetime.datetime(2026, 11, 20, 12, 0, tzinfo=datetime.timezone.utc)

    def stamp(i):
        return (epoch + datetime.timedelta(microseconds=i)).strftime("%Y-%m-%dT%H:%M:%S.%fZ")

    times = {}
    for uri in source["files"]:
        values = pq.ParquetFile(uri).read(columns=[PATH]).column(0).combine_chunks()
        times[Path(uri).as_uri()] = sorted(values.flatten()[0].flatten()[0].to_pylist())
    options = {(-2, 0), (0, 0), (0, 1), (rows - 1, rows), (rows, rows + 2), (0, rows)}
    for cut in range(inv["file_rows"], rows, inv["file_rows"]):
        options.update(((cut - 1, cut), (cut, cut + 1), (cut - 1, cut + 1)))
    pinned = {
        "snapshots": [snap.snapshot_id for snap in table.snapshots()],
        "metadata": urlparse(table.metadata_location).path,
    }
    controls = []
    for lo, hi in sorted(options):
        low, high = stamp(lo), stamp(hi)
        planned = {
            task.file.file_path
            for task in table.scan(
                row_filter=And(GreaterThanOrEqual(PATH, low), LessThan(PATH, high))
            ).plan_files()
        }
        needed = {
            uri
            for uri, values in times.items()
            if bisect_left(values, low) < bisect_left(values, high)
        }
        assert needed.issubset(planned)
        sql = (
            "SELECT bench_id FROM "
            + scan(pinned)
            + ' WHERE "@timestamp"."value"."text">=? AND "@timestamp"."value"."text"<? ORDER BY bench_id'
        )
        observed = db.execute(sql, [low, high]).fetchnumpy()["bench_id"]
        expected = np.arange(max(0, lo), min(rows, hi), dtype=np.int64)
        assert np.array_equal(observed, expected), (lo, hi)
        controls.append(
            {
                "low_offset_us": lo,
                "high_offset_us": hi,
                "exact_rows": len(observed),
                "necessary_files": len(needed),
                "pyiceberg_planned_files": len(planned),
            }
        )
    return controls


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("result", type=Path)
    args = parser.parse_args()
    base, work = args.base.resolve(), args.work.resolve()
    inv = json.loads((base / "inventory.json").read_text())
    work.mkdir(parents=True, exist_ok=False)
    original = SqlCatalog(
        "readbench", uri=f"sqlite:///{base}/catalog.sqlite", warehouse=(base / "warehouse").as_uri()
    )
    catalog = SqlCatalog(
        "bounds", uri=f"sqlite:///{work}/catalog.sqlite", warehouse=(work / "warehouse").as_uri()
    )
    catalog.create_namespace("bench")
    evidence = {}
    pins = {}
    with connection(work, None, 2) as db:
        for order in ("sorted", "shuffled"):
            native = original.load_table(("bench", order + "_nested"))
            original_files = sorted(x.file.file_path for x in native.scan().plan_files())
            before = hashes(original_files)
            result = {"original": measured(native, inv, order, db)}
            prop = f"write.metadata.metrics.column.{PATH}"
            declared = catalog.create_table(
                ("bench", order + "_declared"),
                native.schema(),
                properties={"format-version": "2", prop: "full"},
            )
            assert declared.properties[prop] == "full"
            half = len(original_files) // 2
            for batch in (original_files[:half], original_files[half:]):
                declared.add_files(batch)
            observed = measured(declared, inv, order, db)
            result["property_full"] = observed
            exact = catalog.create_table(
                ("bench", order + "_verified"),
                native.schema(),
                properties={"format-version": "2", prop: "full"},
            )
            fid = exact.schema().find_field(PATH).field_id
            descriptors = {f.file.file_path: f.file for f in declared.scan().plan_files()}
            for batch in (original_files[:half], original_files[half:]):
                with exact.transaction() as txn:
                    with txn.update_snapshot().fast_append() as append:
                        for uri in batch:
                            src = descriptors[uri]
                            values = {
                                f.name: getattr(src, f.name) for f in DATA_FILE_TYPE[2].fields
                            }
                            low, high = checked_bounds(uri)
                            values["lower_bounds"] = {**(src.lower_bounds or {}), fid: low}
                            values["upper_bounds"] = {**(src.upper_bounds or {}), fid: high}
                            descriptor = DataFile.from_args(_table_format_version=2, **values)
                            descriptor.spec_id = src.spec_id
                            append.append_data_file(descriptor)
            result["independent_exact"] = measured(exact, inv, order, db)
            result["boundary_windows"] = boundary_oracle(
                exact, inv["tables"][order + "_nested"], inv, db
            )
            pins[order] = {
                "metadata": urlparse(exact.metadata_location).path,
                "snapshots": [snapshot.snapshot_id for snapshot in exact.snapshots()],
            }
            assert (
                result["original"]["signature"]
                == observed["signature"]
                == result["independent_exact"]["signature"]
            )
            assert (
                result["original"]["prior_snapshot"]
                == observed["prior_snapshot"]
                == result["independent_exact"]["prior_snapshot"]
            )
            assert before == hashes(original_files)
            assert all(
                x["lower"] and x["upper"] for x in result["independent_exact"]["manifest_bounds"]
            )
            result["identical_original_data_files"] = before
            evidence[order] = result
    (work / "pins.json").write_text(json.dumps(pins, indent=2) + "\n")
    args.result.write_text(json.dumps(evidence, indent=2) + "\n")


if __name__ == "__main__":
    main()
