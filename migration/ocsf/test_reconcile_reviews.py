"""Refuse incomplete or stale mapping decisions even when the totals match."""
import copy
import csv
import hashlib
import io
import json
import tarfile
from pathlib import Path
import tempfile
import unittest

from reconcile_reviews import Audit, digest_json, read_audit, reconcile

FIELD = "objects.container.attributes.is_privileged"
FOREIGN = "objects.container.attributes.uid"


class ReviewTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / "writer.ncl").write_text("true\n")
        descriptor = {"type": "boolean_t", "requirement": "optional"}
        self.schema = {"objects": {"container": {"attributes": {
            "is_privileged": descriptor, "uid": {"type": "string_t"}
        }}}}
        self.old = {"id": 13, "source": "object:container.legacy", "target": "old.id",
                    "group": "legacy#2"}
        self.link = {"id": 25, "source": "object:container.is_privileged",
                     "target": "container.security_context.privileged", "group": "native:process.container"}
        self.baseline = Audit({FIELD: [], FOREIGN: [8]}, {FIELD}, set(), {13: self.old}, {})
        self.current = Audit({FIELD: [25], FOREIGN: [8]}, set(), set(), {13: self.old}, {25: self.link})
        self.attribute = {"canonical": FIELD, "definition_sha256": digest_json(descriptor),
                          "disposition": "mapped", "targets": [self.link["target"]],
                          "reason": "The boolean describes privilege on this container occurrence.",
                          "alternative": "Select the registered process container.",
                          "evidence": ["writer.ncl"]}
        self.historical = {**self.old, "disposition": "accepted_historical_only",
                           "reason": "The historical source is absent from the pinned object.",
                           "alternative": "Retain the original declaration and source document.",
                           "evidence": ["writer.ncl"]}

    def check(self, attributes=None, historical=None):
        return reconcile(self.root, self.schema, self.baseline, self.current,
                         [self.attribute] if attributes is None else attributes,
                         [self.historical] if historical is None else historical)

    def test_scoped_mapping_and_retained_historical_refusal(self):
        result = self.check()
        self.assertEqual(result["attribute_counts"], {"mapped": 1})
        self.assertEqual(result["historical_counts"], {"accepted_historical_only": 1})
        self.assertEqual(result["attributes"][0]["verified_row_ids"], [25])

    def test_missing_duplicate_and_substituted_identities(self):
        for rows in ([], [self.attribute, self.attribute], [{**self.attribute, "canonical": FOREIGN}]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                self.check(attributes=rows)
        with self.assertRaises(ValueError):
            self.check(historical=[{**self.historical, "source": "object:container.uid"}])

    def test_wrong_owner_different_descriptor_and_missing_evidence(self):
        self.current.links[FIELD] = []
        self.current.links[FOREIGN] = [25]
        with self.assertRaises(ValueError):
            self.check()
        self.current.links[FIELD] = [25]
        for values in ({"definition_sha256": "0"*64}, {"evidence": ["missing.ncl"]},
                       {"targets": ["container.id"]}, {"alternative": ""}):
            with self.subTest(values=values), self.assertRaises(ValueError):
                self.check(attributes=[{**self.attribute, **values}])

    def test_source_only_never_counts_as_a_verified_mapping(self):
        self.current.unlinked.add(FIELD)
        self.current.links[FIELD] = []
        source_only = {**self.attribute, "disposition": "accepted_source_only", "targets": []}
        result = self.check(attributes=[source_only])
        self.assertEqual(result["attribute_counts"], {"accepted_source_only": 1})
        self.assertEqual(result["attributes"][0]["verified_row_ids"], [])
        self.current.unlinked.add(FOREIGN)
        with self.assertRaises(ValueError):
            self.check(attributes=[source_only])

    def test_replacement_binds_declaration_target_and_canonical(self):
        replacement = {"canonical": FIELD, "target": self.link["target"],
                       "declaration": "process.container"}
        decision = {**self.historical, "disposition": "mapped", "replacements": [replacement]}
        self.check(historical=[decision])
        for key in replacement:
            bad = copy.deepcopy(decision)
            bad["replacements"][0][key] = "unrelated"
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.check(historical=[bad])

    def test_unreviewed_new_rows_and_changes_to_scope_are_refused(self):
        self.current.review[27] = {**self.old, "id": 27}
        with self.assertRaises(ValueError):
            self.check()
        del self.current.review[27]
        self.current.excluded.add(FIELD)
        with self.assertRaises(ValueError):
            self.check()


class ArchiveTests(unittest.TestCase):
    def make_archive(self, root, mutate):
        path = root / "audit.tgz"
        mapping = {"row_kind": "mapping", "mapping_row_id": "15", "ocsf_source_path": "object:container.uid",
                   "ocsf_canonical": FOREIGN, "ecspect_target": "container.id", "group": "native:container",
                   "structural_status": "paths_verified", "path_verified": "true", "group_verified": "true",
                   "in_scope": "true", "delivery_in_scope": "true", "target_type": "keyword",
                   "legacy_pin_status": "verified", "origin": "native", "exclusion_reason": ""}
        unlinked = dict.fromkeys(mapping, "")
        unlinked.update(row_kind="source_unlinked", ocsf_canonical=FIELD,
                        structural_status="unlinked", delivery_in_scope="true")
        mutate(mapping, unlinked)
        rows = io.StringIO(newline="")
        writer = csv.DictWriter(rows, fieldnames=mapping.keys())
        writer.writeheader()
        writer.writerows([mapping, unlinked])
        version = "1.10.0"
        members = {"audit/inputs.json": {"sha256": "abc"},
                   "audit/summary.json": {"mapping_rows": 1, "verified_rows": 1,
                                          "review_rows": 0, "source_attributes": 2,
                                          "excluded_attributes": 0, "unlinked_attributes": 1,
                                          "ocsf_version": version, "ocsf_source": {"path": "ocsf.ncl"}},
                   "seal.json": {"metadata": {"catalogue_sha256": "abc", "ocsf_version": version, "source_commit": "c" * 40}},
                   "csv-verification.json": {"input_snapshot_sha256": "abc", "all_cells_match": True,
                                             "ocsf_version": version, "unlinked": [FIELD]},
                   "audit/source_inventory.json": [
                       {"canonical": FIELD, "mapping_rows": [], "status": "unlinked"},
                       {"canonical": FOREIGN, "mapping_rows": [15], "status": "paths_verified"}]}
        with tarfile.open(path, "w:gz") as archive:
            bodies = {name: json.dumps(value).encode() for name, value in members.items()}
            bodies["audit/field-correspondences.csv"] = rows.getvalue().encode()
            for name, body in bodies.items():
                entry = tarfile.TarInfo(name)
                entry.size = len(body)
                archive.addfile(entry, io.BytesIO(body))
        return path, hashlib.sha256(path.read_bytes()).hexdigest()

    def test_control_replay_checks_each_typed_row_and_reference(self):
        from compare_control_audits import compare

        with tempfile.TemporaryDirectory() as temp:
            path, digest = self.make_archive(Path(temp), lambda row, _: row.update(target_type="keyword"))
            a, _, ref = read_audit(path, digest, "1.10.0")
            self.assertEqual(compare(a, ref, a, ref)["structurally_verified_mapping_rows"], 1)
            for column, value in (("target_type", "long"), ("ocsf_canonical", FIELD),
                                  ("group", "native:other"), ("ecspect_target", "foreign.id")):
                def change(row, _):
                    row["target_type"] = "keyword"
                    row[column] = value
                path, sha = self.make_archive(Path(temp), change)
                b, _, _ = read_audit(path, sha, "1.10.0")
                with self.subTest(column=column), self.assertRaises(ValueError):
                    compare(a, ref, b, ref)
            with self.assertRaises(ValueError):
                compare(a, ref, a, {"path": "different.ncl"})

    def test_digest_and_actual_csv_status_are_verified(self):
        with tempfile.TemporaryDirectory() as temp:
            path, digest = self.make_archive(Path(temp), lambda *args: None)
            audit, _, _ = read_audit(path, digest, "1.10.0")
            self.assertEqual(audit.unlinked, {FIELD})
            with self.assertRaises(ValueError):
                read_audit(path, "0" * 64, "1.10.0")
            for mutation in (lambda row, extra: row.update(group_verified="false"),
                             lambda row, extra: extra.update(ocsf_canonical=FOREIGN)):
                path, digest = self.make_archive(Path(temp), mutation)
                with self.assertRaises(ValueError):
                    read_audit(path, digest, "1.10.0")


if __name__ == "__main__":
    unittest.main()
