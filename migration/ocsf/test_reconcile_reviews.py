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

from compare_control_audits import compare
from reconcile_reviews import Audit, CLASS_COLUMNS, GROUP_COLUMNS, STRUCTURAL_COLUMNS, amend_history, digest_json, read_audit, reconcile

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

    def test_review_amendments_pin_evaluated_decisions_and_original_identity(self):
        changed = {**self.historical, "reason": "The original declaration is preserved."}
        pin = digest_json([changed])
        self.assertEqual(amend_history([self.historical], [changed], pin), [changed])
        for rows, value in (([changed], "a" * 64), ([changed, changed], None),
                            ([{**changed, "group": "other"}], None), ([{**changed, "id": 999}], None)):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                amend_history([self.historical], rows, value or digest_json(rows))

    def test_compound_replacement_checks_owner_predicate_and_rule_identity(self):
        ctx = {"role": "software_owner", "predicate": {"markers": {"type": "Malware"},
               "required": ["uid", "name"], "is_array": True}}
        origin = {"identity": {"rule_sha256": "abc", "source": {"version": "1.10.0"}}}
        self.link["proof"] = {"target_context_json": ctx, "provenance_json": origin}
        proof = {"target_context_json": copy.deepcopy(ctx), "provenance_json": copy.deepcopy(origin)}
        replacement = {"canonical": FIELD, "target": self.link["target"], "declaration": "process.container",
                       "proof": proof}
        decision = {**self.historical, "disposition": "mapped", "replacements": [replacement]}
        self.assertEqual(self.check(historical=[decision])["historical"][0]["verified_row_ids"], [25])
        for wrong in ({"target_context_json": {"role": "other"}}, {"target_context_json": {}},
                      {"target_context_json": {"predicate": {"markers": {"type": "File"}}}},
                      {"target_context_json": {"predicate": {"required": ["name", "uid"]}}},
                      {"target_context_json": {"predicate": {"is_array": 1}}},
                      {"target_context_json": {"role": "software_owner"},
                       "provenance_json": {"identity": {"rule_sha256": "other"}}}, {}, {"undeclared": 1}):
            bad = {**decision, "replacements": [{**replacement, "proof": wrong}]}
            with self.subTest(proof=wrong), self.assertRaises(ValueError):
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
    def make_archive(self, root, mutate=lambda *_: None, *, inventory_patch=None, class_patch=None, group_patch=None,
                     snapshot="abc"):
        def export(columns, rows):
            stream = io.StringIO(newline="")
            writer = csv.DictWriter(stream, fieldnames=columns)
            writer.writeheader()
            writer.writerows(rows)
            return stream.getvalue().encode()

        path = root / "audit.tgz"
        mapping = {"row_kind": "mapping", "mapping_row_id": "15", "ocsf_source_path": "object:container.uid",
                   "ocsf_canonical": FOREIGN, "ecspect_target": "container.id", "group": "native:container",
                   "structural_status": "paths_verified", "path_verified": "true", "group_verified": "true",
                   "in_scope": "true", "delivery_in_scope": "true", "target_type": "keyword",
                   "legacy_pin_status": "verified", "origin": "native", "exclusion_reason": ""}
        mapping.update(source_resolution_json=json.dumps({"owners": [["objects", "container"]], "arrays": [],
                       "type": "string_t", "profiles": []}),
                       target_context_json=json.dumps({"predicate": {"origin": "original", "allow": [0, 1]}}),
                       provenance_json=json.dumps({"identity": {"catalogue_sha256": snapshot, "rule_sha256": "rule"}}),
                       semantic_equivalence="not_certified")
        unlinked = dict.fromkeys(STRUCTURAL_COLUMNS, "")
        unlinked.update(row_kind="source_unlinked", ocsf_canonical=FIELD,
                        structural_status="unlinked", delivery_in_scope="true")
        mutate(mapping, unlinked)
        class_row = {"source_class": "example", "target_definition": "event/process", "source_activities": "[1]",
                     "conditions": '[{"role":"owner"}]', **(class_patch or {})}
        group_row = {"group": "native:container", "delivery_in_scope": "true", "scope_status": "retained",
                     "declaration_json": '{"routes":[{"activity":1}]}', **(group_patch or {})}
        version = "1.10.0"
        members = {"audit/inputs.json": {"sha256": snapshot},
                   "audit/summary.json": {"groups": 1, "mapping_rows": 1, "verified_rows": 1,
                                          "review_rows": 0, "source_attributes": 2,
                                          "excluded_attributes": 0, "unlinked_attributes": 1,
                                          "ocsf_version": version, "ocsf_source": {"path": "ocsf.ncl"}},
                   "seal.json": {"metadata": {"catalogue_sha256": snapshot, "ocsf_version": version, "source_commit": "c" * 40}},
                   "csv-verification.json": {"ocsf_source": {"path": "ocsf.ncl"}, "groups": 1, "class_routes": 1, "input_snapshot_sha256": snapshot, "all_cells_match": True,
                                             "ocsf_version": version, "unlinked": [FIELD]},
                   "audit/source_inventory.json": [
                       {"canonical": FIELD, "mapping_rows": [], "status": "unlinked"},
                       {"canonical": FOREIGN, "mapping_rows": [15], "status": "paths_verified", **(inventory_patch or {})}]}
        with tarfile.open(path, "w:gz") as archive:
            bodies = {name: json.dumps(value).encode() for name, value in members.items()}
            bodies["audit/field-correspondences.csv"] = export(STRUCTURAL_COLUMNS, [mapping, unlinked])
            bodies["audit/class-correspondences.csv"] = export(CLASS_COLUMNS, [class_row])
            bodies["audit/correspondence-groups.csv"] = export(GROUP_COLUMNS, [group_row])
            for name, body in bodies.items():
                entry = tarfile.TarInfo(name)
                entry.size = len(body)
                archive.addfile(entry, io.BytesIO(body))
        return path, hashlib.sha256(path.read_bytes()).hexdigest()

    def test_control_replay_checks_each_typed_row_and_reference(self):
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

    def test_changed_owners_cardinality_scope_and_occurrence_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            def read(**changes):
                path, sha = self.make_archive(root, **changes)
                return read_audit(path, sha, "1.10.0")[0]

            original = read()
            def revised(column, changes):
                def apply(row, _):
                    descriptor = json.loads(row[column])
                    descriptor.update(changes)
                    row[column] = json.dumps(descriptor)
                return {"mutate": apply}

            changes = [revised("source_resolution_json", {key: value}) for key, value in (
                ("owners", [["objects", "process"]]), ("type", "integer_t"),
                ("arrays", ["containers"]), ("profiles", ["container"]))]
            changes += [revised("target_context_json", {"predicate": {"origin": "relay", "allow": [0, 1]}}),
                        {"mutate": lambda _, exc: exc.update(delivery_in_scope="false")},
                        {"mutate": lambda _, exc: exc.update(exclusion_reason="reassigned")},
                        {"mutate": lambda _, exc: exc.update(source_attribute_json='{"array":true}')},
                        {"mutate": lambda row, _: row.update(semantic_equivalence="certified")},
                        revised("target_context_json", {"predicate": {"origin": "original", "allow": [1, 0]}}),
                        {"mutate": lambda row, _: row.update(mapping_row_id="42")},
                        {"inventory_patch": {"array": True, "type": "integer_t"}},
                        {"group_patch": {"declaration_json": '{"routes":[{"activity":2}]}'}},
                        {"class_patch": {"conditions": '[{"role":"other"}]'}},
                        revised("provenance_json", {"identity": {"catalogue_sha256": "abc", "rule_sha256": "other"}})]
            for index, change in enumerate(changes):
                with self.subTest(case=index), self.assertRaises(ValueError):
                    compare(original, {}, read(**change), {})
            with self.assertRaisesRegex(ValueError, "field-correspondences.csv differs at mapping 15"):
                compare(original, {}, read(**changes[0]), {})
            with self.assertRaisesRegex(ValueError, FOREIGN):
                compare(original, {}, read(inventory_patch={"requirement": "required"}), {})
            def reordered(row, _):
                row["target_context_json"] = '{ "predicate": { "allow": [0,1], "origin": "original" }}'
            compare(original, {}, read(mutate=reordered, snapshot="replayed"), {})
            with self.assertRaisesRegex(ValueError, "different input snapshot"):
                read(mutate=lambda row, _: row.update(provenance_json='{"catalogue_sha256":"foreign"}'))
            with self.assertRaisesRegex(ValueError, "Duplicate JSON"):
                read(mutate=lambda row, _: row.update(target_context_json='{"role":1,"role":2}'))

    def test_archive_extracts_proof_only_for_requested_verified_replacements(self):
        with tempfile.TemporaryDirectory() as temp:
            path, sha = self.make_archive(Path(temp))
            key = ("native:container", "container.id")
            audit, _, _ = read_audit(path, sha, "1.10.0", {key})
            proof = audit.verified[15]["proof"]
            self.assertEqual(proof["target_context_json"]["predicate"]["allow"], [0, 1])
            self.assertEqual(proof["provenance_json"]["identity"]["rule_sha256"], "rule")
            other, _, _ = read_audit(path, sha, "1.10.0", {("native:other", "container.id")})
            self.assertNotIn("proof", other.verified[15])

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
