let ecspect_shared_0 = {"field"="ecspect.identity.layout","required"=false,"untagged"={"fields"={"id"={"cardinality"="scalar"}}},"cases"={"producer"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string"]}}},"alternate"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string"]},"name"={"required"=true,"cardinality"="scalar"}}},"producer_alternate"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string"]}}},"producer_numeric"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal"]}}},"producer_alternate_numeric"={"fields"={"id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","string","long_decimal"]}}}}} in
let ecspect_shared_1 = {"kind"="source_ancestor_reference","depth"=1,"field"="permission_owner_ref","target_field"="entity.attributes.permissions"} in
let ecspect_shared_2 = {"id"={},"name"={"cardinality"="scalar"},"domain"={"cardinality"="scalar"},"ecspect.context.role"={"cardinality"="scalar"},"ecspect.identity.layout"={"cardinality"="scalar"},"ecspect.group.privilege_layout"={"cardinality"="scalar","allowed_values"=["empty","native_user","native_target_user","native_effective_user","native_service","native_origin_service","native_target_service"]}} in
let ecspect_shared_3 = {"fields"={"permission_owner_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array","required"=true}},"forbidden"=["primary_subject_ref","type_ref"]} in
let ecspect_shared_4 = {"cardinality"="scalar","allowed_values"=["empty","native_user","native_target_user","native_effective_user","native_service","native_origin_service","native_target_service"]} in
let ecspect_shared_5 = [{"field"="entity.attributes.permissions"}] in
let ecspect_shared_6 = {"cases"=["api_group","process_group","requested_device_group","requested_user_group"]} in
let ecspect_shared_7 = [{"field"="ecspect.group","variant"="native_effective_user"},{"field"="permission_owner_ref"}] in
let ecspect_shared_8 = [{"field"="ecspect.group","variant"="native_origin_service"},{"field"="permission_owner_ref"}] in
let ecspect_shared_9 = [{"field"="ecspect.group","variant"="native_target_service"},{"field"="permission_owner_ref"}] in
let ecspect_shared_10 = [{"field"="ecspect.group","variant"="native_target_user"},{"field"="permission_owner_ref"}] in
let ecspect_shared_11 = [{"field"="ecspect.group","variant"="native_effective_user"},{"field"="privilege_refs"}] in
let ecspect_shared_12 = [{"field"="ecspect.group","variant"="native_origin_service"},{"field"="privilege_refs"}] in
let ecspect_shared_13 = [{"field"="ecspect.group","variant"="native_target_service"},{"field"="privilege_refs"}] in
let ecspect_shared_14 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_15 = [{"field"="ecspect.group","variant"="native_service"},{"field"="permission_owner_ref"}] in
let ecspect_shared_16 = [{"field"="ecspect.group","variant"="native_target_user"},{"field"="privilege_refs"}] in
let ecspect_shared_17 = [{"field"="ecspect.group","variant"="native_user"},{"field"="permission_owner_ref"}] in
let ecspect_shared_18 = [{"field"="ecspect.group","variant"="native_service"},{"field"="privilege_refs"}] in
let ecspect_shared_19 = [{"field"="ecspect.group","variant"="native_user"},{"field"="privilege_refs"}] in
let ecspect_shared_20 = {"cardinality"="scalar"} in
let ecspect_shared_21 = ["ecspect.group.primary_subject_ref","ecspect.group.type_ref","ecspect.group.intended_user_ref"] in
let ecspect_shared_22 = {"root"="service.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_23 = {"root"="user.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_24 = {"field"="ecspect.group","variant"="native_target_group"} in
let ecspect_shared_25 = {"cardinality"="scalar","allowed_values"=["subject_group"]} in
let ecspect_shared_26 = [["privilege_refs"],["type_ref"]] in
let ecspect_shared_27 = {"forbidden"=["privilege_refs","permission_owner_ref"]} in
let ecspect_shared_28 = {"cardinality"="array"} in
let c = import "../../../library/composition.ncl" in
let local = # Existing group contexts plus actual administrative groups associated with an intended membership.
{
  "dependent_any_of" = {
    "ecspect.target.group" = [
      ["group"],
    ],
  },
  "fields" = {
    "group" = {
      "cardinality" = "scalar_or_array",
      "forbidden" = ["ecspect.group.privileges"],
      "fields" = {
        "ecspect.context.role" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.group" = {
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
              "allowed_values" = ["empty", "references", "native_user", "native_target_user", "native_effective_user", "native_service", "native_origin_service", "native_target_service", "native_target_group"],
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
            "privilege_refs" = {
              "cardinality" = "array",
            },
          },
          "variant" = {
            "field" = "privilege_layout",
            "required" = false,
            "untagged" = ecspect_shared_27,
            "cases" = {
              "empty" = ecspect_shared_27,
              "references" = {
                "forbidden" = ["permission_owner_ref"],
                "dependent_any_of" = {
                  "privilege_refs" = [
                    ["primary_subject_ref"],
                  ],
                },
                "fields" = {
                  "privilege_refs" = ecspect_shared_28,
                  "primary_subject_ref" = ecspect_shared_20,
                },
              },
              "native_user" = ecspect_shared_3,
              "native_target_user" = ecspect_shared_3,
              "native_effective_user" = ecspect_shared_3,
              "native_service" = ecspect_shared_3,
              "native_origin_service" = ecspect_shared_3,
              "native_target_service" = ecspect_shared_3,
              "native_target_group" = {
                "fields" = {
                  "permission_owner_ref" = ecspect_shared_14,
                  "privilege_refs" = ecspect_shared_28,
                  "type_ref" = ecspect_shared_20,
                },
                "any_of" = ecspect_shared_26,
                "forbidden" = ["primary_subject_ref"],
              },
            },
          },
          "dependent_any_of" = {
            "type_ref" = [
              ["primary_subject_ref"],
              ["permission_owner_ref"],
            ],
            "primary_subject_ref" = ecspect_shared_26,
          },
          "not_together" = [
            ["type", "type_ref"],
          ],
          "forbidden" = [],
        },
        "name" = {
        },
        "id" = {
        },
        "ecspect.group.intended_user_ref" = {
          "cardinality" = "scalar",
        },
      },
      "variant" = {
        "field" = "ecspect.context.role",
        "required" = false,
        "untagged" = {
          "fields" = {
            "id" = {
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "domain" = {
              "cardinality" = "scalar",
            },
            "ecspect.context.role" = ecspect_shared_25,
            "ecspect.identity.layout" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "variant" = ecspect_shared_0,
          "forbidden" = ["ecspect.group.privilege_layout", "ecspect.group.privilege_refs", "ecspect.group.primary_subject_ref", "ecspect.group.type_ref", "ecspect.group.permission_owner_ref", "ecspect.group.intended_user_ref"],
        },
        "cases" = {
          "api_group" = {
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "fields" = {
              "domain" = {
                "cardinality" = "scalar",
              },
              "id" = {
              },
              "name" = {
                "cardinality" = "scalar",
              },
              "ecspect.identity.layout" = {
                "cardinality" = "scalar",
              },
              "ecspect.group.privilege_layout" = ecspect_shared_4,
            },
            "variant" = ecspect_shared_0,
            "forbidden" = ecspect_shared_21,
          },
          "subject_group" = {
            "fields" = {
              "id" = {
              },
              "name" = {
                "cardinality" = "scalar",
              },
              "domain" = {
                "cardinality" = "scalar",
              },
              "ecspect.context.role" = ecspect_shared_25,
              "ecspect.identity.layout" = {
                "cardinality" = "scalar",
              },
              "ecspect.group.privilege_layout" = {
                "cardinality" = "scalar",
                "allowed_values" = ["empty", "references", "native_target_group"],
              },
            },
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.intended_user_ref"],
          },
          "policy_group" = {
            "fields" = ecspect_shared_2,
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "variant" = ecspect_shared_0,
            "forbidden" = ecspect_shared_21,
          },
          "process_group" = {
            "fields" = ecspect_shared_2,
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "variant" = ecspect_shared_0,
            "forbidden" = ecspect_shared_21,
          },
          "process_user_group" = {
            "fields" = {
              "id" = {
              },
              "name" = {
                "cardinality" = "scalar",
              },
              "domain" = {
                "cardinality" = "scalar",
              },
              "ecspect.context.role" = {
                "cardinality" = "scalar",
              },
              "ecspect.identity.layout" = {
                "cardinality" = "scalar",
              },
              "ecspect.group.privilege_layout" = {
                "cardinality" = "scalar",
                "allowed_values" = ["empty"],
              },
            },
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.privilege_refs", "ecspect.group.primary_subject_ref", "ecspect.group.type_ref", "ecspect.group.permission_owner_ref", "ecspect.group.intended_user_ref"],
          },
          "resource_group" = {
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "fields" = ecspect_shared_2,
            "variant" = ecspect_shared_0,
            "forbidden" = ecspect_shared_21,
          },
          "proxy_pool" = {
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "fields" = ecspect_shared_2,
            "variant" = ecspect_shared_0,
            "forbidden" = ecspect_shared_21,
          },
          "requested_device_group" = {
            "fields" = ecspect_shared_2,
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "variant" = ecspect_shared_0,
            "forbidden" = ecspect_shared_21,
          },
          "requested_user_group" = {
            "any_of" = [
              ["id"],
              ["name"],
            ],
            "fields" = {
              "id" = {
              },
              "name" = {
                "cardinality" = "scalar",
              },
              "domain" = {
                "cardinality" = "scalar",
              },
              "ecspect.context.role" = {
                "cardinality" = "scalar",
              },
              "ecspect.identity.layout" = {
                "cardinality" = "scalar",
              },
              "ecspect.group.privilege_layout" = ecspect_shared_4,
              "ecspect.group.intended_user_ref" = ecspect_shared_14,
            },
            "variant" = ecspect_shared_0,
            "forbidden" = ["ecspect.group.primary_subject_ref", "ecspect.group.type_ref"],
          },
        },
      },
      "presence" = {
        "untagged" = true,
        "cases" = ["subject_group"],
        "max_occurrences" = 1,
      },
    },
    "ecspect.target.group" = {
      "fields" = {
        "description" = {
          "cardinality" = "scalar",
        },
      },
    },
  },
  "record_references" = {
    "group_primary_subject" = {
      "source" = {
        "root" = "group",
        "variant" = {
          "cases" = ["subject_group"],
        },
        "descend" = [
          {
            "field" = "ecspect.group",
          },
          {
            "field" = "primary_subject_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "variant" = {
          "cases" = ["subject_group"],
        },
      },
    },
    "group_type_value" = {
      "source" = {
        "root" = "group",
        "variant" = {
          "cases" = ["subject_group"],
        },
        "descend" = [
          {
            "field" = "ecspect.group",
            "variant" = {
              "untagged" = true,
              "cases" = ["empty", "references"],
            },
          },
          {
            "field" = "type_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.sub_type",
        "value_type" = "string",
      },
    },
    "group_privilege_value" = {
      "source" = {
        "root" = "group",
        "variant" = {
          "cases" = ["subject_group"],
        },
        "descend" = [
          {
            "field" = "ecspect.group",
            "variant" = "references",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = {
        "root" = "entity.attributes.permissions",
        "value_type" = "string",
      },
    },
    "group_api_group_native_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_17,
      },
      "target" = {
        "root" = "user",
      },
    },
    "group_api_group_native_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_19,
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_1,
    },
    "group_api_group_native_target_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_10,
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "group_api_group_native_target_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_16,
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_api_group_native_effective_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_7,
      },
      "target" = {
        "root" = "user.effective",
      },
    },
    "group_api_group_native_effective_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_11,
      },
      "target" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_api_group_native_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_15,
      },
      "target" = {
        "root" = "service",
      },
    },
    "group_api_group_native_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_18,
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_1,
    },
    "group_api_group_native_origin_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_8,
      },
      "target" = {
        "root" = "service.origin",
      },
    },
    "group_api_group_native_origin_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_12,
      },
      "target" = {
        "root" = "service.origin",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_api_group_native_target_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_9,
      },
      "target" = {
        "root" = "service.target",
      },
    },
    "group_api_group_native_target_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = ecspect_shared_6,
        "descend" = ecspect_shared_13,
      },
      "target" = {
        "root" = "service.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_policy_group_native_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_17,
      },
      "target" = {
        "root" = "user",
      },
    },
    "group_policy_group_native_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_19,
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_1,
    },
    "group_policy_group_native_target_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_10,
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "group_policy_group_native_target_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_16,
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_policy_group_native_effective_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_7,
      },
      "target" = {
        "root" = "user.effective",
      },
    },
    "group_policy_group_native_effective_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_11,
      },
      "target" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_policy_group_native_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_15,
      },
      "target" = {
        "root" = "service",
      },
    },
    "group_policy_group_native_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_18,
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_1,
    },
    "group_policy_group_native_origin_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_8,
      },
      "target" = {
        "root" = "service.origin",
      },
    },
    "group_policy_group_native_origin_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_12,
      },
      "target" = {
        "root" = "service.origin",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_policy_group_native_target_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_9,
      },
      "target" = {
        "root" = "service.target",
      },
    },
    "group_policy_group_native_target_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "policy_group",
        "descend" = ecspect_shared_13,
      },
      "target" = {
        "root" = "service.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_resource_group_native_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_17,
      },
      "target" = {
        "root" = "user",
      },
    },
    "group_resource_group_native_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_19,
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_1,
    },
    "group_resource_group_native_target_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_10,
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "group_resource_group_native_target_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_16,
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_resource_group_native_effective_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_7,
      },
      "target" = {
        "root" = "user.effective",
      },
    },
    "group_resource_group_native_effective_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_11,
      },
      "target" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_resource_group_native_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_15,
      },
      "target" = {
        "root" = "service",
      },
    },
    "group_resource_group_native_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_18,
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_1,
    },
    "group_resource_group_native_origin_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_8,
      },
      "target" = {
        "root" = "service.origin",
      },
    },
    "group_resource_group_native_origin_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_12,
      },
      "target" = {
        "root" = "service.origin",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_resource_group_native_target_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_9,
      },
      "target" = {
        "root" = "service.target",
      },
    },
    "group_resource_group_native_target_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "resource_group",
        "descend" = ecspect_shared_13,
      },
      "target" = {
        "root" = "service.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_proxy_pool_native_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_17,
      },
      "target" = {
        "root" = "user",
      },
    },
    "group_proxy_pool_native_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_19,
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_1,
    },
    "group_proxy_pool_native_target_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_10,
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "group_proxy_pool_native_target_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_16,
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_proxy_pool_native_effective_user_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_7,
      },
      "target" = {
        "root" = "user.effective",
      },
    },
    "group_proxy_pool_native_effective_user_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_11,
      },
      "target" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_proxy_pool_native_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_15,
      },
      "target" = {
        "root" = "service",
      },
    },
    "group_proxy_pool_native_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_18,
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_1,
    },
    "group_proxy_pool_native_origin_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_8,
      },
      "target" = {
        "root" = "service.origin",
      },
    },
    "group_proxy_pool_native_origin_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_12,
      },
      "target" = {
        "root" = "service.origin",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_proxy_pool_native_target_service_owner" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_9,
      },
      "target" = {
        "root" = "service.target",
      },
    },
    "group_proxy_pool_native_target_service_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = "proxy_pool",
        "descend" = ecspect_shared_13,
      },
      "target" = {
        "root" = "service.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_1,
    },
    "group_native_target_group_owner" = {
      "source" = {
        "root" = "group",
        "variant" = {
          "cases" = ["subject_group"],
        },
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "permission_owner_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "cases" = ["admin_group"],
        },
      },
    },
    "group_native_target_group_privileges" = {
      "source" = {
        "root" = "group",
        "variant" = {
          "cases" = ["subject_group"],
        },
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "cases" = ["admin_group"],
        },
        "descend" = [
          {
            "field" = "attributes.permissions",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "permission_owner_ref",
        "target_field" = "attributes.permissions",
      },
    },
    "group_native_target_group_subtype" = {
      "source" = {
        "root" = "group",
        "variant" = {
          "cases" = ["subject_group"],
        },
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "type_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "cases" = ["admin_group"],
        },
        "descend" = [
          {
            "field" = "sub_type",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "permission_owner_ref",
        "target_field" = "sub_type",
      },
    },
    "prospective_requested_group_user" = {
      "source" = {
        "root" = "group",
        "variant" = "requested_user_group",
        "descend" = [
          {
            "field" = "ecspect.group.intended_user_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = {
          "cases" = ["requested_device_owner_profile", "intended_updated_user", "requested_manager", "mixed_directory_manager"],
        },
        "descend" = [
          {
            "field" = "user",
            "variant" = "prospective_profile",
          },
        ],
      },
    },
  },
}
 in
let rec clone = fun value =>
  if std.is_string value && value == "requested_device_group" then "managed_entity_group"
  else if std.is_record value then std.record.map (fun _ item => clone item) value
  else if std.is_array value then std.array.map clone value else value
in
local & {
  fields.group.variant.cases.managed_entity_group = clone local.fields.group.variant.cases.requested_device_group,
  record_references | force = c.fields {
    old = std.record.map (fun name rule =>
      if std.record.has_field "variant" rule.source && std.is_record rule.source.variant && std.record.has_field "cases" rule.source.variant && std.array.elem "requested_device_group" rule.source.variant.cases
      then rule & {source.variant.cases | force = rule.source.variant.cases @ ["managed_entity_group"]}
      else rule) local.record_references,
    direct = c.fields (std.record.map (fun name rule =>
      if std.record.has_field "variant" rule.source && rule.source.variant == "requested_device_group"
      then {"managed_entity_%{name}" = clone rule} else {}) local.record_references),
  },
}
