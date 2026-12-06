let ecspect_shared_0 = {"cardinality"="scalar","fields"={"uid"={"cardinality"="scalar"},"numeric_uid"={"cardinality"="scalar","lexical"="long_decimal"},"name"={"cardinality"="scalar"},"reference_url_ref"={"cardinality"="scalar"}},"dependent_any_of"={"numeric_uid"=[["uid"]]},"any_of"=[["uid"],["name"]],"forbidden"=["reference_url"]} in
let ecspect_shared_1 = {"root"="url","variant"={"untagged"=true,"cases"=["observed_original_url"]},"descend"=[{"field"="original"}],"value_type"="string"} in
let ecspect_shared_2 = {"kind"="source_reference","field"="owner_ref"} in
let ecspect_shared_3 = {"cardinality"="scalar"} in
let ecspect_shared_4 = [{"field"="owner_ref"}] in
let ecspect_shared_5 = [{"field"="value_ref"}] in
let ecspect_shared_6 = [{"field"="entity.attributes.permissions"}] in
let ecspect_shared_7 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_8 = {"cardinality"="scalar","lexical"="long_decimal"} in
let ecspect_shared_9 = {"field"="binding","cases"={"user"={},"target_user"={},"effective_user"={},"changed_user"={},"host"={},"target_host"={},"service"={},"origin_service"={},"target_service"={},"cloud"={},"origin_cloud"={},"target_cloud"={},"orchestrator"={},"target_entity"={}}} in
let ecspect_shared_10 = {"cardinality"="scalar","lexical"="integer_decimal"} in
let ecspect_shared_11 = [["uid"],["name"]] in
let ecspect_shared_12 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string"} in
let ecspect_shared_13 = {"field"="accessors","variant"="observed_identifiers"} in
let ecspect_shared_14 = {"numeric_uid"=[["uid"]]} in
let ecspect_shared_15 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]} in
let ecspect_shared_16 = {"forbidden"=["user_observation_ref","alternate_uid_ref","numeric_uid_ref","full_name_ref","email_ref"]} in
let ecspect_shared_17 = {"root"="entity.target","descend"=[{"field"="attributes.permissions"}],"value_type"="string"} in
let ecspect_shared_18 = [{"field"="user"}] in
let ecspect_shared_19 = {"field"="accessors","variant"="effective_user"} in
let ecspect_shared_20 = {"field"="accessors","variant"="target_user"} in
let ecspect_shared_21 = {"field"="accessors","variant"="user"} in
let ecspect_shared_22 = {"root"="orchestrator.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_23 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_24 = {"root"="service.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_25 = {"root"="host.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_26 = {"root"="user.entity.attributes.permissions","value_type"="string"} in
let ecspect_shared_27 = {"root"="event.ecspect.analyzed_permissions"} in
let ecspect_shared_28 = [{"field"="name"}] in
let ecspect_shared_29 = [{"field"="id"}] in
let ecspect_shared_30 = {"root"="entity.target","variant"="credential"} in
let ecspect_shared_31 = ["analyzed_privileges_count","analyzed_privileges_count_decimal"] in
let role_cases = import "../../../owned-user-identity-selection.ncl" in
let c = import "../../../composition.ncl" in
# findings / permissions: complete local source facts and their owned rules.
let body = {
  "fields" = {
    "user.ecspect.identity.layout" = {"cardinality" = "scalar"},
    "event.ecspect.permission_analysis" = {
      "cardinality" = "array",
      "fields" = {
        "analyzed_privileges_count" = {
          "cardinality" = "scalar",
        },
        "analyzed_privileges_count_decimal" = ecspect_shared_10,
        "total_potential_attacks_count" = {
          "cardinality" = "scalar",
        },
        "total_potential_attacks_count_decimal" = ecspect_shared_10,
        "unused_privileges_count" = {
          "cardinality" = "scalar",
        },
        "unused_privileges_count_decimal" = ecspect_shared_10,
        "unused_services_count" = {
          "cardinality" = "scalar",
        },
        "unused_services_count_decimal" = ecspect_shared_10,
        "condition" = {
          "cardinality" = "array",
          "fields" = {
            "key" = ecspect_shared_7,
            "value" = {
              "cardinality" = "scalar",
            },
            "values" = {
              "cardinality" = "array",
            },
          },
          "any_of" = [
            ["value"],
            ["values"],
          ],
        },
        "service_analysis" = {
          "cardinality" = "array",
          "fields" = {
            "namespace" = ecspect_shared_7,
            "all_privileges_unused" = {
              "cardinality" = "scalar",
            },
            "analyzed_privileges_count" = {
              "cardinality" = "scalar",
            },
            "analyzed_privileges_count_decimal" = ecspect_shared_10,
            "execute_count" = {
              "cardinality" = "scalar",
            },
            "execute_count_decimal" = ecspect_shared_10,
            "read_count" = {
              "cardinality" = "scalar",
            },
            "read_count_decimal" = ecspect_shared_10,
            "unused_privileges_count" = {
              "cardinality" = "scalar",
            },
            "unused_privileges_count_decimal" = ecspect_shared_10,
            "write_count" = {
              "cardinality" = "scalar",
            },
            "write_count_decimal" = ecspect_shared_10,
            "last_used_time_millis" = {
              "cardinality" = "scalar",
            },
            "last_used_time_dt" = ecspect_shared_23,
            "attack_capabilities" = {
              "cardinality" = "array",
              "fields" = {
                "attack" = {
                  "cardinality" = "scalar",
                  "required" = true,
                  "fields" = {
                    "framework_version" = ecspect_shared_3,
                    "tactic" = ecspect_shared_0,
                    "tactics" = {
                      "cardinality" = "array",
                      "fields" = {
                        "uid" = ecspect_shared_3,
                        "numeric_uid" = ecspect_shared_8,
                        "name" = ecspect_shared_3,
                        "reference_url_ref" = ecspect_shared_3,
                      },
                      "dependent_any_of" = ecspect_shared_14,
                      "any_of" = ecspect_shared_11,
                      "forbidden" = ["reference_url"],
                    },
                    "technique" = ecspect_shared_0,
                    "subtechnique" = ecspect_shared_0,
                    "mitigation" = {
                      "cardinality" = "scalar",
                      "fields" = {
                        "uid" = ecspect_shared_3,
                        "numeric_uid" = ecspect_shared_8,
                        "name" = ecspect_shared_3,
                        "countermeasures" = {
                          "cardinality" = "array",
                          "fields" = {
                            "framework_version" = ecspect_shared_3,
                            "tactic" = ecspect_shared_0,
                            "technique" = ecspect_shared_0,
                          },
                          "any_of" = [
                            ["tactic"],
                            ["technique"],
                          ],
                        },
                        "reference_url_ref" = ecspect_shared_3,
                      },
                      "dependent_any_of" = ecspect_shared_14,
                      "any_of" = ecspect_shared_11,
                      "forbidden" = ["reference_url"],
                    },
                  },
                  "any_of" = [
                    ["tactic"],
                    ["technique"],
                    ["subtechnique"],
                  ],
                },
                "privilege_refs" = {
                  "cardinality" = "array",
                  "required" = true,
                },
              },
            },
          },
          "not_together" = [
            ecspect_shared_31,
            ["execute_count", "execute_count_decimal"],
            ["read_count", "read_count_decimal"],
            ["unused_privileges_count", "unused_privileges_count_decimal"],
            ["write_count", "write_count_decimal"],
          ],
        },
        "grant_refs" = {
          "cardinality" = "array",
        },
      },
      "not_together" = [
        ecspect_shared_31,
        ["total_potential_attacks_count", "total_potential_attacks_count_decimal"],
        ["unused_privileges_count", "unused_privileges_count_decimal"],
        ["unused_services_count", "unused_services_count_decimal"],
      ],
    },
    "event.ecspect.access_analysis" = {
      "cardinality" = "scalar",
      "fields" = {
        "access_level" = {
          "cardinality" = "scalar",
        },
        "access_type" = {
          "cardinality" = "scalar",
        },
        "condition" = {
          "cardinality" = "array",
          "fields" = {
            "key" = ecspect_shared_7,
            "value" = {
              "cardinality" = "scalar",
            },
            "values" = {
              "cardinality" = "array",
            },
          },
          "any_of" = [
            ["value"],
            ["values"],
          ],
        },
        "accessors" = {
          "cardinality" = "array",
          "fields" = {
            "user_observation_ref" = {"cardinality" = "scalar"},
            "binding" = {
              "cardinality" = "scalar",
            },
            "user_ref" = {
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
            "full_name_ref" = {
              "cardinality" = "scalar",
            },
            "email_ref" = {
              "cardinality" = "scalar",
            },
            "mfa_device_assigned" = {
              "cardinality" = "scalar",
            },
            "phone_number" = {
              "cardinality" = "scalar",
            },
            "forward_address" = {
              "cardinality" = "scalar",
              "lexical" = "ocsf_email",
            },
            "account" = {
              "cardinality" = "scalar",
              "fields" = {
                "identity_layout" = {
                  "cardinality" = "scalar",
                },
              },
              "variant" = {
                "field" = "identity_layout",
                "required" = true,
                "cases" = {
                  "associated_organization" = {
                    "fields" = {
                      "organization_ref" = ecspect_shared_7,
                    },
                    "forbidden" = ["cloud_account_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_account" = {
                    "fields" = {
                      "cloud_account_ref" = ecspect_shared_7,
                    },
                    "forbidden" = ["organization_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_project" = {
                    "fields" = {
                      "cloud_project_ref" = ecspect_shared_7,
                    },
                    "forbidden" = ["organization_ref", "cloud_account_ref"],
                  },
                },
              },
            },
            "groups" = {
              "cardinality" = "array",
              "fields" = {
                "group_ref" = ecspect_shared_7,
                "privilege_refs" = {
                  "cardinality" = "array",
                },
              },
            },
            "credential_uid_ref" = {
              "cardinality" = "scalar",
            },
            "programmatic_credential_refs" = {
              "cardinality" = "array",
            },
          },
          "variant" = {
            "field" = "binding",
            "required" = true,
            "cases" = {
              "source_observation" = {
                "fields" = {"user_observation_ref" = {"cardinality" = "scalar", "required" = true}},
                "forbidden" = ["user_ref", "uid_ref", "alternate_uid_ref", "numeric_uid_ref", "name_ref", "full_name_ref", "email_ref", "mfa_device_assigned", "phone_number", "forward_address", "account", "groups", "credential_uid_ref", "programmatic_credential_refs"],
              },
              "user" = ecspect_shared_16,
              "target_user" = ecspect_shared_16,
              "effective_user" = ecspect_shared_16,
              "observed_identifiers" = {
                "forbidden" = ["user_observation_ref", "user_ref"],
              },
            },
          },
          "dependent_values" = [
            {
              "field" = "binding",
              "equals" = "user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "target_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "effective_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
          ],
          "any_of" = [
            ["user_observation_ref"],
            ["uid_ref"],
            ["name_ref"],
            ["account"],
          ],
          "dependent_any_of" = {
            "numeric_uid_ref" = [
              ["uid_ref"],
            ],
          },
        },
      },
    },
    "event.ecspect.permission_policy_link" = {
      "cardinality" = "array",
      "fields" = {
        "permission_ref" = ecspect_shared_7,
        "policy_ref" = ecspect_shared_7,
      },
    },
    "event.ecspect.access_restriction" = {
      "cardinality" = "array",
      "fields" = {
        "analysis_ref" = ecspect_shared_7,
        "policy_ref" = ecspect_shared_7,
        "status" = {
          "cardinality" = "scalar",
        },
        "status_label" = {
          "cardinality" = "scalar",
        },
        "unmapped_status_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
      },
      "not_together" = [
        ["status", "unmapped_status_code"],
      ],
    },
    "event.ecspect.iam_policy_group_link" = {
      "cardinality" = "array",
      "fields" = {
        "policy_ref" = ecspect_shared_7,
        "group_ref" = ecspect_shared_7,
      },
    },
    "event.ecspect.access_analysis.grants" = {
      "cardinality" = "array",
      "fields" = {
        "binding" = ecspect_shared_7,
        "owner_ref" = ecspect_shared_7,
        "value_ref" = ecspect_shared_7,
      },
      "variant" = ecspect_shared_9,
    },
    "event.ecspect.analyzed_permissions" = {
      "cardinality" = "array",
      "fields" = {
        "binding" = ecspect_shared_7,
        "owner_ref" = ecspect_shared_7,
        "value_ref" = ecspect_shared_7,
        "operation_type" = {
          "cardinality" = "scalar",
        },
        "unmapped_type_code" = {
          "cardinality" = "scalar",
        },
        "type_label" = {
          "cardinality" = "scalar",
        },
        "is_unused" = {
          "cardinality" = "scalar",
        },
        "last_used_time_millis" = {
          "cardinality" = "scalar",
        },
        "last_used_time_dt" = ecspect_shared_23,
      },
      "variant" = ecspect_shared_9,
      "not_together" = [
        ["operation_type", "unmapped_type_code"],
      ],
    },
  },
  "record_links" = {
    "event.ecspect.permission_policy_link" = {
      "permission_ref" = {
        "root" = "event.ecspect.permission_analysis",
        "unique" = true,
      },
      "policy_ref" = {
        "root" = "entity.target",
        "variant" = "iam_permission_policy",
        "unique" = true,
      },
    },
    "event.ecspect.access_restriction" = {
      "analysis_ref" = {
        "root" = "event.ecspect.access_analysis",
      },
      "policy_ref" = {
        "root" = "entity.target",
        "variant" = "iam_restriction_policy",
        "unique" = true,
      },
    },
    "event.ecspect.iam_policy_group_link" = {
      "policy_ref" = {
        "root" = "entity.target",
        "variant" = {
          "cases" = ["iam_permission_policy", "iam_restriction_policy"],
        },
        "unique" = true,
      },
      "group_ref" = {
        "root" = "group",
        "variant" = "policy_group",
        "unique" = true,
      },
    },
  },
  "record_references" = {
    "iam_accessor_source_user" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [{"field" = "accessors", "variant" = "source_observation"}, {"field" = "user_observation_ref"}],
      },
      "target" = {"root" = "event.ecspect.user_source_observation", "variant" = "iam_accessor"},
      "within" = {"kind" = "target_ancestor_reference", "depth" = 1, "field" = "parent_ref"},
    },
    "accessor_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_21,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.id",
        "value_type" = "string",
      },
    },
    "accessor_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_21,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.name",
        "value_type" = "string",
      },
    },
    "accessor_target_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_20,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "value_type" = "string",
        "descend" = ecspect_shared_29,
      },
    },
    "accessor_target_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_20,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "value_type" = "string",
        "descend" = ecspect_shared_28,
      },
    },
    "accessor_effective_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_19,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = ecspect_shared_29,
      },
    },
    "accessor_effective_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_19,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = ecspect_shared_28,
      },
    },
    "accessor_credential_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          {
            "field" = "accessors",
          },
          {
            "field" = "credential_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
    },
    "accessor_programmatic_credential_refs" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          {
            "field" = "accessors",
          },
          {
            "field" = "programmatic_credential_refs",
          },
        ],
      },
      "target" = ecspect_shared_30,
    },
    "accessor_membership_groups" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          {
            "field" = "accessors",
          },
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "variant" = "accessor_membership",
      },
    },
    "accessor_membership_privileges" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          {
            "field" = "accessors",
          },
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_27,
      "requires" = ["binding", "owner_ref", "value_ref"],
    },
    "accessor_associated_organization" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          {
            "field" = "accessors",
          },
          {
            "field" = "account",
            "variant" = "associated_organization",
          },
          {
            "field" = "organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
      },
    },
    "accessor_associated_cloud_account" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          {
            "field" = "accessors",
          },
          {
            "field" = "account",
            "variant" = "associated_cloud_account",
          },
          {
            "field" = "cloud_account_ref",
          },
        ],
      },
      "target" = ecspect_shared_15,
      "requires" = ["ecspect.account.identity_layout"],
    },
    "accessor_associated_cloud_project" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          {
            "field" = "accessors",
          },
          {
            "field" = "account",
            "variant" = "associated_cloud_project",
          },
          {
            "field" = "cloud_project_ref",
          },
        ],
      },
      "target" = ecspect_shared_15,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "access_grant_user_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user",
      },
    },
    "access_grant_user_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "user",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_26,
      "within" = ecspect_shared_2,
    },
    "access_grant_target_user_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "access_grant_target_user_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_user",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "user.target",
        "value_type" = "string",
        "descend" = ecspect_shared_6,
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_effective_user_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "effective_user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user.effective",
      },
    },
    "access_grant_effective_user_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "effective_user",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = ecspect_shared_6,
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_changed_user_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "changed_user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user.changes",
      },
    },
    "access_grant_changed_user_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "changed_user",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_host_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "host",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "host",
      },
    },
    "access_grant_host_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "host",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_25,
      "within" = ecspect_shared_2,
    },
    "access_grant_target_host_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_host",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "host.target",
      },
    },
    "access_grant_target_host_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_host",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "host.target",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_service_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "service",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "service",
      },
    },
    "access_grant_service_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "service",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_2,
    },
    "access_grant_origin_service_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "origin_service",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "service.origin",
      },
    },
    "access_grant_origin_service_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "origin_service",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "service.origin",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_target_service_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_service",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "service.target",
      },
    },
    "access_grant_target_service_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_service",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "service.target",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_cloud_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "cloud",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "cloud",
      },
    },
    "access_grant_cloud_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "cloud",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_origin_cloud_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "origin_cloud",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "cloud.origin",
      },
    },
    "access_grant_origin_cloud_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "origin_cloud",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "cloud.origin",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_target_cloud_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_cloud",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "cloud.target",
      },
    },
    "access_grant_target_cloud_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_cloud",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "cloud.target",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "access_grant_orchestrator_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "orchestrator",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "orchestrator",
      },
    },
    "access_grant_orchestrator_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "orchestrator",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_2,
    },
    "access_grant_target_entity_owner" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_entity",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "entity.target",
      },
    },
    "access_grant_target_entity_values" = {
      "source" = {
        "root" = "event.ecspect.access_analysis.grants",
        "variant" = "target_entity",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_2,
    },
    "accessor_user" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_21,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "user",
      },
    },
    "accessor_target_user" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_20,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "accessor_effective_user" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_19,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.effective",
      },
    },
    "accessor_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
    },
    "accessor_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
    },
    "accessor_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_18,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
    },
    "accessor_name_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
    },
    "accessor_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
    },
    "accessor_email_ref" = {
      "source" = {
        "root" = "event.ecspect.access_analysis",
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_18,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
    },
    "analyzed_permission_user_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user",
      },
    },
    "analyzed_permission_user_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "user",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_26,
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_target_user_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "analyzed_permission_target_user_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_user",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "user.target",
        "value_type" = "string",
        "descend" = ecspect_shared_6,
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_effective_user_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "effective_user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user.effective",
      },
    },
    "analyzed_permission_effective_user_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "effective_user",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = ecspect_shared_6,
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_changed_user_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "changed_user",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "user.changes",
      },
    },
    "analyzed_permission_changed_user_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "changed_user",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_host_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "host",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "host",
      },
    },
    "analyzed_permission_host_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "host",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_25,
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_target_host_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_host",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "host.target",
      },
    },
    "analyzed_permission_target_host_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_host",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "host.target",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_service_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "service",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "service",
      },
    },
    "analyzed_permission_service_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "service",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_origin_service_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "origin_service",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "service.origin",
      },
    },
    "analyzed_permission_origin_service_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "origin_service",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "service.origin",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_target_service_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_service",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "service.target",
      },
    },
    "analyzed_permission_target_service_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_service",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "service.target",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_cloud_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "cloud",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "cloud",
      },
    },
    "analyzed_permission_cloud_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "cloud",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_origin_cloud_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "origin_cloud",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "cloud.origin",
      },
    },
    "analyzed_permission_origin_cloud_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "origin_cloud",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "cloud.origin",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_target_cloud_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_cloud",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "cloud.target",
      },
    },
    "analyzed_permission_target_cloud_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_cloud",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "cloud.target",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_orchestrator_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "orchestrator",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "orchestrator",
      },
    },
    "analyzed_permission_orchestrator_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "orchestrator",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_2,
    },
    "analyzed_permission_target_entity_owner" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_entity",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "entity.target",
      },
    },
    "analyzed_permission_target_entity_values" = {
      "source" = {
        "root" = "event.ecspect.analyzed_permissions",
        "variant" = "target_entity",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_2,
    },
    "permission_analysis_grants" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "grant_refs",
          },
        ],
      },
      "target" = ecspect_shared_27,
      "requires" = ["binding", "owner_ref", "value_ref"],
    },
    "permission_capability_privileges" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_27,
      "requires" = ["binding", "owner_ref", "value_ref"],
    },
    "native_source_url_867b3146490bafcb" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "attack",
          },
          {
            "field" = "tactic",
          },
          {
            "field" = "reference_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
    },
    "native_source_url_6f490609fab88ac6" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "attack",
          },
          {
            "field" = "tactics",
          },
          {
            "field" = "reference_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
    },
    "native_source_url_24df98d6f5348c7e" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "attack",
          },
          {
            "field" = "technique",
          },
          {
            "field" = "reference_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
    },
    "native_source_url_053a8344308c0dde" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "attack",
          },
          {
            "field" = "subtechnique",
          },
          {
            "field" = "reference_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
    },
    "native_source_url_cc08a279cf428a5b" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "attack",
          },
          {
            "field" = "mitigation",
          },
          {
            "field" = "reference_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
    },
    "native_source_url_f9419679e56d1ade" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "attack",
          },
          {
            "field" = "mitigation",
          },
          {
            "field" = "countermeasures",
          },
          {
            "field" = "tactic",
          },
          {
            "field" = "reference_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
    },
    "native_source_url_bfd65d4d3669bf01" = {
      "source" = {
        "root" = "event.ecspect.permission_analysis",
        "descend" = [
          {
            "field" = "service_analysis",
          },
          {
            "field" = "attack_capabilities",
          },
          {
            "field" = "attack",
          },
          {
            "field" = "mitigation",
          },
          {
            "field" = "countermeasures",
          },
          {
            "field" = "technique",
          },
          {
            "field" = "reference_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
    },
  },
}
in
# Add bounded position checks beside the original typed/predicate/owner rules.
# Predicates remain authoritative on the original companion, including decimals.
let clean_target = fun endpoint =>
  if std.record.has_field "predicates" endpoint then std.record.remove "predicates" endpoint else endpoint
in
let native_cases = fun cases_table => std.array.map (fun entry =>
  if std.is_record entry.selectors."ecspect.identity.layout"
  then entry & {selection = "untagged_field"} else entry
) cases_table
in
let selection = fun name cases_table =>
  let rule = std.record.get name body.record_references in {
    source = rule.source,
    target = clean_target rule.target & (if std.record.has_field "alternatives" rule.target then {
      alternatives | force = std.array.map clean_target rule.target.alternatives,
    } else {}),
    within = {kind = "source_ancestor_selection", field = "user_ref", depth = 1, cases = native_cases cases_table},
  }
in
(std.record.remove "record_references" body) & {
  record_references = c.fields {original = body.record_references, positions = {
    "accessor_user_uid_ref_selection" = selection "accessor_user_uid_ref" role_cases.user_uid,
    "accessor_target_user_uid_ref_selection" = selection "accessor_target_user_uid_ref" role_cases.user_uid,
    "accessor_effective_user_uid_ref_selection" = selection "accessor_effective_user_uid_ref" role_cases.user_uid,
  }},
}
