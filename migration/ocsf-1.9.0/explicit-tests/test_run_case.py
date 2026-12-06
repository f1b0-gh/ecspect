"""Regression coverage for helper-owned environment fixtures in exact libtest replays."""
from pathlib import Path
import tempfile
import unittest

from run_case import digest, execute


class RequiredFixtureTests(unittest.TestCase):
    def test_exact_name_and_supplemental_fixture_are_independent(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            fixture = directory / "timezone-cases.json"
            fixture.write_text("{}")
            source = directory / "test.rs"
            source.write_text("// fixture test")
            binary = directory / "test"
            binary.write_text(
                "#!/bin/sh\n"
                "set -eu\n"
                '[ "$3" = "temporal_family::ordinary" ]\n'
                'if [ "$4" = "--list" ]; then echo "temporal_family::ordinary: test"; exit; fi\n'
                '[ -f "$ECSPECT_TIMEZONE_CASES" ]\n'
                'echo "test result: ok. 1 passed; 0 failed; 0 ignored;"\n'
            )
            binary.chmod(0o700)
            test = {"target_name": "conversion", "exact_test_name": "temporal_family::ordinary",
                    "source": source.name, "source_sha256": digest(source),
                    "required_fixture_environment": {"ECSPECT_TIMEZONE_CASES": fixture.name}}
            inventory = {"tests": [test], "source_commit": "fixture",
                         "source_nickel_sha256": "fixture", "fixture_members": {},
                         "supplemental_members": {fixture.name: digest(fixture)}}
            job = {"test_name": test["exact_test_name"], "target_name": "conversion",
                   "fixture_members": [], "env": {}, "output": str(directory / "output")}
            result = execute(job, binary, directory, inventory, directory)
            self.assertTrue(result["passed"])
            self.assertEqual(result["supplemental_fixtures"], {fixture.name: digest(fixture)})
            fixture.write_text('{"changed":true}')
            job["output"] = str(directory / "changed")
            with self.assertRaisesRegex(ValueError, "supplemental fixture mismatch"):
                execute(job, binary, directory, inventory, directory)


if __name__ == "__main__":
    unittest.main()
