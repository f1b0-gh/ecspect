import unittest

from check_routes import check_declaration


class ActivityCoverageTest(unittest.TestCase):
    def test_detects_new_upstream_ids_and_invalid_declared_ids_together(self):
        classes = {"api_activity": {"uid": 6003, "attributes": {"activity_id": {"enum": {"2": {}, "5": {}}}}}}
        spec = {"id": "test", "source": {"class": "api_activity", "class_uid": 6003,
                "version": "1.10.0", "nickel_sha256": "pin"},
                "routes": [{"source_activities": [2, 2, 6]}]}
        result = check_declaration({"id": "test"}, spec, classes, "1.10.0", "pin")
        self.assertEqual((result["missing"], result["unexpected"], result["duplicates"]), ([5], [6], [2]))
        self.assertTrue(result["identity_matches"])
