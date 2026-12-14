import json
from pathlib import Path
import subprocess
import tempfile
import unittest

from compare_releases import nickel_literal, resolve_release


class ReleaseRefTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.git("init", "--quiet")
        (self.repo / "version.json").write_text(json.dumps({"version": "1.10.0"}))
        self.git("add", "version.json")
        self.git("-c", "user.name=Unit Test", "-c", "user.email=test@example.invalid",
                 "commit", "-qm", "Release")
        self.git("tag", "1.10")
        self.commit = self.git("rev-parse", "HEAD")

    def git(self, *args):
        return subprocess.check_output(["git", "-C", self.repo, *args], text=True).strip()

    def test_renders_data_literals_without_evaluating_interpolation(self):
        value = {"q": [False, None, 2], "%{field}": "a\t%{literal}\x00"}
        self.assertEqual(nickel_literal(value), r'{"\%{field}"="a\t\%{literal}\x00","q"=[false,null,2]}')

    def test_records_the_exact_published_commit_for_tags_and_commit_ids(self):
        for ref in ("1.10", self.commit):
            with self.subTest(ref=ref):
                result = resolve_release(self.repo, "1.10.0", ref)
                self.assertEqual(result["commit"], self.commit)
                self.assertEqual(result["version"], "1.10.0")

    def test_rejects_mislabeled_ref_and_moving_branch(self):
        self.git("branch", "moving-release")
        with self.assertRaisesRegex(ValueError, "declares 1.10.0"):
            resolve_release(self.repo, "1.11.0", "1.10")
        with self.assertRaisesRegex(ValueError, "tag or full commit"):
            resolve_release(self.repo, "1.10.0", "moving-release")


if __name__ == "__main__":
    unittest.main()
