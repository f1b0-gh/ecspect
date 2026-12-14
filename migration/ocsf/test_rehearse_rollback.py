import unittest

from rehearse_rollback import validate


class RehearsalTest(unittest.TestCase):
    def test_an_expected_refusal_must_match_its_diagnostic_and_summary(self):
        expected = [{"valid": False, "diagnostics": [{"code": "dataset", "path": "/event/dataset"}]}]
        record = {"line": 1, "valid": False, "report": {"diagnostics": [{"diagnostic": expected[0]["diagnostics"][0]}]}}
        summary = {"complete": True, "accepted": 0, "refused": 1, "examined": 1,
                   "release": {"id": "rel"}, "configuration": {"id": "cfg"}, "selection": "sel"}
        validate([record, summary], 1, expected, ("rel", "cfg", "sel"))
        with self.assertRaises(ValueError):
            validate([record, summary], 2, expected, ("rel", "cfg", "sel"))
        with self.assertRaises(ValueError):
            validate([record, summary], 1, expected, ("rel", "changed", "sel"))
        expected = [{"valid": False, "diagnostics": [{"code": "different", "path": "/event/dataset"}]}]
        with self.assertRaises(ValueError):
            validate([record, summary], 1, expected, ("rel", "cfg", "sel"))
