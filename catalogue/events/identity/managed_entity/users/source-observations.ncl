({
  ecspect_shared_0 = {"forbidden"=["user.directory_supervision_ref","profile_directory_manager_ref","requested_manager_ref","profile_mixed_manager_ref","user.current"],"fields"={"user.uid_ref"={"cardinality"="scalar"},"user.name_ref"={"cardinality"="scalar"},"user.account"={"cardinality"="scalar","fields"={"identity_layout"={"cardinality"="scalar"}}},"user.account_identity_ref"={"cardinality"="scalar"}},"any_of"=[["user.uid_ref"],["user.name_ref"],["user.account"],["user.account_identity_ref"]]},
  ecspect_shared_1 = {"user.uid_ref"={"cardinality"="scalar"},"user.name_ref"={"cardinality"="scalar"},"user.account"={"cardinality"="scalar","fields"={"identity_layout"={"cardinality"="scalar"}}},"user.account_identity_ref"={"cardinality"="scalar"}},
  ecspect_shared_2 = {"alternatives"=[{"descend"=[{"field"="id"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="id"}],"root"="user.effective","value_type"="string"}],"root"="user.id","value_type"="string"},
  ecspect_shared_3 = {"root"="user.id","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="id"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="id"}],"value_type"="string"}]},
  ecspect_shared_4 = {"cardinality"="scalar","fields"={"identity_layout"={"cardinality"="scalar"}}},
  ecspect_shared_5 = {"root"="source","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string","alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string"},{"root"="client.user","descend"=[{"field"="id"}],"value_type"="string"},{"root"="server.user","descend"=[{"field"="id"}],"value_type"="string"}]},
  ecspect_shared_6 = [{"field"="id"}],
  ecspect_shared_7 = {"root"="user.email","value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="user.target","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="user.effective","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]},
  ecspect_shared_8 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="id"},
  ecspect_shared_9 = [["user.uid_ref"],["user.name_ref"],["user.account"],["user.account_identity_ref"]],
  ecspect_shared_10 = {"root"="source","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="client.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="server.user","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]},
  ecspect_shared_11 = {"field"="user","variant"="target_snapshot"},
  ecspect_shared_12 = {"root"="user.entity.display_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.display_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.display_name"}],"value_type"="string"}]},
  ecspect_shared_13 = {"field"="user","variant"="manager_user"},
  ecspect_shared_14 = {"root"="user","alternatives"=[{"root"="user.target"},{"root"="user.effective"},{"root"="source","descend"=[{"field"="user"}]},{"root"="destination","descend"=[{"field"="user"}]},{"root"="client.user"},{"root"="server.user"}]},
  ecspect_shared_15 = {"field"="user","variant"="native_user"},
  ecspect_shared_16 = {"alternatives"=[{"descend"=[{"field"="entity.display_name"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="entity.display_name"}],"root"="user.effective","value_type"="string"}],"root"="user.entity.display_name","value_type"="string"},
  ecspect_shared_17 = {"alternatives"=[{"descend"=[{"field"="risk.static_level"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="risk.static_level"}],"root"="user.effective","value_type"="string"}],"root"="user.risk.static_level","value_type"="string"},
  ecspect_shared_18 = {"alternatives"=[{"descend"=[{"field"="entity.sub_type"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="entity.sub_type"}],"root"="user.effective","value_type"="string"}],"root"="user.entity.sub_type","value_type"="string"},
  ecspect_shared_19 = {"fields"={"groups"={"cardinality"="array","fields"={"group_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array"}}}},"forbidden"=["directory_manager_relation_ref","directory_supervision_ref","desired_uid_ref","desired_alternate_uid_ref","desired_numeric_uid_ref","desired_name_ref","desired_domain","desired_email","desired_full_name","desired_display_name","desired_type_kind","desired_type_label","desired_risk_level","desired_risk_label","desired_risk_score","desired_risk_score_decimal","desired_group_refs","current","desired_uid","desired_alternate_uid","desired_numeric_uid","desired_name","desired_unmapped_type_code","desired_unmapped_risk_code","desired_mfa_device_assigned","desired_phone_number","desired_forward_address","desired_credential_uid","requested_account","requested_directory","requested_organization","requested_groups","requested_programmatic_credentials"]},
  ecspect_shared_20 = {"cardinality"="scalar"},
  ecspect_shared_21 = {"root"="user.risk.static_level","value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}},{"root"="user.effective","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}}]},
  ecspect_shared_22 = {"root"="user.target","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},
  ecspect_shared_23 = {"root"="user.entity.sub_type","value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}},{"root"="user.effective","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}}]},
  ecspect_shared_24 = [{"field"="entity.display_name"}],
  ecspect_shared_25 = {"root"="user.risk.calculated_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]},
  ecspect_shared_26 = {"root"="user.risk.static_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]},
  ecspect_shared_27 = [{"field"="risk.static_level"}],
  ecspect_shared_28 = {"root"="user.risk.calculated_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]},
  ecspect_shared_29 = {"root"="user.risk.static_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}},{"root"="user.effective","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]},
  ecspect_shared_30 = {"cardinality"="array","fields"={"group_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array"}}},
  ecspect_shared_31 = [{"field"="entity.sub_type"}],
  ecspect_shared_32 = {"field"="user","variant"="changed_user"},
  ecspect_shared_33 = {"user.binding"={"cardinality"="scalar","required"=true,"allowed_values"=["prospective_profile"]},"user.current.binding"={"cardinality"="scalar","allowed_values"=["native_user","observed_identifiers","endpoint_user","target_snapshot"]},"user.current.user_ref"={"cardinality"="scalar"},"profile_directory_manager_ref"={"cardinality"="scalar"},"requested_manager_ref"={"cardinality"="scalar"},"profile_mixed_manager_ref"={"cardinality"="scalar"}},
  ecspect_shared_34 = [{"field"="user"},{"field"="id"}],
  ecspect_shared_35 = [{"field"="email"}],
  ecspect_shared_36 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="email"},
  ecspect_shared_37 = {"cardinality"="scalar","required"=true},
  ecspect_shared_38 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.display_name"},
  ecspect_shared_39 = {"root"="user.ecspect.account.identity_layout","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"}]},
  ecspect_shared_40 = {"root"="user.entity.attributes.permissions","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"}]},
  ecspect_shared_41 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_level"},
  ecspect_shared_42 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.sub_type"},
  ecspect_shared_43 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string"},
  ecspect_shared_44 = {"root"="user","alternatives"=[{"root"="user.target"},{"root"="user.effective"}]},
  ecspect_shared_45 = {"root"="user.full_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="full_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="full_name"}],"value_type"="string"}]},
  ecspect_shared_46 = {"root"="user.domain","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="domain"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="domain"}],"value_type"="string"}]},
  ecspect_shared_47 = {"root"="user.name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="name"}],"value_type"="string"}]},
  ecspect_shared_48 = {"alternatives"=[{"descend"=[{"field"="name"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="name"}],"root"="user.effective","value_type"="string"}],"root"="user.name","value_type"="string"},
  ecspect_shared_49 = [{"field"="user"}],
  ecspect_shared_50 = {"root"="user.group","alternatives"=[{"root"="user.target","descend"=[{"field"="group"}]},{"root"="user.effective","descend"=[{"field"="group"}]}]},
  ecspect_shared_51 = {"field"="user","variant"="observed_identifiers"},
  ecspect_shared_52 = {"field"="user","variant"="endpoint_user"},
  ecspect_shared_53 = [{"field"="name"}],
  ecspect_shared_54 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="full_name"},
  ecspect_shared_55 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="domain"},
  ecspect_shared_56 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="group"},
  ecspect_shared_57 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="name"},
  ecspect_shared_58 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.attributes.permissions"},
  ecspect_shared_59 = [{"field"="full_name"}],
  ecspect_shared_60 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score_norm"},
  ecspect_shared_61 = {"allowed_values"=["info","low","medium","high","critical"]},
  ecspect_shared_62 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score_norm"},
  ecspect_shared_63 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.calculated_score"},
  ecspect_shared_64 = [{"field"="domain"}],
  ecspect_shared_65 = [{"field"="entity.attributes.permissions"}],
  ecspect_shared_66 = [{"field"="group"}],
  ecspect_shared_67 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_score"},
  ecspect_shared_68 = {"cardinality"="scalar","lexical"="ocsf_datetime"},
  ecspect_shared_69 = [{"field"="risk.calculated_score_norm"}],
  ecspect_shared_70 = {"allowed_values"=["user","admin","system","service"]},
  ecspect_shared_71 = [{"field"="risk.static_score_norm"}],
  ecspect_shared_72 = {"field"="ecspect.user_sources"},
  ecspect_shared_73 = [{"field"="risk.calculated_score"}],
  ecspect_shared_74 = [{"field"="risk.static_score"}],
  ecspect_shared_75 = {"field"="directory_distinguished_name_ref"},
  ecspect_shared_76 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="ecspect.account.identity_layout"},
  ecspect_shared_77 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]},
  ecspect_shared_78 = {"cases"=["infected_file","source_file","related_file"],"untagged"=true},
  ecspect_shared_79 = {"profile_directory_manager_ref"=[["user.current.user_ref"]],"profile_mixed_manager_ref"=[["user.current.user_ref"]]},
  ecspect_shared_80 = {"field"="directory_employee_uid_ref"},
  ecspect_shared_81 = {"cardinality"="array"},
  ecspect_shared_82 = [{"field"="parent_ref"}],
  ecspect_shared_83 = {"kind"="target_reference","field"="parent_ref"},
  ecspect_shared_84 = {"field"="directory_display_name_ref"},
  ecspect_shared_85 = {"root"="event.ecspect.managed_entity.updated","descend"=[{"field"="desired_device"}]},
  ecspect_shared_86 = [{"field"="user"},{"field"="full_name"}],
  ecspect_shared_87 = [{"field"="user"},{"field"="domain"}],
  ecspect_shared_88 = [{"field"="user"},{"field"="group"}],
  ecspect_shared_89 = [{"field"="user"},{"field"="name"}],
  ecspect_shared_90 = ["profile_directory_manager_ref","requested_manager_ref","profile_mixed_manager_ref","user.current","directory_manager_ref","related_manager_ref","user.directory_manager_relation_ref","user.current.directory_manager_relation_ref"],
  ecspect_shared_91 = {"cardinality"="scalar","lexical"="json_number"},
  ecspect_shared_92 = {"root"="event.ecspect.user_source_observation","variant"={"cases"=["requested_device_owner_profile","intended_updated_user"]}},
  ecspect_shared_93 = [{"field"="user_ref"}],
  ecspect_shared_94 = [{"field"="entity.relationships.supervises.user"}],
  ecspect_shared_95 = {"cardinality"="array","max_items"=0},
  ecspect_shared_96 = {"cases"=["requested_device_owner_profile","intended_updated_user"]},
  ecspect_shared_97 = {"field"="risk_calculated_score_norm_ref"},
  ecspect_shared_98 = [{"field"="ecspect.user_sources.resource_owner_ref"}],
  ecspect_shared_99 = [{"field"="ecspect.user_sources.resource_user_ref"}],
  ecspect_shared_100 = {"field"="risk_static_score_norm_ref"},
  ecspect_shared_101 = {"field"="directory_manager_ref"},
  ecspect_shared_102 = {"field"="risk_calculated_score_ref"},
  ecspect_shared_103 = ["native_user","observed_identifiers","endpoint_user","target_snapshot"],
  ecspect_shared_104 = {"field"="risk_static_score_ref"},
  ecspect_shared_105 = [{"field"="owner_user_ref"}],
  ecspect_shared_106 = {"root"="event.ecspect.user_source_observation","variant"="directory_manager"},
  ecspect_shared_107 = {"field"="related_manager_ref"},
  ecspect_shared_108 = {"root"="entity.target","variant"="credential"},
  ecspect_shared_109 = {"field"="ecspect.indicator"},
  ecspect_shared_110 = ["user.current.directory_supervision_ref","directory_manager_ref"],
  ecspect_compaction_result = (
let actual_location_component = import "../../../../library/actual-directory-location.ncl" in
let role_cases = import "../../../../library/owned-user-identity-selection.ncl" in
let associations_component = import "requested-associations.ncl" in
let directory_component = import "requested-directory.ncl" in
let accounts_component = import "requested-accounts.ncl" in
let c = import "../../../../library/composition.ncl" in
let profile_component = import "requested-profile.ncl" in
{
  "fields" = {
    "event.ecspect.user_source_observation" = {
      "cardinality" = "array",
      "fields" = {
        "context" = ecspect_shared_37,
        "user" = {
          "cardinality" = "scalar",
          "fields" = c.fields { actual = {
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
              "allowed_values" = ["native_user", "observed_identifiers", "changed_user", "endpoint_user", "target_snapshot", "manager_user", "prospective_profile"],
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
                      "organization_ref" = ecspect_shared_37,
                    },
                    "forbidden" = ["cloud_account_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_account" = {
                    "fields" = {
                      "cloud_account_ref" = ecspect_shared_37,
                    },
                    "forbidden" = ["organization_ref", "cloud_project_ref"],
                  },
                  "associated_cloud_project" = {
                    "fields" = {
                      "cloud_project_ref" = ecspect_shared_37,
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
                "created_time_dt" = ecspect_shared_68,
                "deleted_time_dt" = ecspect_shared_68,
                "department" = {
                  "cardinality" = "scalar",
                },
                "given_name" = {
                  "cardinality" = "scalar",
                },
                "hire_time_dt" = ecspect_shared_68,
                "job_title" = {
                  "cardinality" = "scalar",
                },
                "labels" = {
                  "cardinality" = "array",
                },
                "last_login_time_dt" = ecspect_shared_68,
                "leave_time_dt" = ecspect_shared_68,
                "modified_time_dt" = ecspect_shared_68,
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
                    "key" = ecspect_shared_37,
                    "value" = ecspect_shared_20,
                    "values" = ecspect_shared_81,
                  },
                  "any_of" = [
                    ["value"],
                    ["values"],
                  ],
                },
                "common_name" = {
                  "cardinality" = "scalar",
                },
                "location_observation" = actual_location_component.body,
                "location" = {
                  "cardinality" = "scalar",
                  "fields" = {
                    "location_provider" = ecspect_shared_20,
                    "is_on_premises" = ecspect_shared_20,
                    "isp_name" = ecspect_shared_20,
                    "geodetic_altitude" = ecspect_shared_20,
                    "pressure_altitude" = ecspect_shared_20,
                    "geodetic_vertical_accuracy" = ecspect_shared_20,
                    "horizontal_accuracy" = ecspect_shared_20,
                    "partial_coordinates" = {
                      "cardinality" = "scalar",
                      "fields" = {
                        "latitude" = ecspect_shared_91,
                        "longitude" = ecspect_shared_91,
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
              "not_together" = actual_location_component.source_slot_exclusions.directory,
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
          }, profile = profile_component.fields, accounts = accounts_component.fields, directory = directory_component.fields, associations = associations_component.fields, },
          "variant" = {
            "field" = "binding",
            "required" = true,
            "cases" = {
              "native_user" = ecspect_shared_19,
              "observed_identifiers" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_37,
                      "privilege_refs" = ecspect_shared_95,
                    },
                  },
                  "directory_email_refs" = ecspect_shared_81,
                },
                "forbidden" = ["user_ref", "domain_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "account_identity_ref", "directory_manager_relation_ref", "directory_supervision_ref", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs", "current", "desired_uid", "desired_alternate_uid", "desired_numeric_uid", "desired_name", "desired_unmapped_type_code", "desired_unmapped_risk_code", "desired_mfa_device_assigned", "desired_phone_number", "desired_forward_address", "desired_credential_uid", "requested_account", "requested_directory", "requested_organization", "requested_groups", "requested_programmatic_credentials"],
              },
              "changed_user" = {
                "fields" = {
                  "groups" = ecspect_shared_30,
                },
                "forbidden" = ["account_identity_ref", "directory_manager_relation_ref", "directory_supervision_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs", "current", "desired_uid", "desired_alternate_uid", "desired_numeric_uid", "desired_name", "desired_unmapped_type_code", "desired_unmapped_risk_code", "desired_mfa_device_assigned", "desired_phone_number", "desired_forward_address", "desired_credential_uid", "requested_account", "requested_directory", "requested_organization", "requested_groups", "requested_programmatic_credentials"],
              },
              "endpoint_user" = {
                "fields" = {
                  "groups" = {
                    "cardinality" = "array",
                    "fields" = {
                      "group_ref" = ecspect_shared_37,
                      "privilege_refs" = ecspect_shared_95,
                    },
                  },
                },
                "forbidden" = ["account_identity_ref", "directory_manager_relation_ref", "display_name_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "directory_display_name_ref", "directory_supervision_ref", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs", "current", "desired_uid", "desired_alternate_uid", "desired_numeric_uid", "desired_name", "desired_unmapped_type_code", "desired_unmapped_risk_code", "desired_mfa_device_assigned", "desired_phone_number", "desired_forward_address", "desired_credential_uid", "requested_account", "requested_directory", "requested_organization", "requested_groups", "requested_programmatic_credentials"],
              },
              "target_snapshot" = ecspect_shared_19,
              "manager_user" = {
                "fields" = {
                  "groups" = ecspect_shared_30,
                  "directory_supervision_ref" = ecspect_shared_37,
                },
                "forbidden" = ["directory_manager_relation_ref", "desired_uid_ref", "desired_alternate_uid_ref", "desired_numeric_uid_ref", "desired_name_ref", "desired_domain", "desired_email", "desired_full_name", "desired_display_name", "desired_type_kind", "desired_type_label", "desired_risk_level", "desired_risk_label", "desired_risk_score", "desired_risk_score_decimal", "desired_group_refs", "current", "desired_uid", "desired_alternate_uid", "desired_numeric_uid", "desired_name", "desired_unmapped_type_code", "desired_unmapped_risk_code", "desired_mfa_device_assigned", "desired_phone_number", "desired_forward_address", "desired_credential_uid", "requested_account", "requested_directory", "requested_organization", "requested_groups", "requested_programmatic_credentials"],
              },
              "prospective_profile" = {
                "forbidden" = ["uid_ref", "alternate_uid_ref", "numeric_uid_ref", "name_ref", "domain_ref", "email_ref", "full_name_ref", "display_name_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "account_identity_ref", "user_ref", "directory_employee_uid_ref", "directory_distinguished_name_ref", "directory_display_name_ref", "directory_manager_relation_ref", "directory_supervision_ref", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref", "groups", "directory_email_refs", "unmapped_type_code", "unmapped_risk_code"],
              },
            },
          },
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
        "parent_ref" = ecspect_shared_37,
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
          "resource_owner" = ecspect_shared_0,
          "resource_user" = ecspect_shared_0,
          "bucket_owner" = ecspect_shared_0,
          "managed_entity_user" = ecspect_shared_0,
          "application_owner" = ecspect_shared_0,
          "proxy_owner" = ecspect_shared_0,
          "directory_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ["manager_user"],
                "required" = true,
              },
              "user.directory_supervision_ref" = ecspect_shared_37,
              "user.uid_ref" = {
                "cardinality" = "scalar",
              },
              "user.name_ref" = {
                "cardinality" = "scalar",
              },
              "user.account" = ecspect_shared_4,
              "user.account_identity_ref" = {
                "cardinality" = "scalar",
              },
            },
            "forbidden" = ecspect_shared_90,
            "any_of" = ecspect_shared_9,
          },
          "related_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ["observed_identifiers"],
                "required" = true,
              },
              "user.uid_ref" = {
                "cardinality" = "scalar",
              },
              "user.name_ref" = {
                "cardinality" = "scalar",
              },
              "user.account" = ecspect_shared_4,
              "user.account_identity_ref" = {
                "cardinality" = "scalar",
              },
            },
            "forbidden" = ecspect_shared_90,
            "any_of" = ecspect_shared_9,
          },
          "requested_device_owner" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "required" = true,
                "allowed_values" = ecspect_shared_103,
              },
              "user.uid_ref" = {
                "cardinality" = "scalar",
              },
              "user.name_ref" = {
                "cardinality" = "scalar",
              },
              "user.account" = ecspect_shared_4,
              "user.account_identity_ref" = {
                "cardinality" = "scalar",
              },
            },
            "forbidden" = ["user.directory_supervision_ref", "profile_directory_manager_ref", "requested_manager_ref", "profile_mixed_manager_ref", "user.current"],
            "any_of" = ecspect_shared_9,
          },
          "intended_updated_user" = {
            "fields" = ecspect_shared_33,
            "forbidden" = ecspect_shared_110,
            "dependent_any_of" = ecspect_shared_79,
            "variant" = {
              "field" = "user.binding",
              "required" = true,
              "cases" = {
                "prospective_profile" = profile_component.row_case,
              },
            },
          },
          "requested_device_owner_profile" = {
            "fields" = ecspect_shared_33,
            "forbidden" = ecspect_shared_110,
            "dependent_any_of" = ecspect_shared_79,
            "variant" = {
              "field" = "user.binding",
              "required" = true,
              "cases" = {
                "prospective_profile" = profile_component.row_case,
              },
            },
          },
          "requested_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "required" = true,
                "allowed_values" = ["native_user", "observed_identifiers", "endpoint_user", "target_snapshot", "prospective_profile"],
              },
              "user.current.binding" = {
                "cardinality" = "scalar",
                "allowed_values" = ecspect_shared_103,
              },
            },
            "forbidden" = ["user.current.directory_supervision_ref", "directory_manager_ref", "profile_directory_manager_ref", "related_manager_ref", "requested_manager_ref", "profile_mixed_manager_ref", "user.directory_manager_relation_ref", "user.current.directory_manager_relation_ref"],
            "variant" = {
              "field" = "user.binding",
              "required" = true,
              "cases" = {
                "prospective_profile" = profile_component.row_case,
                "native_user" = {
                  "fields" = ecspect_shared_1,
                  "any_of" = ecspect_shared_9,
                },
                "observed_identifiers" = {
                  "fields" = ecspect_shared_1,
                  "any_of" = ecspect_shared_9,
                },
                "endpoint_user" = {
                  "fields" = ecspect_shared_1,
                  "any_of" = ecspect_shared_9,
                },
                "target_snapshot" = {
                  "fields" = ecspect_shared_1,
                  "any_of" = ecspect_shared_9,
                },
              },
            },
          },
          "mixed_directory_manager" = {
            "fields" = {
              "user.binding" = {
                "cardinality" = "scalar",
                "required" = true,
                "allowed_values" = ["prospective_profile"],
              },
              "user.current.binding" = {
                "cardinality" = "scalar",
                "required" = true,
                "allowed_values" = ["manager_user"],
              },
            },
            "forbidden" = ["directory_manager_ref", "profile_directory_manager_ref", "related_manager_ref", "requested_manager_ref", "profile_mixed_manager_ref", "user.directory_manager_relation_ref", "user.current.directory_manager_relation_ref"],
            "variant" = {
              "field" = "user.binding",
              "required" = true,
              "cases" = {
                "prospective_profile" = profile_component.row_case,
              },
            },
          },
        },
      },
      "not_together" = [
        ["related_manager_ref", "directory_manager_ref"],
      ],
      "presence" = {
        "cases" = ["directory_manager", "related_manager", "requested_manager", "mixed_directory_manager"],
        "max_occurrences" = 1,
      },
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
          "cases" = ["device_owner", "endpoint_owner", "file_accessor", "file_creator", "file_modifier", "file_owner", "osint_creator", "resource_owner", "resource_user", "bucket_owner", "managed_entity_user", "intended_updated_user", "application_owner", "proxy_owner", "directory_manager", "related_manager", "requested_device_owner", "requested_device_owner_profile", "requested_manager", "mixed_directory_manager"],
        },
      },
      "roots" = [
        {
          "source" = {
            "root" = "ecspect.target.host_observation",
            "descend" = ecspect_shared_105,
          },
        },
        {
          "source" = {
            "root" = "ecspect.target.endpoint_observation",
            "descend" = ecspect_shared_105,
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_78,
            "descend" = [
              ecspect_shared_72,
              {
                "field" = "owner_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_78,
            "descend" = [
              ecspect_shared_72,
              {
                "field" = "accessor_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_78,
            "descend" = [
              ecspect_shared_72,
              {
                "field" = "creator_ref",
              },
            ],
          },
        },
        {
          "source" = {
            "root" = "file",
            "variant" = ecspect_shared_78,
            "descend" = [
              ecspect_shared_72,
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
              ecspect_shared_72,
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
              ecspect_shared_72,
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
              ecspect_shared_72,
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
              ecspect_shared_72,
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
              ecspect_shared_109,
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
              ecspect_shared_72,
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
              ecspect_shared_72,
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
              ecspect_shared_72,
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
              ecspect_shared_72,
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
              ecspect_shared_109,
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
            "descend" = ecspect_shared_98,
          },
        },
        {
          "source" = {
            "root" = "entity.target",
            "variant" = "resource",
            "descend" = ecspect_shared_99,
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
            "variant" = "resource_details",
            "descend" = ecspect_shared_99,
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
            "root" = "event.ecspect.managed_entity.original",
            "descend" = ecspect_shared_93,
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.managed_entity.result",
            "descend" = ecspect_shared_93,
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.managed_entity.updated",
            "descend" = ecspect_shared_93,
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
          "source" = {
            "root" = "event.ecspect.actor_observation",
            "descend" = [
              {
                "field" = "user",
              },
              ecspect_shared_107,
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
              ecspect_shared_107,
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
              ecspect_shared_107,
            ],
          },
        },
        {
          "source" = {
            "root" = "event.ecspect.managed_entity.updated",
            "descend" = [
              {
                "field" = "desired_device",
              },
              {
                "field" = "owner_user_ref",
              },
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
        "profile_directory_manager_ref" = {
          "variant" = "directory_manager",
        },
        "requested_manager_ref" = {
          "variant" = "requested_manager",
        },
        "profile_mixed_manager_ref" = {
          "variant" = "mixed_directory_manager",
        },
      },
    },
  },
  "record_references" = c.fields { actual_location = actual_location_component.record_references, legacy = {
      "source_process_user_native_user_owner" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "user_ref",
            },
          ],
        },
        "target" = ecspect_shared_44,
      },
      "source_process_user_native_user_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_alternate_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "alternate_uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_numeric_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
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
              "descend" = ecspect_shared_6,
              "value_type" = "string",
              "predicates" = {
                "lexical" = "long_decimal",
              },
            },
            {
              "root" = "user.effective",
              "descend" = ecspect_shared_6,
              "value_type" = "string",
              "predicates" = {
                "lexical" = "long_decimal",
              },
            },
          ],
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "name_ref",
            },
          ],
        },
        "target" = ecspect_shared_47,
        "within" = ecspect_shared_57,
      },
      "source_process_user_native_user_domain_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "domain_ref",
            },
          ],
        },
        "target" = ecspect_shared_46,
        "within" = ecspect_shared_55,
      },
      "source_process_user_native_user_email_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "email_ref",
            },
          ],
        },
        "target" = ecspect_shared_7,
        "within" = ecspect_shared_36,
      },
      "source_process_user_native_user_full_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "full_name_ref",
            },
          ],
        },
        "target" = ecspect_shared_45,
        "within" = ecspect_shared_54,
      },
      "source_process_user_native_user_display_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "display_name_ref",
            },
          ],
        },
        "target" = ecspect_shared_12,
        "within" = ecspect_shared_38,
      },
      "source_process_user_native_user_type_kind_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "type_kind_ref",
            },
          ],
        },
        "target" = ecspect_shared_23,
        "within" = ecspect_shared_42,
      },
      "source_process_user_native_user_type_label_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "type_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.entity.sub_type",
          "value_type" = "string",
          "alternatives" = [
            {
              "root" = "user.target",
              "descend" = ecspect_shared_31,
              "value_type" = "string",
            },
            {
              "root" = "user.effective",
              "descend" = ecspect_shared_31,
              "value_type" = "string",
            },
          ],
        },
        "within" = ecspect_shared_42,
      },
      "source_process_user_native_user_risk_level_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "risk_level_ref",
            },
          ],
        },
        "target" = ecspect_shared_21,
        "within" = ecspect_shared_41,
      },
      "source_process_user_native_user_risk_label_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "risk_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.risk.static_level",
          "value_type" = "string",
          "alternatives" = [
            {
              "root" = "user.target",
              "descend" = ecspect_shared_27,
              "value_type" = "string",
            },
            {
              "root" = "user.effective",
              "descend" = ecspect_shared_27,
              "value_type" = "string",
            },
          ],
        },
        "within" = ecspect_shared_41,
      },
      "source_process_user_native_user_account_identity_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "account_identity_ref",
            },
          ],
        },
        "target" = ecspect_shared_39,
        "within" = ecspect_shared_76,
      },
      "source_process_user_native_user_groups" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "groups",
            },
            {
              "field" = "group_ref",
            },
          ],
        },
        "target" = ecspect_shared_50,
        "within" = ecspect_shared_56,
      },
      "source_process_user_native_user_permissions" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "groups",
            },
            {
              "field" = "privilege_refs",
            },
          ],
        },
        "target" = ecspect_shared_40,
        "within" = ecspect_shared_58,
      },
    # LDAP names and identifiers observed in the event need no native user role.
    "source_process_user_observed_identifiers_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_51, {
          "field" = "directory_employee_uid_ref",
        }],
      },
      "target" = ecspect_shared_43,
    },
    "source_process_user_observed_identifiers_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_51, ecspect_shared_75],
      },
      "target" = ecspect_shared_43,
    },
    "source_process_user_observed_identifiers_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_51, {
          "field" = "directory_display_name_ref",
        }],
      },
      "target" = ecspect_shared_43,
    },
    "source_process_user_observed_identifiers_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [ecspect_shared_51, {
          "field" = "directory_email_refs",
        }],
      },
      "target" = {
        "root" = "related",
        "descend" = [{
          "field" = "user",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
    },
      "source_process_user_observed_identifiers_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_51,
            {
              "field" = "uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_43,
      },
      "source_process_user_observed_identifiers_alternate_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_51,
            {
              "field" = "alternate_uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_43,
      },
      "source_process_user_observed_identifiers_numeric_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_51,
            {
              "field" = "numeric_uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "related",
          "descend" = ecspect_shared_49,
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
            ecspect_shared_51,
            {
              "field" = "name_ref",
            },
          ],
        },
        "target" = ecspect_shared_43,
      },
    "source_process_user_observed_identifiers_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_51,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_43,
    },
    "source_process_user_observed_identifiers_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_51,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_43,
    },
    "source_process_user_observed_identifiers_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_51,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_49,
        "value_type" = "string",
        "predicates" = {"lexical" = "ocsf_email"},
      },
    },
      "source_process_user_observed_identifiers_groups" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_51,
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
        "target" = ecspect_shared_108,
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
        "target" = ecspect_shared_108,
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
            ecspect_shared_15,
            ecspect_shared_80,
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_distinguished_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            ecspect_shared_75,
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_display_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            ecspect_shared_84,
          ],
        },
        "target" = ecspect_shared_12,
        "within" = ecspect_shared_38,
      },
      "source_process_user_directory_email_refs" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            {
              "field" = "directory_email_refs",
            },
          ],
        },
        "target" = ecspect_shared_7,
        "within" = ecspect_shared_36,
      },
      "source_process_user_native_user_owner_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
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
            ecspect_shared_32,
            {
              "field" = "uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_alternate_uid_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "alternate_uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_numeric_uid_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "numeric_uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
          "predicates" = {
            "lexical" = "long_decimal",
          },
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_name_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "name_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_53,
          "value_type" = "string",
        },
        "within" = ecspect_shared_57,
      },
      "source_process_user_native_user_type_kind_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "type_kind_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_31,
          "value_type" = "string",
          "predicates" = ecspect_shared_70,
        },
        "within" = ecspect_shared_42,
      },
      "source_process_user_native_user_type_label_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "type_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_31,
          "value_type" = "string",
        },
        "within" = ecspect_shared_42,
      },
      "source_process_user_native_user_risk_level_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "risk_level_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_27,
          "value_type" = "string",
          "predicates" = ecspect_shared_61,
        },
        "within" = ecspect_shared_41,
      },
      "source_process_user_native_user_risk_label_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "risk_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_27,
          "value_type" = "string",
        },
        "within" = ecspect_shared_41,
      },
      "source_process_user_native_user_permissions_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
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
          "descend" = ecspect_shared_65,
          "value_type" = "string",
        },
        "within" = ecspect_shared_58,
      },
      "source_process_user_native_user_domain_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "domain_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_64,
          "value_type" = "string",
        },
        "within" = ecspect_shared_55,
      },
      "source_process_user_native_user_email_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "email_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_35,
          "value_type" = "string",
          "predicates" = {
            "lexical" = "ocsf_email",
          },
        },
        "within" = ecspect_shared_36,
      },
      "source_process_user_native_user_full_name_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "full_name_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_59,
          "value_type" = "string",
        },
        "within" = ecspect_shared_54,
      },
      "source_process_user_native_user_display_name_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "display_name_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_24,
          "value_type" = "string",
        },
        "within" = ecspect_shared_38,
      },
      "source_process_user_native_user_groups_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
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
          "descend" = ecspect_shared_66,
        },
        "within" = ecspect_shared_56,
      },
      "source_process_user_directory_employee_uid_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            ecspect_shared_80,
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_distinguished_name_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            ecspect_shared_75,
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_display_name_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            ecspect_shared_84,
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_24,
          "value_type" = "string",
        },
        "within" = ecspect_shared_38,
      },
      "source_process_user_directory_email_refs_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            {
              "field" = "directory_email_refs",
            },
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_35,
          "value_type" = "string",
          "predicates" = {
            "lexical" = "ocsf_email",
          },
        },
        "within" = ecspect_shared_36,
      },
      "source_process_user_native_user_owner_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "user_ref",
            },
          ],
        },
        "target" = {
          "root" = "source",
          "descend" = ecspect_shared_49,
          "alternatives" = [
            {
              "root" = "destination",
              "descend" = ecspect_shared_49,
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
            ecspect_shared_52,
            {
              "field" = "uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_5,
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_alternate_uid_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "alternate_uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_5,
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_numeric_uid_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "numeric_uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "source",
          "descend" = ecspect_shared_34,
          "value_type" = "string",
          "predicates" = {
            "lexical" = "long_decimal",
          },
          "alternatives" = [
            {
              "root" = "destination",
              "descend" = ecspect_shared_34,
              "value_type" = "string",
              "predicates" = {
                "lexical" = "long_decimal",
              },
            },
            {
              "root" = "client.user",
              "descend" = ecspect_shared_6,
              "value_type" = "string",
              "predicates" = {
                "lexical" = "long_decimal",
              },
            },
            {
              "root" = "server.user",
              "descend" = ecspect_shared_6,
              "value_type" = "string",
              "predicates" = {
                "lexical" = "long_decimal",
              },
            },
          ],
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_name_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "name_ref",
            },
          ],
        },
        "target" = {
          "root" = "source",
          "descend" = ecspect_shared_89,
          "value_type" = "string",
          "alternatives" = [
            {
              "root" = "destination",
              "descend" = ecspect_shared_89,
              "value_type" = "string",
            },
            {
              "root" = "client.user",
              "descend" = ecspect_shared_53,
              "value_type" = "string",
            },
            {
              "root" = "server.user",
              "descend" = ecspect_shared_53,
              "value_type" = "string",
            },
          ],
        },
        "within" = ecspect_shared_57,
      },
      "source_process_user_native_user_domain_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "domain_ref",
            },
          ],
        },
        "target" = {
          "root" = "source",
          "descend" = ecspect_shared_87,
          "value_type" = "string",
          "alternatives" = [
            {
              "root" = "destination",
              "descend" = ecspect_shared_87,
              "value_type" = "string",
            },
            {
              "root" = "client.user",
              "descend" = ecspect_shared_64,
              "value_type" = "string",
            },
            {
              "root" = "server.user",
              "descend" = ecspect_shared_64,
              "value_type" = "string",
            },
          ],
        },
        "within" = ecspect_shared_55,
      },
      "source_process_user_native_user_email_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "email_ref",
            },
          ],
        },
        "target" = ecspect_shared_10,
        "within" = ecspect_shared_36,
      },
      "source_process_user_native_user_full_name_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "full_name_ref",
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
              "descend" = ecspect_shared_59,
              "value_type" = "string",
            },
            {
              "root" = "server.user",
              "descend" = ecspect_shared_59,
              "value_type" = "string",
            },
          ],
        },
        "within" = ecspect_shared_54,
      },
      "source_process_user_native_user_groups_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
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
          "descend" = ecspect_shared_88,
          "alternatives" = [
            {
              "root" = "destination",
              "descend" = ecspect_shared_88,
            },
            {
              "root" = "client.user",
              "descend" = ecspect_shared_66,
            },
            {
              "root" = "server.user",
              "descend" = ecspect_shared_66,
            },
          ],
        },
        "within" = ecspect_shared_56,
      },
      "source_process_user_directory_employee_uid_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            ecspect_shared_80,
          ],
        },
        "target" = ecspect_shared_5,
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_distinguished_name_ref_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            ecspect_shared_75,
          ],
        },
        "target" = ecspect_shared_5,
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_email_refs_endpoint_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_52,
            {
              "field" = "directory_email_refs",
            },
          ],
        },
        "target" = ecspect_shared_10,
        "within" = ecspect_shared_36,
      },
      "source_process_user_native_user_owner_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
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
            ecspect_shared_11,
            {
              "field" = "uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_alternate_uid_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "alternate_uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_numeric_uid_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "numeric_uid_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
          "predicates" = {
            "lexical" = "long_decimal",
          },
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_native_user_name_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "name_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_53,
          "value_type" = "string",
        },
        "within" = ecspect_shared_57,
      },
      "source_process_user_native_user_domain_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "domain_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_64,
          "value_type" = "string",
        },
        "within" = ecspect_shared_55,
      },
      "source_process_user_native_user_email_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "email_ref",
            },
          ],
        },
        "target" = ecspect_shared_22,
        "within" = ecspect_shared_36,
      },
      "source_process_user_native_user_full_name_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "full_name_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_59,
          "value_type" = "string",
        },
        "within" = ecspect_shared_54,
      },
      "source_process_user_native_user_display_name_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "display_name_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_24,
          "value_type" = "string",
        },
        "within" = ecspect_shared_38,
      },
      "source_process_user_native_user_type_kind_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "type_kind_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_31,
          "value_type" = "string",
          "predicates" = ecspect_shared_70,
        },
        "within" = ecspect_shared_42,
      },
      "source_process_user_native_user_type_label_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "type_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_31,
          "value_type" = "string",
        },
        "within" = ecspect_shared_42,
      },
      "source_process_user_native_user_risk_level_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "risk_level_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_27,
          "value_type" = "string",
          "predicates" = ecspect_shared_61,
        },
        "within" = ecspect_shared_41,
      },
      "source_process_user_native_user_risk_label_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "risk_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_27,
          "value_type" = "string",
        },
        "within" = ecspect_shared_41,
      },
      "source_process_user_native_user_account_identity_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "account_identity_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = [
            {
              "field" = "ecspect.account.identity_layout",
            },
          ],
          "value_type" = "string",
        },
        "within" = ecspect_shared_76,
      },
      "source_process_user_native_user_groups_target_snapshot" = {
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
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_66,
        },
        "within" = ecspect_shared_56,
      },
      "source_process_user_native_user_permissions_target_snapshot" = {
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
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_65,
          "value_type" = "string",
        },
        "within" = ecspect_shared_58,
      },
      "source_process_user_directory_employee_uid_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            ecspect_shared_80,
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_distinguished_name_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            ecspect_shared_75,
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_6,
          "value_type" = "string",
        },
        "within" = ecspect_shared_8,
      },
      "source_process_user_directory_display_name_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            ecspect_shared_84,
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_24,
          "value_type" = "string",
        },
        "within" = ecspect_shared_38,
      },
      "source_process_user_directory_email_refs_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            {
              "field" = "directory_email_refs",
            },
          ],
        },
        "target" = ecspect_shared_22,
        "within" = ecspect_shared_36,
      },
      "source_user_proxy_owner_parent" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = "proxy_owner",
          "descend" = ecspect_shared_82,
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
            ecspect_shared_13,
            {
              "field" = "user_ref",
            },
          ],
        },
        "target" = ecspect_shared_44,
      },
      "manager_source_process_user_native_user_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "manager_source_process_user_native_user_alternate_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "alternate_uid_ref",
            },
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "manager_source_process_user_native_user_numeric_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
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
              "descend" = ecspect_shared_6,
              "value_type" = "string",
              "predicates" = {
                "lexical" = "long_decimal",
              },
            },
            {
              "root" = "user.effective",
              "descend" = ecspect_shared_6,
              "value_type" = "string",
              "predicates" = {
                "lexical" = "long_decimal",
              },
            },
          ],
        },
        "within" = ecspect_shared_8,
      },
      "manager_source_process_user_native_user_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "name_ref",
            },
          ],
        },
        "target" = ecspect_shared_47,
        "within" = ecspect_shared_57,
      },
      "manager_source_process_user_native_user_domain_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "domain_ref",
            },
          ],
        },
        "target" = ecspect_shared_46,
        "within" = ecspect_shared_55,
      },
      "manager_source_process_user_native_user_email_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "email_ref",
            },
          ],
        },
        "target" = ecspect_shared_7,
        "within" = ecspect_shared_36,
      },
      "manager_source_process_user_native_user_full_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "full_name_ref",
            },
          ],
        },
        "target" = ecspect_shared_45,
        "within" = ecspect_shared_54,
      },
      "manager_source_process_user_native_user_display_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "display_name_ref",
            },
          ],
        },
        "target" = ecspect_shared_12,
        "within" = ecspect_shared_38,
      },
      "manager_source_process_user_native_user_type_kind_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "type_kind_ref",
            },
          ],
        },
        "target" = ecspect_shared_23,
        "within" = ecspect_shared_42,
      },
      "manager_source_process_user_native_user_type_label_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "type_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.entity.sub_type",
          "value_type" = "string",
          "alternatives" = [
            {
              "root" = "user.target",
              "descend" = ecspect_shared_31,
              "value_type" = "string",
            },
            {
              "root" = "user.effective",
              "descend" = ecspect_shared_31,
              "value_type" = "string",
            },
          ],
        },
        "within" = ecspect_shared_42,
      },
      "manager_source_process_user_native_user_risk_level_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "risk_level_ref",
            },
          ],
        },
        "target" = ecspect_shared_21,
        "within" = ecspect_shared_41,
      },
      "manager_source_process_user_native_user_risk_label_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "risk_label_ref",
            },
          ],
        },
        "target" = {
          "root" = "user.risk.static_level",
          "value_type" = "string",
          "alternatives" = [
            {
              "root" = "user.target",
              "descend" = ecspect_shared_27,
              "value_type" = "string",
            },
            {
              "root" = "user.effective",
              "descend" = ecspect_shared_27,
              "value_type" = "string",
            },
          ],
        },
        "within" = ecspect_shared_41,
      },
      "manager_source_process_user_native_user_account_identity_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "account_identity_ref",
            },
          ],
        },
        "target" = ecspect_shared_39,
        "within" = ecspect_shared_76,
      },
      "manager_source_process_user_native_user_groups" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "groups",
            },
            {
              "field" = "group_ref",
            },
          ],
        },
        "target" = ecspect_shared_50,
        "within" = ecspect_shared_56,
      },
      "manager_source_process_user_native_user_permissions" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "groups",
            },
            {
              "field" = "privilege_refs",
            },
          ],
        },
        "target" = ecspect_shared_40,
        "within" = ecspect_shared_58,
      },
      "manager_source_process_user_directory_employee_uid_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            ecspect_shared_80,
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "manager_source_process_user_directory_distinguished_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            ecspect_shared_75,
          ],
        },
        "target" = ecspect_shared_3,
        "within" = ecspect_shared_8,
      },
      "manager_source_process_user_directory_display_name_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            ecspect_shared_84,
          ],
        },
        "target" = ecspect_shared_12,
        "within" = ecspect_shared_38,
      },
      "manager_source_process_user_directory_email_refs" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            {
              "field" = "directory_email_refs",
            },
          ],
        },
        "target" = ecspect_shared_7,
        "within" = ecspect_shared_36,
      },
      "source_user_directory_manager" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_101,
          ],
        },
        "target" = ecspect_shared_106,
        "within" = ecspect_shared_83,
        "mirror" = {
          "source_reference" = "user.user_ref",
          "target_reference" = "user.user_ref",
          "source" = ecspect_shared_14,
          "target" = ecspect_shared_44,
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
            ecspect_shared_13,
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
              "descend" = ecspect_shared_94,
            },
            {
              "root" = "user.effective",
              "descend" = ecspect_shared_94,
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
            ecspect_shared_15,
            ecspect_shared_104,
          ],
        },
        "target" = ecspect_shared_29,
        "within" = ecspect_shared_67,
      },
      "source_process_user_native_user_risk_calculated_score_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            ecspect_shared_102,
          ],
        },
        "target" = ecspect_shared_28,
        "within" = ecspect_shared_63,
      },
      "source_process_user_native_user_risk_static_score_norm_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            ecspect_shared_100,
          ],
        },
        "target" = ecspect_shared_26,
        "within" = ecspect_shared_62,
      },
      "source_process_user_native_user_risk_calculated_score_norm_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_15,
            ecspect_shared_97,
          ],
        },
        "target" = ecspect_shared_25,
        "within" = ecspect_shared_60,
      },
      "source_process_user_native_user_risk_static_score_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            ecspect_shared_104,
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_74,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_67,
      },
      "source_process_user_native_user_risk_calculated_score_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            ecspect_shared_102,
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_73,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_63,
      },
      "source_process_user_native_user_risk_static_score_norm_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            ecspect_shared_100,
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_71,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_62,
      },
      "source_process_user_native_user_risk_calculated_score_norm_ref_changed_user" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_32,
            ecspect_shared_97,
          ],
        },
        "target" = {
          "root" = "user.changes",
          "descend" = ecspect_shared_69,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_60,
      },
      "source_process_user_native_user_risk_static_score_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            ecspect_shared_104,
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_74,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_67,
      },
      "source_process_user_native_user_risk_calculated_score_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            ecspect_shared_102,
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_73,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_63,
      },
      "source_process_user_native_user_risk_static_score_norm_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            ecspect_shared_100,
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_71,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_62,
      },
      "source_process_user_native_user_risk_calculated_score_norm_ref_target_snapshot" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_11,
            ecspect_shared_97,
          ],
        },
        "target" = {
          "root" = "user.target",
          "descend" = ecspect_shared_69,
          "value_type" = "number",
          "predicates" = {
            "numeric" = "exact_float32_integer",
          },
        },
        "within" = ecspect_shared_60,
      },
      "manager_source_process_user_native_user_risk_static_score_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            ecspect_shared_104,
          ],
        },
        "target" = ecspect_shared_29,
        "within" = ecspect_shared_67,
      },
      "manager_source_process_user_native_user_risk_calculated_score_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            ecspect_shared_102,
          ],
        },
        "target" = ecspect_shared_28,
        "within" = ecspect_shared_63,
      },
      "manager_source_process_user_native_user_risk_static_score_norm_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            ecspect_shared_100,
          ],
        },
        "target" = ecspect_shared_26,
        "within" = ecspect_shared_62,
      },
      "manager_source_process_user_native_user_risk_calculated_score_norm_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "descend" = [
            ecspect_shared_13,
            ecspect_shared_97,
          ],
        },
        "target" = ecspect_shared_25,
        "within" = ecspect_shared_60,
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
        "within" = ecspect_shared_83,
      },
      "source_user_requested_device_owner_parent" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = "requested_device_owner",
          "descend" = ecspect_shared_82,
        },
        "target" = ecspect_shared_85,
      },
    }, root = {
      "prospective_owner_parent" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = "requested_device_owner_profile",
          "descend" = ecspect_shared_82,
        },
        "target" = ecspect_shared_85,
      },
      "prospective_profile_directory_manager_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = ecspect_shared_96,
          "descend" = [
            {
              "field" = "profile_directory_manager_ref",
            },
          ],
        },
        "target" = ecspect_shared_106,
        "within" = ecspect_shared_83,
        "mirror" = {
          "source_reference" = "user.current.user_ref",
          "target_reference" = "user.user_ref",
          "source" = ecspect_shared_14,
          "target" = ecspect_shared_44,
          "field" = "entity.relationships.supervises.user",
          "fields" = ["id", "name", "domain", "email"],
          "projection_reference" = "user.directory_supervision_ref",
        },
      },
      "prospective_requested_manager_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = ecspect_shared_96,
          "descend" = [
            {
              "field" = "requested_manager_ref",
            },
          ],
        },
        "target" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = "requested_manager",
        },
        "within" = ecspect_shared_83,
      },
      "prospective_profile_mixed_manager_ref" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = ecspect_shared_96,
          "descend" = [
            {
              "field" = "profile_mixed_manager_ref",
            },
          ],
        },
        "target" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = "mixed_directory_manager",
        },
        "within" = ecspect_shared_83,
        "mirror" = {
          "source_reference" = "user.current.user_ref",
          "target_reference" = "user.current.user_ref",
          "source" = ecspect_shared_14,
          "target" = ecspect_shared_44,
          "field" = "entity.relationships.supervises.user",
          "fields" = ["id", "name", "domain", "email"],
          "projection_reference" = "user.current.directory_supervision_ref",
        },
      },
      "prospective_requested_manager_parent" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = "requested_manager",
          "descend" = ecspect_shared_82,
        },
        "target" = ecspect_shared_92,
      },
      "prospective_mixed_directory_manager_parent" = {
        "source" = {
          "root" = "event.ecspect.user_source_observation",
          "variant" = "mixed_directory_manager",
          "descend" = ecspect_shared_82,
        },
        "target" = ecspect_shared_92,
      },
    }, profile = profile_component.record_references, accounts = accounts_component.record_references, directory = directory_component.record_references, associations = associations_component.record_references,  selections = {
    "source_process_user_directory_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          ecspect_shared_84,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_16,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_display_name,
      },
    },
    "source_process_user_directory_display_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_84,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_24,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_display_name,
      },
    },
    "source_process_user_directory_distinguished_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          ecspect_shared_75,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "source_process_user_directory_distinguished_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_75,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_6,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "source_process_user_directory_employee_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          ecspect_shared_80,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_employee_uid,
      },
    },
    "source_process_user_directory_employee_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          ecspect_shared_80,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_6,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_employee_uid,
      },
    },
    "source_process_user_native_user_alternate_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "source_process_user_native_user_alternate_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_6,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "source_process_user_native_user_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "display_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_16,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_display_name,
      },
    },
    "source_process_user_native_user_display_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "display_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_24,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_display_name,
      },
    },
    "source_process_user_native_user_email_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "email_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "alternatives" = [
          {
            "descend" = ecspect_shared_35,
            "root" = "user.target",
            "value_type" = "string",
          },
          {
            "descend" = ecspect_shared_35,
            "root" = "user.effective",
            "value_type" = "string",
          },
        ],
        "root" = "user.email",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_primary_email,
      },
    },
    "source_process_user_native_user_email_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "email_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_35,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_primary_email,
      },
    },
    "source_process_user_native_user_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_48,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_name,
      },
    },
    "source_process_user_native_user_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_53,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_name,
      },
    },
    "source_process_user_native_user_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "source_process_user_native_user_numeric_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_6,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "source_process_user_native_user_risk_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "risk_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_17,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_label,
      },
    },
    "source_process_user_native_user_risk_label_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "risk_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_27,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_label,
      },
    },
    "source_process_user_native_user_risk_level_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "risk_level_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_17,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_level,
      },
    },
    "source_process_user_native_user_risk_level_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "risk_level_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_27,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_level,
      },
    },
    "source_process_user_native_user_type_kind_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "type_kind_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_18,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_kind,
      },
    },
    "source_process_user_native_user_type_kind_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "type_kind_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_31,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_kind,
      },
    },
    "source_process_user_native_user_type_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "type_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_18,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_label,
      },
    },
    "source_process_user_native_user_type_label_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "type_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_31,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_label,
      },
    },
    "source_process_user_native_user_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_15,
          {
            "field" = "uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_uid,
      },
    },
    "source_process_user_native_user_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_11,
          {
            "field" = "uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_6,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_uid,
      },
    },
    "manager_source_process_user_directory_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          ecspect_shared_84,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_16,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_display_name,
      },
    },
    "manager_source_process_user_directory_distinguished_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          ecspect_shared_75,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "manager_source_process_user_directory_employee_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          ecspect_shared_80,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.directory_employee_uid,
      },
    },
    "manager_source_process_user_native_user_alternate_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "manager_source_process_user_native_user_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "display_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_16,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_display_name,
      },
    },
    "manager_source_process_user_native_user_email_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "email_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "alternatives" = [
          {
            "descend" = ecspect_shared_35,
            "root" = "user.target",
            "value_type" = "string",
          },
          {
            "descend" = ecspect_shared_35,
            "root" = "user.effective",
            "value_type" = "string",
          },
        ],
        "root" = "user.email",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_primary_email,
      },
    },
    "manager_source_process_user_native_user_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_48,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_name,
      },
    },
    "manager_source_process_user_native_user_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "manager_source_process_user_native_user_risk_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "risk_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_17,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_label,
      },
    },
    "manager_source_process_user_native_user_risk_level_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "risk_level_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_17,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.risk_level,
      },
    },
    "manager_source_process_user_native_user_type_kind_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "type_kind_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_18,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_kind,
      },
    },
    "manager_source_process_user_native_user_type_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "type_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_18,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.type_label,
      },
    },
    "manager_source_process_user_native_user_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_13,
          {
            "field" = "uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 1,
        "cases" = role_cases.user_uid,
      },
    },
  }, },
}

  ),
}).ecspect_compaction_result
