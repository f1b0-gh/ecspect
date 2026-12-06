let ecspect_shared_0 = {"alternatives"=[{"descend"=[{"field"="id"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="id"}],"root"="user.effective","value_type"="string"}],"root"="user.id","value_type"="string"} in
let ecspect_shared_1 = {"root"="user.id","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="id"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_2 = {"field"="user","variant"="prospective_profile"} in
let ecspect_shared_3 = {"root"="source","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string","alternatives"=[{"root"="destination","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string"},{"root"="client.user","descend"=[{"field"="id"}],"value_type"="string"},{"root"="server.user","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_4 = {"root"="user.email","value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="user.target","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}},{"root"="user.effective","descend"=[{"field"="email"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}}]} in
let ecspect_shared_5 = [{"field"="id"}] in
let ecspect_shared_6 = {"alternatives"=[{"descend"=[{"field"="entity.display_name"}],"root"="user.target","value_type"="string"},{"descend"=[{"field"="entity.display_name"}],"root"="user.effective","value_type"="string"}],"root"="user.entity.display_name","value_type"="string"} in
let ecspect_shared_7 = {"root"="user.entity.display_name","value_type"="string","alternatives"=[{"root"="user.target","descend"=[{"field"="entity.display_name"}],"value_type"="string"},{"root"="user.effective","descend"=[{"field"="entity.display_name"}],"value_type"="string"}]} in
let ecspect_shared_8 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="id"} in
let ecspect_shared_9 = [{"field"="entity.display_name"}] in
let ecspect_shared_10 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_11 = {"field"="current","variant"="target_snapshot"} in
let ecspect_shared_12 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="email"} in
let ecspect_shared_13 = {"field"="current","variant"="manager_user"} in
let ecspect_shared_14 = {"field"="current","variant"="native_user"} in
let ecspect_shared_15 = [{"field"="email"}] in
let ecspect_shared_16 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="entity.display_name"} in
let ecspect_shared_17 = {"field"="directory_distinguished_name_ref"} in
let ecspect_shared_18 = {"field"="directory_employee_uid_ref"} in
let ecspect_shared_19 = [{"field"="user"},{"field"="email"}] in
let ecspect_shared_20 = {"field"="directory_display_name_ref"} in
let ecspect_shared_21 = {"field"="current","variant"="endpoint_user"} in
let ecspect_shared_22 = {"cardinality"="scalar","lexical"="ocsf_datetime","min_length"=0} in
let location_component = import "../../../../library/requested-location.ncl" in
let role_cases = import "../../../../library/owned-user-identity-selection.ncl" in
let c = import "../../../../library/composition.ncl" in
# Explicit intended LDAP facts; creation/deletion/login/modification remain actual history. Requested location has its own complete body and native owners.
{
  "fields" = {
    "requested_directory" = {
      "cardinality" = "scalar",
      "fields" = {
        location = location_component.body,
        "cost_center" = ecspect_shared_10,
        "department" = ecspect_shared_10,
        "display_name" = ecspect_shared_10,
        "email_addrs" = {
          "cardinality" = "array",
          "lexical" = "ocsf_email",
        },
        "employee_uid" = ecspect_shared_10,
        "given_name" = ecspect_shared_10,
        "hire_time" = {
          "cardinality" = "scalar",
        },
        "hire_time_dt" = ecspect_shared_22,
        "job_title" = ecspect_shared_10,
        "labels" = {
          "cardinality" = "array",
        },
        "ldap_cn" = ecspect_shared_10,
        "ldap_dn" = ecspect_shared_10,
        "leave_time" = {
          "cardinality" = "scalar",
        },
        "leave_time_dt" = ecspect_shared_22,
        "office_location" = ecspect_shared_10,
        "phone_number" = ecspect_shared_10,
        "surname" = ecspect_shared_10,
        "tags" = {
          "cardinality" = "array",
          "fields" = {
            "key" = {
              "cardinality" = "scalar",
              "required" = true,
              "min_length" = 0,
            },
            "value" = ecspect_shared_10,
            "values" = {
              "cardinality" = "array",
            },
          },
          "any_of" = [
            ["value"],
            ["values"],
          ],
        },
      },
      "forbidden" = ["created_time", "created_time_dt", "deleted_time", "deleted_time_dt", "last_login_time", "last_login_time_dt", "modified_time", "modified_time_dt"],
    },
  },
}
& {
  "record_references" = c.fields { original = {
    "prospective_current_source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_14,
          ecspect_shared_18,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_8,
    },
    "prospective_current_source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_14,
          ecspect_shared_17,
        ],
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_8,
    },
    "prospective_current_source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_14,
          ecspect_shared_20,
        ],
      },
      "target" = ecspect_shared_7,
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_14,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_12,
    },
    "prospective_current_source_process_user_directory_employee_uid_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_21,
          ecspect_shared_18,
        ],
      },
      "target" = ecspect_shared_3,
      "within" = ecspect_shared_8,
    },
    "prospective_current_source_process_user_directory_distinguished_name_ref_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_21,
          ecspect_shared_17,
        ],
      },
      "target" = ecspect_shared_3,
      "within" = ecspect_shared_8,
    },
    "prospective_current_source_process_user_directory_email_refs_endpoint_user" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_21,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = {
        "root" = "source",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
        "alternatives" = [
          {
            "root" = "destination",
            "descend" = ecspect_shared_19,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "ocsf_email",
            },
          },
          {
            "root" = "client.user",
            "descend" = ecspect_shared_15,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "ocsf_email",
            },
          },
          {
            "root" = "server.user",
            "descend" = ecspect_shared_15,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "ocsf_email",
            },
          },
        ],
      },
      "within" = ecspect_shared_12,
    },
    "prospective_current_source_process_user_directory_employee_uid_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_11,
          ecspect_shared_18,
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_8,
    },
    "prospective_current_source_process_user_directory_distinguished_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_11,
          ecspect_shared_17,
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      },
      "within" = ecspect_shared_8,
    },
    "prospective_current_source_process_user_directory_display_name_ref_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_11,
          ecspect_shared_20,
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
      },
      "within" = ecspect_shared_16,
    },
    "prospective_current_source_process_user_directory_email_refs_target_snapshot" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_11,
          {
            "field" = "directory_email_refs",
          },
        ],
      },
      "target" = {
        "root" = "user.target",
        "descend" = ecspect_shared_15,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "ocsf_email",
        },
      },
      "within" = ecspect_shared_12,
    },
    "mixed_current_manager_source_process_user_directory_employee_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_13,
          ecspect_shared_18,
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_8,
    },
    "mixed_current_manager_source_process_user_directory_distinguished_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_13,
          ecspect_shared_17,
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_1,
      "within" = ecspect_shared_8,
    },
    "mixed_current_manager_source_process_user_directory_display_name_ref" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_13,
          ecspect_shared_20,
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_7,
      "within" = ecspect_shared_16,
    },
    "mixed_current_manager_source_process_user_directory_email_refs" = {
      "source" = {
        "root" = "event.ecspect.user_source_observation",
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_13,
          {
            "field" = "directory_email_refs",
          },
        ],
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_4,
      "within" = ecspect_shared_12,
    },
  },  selections = {
    "mixed_current_manager_source_process_user_directory_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_13,
          ecspect_shared_20,
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_display_name,
      },
    },
    "mixed_current_manager_source_process_user_directory_distinguished_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_13,
          ecspect_shared_17,
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "mixed_current_manager_source_process_user_directory_employee_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_13,
          ecspect_shared_18,
        ],
        "root" = "event.ecspect.user_source_observation",
        "variant" = "mixed_directory_manager",
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_employee_uid,
      },
    },
    "prospective_current_source_process_user_directory_display_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_14,
          ecspect_shared_20,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_6,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_display_name,
      },
    },
    "prospective_current_source_process_user_directory_display_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_11,
          ecspect_shared_20,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_9,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_display_name,
      },
    },
    "prospective_current_source_process_user_directory_distinguished_name_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_14,
          ecspect_shared_17,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "prospective_current_source_process_user_directory_distinguished_name_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_11,
          ecspect_shared_17,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_5,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_distinguished_name,
      },
    },
    "prospective_current_source_process_user_directory_employee_uid_ref_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_14,
          ecspect_shared_18,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = ecspect_shared_0,
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_employee_uid,
      },
    },
    "prospective_current_source_process_user_directory_employee_uid_ref_target_snapshot_selection" = {
      "source" = {
        "descend" = [
          ecspect_shared_2,
          ecspect_shared_11,
          ecspect_shared_18,
        ],
        "root" = "event.ecspect.user_source_observation",
      },
      "target" = {
        "descend" = ecspect_shared_5,
        "root" = "user.target",
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_selection",
        "field" = "user_ref",
        "depth" = 2,
        "cases" = role_cases.directory_employee_uid,
      },
    },
  }, requested_owner_ldap_location_requested_device_owner_profile = location_component.references {
  "reference_prefix" = "requested_owner_ldap_location_requested_device_owner_profile",
  "source_root" = "event.ecspect.user_source_observation",
  "source_variant" = "requested_device_owner_profile",
  "source_prefix" = [ecspect_shared_2, {
    "field" = "requested_directory",
  }, {
    "field" = "location",
  }],
}, requested_owner_ldap_location_intended_updated_user = location_component.references {
  "reference_prefix" = "requested_owner_ldap_location_intended_updated_user",
  "source_root" = "event.ecspect.user_source_observation",
  "source_variant" = "intended_updated_user",
  "source_prefix" = [ecspect_shared_2, {
    "field" = "requested_directory",
  }, {
    "field" = "location",
  }],
}, requested_owner_ldap_location_requested_manager = location_component.references {
  "reference_prefix" = "requested_owner_ldap_location_requested_manager",
  "source_root" = "event.ecspect.user_source_observation",
  "source_variant" = "requested_manager",
  "source_prefix" = [ecspect_shared_2, {
    "field" = "requested_directory",
  }, {
    "field" = "location",
  }],
}, requested_owner_ldap_location_mixed_directory_manager = location_component.references {
  "reference_prefix" = "requested_owner_ldap_location_mixed_directory_manager",
  "source_root" = "event.ecspect.user_source_observation",
  "source_variant" = "mixed_directory_manager",
  "source_prefix" = [ecspect_shared_2, {
    "field" = "requested_directory",
  }, {
    "field" = "location",
  }],
} },
}
