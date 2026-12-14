let ecspect_shared_0 = {"kind"="source_ancestor_reference","field"="session_ref","depth"=1,"target_field"="id"} in
let ecspect_shared_1 = {"kind"="source_ancestor_reference","field"="session_ref","depth"=2,"target_field"="id"} in
let ecspect_shared_2 = ["relationships.owns.entity.id","relationships.administers.entity.id","relationships.depends_on.entity.id"] in
# Complete accepted session body and explicit routed rules.
{
  "body" = {
    "cardinality" = "scalar",
    "fields" = {
      "created_at" = {
        "date_pair" = true,
      },
      "expires_at" = {
        "date_pair" = true,
      },
      "expiration_reason" = {
        "cardinality" = "scalar",
      },
      "mfa_used" = {
        "cardinality" = "scalar",
      },
      "is_remote" = {
        "cardinality" = "scalar",
      },
      "is_vpn" = {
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
      "binding" = {
        "cardinality" = "scalar",
      },
      "session_ref" = {
        "cardinality" = "scalar",
      },
      "credential_ref" = {
        "cardinality" = "scalar",
      },
    },
    "not_together" = [["credential_uid_ref", "credential_ref"]],
    "variant" = {
      "field" = "binding",
      "required" = false,
      "untagged" = {
        "forbidden" = ["session_ref", "uid_ref", "uid_alt_ref", "uuid_ref", "credential_uid_ref"],
      },
      "cases" = {
        "target_session" = {
          "fields" = {
            "session_ref" = {
              "cardinality" = "scalar",
              "required" = true,
            },
          },
        },
      },
    },
  },
  "references" = fun cfg => {
  "%{cfg.prefix}_target_session_owner" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "target_session",
}, {
  "field" = "session_ref",
}],
    },
    "target" = {
      "root" = "entity.target",
      "variant" = "session",
    },
  },
  "%{cfg.prefix}_target_session_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "target_session",
}, {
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
    "within" = if cfg.parent then ecspect_shared_1 else ecspect_shared_0,
  },
  "%{cfg.prefix}_target_session_uid_alt_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "target_session",
}, {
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
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference_fields",
  "field" = "session_ref",
  "depth" = 2,
  "target_fields" = ["id", "reference"],
} else {
  "kind" = "source_ancestor_reference_fields",
  "field" = "session_ref",
  "depth" = 1,
  "target_fields" = ["id", "reference"],
},
  },
  "%{cfg.prefix}_target_session_uuid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "target_session",
}, {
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
    "within" = if cfg.parent then ecspect_shared_1 else ecspect_shared_0,
  },
  "%{cfg.prefix}_target_session_credential_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "target_session",
}, {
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
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference_fields",
  "field" = "session_ref",
  "depth" = 2,
  "target_fields" = ecspect_shared_2,
} else {
  "kind" = "source_ancestor_reference_fields",
  "field" = "session_ref",
  "depth" = 1,
  "target_fields" = ecspect_shared_2,
},
  },
  "%{cfg.prefix}_session_target_credential" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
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
}
