let ecspect_shared_0 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_1 = {"cardinality"="scalar","min_length"=0} in
# network / protocols: complete local source facts and their owned rules.
{
  "fields" = {
    "event.ecspect.ja4_fingerprints" = import "../../../../library/ja4-fingerprints.ncl",
    "event.ecspect.packet" = {
      "cardinality" = "array",
      "fields" = {
        "payload" = {
          "cardinality" = "scalar",
          "required" = true,
          "min_length" = 0,
        },
        "payload_encoding" = {
          "cardinality" = "scalar",
        },
        "payload_encoding_unmapped_code" = ecspect_shared_0,
        "payload_encoding_label" = ecspect_shared_1,
        "capture_format" = {
          "cardinality" = "scalar",
        },
        "capture_format_unmapped_code" = ecspect_shared_0,
        "capture_format_label" = ecspect_shared_1,
        "capture_source" = {
          "cardinality" = "scalar",
        },
        "capture_source_unmapped_code" = ecspect_shared_0,
        "capture_source_label" = ecspect_shared_1,
        "start_offset" = {
          "cardinality" = "scalar",
        },
        "end_offset" = {
          "cardinality" = "scalar",
        },
        "sequence_number" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["payload_encoding", "payload_encoding_unmapped_code"],
        ["capture_format", "capture_format_unmapped_code"],
        ["capture_source", "capture_source_unmapped_code"],
      ],
    },
  },
}
