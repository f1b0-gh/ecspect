let ecspect_shared_0 = {"field"="binding","required"=false,"cases"={"target_session"={"fields"={"session_ref"={"cardinality"="scalar","required"=true}},"forbidden"=["identity_ref"]},"primary_owns"={"fields"={"identity_ref"={"cardinality"="scalar","required"=true},"uid_ref"={"cardinality"="scalar"},"uuid_ref"={"cardinality"="scalar"},"uid_alt_ref"={"cardinality"="scalar"}},"any_of"=[["uid_ref"],["uuid_ref"],["uid_alt_ref"]],"forbidden"=["session_ref","credential_uid_ref"]},"primary_administers"={"fields"={"identity_ref"={"cardinality"="scalar","required"=true},"uid_ref"={"cardinality"="scalar"},"uuid_ref"={"cardinality"="scalar"},"uid_alt_ref"={"cardinality"="scalar"}},"any_of"=[["uid_ref"],["uuid_ref"],["uid_alt_ref"]],"forbidden"=["session_ref","credential_uid_ref"]},"primary_depends_on"={"fields"={"identity_ref"={"cardinality"="scalar","required"=true},"uid_ref"={"cardinality"="scalar"},"uuid_ref"={"cardinality"="scalar"},"uid_alt_ref"={"cardinality"="scalar"}},"any_of"=[["uid_ref"],["uuid_ref"],["uid_alt_ref"]],"forbidden"=["session_ref","credential_uid_ref"]}},"untagged"={"forbidden"=["session_ref","uid_ref","uid_alt_ref","uuid_ref","credential_uid_ref","identity_ref"]}} in
let ecspect_shared_1 = {"cardinality"="scalar","fields"={"offered_algorithms"={"cardinality"="scalar"},"fingerprint"={"cardinality"="scalar","required"=true,"fields"={"algorithm"={"cardinality"="scalar"},"value"={"cardinality"="scalar","required"=true},"encoding"={"cardinality"="scalar"},"serialization"={"cardinality"="scalar"},"unmapped.algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"unmapped.algorithm_label"={"cardinality"="scalar"},"unmapped.encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"unmapped.encoding_label"={"cardinality"="scalar"},"unmapped.serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"unmapped.serialization_label"={"cardinality"="scalar"}},"dependent_any_of"={"unmapped.algorithm_label"=[["unmapped.algorithm_code"]]},"one_of"=[["algorithm"],["unmapped.algorithm_code"]],"not_together"=[["encoding","unmapped.encoding_code"],["serialization","unmapped.serialization_code"],["encoding","unmapped.encoding_label"],["serialization","unmapped.serialization_label"]]}}} in
let ecspect_shared_2 = {"cardinality"="scalar","lexical"="integer_decimal"} in
let ecspect_shared_3 = {"root"="entity.target","variant"="session","descend"=[{"field"="relationships.owns"},{"field"="entity"},{"field"="id"}],"value_type"="string","alternatives"=[{"root"="entity.target","variant"="session","descend"=[{"field"="relationships.administers"},{"field"="entity"},{"field"="id"}],"value_type"="string"},{"root"="entity.target","variant"="session","descend"=[{"field"="relationships.depends_on"},{"field"="entity"},{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_4 = {"root"="entity.target","variant"="session","descend"=[{"field"="id"}],"value_type"="string","alternatives"=[{"root"="entity.target","variant"="session","descend"=[{"field"="reference"}],"value_type"="string"},{"root"="entity.target","variant"="session","descend"=[{"field"="raw.uid_alt"}],"value_type"="string"}]} in
let ecspect_shared_5 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_6 = [["duration_millis"],["start_time_millis"],["end_time_millis"],["duration_seconds"],["duration_seconds_decimal"],["duration_minutes"],["duration_minutes_decimal"],["duration_hours"],["duration_hours_decimal"],["duration_days"],["duration_days_decimal"],["duration_weeks"],["duration_weeks_decimal"],["duration_months"],["duration_months_decimal"],["duration_years"],["duration_years_decimal"]] in
let ecspect_shared_7 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_8 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_9 = [["duration_type","unmapped_type_code"],["duration_seconds","duration_seconds_decimal"],["duration_minutes","duration_minutes_decimal"],["duration_hours","duration_hours_decimal"],["duration_days","duration_days_decimal"],["duration_weeks","duration_weeks_decimal"],["duration_months","duration_months_decimal"],["duration_years","duration_years_decimal"]] in
let ecspect_shared_10 = {"kind"="source_entry_reference","field"="identity_ref","depth"=1} in
let ecspect_shared_11 = {"kind"="source_entry_reference","field"="identity_ref","depth"=2} in
let ecspect_shared_12 = {"field"="session","variant"="target_session"} in
let ecspect_shared_13 = {"field"="session","variant"="primary_administers"} in
let ecspect_shared_14 = {"field"="session","variant"="primary_depends_on"} in
let ecspect_shared_15 = {"field"="session","variant"="primary_owns"} in
let ecspect_shared_16 = {"root"="entity.relationships.administers.entity.id","value_type"="string"} in
let ecspect_shared_17 = {"root"="entity.relationships.depends_on.entity.id","value_type"="string"} in
let ecspect_shared_18 = {"kind"="source_ancestor_reference","field"="native_ref","depth"=1,"target_field"="id"} in
let ecspect_shared_19 = {"root"="entity.target","variant"="session","descend"=[{"field"="id"}],"value_type"="string","predicates"={"lexical"="uuid"}} in
let ecspect_shared_20 = {"root"="entity.relationships.owns.entity.id","value_type"="string"} in
let ecspect_shared_21 = [{"field"="unmapped_type_code","equals"=99,"any_of"=[["type_label"]]}] in
let ecspect_shared_22 = [{"field"="id"}] in
let ecspect_shared_23 = [{"field"="packets"}] in
let ecspect_shared_24 = [{"field"="bytes"}] in
let ecspect_shared_25 = {"field"="interface","variant"="observer_ingress"} in
let ecspect_shared_26 = {"field"="interface","variant"="observer_egress"} in
let ecspect_shared_27 = {"root"="entity.relationships.administers.entity.id","value_type"="string","predicates"={"lexical"="uuid"}} in
let ecspect_shared_28 = {"root"="entity.relationships.depends_on.entity.id","value_type"="string","predicates"={"lexical"="uuid"}} in
let ecspect_shared_29 = {"root"="entity.relationships.owns.entity.id","value_type"="string","predicates"={"lexical"="uuid"}} in
let ecspect_shared_30 = {"kind"="source_ancestor_reference_fields","field"="session_ref","depth"=1,"target_fields"=["id"]} in
let ecspect_shared_31 = {"kind"="source_ancestor_reference_fields","field"="session_ref","depth"=2,"target_fields"=["id"]} in
let ecspect_shared_32 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_33 = ["relationships.owns.entity.id","relationships.administers.entity.id","relationships.depends_on.entity.id"] in
let ecspect_shared_34 = {"kind"="source_ancestor_reference","field"="native_ref","depth"=1,"target_field"="name"} in
let ecspect_shared_35 = {"cardinality"="scalar","required"=true,"min_length"=0} in
let ecspect_shared_36 = {"root"="entity.target","variant"="session"} in
let ecspect_shared_37 = {"cardinality"="scalar","allowed_values"=[true]} in
let ecspect_shared_38 = [{"field"="container_refs"}] in
let ecspect_shared_39 = [{"field"="response_ref"}] in
let ecspect_shared_40 = [{"field"="data_json"}] in
let ecspect_shared_41 = [{"field"="name"}] in
let ecspect_shared_42 = {"root"="entity.target","variant"="credential"} in
let ecspect_shared_43 = [["credential_uid_ref","credential_ref"]] in
let ecspect_shared_44 = {"root"="ecspect.target.container_observation"} in
# network / protocols: complete local source facts and their owned rules.
{
  "fields" = {
    "ecspect.target.protocol_response" = {
      "cardinality" = "array",
      "fields" = {
        "code" = {
          "cardinality" = "scalar",
        },
        "code_decimal" = ecspect_shared_2,
        "message" = ecspect_shared_32,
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
    "ecspect.target.protocol_request" = {
      "cardinality" = "array",
      "fields" = {
        "uid" = ecspect_shared_35,
        "flags" = {
          "cardinality" = "array",
        },
        "data_json" = {
          "cardinality" = "scalar",
        },
        "container_refs" = {
          "cardinality" = "array",
        },
      },
    },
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
        "unmapped.share_type_code" = ecspect_shared_5,
        "unmapped.share_type_label" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["share_type", "unmapped.share_type_code"],
        ["share_type", "unmapped.share_type_label"],
      ],
    },
    "event.ecspect.ja4_fingerprints" = import "../../../../library/ja4-fingerprints.ncl",
    "event.ecspect.hassh_client" = ecspect_shared_1,
    "event.ecspect.hassh_server" = ecspect_shared_1,
    "event.ecspect.ntp" = {
      "fields" = {
        "version" = ecspect_shared_7,
        "root_delay_ms" = {
          "cardinality" = "scalar",
        },
        "root_dispersion_ms" = {
          "cardinality" = "scalar",
        },
        "precision_log2_seconds" = {
          "cardinality" = "scalar",
        },
        "stratum" = {
          "cardinality" = "scalar",
        },
        "unmapped.stratum_code" = ecspect_shared_5,
        "unmapped.stratum_label" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["stratum", "unmapped.stratum_code"],
        ["stratum", "unmapped.stratum_label"],
      ],
    },
    "event.ecspect.ssh" = {
      "fields" = {
        "protocol_version" = {
          "cardinality" = "scalar",
        },
        "authentication_type" = {
          "cardinality" = "scalar",
        },
        "unmapped.authentication_type_code" = ecspect_shared_5,
        "unmapped.authentication_type_label" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["authentication_type", "unmapped.authentication_type_code"],
        ["authentication_type", "unmapped.authentication_type_label"],
      ],
    },
    "event.ecspect.rdp" = {
      "fields" = {
        "request_ref" = {
          "cardinality" = "scalar",
        },
        "response_ref" = {
          "cardinality" = "scalar",
        },
        "capabilities" = {
          "cardinality" = "array",
        },
        "identifier_cookie" = {
          "cardinality" = "scalar",
        },
        "protocol_version" = {
          "cardinality" = "scalar",
        },
        "keyboard" = {
          "fields" = {
            "function_keys" = {
              "cardinality" = "scalar",
            },
            "ime_file_name" = {
              "cardinality" = "scalar",
            },
            "keyboard_layout" = {
              "cardinality" = "scalar",
            },
            "keyboard_subtype" = {
              "cardinality" = "scalar",
            },
            "keyboard_type" = {
              "cardinality" = "scalar",
            },
            "function_keys_decimal" = ecspect_shared_2,
            "keyboard_subtype_decimal" = ecspect_shared_2,
          },
          "not_together" = [
            ["function_keys", "function_keys_decimal"],
            ["keyboard_subtype", "keyboard_subtype_decimal"],
          ],
        },
        "display" = {
          "fields" = {
            "color_depth" = {
              "cardinality" = "scalar",
            },
            "physical_height" = {
              "cardinality" = "scalar",
            },
            "physical_orientation" = {
              "cardinality" = "scalar",
            },
            "physical_width" = {
              "cardinality" = "scalar",
            },
            "scale_factor" = {
              "cardinality" = "scalar",
            },
            "color_depth_decimal" = ecspect_shared_2,
            "physical_height_decimal" = ecspect_shared_2,
            "physical_orientation_decimal" = ecspect_shared_2,
            "physical_width_decimal" = ecspect_shared_2,
            "scale_factor_decimal" = ecspect_shared_2,
          },
          "not_together" = [
            ["color_depth", "color_depth_decimal"],
            ["physical_height", "physical_height_decimal"],
            ["physical_orientation", "physical_orientation_decimal"],
            ["physical_width", "physical_width_decimal"],
            ["scale_factor", "scale_factor_decimal"],
          ],
        },
      },
    },
    "event.ecspect.dhcp" = {
      "fields" = {
        "is_renewal" = {
          "cardinality" = "scalar",
        },
        "lease_duration_seconds" = {
          "cardinality" = "scalar",
        },
        "transaction_uid" = {
          "cardinality" = "scalar",
        },
      },
    },
    "event.ecspect.tunnel" = {
      "fields" = {
        "routing_scope" = {
          "cardinality" = "scalar",
        },
        "unmapped.routing_scope_code" = ecspect_shared_5,
        "unmapped.routing_scope_label" = {
          "cardinality" = "scalar",
        },
        "session_ref" = {
          "cardinality" = "scalar",
        },
        "empty_session" = ecspect_shared_37,
        "interface_ref" = {
          "cardinality" = "scalar",
        },
        "routing_scope_label" = {
          "cardinality" = "scalar",
        },
        "connection_info" = {
          "cardinality" = "scalar",
          "fields" = {
            "direction_ref" = {
              "cardinality" = "scalar",
            },
            "direction_code_ref" = {
              "cardinality" = "scalar",
            },
            "direction_label_ref" = {
              "cardinality" = "scalar",
            },
            "boundary" = {
              "cardinality" = "scalar",
            },
            "boundary_label" = {
              "cardinality" = "scalar",
            },
            "boundary_unmapped_code" = ecspect_shared_5,
            "community_uid_ref" = {
              "cardinality" = "scalar",
            },
            "protocol_name_ref" = {
              "cardinality" = "scalar",
            },
            "protocol_num_ref" = {
              "cardinality" = "scalar",
            },
            "protocol_version_ref" = {
              "cardinality" = "scalar",
            },
            "protocol_version_label" = {
              "cardinality" = "scalar",
            },
            "protocol_version_unmapped_code" = ecspect_shared_5,
            "flag_history" = {
              "cardinality" = "scalar",
            },
            "tcp_flags" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "tcp_flags_decimal" = ecspect_shared_2,
            "uid_ref" = {
              "cardinality" = "scalar",
            },
            "direction_local" = ecspect_shared_37,
            "session" = {
              "cardinality" = "scalar",
              "fields" = {
                "binding" = {
                  "cardinality" = "scalar",
                },
                "session_ref" = {
                  "cardinality" = "scalar",
                },
                "uid_ref" = {
                  "cardinality" = "scalar",
                },
                "uid_alt_ref" = {
                  "cardinality" = "scalar",
                },
                "uuid_ref" = {
                  "cardinality" = "scalar",
                },
                "credential_uid_ref" = {
                  "cardinality" = "scalar",
                },
                "credential_ref" = {
                  "cardinality" = "scalar",
                },
                "expiration_reason" = {
                  "cardinality" = "scalar",
                },
                "issuer" = {
                  "cardinality" = "scalar",
                },
                "terminal" = {
                  "cardinality" = "scalar",
                },
                "identical_count_decimal" = ecspect_shared_2,
                "created_time_dt" = ecspect_shared_8,
                "expiration_time_dt" = ecspect_shared_8,
                "mfa_used" = {
                  "cardinality" = "scalar",
                },
                "is_remote" = {
                  "cardinality" = "scalar",
                },
                "is_vpn" = {
                  "cardinality" = "scalar",
                },
                "created_time_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "expiration_time_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "identity_ref" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = ecspect_shared_43,
              "variant" = ecspect_shared_0,
            },
          },
          "one_of" = [
            ["direction_ref"],
            ["direction_code_ref"],
            ["direction_local"],
          ],
          "not_together" = [
            ["boundary", "boundary_unmapped_code"],
            ["protocol_version_ref", "protocol_version_unmapped_code"],
            ["tcp_flags", "tcp_flags_decimal"],
          ],
          "dependent_values" = [
            {
              "field" = "boundary_unmapped_code",
              "equals" = 99,
              "any_of" = [
                ["boundary_label"],
              ],
            },
            {
              "field" = "protocol_version_unmapped_code",
              "equals" = 99,
              "any_of" = [
                ["protocol_version_label"],
              ],
            },
          ],
        },
        "traffic" = {
          "cardinality" = "scalar",
          "fields" = {
            "bytes_ref" = {
              "cardinality" = "scalar",
            },
            "packets_ref" = {
              "cardinality" = "scalar",
            },
            "bytes_in_ref" = {
              "cardinality" = "scalar",
            },
            "bytes_out_ref" = {
              "cardinality" = "scalar",
            },
            "packets_in_ref" = {
              "cardinality" = "scalar",
            },
            "packets_out_ref" = {
              "cardinality" = "scalar",
            },
            "bytes_missed" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "chunks" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "chunks_in" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "chunks_out" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "start_time_millis" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "end_time_millis" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "start_time_dt" = ecspect_shared_8,
            "end_time_dt" = ecspect_shared_8,
            "timespan" = {
              "cardinality" = "scalar",
              "fields" = {
                "duration_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "start_time_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "end_time_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "start_time_dt" = ecspect_shared_8,
                "end_time_dt" = ecspect_shared_8,
                "type_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_type_code" = ecspect_shared_5,
                "duration_seconds" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_seconds_decimal" = ecspect_shared_2,
                "duration_minutes" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_minutes_decimal" = ecspect_shared_2,
                "duration_hours" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_hours_decimal" = ecspect_shared_2,
                "duration_days" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_days_decimal" = ecspect_shared_2,
                "duration_weeks" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_weeks_decimal" = ecspect_shared_2,
                "duration_months" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_months_decimal" = ecspect_shared_2,
                "duration_years" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_years_decimal" = ecspect_shared_2,
                "duration_type" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = ecspect_shared_9,
              "any_of" = ecspect_shared_6,
              "dependent_values" = ecspect_shared_21,
            },
          },
        },
        "session" = {
          "cardinality" = "scalar",
          "fields" = {
            "binding" = {
              "cardinality" = "scalar",
            },
            "session_ref" = {
              "cardinality" = "scalar",
            },
            "uid_ref" = {
              "cardinality" = "scalar",
            },
            "uid_alt_ref" = {
              "cardinality" = "scalar",
            },
            "uuid_ref" = {
              "cardinality" = "scalar",
            },
            "credential_uid_ref" = {
              "cardinality" = "scalar",
            },
            "credential_ref" = {
              "cardinality" = "scalar",
            },
            "expiration_reason" = {
              "cardinality" = "scalar",
            },
            "issuer" = {
              "cardinality" = "scalar",
            },
            "terminal" = {
              "cardinality" = "scalar",
            },
            "identical_count_decimal" = ecspect_shared_2,
            "created_time_dt" = ecspect_shared_8,
            "expiration_time_dt" = ecspect_shared_8,
            "mfa_used" = {
              "cardinality" = "scalar",
            },
            "is_remote" = {
              "cardinality" = "scalar",
            },
            "is_vpn" = {
              "cardinality" = "scalar",
            },
            "created_time_millis" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "expiration_time_millis" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "identity_ref" = {
              "cardinality" = "scalar",
            },
          },
          "not_together" = ecspect_shared_43,
          "variant" = ecspect_shared_0,
        },
        "cumulative_traffic" = {
          "cardinality" = "scalar",
          "fields" = {
            "bytes_ref" = {
              "cardinality" = "scalar",
            },
            "packets_ref" = {
              "cardinality" = "scalar",
            },
            "bytes_in_ref" = {
              "cardinality" = "scalar",
            },
            "bytes_out_ref" = {
              "cardinality" = "scalar",
            },
            "packets_in_ref" = {
              "cardinality" = "scalar",
            },
            "packets_out_ref" = {
              "cardinality" = "scalar",
            },
            "bytes_missed" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "chunks" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "chunks_in" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "chunks_out" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "start_time_millis" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "end_time_millis" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "start_time_dt" = ecspect_shared_8,
            "end_time_dt" = ecspect_shared_8,
            "timespan" = {
              "cardinality" = "scalar",
              "fields" = {
                "duration_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "start_time_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "end_time_millis" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "start_time_dt" = ecspect_shared_8,
                "end_time_dt" = ecspect_shared_8,
                "type_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_type_code" = ecspect_shared_5,
                "duration_seconds" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_seconds_decimal" = ecspect_shared_2,
                "duration_minutes" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_minutes_decimal" = ecspect_shared_2,
                "duration_hours" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_hours_decimal" = ecspect_shared_2,
                "duration_days" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_days_decimal" = ecspect_shared_2,
                "duration_weeks" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_weeks_decimal" = ecspect_shared_2,
                "duration_months" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_months_decimal" = ecspect_shared_2,
                "duration_years" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_years_decimal" = ecspect_shared_2,
                "duration_type" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = ecspect_shared_9,
              "any_of" = ecspect_shared_6,
              "dependent_values" = ecspect_shared_21,
            },
          },
        },
        "interface" = {
          "cardinality" = "scalar",
          "fields" = {
            "binding" = ecspect_shared_7,
            "native_ref" = ecspect_shared_7,
            "uid_ref" = {
              "cardinality" = "scalar",
            },
            "uid_numeric_ref" = {
              "cardinality" = "scalar",
            },
            "name_ref" = {
              "cardinality" = "scalar",
            },
            "ip_ref" = {
              "cardinality" = "scalar",
            },
            "mac_ref" = {
              "cardinality" = "scalar",
            },
            "hostname_ref" = {
              "cardinality" = "scalar",
            },
            "namespace" = {
              "cardinality" = "scalar",
            },
            "type_kind" = {
              "cardinality" = "scalar",
            },
            "type_label" = {
              "cardinality" = "scalar",
            },
            "type_unmapped_code" = ecspect_shared_5,
            "subnet_prefix" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "subnet_prefix_decimal" = ecspect_shared_2,
            "open_ports" = {
              "cardinality" = "array",
              "fields" = {
                "port" = {
                  "cardinality" = "scalar",
                  "required" = true,
                  "minimum" = 0,
                  "maximum" = 65535,
                },
                "protocol_name" = {
                  "cardinality" = "scalar",
                },
                "protocol_num" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "protocol_num_decimal" = ecspect_shared_2,
              },
              "not_together" = [
                ["protocol_num", "protocol_num_decimal"],
              ],
            },
          },
          "variant" = {
            "field" = "binding",
            "cases" = {
              "observer_ingress" = {
                "forbidden" = ["hostname"],
              },
              "observer_egress" = {
                "forbidden" = ["hostname"],
              },
            },
          },
          "any_of" = [
            ["uid_ref"],
            ["name_ref"],
            ["ip_ref"],
            ["mac_ref"],
            ["hostname_ref"],
          ],
          "dependent_any_of" = {
            "uid_numeric_ref" = [
              ["uid_ref"],
            ],
          },
          "not_together" = [
            ["type_kind", "type_unmapped_code"],
            ["subnet_prefix", "subnet_prefix_decimal"],
          ],
          "dependent_values" = [
            {
              "field" = "type_unmapped_code",
              "equals" = 99,
              "any_of" = [
                ["type_label"],
              ],
            },
          ],
        },
      },
      "not_together" = [
        ["routing_scope", "unmapped.routing_scope_code"],
        ["routing_scope", "unmapped.routing_scope_label"],
        ["session_ref", "empty_session"],
        ["routing_scope_label", "unmapped.routing_scope_label"],
        ["session", "session_ref"],
        ["session", "empty_session"],
        ["interface", "interface_ref"],
      ],
      "cardinality" = "scalar",
    },
    "event.ecspect.packet" = {
      "cardinality" = "array",
      "fields" = {
        "payload" = ecspect_shared_35,
        "payload_encoding" = {
          "cardinality" = "scalar",
        },
        "payload_encoding_unmapped_code" = ecspect_shared_5,
        "payload_encoding_label" = ecspect_shared_32,
        "capture_format" = {
          "cardinality" = "scalar",
        },
        "capture_format_unmapped_code" = ecspect_shared_5,
        "capture_format_label" = ecspect_shared_32,
        "capture_source" = {
          "cardinality" = "scalar",
        },
        "capture_source_unmapped_code" = ecspect_shared_5,
        "capture_source_label" = ecspect_shared_32,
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
  "record_references" = {
    "protocol_response_containers" = {
      "source" = {
        "root" = "ecspect.target.protocol_response",
        "descend" = ecspect_shared_38,
      },
      "target" = ecspect_shared_44,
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
        "descend" = ecspect_shared_39,
      },
      "target" = {
        "root" = "ecspect.target.protocol_response",
      },
    },
    "rdp_request" = {
      "source" = {
        "root" = "event.ecspect.rdp",
        "descend" = [
          {
            "field" = "request_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.protocol_request",
      },
    },
    "rdp_response" = {
      "source" = {
        "root" = "event.ecspect.rdp",
        "descend" = ecspect_shared_39,
      },
      "target" = {
        "root" = "ecspect.target.protocol_response",
      },
    },
    "protocol_request_containers" = {
      "source" = {
        "root" = "ecspect.target.protocol_request",
        "descend" = ecspect_shared_38,
      },
      "target" = ecspect_shared_44,
    },
    "tunnel_connection_direction" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "direction_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = [
          {
            "field" = "direction",
          },
        ],
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["inbound", "outbound", "internal", "unknown"],
        },
      },
    },
    "tunnel_connection_direction_code" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "direction_code_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.network.direction_unmapped_code",
        "value_type" = "number",
      },
    },
    "tunnel_connection_direction_label" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "direction_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.network.direction_label",
        "value_type" = "string",
      },
    },
    "tunnel_session" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "session_ref",
          },
        ],
      },
      "target" = ecspect_shared_36,
    },
    "tunnel_interface" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "interface_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
      },
    },
    "tunnel_traffic_bytes" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "traffic",
          },
          {
            "field" = "bytes_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = ecspect_shared_24,
        "value_type" = "number",
      },
    },
    "tunnel_traffic_packets" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "traffic",
          },
          {
            "field" = "packets_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = ecspect_shared_23,
        "value_type" = "number",
      },
    },
    "tunnel_connection_community_uid" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "community_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = [
          {
            "field" = "community_id",
          },
        ],
        "value_type" = "string",
      },
    },
    "tunnel_connection_protocol_name" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "protocol_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = [
          {
            "field" = "transport",
          },
        ],
        "value_type" = "string",
      },
    },
    "tunnel_connection_protocol_num" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "protocol_num_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = [
          {
            "field" = "iana_number",
          },
        ],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "integer_decimal",
        },
      },
    },
    "tunnel_connection_protocol_version" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "protocol_version_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = [
          {
            "field" = "type",
          },
        ],
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["ipv4", "ipv6"],
        },
      },
    },
    "tunnel_connection_uid" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.id",
        "value_type" = "string",
      },
    },
    "tunnel_source_session" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_12,
          {
            "field" = "session_ref",
          },
        ],
      },
      "target" = ecspect_shared_36,
    },
    "tunnel_source_session_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_12,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "session",
        "descend" = ecspect_shared_22,
        "value_type" = "string",
      },
      "within" = ecspect_shared_30,
    },
    "tunnel_source_session_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_12,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
      "within" = ecspect_shared_30,
    },
    "tunnel_source_session_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_12,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = 1,
        "target_fields" = ["id", "reference", "raw.uid_alt"],
      },
    },
    "tunnel_source_session_credential_uid" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_12,
          {
            "field" = "credential_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = 1,
        "target_fields" = ecspect_shared_33,
      },
    },
    "tunnel_source_session_credential" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "session",
          },
          {
            "field" = "credential_ref",
          },
        ],
      },
      "target" = ecspect_shared_42,
    },
    "tunnel_connection_session" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_12,
          {
            "field" = "session_ref",
          },
        ],
      },
      "target" = ecspect_shared_36,
    },
    "tunnel_connection_session_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_12,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "session",
        "descend" = ecspect_shared_22,
        "value_type" = "string",
      },
      "within" = ecspect_shared_31,
    },
    "tunnel_connection_session_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_12,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
      "within" = ecspect_shared_31,
    },
    "tunnel_connection_session_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_12,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = 2,
        "target_fields" = ["id", "reference", "raw.uid_alt"],
      },
    },
    "tunnel_connection_session_credential_uid" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_12,
          {
            "field" = "credential_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = 2,
        "target_fields" = ecspect_shared_33,
      },
    },
    "tunnel_connection_session_credential" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          {
            "field" = "session",
          },
          {
            "field" = "credential_ref",
          },
        ],
      },
      "target" = ecspect_shared_42,
    },
    "tunnel_traffic_bytes_in" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "traffic",
          },
          {
            "field" = "bytes_in_ref",
          },
        ],
      },
      "target" = {
        "root" = "destination",
        "descend" = ecspect_shared_24,
        "value_type" = "number",
      },
    },
    "tunnel_traffic_bytes_out" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "traffic",
          },
          {
            "field" = "bytes_out_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_24,
        "value_type" = "number",
      },
    },
    "tunnel_traffic_packets_in" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "traffic",
          },
          {
            "field" = "packets_in_ref",
          },
        ],
      },
      "target" = {
        "root" = "destination",
        "descend" = ecspect_shared_23,
        "value_type" = "number",
      },
    },
    "tunnel_traffic_packets_out" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "traffic",
          },
          {
            "field" = "packets_out_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_23,
        "value_type" = "number",
      },
    },
    "tunnel_cumulative_traffic_bytes" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "cumulative_traffic",
          },
          {
            "field" = "bytes_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = ecspect_shared_24,
        "value_type" = "number",
      },
    },
    "tunnel_cumulative_traffic_packets" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "cumulative_traffic",
          },
          {
            "field" = "packets_ref",
          },
        ],
      },
      "target" = {
        "root" = "network",
        "descend" = ecspect_shared_23,
        "value_type" = "number",
      },
    },
    "tunnel_cumulative_traffic_bytes_in" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "cumulative_traffic",
          },
          {
            "field" = "bytes_in_ref",
          },
        ],
      },
      "target" = {
        "root" = "destination",
        "descend" = ecspect_shared_24,
        "value_type" = "number",
      },
    },
    "tunnel_cumulative_traffic_bytes_out" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "cumulative_traffic",
          },
          {
            "field" = "bytes_out_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_24,
        "value_type" = "number",
      },
    },
    "tunnel_cumulative_traffic_packets_in" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "cumulative_traffic",
          },
          {
            "field" = "packets_in_ref",
          },
        ],
      },
      "target" = {
        "root" = "destination",
        "descend" = ecspect_shared_23,
        "value_type" = "number",
      },
    },
    "tunnel_cumulative_traffic_packets_out" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "cumulative_traffic",
          },
          {
            "field" = "packets_out_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_23,
        "value_type" = "number",
      },
    },
    "tunnel_source_session_primary_owns_identity" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_20,
    },
    "tunnel_source_session_primary_owns_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_owns_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_29,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_owns_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_administers_identity" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
    },
    "tunnel_source_session_primary_administers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_administers_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_27,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_administers_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_depends_on_identity" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
    },
    "tunnel_source_session_primary_depends_on_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_depends_on_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_28,
      "within" = ecspect_shared_10,
    },
    "tunnel_source_session_primary_depends_on_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_10,
    },
    "tunnel_connection_session_primary_owns_identity" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_15,
          {
            "field" = "identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_20,
    },
    "tunnel_connection_session_primary_owns_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_15,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_owns_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_15,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_29,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_owns_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_15,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_administers_identity" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_13,
          {
            "field" = "identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
    },
    "tunnel_connection_session_primary_administers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_13,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_administers_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_13,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_27,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_administers_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_13,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_16,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_depends_on_identity" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_14,
          {
            "field" = "identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
    },
    "tunnel_connection_session_primary_depends_on_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_14,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_depends_on_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_14,
          {
            "field" = "uuid_ref",
          },
        ],
      },
      "target" = ecspect_shared_28,
      "within" = ecspect_shared_11,
    },
    "tunnel_connection_session_primary_depends_on_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "connection_info",
          },
          ecspect_shared_14,
          {
            "field" = "uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_11,
    },
    "tunnel_interface_ingress" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_25,
          {
            "field" = "native_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.ingress.interface",
      },
    },
    "tunnel_interface_ingress_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_25,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.ingress.interface",
        "descend" = ecspect_shared_22,
        "value_type" = "string",
      },
      "within" = ecspect_shared_18,
    },
    "tunnel_interface_ingress_uid_numeric_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_25,
          {
            "field" = "uid_numeric_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.ingress.interface",
        "descend" = ecspect_shared_22,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_18,
    },
    "tunnel_interface_ingress_name_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_25,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.ingress.interface",
        "descend" = ecspect_shared_41,
        "value_type" = "string",
      },
      "within" = ecspect_shared_34,
    },
    "tunnel_interface_egress" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_26,
          {
            "field" = "native_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.egress.interface",
      },
    },
    "tunnel_interface_egress_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_26,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.egress.interface",
        "descend" = ecspect_shared_22,
        "value_type" = "string",
      },
      "within" = ecspect_shared_18,
    },
    "tunnel_interface_egress_uid_numeric_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_26,
          {
            "field" = "uid_numeric_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.egress.interface",
        "descend" = ecspect_shared_22,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_18,
    },
    "tunnel_interface_egress_name_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          ecspect_shared_26,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.egress.interface",
        "descend" = ecspect_shared_41,
        "value_type" = "string",
      },
      "within" = ecspect_shared_34,
    },
    "tunnel_interface_ip_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "interface",
          },
          {
            "field" = "ip_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.ip",
        "value_type" = "string",
      },
    },
    "tunnel_interface_mac_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "interface",
          },
          {
            "field" = "mac_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.mac",
        "value_type" = "string",
      },
    },
    "tunnel_interface_hostname_ref" = {
      "source" = {
        "root" = "event.ecspect.tunnel",
        "descend" = [
          {
            "field" = "interface",
          },
          {
            "field" = "hostname_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.hostname",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "related",
            "descend" = [
              {
                "field" = "hosts",
              },
            ],
            "value_type" = "string",
          },
        ],
      },
    },
  },
  "record_json_text" = {
    "protocol_response_data" = {
      "source" = {
        "root" = "ecspect.target.protocol_response",
        "descend" = ecspect_shared_40,
      },
    },
    "protocol_request_data" = {
      "source" = {
        "root" = "ecspect.target.protocol_request",
        "descend" = ecspect_shared_40,
      },
    },
  },
}
