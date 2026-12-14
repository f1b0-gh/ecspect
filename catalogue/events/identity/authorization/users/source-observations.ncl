let ecspect_shared_0 = {"root"="user.id","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="id"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_1 = {"root"="source","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string","alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string"},{"root"="client.user","descend"=[{"field"="id"}],"value_type"="string"},{"root"="server.user","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_2 = {"root"="user.email","value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="user.target","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="user.effective","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]} in
let ecspect_shared_3 = {"root"="source","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="client.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="server.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]} in
let ecspect_shared_4 = {"root"="user.entity.display_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.display_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.display_name"}],"value_type"="string"}]} in
let ecspect_shared_5 = {"root"="user.risk.static_level","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_level"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="risk.static_level"}],"value_type"="string"}]} in
let ecspect_shared_6 = {"root"="user.entity.sub_type","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.sub_type"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.sub_type"}],"value_type"="string"}]} in
let ecspect_shared_7 = [{"field"="id"}] in
let ecspect_shared_8 = {"field"="user","variant"="manager_user"} in
let ecspect_shared_9 = {"field"="user","variant"="native_user"} in
let ecspect_shared_10 = {"root"="user.risk.static_level","value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}},{"root"="user.effective","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}}]} in
let ecspect_shared_11 = {"root"="user.entity.sub_type","value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}},{"root"="user.effective","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}}]} in
let ecspect_shared_12 = {"root"="user.risk.calculated_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_13 = {"root"="user.risk.static_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_14 = {"root"="user.risk.calculated_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_15 = {"root"="user.risk.static_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_16 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="id"} in
let ecspect_shared_17 = {"field"="user","variant"="changed_user"} in
let ecspect_shared_18 = [{"field"="user"},{"field"="id"}] in
let ecspect_shared_19 = {"cardinality"="array","fields"={"group_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array"}}} in
let ecspect_shared_20 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_21 = {"root"="user.ecspect.account.identity_layout","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"}]} in
let ecspect_shared_22 = {"root"="user.entity.attributes.permissions","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"}]} in
let ecspect_shared_23 = {"root"="user.full_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="full_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="full_name"}],"value_type"="string"}]} in
let ecspect_shared_24 = {"root"="user.domain","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="domain"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="domain"}],"value_type"="string"}]} in
let ecspect_shared_25 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="email"} in
let ecspect_shared_26 = {"root"="user.name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="name"}],"value_type"="string"}]} in
let ecspect_shared_27 = [{"field"="email"}] in
let ecspect_shared_28 = {"root"="user.group","alternatives"=[{"root"="user.target","descend"=[{"field"="group"}]},{"root"="user.effective","descend"=[{"field"="group"}]}]} in
let ecspect_shared_29 = [{"field"="entity.display_name"}] in
let ecspect_shared_30 = {"field"="user","variant"="endpoint_user"} in
let ecspect_shared_31 = [{"field"="risk.static_level"}] in
let ecspect_shared_32 = [{"field"="entity.sub_type"}] in
let ecspect_shared_33 = {"root"="user.email","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="email"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="email"}],"value_type"="string"}]} in
let ecspect_shared_34 = {"forbidden"=["user.directory_supervision_ref"]} in
let ecspect_shared_35 = {"root"="user","alternatives"=[{"root"="user.target"},{"root"="user.effective"}]} in
let ecspect_shared_36 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_37 = {"field"="ecspect.user_sources"} in
let ecspect_shared_38 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_level"} in
let ecspect_shared_39 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.sub_type"} in
let ecspect_shared_40 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="full_name"} in
let ecspect_shared_41 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="domain"} in
let ecspect_shared_42 = [{"field"="full_name"}] in
let ecspect_shared_43 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="group"} in
let ecspect_shared_44 = [{"field"="domain"}] in
let ecspect_shared_45 = [{"field"="group"}] in
let ecspect_shared_46 = [{"field"="user"}] in
let ecspect_shared_47 = [{"field"="name"}] in
let ecspect_shared_48 = {"cardinality"="scalar"} in
let ecspect_shared_49 = {"cases"=["infected_file","source_file","related_file"],"untagged"=true} in
let ecspect_shared_50 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.attributes.permissions"} in
let ecspect_shared_51 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score_norm"} in
let ecspect_shared_52 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score_norm"} in
let ecspect_shared_53 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score"} in
let ecspect_shared_54 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score"} in
let ecspect_shared_55 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]} in
let ecspect_shared_56 = {"field"="user","variant"="observed_identifiers"} in
let ecspect_shared_57 = [{"field"="user"},{"field"="full_name"}] in
let ecspect_shared_58 = {"cardinality"="array"} in
let ecspect_shared_59 = [{"field"="user"},{"field"="domain"}] in
let ecspect_shared_60 = [{"field"="user"},{"field"="group"}] in
let ecspect_shared_61 = [{"field"="user"},{"field"="name"}] in
let ecspect_shared_62 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="ecspect.account.identity_layout"} in
let ecspect_shared_63 = {"cardinality"="scalar","lexical"="json_number"} in
let ecspect_shared_64 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.display_name"} in
let ecspect_shared_65 = {root="related",descend=[{field="user"}],value_type="string"} in
let ecspect_shared_66 = {"cardinality"="array","max_items"=0} in
let ecspect_shared_67 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="name"} in
let ecspect_shared_68 = [{"field"="ecspect.user_sources.resource_owner_ref"}] in
let ecspect_shared_69 = [{"field"="ecspect.user_sources.resource_user_ref"}] in
let ecspect_shared_70 = [{"field"="entity.relationships.supervises.user"}] in
let ecspect_shared_71 = {"field"="directory_distinguished_name_ref"} in
let ecspect_shared_72 = {"field"="directory_employee_uid_ref"} in
let ecspect_shared_73 = [{"field"="owner_user_ref"}] in
let ecspect_shared_74 = {"field"="directory_manager_ref"} in
let ecspect_shared_75 = {"field"="related_manager_ref"} in
let ecspect_shared_76 = {"field"="risk_calculated_score_norm_ref"} in
let ecspect_shared_77 = {"field"="directory_display_name_ref"} in
let ecspect_shared_78 = {"field"="risk_static_score_norm_ref"} in
let ecspect_shared_79 = {root="related",descend=[{field="user"}],value_type="string",predicates={lexical="ocsf_email"}} in
let ecspect_shared_80 = {"field"="risk_calculated_score_ref"} in
let ecspect_shared_81 = {"kind"="target_reference","field"="parent_ref"} in
let ecspect_shared_82 = {"root"="entity.target","variant"="credential"} in
let ecspect_shared_83 = {"field"="ecspect.indicator"} in
let c = import "../../../../library/composition.ncl" in
let role_cases = import "../../../../library/owned-user-identity-selection.ncl" in
# users / source observations; class-local source facts and source-owned constraints.
{
  "fields" = {
    "event.ecspect.user_source_observation" = {
      "cardinality" = "array",
      "fields" = {
        "context" = ecspect_shared_20,
        "user" = {
          "cardinality" = "scalar",
          "fields" = {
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
            "email_ref" = {
              "cardinality" = "scalar",
            },
            "full_name_ref" = {
              "cardinality" = "scalar",
            },
            "display_name_ref" = {
              "cardinality" = "scalar",
            },
            "type_kind_ref" = {
              "cardinality" = "scalar",
            },
            "type_label_ref" = {
              "cardinality" = "scalar",
            },
            "risk_level_ref" = {
              "cardinality" = "scalar",
            },
            "risk_label_ref" = {
              "cardinality" = "scalar",
            },
            "account_identity_ref" = {
              "cardinality" = "scalar",
            },
            "user_ref" = {
              "cardinality" = "scalar",
            },
            "binding" = {
              "cardinality" = "scalar",
              "allowed_values" = ["native_user", "observed_identifiers", "changed_user", "endpoint_user", "manager_user"],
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
            "unmapped_type_code" = {
              "cardinality" = "scalar",
              "allowed_values" = [0, 99],
            },
            "unmapped_risk_code" = {
              "cardinality" = "scalar",
              "allowed_values" = [99],
            },
            "organization_ref" = {
              "cardinality" = "scalar",
            },
            "credential_uid_ref" = {
              "cardinality" = "scalar",
            },
            "programmatic_credential_refs" = {
              "cardinality" = "array",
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
                      "organization_ref" = ecspect_shared_20,
                    },
                    "forbidden" = ["cloud_account_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_account" = {
                    "fields" = {
                      "cloud_account_ref" = ecspect_shared_20,
                    },
                    "forbidden" = ["organization_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_project" = {
                    "fields" = {
                      "cloud_project_ref" = ecspect_shared_20,
                    },
                    "forbidden" = ["organization_ref", "cloud_account_ref"],
                  },
                },
              },
            },
            "directory" = {
              "cardinality" = "scalar",
              "fields" = {
                "cost_center" = {
                  "cardinality" = "scalar",
                },
                "created_time_dt" = ecspect_shared_36,
                "deleted_time_dt" = ecspect_shared_36,
                "department" = {
                  "cardinality" = "scalar",
                },
                "given_name" = {
                  "cardinality" = "scalar",
                },
                "hire_time_dt" = ecspect_shared_36,
                "job_title" = {
                  "cardinality" = "scalar",
                },
                "labels" = {
                  "cardinality" = "array",
                },
                "last_login_time_dt" = ecspect_shared_36,
                "leave_time_dt" = ecspect_shared_36,
                "modified_time_dt" = ecspect_shared_36,
                "office_location" = {
                  "cardinality" = "scalar",
                },
                "phone_number" = {
                  "cardinality" = "scalar",
                },
                "surname" = {
                  "cardinality" = "scalar",
                },
                "tags" = {
                  "cardinality" = "array",
                  "fields" = {
                    "key" = ecspect_shared_20,
                    "value" = ecspect_shared_48,
                    "values" = ecspect_shared_58,
                  },
                  "any_of" = [
                    ["value"],
                    ["values"],
                  ],
                },
                "common_name" = {
                  "cardinality" = "scalar",
                },
                "location" = {
                  "cardinality" = "scalar",
                  "fields" = {
                    "location_provider" = ecspect_shared_48,
                    "is_on_premises" = ecspect_shared_48,
                    "isp_name" = ecspect_shared_48,
                    "geodetic_altitude" = ecspect_shared_48,
                    "pressure_altitude" = ecspect_shared_48,
                    "geodetic_vertical_accuracy" = ecspect_shared_48,
                    "horizontal_accuracy" = ecspect_shared_48,
                    "partial_coordinates" = {
                      "cardinality" = "scalar",
                      "fields" = {
                        "latitude" = ecspect_shared_63,
                        "longitude" = ecspect_shared_63,
                      },
                      "one_of" = [
                        ["latitude"],
                        ["longitude"],
                      ],
                    },
                  },
                },
                "created_time_millis" = {
                  "cardinality" = "scalar",
                },
                "deleted_time_millis" = {
                  "cardinality" = "scalar",
                },
                "hire_time_millis" = {
                  "cardinality" = "scalar",
                },
                "last_login_time_millis" = {
                  "cardinality" = "scalar",
                },
                "leave_time_millis" = {
                  "cardinality" = "scalar",
                },
                "modified_time_millis" = {
                  "cardinality" = "scalar",
                },
              },
            },
            "directory_employee_uid_ref" = {
              "cardinality" = "scalar",
            },
            "directory_distinguished_name_ref" = {
              "cardinality" = "scalar",
            },
            "directory_display_name_ref" = {
              "cardinality" = "scalar",
            },
            "directory_email_refs" = {
              "cardinality" = "array",
            },
            "directory_manager_relation_ref" = {
              "cardinality" = "scalar",
            },
            "directory_supervision_ref" = {
              "cardinality" = "scalar",
            },
            "risk_static_score_ref" = {
              "cardinality" = "scalar",
            },
            "risk_calculated_score_ref" = {
              "cardinality" = "scalar",
            },
            "risk_static_score_norm_ref" = {
              "cardinality" = "scalar",
            },
            "risk_calculated_score_norm_ref" = {
              "cardinality" = "scalar",
            },
          },
          "variant" = {
            "field" = "binding",
            "required" = true,
            "cases" = {
              "native_user" = {
                "fields" = {
                  "groups" = ecspect_shared_19,
                },
                "forbidden" = ["directory_manager_relation_ref", "directory_supervision_ref"],
              },
              "observed_identifiers" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_20,
                      "privilege_refs" = ecspect_shared_66,
                    },
                  },
                  "directory_email_refs" = ecspect_shared_58,
                },
                "forbidden" = [
                  "user_ref",
                  "domain_ref",
                  "type_kind_ref",
                  "type_label_ref",
                  "risk_level_ref",
                  "risk_label_ref",
                  "account_identity_ref",
                  "directory_manager_relation_ref",
                  "directory_supervision_ref",
                  "risk_static_score_ref",
                  "risk_calculated_score_ref",
                  "risk_static_score_norm_ref",
                  "risk_calculated_score_norm_ref",
                ],
              },
              "changed_user" = {
                "fields" = {
                  "groups" = ecspect_shared_19,
                },
                "forbidden" = ["account_identity_ref", "directory_manager_relation_ref", "directory_supervision_ref"],
              },
              "endpoint_user" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_20,
                      "privilege_refs" = ecspect_shared_66,
                    },
                  },
                },
                "forbidden" = [
                  "account_identity_ref",
                  "directory_manager_relation_ref",
                  "display_name_ref",
                  "type_kind_ref",
                  "type_label_ref",
                  "risk_level_ref",
                  "risk_label_ref",
                  "directory_display_name_ref",
                  "directory_supervision_ref",
                  "risk_static_score_ref",
                  "risk_calculated_score_ref",
                  "risk_static_score_norm_ref",
                  "risk_calculated_score_norm_ref",
                ],
              },
              "manager_user" = {
                "fields" = {
                  "groups" = ecspect_shared_19,
                  "directory_supervision_ref" = ecspect_shared_20,
                },
                "forbidden" = ["directory_manager_relation_ref"],
              },
            },
          },
          "any_of" = [
            ["uid_ref"],
            ["name_ref"],
            ["account"],
            ["account_identity_ref"],
          ],
          "dependent_any_of" = {
            "numeric_uid_ref" = [
              ["uid_ref"],
            ],
          },
          "not_together" = [
            ["type_kind_ref", "unmapped_type_code"],
            ["risk_level_ref", "unmapped_risk_code"],
            ["account_identity_ref", "account"],
            ["risk_static_score_ref", "risk_calculated_score_ref"],
            ["risk_static_score_ref", "risk_static_score_norm_ref"],
            ["risk_static_score_ref", "risk_calculated_score_norm_ref"],
            ["risk_calculated_score_ref", "risk_static_score_norm_ref"],
            ["risk_calculated_score_ref", "risk_calculated_score_norm_ref"],
            ["risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
          ],
          "dependent_values" = [
            {
              "field" = "binding",
              "equals" = "native_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "changed_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "endpoint_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
            {
              "field" = "binding",
              "equals" = "manager_user",
              "any_of" = [
                ["user_ref"],
              ],
            },
          ],
          "required" = true,
          "forbidden" = [
            "desired_uid_ref",
            "desired_alternate_uid_ref",
            "desired_numeric_uid_ref",
            "desired_name_ref",
            "desired_domain",
            "desired_email",
            "desired_full_name",
            "desired_display_name",
            "desired_type_kind",
            "desired_type_label",
            "desired_risk_level",
            "desired_risk_label",
            "desired_risk_score",
            "desired_risk_score_decimal",
            "desired_group_refs",
          ],
        },
        "parent_ref" = ecspect_shared_20,
        "directory_manager_ref" = {
          "cardinality" = "scalar",
        },
        "related_manager_ref" = {
          "cardinality" = "scalar",
        },
      },
      "variant" = {
        "field" = "context",
        "required" = true,
        "cases" = {
          "device_owner" = ecspect_shared_34,
          "endpoint_owner" = ecspect_shared_34,
          "file_accessor" = ecspect_shared_34,
          "file_creator" = ecspect_shared_34,
          "file_modifier" = ecspect_shared_34,
          "file_owner" = ecspect_shared_34,
          "osint_creator" = ecspect_shared_34,
          "resource_owner" = ecspect_shared_34,
          "resource_user" = ecspect_shared_34,
          "bucket_owner" = ecspect_shared_34,
          "application_owner" = ecspect_shared_34,
          "proxy_owner" = ecspect_shared_34,
          "directory_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ["manager_user"],
                "required" = true,
              },
              "user.directory_supervision_ref" = ecspect_shared_20,
            },
          },
          "related_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ["observed_identifiers"],
                "required" = true,
              },
            },
          },
        },
      },
      "not_together" = [
        ["related_manager_ref", "directory_manager_ref"],
      ],
    },
  },
  "if_present" = {
    "event.ecspect.user_source_observation" = {
      "fields" = {
        "event.ecspect.user_source_observation" = {
          "cardinality" = "array",
          "fields" = {
            "related_manager_ref" = {
              "cardinality" = "scalar",
            },
            "user.directory_manager_relation_ref" = {
              "cardinality" = "scalar",
            },
          },
          "not_together" = [
            ["related_manager_ref", "user.directory_manager_relation_ref"],
          ],
        },
      },
    },
  },
  "record_trees" = {
    "source_user_occurrences" = {
      "nodes" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = {
          "cases" = [
            "device_owner",
            "endpoint_owner",
            "file_accessor",
            "file_creator",
            "file_modifier",
            "file_owner",
            "osint_creator",
            "resource_owner",
            "resource_user",
            "bucket_owner",
            "application_owner",
            "proxy_owner",
            "directory_manager",
            "related_manager",
          ],
        },
      },
      "roots" = [
        {
          "source" = {
            "root" = "ecspect.target.host_observation",
            "descend" = ecspect_shared_73,
          },
        },
        {
          "source" = {
            "root" = "ecspect.target.endpoint_observation",
            "descend" = ecspect_shared_73,
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_49,
            "descend" = [
              ecspect_shared_37,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_49,
            "descend" = [
              ecspect_shared_37,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_49,
            "descend" = [
              ecspect_shared_37,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_49,
            "descend" = [
              ecspect_shared_37,
              {
                "field" = "modifier_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "modifier_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.indicator",
            "descend" = [
              ecspect_shared_83,
              {
                "field" = "creator_user_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              {
                "field" = "file",
              },
              ecspect_shared_37,
              {
                "field" = "modifier_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "threat.enrichments",
            "descend" = [
              {
                "field" = "indicator",
              },
              ecspect_shared_83,
              {
                "field" = "creator_user_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = {
              "cases" = ["resource", "databucket"],
            },
            "descend" = ecspect_shared_68,
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = "resource",
            "descend" = ecspect_shared_69,
          },
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "resource_details",
            "descend" = ecspect_shared_68,
          },
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "resource_details",
            "descend" = ecspect_shared_69,
          },
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "databucket",
            "descend" = [
              {
                "field" = "ecspect.user_sources.bucket_owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = "application",
            "descend" = [
              {
                "field" = "ecspect.user_sources.application_owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "related",
            "variant" = "proxy_address",
            "descend" = [
              {
                "field" = "ecspect.proxy.owner_user_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.actor_observation",
            "descend" = [
              {
                "field" = "user",
              },
              ecspect_shared_74,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_74,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "parent",
              },
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_74,
            ],
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.application_observation",
            "descend" = [
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.actor_observation",
            "descend" = [
              {
                "field" = "user",
              },
              ecspect_shared_75,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_75,
            ],
          },
        },
        {
          "source" = {
            "root" = "process",
            "descend" = [
              {
                "field" = "parent",
              },
              {
                "field" = "ecspect.user",
              },
              ecspect_shared_75,
            ],
          },
        },
      ],
      "children" = {
        "directory_manager_ref" = {
          "variant" = "directory_manager",
        },
        "related_manager_ref" = {
          "variant" = "related_manager",
        },
      },
    },
  },
  "record_references" = c.fields { original = {
    "source_process_user_native_user_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = ecspect_shared_35,
    },
    "source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_uid,
      },
    },
    "source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.id",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
      },
      "within" = ecspect_shared_16,
    },
    "source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_26,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_name,
      },
    },
    "source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_41,
    },
    "source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_40,
    },
    "source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_display_name,
      },
    },
    "source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_11,
      "within" = ecspect_shared_39,
    },
    "source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_label,
      },
    },
    "source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_10,
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_label,
      },
    },
    "source_process_user_native_user_account_identity_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_62,
    },
    "source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_28,
      "within" = ecspect_shared_43,
    },
    "source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_50,
    },
    # Observed user names and identifiers remain native related.user values.
    "source_process_user_observed_identifiers_directory_employee_uid_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_employee_uid_ref"}]},
      target = ecspect_shared_65,
    },
    "source_process_user_observed_identifiers_directory_distinguished_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_distinguished_name_ref"}]},
      target = ecspect_shared_65,
    },
    "source_process_user_observed_identifiers_directory_display_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_display_name_ref"}]},
      target = ecspect_shared_65,
    },
    "source_process_user_observed_identifiers_directory_email_refs" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_email_refs"}]},
      target = ecspect_shared_79,
    },
    "source_process_user_observed_identifiers_full_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "full_name_ref"}]},
      target = ecspect_shared_65,
    },
    "source_process_user_observed_identifiers_display_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "display_name_ref"}]},
      target = ecspect_shared_65,
    },
    "source_process_user_observed_identifiers_email_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "email_ref"}]},
      target = ecspect_shared_79,
    },
    "source_process_user_observed_identifiers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_56,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_46,
        "value_type" = "string",
      },
    },
    "source_process_user_observed_identifiers_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_56,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_46,
        "value_type" = "string",
      },
    },
    "source_process_user_observed_identifiers_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_56,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_46,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
    },
    "source_process_user_observed_identifiers_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_56,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_46,
        "value_type" = "string",
      },
    },
    "source_process_user_observed_identifiers_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_56,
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
        "variant" = "process_user_group",
      },
    },
    "source_process_user_organization" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_organization",
      },
    },
    "source_process_user_credential_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "credential_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_82,
    },
    "source_process_user_programmatic_credential_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
          },
          {
            "field" = "programmatic_credential_refs",
          },
        ],
      },
      "target" = ecspect_shared_82,
    },
    "source_process_user_account_organization" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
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
    "source_process_user_account_cloud_account" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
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
      "target" = ecspect_shared_55,
      "requires" = ["ecspect.account.identity_layout"],
    },
    "source_process_user_account_cloud_project" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "user",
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
      "target" = ecspect_shared_55,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          ecspect_shared_72,
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_employee_uid,
      },
    },
    "source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          ecspect_shared_71,
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          ecspect_shared_77,
        ],
      },
      "target" = ecspect_shared_4,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_display_name,
      },
    },
    "source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_owner_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
      },
    },
    "source_process_user_native_user_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_16,
    },
    "source_process_user_native_user_alternate_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_16,
    },
    "source_process_user_native_user_numeric_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_16,
    },
    "source_process_user_native_user_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_47,
        "value_type" = "string",
      },
      "within" = ecspect_shared_67,
    },
    "source_process_user_native_user_type_kind_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_32,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["user", "admin", "system", "service"],
        },
      },
      "within" = ecspect_shared_39,
    },
    "source_process_user_native_user_type_label_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_32,
        "value_type" = "string",
      },
      "within" = ecspect_shared_39,
    },
    "source_process_user_native_user_risk_level_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_31,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["info", "low", "medium", "high", "critical"],
        },
      },
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_risk_label_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_31,
        "value_type" = "string",
      },
      "within" = ecspect_shared_38,
    },
    "source_process_user_native_user_permissions_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "entity.attributes.permissions",
          },
        ],
        "value_type" = "string",
      },
      "within" = ecspect_shared_50,
    },
    "source_process_user_native_user_domain_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_44,
        "value_type" = "string",
      },
      "within" = ecspect_shared_41,
    },
    "source_process_user_native_user_email_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_27,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_full_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_42,
        "value_type" = "string",
      },
      "within" = ecspect_shared_40,
    },
    "source_process_user_native_user_display_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_29,
        "value_type" = "string",
      },
      "within" = ecspect_shared_64,
    },
    "source_process_user_native_user_groups_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_45,
      },
      "within" = ecspect_shared_43,
    },
    "source_process_user_directory_employee_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          ecspect_shared_72,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_16,
    },
    "source_process_user_directory_distinguished_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          ecspect_shared_71,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_16,
    },
    "source_process_user_directory_display_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          ecspect_shared_77,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_29,
        "value_type" = "string",
      },
      "within" = ecspect_shared_64,
    },
    "source_process_user_directory_email_refs_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_27,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_owner_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_46,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_46,
          },
          {
            "root" = "client.user",
          },
          {
            "root" = "server.user",
          },
        ],
      },
    },
    "source_process_user_native_user_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_16,
    },
    "source_process_user_native_user_alternate_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_16,
    },
    "source_process_user_native_user_numeric_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_18,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_18,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
      },
      "within" = ecspect_shared_16,
    },
    "source_process_user_native_user_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_61,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_61,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_47,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_47,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_67,
    },
    "source_process_user_native_user_domain_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_59,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_59,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_44,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_44,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_41,
    },
    "source_process_user_native_user_email_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_3,
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_full_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_57,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_57,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_42,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_42,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_40,
    },
    "source_process_user_native_user_groups_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_60,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_60,
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_45,
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_45,
          },
        ],
      },
      "within" = ecspect_shared_43,
    },
    "source_process_user_directory_employee_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          ecspect_shared_72,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_16,
    },
    "source_process_user_directory_distinguished_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          ecspect_shared_71,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_16,
    },
    "source_process_user_directory_email_refs_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_30,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_3,
      "within" = ecspect_shared_25,
    },
    "source_user_proxy_owner_parent" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "proxy_owner",
        "descend" = [
          {
            "field" = "parent_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "variant" = "proxy_address",
      },
    },
    "manager_source_process_user_native_user_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = ecspect_shared_35,
    },
    "manager_source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_uid,
      },
    },
    "manager_source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "manager_source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.id",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
      },
      "within" = ecspect_shared_16,
    },
    "manager_source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_26,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_name,
      },
    },
    "manager_source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_41,
    },
    "manager_source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_25,
    },
    "manager_source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_23,
      "within" = ecspect_shared_40,
    },
    "manager_source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_display_name,
      },
    },
    "manager_source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_11,
      "within" = ecspect_shared_39,
    },
    "manager_source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_label,
      },
    },
    "manager_source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_10,
      "within" = ecspect_shared_38,
    },
    "manager_source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_label,
      },
    },
    "manager_source_process_user_native_user_account_identity_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_62,
    },
    "manager_source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_28,
      "within" = ecspect_shared_43,
    },
    "manager_source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_50,
    },
    "manager_source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          ecspect_shared_72,
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_employee_uid,
      },
    },
    "manager_source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          ecspect_shared_71,
        ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "manager_source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          ecspect_shared_77,
        ],
      },
      "target" = ecspect_shared_4,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_display_name,
      },
    },
    "manager_source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_25,
    },
    "source_user_directory_manager" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "directory_manager_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "directory_manager",
      },
      "within" = ecspect_shared_81,
      "mirror" = {
        "source_reference" = "user.user_ref",
        "target_reference" = "user.user_ref",
        "source" = {
          "root" = "user",
          "alternatives" = [
            {
              "root" = "user.target",
            },
            {
              "root" = "user.effective",
            },
            {
              "root" = "source",
              "descend" = ecspect_shared_46,
            },
            {
              "root" = "destination",
              "descend" = ecspect_shared_46,
            },
            {
              "root" = "client.user",
            },
            {
              "root" = "server.user",
            },
          ],
        },
        "target" = ecspect_shared_35,
        "field" = "entity.relationships.supervises.user",
        "fields" = ["id", "name", "domain", "email"],
        "projection_reference" = "user.directory_supervision_ref",
      },
    },
    "source_user_directory_supervision" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "directory_manager",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "directory_supervision_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.entity.relationships.supervises.user",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_70,
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_70,
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "user_ref",
        "target_field" = "entity.relationships.supervises.user",
      },
    },
    "source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_54,
    },
    "source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          ecspect_shared_80,
        ],
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_53,
    },
    "source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          ecspect_shared_78,
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_52,
    },
    "source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_9,
          ecspect_shared_76,
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_51,
    },
    "source_process_user_native_user_risk_static_score_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.static_score",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_54,
    },
    "source_process_user_native_user_risk_calculated_score_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          ecspect_shared_80,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.calculated_score",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_53,
    },
    "source_process_user_native_user_risk_static_score_norm_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          ecspect_shared_78,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.static_score_norm",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_52,
    },
    "source_process_user_native_user_risk_calculated_score_norm_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_17,
          ecspect_shared_76,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = [
          {
            "field" = "risk.calculated_score_norm",
          },
        ],
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = ecspect_shared_51,
    },
    "manager_source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_54,
    },
    "manager_source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          ecspect_shared_80,
        ],
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_53,
    },
    "manager_source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          ecspect_shared_78,
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_52,
    },
    "manager_source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_8,
          ecspect_shared_76,
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_51,
    },
    "source_user_related_manager" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          {
            "field" = "related_manager_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "related_manager",
      },
      "within" = ecspect_shared_81,
    },
  }, selections = {
    "source_process_user_native_user_numeric_uid_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_9, {
          "field" = "numeric_uid_ref",
        } ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "source_process_user_native_user_email_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_9, {
          "field" = "email_ref",
        } ],
      },
      "target" = ecspect_shared_33,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_primary_email,
      },
    },
    "source_process_user_native_user_type_kind_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_9, {
          "field" = "type_kind_ref",
        } ],
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_kind,
      },
    },
    "source_process_user_native_user_risk_level_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_9, {
          "field" = "risk_level_ref",
        } ],
      },
      "target" = ecspect_shared_5,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_level,
      },
    },
    "manager_source_process_user_native_user_numeric_uid_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_8, {
          "field" = "numeric_uid_ref",
        } ],
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "manager_source_process_user_native_user_email_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_8, {
          "field" = "email_ref",
        } ],
      },
      "target" = ecspect_shared_33,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_primary_email,
      },
    },
    "manager_source_process_user_native_user_type_kind_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_8, {
          "field" = "type_kind_ref",
        } ],
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_kind,
      },
    },
    "manager_source_process_user_native_user_risk_level_ref_selection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ ecspect_shared_8, {
          "field" = "risk_level_ref",
        } ],
      },
      "target" = ecspect_shared_5,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_level,
      },
    },
  } },
}
