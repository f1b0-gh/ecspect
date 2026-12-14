let ecspect_shared_0 = {"primary_owns"={"target"={"root"="entity.relationships.owns.entity.id","value_type"="string"},"owner_guard"={}},"primary_administers"={"target"={"root"="entity.relationships.administers.entity.id","value_type"="string"},"owner_guard"={}},"primary_depends_on"={"target"={"root"="entity.relationships.depends_on.entity.id","value_type"="string"},"owner_guard"={}}} in
let ecspect_shared_1 = {"cardinality"="scalar","lexical"="integer_decimal"} in
let ecspect_shared_2 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_3 = {"kind"="source_ancestor_reference","field"="native_ref","depth"=1,"target_field"="id"} in
let ecspect_shared_4 = [["duration_millis"],["start_time_millis"],["end_time_millis"],["duration_seconds"],["duration_seconds_decimal"],["duration_minutes"],["duration_minutes_decimal"],["duration_hours"],["duration_hours_decimal"],["duration_days"],["duration_days_decimal"],["duration_weeks"],["duration_weeks_decimal"],["duration_months"],["duration_months_decimal"],["duration_years"],["duration_years_decimal"]] in
let ecspect_shared_5 = [["duration_type","unmapped_type_code"],["duration_seconds","duration_seconds_decimal"],["duration_minutes","duration_minutes_decimal"],["duration_hours","duration_hours_decimal"],["duration_days","duration_days_decimal"],["duration_weeks","duration_weeks_decimal"],["duration_months","duration_months_decimal"],["duration_years","duration_years_decimal"]] in
let ecspect_shared_6 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_7 = {"field"="interface","variant"="observer_ingress"} in
let ecspect_shared_8 = {"field"="interface","variant"="observer_egress"} in
let ecspect_shared_9 = {"root"="destination","descend"=[{"field"="packets"}],"value_type"="number"} in
let ecspect_shared_10 = {"root"="destination","descend"=[{"field"="bytes"}],"value_type"="number"} in
let ecspect_shared_11 = [{"field"="unmapped_type_code","equals"=99,"any_of"=[["type_label"]]}] in
let ecspect_shared_12 = {"root"="network","descend"=[{"field"="packets"}],"value_type"="number"} in
let ecspect_shared_13 = {"root"="source","descend"=[{"field"="packets"}],"value_type"="number"} in
let ecspect_shared_14 = {"root"="network","descend"=[{"field"="bytes"}],"value_type"="number"} in
let ecspect_shared_15 = {"root"="source","descend"=[{"field"="bytes"}],"value_type"="number"} in
let ecspect_shared_16 = {"kind"="source_ancestor_reference","field"="native_ref","depth"=1,"target_field"="name"} in
let ecspect_shared_17 = {"cardinality"="scalar","required"=true} in
# Tunnel caller retains native roots, branch choices and annotation identities.
let c = import "../../../library/composition.ncl" in
let connection = import "../../../library/connection-source.ncl" in
let s = import "../../../library/connection-session.ncl" in
{
  "fields" = {
    "event.ecspect.tunnel" = {
      "fields" = {
        "routing_scope" = {
          "cardinality" = "scalar",
        },
        "unmapped.routing_scope_code" = ecspect_shared_6,
        "unmapped.routing_scope_label" = {
          "cardinality" = "scalar",
        },
        "session_ref" = {
          "cardinality" = "scalar",
        },
        "empty_session" = {
          "cardinality" = "scalar",
          "allowed_values" = [true],
        },
        "interface_ref" = {
          "cardinality" = "scalar",
        },
        "routing_scope_label" = {
          "cardinality" = "scalar",
        },
        "connection_info" = connection.body {cardinality = "scalar",
          "direction_fields" = {
            "direction_ref" = {
              "cardinality" = "scalar",
            },
            "direction_code_ref" = {
              "cardinality" = "scalar",
            },
            "direction_label_ref" = {
              "cardinality" = "scalar",
            },
          },
          "owner_fields" = {
          },
          "direction_choices" = [["direction_ref"], ["direction_code_ref"], ["direction_local"]],
          "direction_dependencies" = [],
          "owner_rules" = {
          },
          "session" = {
            "cases" = {
              "target_session" = s.target_case,
              "primary_owns" = s.relationship_case,
              "primary_administers" = s.relationship_case,
              "primary_depends_on" = s.relationship_case,
            },
          },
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
            "start_time_dt" = ecspect_shared_2,
            "end_time_dt" = ecspect_shared_2,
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
                "start_time_dt" = ecspect_shared_2,
                "end_time_dt" = ecspect_shared_2,
                "type_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_type_code" = ecspect_shared_6,
                "duration_seconds" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_seconds_decimal" = ecspect_shared_1,
                "duration_minutes" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_minutes_decimal" = ecspect_shared_1,
                "duration_hours" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_hours_decimal" = ecspect_shared_1,
                "duration_days" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_days_decimal" = ecspect_shared_1,
                "duration_weeks" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_weeks_decimal" = ecspect_shared_1,
                "duration_months" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_months_decimal" = ecspect_shared_1,
                "duration_years" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_years_decimal" = ecspect_shared_1,
                "duration_type" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = ecspect_shared_5,
              "any_of" = ecspect_shared_4,
              "dependent_values" = ecspect_shared_11,
            },
          },
        },
        "session" = s.body {cases = {
            "target_session" = s.target_case,
            "primary_owns" = s.relationship_case,
            "primary_administers" = s.relationship_case,
            "primary_depends_on" = s.relationship_case,
        }},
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
            "start_time_dt" = ecspect_shared_2,
            "end_time_dt" = ecspect_shared_2,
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
                "start_time_dt" = ecspect_shared_2,
                "end_time_dt" = ecspect_shared_2,
                "type_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_type_code" = ecspect_shared_6,
                "duration_seconds" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_seconds_decimal" = ecspect_shared_1,
                "duration_minutes" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_minutes_decimal" = ecspect_shared_1,
                "duration_hours" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_hours_decimal" = ecspect_shared_1,
                "duration_days" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_days_decimal" = ecspect_shared_1,
                "duration_weeks" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_weeks_decimal" = ecspect_shared_1,
                "duration_months" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_months_decimal" = ecspect_shared_1,
                "duration_years" = {
                  "cardinality" = "scalar",
                  "minimum" = -9223372036854775808,
                  "maximum" = 9223372036854775807,
                },
                "duration_years_decimal" = ecspect_shared_1,
                "duration_type" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = ecspect_shared_5,
              "any_of" = ecspect_shared_4,
              "dependent_values" = ecspect_shared_11,
            },
          },
        },
        "interface" = {
          "cardinality" = "scalar",
          "fields" = {
            "binding" = ecspect_shared_17,
            "native_ref" = ecspect_shared_17,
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
            "type_unmapped_code" = ecspect_shared_6,
            "subnet_prefix" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "subnet_prefix_decimal" = ecspect_shared_1,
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
                "protocol_num_decimal" = ecspect_shared_1,
              },
              "not_together" = [["protocol_num", "protocol_num_decimal"]],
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
          "any_of" = [["uid_ref"], ["name_ref"], ["ip_ref"], ["mac_ref"], ["hostname_ref"]],
          "dependent_any_of" = {
            "uid_numeric_ref" = [["uid_ref"]],
          },
          "not_together" = [["type_kind", "type_unmapped_code"], ["subnet_prefix", "subnet_prefix_decimal"]],
          "dependent_values" = [{
              "field" = "type_unmapped_code",
              "equals" = 99,
              "any_of" = [["type_label"]],
          }],
        },
      },
      "not_together" = [["routing_scope", "unmapped.routing_scope_code"], ["routing_scope", "unmapped.routing_scope_label"], ["session_ref", "empty_session"], ["routing_scope_label", "unmapped.routing_scope_label"], ["session", "session_ref"], ["session", "empty_session"], ["interface", "interface_ref"]],
      "cardinality" = "scalar",
    },
  },
  "record_references" = c.fields {
    local = {
      "tunnel_session" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "session_ref",
          }],
        },
        "target" = {
          "root" = "entity.target",
          "variant" = "session",
        },
      },
      "tunnel_interface" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "interface_ref",
          }],
        },
        "target" = {
          "root" = "entity.target",
          "variant" = "network_interface",
        },
      },
      "tunnel_traffic_bytes" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "traffic",
            }, {
              "field" = "bytes_ref",
          }],
        },
        "target" = ecspect_shared_14,
      },
      "tunnel_traffic_packets" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "traffic",
            }, {
              "field" = "packets_ref",
          }],
        },
        "target" = ecspect_shared_12,
      },
      "tunnel_traffic_bytes_in" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "traffic",
            }, {
              "field" = "bytes_in_ref",
          }],
        },
        "target" = ecspect_shared_10,
      },
      "tunnel_traffic_bytes_out" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "traffic",
            }, {
              "field" = "bytes_out_ref",
          }],
        },
        "target" = ecspect_shared_15,
      },
      "tunnel_traffic_packets_in" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "traffic",
            }, {
              "field" = "packets_in_ref",
          }],
        },
        "target" = ecspect_shared_9,
      },
      "tunnel_traffic_packets_out" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "traffic",
            }, {
              "field" = "packets_out_ref",
          }],
        },
        "target" = ecspect_shared_13,
      },
      "tunnel_cumulative_traffic_bytes" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "cumulative_traffic",
            }, {
              "field" = "bytes_ref",
          }],
        },
        "target" = ecspect_shared_14,
      },
      "tunnel_cumulative_traffic_packets" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "cumulative_traffic",
            }, {
              "field" = "packets_ref",
          }],
        },
        "target" = ecspect_shared_12,
      },
      "tunnel_cumulative_traffic_bytes_in" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "cumulative_traffic",
            }, {
              "field" = "bytes_in_ref",
          }],
        },
        "target" = ecspect_shared_10,
      },
      "tunnel_cumulative_traffic_bytes_out" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "cumulative_traffic",
            }, {
              "field" = "bytes_out_ref",
          }],
        },
        "target" = ecspect_shared_15,
      },
      "tunnel_cumulative_traffic_packets_in" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "cumulative_traffic",
            }, {
              "field" = "packets_in_ref",
          }],
        },
        "target" = ecspect_shared_9,
      },
      "tunnel_cumulative_traffic_packets_out" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "cumulative_traffic",
            }, {
              "field" = "packets_out_ref",
          }],
        },
        "target" = ecspect_shared_13,
      },
      "tunnel_interface_ingress" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_7, {
              "field" = "native_ref",
          }],
        },
        "target" = {
          "root" = "observer.ingress.interface",
        },
      },
      "tunnel_interface_ingress_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_7, {
              "field" = "uid_ref",
          }],
        },
        "target" = {
          "root" = "observer.ingress.interface",
          "descend" = [{
              "field" = "id",
          }],
          "value_type" = "string",
        },
        "within" = ecspect_shared_3,
      },
      "tunnel_interface_ingress_uid_numeric_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_7, {
              "field" = "uid_numeric_ref",
          }],
        },
        "target" = {
          "root" = "observer.ingress.interface",
          "descend" = [{
              "field" = "id",
          }],
          "value_type" = "string",
          "predicates" = {
            "lexical" = "long_decimal",
          },
        },
        "within" = ecspect_shared_3,
      },
      "tunnel_interface_ingress_name_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_7, {
              "field" = "name_ref",
          }],
        },
        "target" = {
          "root" = "observer.ingress.interface",
          "descend" = [{
              "field" = "name",
          }],
          "value_type" = "string",
        },
        "within" = ecspect_shared_16,
      },
      "tunnel_interface_egress" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_8, {
              "field" = "native_ref",
          }],
        },
        "target" = {
          "root" = "observer.egress.interface",
        },
      },
      "tunnel_interface_egress_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_8, {
              "field" = "uid_ref",
          }],
        },
        "target" = {
          "root" = "observer.egress.interface",
          "descend" = [{
              "field" = "id",
          }],
          "value_type" = "string",
        },
        "within" = ecspect_shared_3,
      },
      "tunnel_interface_egress_uid_numeric_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_8, {
              "field" = "uid_numeric_ref",
          }],
        },
        "target" = {
          "root" = "observer.egress.interface",
          "descend" = [{
              "field" = "id",
          }],
          "value_type" = "string",
          "predicates" = {
            "lexical" = "long_decimal",
          },
        },
        "within" = ecspect_shared_3,
      },
      "tunnel_interface_egress_name_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [ecspect_shared_8, {
              "field" = "name_ref",
          }],
        },
        "target" = {
          "root" = "observer.egress.interface",
          "descend" = [{
              "field" = "name",
          }],
          "value_type" = "string",
        },
        "within" = ecspect_shared_16,
      },
      "tunnel_interface_ip_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "interface",
            }, {
              "field" = "ip_ref",
          }],
        },
        "target" = {
          "root" = "observer.ip",
          "value_type" = "string",
        },
      },
      "tunnel_interface_mac_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "interface",
            }, {
              "field" = "mac_ref",
          }],
        },
        "target" = {
          "root" = "observer.mac",
          "value_type" = "string",
        },
      },
      "tunnel_interface_hostname_ref" = {
        "source" = {
          "root" = "event.ecspect.tunnel",
          "descend" = [{
              "field" = "interface",
            }, {
              "field" = "hostname_ref",
          }],
        },
        "target" = {
          "root" = "observer.hostname",
          "value_type" = "string",
          "alternatives" = [{
              "root" = "related.hosts",
              "value_type" = "string",
          }],
        },
      },
    },
    connection_values = connection.native_references {
      "root" = "event.ecspect.tunnel",
      "path" = [{
          "field" = "connection_info",
      }],
      "prefix" = "tunnel_connection",
      "targets" = {
        "community_uid" = {
          "root" = "network",
          "descend" = [{
              "field" = "community_id",
          }],
          "value_type" = "string",
        },
        "protocol_name" = {
          "root" = "network",
          "descend" = [{
              "field" = "transport",
          }],
          "value_type" = "string",
        },
        "protocol_num" = {
          "root" = "network",
          "descend" = [{
              "field" = "iana_number",
          }],
          "value_type" = "string",
          "predicates" = {
            "lexical" = "integer_decimal",
          },
        },
        "protocol_version" = {
          "root" = "network",
          "descend" = [{
              "field" = "type",
          }],
          "value_type" = "string",
          "predicates" = {
            "allowed_values" = ["ipv4", "ipv6"],
          },
        },
        "uid" = {
          "root" = "entity.id",
          "value_type" = "string",
        },
      },
      "guards" = {
        "community_uid" = {
        },
        "protocol_name" = {
        },
        "protocol_num" = {
        },
        "protocol_version" = {
        },
        "uid" = {
        },
      },
    },
    directions = connection.tunnel_direction_references {
      "root" = "event.ecspect.tunnel",
      "path" = [{
          "field" = "connection_info",
      }],
      "prefix" = "tunnel_connection",
    },
    source_session = s.target_references {
      "root" = "event.ecspect.tunnel",
      "path" = [],
      "depth" = 1,
      "prefix" = "tunnel_source_session",
      "relationships" = ecspect_shared_0,
    },
    source_relationships = s.relationship_references {
      "root" = "event.ecspect.tunnel",
      "path" = [],
      "depth" = 1,
      "prefix" = "tunnel_source_session",
      "relationships" = ecspect_shared_0,
    },
    connection_session = s.target_references {
      "root" = "event.ecspect.tunnel",
      "path" = [{
          "field" = "connection_info",
      }],
      "depth" = 2,
      "prefix" = "tunnel_connection_session",
      "relationships" = ecspect_shared_0,
    },
    connection_relationships = s.relationship_references {
      "root" = "event.ecspect.tunnel",
      "path" = [{
          "field" = "connection_info",
      }],
      "depth" = 2,
      "prefix" = "tunnel_connection_session",
      "relationships" = ecspect_shared_0,
    }
  },
}
