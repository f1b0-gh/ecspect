let ecspect_shared_0 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_1 = {"cardinality"="scalar","required"=true} in
# Complete script body; containing callers choose only root presence.
fun required_body =>
{
  "fields" = {
    "ecspect.target.script" = {
      "fields" = {
        "content" = ecspect_shared_1,
        "content_is_truncated" = {
          "cardinality" = "scalar",
        },
        "content_untruncated_size" = {
          "cardinality" = "scalar",
          "minimum" = 0,
        },
        "parent_execution_id" = {
          "cardinality" = "scalar",
        },
        "content_untruncated_size_decimal" = {
          "cardinality" = "scalar",
          "lexical" = "integer_decimal",
        },
        "file_ref" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["content_untruncated_size", "content_untruncated_size_decimal"],
      ],
    } & (if required_body then {required = true} else {}),
    "ecspect.target.script.unmapped_type_code" = ecspect_shared_0,
    "ecspect.target.script.type_label" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.script_fingerprint" = {
      "cardinality" = "array",
      "fields" = {
        "value_ref" = ecspect_shared_1,
        "algorithm" = {
          "cardinality" = "scalar",
        },
        "algorithm_label" = {
          "cardinality" = "scalar",
        },
        "unmapped_algorithm_code" = ecspect_shared_0,
        "encoding" = {
          "cardinality" = "scalar",
        },
        "encoding_label" = {
          "cardinality" = "scalar",
        },
        "unmapped_encoding_code" = ecspect_shared_0,
        "serialization" = {
          "cardinality" = "scalar",
        },
        "serialization_label" = {
          "cardinality" = "scalar",
        },
        "unmapped_serialization_code" = ecspect_shared_0,
      },
      "not_together" = [
        ["algorithm", "unmapped_algorithm_code"],
        ["encoding", "unmapped_encoding_code"],
        ["serialization", "unmapped_serialization_code"],
      ],
      "one_of" = [
        ["algorithm"],
        ["unmapped_algorithm_code"],
      ],
      "dependent_values" = [
        {
          "field" = "unmapped_algorithm_code",
          "equals" = 99,
          "any_of" = [
            ["algorithm_label"],
          ],
        },
        {
          "field" = "unmapped_encoding_code",
          "equals" = 99,
          "any_of" = [
            ["encoding_label"],
          ],
        },
        {
          "field" = "unmapped_serialization_code",
          "equals" = 99,
          "any_of" = [
            ["serialization_label"],
          ],
        },
      ],
    },
  },
  "not_together" = {
    "script-kind-representation" = ["entity.sub_type", "ecspect.target.script.unmapped_type_code"],
  },
  "record_references" = {
    "script_source_file" = {
      "source" = {
        "root" = "ecspect.target.script",
        "descend" = [
          {
            "field" = "file_ref",
          },
        ],
      },
      "target" = {
        "root" = "file",
        "variant" = {
          "cases" = ["source_file", "related_file"],
        },
      },
    },
    "script_fingerprint_value" = {
      "source" = {
        "root" = "ecspect.target.script_fingerprint",
        "descend" = [
          {
            "field" = "value_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = [
          {
            "field" = "hash",
          },
        ],
        "value_type" = "string",
      },
    },
  },
}
