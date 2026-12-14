import os
import tempfile
import unittest
from pathlib import Path
from check_independence import check


class Independence(unittest.TestCase):
    def test_current_workspace_and_external_dependency(self):
        with tempfile.TemporaryDirectory(dir=os.environ["ECSPECT_TEST_RUN"]) as temp:
            root = Path(temp)
            package = {"name": "core", "source": None, "manifest_path": str(root / "Cargo.toml")}
            self.assertEqual(check(root, {"packages": [package]}), [])
            package["manifest_path"] = str(root.parent / "ecspect-old/Cargo.toml")
            self.assertIn("external path dependency", check(root, {"packages": [package]})[0])

    def test_embedded_legacy_source_and_symlink_are_refused(self):
        with tempfile.TemporaryDirectory(dir=os.environ["ECSPECT_TEST_RUN"]) as temp:
            root = Path(temp)
            (root / "crates").mkdir()
            source = root / "crates/lib.rs"
            source.write_text('const S: &str = include_str!("../../../ecspect/schema.yml");')
            self.assertTrue(check(root, {"packages": []}))
            source.write_text("// self contained source")
            self.assertEqual(check(root, {"packages": []}), [])
            (root / "crates/alias").symlink_to(root.parent)
            self.assertTrue(check(root, {"packages": []}))

    def test_relative_nickel_import_and_rust_include_cannot_escape(self):
        with tempfile.TemporaryDirectory(dir=os.environ["ECSPECT_TEST_RUN"]) as temp:
            root = Path(temp)
            (root / "catalogue").mkdir()
            (root / "crates").mkdir()
            source = root / "catalogue/main.ncl"
            source.write_text('import "../../pipeline/example.ncl"')
            self.assertTrue(check(root, {"packages": []}))
            source.write_text('{}')
            (root / "crates/lib.rs").write_text('const V: &str = include_str!("../../../../pipeline/fixture");')
            self.assertTrue(check(root, {"packages": []}))

if __name__ == "__main__":
    unittest.main()
