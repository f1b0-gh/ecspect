"""Regression cases for native byte-preserving, release-bound replay."""
from contextlib import closing
import gzip
import hashlib
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest

import ordered_receipts as ordered


class ReceiptTests(unittest.TestCase):
    def test_class_grouping_preserves_the_registry_population(self):
        identifiers = [f"ocsf.{kind}.operation_{index}" for index in range(5) for kind in ("a", "b")]
        groups = ordered.grouped_preparation(identifiers)
        ordered.check_schedule(groups, identifiers)
        self.assertEqual(groups, [identifiers[:8:2], identifiers[1:8:2], identifiers[8:]])
        for bad in [groups[:-1], [identifiers], [groups[0], groups[0], groups[2]],
                    [*groups, []], [groups[0], groups[1], ["ocsf.a.unknown", identifiers[-1]]]]:
            with self.assertRaises(ValueError):
                ordered.check_schedule(bad, identifiers)

    def test_exact_body_uses_original_decimal_and_unicode_bytes(self):
        raw = '[ {"identity":{"id":"b"},"n":1.230000000000000001,"text":"é"} ]'.encode("utf-8")
        (identity, body), = ordered.receipt_bodies(raw, ["b"])
        self.assertEqual(identity, {"id": "b"})
        self.assertEqual(body, raw[2:-2])
        for bad in [raw + b" []", raw.replace(b'"b"', b'"a"'), raw[:-2], raw + raw]:
            with self.assertRaises((ValueError, KeyError)):
                list(ordered.receipt_bodies(bad, ["b"]))

    def test_host_bindings_and_failure_do_not_publish_replayed_rows(self):
        def digest(raw):
            return hashlib.sha256(raw).hexdigest()

        bindings = {"catalogue_sha256": "tree", "source_commit": "commit", "worker_sha256": "binary",
                    "ocsf_version": "1.10.0"}
        identity = {"id": "rule", "catalogue_sha256": "tree", "rule_sha256": "rule-bytes",
                    "source": {"version": "1.10.0", "nickel_sha256": "release-bytes"}}
        body = json.dumps({"identity": identity}).encode()
        raw = b"[" + body + b"]\n"
        with tempfile.TemporaryDirectory() as work, closing(sqlite3.connect(":memory:")) as connection:
            directory = Path(work)
            connection.execute("CREATE TABLE receipts (id TEXT PRIMARY KEY, body BLOB NOT NULL)")
            (directory / "000000.json").write_bytes(raw)
            (directory / "000000.stderr").write_bytes(b"")
            receipt = dict(bindings, ordinal=0, ids=["rule"], exit_code=0, pod="a", node="b",
                           node_uid="c", provider_id="d", stdout_sha256=digest(raw), stderr_sha256=digest(b""))
            path = directory / "000000.receipt.json"
            def admit():
                return ordered.admit_batch(connection, directory, 0, ["rule"], bindings,
                                           {"rule": "rule-bytes"}, "release-bytes")
            for changes in [{"exit_code": 1}, {"ocsf_version": "1.9.0"}, {"stdout_sha256": "other"},
                            {"worker_sha256": "other"}, {"ids": ["different"]}, {"node_uid": ""}]:
                path.write_text(json.dumps(dict(receipt, **changes)))
                with self.assertRaises(ValueError), connection:
                    admit()
                self.assertEqual(connection.execute("SELECT COUNT(*) FROM receipts").fetchone(), (0,))
            path.write_text(json.dumps(receipt))
            with connection:
                self.assertEqual(admit(), "d")
            (compressed,), = connection.execute("SELECT body FROM receipts")
            self.assertEqual(gzip.decompress(compressed), body)
            with self.assertRaises(sqlite3.IntegrityError), connection:
                admit()
            self.assertEqual(connection.execute("SELECT COUNT(*) FROM receipts").fetchone(), (1,))


if __name__ == "__main__":
    unittest.main()
