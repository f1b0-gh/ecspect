# Exact source occurrences, with explicit native network/target/relationship owners.
let c = import "../composition.ncl" in
let connection = import "../connection-source.ncl" in
let s = import "../connection-session.ncl" in
{
  "fields" = {
    "ecspect.target.connection_observation" = connection.body {cardinality = "array",
      "direction_fields" = {
        "direction_ref" = {
          "cardinality" = "scalar",
        },
        "direction_unmapped_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
        "direction_label" = {
          "cardinality" = "scalar",
          "min_length" = 0,
        },
      },
      "owner_fields" = {
        "network_ref" = {
          "cardinality" = "scalar",
        },
        "connection_owner_ref" = {
          "cardinality" = "scalar",
        },
      },
      "direction_choices" = [["direction_ref"], ["direction_unmapped_code"], ["direction_local"]],
      "direction_dependencies" = [{field = "direction_unmapped_code", equals = 99, any_of = [["direction_label"]]}],
      "owner_rules" = {
        "dependent_any_of" = {
          "direction_ref" = [["network_ref"]],
          "community_uid_ref" = [["network_ref"]],
          "protocol_name_ref" = [["network_ref"]],
          "protocol_num_ref" = [["network_ref"]],
          "protocol_version_ref" = [["network_ref"]],
          "uid_ref" = [["connection_owner_ref"]],
        },
      },
      "session" = {
        "cases" = {
          "target_session" = s.target_case,
          "connection_owns" = s.relationship_case,
          "connection_administers" = s.relationship_case,
          "connection_depends_on" = s.relationship_case,
        },
      },
    },
  },
  "record_references" = c.fields {local = {
      "finding_connection_network" = {
        "source" = {
          "root" = "ecspect.target.connection_observation",
          "descend" = [{
              "field" = "network_ref",
          }],
        },
        "target" = {
          "root" = "network",
        },
      },
      "finding_connection_owner" = {
        "source" = {
          "root" = "ecspect.target.connection_observation",
          "descend" = [{
              "field" = "connection_owner_ref",
          }],
        },
        "target" = {
          "root" = "entity.target",
          "variant" = "connection",
        },
      },
      "finding_connection_direction" = {
        "source" = {
          "root" = "ecspect.target.connection_observation",
          "descend" = [{
              "field" = "direction_ref",
          }],
        },
        "target" = {
          "root" = "network",
          "descend" = [{
              "field" = "direction",
          }],
          "value_type" = "string",
          "predicates" = {
            "allowed_values" = ["inbound", "outbound", "internal"],
          },
        },
        "within" = {
          "kind" = "source_ancestor_reference",
          "field" = "network_ref",
          "depth" = 0,
          "target_field" = "direction",
        },
      },
    }, native = connection.native_references {
      "root" = "ecspect.target.connection_observation",
      "path" = [],
      "prefix" = "finding_connection",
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
          "root" = "entity.target",
          "variant" = "connection",
          "descend" = [{
              "field" = "id",
          }],
          "value_type" = "string",
        },
      },
      "guards" = {
        "community_uid" = {
          "within" = {
            "kind" = "source_ancestor_reference",
            "field" = "network_ref",
            "depth" = 0,
            "target_field" = "community_id",
          },
        },
        "protocol_name" = {
          "within" = {
            "kind" = "source_ancestor_reference",
            "field" = "network_ref",
            "depth" = 0,
            "target_field" = "transport",
          },
        },
        "protocol_num" = {
          "within" = {
            "kind" = "source_ancestor_reference",
            "field" = "network_ref",
            "depth" = 0,
            "target_field" = "iana_number",
          },
        },
        "protocol_version" = {
          "within" = {
            "kind" = "source_ancestor_reference",
            "field" = "network_ref",
            "depth" = 0,
            "target_field" = "type",
          },
        },
        "uid" = {
          "within" = {
            "kind" = "source_ancestor_reference",
            "field" = "connection_owner_ref",
            "depth" = 0,
            "target_field" = "id",
          },
        },
      },
    }, sessions = s.target_references {
      "root" = "ecspect.target.connection_observation",
      "path" = [],
      "depth" = 1,
      "prefix" = "finding_connection_session",
    }, relationships = s.relationship_references {
      "root" = "ecspect.target.connection_observation",
      "path" = [],
      "depth" = 1,
      "prefix" = "finding_connection_session",
      "relationships" = {
        "connection_owns" = {
          "target" = {
            "root" = "entity.target",
            "variant" = "connection",
            "descend" = [{
                "field" = "relationships.owns",
              }, {
                "field" = "entity",
              }, {
                "field" = "id",
            }],
            "value_type" = "string",
          },
          "owner_guard" = {
            "within" = {
              "kind" = "source_ancestor_reference_fields",
              "field" = "connection_owner_ref",
              "depth" = 0,
              "target_fields" = ["relationships.owns.entity.id"],
            },
          },
        },
        "connection_administers" = {
          "target" = {
            "root" = "entity.target",
            "variant" = "connection",
            "descend" = [{
                "field" = "relationships.administers",
              }, {
                "field" = "entity",
              }, {
                "field" = "id",
            }],
            "value_type" = "string",
          },
          "owner_guard" = {
            "within" = {
              "kind" = "source_ancestor_reference_fields",
              "field" = "connection_owner_ref",
              "depth" = 0,
              "target_fields" = ["relationships.administers.entity.id"],
            },
          },
        },
        "connection_depends_on" = {
          "target" = {
            "root" = "entity.target",
            "variant" = "connection",
            "descend" = [{
                "field" = "relationships.depends_on",
              }, {
                "field" = "entity",
              }, {
                "field" = "id",
            }],
            "value_type" = "string",
          },
          "owner_guard" = {
            "within" = {
              "kind" = "source_ancestor_reference_fields",
              "field" = "connection_owner_ref",
              "depth" = 0,
              "target_fields" = ["relationships.depends_on.entity.id"],
            },
          },
        },
      },
  }},
}
