"""Run from the repository root with the five JARs pinned in v3_interop.py.

ECSPECT_ICEBERG_JARS=/path/to/jars python -m unittest discover -s tools/iceberg -v
"""

from contextlib import ExitStack
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

import duckdb
import pyarrow as pa
import pyarrow.parquet as pq

from window_read import WindowReader, _projection, profile_window, read_window


HERE = Path(__file__).resolve().parent
INTEROP = HERE.parents[1] / "migration/ocsf-1.10.0/historical-review/iceberg-read/v3"
TIMES = [f"2026-11-20T12:00:0{i}Z" for i in range(5)]
TEXT_FILTER = 'src."@timestamp"."value"."text" >= ? AND src."@timestamp"."value"."text" < ?'
VALUE_TYPE = pa.struct([("text", pa.string()), ('tag"list', pa.list_(pa.string()))])
STAMP_TYPE = pa.struct([("value", VALUE_TYPE), ("quality", pa.int32())])
SCHEMA = pa.schema([("sequence", pa.int64()), ("@timestamp", STAMP_TYPE), ("items", pa.list_(pa.int64()))])


def event(seq, second, tags, items):
    return {"sequence": seq, "@timestamp": {"value": {"text": TIMES[second], 'tag"list': tags},
                                          "quality": 0}, "items": items}


FIRST = [
    event(9007199254740993, 0, None, []),
    event(2, 1, [], None),
    {"sequence": 3, "@timestamp": None, "items": []},
    {"sequence": 4, "@timestamp": {"value": None, "quality": 4}, "items": [None]},
    {"sequence": 5, "@timestamp": {"value": {"text": None, 'tag"list': ["x"]}, "quality": None}, "items": []},
]
SECOND = [event(6, 2, ["a", None], [7, 7]), event(6, 2, ["a", None], [7, 7])]


class ProjectionTests(unittest.TestCase):
    def test_only_matching_parents_are_repacked(self):
        data = pa.Table.from_pylist(FIRST + SECOND, schema=SCHEMA)
        with duckdb.connect() as db:
            db.register("src", data)
            projection = _projection(db.table("src"))
            suffix = " FROM src WHERE " + TEXT_FILTER
            params = [TIMES[0], TIMES[3]]
            actual = db.sql("SELECT " + projection + suffix, params=params).to_arrow_table()
            reference = db.sql("SELECT *" + suffix, params=params).to_arrow_table()
        self.assertEqual(actual.schema, reference.schema)
        self.assertEqual(actual.to_pylist(), FIRST[:2] + SECOND)

    def test_other_types_use_full_projection(self):
        with duckdb.connect() as db:
            for value in ["NULL::INT", "{'value': 1}", "{'value': {'text': 3}}", "{'other': 1}"]:
                with self.subTest(value=value):
                    self.assertEqual(_projection(db.sql(f'SELECT {value} AS "@timestamp"')), "*")


@unittest.skipUnless(os.environ.get("ECSPECT_ICEBERG_JARS"), "set ECSPECT_ICEBERG_JARS to the pinned v3 JAR directory")
class IcebergWindowTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        from pyiceberg.io.pyarrow import _pyarrow_to_schema_without_ids
        from pyiceberg.schema import assign_fresh_schema_ids

        sys.path.insert(0, str(INTEROP))
        try:
            from v3_interop import classpath
        finally:
            sys.path.pop(0)
        jars = classpath(Path(os.environ["ECSPECT_ICEBERG_JARS"]), fetch=False)
        temp = TemporaryDirectory(prefix="window-regression-")
        cls.addClassCleanup(temp.cleanup)
        work = Path(temp.name).resolve()
        table = work / "table"
        files = [work / "first.parquet", work / "second.parquet"]
        cls.files = files
        for path, rows in zip(files, [FIRST, SECOND], strict=True):
            pq.write_table(pa.Table.from_pylist(rows, schema=SCHEMA), path)
        schema = assign_fresh_schema_ids(_pyarrow_to_schema_without_ids(SCHEMA))
        schema_file = work / "schema.json"
        schema_file.write_text(schema.model_dump_json(by_alias=True))
        java = ["java", "-XX:ActiveProcessorCount=1", "-Xmx256m", "-cp", jars]
        appends = subprocess.check_output(
            [*java, INTEROP / "NestedV3.java", schema_file, table, *files], text=True, timeout=90)
        cls.first, cls.second = [int(line.split("\t")[3]) for line in appends.splitlines()]
        deletion = subprocess.check_output(
            [*java, HERE / "tests/WindowDelete.java", table, files[0]], text=True, timeout=90)
        cls.after_delete = int(deletion.strip())
        cls.metadata = table / "metadata/v5.metadata.json"
        cls.db = duckdb.connect()
        cls.addClassCleanup(cls.db.close)
        cls.db.execute("LOAD iceberg")
        cls.db.execute("SET threads=1")

    def reference(self, snapshot, start, end):
        return self.db.sql("SELECT * FROM iceberg_scan(?, snapshot_from_id=?) AS src WHERE " + TEXT_FILTER,
                           params=[str(self.metadata), snapshot, start, end]).to_arrow_table()

    def test_full_rows_actual_file_opens_and_boundaries(self):
        reader = WindowReader(self.db, self.metadata, self.second)
        for lo, hi, wanted, files in [
                (0, 1, FIRST[:1], 1), (1, 2, FIRST[1:2], 1), (2, 3, SECOND, 1),
                (3, 4, [], 0), (0, 3, FIRST[:2] + SECOND, 2), (1, 1, [], 0)]:
            with self.subTest(window=(lo, hi)):
                args = (TIMES[lo], TIMES[hi])
                actual = reader.read(*args)
                self.assertEqual(actual.schema, self.reference(self.second, *args).schema)
                self.assertEqual(sorted(actual.to_pylist(), key=lambda row: row["sequence"]),
                                 sorted(wanted, key=lambda row: row["sequence"]))
                self.assertEqual(reader.profile(*args),
                                 {"rows": len(wanted), "files_opened": files, "row_groups_scanned": files})

    def test_prepared_windows_keep_their_own_bounds_and_snapshot(self):
        before = WindowReader(self.db, self.metadata, self.second)
        after = WindowReader(self.db, self.metadata, self.after_delete)
        first = before.prepare(TIMES[0], TIMES[1])
        second = before.prepare(TIMES[2], TIMES[3])
        deleted = after.prepare(TIMES[0], TIMES[1])
        self.assertEqual(second.to_arrow_table().to_pylist(), SECOND)
        with first.to_arrow_reader() as stream:
            self.assertEqual(stream.read_all().to_pylist(), FIRST[:1])
        self.assertEqual(deleted.to_arrow_table().num_rows, 0)
        self.assertEqual(first.to_arrow_table().to_pylist(), FIRST[:1])

    def test_matched_events_hydrate_only_selected_lineage_on_the_pinned_snapshot(self):
        import pyarrow.compute as pc

        fields = {'stamp"quality': ("@timestamp", "quality"), "seq": ("sequence",)}
        for sid in (self.first, self.second, self.after_delete):
            reader = WindowReader(self.db, self.metadata, sid)
            reference = self.reference(sid, TIMES[0], TIMES[3])
            for cutoff in (2, 6, 9007199254740993):
                with self.subTest(snapshot=sid, cutoff=cutoff):
                    def select(batch):
                        self.assertEqual(batch.schema.names, list(fields))
                        return pc.greater(batch["seq"], cutoff)

                    actual = reader.read_matched(TIMES[0], TIMES[3], fields, select)
                    expected = reference.filter(pc.greater(reference["sequence"], cutoff))
                    self.assertEqual(actual.schema, expected.schema)
                    self.assertEqual(actual.sort_by("sequence").to_pylist(),
                                     expected.sort_by("sequence").to_pylist())
        with self.assertRaises(ValueError):
            reader.read_matched(TIMES[0], TIMES[3], {"bad": ("@timestamp", "absent")}, select)
        with self.assertRaises(ValueError):
            reader.read_matched(TIMES[0], TIMES[3], fields, lambda _: pa.array([True, True, True, True, True]))

    def test_pruned_files_can_be_offline_during_binding_and_read(self):
        with ExitStack() as stack:
            for path, lo, hi, expected in [(self.files[1], 0, 1, FIRST[:1]), (self.files[0], 3, 4, [])]:
                offline = path.with_suffix(".offline")
                path.rename(offline)
                stack.callback(offline.rename, path)
                with duckdb.connect() as db:
                    db.execute("LOAD iceberg")
                    actual = read_window(db, self.metadata, self.second, TIMES[lo], TIMES[hi])
                    self.assertEqual(actual.to_pylist(), expected)

    def test_snapshot_schema_evolution_and_deletion_vector(self):
        args = (TIMES[0], TIMES[3])
        for snapshot, sequences in [(self.first, [2, 9007199254740993]),
                                    (self.second, [2, 6, 6, 9007199254740993]),
                                    (self.after_delete, [2, 6, 6])]:
            with self.subTest(snapshot=snapshot):
                actual = read_window(self.db, self.metadata, snapshot, *args)
                reference = self.reference(snapshot, *args)
                self.assertEqual(actual.schema, reference.schema)
                self.assertEqual(actual.sort_by("sequence").to_pylist(), reference.sort_by("sequence").to_pylist())
                self.assertEqual(sorted(actual.column("sequence").to_pylist()), sequences)
                self.assertEqual(profile_window(self.db, self.metadata, snapshot, *args)["rows"], len(sequences))
                value = actual.schema.field("@timestamp").type.field("value").type
                self.assertEqual("precision" in value.names, snapshot == self.after_delete)


if __name__ == "__main__":
    unittest.main()
