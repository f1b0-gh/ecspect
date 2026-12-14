let ecspect_shared_0 = {"forbidden"=["user.directory_supervision_ref"],"fields"={"user.binding"={"cardinality"="scalar","allowed_values"=["native_user","observed_identifiers","changed_user","endpoint_user","target_snapshot","manager_user"]}}} in
let ecspect_shared_1 = {"root"="user.id","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="id"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_2 = {"root"="source","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string","alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string"},{"root"="client.user","descend"=[{"field"="id"}],"value_type"="string"},{"root"="server.user","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_3 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="id"} in
let ecspect_shared_4 = {"root"="user.email","value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="user.target","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="user.effective","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]} in
let ecspect_shared_5 = {"root"="user.target","descend"=[{"field"="id"}],"value_type"="string"} in
let ecspect_shared_6 = {"root"="source","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="client.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="server.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]} in
let ecspect_shared_7 = [{"field"="id"}] in
let ecspect_shared_8 = {"root"="user.entity.display_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.display_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.display_name"}],"value_type"="string"}]} in
let ecspect_shared_9 = {"root"="user.target","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}} in
let ecspect_shared_10 = {"cardinality"="array","fields"={"group_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array"}}} in
let ecspect_shared_11 = {"field"="user","variant"="requested_profile"} in
let ecspect_shared_12 = {"root"="user.risk.static_level","value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}},{"root"="user.effective","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}}]} in
let ecspect_shared_13 = {"root"="user.entity.sub_type","value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}},{"root"="user.effective","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}}]} in
let ecspect_shared_14 = {"field"="user","variant"="target_snapshot"} in
let ecspect_shared_15 = {"root"="user.risk.calculated_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_16 = {"field"="user","variant"="manager_user"} in
let ecspect_shared_17 = {"root"="user.risk.static_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_18 = {"root"="user.risk.calculated_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_19 = {"root"="user.risk.static_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_20 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="email"} in
let ecspect_shared_21 = {"root"="user.target","descend"=[{"field"="entity.display_name"}],"value_type"="string"} in
let ecspect_shared_22 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_23 = {"field"="user","variant"="native_user"} in
let ecspect_shared_24 = {"field"="user","variant"="changed_user"} in
let ecspect_shared_25 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.display_name"} in
let ecspect_shared_26 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_level"} in
let ecspect_shared_27 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.sub_type"} in
let ecspect_shared_28 = [{"field"="user"},{"field"="id"}] in
let ecspect_shared_29 = {"root"="user.target","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}} in
let ecspect_shared_30 = {"root"="user.target","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}} in
let ecspect_shared_31 = {"root"="user.target","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_32 = {"root"="user.target","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_33 = {"root"="user.target","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_34 = {"root"="user.ecspect.account.identity_layout","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"}]} in
let ecspect_shared_35 = {"root"="user.target","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_36 = {"root"="user.entity.attributes.permissions","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"}]} in
let ecspect_shared_37 = {"root"="user.risk.static_level","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_level"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="risk.static_level"}],"value_type"="string"}]} in
let ecspect_shared_38 = {"root"="user.entity.sub_type","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.sub_type"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.sub_type"}],"value_type"="string"}]} in
let ecspect_shared_39 = [{"field"="email"}] in
let ecspect_shared_40 = {"root"="user.full_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="full_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="full_name"}],"value_type"="string"}]} in
let ecspect_shared_41 = {"root"="user.domain","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="domain"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="domain"}],"value_type"="string"}]} in
let ecspect_shared_42 = [{"field"="entity.display_name"}] in
let ecspect_shared_43 = {"root"="user.name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="name"}],"value_type"="string"}]} in
let ecspect_shared_44 = [{"field"="risk.static_level"}] in
let ecspect_shared_45 = [{"field"="entity.sub_type"}] in
let ecspect_shared_46 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string"} in
let ecspect_shared_47 = {"root"="user.group","alternatives"=[{"root"="user.target","descend"=[{"field"="group"}]},{"root"="user.effective","descend"=[{"field"="group"}]}]} in
let ecspect_shared_48 = {"root"="user.target","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"} in
let ecspect_shared_49 = {"root"="user.target","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"} in
let ecspect_shared_50 = {"field"="user","variant"="endpoint_user"} in
let ecspect_shared_51 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="full_name"} in
let ecspect_shared_52 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="domain"} in
let ecspect_shared_53 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="group"} in
let ecspect_shared_54 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="name"} in
let ecspect_shared_55 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.attributes.permissions"} in
let ecspect_shared_56 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score_norm"} in
let ecspect_shared_57 = {"root"="user.target","descend"=[{"field"="full_name"}],"value_type"="string"} in
let ecspect_shared_58 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score_norm"} in
let ecspect_shared_59 = {"root"="user.target","descend"=[{"field"="domain"}],"value_type"="string"} in
let ecspect_shared_60 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score"} in
let ecspect_shared_61 = {"root"="user.target","descend"=[{"field"="name"}],"value_type"="string"} in
let ecspect_shared_62 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score"} in
let ecspect_shared_63 = [{"field"="user"}] in
let ecspect_shared_64 = {"root"="user","alternatives"=[{"root"="user.target"},{"root"="user.effective"}]} in
let ecspect_shared_65 = [{"field"="full_name"}] in
let ecspect_shared_66 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="ecspect.account.identity_layout"} in
let ecspect_shared_67 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_68 = [{"field"="domain"}] in
let ecspect_shared_69 = {"root"="user.target","descend"=[{"field"="group"}]} in
let ecspect_shared_70 = [{"field"="group"}] in
let ecspect_shared_71 = {"field"="ecspect.user_sources"} in
let ecspect_shared_72 = [{"field"="name"}] in
let ecspect_shared_73 = ["directory_manager_relation_ref","directory_supervision_ref","desired_uid_ref","desired_alternate_uid_ref","desired_numeric_uid_ref","desired_name_ref","desired_domain","desired_email","desired_full_name","desired_display_name","desired_type_kind","desired_type_label","desired_risk_level","desired_risk_label","desired_risk_score","desired_risk_score_decimal","desired_group_refs"] in
let ecspect_shared_74 = {"cardinality"="scalar"} in
let ecspect_shared_75 = {"cardinality"="array"} in
let ecspect_shared_76 = {"cases"=["infected_file","source_file","related_file"],"untagged"=true} in
let ecspect_shared_77 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]} in
let ecspect_shared_78 = {"field"="user","variant"="observed_identifiers"} in
let ecspect_shared_79 = {"kind"="target_reference","field"="parent_ref"} in
let ecspect_shared_80 = {"root"="event.ecspect.user_relationships","descend"=[{"field"="intended_updated_user_ref"}]} in
let ecspect_shared_81 = {"root"="event.ecspect.user_relationships","descend"=[{"field"="original_user_ref"}]} in
let ecspect_shared_82 = {"root"="event.ecspect.user_relationships","descend"=[{"field"="updated_user_ref"}]} in
let ecspect_shared_83 = {"root"="event.ecspect.user_relationships","descend"=[{"field"="result_user_ref"}]} in
let ecspect_shared_84 = {"field"="directory_distinguished_name_ref"} in
let ecspect_shared_85 = [{"field"="user"},{"field"="full_name"}] in
let ecspect_shared_86 = [{"field"="user"},{"field"="domain"}] in
let ecspect_shared_87 = [{"field"="user"},{"field"="group"}] in
let ecspect_shared_88 = [{"field"="user"},{"field"="name"}] in
let ecspect_shared_89 = {"field"="directory_employee_uid_ref"} in
let ecspect_shared_90 = {"cardinality"="scalar","lexical"="json_number"} in
let ecspect_shared_91 = {"field"="risk_calculated_score_norm_ref"} in
let ecspect_shared_92 = {root="related",descend=[{field="user"}],value_type="string"} in
let ecspect_shared_93 = {"cardinality"="array","max_items"=0} in
let ecspect_shared_94 = {"field"="directory_display_name_ref"} in
let ecspect_shared_95 = {"field"="risk_static_score_norm_ref"} in
let ecspect_shared_96 = {"field"="risk_calculated_score_ref"} in
let ecspect_shared_97 = [{"field"="ecspect.user_sources.resource_owner_ref"}] in
let ecspect_shared_98 = [{"field"="ecspect.user_sources.resource_user_ref"}] in
let ecspect_shared_99 = [{"field"="entity.relationships.supervises.user"}] in
let ecspect_shared_100 = [{"field"="owner_user_ref"}] in
let ecspect_shared_101 = {"field"="directory_manager_ref"} in
let ecspect_shared_102 = {"field"="related_manager_ref"} in
let ecspect_shared_103 = {root="related",descend=[{field="user"}],value_type="string",predicates={lexical="ocsf_email"}} in
let ecspect_shared_104 = [{"field"="parent_ref"}] in
let ecspect_shared_105 = {"root"="entity.target","variant"="credential"} in
let ecspect_shared_106 = {"field"="ecspect.indicator"} in
let c = import "../../../../library/composition.ncl" in
let shared_profile = import "../../../../library/requested-user-profile.ncl" in
{
  "fields" = {
    "event.ecspect.user_relationships" = {
      "cardinality" = "scalar",
      "fields" = {
        "result_user_ref" = {
          "cardinality" = "scalar",
        },
        "updated_user_ref" = {
          "cardinality" = "scalar",
        },
        "original_user_ref" = {
          "cardinality" = "scalar",
        },
        "intended_updated_user_ref" = {
          "cardinality" = "scalar",
        },
      },
      "not_together" = [
        ["updated_user_ref", "intended_updated_user_ref"],
      ],
    },
    "event.ecspect.user_source_observation" = {
      "cardinality" = "array",
      "fields" = {
        "context" = ecspect_shared_22,
        "user" = {
          "cardinality" = "scalar",
          "fields" = c.fields { existing = {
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
              "allowed_values" = ["native_user", "observed_identifiers", "changed_user", "endpoint_user", "target_snapshot", "manager_user", "requested_profile"],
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
                      "organization_ref" = ecspect_shared_22,
                    },
                    "forbidden" = ["cloud_account_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_account" = {
                    "fields" = {
                      "cloud_account_ref" = ecspect_shared_22,
                    },
                    "forbidden" = ["organization_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_project" = {
                    "fields" = {
                      "cloud_project_ref" = ecspect_shared_22,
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
                "created_time_dt" = ecspect_shared_67,
                "deleted_time_dt" = ecspect_shared_67,
                "department" = {
                  "cardinality" = "scalar",
                },
                "given_name" = {
                  "cardinality" = "scalar",
                },
                "hire_time_dt" = ecspect_shared_67,
                "job_title" = {
                  "cardinality" = "scalar",
                },
                "labels" = {
                  "cardinality" = "array",
                },
                "last_login_time_dt" = ecspect_shared_67,
                "leave_time_dt" = ecspect_shared_67,
                "modified_time_dt" = ecspect_shared_67,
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
                    "key" = ecspect_shared_22,
                    "value" = ecspect_shared_74,
                    "values" = ecspect_shared_75,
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
                    "location_provider" = ecspect_shared_74,
                    "is_on_premises" = ecspect_shared_74,
                    "isp_name" = ecspect_shared_74,
                    "geodetic_altitude" = ecspect_shared_74,
                    "pressure_altitude" = ecspect_shared_74,
                    "geodetic_vertical_accuracy" = ecspect_shared_74,
                    "horizontal_accuracy" = ecspect_shared_74,
                    "partial_coordinates" = {
                      "cardinality" = "scalar",
                      "fields" = {
                        "latitude" = ecspect_shared_90,
                        "longitude" = ecspect_shared_90,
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
          }, shared_values = shared_profile.legacy_fields, },
          "variant" = {
            "field" = "binding",
            "required" = true,
            "cases" = {
              "native_user" = {
                "fields" = {
                  "groups" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_73,
              },
              "observed_identifiers" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_22,
                      "privilege_refs" = ecspect_shared_93,
                    },
                  },
                  "directory_email_refs" = ecspect_shared_75,
                },
                "forbidden" = ["user_ref", "domain_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "account_identity_ref", "directory_manager_relation_ref", "directory_supervision_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
              },
              "changed_user" = {
                "fields" = {
                  "groups" = ecspect_shared_10,
                },
                "forbidden" = ["account_identity_ref", "directory_manager_relation_ref", "directory_supervision_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs"],
              },
              "endpoint_user" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_22,
                      "privilege_refs" = ecspect_shared_93,
                    },
                  },
                },
                "forbidden" = ["account_identity_ref", "directory_manager_relation_ref", "display_name_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "directory_display_name_ref", "directory_supervision_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
              },
              "target_snapshot" = {
                "fields" = {
                  "groups" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_73,
              },
              "manager_user" = {
                "fields" = {
                  "groups" = ecspect_shared_10,
                  "directory_supervision_ref" = ecspect_shared_22,
                },
                "forbidden" = ["directory_manager_relation_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs"],
              },
              "requested_profile" = {
                "fields" = {
                  "groups" = ecspect_shared_10,
                  "user_ref" = ecspect_shared_22,
                  "desired_group_refs" = ecspect_shared_75,
                },
                "forbidden" = ["directory_manager_relation_ref", "directory_supervision_ref", "uid", "name", "email", "email_addr", "full_name", "domain", "display_name", "risk_score"],
                "not_together" = [
                  ["desired_group_refs", "groups"],
                ],
              },
            },
          },
          "any_of" = [
            ["uid_ref"],
            ["name_ref"],
            ["account"],
            ["account_identity_ref"],
            ["desired_uid_ref"],
            ["desired_name_ref"],
          ],
          "dependent_any_of" = shared_profile.legacy_dependent_any_of,
          "not_together" = shared_profile.legacy_not_together,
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
              "equals" = "target_snapshot",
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
        },
        "parent_ref" = ecspect_shared_22,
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
          "device_owner" = ecspect_shared_0,
          "endpoint_owner" = ecspect_shared_0,
          "file_accessor" = ecspect_shared_0,
          "file_creator" = ecspect_shared_0,
          "file_modifier" = ecspect_shared_0,
          "file_owner" = ecspect_shared_0,
          "osint_creator" = ecspect_shared_0,
          "result_user" = ecspect_shared_0,
          "updated_user" = ecspect_shared_0,
          "resource_owner" = ecspect_shared_0,
          "resource_user" = ecspect_shared_0,
          "bucket_owner" = ecspect_shared_0,
          "original_user" = {
            "fields" = {
              "user" = {
                "fields" = {
                  "binding" = ecspect_shared_74,
                },
                "variant" = {
                  "field" = "binding",
                  "required" = true,
                  "cases" = {
                    "target_snapshot" = {
                    },
                  },
                },
              },
            },
            "forbidden" = ["user.directory_supervision_ref"],
          },
          "application_owner" = ecspect_shared_0,
          "proxy_owner" = ecspect_shared_0,
          "directory_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ["manager_user"],
                "required" = true,
              },
              "user.directory_supervision_ref" = ecspect_shared_22,
            },
          },
          "intended_updated_user" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "required" = true,
                "allowed_values" = ["requested_profile"],
              },
            },
            "forbidden" = ["user.directory_supervision_ref"],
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
    "event.ecspect.user_relationships.intended_updated_user_ref" = {
      "fields" = {
        "event.outcome" = {
          "cardinality" = "scalar",
          "allowed_values" = ["failure", "unknown"],
        },
      },
    },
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
          "cases" = ["device_owner", "endpoint_owner", "file_accessor", "file_creator", "file_modifier", "file_owner", "osint_creator", "result_user", "updated_user", "resource_owner", "resource_user", "bucket_owner", "original_user", "application_owner", "proxy_owner", "directory_manager", "intended_updated_user", "related_manager"],
        },
      },
      "roots" = [
        {
          "source" = {
            "root" = "ecspect.target.host_observation",
            "descend" = ecspect_shared_100,
          },
        },
        {
          "source" = {
            "root" = "ecspect.target.endpoint_observation",
            "descend" = ecspect_shared_100,
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_76,
            "descend" = [
              ecspect_shared_71,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_76,
            "descend" = [
              ecspect_shared_71,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_76,
            "descend" = [
              ecspect_shared_71,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_76,
            "descend" = [
              ecspect_shared_71,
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
              ecspect_shared_71,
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
              ecspect_shared_71,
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
              ecspect_shared_71,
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
              ecspect_shared_71,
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
              ecspect_shared_106,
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
              ecspect_shared_71,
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
              ecspect_shared_71,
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
              ecspect_shared_71,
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
              ecspect_shared_71,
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
              ecspect_shared_106,
              {
                "field" = "creator_user_ref",
              },
            ],
          },
        },
        {
          "source" = ecspect_shared_83,
        },
        {
          "source" = ecspect_shared_82,
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = {
              "cases" = ["resource", "databucket"],
            },
            "descend" = ecspect_shared_97,
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = "resource",
            "descend" = ecspect_shared_98,
          },
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "resource_details",
            "descend" = ecspect_shared_97,
          },
        },
        {
          "source" = {
            "root" = "cloud.target",
            "variant" = "resource_details",
            "descend" = ecspect_shared_98,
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
          "source" = ecspect_shared_81,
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
              ecspect_shared_101,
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
              ecspect_shared_101,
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
              ecspect_shared_101,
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
          "source" = ecspect_shared_80,
        },
        {
          "source" = {
            "root" = "event.ecspect.actor_observation",
            "descend" = [
              {
                "field" = "user",
              },
              ecspect_shared_102,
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
              ecspect_shared_102,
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
              ecspect_shared_102,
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
  "record_references" = {
    "source_user_root_result_user_ref" = {
      "source" = ecspect_shared_83,
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "result_user",
      },
      "within" = ecspect_shared_79,
    },
    "source_user_root_updated_user_ref" = {
      "source" = ecspect_shared_82,
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "updated_user",
      },
      "within" = ecspect_shared_79,
    },
    "source_process_user_native_user_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = ecspect_shared_64,
    },
    "source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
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
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_43,
      "within" = ecspect_shared_54,
    },
    "source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_41,
      "within" = ecspect_shared_52,
    },
    "source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_20,
    },
    "source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_40,
      "within" = ecspect_shared_51,
    },
    "source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_27,
    },
    "source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_38,
      "within" = ecspect_shared_27,
    },
    "source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_26,
    },
    "source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_37,
      "within" = ecspect_shared_26,
    },
    "source_process_user_native_user_account_identity_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_34,
      "within" = ecspect_shared_66,
    },
    "source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_47,
      "within" = ecspect_shared_53,
    },
    "source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_36,
      "within" = ecspect_shared_55,
    },
    # Observed user names and identifiers remain native related.user values.
    "source_process_user_observed_identifiers_directory_employee_uid_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_employee_uid_ref"}]},
      target = ecspect_shared_92,
    },
    "source_process_user_observed_identifiers_directory_distinguished_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_distinguished_name_ref"}]},
      target = ecspect_shared_92,
    },
    "source_process_user_observed_identifiers_directory_display_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_display_name_ref"}]},
      target = ecspect_shared_92,
    },
    "source_process_user_observed_identifiers_directory_email_refs" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "directory_email_refs"}]},
      target = ecspect_shared_103,
    },
    "source_process_user_observed_identifiers_full_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "full_name_ref"}]},
      target = ecspect_shared_92,
    },
    "source_process_user_observed_identifiers_display_name_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "display_name_ref"}]},
      target = ecspect_shared_92,
    },
    "source_process_user_observed_identifiers_email_ref" = {
      source = {root = "event.ecspect.user_source_observation", descend = [{field = "user", variant = "observed_identifiers"}, {field = "email_ref"}]},
      target = ecspect_shared_103,
    },
    "source_process_user_observed_identifiers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_78,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_46,
    },
    "source_process_user_observed_identifiers_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_78,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_46,
    },
    "source_process_user_observed_identifiers_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_78,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_63,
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
          ecspect_shared_78,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_46,
    },
    "source_process_user_observed_identifiers_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_78,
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
      "target" = ecspect_shared_105,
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
      "target" = ecspect_shared_105,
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
      "target" = ecspect_shared_77,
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
      "target" = ecspect_shared_77,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_89,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_84,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_94,
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_25,
    },
    "source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_20,
    },
    "source_process_user_native_user_owner_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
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
          ecspect_shared_24,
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
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_alternate_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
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
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_numeric_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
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
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_72,
        "value_type" = "string",
      },
      "within" = ecspect_shared_54,
    },
    "source_process_user_native_user_type_kind_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_45,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["user", "admin", "system", "service"],
        },
      },
      "within" = ecspect_shared_27,
    },
    "source_process_user_native_user_type_label_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_45,
        "value_type" = "string",
      },
      "within" = ecspect_shared_27,
    },
    "source_process_user_native_user_risk_level_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_44,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["info", "low", "medium", "high", "critical"],
        },
      },
      "within" = ecspect_shared_26,
    },
    "source_process_user_native_user_risk_label_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_44,
        "value_type" = "string",
      },
      "within" = ecspect_shared_26,
    },
    "source_process_user_native_user_permissions_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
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
      "within" = ecspect_shared_55,
    },
    "source_process_user_native_user_domain_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_68,
        "value_type" = "string",
      },
      "within" = ecspect_shared_52,
    },
    "source_process_user_native_user_email_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_39,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_20,
    },
    "source_process_user_native_user_full_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_65,
        "value_type" = "string",
      },
      "within" = ecspect_shared_51,
    },
    "source_process_user_native_user_display_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_42,
        "value_type" = "string",
      },
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_groups_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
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
        "descend" = ecspect_shared_70,
      },
      "within" = ecspect_shared_53,
    },
    "source_process_user_directory_employee_uid_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_89,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_distinguished_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_84,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_display_name_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_94,
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_42,
        "value_type" = "string",
      },
      "within" = ecspect_shared_25,
    },
    "source_process_user_directory_email_refs_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.changes",
        "descend" = ecspect_shared_39,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_20,
    },
    "source_process_user_native_user_owner_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_63,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_63,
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
          ecspect_shared_50,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_alternate_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_numeric_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_28,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_28,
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
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_88,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_88,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_72,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_72,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_54,
    },
    "source_process_user_native_user_domain_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_86,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_86,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_68,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_68,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_52,
    },
    "source_process_user_native_user_email_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_6,
      "within" = ecspect_shared_20,
    },
    "source_process_user_native_user_full_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_85,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_85,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_65,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_65,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_51,
    },
    "source_process_user_native_user_groups_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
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
        "descend" = ecspect_shared_87,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_87,
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_70,
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_70,
          },
        ],
      },
      "within" = ecspect_shared_53,
    },
    "source_process_user_directory_employee_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          ecspect_shared_89,
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_distinguished_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          ecspect_shared_84,
        ],
      },
      "target" = ecspect_shared_2,
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_email_refs_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_50,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_6,
      "within" = ecspect_shared_20,
    },
    "source_user_root_original_user_ref" = {
      "source" = ecspect_shared_81,
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "original_user",
      },
      "within" = ecspect_shared_79,
    },
    "source_process_user_native_user_owner_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "source_process_user_native_user_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_alternate_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_numeric_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_3,
    },
    "source_process_user_native_user_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_61,
      "within" = ecspect_shared_54,
    },
    "source_process_user_native_user_domain_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_59,
      "within" = ecspect_shared_52,
    },
    "source_process_user_native_user_email_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
      "within" = ecspect_shared_20,
    },
    "source_process_user_native_user_full_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_57,
      "within" = ecspect_shared_51,
    },
    "source_process_user_native_user_display_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_25,
    },
    "source_process_user_native_user_type_kind_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
      "within" = ecspect_shared_27,
    },
    "source_process_user_native_user_type_label_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_45,
        "value_type" = "string",
      },
      "within" = ecspect_shared_27,
    },
    "source_process_user_native_user_risk_level_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_29,
      "within" = ecspect_shared_26,
    },
    "source_process_user_native_user_risk_label_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_44,
        "value_type" = "string",
      },
      "within" = ecspect_shared_26,
    },
    "source_process_user_native_user_account_identity_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_48,
      "within" = ecspect_shared_66,
    },
    "source_process_user_native_user_groups_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_69,
      "within" = ecspect_shared_53,
    },
    "source_process_user_native_user_permissions_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_49,
      "within" = ecspect_shared_55,
    },
    "source_process_user_directory_employee_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          ecspect_shared_89,
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_distinguished_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          ecspect_shared_84,
        ],
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "source_process_user_directory_display_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          ecspect_shared_94,
        ],
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_25,
    },
    "source_process_user_directory_email_refs_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_9,
      "within" = ecspect_shared_20,
    },
    "source_user_proxy_owner_parent" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "proxy_owner",
        "descend" = ecspect_shared_104,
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
          ecspect_shared_16,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = ecspect_shared_64,
    },
    "manager_source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "manager_source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "manager_source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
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
      "within" = ecspect_shared_3,
    },
    "manager_source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_43,
      "within" = ecspect_shared_54,
    },
    "manager_source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_41,
      "within" = ecspect_shared_52,
    },
    "manager_source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_20,
    },
    "manager_source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_40,
      "within" = ecspect_shared_51,
    },
    "manager_source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_25,
    },
    "manager_source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_27,
    },
    "manager_source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_38,
      "within" = ecspect_shared_27,
    },
    "manager_source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_26,
    },
    "manager_source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = ecspect_shared_37,
      "within" = ecspect_shared_26,
    },
    "manager_source_process_user_native_user_account_identity_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_34,
      "within" = ecspect_shared_66,
    },
    "manager_source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_47,
      "within" = ecspect_shared_53,
    },
    "manager_source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_36,
      "within" = ecspect_shared_55,
    },
    "manager_source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_89,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "manager_source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_84,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_3,
    },
    "manager_source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_94,
        ],
      },
      "target" = ecspect_shared_8,
      "within" = ecspect_shared_25,
    },
    "manager_source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_20,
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
      "within" = ecspect_shared_79,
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
              "descend" = ecspect_shared_63,
            },
            {
              "root" = "destination",
              "descend" = ecspect_shared_63,
            },
            {
              "root" = "client.user",
            },
            {
              "root" = "server.user",
            },
          ],
        },
        "target" = ecspect_shared_64,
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
          ecspect_shared_16,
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
            "descend" = ecspect_shared_99,
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_99,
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
    "requested_identifier_source_process_user_observed_identifiers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "desired_uid_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_46,
    },
    "requested_identifier_source_process_user_observed_identifiers_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "desired_alternate_uid_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_46,
    },
    "requested_identifier_source_process_user_observed_identifiers_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "desired_numeric_uid_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_63,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
    },
    "requested_identifier_source_process_user_observed_identifiers_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "desired_name_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_46,
    },
    "requested_profile_source_process_user_native_user_owner_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "user_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "requested_profile_source_process_user_native_user_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "uid_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "requested_profile_source_process_user_native_user_alternate_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "requested_profile_source_process_user_native_user_numeric_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_3,
    },
    "requested_profile_source_process_user_native_user_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "name_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_61,
      "within" = ecspect_shared_54,
    },
    "requested_profile_source_process_user_native_user_domain_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "domain_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_59,
      "within" = ecspect_shared_52,
    },
    "requested_profile_source_process_user_native_user_email_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "email_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_9,
      "within" = ecspect_shared_20,
    },
    "requested_profile_source_process_user_native_user_full_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "full_name_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_57,
      "within" = ecspect_shared_51,
    },
    "requested_profile_source_process_user_native_user_display_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "display_name_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_25,
    },
    "requested_profile_source_process_user_native_user_type_kind_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "type_kind_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_30,
      "within" = ecspect_shared_27,
    },
    "requested_profile_source_process_user_native_user_type_label_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "type_label_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_45,
        "value_type" = "string",
      },
      "within" = ecspect_shared_27,
    },
    "requested_profile_source_process_user_native_user_risk_level_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "risk_level_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_29,
      "within" = ecspect_shared_26,
    },
    "requested_profile_source_process_user_native_user_risk_label_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "risk_label_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_44,
        "value_type" = "string",
      },
      "within" = ecspect_shared_26,
    },
    "requested_profile_source_process_user_native_user_account_identity_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "account_identity_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_48,
      "within" = ecspect_shared_66,
    },
    "requested_profile_source_process_user_native_user_groups_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_69,
      "within" = ecspect_shared_53,
    },
    "requested_profile_source_process_user_native_user_permissions_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_49,
      "within" = ecspect_shared_55,
    },
    "requested_profile_source_process_user_directory_employee_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_89,
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "requested_profile_source_process_user_directory_distinguished_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_84,
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_5,
      "within" = ecspect_shared_3,
    },
    "requested_profile_source_process_user_directory_display_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_94,
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_25,
    },
    "requested_profile_source_process_user_directory_email_refs_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "directory_email_refs",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_9,
      "within" = ecspect_shared_20,
    },
    "source_intended_updated_user" = {
      "source" = ecspect_shared_80,
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "intended_updated_user",
      },
      "within" = ecspect_shared_79,
    },
    "source_intended_updated_user_parent" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "intended_updated_user",
        "descend" = ecspect_shared_104,
      },
      "target" = {
        "root" = "event.ecspect.user_relationships",
      },
    },
    "requested_profile_desired_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "intended_updated_user",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "desired_group_refs",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "variant" = "requested_user_group",
      },
      "within" = {
        "kind" = "target_ancestor_reference",
        "field" = "ecspect.group.intended_user_ref",
        "depth" = 1,
      },
    },
    "source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
      "within" = ecspect_shared_62,
    },
    "source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_96,
        ],
      },
      "target" = ecspect_shared_18,
      "within" = ecspect_shared_60,
    },
    "source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_95,
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_58,
    },
    "source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_23,
          ecspect_shared_91,
        ],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_56,
    },
    "source_process_user_native_user_risk_static_score_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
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
      "within" = ecspect_shared_62,
    },
    "source_process_user_native_user_risk_calculated_score_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_96,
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
      "within" = ecspect_shared_60,
    },
    "source_process_user_native_user_risk_static_score_norm_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_95,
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
      "within" = ecspect_shared_58,
    },
    "source_process_user_native_user_risk_calculated_score_norm_ref_changed_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_24,
          ecspect_shared_91,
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
      "within" = ecspect_shared_56,
    },
    "source_process_user_native_user_risk_static_score_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_35,
      "within" = ecspect_shared_62,
    },
    "source_process_user_native_user_risk_calculated_score_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          ecspect_shared_96,
        ],
      },
      "target" = ecspect_shared_33,
      "within" = ecspect_shared_60,
    },
    "source_process_user_native_user_risk_static_score_norm_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          ecspect_shared_95,
        ],
      },
      "target" = ecspect_shared_32,
      "within" = ecspect_shared_58,
    },
    "source_process_user_native_user_risk_calculated_score_norm_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_14,
          ecspect_shared_91,
        ],
      },
      "target" = ecspect_shared_31,
      "within" = ecspect_shared_56,
    },
    "manager_source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
      "within" = ecspect_shared_62,
    },
    "manager_source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_96,
        ],
      },
      "target" = ecspect_shared_18,
      "within" = ecspect_shared_60,
    },
    "manager_source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_95,
        ],
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_58,
    },
    "manager_source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_16,
          ecspect_shared_91,
        ],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_56,
    },
    "requested_profile_source_process_user_native_user_risk_static_score_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "risk_static_score_ref",
          },
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_35,
      "within" = ecspect_shared_62,
    },
    "requested_profile_source_process_user_native_user_risk_calculated_score_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_96,
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_33,
      "within" = ecspect_shared_60,
    },
    "requested_profile_source_process_user_native_user_risk_static_score_norm_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_95,
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_32,
      "within" = ecspect_shared_58,
    },
    "requested_profile_source_process_user_native_user_risk_calculated_score_norm_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_91,
        ],
        "variant" = "intended_updated_user",
      },
      "target" = ecspect_shared_31,
      "within" = ecspect_shared_56,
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
      "within" = ecspect_shared_79,
    },
  },
}
