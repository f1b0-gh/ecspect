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


def _column_path(schema, path):
    if not isinstance(path, tuple) or not path or any(not isinstance(p, str) or not p for p in path):
        raise ValueError("A field path must be a nonempty tuple of field names")
    columns = dict(zip(schema.columns, schema.types, strict=True))
    field = columns.get(path[0])
    for name in path[1:]:
        field = dict(field.children).get(name) if field is not None and field.id == "struct" else None
    if field is None or field.id in {"struct", "list", "map", "union", "array"}:
        raise ValueError(f"Unknown or non-scalar event field: {path!r}")
    return "src." + ".".join(map(_identifier, path))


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
        self._schema = schema
        self._query = f"SELECT {_projection(schema)} FROM {SCAN} AS src WHERE {TEXT} >= ? AND {TEXT} < ?"

    def prepare(self, start, end):
        """Bind a fixed window as a reusable DuckDB relation on the same connection."""
        return self._db.sql(self._query, params=(*self._pin, start, end))

    def batches(self, start, end):
        """Stream the matching events in Arrow record batches."""
        return self.prepare(start, end).to_arrow_reader()

    def read(self, start, end):
        """Return the matching rows as a PyArrow table in Iceberg column order."""
        with self.batches(start, end) as batches:
            return batches.read_all()

    def read_matched(self, start, end, fields, evaluate):
        """Call evaluate(projected_batch) and return complete events for its Boolean mask.

        fields maps the evaluator's unique column aliases to tuples of literal Iceberg
        field names. The caller supplies every field its evaluator needs, including
        presence tags if the rule distinguishes an absent value from a null.
        The input scan streams Arrow batches. Memory also grows with the matching IDs
        and the returned full events, as for WindowReader.read().
        """
        if not fields or any(not isinstance(n, str) or not n for n in fields):
            raise ValueError("Supply the evaluator's named event fields")
        if len({n.casefold() for n in fields}) != len(fields):
            raise ValueError("Evaluator field aliases must be distinct")
        import pyarrow as pa
        import pyarrow.compute as pc

        db, pin, schema = self._db, self._pin, self._schema
        if any(n.casefold() == "_row_id" for n in schema.columns):
            raise ValueError("The data schema shadows Iceberg row lineage")
        exprs = [f"{_column_path(schema, path)} AS {_identifier(name)}" for name, path in fields.items()]
        interval = f'{TEXT} >= ? AND {TEXT} < ?'
        params = [*pin, start, end]
        prefix = f'FROM {SCAN} AS src WHERE {interval}'
        projected = db.sql(f'SELECT src."_row_id", {", ".join(exprs)} {prefix}', params=params)
        matches = []
        with projected.to_arrow_reader() as batches:
            for batch in batches:
                ids = batch.column(0)
                if not pa.types.is_int64(ids.type) or ids.null_count:
                    raise ValueError("The selected snapshot requires assigned Iceberg v3 row IDs")
                values = pa.RecordBatch.from_arrays(batch.columns[1:], names=list(fields))
                mask = evaluate(values)
                if not isinstance(mask, pa.BooleanArray) or len(mask) != len(batch):
                    raise ValueError("The evaluator must return one Arrow Boolean per input row")
                selected = pc.filter(ids, mask)
                if len(selected):
                    matches.append(selected)
        if not matches:
            return schema.to_arrow_table()
        ids = pa.chunked_array(matches, type=pa.int64())
        if pc.count_distinct(ids).as_py() != len(ids):
            raise ValueError("Duplicate lineage in the selected Iceberg rows")
        # Pass a typed BIGINT list as data. Both scans go through Iceberg on the
        # caller's authorized connection and use the exact same version and interval.
        sql = f'SELECT src."_row_id", {_projection(schema)} {prefix} AND src."_row_id" IN (SELECT unnest(?::BIGINT[]))'
        result = db.sql(sql, params=[*params, ids.to_pylist()]).to_arrow_table()
        actual = result.column(0)
        if (len(actual) != len(ids) or pc.count_distinct(actual).as_py() != len(ids)
                or not pc.all(pc.is_in(actual, value_set=ids)).as_py()):
            raise ValueError("Hydrated occurrences differ from the selected snapshot rows")
        return result.remove_column(0)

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
