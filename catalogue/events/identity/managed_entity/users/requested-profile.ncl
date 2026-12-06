let ecspect_shared_72 = {"root"="user.target","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_73 = {"root"="user.target","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_74 = {"root"="user.target","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_75 = {"root"="user.target","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}} in
let ecspect_shared_76 = {"root"="user.target","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"} in
let ecspect_shared_77 = {"root"="user.target","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"} in
let ecspect_shared_0 = {"field"="user","variant"="prospective_profile"} in
let ecspect_shared_1 = {"alternatives"=[{"descend"=[{"field"="id"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="id"}],"root"="user.effective","value_type"="string"}],"root"="user.id","value_type"="string"} in
let ecspect_shared_2 = {"alternatives"=[{"descend"=[{"field"="risk.static_level"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="risk.static_level"}],"root"="user.effective","value_type"="string"}],"root"="user.risk.static_level","value_type"="string"} in
let ecspect_shared_3 = {"alternatives"=[{"descend"=[{"field"="entity.sub_type"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="entity.sub_type"}],"root"="user.effective","value_type"="string"}],"root"="user.entity.sub_type","value_type"="string"} in
let ecspect_shared_4 = {"root"="user.id","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="id"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_5 = {"field"="current","variant"="target_snapshot"} in
let ecspect_shared_6 = {"field"="current","variant"="manager_user"} in
let ecspect_shared_7 = [{"field"="id"}] in
let ecspect_shared_8 = {"field"="current","variant"="native_user"} in
let ecspect_shared_9 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string"} in
let ecspect_shared_10 = {"root"="user.risk.static_level","value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}},{"root"="user.effective","descend"=[{"field"="risk.static_level"}],"value_type"="string","predicates"={"allowed_values"=["info","low","medium","high","critical"]}}]} in
let ecspect_shared_11 = {"root"="user.entity.sub_type","value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]},"alternatives"=[{"root"="user.target","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}},{"root"="user.effective","descend"=[{"field"="entity.sub_type"}],"value_type"="string","predicates"={"allowed_values"=["user","admin","system","service"]}}]} in
let ecspect_shared_12 = {"root"="user.risk.calculated_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[ecspect_shared_72,{"root"="user.effective","descend"=[{"field"="risk.calculated_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_13 = {"root"="user.risk.static_score_norm","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[ecspect_shared_73,{"root"="user.effective","descend"=[{"field"="risk.static_score_norm"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_14 = {"root"="user.risk.calculated_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[ecspect_shared_74,{"root"="user.effective","descend"=[{"field"="risk.calculated_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_15 = {"root"="user.risk.static_score","value_type"="number","predicates"={"numeric"="exact_float32_integer"},"alternatives"=[ecspect_shared_75,{"root"="user.effective","descend"=[{"field"="risk.static_score"}],"value_type"="number","predicates"={"numeric"="exact_float32_integer"}}]} in
let ecspect_shared_16 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="id"} in
let ecspect_shared_17 = [{"field"="risk.static_level"}] in
let ecspect_shared_18 = {"root"="user.email","value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="user.target","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="user.effective","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]} in
let ecspect_shared_19 = [{"field"="entity.sub_type"}] in
let ecspect_shared_20 = {"fields"={"groups"={"cardinality"="array","fields"={"group_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array"}}},"user_ref"={"cardinality"="scalar","required"=true}},"forbidden"=["directory_manager_relation_ref","directory_supervision_ref"]} in
let ecspect_shared_21 = {"root"="user.ecspect.account.identity_layout","value_type"="string","alternatives"=[ecspect_shared_76,{"root"="user.effective","descend"=[{"field"="ecspect.account.identity_layout"}],"value_type"="string"}]} in
let ecspect_shared_22 = {"root"="user.entity.attributes.permissions","value_type"="string","alternatives"=[ecspect_shared_77,{"root"="user.effective","descend"=[{"field"="entity.attributes.permissions"}],"value_type"="string"}]} in
let ecspect_shared_23 = {"alternatives"=[{"descend"=[{"field"="entity.display_name"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="entity.display_name"}],"root"="user.effective","value_type"="string"}],"root"="user.entity.display_name","value_type"="string"} in
let ecspect_shared_24 = {"root"="user.entity.display_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.display_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.display_name"}],"value_type"="string"}]} in
let ecspect_shared_25 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_26 = {"root"="user.full_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="full_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="full_name"}],"value_type"="string"}]} in
let ecspect_shared_27 = {"root"="user.domain","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="domain"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="domain"}],"value_type"="string"}]} in
let ecspect_shared_28 = {"alternatives"=[{"descend"=[{"field"="email"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="email"}],"root"="user.effective","value_type"="string"}],"root"="user.email","value_type"="string"} in
let ecspect_shared_29 = {"alternatives"=[{"descend"=[{"field"="name"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="name"}],"root"="user.effective","value_type"="string"}],"root"="user.name","value_type"="string"} in
let ecspect_shared_30 = {"root"="user.name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="name"}],"value_type"="string"}]} in
let ecspect_shared_31 = {"field"="current","variant"="observed_identifiers"} in
let ecspect_shared_32 = {"cardinality"="array","fields"={"key"={"cardinality"="scalar","required"=true,"min_length"=0},"value"={"cardinality"="scalar","min_length"=0},"values"={"cardinality"="array"}},"any_of"=[["value"],["values"]]} in
let ecspect_shared_33 = {"root"="user.group","alternatives"=[{"root"="user.target","descend"=[{"field"="group"}]},{"root"="user.effective","descend"=[{"field"="group"}]}]} in
let ecspect_shared_34 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="risk.static_level"} in
let ecspect_shared_35 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="entity.sub_type"} in
let ecspect_shared_36 = [{"field"="entity.display_name"}] in
let ecspect_shared_37 = [{"field"="user"}] in
let ecspect_shared_38 = [{"field"="user"},{"field"="id"}] in
let ecspect_shared_39 = [{"field"="email"}] in
let ecspect_shared_40 = [{"field"="name"}] in
let ecspect_shared_41 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_42 = {"field"="current","variant"="endpoint_user"} in
let ecspect_shared_43 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="full_name"} in
let ecspect_shared_44 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="domain"} in
let ecspect_shared_45 = [{"field"="full_name"}] in
let ecspect_shared_46 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="email"} in
let ecspect_shared_47 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="group"} in
let ecspect_shared_48 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="name"} in
let ecspect_shared_49 = [{"field"="domain"}] in
let ecspect_shared_50 = [{"field"="group"}] in
let ecspect_shared_51 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="ecspect.account.identity_layout"} in
let ecspect_shared_52 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="entity.attributes.permissions"} in
let ecspect_shared_53 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="risk.calculated_score_norm"} in
let ecspect_shared_54 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="risk.static_score_norm"} in
let ecspect_shared_55 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="risk.calculated_score"} in
let ecspect_shared_56 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="entity.display_name"} in
let ecspect_shared_57 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="risk.static_score"} in
let ecspect_shared_58 = {"root"="user","alternatives"=[{"root"="user.target"},{"root"="user.effective"}]} in
let ecspect_shared_59 = {"cardinality"="array","fields"={"state"={"cardinality"="scalar"}}} in
let ecspect_shared_60 = [{"field"="user"},{"field"="full_name"}] in
let ecspect_shared_61 = [{"field"="user"},{"field"="domain"}] in
let ecspect_shared_62 = [{"field"="user"},{"field"="email"}] in
let ecspect_shared_63 = [{"field"="user"},{"field"="group"}] in
let ecspect_shared_64 = [{"field"="user"},{"field"="name"}] in
let ecspect_shared_65 = [["user.current.uid_ref"],["user.desired_uid"],["user.desired_uid_ref"]] in
let ecspect_shared_66 = [{"field"="entity.relationships.supervises.user"}] in
let ecspect_shared_67 = {"cardinality"="array","max_items"=0} in
let ecspect_shared_68 = {"field"="risk_calculated_score_norm_ref"} in
let ecspect_shared_69 = [["current_uid_ref"],["desired_uid"]] in
let ecspect_shared_70 = {"field"="risk_static_score_norm_ref"} in
let ecspect_shared_71 = {"field"="risk_calculated_score_ref"} in
let actual_location_component = import "../../../../library/actual-directory-location.ncl" in
let role_cases = import "../../../../library/owned-user-identity-selection.ncl" in
let c = import "../../../../library/composition.ncl" in
let shared_profile = import "../../../../library/requested-user-profile.ncl" in
{
  "fields" = c.fields { legacy_values = shared_profile.legacy_fields, new_profile_values = shared_profile.new_profile_fields, current_holder = {current = {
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
        "unmapped_type_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
        "unmapped_risk_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [99],
        },
        "binding" = {
          "cardinality" = "scalar",
          "allowed_values" = ["native_user", "observed_identifiers", "endpoint_user", "target_snapshot", "manager_user"],
        },
        "group_refs" = {
          "cardinality" = "array",
        },
      },
      "variant" = {
        "field" = "binding",
        "required" = true,
        "cases" = {
          "native_user" = ecspect_shared_20,
          "observed_identifiers" = {
            "fields" = {
              "groups" = {
                "cardinality" = "array",
                "fields" = {
                  "group_ref" = ecspect_shared_25,
                  "privilege_refs" = ecspect_shared_67,
                },
              },
              "directory_email_refs" = {
                "cardinality" = "array",
              },
            },
            "forbidden" = ["user_ref", "domain_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "account_identity_ref", "directory_manager_relation_ref", "directory_supervision_ref", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
          },
          "endpoint_user" = {
            "fields" = {
              "groups" = {
                "cardinality" = "array",
                "fields" = {
                  "group_ref" = ecspect_shared_25,
                  "privilege_refs" = ecspect_shared_67,
                },
              },
              "user_ref" = ecspect_shared_25,
            },
            "forbidden" = ["account_identity_ref", "directory_manager_relation_ref", "display_name_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "directory_display_name_ref", "directory_supervision_ref", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
          },
          "target_snapshot" = ecspect_shared_20,
          "manager_user" = {
            "fields" = {
              "groups" = {
                "cardinality" = "array",
                "fields" = {
                  "group_ref" = ecspect_shared_25,
                  "privilege_refs" = {
                    "cardinality" = "array",
                  },
                },
              },
              "directory_supervision_ref" = ecspect_shared_25,
              "user_ref" = ecspect_shared_25,
            },
            "forbidden" = ["directory_manager_relation_ref"],
          },
        },
      },
      "not_together" = [
        ["type_kind_ref", "unmapped_type_code"],
        ["risk_level_ref", "unmapped_risk_code"],
        ["risk_static_score_ref", "risk_calculated_score_ref"],
        ["risk_static_score_ref", "risk_static_score_norm_ref"],
        ["risk_static_score_ref", "risk_calculated_score_norm_ref"],
        ["risk_calculated_score_ref", "risk_static_score_norm_ref"],
        ["risk_calculated_score_ref", "risk_calculated_score_norm_ref"],
        ["risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
      ],
    }}, },
  "minimum" = [
    ["current.uid_ref"],
    ["current.name_ref"],
    ["current.account_identity_ref"],
    ["account"],
    ["requested_account"],
    ["desired_uid"],
    ["desired_uid_ref"],
    ["desired_name"],
    ["desired_name_ref"],
  ],
  "row_case" = {
    "fields" = {
      "user.requested_directory.location" = {cardinality = "scalar"},
      "user.directory.location" = {cardinality = "scalar"},
      "user.directory.location_observation" = {cardinality = "scalar"},
      "user.requested_directory.given_name" = {
        "cardinality" = "scalar",
      },
      "user.desired_email" = {
        "cardinality" = "scalar",
      },
      "user.current.risk_level_ref" = {
        "cardinality" = "scalar",
      },
      "user.desired_name" = {
        "cardinality" = "scalar",
      },
      "user.directory.cost_center" = {
        "cardinality" = "scalar",
      },
      "user.directory.leave_time_millis" = {
        "cardinality" = "scalar",
      },
      "user.current.type_kind_ref" = {
        "cardinality" = "scalar",
      },
      "user.current.directory_employee_uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_organization.desired_uid" = {
        "cardinality" = "scalar",
      },
      "user.current.risk_static_score_norm_ref" = {
        "cardinality" = "scalar",
      },
      "user.directory.common_name" = {
        "cardinality" = "scalar",
      },
      "user.desired_phone_number" = {
        "cardinality" = "scalar",
      },
      "user.desired_display_name" = {
        "cardinality" = "scalar",
      },
      "user.current.risk_label_ref" = {
        "cardinality" = "scalar",
      },
      "user.phone_number" = {
        "cardinality" = "scalar",
      },
      "user.directory.tags" = {
        "cardinality" = "array",
        "fields" = {
          "key" = ecspect_shared_25,
        },
      },
      "user.directory.hire_time_millis" = {
        "cardinality" = "scalar",
      },
      "user.desired_full_name" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.hire_time" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.leave_time_dt" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.leave_time" = {
        "cardinality" = "scalar",
      },
      "user.current.domain_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.ldap_cn" = {
        "cardinality" = "scalar",
      },
      "user.current.directory_display_name_ref" = {
        "cardinality" = "scalar",
      },
      "user.desired_numeric_uid" = {
        "cardinality" = "scalar",
      },
      "user.desired_type_label" = {
        "cardinality" = "scalar",
      },
      "user.current.numeric_uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.cost_center" = {
        "cardinality" = "scalar",
      },
      "user.directory.surname" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_locked" = {
        "cardinality" = "scalar",
      },
      "user.directory.hire_time_dt" = {
        "cardinality" = "scalar",
      },
      "user.current.account_identity_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.job_title" = {
        "cardinality" = "scalar",
      },
      "user.current.directory_email_refs" = {
        "cardinality" = "array",
      },
      "user.requested_organization.desired_numeric_uid" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_disabled" = {
        "cardinality" = "scalar",
      },
      "user.current.alternate_uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_kind" = {
        "cardinality" = "scalar",
      },
      "user.organization_ref" = {
        "cardinality" = "scalar",
      },
      "user.current.uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.desired_domain" = {
        "cardinality" = "scalar",
      },
      "user.current.name_ref" = {
        "cardinality" = "scalar",
      },
      "user.current.risk_calculated_score_norm_ref" = {
        "cardinality" = "scalar",
      },
      "user.desired_risk_score" = {
        "cardinality" = "scalar",
      },
      "user.requested_organization" = {
        "cardinality" = "scalar",
        "fields" = {
          "current_organization_ref" = {
            "cardinality" = "scalar",
          },
        },
      },
      "user.current.risk_calculated_score_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_organization.desired_ou_uid" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.hire_time_dt" = {
        "cardinality" = "scalar",
      },
      "user.desired_uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.desired_risk_score_decimal" = {
        "cardinality" = "scalar",
      },
      "user.current.email_ref" = {
        "cardinality" = "scalar",
      },
      "user.current.type_label_ref" = {
        "cardinality" = "scalar",
      },
      "user.directory.labels" = {
        "cardinality" = "array",
      },
      "user.requested_directory.display_name" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.department" = {
        "cardinality" = "scalar",
      },
      "user.desired_risk_label" = {
        "cardinality" = "scalar",
      },
      "user.desired_credential_uid" = {
        "cardinality" = "scalar",
      },
      "user.current.unmapped_risk_code" = {
        "cardinality" = "scalar",
      },
      "user.desired_risk_level" = {
        "cardinality" = "scalar",
      },
      "user.programmatic_credential_refs" = {
        "cardinality" = "array",
      },
      "user.requested_groups" = {
        "cardinality" = "array",
        "fields" = {
          "state" = ecspect_shared_25,
          "current_group_observation_ref" = {
            "cardinality" = "scalar",
          },
          "existing_group_ref" = {
            "cardinality" = "scalar",
          },
          "requested_group" = {
            "cardinality" = "scalar",
            "fields" = {
              "current_native_ref" = {
                "cardinality" = "scalar",
              },
              "current_description_ref" = {
                "cardinality" = "scalar",
              },
              "desired_description" = ecspect_shared_41,
              "current_domain_ref" = {
                "cardinality" = "scalar",
              },
              "desired_domain" = ecspect_shared_41,
              "current_name_ref" = {
                "cardinality" = "scalar",
              },
              "desired_name" = ecspect_shared_41,
              "current_privileges_ref" = {
                "cardinality" = "scalar",
              },
              "desired_privileges" = {
                "cardinality" = "array",
              },
              "current_type_ref" = {
                "cardinality" = "scalar",
              },
              "desired_type" = ecspect_shared_41,
              "current_uid_ref" = {
                "cardinality" = "scalar",
              },
              "desired_uid" = ecspect_shared_41,
              "current_alternate_uid_ref" = {
                "cardinality" = "scalar",
              },
              "desired_alternate_uid" = ecspect_shared_41,
              "current_numeric_uid_ref" = {
                "cardinality" = "scalar",
              },
              "desired_numeric_uid" = {
                "cardinality" = "scalar",
              },
            },
            "any_of" = [
              ["current_uid_ref"],
              ["current_name_ref"],
              ["desired_uid"],
              ["desired_name"],
            ],
            "not_together" = [
              ["current_description_ref", "desired_description"],
              ["current_domain_ref", "desired_domain"],
              ["current_name_ref", "desired_name"],
              ["current_privileges_ref", "desired_privileges"],
              ["current_type_ref", "desired_type"],
              ["current_uid_ref", "desired_uid"],
              ["current_alternate_uid_ref", "desired_alternate_uid"],
              ["current_numeric_uid_ref", "desired_numeric_uid"],
            ],
            "dependent_any_of" = {
              "current_description_ref" = [
                ["current_native_ref"],
              ],
              "current_domain_ref" = [
                ["current_native_ref"],
              ],
              "current_name_ref" = [
                ["current_native_ref"],
              ],
              "current_privileges_ref" = [
                ["current_native_ref"],
              ],
              "current_type_ref" = [
                ["current_native_ref"],
              ],
              "current_uid_ref" = [
                ["current_native_ref"],
              ],
              "current_alternate_uid_ref" = [
                ["current_native_ref"],
              ],
              "current_numeric_uid_ref" = [
                ["current_native_ref", "current_uid_ref"],
                ["current_native_ref", "desired_uid"],
              ],
              "desired_numeric_uid" = ecspect_shared_69,
            },
          },
        },
        "variant" = {
          "field" = "state",
          "required" = true,
          "cases" = {
            "actual_membership" = {
              "fields" = {
                "current_group_observation_ref" = ecspect_shared_25,
              },
              "forbidden" = ["existing_group_ref", "requested_group"],
            },
            "intended_membership" = {
              "forbidden" = ["current_group_observation_ref"],
            },
          },
        },
        "one_of" = [
          ["current_group_observation_ref"],
          ["existing_group_ref"],
          ["requested_group"],
        ],
        "presence" = {
          "cases" = ["intended_membership"],
          "empty_array" = true,
        },
      },
      "user.requested_directory.employee_uid" = {
        "cardinality" = "scalar",
      },
      "user.desired_unmapped_risk_code" = {
        "cardinality" = "scalar",
      },
      "user.desired_alternate_uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.directory.department" = {
        "cardinality" = "scalar",
      },
      "user.desired_alternate_uid" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_on_premises_sync_enabled" = {
        "cardinality" = "scalar",
      },
      "user.directory.office_location" = {
        "cardinality" = "scalar",
      },
      "user.current.display_name_ref" = {
        "cardinality" = "scalar",
      },
      "user.credential_uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.email_addrs" = {
        "cardinality" = "array",
      },
      "user.desired_unmapped_type_code" = {
        "cardinality" = "scalar",
      },
      "user.requested_account" = {
        "cardinality" = "scalar",
        "fields" = {
          "current_binding" = {
            "cardinality" = "scalar",
          },
        },
      },
      "user.current.unmapped_type_code" = {
        "cardinality" = "scalar",
      },
      "user.desired_group_refs" = {
        "cardinality" = "array",
      },
      "user.desired_type_kind" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_labels" = {
        "cardinality" = "array",
      },
      "user.current.full_name_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.phone_number" = {
        "cardinality" = "scalar",
      },
      "user.directory.leave_time_dt" = {
        "cardinality" = "scalar",
      },
      "user.directory.given_name" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_uid" = {
        "cardinality" = "scalar",
      },
      "user.requested_organization.desired_name" = {
        "cardinality" = "scalar",
      },
      "user.desired_forward_address" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.tags" = ecspect_shared_32,
      "user.current.risk_static_score_ref" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_name" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.ldap_dn" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.office_location" = {
        "cardinality" = "scalar",
      },
      "user.requested_directory.surname" = {
        "cardinality" = "scalar",
      },
      "user.requested_organization.desired_ou_name" = {
        "cardinality" = "scalar",
      },
      "user.requested_programmatic_credentials" = {
        "cardinality" = "array",
        "fields" = {
          "actual_credential_ref" = {
            "cardinality" = "scalar",
          },
          "requested_credential" = {
            "cardinality" = "scalar",
            "fields" = {
              "current_native_ref" = {
                "cardinality" = "scalar",
              },
              "current_uid_ref" = {
                "cardinality" = "scalar",
              },
              "current_type_ref" = {
                "cardinality" = "scalar",
              },
              "current_last_used_time_ref" = {
                "cardinality" = "scalar",
              },
              "current_last_used_time_dt_ref" = {
                "cardinality" = "scalar",
              },
              "desired_uid" = ecspect_shared_41,
              "desired_type" = ecspect_shared_41,
            },
            "any_of" = ecspect_shared_69,
            "not_together" = [
              ["current_uid_ref", "desired_uid"],
              ["current_type_ref", "desired_type"],
            ],
            "dependent_any_of" = {
              "current_uid_ref" = [
                ["current_native_ref"],
              ],
              "current_type_ref" = [
                ["current_native_ref"],
              ],
              "current_last_used_time_ref" = [
                ["current_native_ref"],
              ],
              "current_last_used_time_dt_ref" = [
                ["current_native_ref"],
              ],
            },
            "forbidden" = ["last_used_time", "last_used_time_dt", "desired_last_used_time", "desired_last_used_time_dt"],
          },
          "state" = {
            "cardinality" = "scalar",
            "required" = true,
            "allowed_values" = ["actual", "intended"],
          },
        },
        "one_of" = [
          ["actual_credential_ref"],
          ["requested_credential"],
        ],
        "variant" = {
          "field" = "state",
          "required" = true,
          "cases" = {
            "actual" = {
              "forbidden" = ["requested_credential.desired_uid", "requested_credential.desired_type"],
            },
            "intended" = {
              "fields" = {
                "requested_credential.desired_uid" = {
                  "cardinality" = "scalar",
                },
                "requested_credential.desired_type" = {
                  "cardinality" = "scalar",
                },
              },
              "any_of" = [
                ["requested_credential.desired_uid"],
                ["requested_credential.desired_type"],
              ],
              "forbidden" = ["actual_credential_ref"],
            },
          },
        },
        "presence" = {
          "cases" = ["intended"],
          "empty_array" = true,
        },
      },
      "user.requested_directory.labels" = {
        "cardinality" = "array",
      },
      "user.forward_address" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_type_label" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_numeric_uid" = {
        "cardinality" = "scalar",
      },
      "user.mfa_device_assigned" = {
        "cardinality" = "scalar",
      },
      "user.desired_numeric_uid_ref" = {
        "cardinality" = "scalar",
      },
      "user.desired_name_ref" = {
        "cardinality" = "scalar",
      },
      "user.current.group_refs" = {
        "cardinality" = "array",
      },
      "user.directory.phone_number" = {
        "cardinality" = "scalar",
      },
      "user.desired_mfa_device_assigned" = {
        "cardinality" = "scalar",
      },
      "user.account" = {
        "cardinality" = "scalar",
        "fields" = {
          "identity_layout" = {
            "cardinality" = "scalar",
          },
        },
      },
      "user.current.directory_distinguished_name_ref" = {
        "cardinality" = "scalar",
      },
      "user.directory.job_title" = {
        "cardinality" = "scalar",
      },
      "user.desired_uid" = {
        "cardinality" = "scalar",
      },
      "user.requested_account.desired_tags" = ecspect_shared_32,
      "user.binding" = {
        "cardinality" = "scalar",
      },
    },
    "any_of" = [
      ["user.current.uid_ref"],
      ["user.current.name_ref"],
      ["user.current.account_identity_ref"],
      ["user.account"],
      ["user.requested_account"],
      ["user.desired_uid"],
      ["user.desired_uid_ref"],
      ["user.desired_name"],
      ["user.desired_name_ref"],
    ],
    "dependent_values" = [
      {
        "field" = "user.binding",
        "equals" = "prospective_profile",
        "any_of" = [
          ["user.desired_uid_ref"],
          ["user.desired_alternate_uid_ref"],
          ["user.desired_numeric_uid_ref"],
          ["user.desired_name_ref"],
          ["user.desired_domain"],
          ["user.desired_email"],
          ["user.desired_full_name"],
          ["user.desired_display_name"],
          ["user.desired_type_kind"],
          ["user.desired_type_label"],
          ["user.desired_risk_level"],
          ["user.desired_risk_label"],
          ["user.desired_risk_score"],
          ["user.desired_risk_score_decimal"],
          ["user.desired_group_refs"],
          ["user.desired_uid"],
          ["user.desired_alternate_uid"],
          ["user.desired_numeric_uid"],
          ["user.desired_name"],
          ["user.desired_unmapped_type_code"],
          ["user.desired_unmapped_risk_code"],
          ["user.desired_mfa_device_assigned"],
          ["user.desired_phone_number"],
          ["user.desired_forward_address"],
          ["user.desired_credential_uid"],
          ["user.requested_account.desired_disabled"],
          ["user.requested_account.desired_locked"],
          ["user.requested_account.desired_on_premises_sync_enabled"],
          ["user.requested_account.desired_labels"],
          ["user.requested_account.desired_name"],
          ["user.requested_account.desired_tags"],
          ["user.requested_account.desired_type_label"],
          ["user.requested_account.desired_kind"],
          ["user.requested_account.desired_uid"],
          ["user.requested_account.desired_numeric_uid"],
          ["user.requested_directory.cost_center"],
          ["user.requested_directory.department"],
          ["user.requested_directory.display_name"],
          ["user.requested_directory.email_addrs"],
          ["user.requested_directory.employee_uid"],
          ["user.requested_directory.given_name"],
          ["user.requested_directory.hire_time"],
          ["user.requested_directory.hire_time_dt"],
          ["user.requested_directory.job_title"],
          ["user.requested_directory.labels"],
          ["user.requested_directory.ldap_cn"],
          ["user.requested_directory.ldap_dn"],
          ["user.requested_directory.leave_time"],
          ["user.requested_directory.leave_time_dt"],
          ["user.requested_directory.office_location"],
          ["user.requested_directory.phone_number"],
          ["user.requested_directory.surname"],
          ["user.requested_directory.tags"],
          ["user.requested_directory.location"],
          ["user.requested_organization.desired_name"],
          ["user.requested_organization.desired_uid"],
          ["user.requested_organization.desired_numeric_uid"],
          ["user.requested_organization.desired_ou_name"],
          ["user.requested_organization.desired_ou_uid"],
          ["user.requested_groups"],
          ["user.requested_programmatic_credentials"],
        ],
      },
    ],
    "not_together" = actual_location_component.source_slot_exclusions.requested_profile @ [
      ["user.current.uid_ref", "user.desired_uid"],
      ["user.current.uid_ref", "user.desired_uid_ref"],
      ["user.desired_uid", "user.desired_uid_ref"],
      ["user.current.alternate_uid_ref", "user.desired_alternate_uid"],
      ["user.current.alternate_uid_ref", "user.desired_alternate_uid_ref"],
      ["user.desired_alternate_uid", "user.desired_alternate_uid_ref"],
      ["user.current.numeric_uid_ref", "user.desired_numeric_uid"],
      ["user.current.numeric_uid_ref", "user.desired_numeric_uid_ref"],
      ["user.desired_numeric_uid", "user.desired_numeric_uid_ref"],
      ["user.current.name_ref", "user.desired_name"],
      ["user.current.name_ref", "user.desired_name_ref"],
      ["user.desired_name", "user.desired_name_ref"],
      ["user.current.domain_ref", "user.desired_domain"],
      ["user.current.email_ref", "user.desired_email"],
      ["user.current.full_name_ref", "user.desired_full_name"],
      ["user.current.display_name_ref", "user.desired_display_name"],
      ["user.current.type_label_ref", "user.desired_type_label"],
      ["user.desired_type_kind", "user.desired_unmapped_type_code"],
      ["user.current.risk_label_ref", "user.desired_risk_label"],
      ["user.desired_risk_level", "user.desired_unmapped_risk_code"],
      ["user.desired_risk_score", "user.desired_risk_score_decimal"],
      ["user.mfa_device_assigned", "user.desired_mfa_device_assigned"],
      ["user.phone_number", "user.desired_phone_number"],
      ["user.forward_address", "user.desired_forward_address"],
      ["user.account", "user.current.account_identity_ref"],
      ["user.account", "user.requested_account"],
      ["user.current.account_identity_ref", "user.requested_account"],
      ["user.organization_ref", "user.requested_organization"],
      ["user.credential_uid_ref", "user.desired_credential_uid"],
      ["user.current.risk_static_score_ref", "user.desired_risk_score"],
      ["user.current.risk_calculated_score_ref", "user.desired_risk_score"],
      ["user.current.risk_static_score_norm_ref", "user.desired_risk_score"],
      ["user.current.risk_calculated_score_norm_ref", "user.desired_risk_score"],
      ["user.current.risk_static_score_ref", "user.desired_risk_score_decimal"],
      ["user.current.risk_calculated_score_ref", "user.desired_risk_score_decimal"],
      ["user.current.risk_static_score_norm_ref", "user.desired_risk_score_decimal"],
      ["user.current.risk_calculated_score_norm_ref", "user.desired_risk_score_decimal"],
      ["user.directory.cost_center", "user.requested_directory.cost_center"],
      ["user.directory.department", "user.requested_directory.department"],
      ["user.current.directory_display_name_ref", "user.requested_directory.display_name"],
      ["user.current.directory_email_refs", "user.requested_directory.email_addrs"],
      ["user.current.directory_employee_uid_ref", "user.requested_directory.employee_uid"],
      ["user.directory.given_name", "user.requested_directory.given_name"],
      ["user.directory.hire_time_millis", "user.requested_directory.hire_time"],
      ["user.directory.hire_time_dt", "user.requested_directory.hire_time_dt"],
      ["user.directory.job_title", "user.requested_directory.job_title"],
      ["user.directory.labels", "user.requested_directory.labels"],
      ["user.directory.common_name", "user.requested_directory.ldap_cn"],
      ["user.current.directory_distinguished_name_ref", "user.requested_directory.ldap_dn"],
      ["user.directory.leave_time_millis", "user.requested_directory.leave_time"],
      ["user.directory.leave_time_dt", "user.requested_directory.leave_time_dt"],
      ["user.directory.office_location", "user.requested_directory.office_location"],
      ["user.directory.phone_number", "user.requested_directory.phone_number"],
      ["user.directory.surname", "user.requested_directory.surname"],
      ["user.directory.tags", "user.requested_directory.tags"],
      ["user.directory.location", "user.requested_directory.location"],
      ["user.current.type_kind_ref", "user.desired_type_kind"],
      ["user.current.type_kind_ref", "user.desired_unmapped_type_code"],
      ["user.current.unmapped_type_code", "user.desired_type_kind"],
      ["user.current.unmapped_type_code", "user.desired_unmapped_type_code"],
      ["user.current.risk_level_ref", "user.desired_risk_level"],
      ["user.current.risk_level_ref", "user.desired_unmapped_risk_code"],
      ["user.current.unmapped_risk_code", "user.desired_risk_level"],
      ["user.current.unmapped_risk_code", "user.desired_unmapped_risk_code"],
    ],
    "dependent_any_of" = {
      "user.desired_numeric_uid" = ecspect_shared_65,
      "user.desired_numeric_uid_ref" = ecspect_shared_65,
      "user.current.numeric_uid_ref" = ecspect_shared_65,
    },
    "variant" = {
      "field" = "user.binding",
      "required" = true,
      "cases" = {
        "prospective_profile" = {
          "fields" = {
            "user.binding" = {
              "cardinality" = "scalar",
            },
            "user.current.group_refs" = {
              "cardinality" = "array",
            },
            "user.desired_group_refs" = {
              "cardinality" = "array",
            },
            "user.requested_groups" = ecspect_shared_59,
            "user.programmatic_credential_refs" = {
              "cardinality" = "array",
            },
            "user.requested_programmatic_credentials" = ecspect_shared_59,
          },
          "not_together" = [
            ["user.current.group_refs", "user.desired_group_refs"],
            ["user.current.group_refs", "user.requested_groups"],
            ["user.desired_group_refs", "user.requested_groups"],
            ["user.programmatic_credential_refs", "user.requested_programmatic_credentials"],
          ],
        },
      },
    },
  }
}
& {
  "record_references" = c.fields { original = {
    "prospective_current_source_process_user_native_user_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = ecspect_shared_58,
    },
    "prospective_current_source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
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
    "prospective_current_source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_30,
      "within" = ecspect_shared_48,
    },
    "prospective_current_source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = ecspect_shared_27,
      "within" = ecspect_shared_44,
    },
    "prospective_current_source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = ecspect_shared_18,
      "within" = ecspect_shared_46,
    },
    "prospective_current_source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_26,
      "within" = ecspect_shared_43,
    },
    "prospective_current_source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_56,
    },
    "prospective_current_source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = ecspect_shared_11,
      "within" = ecspect_shared_35,
    },
    "prospective_current_source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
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
            "descend" = ecspect_shared_19,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_19,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_35,
    },
    "prospective_current_source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = ecspect_shared_10,
      "within" = ecspect_shared_34,
    },
    "prospective_current_source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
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
            "descend" = ecspect_shared_17,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_17,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_34,
    },
    "prospective_current_source_process_user_native_user_account_identity_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_51,
    },
    "prospective_current_source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = ecspect_shared_33,
      "within" = ecspect_shared_47,
    },
    "prospective_current_source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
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
      "within" = ecspect_shared_52,
    },
    "prospective_current_source_process_user_observed_identifiers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
    "prospective_current_source_process_user_observed_identifiers_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
    "prospective_current_source_process_user_observed_identifiers_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
    },
    "prospective_current_source_process_user_observed_identifiers_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
  "prospective_current_source_process_user_observed_identifiers_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
  "prospective_current_source_process_user_observed_identifiers_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
  "prospective_current_source_process_user_observed_identifiers_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
      "predicates" = {"lexical" = "ocsf_email"},
      },
    },
  "prospective_current_source_process_user_observed_identifiers_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "directory_employee_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
  "prospective_current_source_process_user_observed_identifiers_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "directory_distinguished_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
  "prospective_current_source_process_user_observed_identifiers_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "directory_display_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
  "prospective_current_source_process_user_observed_identifiers_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
      "predicates" = {"lexical" = "ocsf_email"},
      },
    },

    "prospective_current_source_process_user_observed_identifiers_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_31,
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
    "prospective_current_source_process_user_native_user_owner_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_37,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_37,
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
    "prospective_current_source_process_user_native_user_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_38,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_native_user_alternate_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_38,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_native_user_numeric_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_38,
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
    "prospective_current_source_process_user_native_user_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_64,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_64,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_40,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_40,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_48,
    },
    "prospective_current_source_process_user_native_user_domain_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "domain_ref",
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
            "descend" = ecspect_shared_49,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_49,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_44,
    },
    "prospective_current_source_process_user_native_user_email_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_62,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_62,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "ocsf_email",
            },
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_39,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "ocsf_email",
            },
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_39,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "ocsf_email",
            },
          },
        ],
      },
      "within" = ecspect_shared_46,
    },
    "prospective_current_source_process_user_native_user_full_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_60,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_60,
            "value_type" = "string",
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_45,
            "value_type" = "string",
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_45,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_43,
    },
    "prospective_current_source_process_user_native_user_groups_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_42,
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
        "descend" = ecspect_shared_63,
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_63,
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_50,
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_50,
          },
        ],
      },
      "within" = ecspect_shared_47,
    },
    "prospective_current_source_process_user_native_user_owner_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
      },
    },
    "prospective_current_source_process_user_native_user_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_native_user_alternate_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      },
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_native_user_numeric_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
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
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_native_user_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_40,
        "value_type" = "string",
      },
      "within" = ecspect_shared_48,
    },
    "prospective_current_source_process_user_native_user_domain_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_49,
        "value_type" = "string",
      },
      "within" = ecspect_shared_44,
    },
    "prospective_current_source_process_user_native_user_email_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_39,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_46,
    },
    "prospective_current_source_process_user_native_user_full_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "full_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_45,
        "value_type" = "string",
      },
      "within" = ecspect_shared_43,
    },
    "prospective_current_source_process_user_native_user_display_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "display_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_36,
        "value_type" = "string",
      },
      "within" = ecspect_shared_56,
    },
    "prospective_current_source_process_user_native_user_type_kind_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "type_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["user", "admin", "system", "service"],
        },
      },
      "within" = ecspect_shared_35,
    },
    "prospective_current_source_process_user_native_user_type_label_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
      },
      "within" = ecspect_shared_35,
    },
    "prospective_current_source_process_user_native_user_risk_level_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "risk_level_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_17,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["info", "low", "medium", "high", "critical"],
        },
      },
      "within" = ecspect_shared_34,
    },
    "prospective_current_source_process_user_native_user_risk_label_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "risk_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_17,
        "value_type" = "string",
      },
      "within" = ecspect_shared_34,
    },
    "prospective_current_source_process_user_native_user_account_identity_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "account_identity_ref",
          },
        ],
      },
      "target" = ecspect_shared_76,
      "within" = ecspect_shared_51,
    },
    "prospective_current_source_process_user_native_user_groups_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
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
        "descend" = ecspect_shared_50,
      },
      "within" = ecspect_shared_47,
    },
    "prospective_current_source_process_user_native_user_permissions_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
      },
      "target" = ecspect_shared_77,
      "within" = ecspect_shared_52,
    },
    "prospective_current_source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_57,
    },
    "prospective_current_source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          ecspect_shared_71,
        ],
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_55,
    },
    "prospective_current_source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          ecspect_shared_70,
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_54,
    },
    "prospective_current_source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          ecspect_shared_68,
        ],
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_53,
    },
    "prospective_current_source_process_user_native_user_risk_static_score_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = ecspect_shared_75,
      "within" = ecspect_shared_57,
    },
    "prospective_current_source_process_user_native_user_risk_calculated_score_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          ecspect_shared_71,
        ],
      },
      "target" = ecspect_shared_74,
      "within" = ecspect_shared_55,
    },
    "prospective_current_source_process_user_native_user_risk_static_score_norm_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          ecspect_shared_70,
        ],
      },
      "target" = ecspect_shared_73,
      "within" = ecspect_shared_54,
    },
    "prospective_current_source_process_user_native_user_risk_calculated_score_norm_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          ecspect_shared_68,
        ],
      },
      "target" = ecspect_shared_72,
      "within" = ecspect_shared_53,
    },
    "mixed_current_manager_source_process_user_native_user_owner" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "user_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_58,
    },
    "mixed_current_manager_source_process_user_native_user_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "uid_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_16,
    },
    "mixed_current_manager_source_process_user_native_user_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_16,
    },
    "mixed_current_manager_source_process_user_native_user_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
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
    "mixed_current_manager_source_process_user_native_user_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "name_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_30,
      "within" = ecspect_shared_48,
    },
    "mixed_current_manager_source_process_user_native_user_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "domain_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_27,
      "within" = ecspect_shared_44,
    },
    "mixed_current_manager_source_process_user_native_user_email_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "email_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_18,
      "within" = ecspect_shared_46,
    },
    "mixed_current_manager_source_process_user_native_user_full_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "full_name_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_26,
      "within" = ecspect_shared_43,
    },
    "mixed_current_manager_source_process_user_native_user_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "display_name_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_24,
      "within" = ecspect_shared_56,
    },
    "mixed_current_manager_source_process_user_native_user_type_kind_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "type_kind_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_11,
      "within" = ecspect_shared_35,
    },
    "mixed_current_manager_source_process_user_native_user_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "type_label_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = {
        "root" = "user.entity.sub_type",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_19,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_19,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_35,
    },
    "mixed_current_manager_source_process_user_native_user_risk_level_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "risk_level_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_10,
      "within" = ecspect_shared_34,
    },
    "mixed_current_manager_source_process_user_native_user_risk_label_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "risk_label_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = {
        "root" = "user.risk.static_level",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_17,
            "value_type" = "string",
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_17,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_34,
    },
    "mixed_current_manager_source_process_user_native_user_account_identity_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "account_identity_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_51,
    },
    "mixed_current_manager_source_process_user_native_user_groups" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "groups",
          },
          {
            "field" = "group_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_33,
      "within" = ecspect_shared_47,
    },
    "mixed_current_manager_source_process_user_native_user_permissions" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "groups",
          },
          {
            "field" = "privilege_refs",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_22,
      "within" = ecspect_shared_52,
    },
    "mixed_current_manager_source_process_user_native_user_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "risk_static_score_ref",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_15,
      "within" = ecspect_shared_57,
    },
    "mixed_current_manager_source_process_user_native_user_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          ecspect_shared_71,
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_55,
    },
    "mixed_current_manager_source_process_user_native_user_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          ecspect_shared_70,
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_54,
    },
    "mixed_current_manager_source_process_user_native_user_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          ecspect_shared_68,
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_12,
      "within" = ecspect_shared_53,
    },
    "prospective_current_manager_projection" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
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
            "descend" = ecspect_shared_66,
          },
          {
            "root" = "user.effective",
            "descend" = ecspect_shared_66,
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "user_ref",
        "target_field" = "entity.relationships.supervises.user",
      },
    },
    "prospective_requested_identifier_source_process_user_observed_identifiers_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "desired_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
    "prospective_requested_identifier_source_process_user_observed_identifiers_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "desired_alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
    "prospective_requested_identifier_source_process_user_observed_identifiers_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "desired_numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
    },
    "prospective_requested_identifier_source_process_user_observed_identifiers_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_0,
          {
            "field" = "desired_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
  },  selections = {
    "mixed_current_manager_source_process_user_native_user_alternate_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_1,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "mixed_current_manager_source_process_user_native_user_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "display_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_23,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_display_name,
      },
    },
    "mixed_current_manager_source_process_user_native_user_email_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "email_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_28,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_primary_email,
      },
    },
    "mixed_current_manager_source_process_user_native_user_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_29,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_name,
      },
    },
    "mixed_current_manager_source_process_user_native_user_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_1,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "mixed_current_manager_source_process_user_native_user_risk_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "risk_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.risk_label,
      },
    },
    "mixed_current_manager_source_process_user_native_user_risk_level_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "risk_level_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.risk_level,
      },
    },
    "mixed_current_manager_source_process_user_native_user_type_kind_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "type_kind_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.type_kind,
      },
    },
    "mixed_current_manager_source_process_user_native_user_type_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "type_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.type_label,
      },
    },
    "mixed_current_manager_source_process_user_native_user_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_6,
          {
            "field" = "uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_1,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_uid,
      },
    },
    "prospective_current_source_process_user_native_user_alternate_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_1,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "prospective_current_source_process_user_native_user_alternate_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "alternate_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_7,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_alternate_uid,
      },
    },
    "prospective_current_source_process_user_native_user_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "display_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_23,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_display_name,
      },
    },
    "prospective_current_source_process_user_native_user_display_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "display_name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_36,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_display_name,
      },
    },
    "prospective_current_source_process_user_native_user_email_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "email_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_28,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_primary_email,
      },
    },
    "prospective_current_source_process_user_native_user_email_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "email_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_39,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_primary_email,
      },
    },
    "prospective_current_source_process_user_native_user_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_29,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_name,
      },
    },
    "prospective_current_source_process_user_native_user_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "name_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_40,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_name,
      },
    },
    "prospective_current_source_process_user_native_user_numeric_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_1,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "prospective_current_source_process_user_native_user_numeric_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "numeric_uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_7,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_numeric_uid,
      },
    },
    "prospective_current_source_process_user_native_user_risk_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "risk_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.risk_label,
      },
    },
    "prospective_current_source_process_user_native_user_risk_label_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "risk_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_17,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.risk_label,
      },
    },
    "prospective_current_source_process_user_native_user_risk_level_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "risk_level_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_2,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.risk_level,
      },
    },
    "prospective_current_source_process_user_native_user_risk_level_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "risk_level_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_17,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.risk_level,
      },
    },
    "prospective_current_source_process_user_native_user_type_kind_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "type_kind_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.type_kind,
      },
    },
    "prospective_current_source_process_user_native_user_type_kind_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "type_kind_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_19,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.type_kind,
      },
    },
    "prospective_current_source_process_user_native_user_type_label_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "type_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_3,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.type_label,
      },
    },
    "prospective_current_source_process_user_native_user_type_label_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "type_label_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_19,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.type_label,
      },
    },
    "prospective_current_source_process_user_native_user_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_8,
          {
            "field" = "uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_1,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_uid,
      },
    },
    "prospective_current_source_process_user_native_user_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_0,
          ecspect_shared_5,
          {
            "field" = "uid_ref",
          },
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_7,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.user_uid,
      },
    },
  }, },
}
