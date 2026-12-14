let ecspect_shared_0 = {"cardinality"="scalar","lexical"="integer_decimal"} in
# network / protocols: complete local source facts and their owned rules.
{
  "fields" = {
    "ecspect.target.protocol_response" = {
      "cardinality" = "array",
      "fields" = {
        "code" = {
          "cardinality" = "scalar",
        },
        "code_decimal" = ecspect_shared_0,
        "message" = {
          "cardinality" = "scalar",
          "min_length" = 0,
        },
        "flags" = {
          "cardinality" = "array",
        },
        "data_json" = {
          "cardinality" = "scalar",
        },
        "container_refs" = {
          "cardinality" = "array",
        },
        "error_code_ref" = {
          "cardinality" = "scalar",
        },
        "error_message_ref" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["code", "code_decimal"],
      ],
    },
    "event.ecspect.dce_rpc" = {
      "cardinality" = "scalar",
      "fields" = {
        "command" = {
          "cardinality" = "scalar",
        },
        "command_response" = {
          "cardinality" = "scalar",
        },
        "flags" = {
          "cardinality" = "array",
          "required" = true,
        },
        "opnum" = {
          "cardinality" = "scalar",
        },
        "interface" = {
          "cardinality" = "scalar",
          "required" = true,
          "fields" = {
            "ack_reason" = {
              "cardinality" = "scalar",
            },
            "ack_result" = {
              "cardinality" = "scalar",
            },
            "uuid" = {
              "cardinality" = "scalar",
              "required" = true,
              "lexical" = "uuid",
            },
            "version" = {
              "cardinality" = "scalar",
              "required" = true,
            },
            "ack_reason_decimal" = ecspect_shared_0,
            "ack_result_decimal" = ecspect_shared_0,
          },
          "not_together" = [
            ["ack_reason", "ack_reason_decimal"],
            ["ack_result", "ack_result_decimal"],
          ],
        },
        "opnum_decimal" = ecspect_shared_0,
      },
      "not_together" = [
        ["opnum", "opnum_decimal"],
      ],
    },
    "event.ecspect.ja4_fingerprints" = import "../../../../library/ja4-fingerprints.ncl",
    "event.ecspect.smb" = {
      "fields" = {
        "response_ref" = {
          "cardinality" = "scalar",
        },
        "client_dialects" = {
          "cardinality" = "array",
        },
        "dialect" = {
          "cardinality" = "scalar",
        },
        "open_type" = {
          "cardinality" = "scalar",
        },
        "share_name" = {
          "cardinality" = "scalar",
        },
        "tree_uid" = {
          "cardinality" = "scalar",
        },
        "share_type" = {
          "cardinality" = "scalar",
        },
        "unmapped.share_type_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
        "unmapped.share_type_label" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["share_type", "unmapped.share_type_code"],
        ["share_type", "unmapped.share_type_label"],
      ],
    },
  },
  "record_references" = {
    "protocol_response_containers" = {
      "source" = {
        "root" = "ecspect.target.protocol_response",
        "descend" = [
          {
            "field" = "container_refs",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.container_observation",
      },
    },
    "protocol_response_error_code" = {
      "source" = {
        "root" = "ecspect.target.protocol_response",
        "descend" = [
          {
            "field" = "error_code_ref",
          },
        ],
      },
      "target" = {
        "root" = "error.code",
        "value_type" = "string",
      },
    },
    "protocol_response_error_message" = {
      "source" = {
        "root" = "ecspect.target.protocol_response",
        "descend" = [
          {
            "field" = "error_message_ref",
          },
        ],
      },
      "target" = {
        "root" = "error.message",
        "value_type" = "string",
      },
    },
    "smb_response" = {
      "source" = {
        "root" = "event.ecspect.smb",
        "descend" = [
          {
            "field" = "response_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.protocol_response",
      },
    },
  },
  "record_json_text" = {
    "protocol_response_data" = {
      "source" = {
        "root" = "ecspect.target.protocol_response",
        "descend" = [
          {
            "field" = "data_json",
          },
        ],
      },
    },
  },
}
