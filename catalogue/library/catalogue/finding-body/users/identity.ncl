let ecspect_shared_0 = {"cardinality"="scalar_or_array","fields"={"id"={"cardinality"="native"},"name"={"cardinality"="native"},"domain"={"cardinality"="native"},"email"={"cardinality"="native"},"full_name"={"cardinality"="native"},"roles"={"cardinality"="native"},"group"={"cardinality"="scalar_or_array","fields"={"id"={"cardinality"="native"},"name"={"cardinality"="native"},"domain"={"cardinality"="native"}},"any_of"=[["id"],["name"]]}}} in
let ecspect_shared_1 = {"cardinality"="array","fields"={"user_ref"={"cardinality"="scalar","required"=true},"group_ref"={"cardinality"="scalar","required"=true},"permission_refs"={"cardinality"="array","required"=true}}} in
let ecspect_shared_2 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]} in
let ecspect_shared_3 = {"required"=true,"cardinality"="array","keyword_tuple"=["string"]} in
let ecspect_shared_4 = {"root"="entity.target","variant"="credential"} in
let ecspect_shared_5 = {"cardinality"="native","minimum"=0,"maximum"=100} in
let ecspect_shared_6 = [{"field"="ecspect.activity"},{"field"="programmatic_credential_refs"}] in
let ecspect_shared_7 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_8 = [{"field"="ecspect.credential.programmatic_refs"}] in
let ecspect_shared_9 = {"allowed_values"=["info","low","medium","high","critical"]} in
let ecspect_shared_10 = [{"field"="ecspect.account.cloud_account_ref"}] in
let ecspect_shared_11 = [{"field"="ecspect.account.cloud_project_ref"}] in
let ecspect_shared_12 = [{"field"="ecspect.account.organization_ref"}] in
let ecspect_shared_13 = [{"field"="entity.attributes.permissions"}] in
let ecspect_shared_14 = {"allowed_values"=["user","admin","system","service"]} in
let ecspect_shared_15 = [{"field"="ecspect.credential.uid_ref"}] in
let ecspect_shared_16 = [{"field"="group"}] in
let ecspect_shared_17 = {"root"="organization","variant"="associated_account"} in
let complete_process_native = import "../../../process-source-complete.ncl" in
# users / identity: complete local source facts and their owned rules.
{
  "fields" = {
    "user.ecspect.activity" = {
      "cardinality" = "scalar",
      "fields" = {
        "first_seen_time_millis" = {
          "cardinality" = "scalar",
        },
        "first_seen_time_dt" = ecspect_shared_7,
        "last_authentication_time_millis" = {
          "cardinality" = "scalar",
        },
        "last_authentication_time_dt" = ecspect_shared_7,
        "password_last_used_time_millis" = {
          "cardinality" = "scalar",
        },
        "password_last_used_time_dt" = ecspect_shared_7,
        "programmatic_credential_refs" = {
          "cardinality" = "array",
        },
      },
    },
    "user.entity.lifecycle.last_activity" = {
      "date_pair" = true,
    },
    "user.ecspect.identity.mfa_device_assigned" = {
      "cardinality" = "scalar",
    },
    "user.entity.sub_type" = {},
    "user.ecspect.identity.type_layout" = {
      "cardinality" = "scalar",
    },
    "user.ecspect.identity.unmapped_type_code" = {
      "cardinality" = "scalar",
      "allowed_values" = [0, 99],
    },
    "user.risk.static_level" = {},
    "user.ecspect.identity.risk_layout" = {
      "cardinality" = "scalar",
    },
    "user.ecspect.identity.unmapped_risk_code" = {
      "cardinality" = "scalar",
      "allowed_values" = [99],
    },
    "user.id" = {},
    "user.name" = {},
    "user.entity.attributes.permissions" = {
      "cardinality" = "array",
    },
    "user.domain" = {},
    "user.email" = {},
    "user.full_name" = {},
    "user.entity.display_name" = {},
    "user.group" = {
      "fields" = {
        "id" = {},
        "name" = {
          "cardinality" = "scalar",
        },
        "domain" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.group.description" = {
          "cardinality" = "scalar",
        },
        "ecspect.group.type" = {
          "cardinality" = "scalar",
        },
      },
      "any_of" = [
        ["id"],
        ["name"],
      ],
      "cardinality" = "array",
      "variant" = {
        "field" = "ecspect.identity.layout",
        "required" = false,
        "untagged" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
          },
        },
        "cases" = {
          "producer" = {
            "fields" = {
              "id" = ecspect_shared_3,
            },
          },
          "alternate" = {
            "fields" = {
              "id" = ecspect_shared_3,
              "name" = {
                "required" = true,
                "cardinality" = "scalar",
              },
            },
          },
          "producer_alternate" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "string"],
              },
            },
          },
          "producer_numeric" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "long_decimal"],
              },
            },
          },
          "producer_alternate_numeric" = {
            "fields" = {
              "id" = {
                "required" = true,
                "cardinality" = "array",
                "keyword_tuple" = ["string", "string", "long_decimal"],
              },
            },
          },
        },
      },
    },
    "ecspect.target.effective_user_group_permission_link" = ecspect_shared_1,
    "ecspect.target.user_group_permission_link" = ecspect_shared_1,
    "ecspect.target.target_user_group_permission_link" = ecspect_shared_1,
    "user.changes" = {
      "cardinality" = "scalar_or_array",
      "fields" = {
        "id" = {
          "cardinality" = "native",
        },
        "name" = {
          "cardinality" = "native",
        },
        "domain" = {
          "cardinality" = "native",
        },
        "email" = {
          "cardinality" = "native",
        },
        "full_name" = {
          "cardinality" = "native",
        },
        "roles" = {
          "cardinality" = "native",
        },
        "entity.attributes.mfa_enabled" = {
          "cardinality" = "native",
        },
        "entity.attributes.permissions" = {
          "cardinality" = "array",
        },
        "entity.display_name" = {
          "cardinality" = "native",
        },
        "entity.lifecycle.last_activity" = {
          "cardinality" = "native",
        },
        "entity.sub_type" = {
          "cardinality" = "native",
        },
        "risk.static_level" = {
          "cardinality" = "native",
        },
        "risk.static_score" = {
          "cardinality" = "native",
        },
        "group" = {
          "cardinality" = "scalar_or_array",
          "fields" = {
            "id" = {
              "cardinality" = "native",
            },
            "name" = {
              "cardinality" = "native",
            },
            "domain" = {
              "cardinality" = "native",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
        },
        "risk.calculated_score" = {
          "cardinality" = "native",
        },
        "risk.static_score_norm" = ecspect_shared_5,
        "risk.calculated_score_norm" = ecspect_shared_5,
      },
    },
    "client.user" = ecspect_shared_0,
    "server.user" = ecspect_shared_0,
    "user.roles" = {},
    "user.target" = complete_process_native.native_user_view,
    "user.effective" = complete_process_native.native_user_view,
    "user.entity.relationships.supervises.user" = {
      "cardinality" = "scalar_or_array",
      "fields" = {
        "id" = {},
        "name" = {},
        "domain" = {},
        "email" = {},
      },
    },
    "user.risk.static_score" = {
      "cardinality" = "native",
    },
    "user.risk.calculated_score" = {
      "cardinality" = "native",
    },
    "user.risk.static_score_norm" = ecspect_shared_5,
    "user.risk.calculated_score_norm" = ecspect_shared_5,
  },
  "record_links" = {
    "ecspect.target.effective_user_group_permission_link" = {
      "user_ref" = {
        "root" = "user.effective",
      },
      "group_ref" = {
        "root" = "user.effective",
        "unique" = true,
        "within" = "user_ref",
        "descend" = ecspect_shared_16,
      },
      "permission_refs" = {
        "root" = "user.effective",
        "value_type" = "string",
        "within" = "user_ref",
        "descend" = ecspect_shared_13,
      },
    },
    "ecspect.target.user_group_permission_link" = {
      "user_ref" = {
        "root" = "user",
      },
      "group_ref" = {
        "root" = "user.group",
        "unique" = true,
        "within" = "user_ref",
      },
      "permission_refs" = {
        "root" = "user.entity.attributes.permissions",
        "value_type" = "string",
        "within" = "user_ref",
      },
    },
    "ecspect.target.target_user_group_permission_link" = {
      "user_ref" = {
        "root" = "user.target",
      },
      "group_ref" = {
        "root" = "user.target",
        "unique" = true,
        "within" = "user_ref",
        "descend" = ecspect_shared_16,
      },
      "permission_refs" = {
        "root" = "user.target",
        "value_type" = "string",
        "within" = "user_ref",
        "descend" = ecspect_shared_13,
      },
    },
  },
  "value_variants" = {
    "user-ecspect-identity-type-layout" = {
      "field" = "user.ecspect.identity.type_layout",
      "required" = false,
      "untagged" = {
        "fields" = {
          "user.entity.sub_type" = {},
        },
      },
      "cases" = {
        "kind" = {
          "fields" = {
            "user.entity.sub_type" = {
              "required" = true,
              "cardinality" = "array",
              "keyword_tuple" = [
                ecspect_shared_14,
              ],
            },
          },
          "forbidden" = ["user.ecspect.identity.unmapped_type_code"],
        },
        "label" = {
          "fields" = {
            "user.entity.sub_type" = ecspect_shared_3,
          },
        },
        "kind_label" = {
          "fields" = {
            "user.entity.sub_type" = {
              "required" = true,
              "cardinality" = "array",
              "keyword_tuple" = [
                ecspect_shared_14,
                "string",
              ],
            },
          },
          "forbidden" = ["user.ecspect.identity.unmapped_type_code"],
        },
      },
    },
    "user-ecspect-identity-risk-layout" = {
      "field" = "user.ecspect.identity.risk_layout",
      "required" = false,
      "untagged" = {
        "fields" = {
          "user.risk.static_level" = {},
        },
      },
      "cases" = {
        "level" = {
          "fields" = {
            "user.risk.static_level" = {
              "required" = true,
              "cardinality" = "array",
              "keyword_tuple" = [
                ecspect_shared_9,
              ],
            },
          },
          "forbidden" = ["user.ecspect.identity.unmapped_risk_code"],
        },
        "label" = {
          "fields" = {
            "user.risk.static_level" = ecspect_shared_3,
          },
        },
        "level_label" = {
          "fields" = {
            "user.risk.static_level" = {
              "required" = true,
              "cardinality" = "array",
              "keyword_tuple" = [
                ecspect_shared_9,
                "string",
              ],
            },
          },
          "forbidden" = ["user.ecspect.identity.unmapped_risk_code"],
        },
      },
    },
  },
  "record_references" = {
    "user_activity_programmatic_credential_refs" = {
      "source" = {
        "root" = "user.ecspect.activity",
        "descend" = [
          {
            "field" = "programmatic_credential_refs",
          },
        ],
      },
      "target" = ecspect_shared_4,
    },
    "user_target_activity_programmatic_credential_refs" = {
      "source" = {
        "root" = "user.target",
        "descend" = ecspect_shared_6,
      },
      "target" = ecspect_shared_4,
    },
    "user_effective_activity_programmatic_credential_refs" = {
      "source" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_6,
      },
      "target" = ecspect_shared_4,
    },
    "user_target_associated_organization" = {
      "source" = {
        "root" = "user.target",
        "descend" = ecspect_shared_12,
      },
      "target" = ecspect_shared_17,
    },
    "user_target_associated_cloud_account" = {
      "source" = {
        "root" = "user.target",
        "descend" = ecspect_shared_10,
      },
      "target" = ecspect_shared_2,
      "requires" = ["ecspect.account.identity_layout"],
    },
    "user_target_associated_cloud_project" = {
      "source" = {
        "root" = "user.target",
        "descend" = ecspect_shared_11,
      },
      "target" = ecspect_shared_2,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "user_target_credential_uid_ref" = {
      "source" = {
        "root" = "user.target",
        "descend" = ecspect_shared_15,
      },
      "target" = ecspect_shared_4,
    },
    "user_target_credential_programmatic_refs" = {
      "source" = {
        "root" = "user.target",
        "descend" = ecspect_shared_8,
      },
      "target" = ecspect_shared_4,
    },
    "user_effective_associated_organization" = {
      "source" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_12,
      },
      "target" = ecspect_shared_17,
    },
    "user_effective_associated_cloud_account" = {
      "source" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_10,
      },
      "target" = ecspect_shared_2,
      "requires" = ["ecspect.account.identity_layout"],
    },
    "user_effective_associated_cloud_project" = {
      "source" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_11,
      },
      "target" = ecspect_shared_2,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "user_effective_credential_uid_ref" = {
      "source" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_15,
      },
      "target" = ecspect_shared_4,
    },
    "user_effective_credential_programmatic_refs" = {
      "source" = {
        "root" = "user.effective",
        "descend" = ecspect_shared_8,
      },
      "target" = ecspect_shared_4,
    },
  },
}
