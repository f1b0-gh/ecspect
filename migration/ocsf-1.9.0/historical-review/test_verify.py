"""Mutation checks for role, typed markers, source pin, ordering and complete 1.9 identities."""
from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest

import verify

SHA = "1" * 64
CANONICAL = "classes.account_change.attributes.malware"
DECLARATION = "ocsf.account_change.malware"
SCHEMA = {"classes": {"account_change": {"uid": 3001, "attributes": {"malware": {"type": "object_t"}}}}}
REGISTRY = {DECLARATION: "account_change_malware_occurrences.ncl"}


def evidence():
    return {
        "id": 32574, "canonical": CANONICAL, "source": "class:account_change.malware",
        "target_type": "object", "group": "native:" + DECLARATION, "target": "threat.software",
        "source_resolution_json": {"canonical": CANONICAL},
        "provenance_json": {"declaration": "correspondences/native/" + REGISTRY[DECLARATION],
                            "identity": {"source": {"version": "1.9.0", "nickel_sha256": verify.REFERENCE,
                                                    "class": "account_change", "class_uid": 3001},
                                         "id": DECLARATION, "rule_sha256": SHA, "catalogue_sha256": SHA}},
        "target_context_json": {"role": "record_malware_owner",
                                "predicate": {"emitted_markers": {"type": "Malware"}, "source_any_of": [["name"], ["uid"]]}}}


class HistoricalReviewTests(unittest.TestCase):
    def setUp(self):
        self.row = evidence()
        self.proof = {"target_type": "object", "rule_sha256": SHA, "declaration": DECLARATION,
                      "definition_sha256": verify.digest_json({"type": "object_t"}),
                      "proof": {"target_context_json": deepcopy(self.row["target_context_json"])}}

    def check(self):
        return verify.check_native(self.row, self.proof, SCHEMA, REGISTRY, SHA)

    def test_original_csv_preserves_optional_target_type(self):
        cells = verify.historical_extracts(Path(__file__).parent)
        self.assertEqual(len(cells), 42)
        self.assertEqual(cells[11861]["target_type"], "")
        self.assertEqual(cells[11855]["target_type"], "keyword")

    def test_exact_native_source_owner_and_marker(self):
        self.assertEqual(self.check()["mapping_row_id"], 32574)
        self.row["target_context_json"]["predicate"]["emitted_markers"]["type"] = "Tool"
        with self.assertRaises(ValueError):
            self.check()

    def test_mismatched_release_uid_and_source_owner(self):
        for key, value in [("version", "1.10.0"), ("nickel_sha256", SHA), ("class_uid", 42)]:
            with self.subTest(key=key):
                self.row = evidence()
                self.row["provenance_json"]["identity"]["source"][key] = value
                with self.assertRaises(ValueError):
                    self.check()
        self.row = evidence()
        self.row["source"] = "class:compliance_finding.malware"
        with self.assertRaises(ValueError):
            self.check()

    def test_compound_array_order_cannot_change(self):
        self.row["target_context_json"]["predicate"]["source_any_of"].reverse()
        with self.assertRaises(ValueError):
            self.check()

    def test_missing_scoped_array_descendant_requires_new_review(self):
        gap = {"class:compliance_finding.compliance.checks": [(11882, {"target": "*"})]}
        with self.assertRaisesRegex(ValueError, "11882"):
            verify.check_open_branches("class:compliance_finding.compliance.checks[].resource", "entity.target", 42, gap)
        verify.check_open_branches("class:compliance_finding.resources", "entity.target", 42, gap)
        verify.check_open_branches("class:other.compliance.checks[].resource", "entity.target", 42, gap)

    def test_all_42_original_decision_keys_and_legitimate_partial_proofs(self):
        originals = json.loads((Path(__file__).parent / "1.9.0.json").read_text())
        by_id = {r["id"]: r for r in originals}
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            (root / "evidence").write_text("test")
            rows = [{**{k: row[k] for k in verify.IDENTITY}, "reason": "Named evidence", "alternative": "Preserve raw source",
                     "evidence": ["evidence"], "disposition": "accepted_historical_only", "replacements": [], "missing": []}
                    for row in originals]
            verify.validate_policy(rows, by_id, root)
            for field in ("source", "target", "group"):
                with self.subTest(field=field):
                    bad = deepcopy(rows)
                    bad[0][field] += ".other"
                    with self.assertRaisesRegex(ValueError, "Historical identity"):
                        verify.validate_policy(bad, by_id, root)
            with self.assertRaisesRegex(ValueError, "42 unique"):
                verify.validate_policy(rows[:-1] + [rows[0]], by_id, root)
            rows[0]["disposition"] = "missing_binding"
            with self.assertRaisesRegex(ValueError, "lacks a source"):
                verify.validate_policy(rows, by_id, root)
            rows[0]["missing"] = [{"source": "class:account_change.malware", "target": "threat.software.type"}]
            rows[0]["replacements"] = [self.proof]
            verify.validate_policy(rows, by_id, root)


if __name__ == "__main__":
    unittest.main()
