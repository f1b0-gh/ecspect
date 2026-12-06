let ecspect_shared_0 = {"cardinality"="scalar","allowed_values"=[0,99]} in
# Complete connection source facts; native-owner configuration stays with each caller.
let c = import "composition.ncl" in
let s = import "connection-session.ncl" in
{
  "body" = fun cfg => ({
      "cardinality" = cfg.cardinality,
      "fields" = c.fields {common = {
          "boundary" = {
            "cardinality" = "scalar",
          },
          "boundary_label" = {
            "cardinality" = "scalar",
          },
          "boundary_unmapped_code" = ecspect_shared_0,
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
          "protocol_version_unmapped_code" = ecspect_shared_0,
          "flag_history" = {
            "cardinality" = "scalar",
          },
          "tcp_flags" = {
            "cardinality" = "scalar",
            "minimum" = -9223372036854775808,
            "maximum" = 9223372036854775807,
          },
          "tcp_flags_decimal" = {
            "cardinality" = "scalar",
            "lexical" = "integer_decimal",
          },
          "uid_ref" = {
            "cardinality" = "scalar",
          },
          "direction_local" = {
            "cardinality" = "scalar",
            "allowed_values" = [true],
          },
          "session" = s.body cfg.session,
        }, direction = cfg.direction_fields, owners = cfg.owner_fields},
      "one_of" = cfg.direction_choices,
      "not_together" = [["boundary", "boundary_unmapped_code"], ["protocol_version_ref", "protocol_version_unmapped_code"], ["tcp_flags", "tcp_flags_decimal"]],
      "dependent_values" = [{
          "field" = "boundary_unmapped_code",
          "equals" = 99,
          "any_of" = [["boundary_label"]],
        }, {
          "field" = "protocol_version_unmapped_code",
          "equals" = 99,
          "any_of" = [["protocol_version_label"]],
      }] @ cfg.direction_dependencies,
  }) & cfg.owner_rules,
  "native_references" = fun cfg => {
    "%{cfg.prefix}_community_uid" = ({
        "source" = {
          "root" = cfg.root,
          "descend" = cfg.path @ [{field = "community_uid_ref"}],
        },
        "target" = cfg.targets.community_uid,
    }) & cfg.guards.community_uid,
    "%{cfg.prefix}_protocol_name" = ({
        "source" = {
          "root" = cfg.root,
          "descend" = cfg.path @ [{field = "protocol_name_ref"}],
        },
        "target" = cfg.targets.protocol_name,
    }) & cfg.guards.protocol_name,
    "%{cfg.prefix}_protocol_num" = ({
        "source" = {
          "root" = cfg.root,
          "descend" = cfg.path @ [{field = "protocol_num_ref"}],
        },
        "target" = cfg.targets.protocol_num,
    }) & cfg.guards.protocol_num,
    "%{cfg.prefix}_protocol_version" = ({
        "source" = {
          "root" = cfg.root,
          "descend" = cfg.path @ [{field = "protocol_version_ref"}],
        },
        "target" = cfg.targets.protocol_version,
    }) & cfg.guards.protocol_version,
    "%{cfg.prefix}_uid" = ({
        "source" = {
          "root" = cfg.root,
          "descend" = cfg.path @ [{field = "uid_ref"}],
        },
        "target" = cfg.targets.uid,
    }) & cfg.guards.uid,
  },
  "tunnel_direction_references" = fun cfg => {
    "%{cfg.prefix}_direction" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [{field = "direction_ref"}],
      },
      "target" = {
        "root" = "network",
        "descend" = [{
            "field" = "direction",
        }],
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["inbound", "outbound", "internal", "unknown"],
        },
      },
    },
    "%{cfg.prefix}_direction_code" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [{field = "direction_code_ref"}],
      },
      "target" = {
        "root" = "ecspect.target.network.direction_unmapped_code",
        "value_type" = "number",
      },
    },
    "%{cfg.prefix}_direction_label" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [{field = "direction_label_ref"}],
      },
      "target" = {
        "root" = "ecspect.target.network.direction_label",
        "value_type" = "string",
      },
    },
  },
}
