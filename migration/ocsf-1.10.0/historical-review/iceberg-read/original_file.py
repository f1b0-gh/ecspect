#!/usr/bin/env python3
"""Register the frozen SDK file unchanged and compare both Iceberg readers to its native rows."""

import argparse
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlparse

import duckdb
import pyarrow.parquet as pq
import pyiceberg
from manifest_bounds import PATH, checked_bounds
from pyiceberg.catalog.sql import SqlCatalog
from pyiceberg.expressions import EqualTo, GreaterThan
from pyiceberg.manifest import DATA_FILE_TYPE, DataFile
from pyiceberg.table import TableProperties
from read import connection, scan

FIXTURE_SHA256 = "044926c18fd6efeb04e7cb14a7a0d354e74eced4f96a2c35dde647381678ba9d"


def differences(expected, actual, path):
    if isinstance(expected, dict) and isinstance(actual, dict) and expected.keys() == actual.keys():
        for key in expected:
            yield from differences(expected[key], actual[key], [*path, key])
    elif isinstance(expected, list) and isinstance(actual, list) and len(expected) == len(actual):
        for index, (first, second) in enumerate(zip(expected, actual, strict=True)):
            yield from differences(first, second, [*path, index])
    elif expected != actual:
        yield {"path": path, "native": expected, "reader": actual}


def qualify(path, work):
    assert hashlib.sha256(path.read_bytes()).hexdigest() == FIXTURE_SHA256
    original = pq.ParquetFile(path)
    expected = original.read().to_pylist()
    catalog = SqlCatalog(
        "native", uri=f"sqlite:///{work}/catalog.db", warehouse=(work / "wh").as_uri()
    )
    catalog.create_namespace("bench")
    imported = catalog.create_table(("bench", "original"), original.schema_arrow)
    imported.add_files([path.as_uri()])
    (data,) = [f.file for f in imported.scan().plan_files()]
    exact = catalog.create_table(("bench", "verified"), imported.schema())
    assert exact.schema() == imported.schema() and exact.metadata.format_version == 2
    fid = exact.schema().find_field(PATH).field_id
    lower, upper = checked_bounds(path.as_uri())
    assert lower == upper
    values = {field.name: getattr(data, field.name) for field in DATA_FILE_TYPE[2].fields}
    values["lower_bounds"] = {**(data.lower_bounds or {}), fid: lower}
    values["upper_bounds"] = {**(data.upper_bounds or {}), fid: upper}
    enriched = DataFile.from_args(_table_format_version=2, **values)
    enriched.spec_id = data.spec_id
    # The frozen SDK file predates field-ID binding. Its exact original names require a mapping.
    with exact.transaction() as txn:
        txn.set_properties(
            {TableProperties.DEFAULT_NAME_MAPPING: imported.schema().name_mapping.model_dump_json()}
        )
        with txn.update_snapshot().fast_append() as append:
            append.append_data_file(enriched)
    table = catalog.load_table(("bench", "verified"))
    stamp = lower.decode()
    assert len(list(table.scan(row_filter=EqualTo(PATH, stamp)).plan_files())) == 1
    assert not list(table.scan(row_filter=GreaterThan(PATH, stamp)).plan_files())
    (live_file,) = [f.file for f in table.scan().plan_files()]
    assert (
        live_file.file_path == path.as_uri()
        and live_file.lower_bounds[fid] == lower
        and live_file.upper_bounds[fid] == upper
    )
    head = {
        "metadata": urlparse(table.metadata_location).path,
        "snapshots": [table.current_snapshot().snapshot_id],
    }
    with connection(work, None, 1) as db:
        rows = db.sql("SELECT * FROM " + scan(head)).to_arrow_table().to_pylist()
        assert rows == expected
    changes = list(differences(expected, table.scan().to_arrow().to_pylist(), []))
    assert hashlib.sha256(path.read_bytes()).hexdigest() == FIXTURE_SHA256
    return {
        "format_version": table.metadata.format_version,
        "data_sha256_before_and_after": FIXTURE_SHA256,
        "data_bytes": path.stat().st_size,
        "rows": len(rows),
        "physical_leaves": original.metadata.num_columns,
        "writer_metadata": sorted(key.decode() for key in original.metadata.metadata),
        "field": PATH,
        "field_id": fid,
        "verified_lower": stamp,
        "verified_upper": upper.decode(),
        "files_planned_at_timestamp": 1,
        "files_planned_after_timestamp": 0,
        "duckdb": duckdb.__version__,
        "duckdb_matches_original": True,
        "pyiceberg": pyiceberg.__version__,
        "pyiceberg_row_differences": changes,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("result", type=Path)
    args = parser.parse_args()
    with TemporaryDirectory(prefix="iceberg-sdk-original-") as temp:
        result = qualify(args.fixture.resolve(), Path(temp))
    args.result.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
