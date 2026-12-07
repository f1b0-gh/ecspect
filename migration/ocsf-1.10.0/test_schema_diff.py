import json
import tempfile
import unittest
from pathlib import Path

from schema_diff import compare, read_schema, write_comparison


class SchemaDiffTests(unittest.TestCase):
    def test_lossless_paths_and_both_change_kinds(self):
        old = {"objects": {"example": {"a/b": False, "x~y": None, "caption": "Before", "list": [True]}}}
        new = {"objects": {"example": {"a/b": 0, "x~z": None, "caption": "After", "list": [1]}}}
        changes = {row["path"]: row for row in compare(old, new)}
        self.assertEqual(len(changes), 5)
        self.assertIs(changes["/objects/example/a~1b"]["before"], False)
        self.assertEqual(changes["/objects/example/a~1b"]["kind"], "schema")
        self.assertEqual(changes["/objects/example/caption"]["kind"], "editorial")
        self.assertEqual(changes["/objects/example/x~0y"]["op"], "remove")
        self.assertIsNone(changes["/objects/example/x~0z"]["after"])
        self.assertEqual(changes["/objects/example/list"]["op"], "replace")

    def test_sections_are_paged_and_custom_extensions_preserved(self):
        old = {"version": "1.9.0", "objects": {}, "extensions": {}}
        new = {"version": "1.10.0", "objects": {str(n): {} for n in range(101)},
               "extensions": {"demo": {"uid": 850}}, "profiles": {"site": {}}}
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "comparison"
            manifest = write_comparison(old, new, path)
            section = manifest["sections"]["objects"]
            self.assertEqual(section["ops"]["add"], 101)
            self.assertEqual(len(section["files"]), 2)
            self.assertEqual(manifest["sections"]["extensions"]["total"], 1)
            rows = json.loads((path / section["files"][0]).read_bytes())
            self.assertLessEqual(len(rows), 100)
            self.assertEqual(manifest["total"], 104)
            self.assertRaises(FileExistsError, write_comparison, old, new, path)

    def test_failed_comparison_preserves_destination_for_retry(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "comparison"
            with self.assertRaises(ValueError):
                write_comparison({"version": "1"}, {"version": "2", "invalid": float("nan")}, path)
            self.assertFalse(path.exists())
            write_comparison({"version": "1"}, {"version": "2"}, path)

    def test_rejects_duplicate_source_fields(self):
        with tempfile.TemporaryDirectory() as temp:
            p = Path(temp) / "source.json"
            p.write_text('{"version":"1","version":"2"}')
            with self.assertRaisesRegex(ValueError, "duplicate"):
                read_schema(p)


if __name__ == "__main__":
    unittest.main()
