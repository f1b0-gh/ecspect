let ecspect_shared_0 = {"kind"="source_ancestor_reference","depth"=1,"field"="permission_owner_ref","target_field"="entity.attributes.permissions"} in
let ecspect_shared_1 = {"fields"={"permission_owner_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array","required"=true}},"forbidden"=["primary_subject_ref","type_ref","privileges"]} in
let ecspect_shared_2 = {"cases"=["api_group","process_group","assignee_group"]} in
let ecspect_shared_3 = [{"field"="entity.attributes.permissions"}] in
let ecspect_shared_4 = [{"field"="ecspect.group","variant"="native_effective_user"},{"field"="permission_owner_ref"}] in
let ecspect_shared_5 = [{"field"="ecspect.group","variant"="native_origin_service"},{"field"="permission_owner_ref"}] in
let ecspect_shared_6 = [{"field"="ecspect.group","variant"="native_target_service"},{"field"="permission_owner_ref"}] in
let ecspect_shared_7 = [{"field"="ecspect.group","variant"="native_target_user"},{"field"="permission_owner_ref"}] in
let ecspect_shared_8 = [{"field"="ecspect.group","variant"="native_effective_user"},{"field"="privilege_refs"}] in
let ecspect_shared_9 = [{"field"="ecspect.group","variant"="native_origin_service"},{"field"="privilege_refs"}] in
let ecspect_shared_10 = [{"field"="ecspect.group","variant"="native_target_service"},{"field"="privilege_refs"}] in
let ecspect_shared_11 = [{"field"="ecspect.group","variant"="native_service"},{"field"="permission_owner_ref"}] in
let ecspect_shared_12 = [{"field"="ecspect.group","variant"="native_target_user"},{"field"="privilege_refs"}] in
let ecspect_shared_13 = [{"field"="ecspect.group","variant"="native_user"},{"field"="permission_owner_ref"}] in
let ecspect_shared_14 = [{"field"="ecspect.group","variant"="native_service"},{"field"="privilege_refs"}] in
let ecspect_shared_15 = [{"field"="ecspect.group","variant"="native_user"},{"field"="privilege_refs"}] in
let ecspect_shared_16 = {"root"="service.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_17 = {"root"="user.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_18 = {"forbidden"=["privilege_refs","permission_owner_ref","privileges"]} in
# Complete accepted native group metadata body.
{
  "metadata_body" = {
    "cardinality" = "scalar",
    "fields" = {
      "description" = {
        "cardinality" = "scalar",
      },
      "type" = {
        "cardinality" = "scalar",
      },
      "privilege_layout" = {
        "cardinality" = "scalar",
        "allowed_values" = ["empty", "reported", "references", "native_user", "native_target_user", "native_effective_user", "native_service", "native_origin_service", "native_target_service"],
      },
      "primary_subject_ref" = {
        "cardinality" = "scalar",
      },
      "type_ref" = {
        "cardinality" = "scalar",
      },
      "permission_owner_ref" = {
        "cardinality" = "scalar",
      },
      "privileges" = {
        "cardinality" = "array",
      },
      "privilege_refs" = {
        "cardinality" = "array",
      },
    },
    "variant" = {
      "field" = "privilege_layout",
      "required" = false,
      "untagged" = ecspect_shared_18,
      "cases" = {
        "empty" = ecspect_shared_18,
        "reported" = {
          "fields" = {"privileges" = {"cardinality" = "array", "required" = true}},
          "forbidden" = ["privilege_refs", "permission_owner_ref", "primary_subject_ref", "type_ref", "intended_user_ref"],
        },
        "references" = {
          "forbidden" = ["permission_owner_ref", "privileges"],
          "dependent_any_of" = {
            "privilege_refs" = [["primary_subject_ref"]],
          },
          "fields" = {
            "privilege_refs" = {
              "cardinality" = "array",
            },
            "primary_subject_ref" = {
              "cardinality" = "scalar",
            },
          },
        },
        "native_user" = ecspect_shared_1,
        "native_target_user" = ecspect_shared_1,
        "native_effective_user" = ecspect_shared_1,
        "native_service" = ecspect_shared_1,
        "native_origin_service" = ecspect_shared_1,
        "native_target_service" = ecspect_shared_1,
      },
    },
    "dependent_any_of" = {
      "type_ref" = [["primary_subject_ref"]],
      "primary_subject_ref" = [["privilege_refs"], ["type_ref"]],
    },
    "not_together" = [["type", "type_ref"]],
    "forbidden" = ["intended_user_ref"],
  },
  "body" = {
    any_of = [["uid_ref"], ["name_ref"]],
    "cardinality" = "scalar",
    "fields" = {
      "description" = {
        "cardinality" = "scalar",
      },
      "type_label" = {
        "cardinality" = "scalar",
      },
      "privilege_refs" = {
        "cardinality" = "array",
        "max_items" = 0,
      },
      "group_ref" = {
        "cardinality" = "scalar",
      },
      "uid_ref" = {
        "cardinality" = "scalar",
      },
      "alternate_uid_ref" = {
        "cardinality" = "scalar",
      },
      "numeric_uid_ref" = {
        "cardinality" = "scalar",
      },
      "name_ref" = {
        "cardinality" = "scalar",
      },
      "domain_ref" = {
        "cardinality" = "scalar",
      },
    },
    "dependent_any_of" = {
      "numeric_uid_ref" = [["uid_ref"]],
    },
  },
  "membership_body" = {
    any_of = [["uid_ref"], ["name_ref"]],
    "cardinality" = "scalar",
    "fields" = {
      "description" = {
        "cardinality" = "scalar",
      },
      "type_label" = {
        "cardinality" = "scalar",
      },
      "privilege_refs" = {
        "cardinality" = "array",
      },
      "group_ref" = {
        "cardinality" = "scalar",
      },
      "uid_ref" = {
        "cardinality" = "scalar",
      },
      "alternate_uid_ref" = {
        "cardinality" = "scalar",
      },
      "numeric_uid_ref" = {
        "cardinality" = "scalar",
      },
      "name_ref" = {
        "cardinality" = "scalar",
      },
      "domain_ref" = {
        "cardinality" = "scalar",
      },
    },
    "dependent_any_of" = {
      "numeric_uid_ref" = [["uid_ref"]],
    },
  },
  identity_selection = fun cfg source_leaf case_table => {
    source = {root = cfg.root, descend = cfg.path @ [{field = source_leaf}]},
    target = cfg.native_target "id",
    within = {kind = "source_ancestor_selection", depth = cfg.depth, field = "group_ref", cases = case_table},
  },
  identity_case = fun layouts tuple_index => {selectors = {"ecspect.identity.layout" = layouts}, target_field = "id", index = tuple_index},
  untagged_identity = {selectors = {"ecspect.identity.layout" = {absent = true}}, target_field = "id", selection = "untagged_field"},
  "value_references" = fun cfg => {
    "%{cfg.prefix}_uid_slot" = identity_selection cfg "uid_ref" [untagged_identity, identity_case ["producer", "producer_alternate", "producer_numeric", "producer_alternate_numeric"] 0],
    "%{cfg.prefix}_alternate_uid_slot" = identity_selection cfg "alternate_uid_ref" [untagged_identity, identity_case ["alternate"] 0, identity_case ["producer_alternate", "producer_alternate_numeric"] 1],
    "%{cfg.prefix}_numeric_uid_slot" = identity_selection cfg "numeric_uid_ref" [identity_case ["producer_numeric"] 1, identity_case ["producer_alternate_numeric"] 2],

    "%{cfg.prefix}_domain_ref" = {
      source = {root = cfg.root, descend = cfg.path @ [{field = "domain_ref"}]},
      target = cfg.native_target "domain",
      within = {kind = "source_ancestor_reference", field = "group_ref", depth = cfg.depth, target_field = "domain"},
    },
  "%{cfg.prefix}_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{field = "uid_ref"}],
    },
    "target" = cfg.native_target "id",
    "within" = {
      "kind" = "source_ancestor_reference",
      "field" = "group_ref",
      "depth" = cfg.depth,
      "target_field" = "id",
    },
  },
  "%{cfg.prefix}_alternate_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{field = "alternate_uid_ref"}],
    },
    "target" = cfg.native_target "id",
    "within" = {
      "kind" = "source_ancestor_reference",
      "field" = "group_ref",
      "depth" = cfg.depth,
      "target_field" = "id",
    },
  },
  "%{cfg.prefix}_numeric_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{field = "numeric_uid_ref"}],
    },
    "target" = (cfg.native_target "id") & {predicates = {lexical = "long_decimal"}},
    "within" = {
      "kind" = "source_ancestor_reference",
      "field" = "group_ref",
      "depth" = cfg.depth,
      "target_field" = "id",
    },
  },
  "%{cfg.prefix}_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{field = "name_ref"}],
    },
    "target" = cfg.native_target "name",
    "within" = {
      "kind" = "source_ancestor_reference",
      "field" = "group_ref",
      "depth" = cfg.depth,
      "target_field" = "name",
    },
  },
},
  "source_references" = value_references {root = "event.ecspect.process_source_observation", path = [{field = "group"}], depth = 1, prefix = "finding_process_occurrence_group", native_target = fun leaf => {root = "group", variant = "process_group", descend = [{field = leaf}], value_type = "string"}} & {finding_process_occurrence_group_owner = {source = {root = "event.ecspect.process_source_observation", descend = [{field = "group"}, {field = "group_ref"}]}, target = {root = "group", variant = "process_group"}}},
  native_references = {
  "group_api_group_native_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_13
    },
    "target" = {
      "root" = "user"
    }
  },
  "group_api_group_native_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_15
    },
    "target" = ecspect_shared_17,
    "within" = ecspect_shared_0
  },
  "group_api_group_native_target_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_7
    },
    "target" = {
      "root" = "user.target"
    }
  },
  "group_api_group_native_target_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_12
    },
    "target" = {
      "root" = "user.target",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_api_group_native_effective_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_4
    },
    "target" = {
      "root" = "user.effective"
    }
  },
  "group_api_group_native_effective_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_8
    },
    "target" = {
      "root" = "user.effective",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_api_group_native_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_11
    },
    "target" = {
      "root" = "service"
    }
  },
  "group_api_group_native_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_14
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0
  },
  "group_api_group_native_origin_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_5
    },
    "target" = {
      "root" = "service.origin"
    }
  },
  "group_api_group_native_origin_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_9
    },
    "target" = {
      "root" = "service.origin",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  },
  "group_api_group_native_target_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_6
    },
    "target" = {
      "root" = "service.target"
    }
  },
  "group_api_group_native_target_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = ecspect_shared_2,
      "descend" = ecspect_shared_10
    },
    "target" = {
      "root" = "service.target",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  },
  "group_policy_group_native_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_13
    },
    "target" = {
      "root" = "user"
    }
  },
  "group_policy_group_native_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_15
    },
    "target" = ecspect_shared_17,
    "within" = ecspect_shared_0
  },
  "group_policy_group_native_target_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_7
    },
    "target" = {
      "root" = "user.target"
    }
  },
  "group_policy_group_native_target_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_12
    },
    "target" = {
      "root" = "user.target",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_policy_group_native_effective_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_4
    },
    "target" = {
      "root" = "user.effective"
    }
  },
  "group_policy_group_native_effective_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_8
    },
    "target" = {
      "root" = "user.effective",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_policy_group_native_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_11
    },
    "target" = {
      "root" = "service"
    }
  },
  "group_policy_group_native_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_14
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0
  },
  "group_policy_group_native_origin_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_5
    },
    "target" = {
      "root" = "service.origin"
    }
  },
  "group_policy_group_native_origin_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_9
    },
    "target" = {
      "root" = "service.origin",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  },
  "group_policy_group_native_target_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_6
    },
    "target" = {
      "root" = "service.target"
    }
  },
  "group_policy_group_native_target_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "policy_group",
      "descend" = ecspect_shared_10
    },
    "target" = {
      "root" = "service.target",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  },
  "group_resource_group_native_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_13
    },
    "target" = {
      "root" = "user"
    }
  },
  "group_resource_group_native_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_15
    },
    "target" = ecspect_shared_17,
    "within" = ecspect_shared_0
  },
  "group_resource_group_native_target_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_7
    },
    "target" = {
      "root" = "user.target"
    }
  },
  "group_resource_group_native_target_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_12
    },
    "target" = {
      "root" = "user.target",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_resource_group_native_effective_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_4
    },
    "target" = {
      "root" = "user.effective"
    }
  },
  "group_resource_group_native_effective_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_8
    },
    "target" = {
      "root" = "user.effective",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_resource_group_native_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_11
    },
    "target" = {
      "root" = "service"
    }
  },
  "group_resource_group_native_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_14
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0
  },
  "group_resource_group_native_origin_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_5
    },
    "target" = {
      "root" = "service.origin"
    }
  },
  "group_resource_group_native_origin_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_9
    },
    "target" = {
      "root" = "service.origin",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  },
  "group_resource_group_native_target_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_6
    },
    "target" = {
      "root" = "service.target"
    }
  },
  "group_resource_group_native_target_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "resource_group",
      "descend" = ecspect_shared_10
    },
    "target" = {
      "root" = "service.target",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  },
  "group_proxy_pool_native_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_13
    },
    "target" = {
      "root" = "user"
    }
  },
  "group_proxy_pool_native_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_15
    },
    "target" = ecspect_shared_17,
    "within" = ecspect_shared_0
  },
  "group_proxy_pool_native_target_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_7
    },
    "target" = {
      "root" = "user.target"
    }
  },
  "group_proxy_pool_native_target_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_12
    },
    "target" = {
      "root" = "user.target",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_proxy_pool_native_effective_user_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_4
    },
    "target" = {
      "root" = "user.effective"
    }
  },
  "group_proxy_pool_native_effective_user_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_8
    },
    "target" = {
      "root" = "user.effective",
      "value_type" = "string",
      "descend" = ecspect_shared_3
    },
    "within" = ecspect_shared_0
  },
  "group_proxy_pool_native_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_11
    },
    "target" = {
      "root" = "service"
    }
  },
  "group_proxy_pool_native_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_14
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0
  },
  "group_proxy_pool_native_origin_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_5
    },
    "target" = {
      "root" = "service.origin"
    }
  },
  "group_proxy_pool_native_origin_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_9
    },
    "target" = {
      "root" = "service.origin",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  },
  "group_proxy_pool_native_target_service_owner" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_6
    },
    "target" = {
      "root" = "service.target"
    }
  },
  "group_proxy_pool_native_target_service_privileges" = {
    "source" = {
      "root" = "group",
      "variant" = "proxy_pool",
      "descend" = ecspect_shared_10
    },
    "target" = {
      "root" = "service.target",
      "descend" = ecspect_shared_3,
      "value_type" = "string"
    },
    "within" = ecspect_shared_0
  }
},
}