import gzip
import hashlib
from pathlib import Path
import tempfile
import unittest

from mapping_exclusions import summarize


class MappingExclusionsTest(unittest.TestCase):
    def test_only_whole_owner_source_exclusions_receive_a_scope_note(self):
        csv = (
            "row_kind,exclusion_reason,delivery_in_scope,ecspect_target,ocsf_canonical\n"
            "source_excluded,unmanned_systems_class_or_exclusive_object,false,,objects.aircraft.attributes.uid\n"
            "source_excluded,aviation_specific_shared_attribute,false,,objects.location.attributes.pressure_altitude\n"
            "source_unlinked,,true,,objects.other.attributes.uid\n"
        ).encode()
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            name = "1.10.0-field-correspondences.csv"
            asset = {"name": name, "rows": 3, "row_kinds": {"source_excluded": 2, "source_unlinked": 1},
                     "sha256": hashlib.sha256(csv).hexdigest()}
            (root / (name + ".gz")).write_bytes(gzip.compress(csv))
            self.assertEqual(summarize(root, asset)["owners"], {"objects/aircraft": 1})
            (root / name).write_bytes(csv)
            with self.assertRaisesRegex(ValueError, "populations differ"):
                summarize(root, {**asset, "rows": 4})
            with self.assertRaisesRegex(ValueError, "release manifest"):
                summarize(root, {**asset, "sha256": "0" * 64})

    def test_only_in_scope_targets_count_once_per_canonical_attribute(self):
        csv = (
            "row_kind,exclusion_reason,delivery_in_scope,ecspect_target,ocsf_canonical,"
            "ocsf_source_path,structural_status,path_verified,semantic_equivalence,mapping_row_id\n"
            "mapping,,true,source.ip,objects.network_endpoint.attributes.ip,"
            "class:authentication.src_endpoint.ip,paths_verified,true,not_certified,8\n"
            "mapping,,true,destination.ip,objects.network_endpoint.attributes.ip,"
            "class:authentication.dst_endpoint.ip,paths_verified,true,not_certified,9\n"
            "mapping,,false,source.mac,objects.network_endpoint.attributes.mac,"
            "class:authentication.src_endpoint.mac,paths_verified,true,not_certified,10\n"
            "source_unlinked,,true,,objects.wifi.attributes.uid,,,,,\n"
        ).encode()
        with tempfile.TemporaryDirectory() as temporary:
            name = "fields.csv"
            root = Path(temporary)
            (root / name).write_bytes(csv)
            result = summarize(root, {"name": name, "rows": 4,
                               "row_kinds": {"mapping": 3, "source_unlinked": 1},
                               "sha256": hashlib.sha256(csv).hexdigest()})
            self.assertEqual(result["mapped_attributes"], {"objects/network_endpoint": 1})
            self.assertEqual(result["authentication_ip_example"], 8)
