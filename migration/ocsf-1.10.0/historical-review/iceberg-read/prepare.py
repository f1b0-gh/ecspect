#!/usr/bin/env python3
"""Build comparable Iceberg tables from the native finding fixture. Run once per empty workspace."""

import argparse
import copy
import hashlib
import json
from pathlib import Path
from urllib.parse import urlparse

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import pyiceberg
from pyiceberg.catalog.sql import SqlCatalog
from pyiceberg.io.pyarrow import schema_to_pyarrow


def ident(name):
    return '"' + name.replace('"', '""') + '"'


def timestamp(row):
    return f"2026-11-20T12:00:00.{row:06d}Z"


def cases(fixture):
    patterns = fixture.to_pylist()
    assert len(patterns) == 5
    control = copy.deepcopy(patterns[0])
    control["entity"]["value"] = None
    event = control["event"]["value"]
    event["category"]["items"] = []
    event["sequence"]["items"] = [
        {"value": -(2**63), "token": None},
        {"value": 2**63 - 1, "token": "9223372036854775807"},
    ]
    patterns.append(control)
    control = copy.deepcopy(patterns[1])
    control["entity"]["value"]["sub_type"]["items"] = ["duplicate", "duplicate"]
    control["event"]["value"]["action"]["items"] = []
    patterns.append(control)
    return patterns


def pattern_ids(ids):
    return np.where(ids % 4093 == 0, 5, np.where(ids % 4093 == 1, 6, ids % 5))


def make_model(schema):
    # Explicit optional-parent validity bits and nullable list lengths distinguish
    # null parent, defined struct, null list and empty list for the original schema.
    flat_fields, nodes, lists = [], {}, []

    def add(data_type):
        name = f"c{len(flat_fields):02d}"
        flat_fields.append(pa.field(name, data_type))
        return name

    def visit(path, field):
        dtype = field.type
        key = ".".join(path)
        if pa.types.is_struct(dtype):
            flag = add(pa.bool_()) if field.nullable else None
            nodes[key] = {"struct": flag, "fields": [f.name for f in dtype]}
            for child in dtype:
                visit(path + [child.name], child)
        elif pa.types.is_list(dtype) or pa.types.is_large_list(dtype):
            idx = len(lists)
            struct_item = pa.types.is_struct(dtype.value_type)
            if struct_item:
                assert dtype.value_type.names == ["value", "token"]
            else:
                assert pa.types.is_string(dtype.value_type)
            assert not dtype.value_field.nullable
            nodes[key] = {"list": idx, "length": add(pa.int32()), "numeric": struct_item}
            lists.append(key)
        else:
            assert (
                pa.types.is_integer(dtype)
                or pa.types.is_string(dtype)
                or pa.types.is_boolean(dtype)
            )
            nodes[key] = {"leaf": add(dtype)}

    for field in schema:
        visit([field.name], field)
    return pa.schema(flat_fields), nodes, lists


def flatten(source, nodes):
    flat, children = {}, []

    def visit(key, value):
        node = nodes[key]
        if "struct" in node:
            if node["struct"]:
                flat[node["struct"]] = value is not None
            for name in node["fields"]:
                visit(key + "." + name, None if value is None else value[name])
        elif "list" in node:
            flat[node["length"]] = None if value is None else len(value)
            for pos, item in enumerate(value or []):
                children.append(
                    {
                        "kind": node["list"],
                        "pos": pos,
                        "text_value": None if node["numeric"] else item,
                        "long_value": item["value"] if node["numeric"] else None,
                        "token": item["token"] if node["numeric"] else None,
                    }
                )
        else:
            flat[node["leaf"]] = value

    for name, value in source.items():
        visit(name, value)
    return flat, children


def reconstructed(key, nodes):
    entry = nodes[key]
    if "struct" in entry:
        fields = ", ".join(
            ident(x) + " := " + reconstructed(key + "." + x, nodes) for x in entry["fields"]
        )
        value = f"struct_pack({fields})"
        return f"CASE WHEN p.{entry['struct']} THEN {value} END" if entry["struct"] else value
    if "list" in entry:
        length = entry["length"]
        return f"CASE WHEN p.{length}=0 THEN [] WHEN p.{length}>0 THEN a.a{entry['list']} END"
    return "p." + entry["leaf"]


def register(catalog, name, schema, chunks, row_group):
    table = catalog.create_table(("bench", name), schema=schema, properties={"format-version": "2"})
    return append_files(catalog, name, table, chunks, row_group)


def append_files(catalog, name, table, chunks, row_group):
    tagged = schema_to_pyarrow(table.schema(), include_field_ids=True)
    data = Path(urlparse(table.location()).path) / "data"
    data.mkdir(parents=True)
    paths = []
    for i, chunk in enumerate(chunks):
        path = data / f"{i:03}.parquet"
        pq.write_table(
            chunk.cast(tagged),
            path,
            row_group_size=row_group,
            compression="zstd",
            compression_level=3,
            use_dictionary=True,
            write_statistics=True,
            version="2.6",
        )
        paths.append(path)
    half = len(paths) // 2
    table.add_files([p.as_uri() for p in paths[:half]])
    table.add_files([p.as_uri() for p in paths[half:]])
    loaded = catalog.load_table(("bench", name))
    assert len(loaded.snapshots()) == 2 and loaded.spec().is_unpartitioned()
    return {
        "metadata": urlparse(loaded.metadata_location).path,
        "snapshots": [s.snapshot_id for s in loaded.snapshots()],
        "files": [str(x) for x in paths],
        "uuid": str(loaded.metadata.table_uuid),
        "rows": sum(pq.read_metadata(x).num_rows for x in paths),
        "data_bytes": sum(x.stat().st_size for x in paths),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("--rows", type=int, default=262144)
    parser.add_argument("--file-rows", type=int, default=32768)
    parser.add_argument("--row-group", type=int, default=4096)
    args = parser.parse_args()
    if not (
        4096 <= args.rows <= 1_000_000
        and 0 < args.row_group <= args.file_rows <= args.rows
        and args.rows % args.file_rows == 0
        and args.rows // args.file_rows % 2 == 0
        and args.file_rows % args.row_group == 0
    ):
        parser.error("use 4096..1000000 rows, an even number of files and whole row groups")
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=False)
    reader = pq.ParquetFile(args.fixture)
    fixture = reader.read()
    assert reader.metadata.num_columns == 47
    patterns = cases(fixture)
    native = pa.Table.from_pylist(patterns, schema=fixture.schema)
    fs, nodes, lists = make_model(fixture.schema)
    flattened = [flatten(p, nodes) for p in patterns]
    flat = pa.Table.from_pylist([entry[0] for entry in flattened], schema=fs)
    children = pa.schema(
        [
            ("kind", pa.int32()),
            ("pos", pa.int32()),
            ("text_value", pa.string()),
            ("long_value", pa.int64()),
            ("token", pa.string()),
        ]
    )
    prototypes = [pa.Table.from_pylist(entry[1], schema=children) for entry in flattened]
    options = {
        "uri": f"sqlite:///{work}/catalog.sqlite",
        "warehouse": (work / "warehouse").as_uri(),
    }
    catalog = SqlCatalog("readbench", **options)
    catalog.create_namespace("bench")
    manifest = {
        "fixture_sha256": hashlib.sha256(args.fixture.read_bytes()).hexdigest(),
        "fixture_rows": 5,
        "fixture_leaf_columns": 47,
        "patterns": len(patterns),
        "pyarrow": pa.__version__,
        "pyiceberg": pyiceberg.__version__,
        "rows": args.rows,
        "file_rows": args.file_rows,
        "row_group_rows": args.row_group,
        "tables": {},
        "time": {},
        "schema": nodes,
        "lists": lists,
        "roots": fixture.schema.names,
    }
    ids = np.arange(args.rows, dtype=np.int64)
    lo = args.rows // 2
    hi = lo + max(8, args.rows // 1024)
    manifest["window"] = [timestamp(lo), timestamp(hi)]
    sample = sorted(
        i for i in {0, 1, 2, 3, 4, 5, 6, 7, 4092, 4093, 4094, lo, hi - 1} if i < args.rows
    )
    manifest["samples"] = {}
    for i in sample:
        obj = copy.deepcopy(patterns[int(pattern_ids(np.array(i)))])
        obj["@timestamp"]["value"]["text"] = timestamp(i)
        manifest["samples"][str(i)] = obj
    for layout, order in [
        ("sorted", ids),
        ("shuffled", np.random.default_rng(10873).permutation(ids)),
    ]:

        def chunks(kind):
            for start in range(0, args.rows, args.file_rows):
                batch = order[start : start + args.file_rows]
                pattern = pattern_ids(batch)
                time = pa.array([timestamp(i) for i in batch])
                if kind == "child":
                    parts = []
                    for index, prototype in enumerate(prototypes):
                        parents = batch[pattern == index]
                        if not len(parents) or not len(prototype):
                            continue
                        chunk = prototype.take(np.tile(np.arange(len(prototype)), len(parents)))
                        parts.append(
                            chunk.append_column(
                                "bench_id", pa.array(np.repeat(parents, len(prototype)))
                            )
                        )
                    yield pa.concat_tables(parts)
                    continue
                chunk = (native if kind == "nested" else flat).take(pattern)
                if kind == "flat":
                    column = nodes["@timestamp.value.text"]["leaf"]
                    chunk = chunk.set_column(chunk.schema.get_field_index(column), column, time)
                else:
                    root = chunk["@timestamp"].combine_chunks()
                    value = root.field("value")
                    value = pa.StructArray.from_arrays(
                        [time if f.name == "text" else value.field(f.name) for f in value.type],
                        fields=list(value.type),
                        mask=value.is_null(),
                    )
                    root = pa.StructArray.from_arrays(
                        [root.field("state"), value], fields=list(root.type), mask=root.is_null()
                    )
                    chunk = chunk.set_column(0, chunk.schema.field(0), root)
                yield chunk.append_column("bench_id", pa.array(batch))

        for kind, schema in [("nested", fixture.schema), ("flat", fs), ("child", children)]:
            name = layout + "_" + kind
            manifest["tables"][name] = register(
                catalog,
                name,
                schema.append(pa.field("bench_id", pa.int64())),
                chunks(kind),
                args.row_group,
            )
            if kind == "child":
                continue
            column = (
                "@timestamp.value.text"
                if kind == "nested"
                else nodes["@timestamp.value.text"]["leaf"]
            )
            files = eligible_files = groups = eligible_groups = compressed = 0
            for path in manifest["tables"][name]["files"]:
                meta = pq.read_metadata(path)
                col = next(
                    i for i in range(meta.num_columns) if meta.schema.column(i).path == column
                )
                file_eligible = False
                for i in range(meta.num_row_groups):
                    cg = meta.row_group(i).column(col)
                    stats = cg.statistics
                    match = stats.max >= timestamp(lo) and stats.min < timestamp(hi)
                    groups += 1
                    eligible_groups += int(match)
                    file_eligible |= match
                    compressed += cg.total_compressed_size if match else 0
                files += 1
                eligible_files += int(file_eligible)
            manifest["time"][name] = {
                "files": files,
                "row_groups": groups,
                "eligible_files": eligible_files,
                "eligible_row_groups": eligible_groups,
                "eligible_time_column_compressed_bytes": compressed,
            }
    aggs = []
    for path in lists:
        node = nodes[path]
        n = node["list"]
        expr = (
            "struct_pack(value := long_value, token := token)" if node["numeric"] else "text_value"
        )
        aggs.append(f"list({expr} ORDER BY pos) FILTER (WHERE kind={n}) AS a{n}")
    manifest["child_aggregation"] = ", ".join(aggs)
    manifest["reconstructed"] = [reconstructed(x, nodes) for x in fixture.schema.names]
    (work / "inventory.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
