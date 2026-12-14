let ecspect_shared_0 = {"field"="ecspect.context.role","required"=false,"untagged"={},"cases"={"sensor"={},"classification_policy"={},"file_entity"={},"signature_developer"={},"certificate_identity"={},"group_permissions"={},"credential"={},"ai_model"={},"session"={},"ai_agent"={},"network_interface"={},"peripheral"={},"resource"={},"databucket"={},"database"={},"data_table"={},"iam_role"={},"scim_resource"={},"sso_resource"={},"security_control_scan"={},"application"={},"script"={},"observable_advisory"={},"observable_endpoint"={},"token"={},"logical_group"={},"logical_group_snapshot"={}}} in
let ecspect_shared_1 = {"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={},"cases"={"subgroup"={},"api_group"={},"subject_group"={},"policy_group"={},"process_group"={},"process_user_group"={},"resource_group"={},"proxy_pool"={},"updated_group_snapshot"={}}},"presence"={"untagged"=true,"cases"=["subject_group"],"max_occurrences"=1},"required"=true} in
let ecspect_shared_2 = {"ecspect.context.role"={"cardinality"="scalar"}} in
let ecspect_shared_3 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_4 = {"logical_group"={"max"=0},"logical_group_snapshot"={"max"=0}} in
let ecspect_shared_5 = {"logical_group_snapshot"={"max"=0}} in
let ecspect_shared_6 = ["logical_subject_ref","snapshot_subject","logical_snapshot_ref"] in
# subject selection; class-local source facts and source-owned constraints.
# Source subject selection wraps the unchanged user-identity selector.
let user_identity = import "users/identity-selector.ncl" in
let local = {
  "fields" = {
    "event.ecspect.group_change.subject" = {
      "cardinality" = "scalar",
    },
    "event.ecspect.group_change.logical_group_ref" = {
      "cardinality" = "scalar",
    },
  },
  "variant" = {
    "field" = "event.ecspect.group_change.subject",
    "required" = false,
    "untagged" = {
      "fields" = {
        "group" = ecspect_shared_1,
        "entity.target" = {
          "cardinality" = "scalar_or_array",
          "variant_counts" = ecspect_shared_4,
          "fields" = ecspect_shared_2,
          "variant" = ecspect_shared_0,
        },
        "event.ecspect.group_subgroup" = {
          "cardinality" = "scalar",
          "fields" = {
            "subject_ref" = ecspect_shared_3,
          },
          "forbidden" = ["logical_subject_ref"],
        },
        "event.ecspect.group_update" = {
          "cardinality" = "scalar",
          "fields" = {
            "subject_ref" = ecspect_shared_3,
          },
          "forbidden" = ecspect_shared_6,
        },
        "user.ecspect.identity.layout" = {
          "cardinality" = "scalar",
        },
      },
      "forbidden" = ["event.ecspect.group_change.logical_group_ref"],
    },
    "cases" = {
      "administrative_group" = {
        "fields" = {
          "group" = ecspect_shared_1,
          "entity.target" = {
            "cardinality" = "scalar_or_array",
            "variant_counts" = ecspect_shared_4,
            "fields" = ecspect_shared_2,
            "variant" = ecspect_shared_0,
          },
          "event.ecspect.group_subgroup" = {
            "cardinality" = "scalar",
            "fields" = {
              "subject_ref" = ecspect_shared_3,
            },
            "forbidden" = ["logical_subject_ref"],
          },
          "event.ecspect.group_update" = {
            "cardinality" = "scalar",
            "fields" = {
              "subject_ref" = ecspect_shared_3,
            },
            "forbidden" = ecspect_shared_6,
          },
          "user.ecspect.identity.layout" = {
            "cardinality" = "scalar",
          },
        },
        "forbidden" = ["event.ecspect.group_change.logical_group_ref"],
      },
      "logical_group" = {
        "fields" = {
          "event.ecspect.group_change.logical_group_ref" = ecspect_shared_3,
          "entity.target" = {
            "cardinality" = "scalar_or_array",
            "required" = true,
            "variant_counts" = {
              "logical_group" = {
                "min" = 1,
                "max" = 1,
              },
              "logical_group_snapshot" = {
                "max" = 1,
              },
            },
            "fields" = ecspect_shared_2,
            "presence" = {
              "cases" = ["logical_group"],
              "max_occurrences" = 1,
            },
            "variant" = ecspect_shared_0,
          },
          "group" = {
            "cardinality" = "scalar_or_array",
            "fields" = ecspect_shared_2,
            "variant" = {
              "field" = "ecspect.context.role",
              "required" = false,
              "untagged" = {},
              "cases" = {
                "subgroup" = {},
                "api_group" = {},
                "subject_group" = {},
                "policy_group" = {},
                "process_group" = {},
                "process_user_group" = {},
                "resource_group" = {},
                "proxy_pool" = {},
                "updated_group_snapshot" = {},
              },
            },
            "presence" = {
              "untagged" = true,
              "cases" = ["subject_group"],
              "max_occurrences" = 0,
            },
          },
          "event.ecspect.group_subgroup" = {
            "cardinality" = "scalar",
            "fields" = {
              "logical_subject_ref" = ecspect_shared_3,
            },
            "forbidden" = ["subject_ref"],
          },
          "event.ecspect.group_update" = {
            "cardinality" = "scalar",
            "fields" = {
              "logical_subject_ref" = ecspect_shared_3,
            },
            "forbidden" = [
              "subject_ref",
              "current_uid_ref",
              "current_alternate_uid_ref",
              "current_numeric_uid_ref",
              "current_name_ref",
              "current_domain_ref",
              "current_privileges_ref",
            ],
          },
          "event.ecspect.group_update.snapshot_subject" = {
            "cardinality" = "scalar",
          },
        },
        "variant" = {
          "field" = "event.ecspect.group_update.snapshot_subject",
          "required" = false,
          "untagged" = {
            "fields" = {
              "user.ecspect.identity.layout" = {
                "cardinality" = "scalar",
              },
              "entity.target" = {
                "cardinality" = "scalar_or_array",
                "variant_counts" = ecspect_shared_5,
                "fields" = ecspect_shared_2,
                "variant" = ecspect_shared_0,
              },
            },
          },
          "cases" = {
            "administrative_group" = {
              "fields" = {
                "user.ecspect.identity.layout" = {
                  "cardinality" = "scalar",
                },
                "entity.target" = {
                  "cardinality" = "scalar_or_array",
                  "variant_counts" = ecspect_shared_5,
                  "fields" = ecspect_shared_2,
                  "variant" = ecspect_shared_0,
                },
              },
            },
            "logical_group" = {
              "fields" = {
                "user.ecspect.identity.layout" = {
                  "cardinality" = "scalar",
                },
                "event.ecspect.group_update.logical_snapshot_ref" = ecspect_shared_3,
              },
            },
          },
        },
      },
    },
  },
  "if_present" = {
    "event.ecspect.group_change.logical_group_ref" = {
      "fields" = {
        "event.ecspect.group_change.subject" = {
          "required" = true,
          "cardinality" = "scalar",
          "allowed_values" = ["logical_group"],
        },
      },
    },
  },
  "record_references" = {
    "group_change_logical_group_subject" = {
      "source" = "event.ecspect.group_change.logical_group_ref",
      "target" = {
        "root" = "entity.target",
        "variant" = "logical_group",
      },
    },
  },
} in
local & {variant = {
  untagged = {variant = user_identity},
  cases = {
    "administrative_group" = {variant = user_identity},
    "logical_group" = {variant = {
      untagged = {variant = user_identity},
      cases = {
        "administrative_group" = {variant = user_identity},
        "logical_group" = {variant = user_identity},
      },
    }},
  },
}}
