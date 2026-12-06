let ecspect_shared_0 = {"field"="session","variant"="target_session"} in
let ecspect_shared_1 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_2 = {"cardinality"="scalar","required"=true} in
# Optional authenticated-session facts and finite exact native-owner routes.
let c = import "composition.ncl" in
{
  "body" = fun cfg => {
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
      "identical_count_decimal" = {
        "cardinality" = "scalar",
        "lexical" = "integer_decimal",
      },
      "created_time_dt" = ecspect_shared_1,
      "expiration_time_dt" = ecspect_shared_1,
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
    "not_together" = [["credential_uid_ref", "credential_ref"]],
    "variant" = {
      "field" = "binding",
      "required" = false,
      "untagged" = {
        "forbidden" = ["session_ref", "uid_ref", "uid_alt_ref", "uuid_ref", "credential_uid_ref", "identity_ref"],
      },
      "cases" = cfg.cases,
    },
  },
  "target_case" = {
    "fields" = {
      "session_ref" = ecspect_shared_2,
    },
    "forbidden" = ["identity_ref"],
  },
  "relationship_case" = {
    "fields" = {
      "identity_ref" = ecspect_shared_2,
      "uid_ref" = {
        "cardinality" = "scalar",
      },
      "uuid_ref" = {
        "cardinality" = "scalar",
      },
      "uid_alt_ref" = {
        "cardinality" = "scalar",
      },
    },
    "any_of" = [["uid_ref"], ["uuid_ref"], ["uid_alt_ref"]],
    "forbidden" = ["session_ref", "credential_uid_ref"],
  },
  "target_references" = fun cfg => {
    "%{cfg.prefix}" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [ecspect_shared_0, {
            "field" = "session_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "session",
      },
    },
    "%{cfg.prefix}_uid_ref" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [ecspect_shared_0, {
            "field" = "uid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "session",
        "descend" = [{
            "field" = "id",
        }],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = cfg.depth,
        "target_fields" = ["id"],
      },
    },
    "%{cfg.prefix}_uuid_ref" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [ecspect_shared_0, {
            "field" = "uuid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "session",
        "descend" = [{
            "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "uuid",
        },
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = cfg.depth,
        "target_fields" = ["id"],
      },
    },
    "%{cfg.prefix}_uid_alt_ref" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [ecspect_shared_0, {
            "field" = "uid_alt_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "session",
        "descend" = [{
            "field" = "id",
        }],
        "value_type" = "string",
        "alternatives" = [{
            "root" = "entity.target",
            "variant" = "session",
            "descend" = [{
                "field" = "reference",
            }],
            "value_type" = "string",
          }, {
            "root" = "entity.target",
            "variant" = "session",
            "descend" = [{
                "field" = "raw.uid_alt",
            }],
            "value_type" = "string",
        }],
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = cfg.depth,
        "target_fields" = ["id", "reference", "raw.uid_alt"],
      },
    },
    "%{cfg.prefix}_credential_uid" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [ecspect_shared_0, {
            "field" = "credential_uid_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "session",
        "descend" = [{
            "field" = "relationships.owns",
          }, {
            "field" = "entity",
          }, {
            "field" = "id",
        }],
        "value_type" = "string",
        "alternatives" = [{
            "root" = "entity.target",
            "variant" = "session",
            "descend" = [{
                "field" = "relationships.administers",
              }, {
                "field" = "entity",
              }, {
                "field" = "id",
            }],
            "value_type" = "string",
          }, {
            "root" = "entity.target",
            "variant" = "session",
            "descend" = [{
                "field" = "relationships.depends_on",
              }, {
                "field" = "entity",
              }, {
                "field" = "id",
            }],
            "value_type" = "string",
        }],
      },
      "within" = {
        "kind" = "source_ancestor_reference_fields",
        "field" = "session_ref",
        "depth" = cfg.depth,
        "target_fields" = ["relationships.owns.entity.id", "relationships.administers.entity.id", "relationships.depends_on.entity.id"],
      },
    },
    "%{cfg.prefix}_credential" = {
      "source" = {
        "root" = cfg.root,
        "descend" = cfg.path @ [{
            "field" = "session",
          }, {
            "field" = "credential_ref",
        }],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "credential",
      },
    },
  },
  "relationship_references" = fun cfg => c.fields (std.record.map (fun binding relationship => {
        "%{cfg.prefix}_%{binding}_identity" = ({
            "source" = {
              "root" = cfg.root,
              "descend" = cfg.path @ [{field = "session", variant = binding}, {field = "identity_ref"}],
            },
            "target" = relationship.target,
        }) & relationship.owner_guard,
        "%{cfg.prefix}_%{binding}_uid_ref" = {
          "source" = {
            "root" = cfg.root,
            "descend" = cfg.path @ [{field = "session", variant = binding}, {field = "uid_ref"}],
          },
          "target" = relationship.target,
          "within" = {
            "kind" = "source_entry_reference",
            "field" = "identity_ref",
            "depth" = cfg.depth,
          },
        },
        "%{cfg.prefix}_%{binding}_uuid_ref" = {
          "source" = {
            "root" = cfg.root,
            "descend" = cfg.path @ [{field = "session", variant = binding}, {field = "uuid_ref"}],
          },
          "target" = relationship.target & {predicates = {lexical = "uuid"}},
          "within" = {
            "kind" = "source_entry_reference",
            "field" = "identity_ref",
            "depth" = cfg.depth,
          },
        },
        "%{cfg.prefix}_%{binding}_uid_alt_ref" = {
          "source" = {
            "root" = cfg.root,
            "descend" = cfg.path @ [{field = "session", variant = binding}, {field = "uid_alt_ref"}],
          },
          "target" = relationship.target,
          "within" = {
            "kind" = "source_entry_reference",
            "field" = "identity_ref",
            "depth" = cfg.depth,
          },
        },
    }) cfg.relationships),
}
