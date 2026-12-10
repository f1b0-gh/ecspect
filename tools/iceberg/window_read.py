#!/usr/bin/env python3
"""Read full ECSpect events in a half-open source-text window from an Iceberg snapshot."""

import argparse
import json
import sys
from urllib.parse import urlsplit

import duckdb


SCAN = "iceberg_scan(?, snapshot_from_id=?)"
STAMP = 'src."@timestamp"'
VALUE = STAMP + '."value"'
TEXT = VALUE + '."text"'


def _identifier(name):
    return '"' + name.replace('"', '""') + '"'


def _pack(struct_type, path, replacements):
    fields = []
    for name, _ in struct_type.children:
        quoted = _identifier(name)
        expression = replacements.get(name, f"{path}.{quoted}")
        fields.append(f"{quoted} := {expression}")
    return "struct_pack(" + ", ".join(fields) + ")"


def _projection(relation):
    columns = dict(zip(relation.columns, relation.types, strict=True))
    timestamp = columns.get("@timestamp")
    if timestamp is None or timestamp.id != "struct":
        return "*"
    value = dict(timestamp.children).get("value")
    if value is None or value.id != "struct":
        return "*"
    text = dict(value.children).get("text")
    if text is None or text.id != "varchar":
        return "*"

    # A matching leaf guarantees both enclosing structs exist. Referencing their
    # children separately lets DuckDB push the leaf predicate into the manifest scan.
    packed_value = _pack(value, VALUE, {})
    packed_stamp = _pack(timestamp, STAMP, {"value": packed_value})
    return f'* REPLACE ({packed_stamp} AS "@timestamp")'


class WindowReader:
    """Bind the full-event projection once for repeated windows on immutable metadata."""

    def __init__(self, db, metadata, snapshot_id):
        location = str(metadata)
        if not urlsplit(location).path.endswith((".metadata.json", ".metadata.json.gz")):
            raise ValueError("Supply the versioned Iceberg metadata JSON file")
        if snapshot_id is None:
            raise ValueError("Supply the snapshot ID recorded in the metadata")
        self._db = db
        self._pin = (location, snapshot_id)
        schema = db.sql(f"SELECT * FROM {SCAN} LIMIT 0", params=self._pin)
        self._query = f"SELECT {_projection(schema)} FROM {SCAN} AS src WHERE {TEXT} >= ? AND {TEXT} < ?"

    def batches(self, start, end):
        """Stream the matching events in Arrow record batches."""
        return self._db.sql(self._query, params=(*self._pin, start, end)).to_arrow_reader()

    def read(self, start, end):
        """Return the matching rows as a PyArrow table in Iceberg column order."""
        with self.batches(start, end) as batches:
            return batches.read_all()

    def profile(self, start, end):
        """Execute the same projection and report the Iceberg scan operator's actual counts."""
        profile = self._db.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + self._query,
                                   [*self._pin, start, end]).fetchone()[1]
        nodes = list(json.loads(profile)["operator"])
        rows = None
        scan = None
        while nodes:
            node = nodes.pop()
            nodes.extend(node.get("children", []))
            if node["type"] == "EXPLAIN_ANALYZE":
                result, = node["children"]
                rows = result["intermediate_rows"]
                if result["type"] == "EMPTY_RESULT":
                    return {"rows": 0, "files_opened": 0, "row_groups_scanned": 0}
            if node["type"] == "TABLE_SCAN" and node["extra_info"].get("Function") == "ICEBERG_SCAN":
                scan = node
        if rows is None or scan is None:
            raise ValueError("DuckDB did not report the Iceberg scan and its output cardinality")
        return {"rows": rows, "files_opened": int(scan["extra_info"]["Total Files Read"]),
                "row_groups_scanned": scan["row_groups_scanned"]}


def read_window(db, metadata, snapshot_id, start, end):
    return WindowReader(db, metadata, snapshot_id).read(start, end)


def profile_window(db, metadata, snapshot_id, start, end):
    return WindowReader(db, metadata, snapshot_id).profile(start, end)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("metadata", help="versioned Iceberg metadata JSON file")
    parser.add_argument("snapshot_id", type=int)
    parser.add_argument("start", help="inclusive timestamp text")
    parser.add_argument("end", help="exclusive timestamp text")
    parser.add_argument("--profile", action="store_true", help="emit execution counts as JSON instead of Arrow IPC")
    args = parser.parse_args()
    with duckdb.connect() as db:
        db.execute("LOAD iceberg")
        reader = WindowReader(db, args.metadata, args.snapshot_id)
        if args.profile:
            print(json.dumps(reader.profile(args.start, args.end)))
        else:
            import pyarrow.ipc as ipc

            with reader.batches(args.start, args.end) as batches:
                with ipc.new_stream(sys.stdout.buffer, batches.schema) as writer:
                    for batch in batches:
                        writer.write_batch(batch)


if __name__ == "__main__":
    main()
