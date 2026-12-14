#!/usr/bin/env python3
"""Measure a derived UTC timestamp predicate on the same nested finding records."""

import argparse
import datetime
import hashlib
import json
import random
import statistics
import time
from pathlib import Path

from read import connection, disk_reads, evict, plans, quote, scan


def page_hashes(path):
    import pyarrow.parquet as pq

    meta = pq.read_metadata(path)
    pages = {}
    with open(path, "rb") as src:
        for i in range(meta.num_row_groups):
            for j in range(meta.num_columns):
                chunk = meta.row_group(i).column(j)
                begin = (
                    chunk.dictionary_page_offset
                    if chunk.has_dictionary_page
                    else chunk.data_page_offset
                )
                src.seek(begin)
                pages[i, chunk.path_in_schema] = hashlib.sha256(
                    src.read(chunk.total_compressed_size)
                ).hexdigest()
    return pages


def prepare(base, work):
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    from pyiceberg.catalog.sql import SqlCatalog
    from pyiceberg.types import TimestamptzType
    from prepare import append_files

    inv = json.loads((base / "inventory.json").read_text())
    work.mkdir(parents=True, exist_ok=False)
    sql = SqlCatalog(
        "access", uri=f"sqlite:///{work}/catalog.sqlite", warehouse=(work / "warehouse").as_uri()
    )
    original = SqlCatalog(
        "readbench", uri=f"sqlite:///{base}/catalog.sqlite", warehouse=(base / "warehouse").as_uri()
    )
    sql.create_namespace("bench")
    evidence = {}
    start_us = 1795176000000000
    assert (
        datetime.datetime.fromtimestamp(start_us / 1000000, tz=datetime.timezone.utc).isoformat()
        == "2026-11-20T12:00:00+00:00"
    )
    for order in ("sorted", "shuffled"):
        name = order + "_nested"
        old = inv["tables"][name]
        original_schema = original.load_table(("bench", name)).schema()
        table = sql.create_table(
            ("bench", name), original_schema, properties={"format-version": "2"}
        )
        with table.update_schema() as edit:
            edit.add_column(
                "event_time_us",
                TimestamptzType(),
                doc="UTC microseconds derived from the verified native timestamp text",
            )
        for field in original_schema.fields:
            assert field == table.schema().find_field(field.name)

        def batches():
            for path in old["files"]:
                rows = pq.ParquetFile(path).read()
                native = rows["@timestamp"].combine_chunks().field("value").field("text")
                extra = pc.cast(native, pa.timestamp("us", tz="UTC"), safe=True)
                assert extra.null_count == 0
                assert pc.all(
                    pc.equal(pc.cast(extra, pa.int64()), pc.add(rows["bench_id"], start_us))
                ).as_py()
                yield rows.append_column("event_time_us", extra)

        produced = append_files(sql, name, table, batches(), inv["row_group_rows"])
        unchanged_chunks = 0
        total_old_chunks = 0
        for prior, new in zip(old["files"], produced["files"], strict=True):
            left = page_hashes(prior)
            right = page_hashes(new)
            for column, digest in left.items():
                total_old_chunks += 1
                unchanged_chunks += int(right[column] == digest)
        evidence[order] = {
            "table": produced,
            "verified_rows": old["rows"],
            "preserved_iceberg_field_ids": True,
            "unchanged_compressed_parent_column_chunks": unchanged_chunks,
            "original_column_chunks": total_old_chunks,
            "base_data_bytes": old["data_bytes"],
        }
    (work / "inventory.json").write_text(json.dumps(evidence, indent=2) + "\n")


def measure(base, work, output, runtime, threads, repeats, bounds_work=None):
    import duckdb

    inv = json.loads((base / "inventory.json").read_text())
    access = json.loads((work / "inventory.json").read_text())
    profiles = {}
    statements = {}
    signatures = {}
    for order in ("sorted", "shuffled"):
        reference = inv["tables"][order + "_nested"]
        latest = access[order]["table"]
        q = plans(inv, order, "nested")[0]
        original = q["window"]
        on_new = original.replace(scan(reference), scan(latest))
        native_expr = 'p."@timestamp"."value"."text"'
        assert on_new.count(native_expr) == 2
        typed = on_new.replace(native_expr, "p.event_time_us")
        for bound in inv["window"]:
            typed = typed.replace(quote(bound), "TIMESTAMPTZ " + quote(bound))
        statements[order] = {"native": original, "augmented_text": on_new, "augmented_typed": typed}
        if bounds_work is not None:
            pins = json.loads((bounds_work / "pins.json").read_text())
            statements[order] = {
                "native": original,
                "exact_text": original.replace(scan(reference), scan(pins[order])),
                "augmented_typed": typed,
            }

        with connection(work, runtime, threads) as db:
            base_full = db.execute(q["full"]).fetchone()
            enriched_full = db.execute(q["full"].replace(scan(reference), scan(latest))).fetchone()
            assert base_full == enriched_full
            assert db.execute(
                "SELECT count(*) FROM "
                + scan(latest)
                + ' WHERE CAST("@timestamp"."value"."text" AS TIMESTAMPTZ) IS DISTINCT FROM event_time_us'
            ).fetchone() == (0,)
            assert (
                db.execute(
                    "SELECT count(bench_id),sum(hash(bench_id)) FROM " + scan(latest, True)
                ).fetchone()
                == db.execute(
                    "SELECT count(bench_id),sum(hash(bench_id)) FROM " + scan(reference, True)
                ).fetchone()
            )
            for model, query in statements[order].items():
                val = db.execute(query).fetchone()
                signatures[f"{order}.{model}"] = list(val)
                doc = json.loads(
                    db.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + query).fetchone()[1]
                )
                operators = list(doc["operator"])
                while operators:
                    op = operators.pop()
                    operators.extend(op.get("children", []))
                    if op.get("type") == "TABLE_SCAN":
                        profiles[f"{order}.{model}"] = {
                            "files": op["extra_info"].get("Total Files Read"),
                            "row_groups_scanned": op.get("row_groups_scanned"),
                            "total_row_groups_to_scan": op.get("total_row_groups_to_scan"),
                            "reader_bytes": doc["io"]["total_bytes_read"],
                        }
    expected = next(iter(signatures.values()))
    assert expected[0] == max(8, inv["rows"] // 1024) and all(
        v == expected for v in signatures.values()
    )
    paths = [
        p
        for root in ([base, work, bounds_work] if bounds_work else [base, work])
        for p in (root / "warehouse").rglob("*")
        if p.is_file()
    ]
    samples = []
    rng = random.Random(92173)
    for rep in range(repeats):
        orders = ["sorted", "shuffled"]
        rng.shuffle(orders)
        for order in orders:
            modes = list(statements[order])
            # Cyclic order balances the three arms within every three repetitions.
            modes = modes[rep % 3 :] + modes[: rep % 3]
            for mode in modes:
                advised = evict(paths)
                for cache in ("eviction-advised", "warm"):
                    with connection(work, runtime, threads) as db:
                        before = disk_reads()
                        begin = time.perf_counter_ns()
                        result = db.execute(statements[order][mode]).fetchone()
                        wall = (time.perf_counter_ns() - begin) / 1e6
                        after = disk_reads()
                        assert list(result) == expected
                    samples.append(
                        {
                            "rep": rep,
                            "order": order,
                            "model": mode,
                            "cache": cache,
                            "wall_ms": wall,
                            "eviction_supported": advised,
                            "filesystem_read_bytes": None
                            if before is None or after is None
                            else after - before,
                        }
                    )
    medians = {}
    for s in samples:
        key = ".".join(s[k] for k in ("order", "model", "cache"))
        medians.setdefault(key, []).append(s["wall_ms"])
    evidence = {
        k: {field: v for field, v in item.items() if field != "table"}
        | {
            "augmented_data_bytes": item["table"]["data_bytes"],
            "snapshots": item["table"]["snapshots"],
        }
        for k, item in access.items()
    }
    result = {
        "duckdb": duckdb.__version__,
        "fixture_sha256": inv["fixture_sha256"],
        "rows": inv["rows"],
        "threads": threads,
        "repeats": repeats,
        "oracle": {
            "window_answers": signatures,
            "all_source_root_hashes_match": True,
            "all_derived_timestamps_match": True,
            "prior_snapshot_hashes_match": True,
        },
        "generation": evidence,
        "profiles": profiles,
        "samples": samples,
        "medians_ms": {k: round(statistics.median(v), 3) for k, v in medians.items()},
    }
    output.write_text(json.dumps(result, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["prepare", "read"])
    parser.add_argument("base", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--runtime", type=Path)
    parser.add_argument(
        "--bounds",
        type=Path,
        help="directory generated by manifest_bounds.py; compare the exact nested text bounds in the same trials",
    )
    parser.add_argument("--threads", type=int, default=2)
    parser.add_argument("--repeats", type=int, default=7)
    a = parser.parse_args()
    base, work = a.base.resolve(), a.work.resolve()
    if a.action == "prepare":
        prepare(base, work)
    elif a.output:
        measure(base, work, a.output, a.runtime, a.threads, a.repeats, a.bounds)
    else:
        parser.error("read requires --output")


if __name__ == "__main__":
    main()
