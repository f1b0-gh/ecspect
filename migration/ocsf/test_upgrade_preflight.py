import copy
import gzip
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from upgrade_preflight import check_observables, check_packages, check_scope, check_stage, verify_tree


class UpgradePreflightTests(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name)

    def test_stage_refuses_changed_receipt_missing_fixture_and_parent_path(self):
        fixture = self.root / "reference.ncl"
        fixture.write_text("schema")
        receipt = self.root / "report.json"
        def report(name):
            digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
            receipt.write_text(json.dumps({"format_version": 1, "status": "passed", "website_fixtures": {name: digest}}))
            return hashlib.sha256(receipt.read_bytes()).hexdigest()
        pin = report(fixture.name)
        self.assertEqual(check_stage(self.root, receipt, pin), 1)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            check_stage(self.root, receipt, "f" * 64)
        with self.assertRaisesRegex(ValueError, "escapes"):
            check_stage(self.root, receipt, report("../other"))
        pin = report(fixture.name)
        fixture.unlink()
        with self.assertRaises(FileNotFoundError):
            check_stage(self.root, receipt, pin)

    def test_comparison_requires_every_page_and_its_content(self):
        expected = self.root / "expected"
        staged = self.root / "staged"
        expected.mkdir()
        staged.mkdir()
        (expected / "classes-0001.json").write_text('[1]')
        with self.assertRaisesRegex(ValueError, "classes-0001.json"):
            verify_tree(expected, staged)
        (staged / "classes-0001.json").write_text('[2]')
        with self.assertRaisesRegex(ValueError, "classes-0001.json"):
            verify_tree(expected, staged)

    def test_scope_fixture_is_pinned_to_the_native_policy(self):
        schema = {"objects": {}, "classes": {}}
        fixture = {"compiled_sha256": "a", "scope_policy_sha256": "b", "excluded_deprecated_owners": {}}
        self.assertEqual(check_scope(schema, fixture, "a", "b"), 0)
        with self.assertRaisesRegex(ValueError, "scope"):
            check_scope(schema, fixture, "a", "c")

    def test_custom_composition_requires_refusal_and_source_free_replay_on_each_release(self):
        versions = ["2.0.0", "2.1.0"]
        releases = {v: {"ocsf_version": v, "acquisition_removed_before_replay": True,
                        "event_validation_without_sources": True, "crossed_pin_refused": "bad pin",
                        "composition_fingerprint": "a" * 64} for v in versions}
        report = {"maintained_regressions": {"releases": releases}}
        self.assertEqual(set(check_packages(report, versions)), set(versions))
        releases[versions[1]]["crossed_pin_refused"] = ""
        with self.assertRaisesRegex(ValueError, versions[1]):
            check_packages(report, versions)

    def test_observable_receipt_authenticates_the_actual_control_vectors(self):
        digest = lambda data: hashlib.sha256(data).hexdigest()
        inputs = b'[{}]'
        outputs = b'{}\n'
        pins = {"ocsf_version": "2.0.0", "declared": 1, "tested": 1, "total_records": 1,
                "source": "a" * 40, "input_sha256": digest(inputs), "output_sha256": digest(outputs)}
        (self.root / "qualification.json").write_text(json.dumps(pins))
        for name, data in [("cases.json.gz", inputs), ("expected.ndjson.gz", outputs)]:
            (self.root / name).write_bytes(gzip.compress(data))
        arm = {"source_commit": pins["source"], "cases": 1, "input_sha256": digest(inputs),
               "output_sha256": digest(outputs), "differences": [], "equal_bytes": True}
        report = {"cases_per_release": 1, "registry_recipes": 1, "diagnostics": 0, "differences": 0,
                  "before": arm, "after": copy.deepcopy(arm)}
        self.assertEqual(check_observables(self.root, "2.0.0", report)["cases_per_release"], 1)
        report["after"]["source_commit"] = "b" * 40
        report["after"]["output_sha256"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "after"):
            check_observables(self.root, "2.0.0", report)
        (self.root / "cases.json.gz").write_bytes(gzip.compress(b'[]'))
        with self.assertRaisesRegex(ValueError, "cases.json.gz"):
            check_observables(self.root, "2.0.0", report)
