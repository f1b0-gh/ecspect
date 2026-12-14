import gzip
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from csv_release import prepare_release, verify_downloads


class CsvReleaseTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.audit = self.root / "audit"
        self.audit.mkdir()
        summary = {"ocsf_version": "1.10.0", "groups": 1, "class_routes": {"rows": [{}]},
                   "mapping_rows": 1, "unlinked_attributes": 0, "excluded_attributes": 0}
        (self.audit / "summary.json").write_text(json.dumps(summary))
        for name, first in [("class-correspondences", "source_class"),
                            ("correspondence-groups", "group"), ("field-correspondences", "row_kind")]:
            (self.audit / (name + ".csv")).write_bytes(
                (first + ',evidence\r\nmapping,"first line\r\nnext line, with a comma"\r\n').encode())
        self.commit = "a" * 40

    def test_exact_native_bytes_row_counts_and_reproducible_gzip(self):
        for dest in ("first", "second"):
            prepare_release([self.audit], self.commit, self.root / dest)
        first = self.root / "first"
        manifest = json.loads((first / "csv-manifest.json").read_text())
        self.assertEqual(self.commit, manifest["native_commit"])
        self.assertEqual(3, len(manifest["exports"]))
        for row in manifest["exports"]:
            name = row["name"]
            raw = (self.audit / name.removeprefix("1.10.0-")).read_bytes()
            packed = (first / (name + ".gz")).read_bytes()
            self.assertEqual(raw, (first / name).read_bytes())
            self.assertEqual(raw, gzip.decompress(packed))
            self.assertEqual(packed, (self.root / "second" / (name + ".gz")).read_bytes())
            self.assertEqual((row["rows"], row["bytes"], row["gzip_bytes"]), (1, len(raw), len(packed)))
            self.assertEqual(row["sha256"], hashlib.sha256(raw).hexdigest())
            self.assertEqual(row["gzip_sha256"], hashlib.sha256(packed).hexdigest())
        self.assertEqual(manifest["exports"][-1]["row_kinds"], {"mapping": 1})

    def test_readback_detects_a_changed_release_asset(self):
        dest = self.root / "release"
        prepare_release([self.audit], self.commit, dest)
        manifest = dest / "csv-manifest.json"
        verify_downloads(manifest, dest.as_uri())
        (dest / "1.10.0-class-correspondences.csv.gz").write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "digest differs"):
            verify_downloads(manifest, dest.as_uri())

    def test_rejects_a_complete_but_missing_native_record(self):
        field = self.audit / "field-correspondences.csv"
        field.write_bytes(field.read_bytes().split(b"\r\n")[0] + b"\r\n")
        dest = self.root / "release"
        with self.assertRaisesRegex(ValueError, "native summary"):
            prepare_release([self.audit], self.commit, dest)
        self.assertFalse(dest.exists())

    def test_rejects_a_modified_public_manifest_with_the_same_json_values(self):
        dest = self.root / "release"
        prepare_release([self.audit], self.commit, dest)
        reference = self.root / "qualified.json"
        public = dest / "csv-manifest.json"
        reference.write_bytes(public.read_bytes())
        public.write_bytes(public.read_bytes() + b" ")
        with self.assertRaisesRegex(ValueError, "manifest differs"):
            verify_downloads(reference, dest.as_uri())

    def test_rejects_repeated_versions_and_incomplete_rows_without_publishing(self):
        dest = self.root / "release"
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            prepare_release([self.audit, self.audit], self.commit, dest)
        self.assertFalse(dest.exists())
        with (self.audit / "field-correspondences.csv").open("a") as out:
            out.write("source_excluded\n")
        with self.assertRaisesRegex(ValueError, "columns"):
            prepare_release([self.audit], self.commit, dest)
        self.assertFalse(dest.exists())
