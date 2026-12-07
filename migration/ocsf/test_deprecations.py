import copy
import unittest

from deprecations import deprecation_report


def published(version):
    note = {"since": "1.0", "message": "Read both components", "superseded_by": ["pair[*].x", "pair[*].y"]}
    return {"version": version, "dictionary": {"attributes": {"old": {"@deprecated": note}}},
            "objects": {"pair": {"attributes": {"x": {}, "y": {}}}},
            "classes": {"event": {"attributes": {
                "old": {"@deprecated": note}, "pair": {"object_type": "pair", "is_array": True},
                "state": {"enum": {"1": {"@deprecated": {"since": "1", "message": "Use two", "superseded_by": ["2"]}}, "2": {}}},
                "unmarked": {}, "lifted": {"@deprecated": {"since": "1", "message": "Old notice"}},
                "removed": {"@deprecated": {"since": "1", "message": "Retired", "superseded_by": []}},
            }}}}


class DeprecationHistoryTest(unittest.TestCase):
    def test_records_lifecycles_and_keeps_raw_successors(self):
        old = published("1.0")
        new = copy.deepcopy(old)
        new["version"] = "2.0"
        attrs = new["classes"]["event"]["attributes"]
        del attrs["removed"]
        del attrs["lifted"]["@deprecated"]
        attrs["unmarked"]["@deprecated"] = {"since": "2", "message": "Withdrawn", "superseded_by": []}
        attrs["pair"]["@deprecated"] = {"since": "2", "message": "No guidance yet"}
        attrs["state"]["enum"]["1"]["@deprecated"]["message"] = "Use key 2"
        new["classes"]["new/event"] = {"attributes": {"old": copy.deepcopy(attrs["old"])}}
        report = deprecation_report(old, new)
        rows = {r["pointer"]: r for r in report["entries"]}
        base = "/classes/event/attributes/"
        self.assertEqual(rows[base + "old"]["after_successors"], [
            {"reference": "pair[*].x", "pointer": "/objects/pair/attributes/x"},
            {"reference": "pair[*].y", "pointer": "/objects/pair/attributes/y"}])
        self.assertEqual(rows[base + "removed"]["status"], "item_removed")
        self.assertEqual(rows[base + "lifted"]["status"], "annotation_lifted")
        self.assertEqual(rows[base + "unmarked"]["status"], "newly_deprecated")
        self.assertIn("superseded_by", rows[base + "unmarked"]["after"])
        self.assertNotIn("superseded_by", rows[base + "pair"]["after"])
        self.assertEqual(rows[base + "state/enum/1"]["status"], "changed")
        self.assertEqual(rows[base + "state/enum/1"]["after_successors"][0]["pointer"], base + "state/enum/2")
        occurrence = rows["/classes/new~1event/attributes/old"]
        self.assertEqual((occurrence["status"], occurrence["prior_dictionary_pointer"]),
                         ("added_occurrence", "/dictionary/attributes/old"))

    def test_keeps_ambiguous_names_and_unreachable_successor_paths_unlinked(self):
        schema = published("1.0")
        schema["classes"]["pair"] = {"attributes": {"x": {}}}
        schema["objects"]["old_object"] = {"@deprecated": {"since": "1", "message": "Review",
                                           "superseded_by": ["pair", "no_such_name"]}}
        schema["classes"]["event"]["attributes"]["old"]["@deprecated"]["superseded_by"] = ["pair.x", "missing"]
        report = deprecation_report(schema, schema)
        rows = {r["pointer"]: r for r in report["entries"]}
        self.assertEqual([link["pointer"] for link in rows["/objects/old_object"]["after_successors"]], [None, None])
        self.assertEqual([link["pointer"] for link in rows["/classes/event/attributes/old"]["after_successors"]], [None, None])
