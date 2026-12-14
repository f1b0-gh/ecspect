#!/usr/bin/env python3
"""Exercise the released Ursus importer and Apache Iceberg Java against one native file."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
from tempfile import NamedTemporaryFile, TemporaryDirectory
from urllib.parse import unquote, urlparse
from urllib.request import urlopen

import duckdb
import pyarrow as pa
import pyarrow.parquet as pq
import pyiceberg
from pyiceberg.avro.file import AvroFile
from pyiceberg.catalog.sql import SqlCatalog
from pyiceberg.expressions import And, GreaterThanOrEqual, LessThan
from pyiceberg.io.pyarrow import _pyarrow_to_schema_without_ids
from pyiceberg.schema import assign_fresh_schema_ids
from pyiceberg.table import StaticTable


FIXTURE = "044926c18fd6efeb04e7cb14a7a0d354e74eced4f96a2c35dde647381678ba9d"
PUBLISHER = "d2e1457fe2c5208cbd9009060bbd19c367cb7382f14c735f0d81d454ab4d7f42"
FIELD = "@timestamp.value.text"
T0, T1, T2, T3 = (f"2026-11-20T12:00:0{i}Z" for i in range(4))

# Maven group, artifact, version, SHA-256 of the distribution JAR.
JARS = [
    ("org.apache.iceberg", "iceberg-spark-runtime-3.5_2.12", "1.12.0",
     "8dd8c90e54ed1a20f2461309d047a255ee56382eb7c0a46162b27a4936fd86dc"),
    ("org.apache.hadoop", "hadoop-client-api", "3.4.2",
     "607c0299f4df33013bd0a0f37c8cf255c635bbaddd247b8fec68c210cc17d19f"),
    ("org.apache.hadoop", "hadoop-client-runtime", "3.4.2",
     "18d071c7f72f8a946677b398a57af9c7afa2dd41a81023c310f99373fec200b3"),
    ("org.slf4j", "slf4j-api", "2.0.17",
     "7b751d952061954d5abfed7181c1f645d336091b679891591d63329c622eb832"),
    ("commons-logging", "commons-logging", "1.3.5",
     "6d7a744e4027649fbb50895df9497d109f98c766a637062fe8d2eabbb3140ba4"),
]


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def classpath(directory, fetch):
    directory.mkdir(exist_ok=True)
    paths = []
    for group, artifact, version, digest in JARS:
        name = f"{artifact}-{version}.jar"
        path = directory / name
        if fetch and not path.exists():
            base = "https://repo.maven.apache.org/maven2"
            url = f"{base}/{group.replace('.', '/')}/{artifact}/{version}/{name}"
            with NamedTemporaryFile(dir=directory, prefix=f".{name}.", suffix=".part") as candidate:
                with urlopen(url, timeout=30) as source:
                    shutil.copyfileobj(source, candidate)
                candidate.flush()
                if sha(Path(candidate.name)) != digest:
                    raise ValueError(f"Downloaded JAR failed its SHA-256 check: {name}")
                try:
                    os.link(candidate.name, path)
                except FileExistsError:
                    pass  # Another writer published first. Verify its bytes below.
        if sha(path) != digest:
            raise ValueError(f"Cached JAR failed its SHA-256 check: {name}")
        paths.append(str(path))
    return os.pathsep.join(paths)


def local(uri):
    parsed = urlparse(uri)
    assert parsed.scheme == "file" and not parsed.netloc
    return Path(unquote(parsed.path))


def row_bag(rows):
    # JSON integers are exact in Python; null, [] and nested object keys remain distinct.
    return Counter(json.dumps(row, ensure_ascii=False, sort_keys=True) for row in rows)


def ursus(work, binary, db, fixture, original):
    env = {
        "URSUS_ICEBERG_WAREHOUSE": str(work / "warehouse"),
        "URSUS_ICEBERG_SQL_URI": f"sqlite://{work}/catalog.db?mode=rwc",
        "URSUS_ICEBERG_CATALOG": "local",
    }
    (work / "warehouse").mkdir()

    def call(action, name, **request):
        value = {"action": action, "identifier": ["demo", name], **request}
        run = subprocess.run([binary], input=json.dumps(value), text=True, capture_output=True,
                             env=env, timeout=15)
        return run.returncode, json.loads(run.stdout) if run.stdout else {}, run.stderr.strip()

    def success(action, name, **request):
        code, result, error = call(action, name, **request)
        assert code == 0, (action, error)
        return result

    schema = assign_fresh_schema_ids(_pyarrow_to_schema_without_ids(original.schema_arrow))
    flat = pa.schema([("event_time_text", pa.string()), ("sequence", pa.int64())])
    results = {}
    catalog = SqlCatalog("local", uri=f"sqlite:///{work}/catalog.db")
    for name, iceberg_schema in (("nested", schema),
                                 ("flat", assign_fresh_schema_ids(_pyarrow_to_schema_without_ids(flat)))):
        head = success("create", name, schema=iceberg_schema.model_dump(by_alias=True))
        assert head["format_version"] == 3 and head["snapshot_id"] is None
        table = catalog.load_table(("demo", name))
        assert table.format_version == 3
        data = local(head["location"]) / "data"
        data.mkdir(exist_ok=True)
        path = data / (name + ".parquet")
        target_rc, _, target_error = call("writer_target", name)
        if name == "nested":
            shutil.copyfile(fixture, path)
        else:
            control = [{"event_time_text": value["@timestamp"]["value"]["text"], "sequence": i}
                       for i, value in enumerate(original.read().to_pylist())]
            pq.write_table(pa.Table.from_pylist(control, schema=flat), path,
                           compression="zstd", store_schema=False)
        prepare_rc, ticket, prepare_error = call(
            "prepare", name, table_uuid=head["table_uuid"], base_metadata=head["base_metadata"],
            operation=hashlib.sha256(name.encode()).hexdigest(), files=[path.as_uri()])
        entry = {"writer_target_rc": target_rc, "prepare_rc": prepare_rc}
        if name == "nested":
            assert sha(path) == FIXTURE and target_rc == prepare_rc == 1
            assert "missing or incompatible Polars field name mapping" in target_error
            assert "expected a flat Parquet schema" in prepare_error
            assert table.name_mapping() is None and table.schema().find_field(FIELD).field_id == 9
            entry.update(writer_target_error=target_error, prepare_error=prepare_error,
                         default_name_mapping=False, timestamp_field_id=9)
            try:
                table.add_files([path.as_uri()])
            except (ValueError, NotImplementedError) as err:
                entry["pyiceberg_add_files_error"] = f"{type(err).__name__}: {err}"
            else:
                raise AssertionError("Requalify PyIceberg's newly supported append separately")
        else:
            assert target_rc == prepare_rc == 0
            committed = success("commit", name, ticket=ticket)
            assert committed["first_row_id"] == 0 and committed["added_rows"] == 5
            entry.update(first_row_id=0, added_rows=5)
        end = success("inspect", name)
        entry.update(format_version=end["format_version"], snapshot=end["snapshot_id"],
                     next_row_id=end["next_row_id"])
        if name == "nested":
            assert entry["snapshot"] is None and entry["next_row_id"] == 0
        else:
            rows = db.execute("SELECT * FROM iceberg_scan(?) ORDER BY sequence",
                              [end["base_metadata"]]).fetchall()
            assert rows == [(T0, i) for i in range(5)] and entry["next_row_id"] == 5
            entry["duckdb_exact_rows"] = len(rows)
        results[name] = entry
    return schema, results


def profile(db, metadata, select, window):
    query = (f"SELECT {select} FROM iceberg_scan(?) "
             'WHERE "@timestamp"."value"."text" >= ? AND "@timestamp"."value"."text" < ?')
    args = [metadata, *window]
    rows = db.sql(query, params=args).to_arrow_table().to_pylist()
    profile = json.loads(db.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + query, args).fetchone()[1])
    operators = list(profile["operator"])
    scans = []
    while operators:
        op = operators.pop()
        operators.extend(op.get("children", []))
        if op["type"] == "TABLE_SCAN":
            scans.append(op)
    assert len(scans) <= 1
    if not scans:
        assert not rows
        return rows, {"rows": 0, "files_opened": 0, "row_groups_scanned": 0}
    op = scans[0]
    assert op["extra_info"]["Function"] == "ICEBERG_SCAN"
    return rows, {"rows": len(rows), "files_opened": int(op["extra_info"]["Total Files Read"]),
                  "row_groups_scanned": op["row_groups_scanned"]}


def apache(work, jars, fixture, original, schema, db):
    schema_file = work / "schema.json"
    schema_file.write_text(schema.model_dump_json(by_alias=True))
    expected = original.read().to_pylist()
    assert len(expected) == 5 and all(r["@timestamp"]["value"]["text"] == T0 for r in expected)
    shifted = original.read().to_pylist()
    for row in shifted:
        row["@timestamp"]["value"]["text"] = T1
    control = work / "shifted.parquet"
    pq.write_table(pa.Table.from_pylist(shifted, schema=original.schema_arrow), control, compression="zstd")
    assert pq.ParquetFile(control).read().to_pylist() == shifted
    target = work / "apache"
    java = shutil.which("java")
    assert java
    proc = subprocess.run(
        [java, "-XX:ActiveProcessorCount=1", "-Xmx256m", "-cp", jars,
         str(Path(__file__).with_name("NestedV3.java")), str(schema_file), str(target), str(fixture), str(control)],
        capture_output=True, text=True, timeout=90, check=True)
    lines = [row.split("\t") for row in proc.stdout.splitlines()]
    assert [(int(i), lo, hi, int(first), int(added)) for i, lo, hi, _, first, added in lines] == [
        (9, T0, T0, 0, 5), (9, T1, T1, 5, 5)]
    current = (target / "metadata/v3.metadata.json").as_uri()
    table = StaticTable.from_metadata(current)
    assert table.format_version == 3 and table.metadata.next_row_id == 10
    snapshots = table.snapshots()
    assert [s.snapshot_id for s in snapshots] == [int(line[3]) for line in lines]
    assert table.schema().find_field(FIELD).field_id == 9
    manifest_lists = {s.manifest_list for s in snapshots}
    manifests = {m.manifest_path for s in snapshots for m in s.manifests(table.io)}
    for uri in manifest_lists | manifests:
        with AvroFile(table.io.new_input(uri)) as avro:
            assert int(avro.header.meta["format-version"]) == 3
    available = {local(task.file.file_path).resolve(): task.file for task in table.scan().plan_files()}
    assert set(available) == {fixture, control}
    bounds = []
    for file, instant, label in ((fixture, T0, "native"), (control, T1, "shifted_control")):
        desc = available[file]
        low, high = desc.lower_bounds[9].decode(), desc.upper_bounds[9].decode()
        file_reader = pq.ParquetFile(file)
        column = next(i for i in range(len(file_reader.schema)) if file_reader.schema.column(i).path == FIELD)
        stats = [file_reader.metadata.row_group(i).column(column).statistics
                 for i in range(file_reader.num_row_groups)]
        assert min(s.min for s in stats) == low == instant == high == max(s.max for s in stats)
        bounds.append({"file": label, "lower": low, "upper": high, "record_count": desc.record_count})
    first_rows = db.sql("SELECT * FROM iceberg_scan(?, snapshot_from_id=?)",
                        params=[current, snapshots[0].snapshot_id]).to_arrow_table().to_pylist()
    latest_rows = db.sql("SELECT * FROM iceberg_scan(?)", params=[current]).to_arrow_table().to_pylist()
    assert row_bag(first_rows) == row_bag(expected) and row_bag(latest_rows) == row_bag(expected + shifted)
    checks = []
    for start, end, rows, needed in ((T0, T1, expected, 1), (T1, T2, shifted, 1), (T2, T3, [], 0),
                                     (T0, T2, expected + shifted, 2)):
        planned = list(table.scan(row_filter=And(GreaterThanOrEqual(FIELD, start),
                                                 LessThan(FIELD, end))).plan_files())
        assert len(planned) == needed
        projections, observed = {}, {}
        for name, select in (("sequence_leaf", 'event.value.sequence.value.value AS sequence'),
                             ("all_columns", "*")):
            observed[name], projections[name] = profile(db, current, select, [start, end])
        assert row_bag(observed["all_columns"]) == row_bag(rows)
        assert sorted(r["sequence"] for r in observed["sequence_leaf"]) == sorted(
            r["event"]["value"]["sequence"]["value"]["value"] for r in rows)
        assert projections["sequence_leaf"]["files_opened"] == needed
        assert projections["all_columns"]["files_opened"] == 2
        assert all(p["row_groups_scanned"] == needed for p in projections.values())
        checks.append({"start": start, "end_exclusive": end,
                       "pyiceberg_planned_files": len(planned), **projections})
    v3_arrow_rows = table.scan(snapshot_id=snapshots[0].snapshot_id).to_arrow().to_pylist()
    differences = []
    for wanted, actual in zip(expected, v3_arrow_rows, strict=True):
        if wanted == actual:
            continue
        if wanted["event"]["value"]["sequence"]["items"] is None and actual["event"]["value"]["sequence"]["items"] == []:
            actual["event"]["value"]["sequence"]["items"] = None
            if actual == wanted:
                differences.append("event.value.sequence.items: null became []")
                continue
        raise AssertionError("Unexpected value difference in the PyIceberg reader")
    return {"catalog": "Apache HadoopTables on a local filesystem", "format_version": 3,
            "snapshots": [{"id": s.snapshot_id, "first_row_id": s.first_row_id, "added_rows": s.added_rows}
                          for s in snapshots], "next_row_id": table.metadata.next_row_id,
            "avro_format_version_verified": 3, "distinct_manifest_lists": len(manifest_lists),
            "distinct_manifests": len(manifests),
            "metric_property": "write.metadata.metrics.column.@timestamp.value.text=full",
            "metric_field_id": 9, "bounds_from_reader_and_manifest": bounds,
            "duckdb_first_snapshot_all_values_equal": len(first_rows),
            "duckdb_latest_snapshot_all_values_equal": len(latest_rows), "windows": checks,
            "pyiceberg_first_snapshot_row_differences": dict(Counter(differences))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("ursus_publisher", type=Path)
    parser.add_argument("receipt", type=Path)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--jars", type=Path, help="directory containing the five pinned Maven JARs")
    group.add_argument("--fetch-jars", type=Path, help="fetch missing JARs into a reusable local directory")
    group.add_argument("--download-jars", action="store_true", help="fetch the pinned JARs into temporary storage")
    args = parser.parse_args()
    fixture, binary = args.fixture.resolve(strict=True), args.ursus_publisher.resolve(strict=True)
    assert sha(fixture) == FIXTURE and sha(binary) == PUBLISHER
    assert (duckdb.__version__, pa.__version__, pyiceberg.__version__) == ("2.0.0", "24.0.0", "0.12.0")
    original = pq.ParquetFile(fixture)
    physical_ids = set(re.findall(r"field_id=(-?\d+)", str(original.schema)))
    assert physical_ids == {"-1"} and original.metadata.num_columns == 47
    java_version = subprocess.run(["java", "-version"], capture_output=True, text=True, check=True).stderr.splitlines()[0]
    with TemporaryDirectory(prefix="ecspect-iceberg-v3-") as temp, duckdb.connect() as db:
        work = Path(temp).resolve()
        db.execute("LOAD iceberg")
        db.execute("SET threads=1")
        cache = args.jars or args.fetch_jars
        jars = classpath(cache.resolve() if cache else work / "jars", args.jars is None)
        schema, native = ursus(work, binary, db, fixture, original)
        result = apache(work, jars, fixture, original, schema, db)
    assert sha(fixture) == FIXTURE
    receipt = {"fixture": {"sha256_before_and_after": FIXTURE, "bytes": fixture.stat().st_size,
                           "physical_columns": 47, "physical_field_ids": False, "native_rows": 5,
                           "native_metadata_keys": sorted(x.decode() for x in original.metadata.metadata)},
               "versions": {"duckdb": duckdb.__version__, "pyarrow": pa.__version__, "pyiceberg": pyiceberg.__version__,
                            "java": java_version, "ursus_release": "ursus-page-v0.1.0", "ursus_publisher_sha256": PUBLISHER,
                            "maven_sha256": {f"{a}-{v}.jar": digest for _, a, v, digest in JARS}},
               "ursus_same_sql_catalog_separate_tables": native, "apache_independent_nested": result}
    args.receipt.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
