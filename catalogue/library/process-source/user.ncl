let ecspect_shared_0 = {"fields"={"groups"={"cardinality"="array","fields"={"group_ref"={"cardinality"="scalar","required"=true},"privilege_refs"={"cardinality"="array","max_items"=0}}},"directory_email_refs"={"cardinality"="array","max_items"=0}},"forbidden"=["domain_ref","email_ref","full_name_ref","display_name_ref","type_kind_ref","type_label_ref","risk_level_ref","risk_label_ref","account_identity_ref","directory_employee_uid_ref","directory_distinguished_name_ref","directory_display_name_ref","directory_manager_relation_ref","directory_manager_ref","risk_static_score_ref","risk_calculated_score_ref","risk_static_score_norm_ref","risk_calculated_score_norm_ref"]} in
let ecspect_shared_1 = {"root"="user.id","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="id"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="id"}]}]} in
let ecspect_shared_2 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="id"} in
let ecspect_shared_3 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="id"} in
let ecspect_shared_4 = {"root"="user.email","value_type"="string","predicates"={"lexical"="ocsf_email"},"alternatives"=[{"root"="user.target","value_type"="string","predicates"={"lexical"="ocsf_email"},"descend"=[{"field"="email"}]},{"root"="user.effective","value_type"="string","predicates"={"lexical"="ocsf_email"},"descend"=[{"field"="email"}]}]} in
let ecspect_shared_5 = {"kind"="source_ancestor_reference","depth"=1,"field"="user_ref","target_field"="id"} in
let ecspect_shared_6 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string"} in
let ecspect_shared_7 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_8 = {"root"="user.entity.display_name","value_type"="string","alternatives"=[{"root"="user.target","value_type"="string","descend"=[{"field"="entity.display_name"}]},{"root"="user.effective","value_type"="string","descend"=[{"field"="entity.display_name"}]}]} in
let ecspect_shared_9 = {"root"="process","descend"=[{"field"="parent"},{"field"="saved_user"},{"field"="id"}],"value_type"="string"} in
let ecspect_shared_10 = {"root"="process","descend"=[{"field"="parent"},{"field"="real_user"},{"field"="id"}],"value_type"="string"} in
let ecspect_shared_11 = {"root"="process","descend"=[{"field"="parent"},{"field"="user"},{"field"="id"}],"value_type"="string"} in
let ecspect_shared_12 = [{"field"="parent"},{"field"="saved_user"},{"field"="id"}] in
let ecspect_shared_13 = [{"field"="parent"},{"field"="real_user"},{"field"="id"}] in
let ecspect_shared_14 = [{"field"="parent"},{"field"="user"},{"field"="id"}] in
let ecspect_shared_15 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_16 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="name"} in
let ecspect_shared_17 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="name"} in
let ecspect_shared_18 = {"root"="process","descend"=[{"field"="parent"},{"field"="saved_user"},{"field"="name"}],"value_type"="string"} in
let ecspect_shared_19 = {"root"="process","descend"=[{"field"="parent"},{"field"="real_user"},{"field"="name"}],"value_type"="string"} in
let ecspect_shared_20 = {"root"="process","descend"=[{"field"="parent"},{"field"="user"},{"field"="name"}],"value_type"="string"} in
let ecspect_shared_21 = {"kind"="source_ancestor_reference","depth"=1,"field"="user_ref","target_field"="name"} in
let ecspect_shared_22 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string","predicates"={"lexical"="ocsf_email"}} in
let ecspect_shared_23 = {"root"="user","alternatives"=[{"root"="user.target"},{"root"="user.effective"}]} in
let ecspect_shared_24 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]} in
let ecspect_shared_25 = {"cardinality"="scalar","lexical"="json_number"} in
let ecspect_shared_26 = {"root"="group","variant"="process_user_group"} in
let ecspect_shared_27 = {"root"="process","descend"=[{"field"="parent"},{"field"="saved_user"}]} in
let ecspect_shared_28 = {"root"="process","descend"=[{"field"="saved_user"},{"field"="id"}],"value_type"="string"} in
let ecspect_shared_29 = {"root"="process","descend"=[{"field"="parent"},{"field"="real_user"}]} in
let ecspect_shared_30 = {"root"="process","descend"=[{"field"="real_user"},{"field"="id"}],"value_type"="string"} in
let ecspect_shared_31 = {"allowed_values"=["info","low","medium","high","critical"]} in
let ecspect_shared_32 = {"root"="process","descend"=[{"field"="parent"},{"field"="user"}]} in
let ecspect_shared_33 = {"root"="process","descend"=[{"field"="user"},{"field"="id"}],"value_type"="string"} in
let ecspect_shared_34 = {"allowed_values"=["user","admin","system","service"]} in
let ecspect_shared_35 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.display_name"} in
let ecspect_shared_36 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="entity.display_name"} in
let ecspect_shared_37 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="risk.static_level"} in
let ecspect_shared_38 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="risk.static_level"} in
let ecspect_shared_39 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="entity.sub_type"} in
let ecspect_shared_40 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="entity.sub_type"} in
let ecspect_shared_41 = [{"field"="saved_user"},{"field"="id"}] in
let ecspect_shared_42 = [{"field"="real_user"},{"field"="id"}] in
let ecspect_shared_43 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=1,"target_field"="email"} in
let ecspect_shared_44 = {"kind"="source_ancestor_reference","field"="user_ref","depth"=2,"target_field"="email"} in
let ecspect_shared_45 = [{"field"="user"},{"field"="id"}] in
let ecspect_shared_46 = {"kind"="target_ancestor_reference","depth"=1,"field"="parent_ref"} in
let ecspect_shared_47 = {"kind"="target_ancestor_reference","depth"=2,"field"="parent_ref"} in
let ecspect_shared_48 = [{"field"="saved_user"},{"field"="name"}] in
let ecspect_shared_49 = {"root"="entity.target","variant"="credential"} in
let ecspect_shared_50 = [{"field"="entity.attributes.permissions"}] in
# Complete accepted user body and explicit routed rules.
let source_slots = import "../owned-user-identity-selection.ncl" in
let actual_location = import "../actual-directory-location.ncl" in
let requested_location = import "../requested-location.ncl" in
let c = import "../composition.ncl" in
let source_groups = import "group.ncl" in
# Finding's primary GEO is explicitly declared as host.geo, alongside host.
# Preserve the shared endpoint's exact /host/geo occurrence and owner geometry.
let finding_geo_endpoint = fun endpoint =>
  if endpoint.root == "host" && std.record.has_field "descend" endpoint
     && std.array.length endpoint.descend > 0
     && std.array.at 0 endpoint.descend == {field = "geo"}
  then (std.record.remove "descend" (std.record.remove "root" endpoint)) & {
    root = "host.geo",
    descend = std.array.generate (fun index => std.array.at (index + 1) endpoint.descend)
      (std.array.length endpoint.descend - 1),
  }
  else endpoint
in
let finding_geo_target = fun target => finding_geo_endpoint target &
  (if std.record.has_field "alternatives" target then {
    alternatives | force = std.array.map finding_geo_endpoint target.alternatives,
  } else {})
in
let is_source = fun cfg => std.record.has_field "source" cfg && cfg.source in
let native_roles = [
  {binding = "native_user", root = "user"},
  {binding = "native_user_target", root = "user.target"},
  {binding = "native_user_effective", root = "user.effective"},
] in
let native_source = fun rule => std.array.any (fun step =>
  std.record.has_field "variant" step && step.variant == "native_user"
) rule.source.descend in
let select_native_route = fun role target =>
  let selected = if role.binding == "native_user" then [std.record.remove "alternatives" target]
    else std.array.filter (fun route => route.root == role.root) target.alternatives in
  if std.array.length selected == 1 then std.array.fold_left (fun _ route => route) {} selected
  else "Exactly one explicit native user family is required" | std.contract.from_predicate (fun _ => false)
in
let source_native_reference = fun role rule =>
  (std.record.remove "source" (std.record.remove "target" rule)) & {
    source = (std.record.remove "descend" rule.source) & {descend =
      std.array.map (fun step => if std.record.has_field "variant" step && step.variant == "native_user"
        then (std.record.remove "variant" step) & {variant = role.binding} else step
      ) rule.source.descend},
    target = select_native_route role rule.target,
  }
in
{
  "body" = {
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
      "directory" = {
        "cardinality" = "scalar",
        "fields" = {
          "cost_center" = {
            "cardinality" = "scalar",
          },
          "created_time_dt" = ecspect_shared_15,
          "deleted_time_dt" = ecspect_shared_15,
          "department" = {
            "cardinality" = "scalar",
          },
          "given_name" = {
            "cardinality" = "scalar",
          },
          "hire_time_dt" = ecspect_shared_15,
          "job_title" = {
            "cardinality" = "scalar",
          },
          "labels" = {
            "cardinality" = "array",
          },
          "last_login_time_dt" = ecspect_shared_15,
          "leave_time_dt" = ecspect_shared_15,
          "modified_time_dt" = ecspect_shared_15,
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
              "key" = ecspect_shared_7,
              "value" = {
                "cardinality" = "scalar",
              },
              "values" = {
                "cardinality" = "array",
              },
            },
            "any_of" = [["value"], ["values"]],
          },
          "common_name" = {
            "cardinality" = "scalar",
          },
          "location" = {
            "cardinality" = "scalar",
            "fields" = {
              "provider" = {
                "cardinality" = "scalar",
              },
              "is_on_premises" = {
                "cardinality" = "scalar",
              },
              "isp_name" = {
                "cardinality" = "scalar",
              },
              "geodetic_altitude" = {
                "cardinality" = "scalar",
              },
              "pressure_altitude" = {
                "cardinality" = "scalar",
              },
              "geodetic_vertical_accuracy" = {
                "cardinality" = "scalar",
              },
              "horizontal_accuracy" = {
                "cardinality" = "scalar",
              },
              "partial_coordinates" = {
                "cardinality" = "scalar",
                "fields" = {
                  "latitude" = ecspect_shared_25,
                  "longitude" = ecspect_shared_25,
                },
                "one_of" = [["latitude"], ["longitude"]],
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
      "directory_manager_ref" = {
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
      "related_manager_ref" = {
        "cardinality" = "scalar",
      },
    },
    "variant" = {
      "field" = "binding",
      "required" = true,
      "cases" = {
        "native_user" = {
          "fields" = {
            "groups" = {
              "cardinality" = "array",
              "fields" = {
                "group_ref" = ecspect_shared_7,
                "privilege_refs" = {
                  "cardinality" = "array",
                },
              },
            },
          },
          "forbidden" = ["account_identity_ref", "directory_manager_relation_ref"],
        },
        "process_effective_user" = ecspect_shared_0,
        "observed_identifiers" = {
          "fields" = {
            "groups" = {
              "cardinality" = "array",
              "fields" = {
                "group_ref" = ecspect_shared_7,
                "privilege_refs" = {
                  "cardinality" = "array",
                  "max_items" = 0,
                },
              },
            },
            "directory_email_refs" = {
              "cardinality" = "array",
            },
          },
          "forbidden" = ["user_ref", "domain_ref", "type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref", "account_identity_ref", "directory_manager_relation_ref", "directory_manager_ref", "risk_static_score_ref", "risk_calculated_score_ref", "risk_static_score_norm_ref", "risk_calculated_score_norm_ref"],
        },
        "process_real_user" = ecspect_shared_0,
        "process_saved_user" = ecspect_shared_0,
      },
    },
    "any_of" = [["uid_ref"], ["name_ref"], ["account"], ["account_identity_ref"]],
    "dependent_any_of" = {
      "numeric_uid_ref" = [["uid_ref"]],
    },
    "not_together" = [["type_kind_ref", "unmapped_type_code"], ["risk_level_ref", "unmapped_risk_code"], ["account_identity_ref", "account"], ["directory_manager_ref", "directory_manager_relation_ref"], ["risk_static_score_ref", "risk_calculated_score_ref"], ["risk_static_score_ref", "risk_static_score_norm_ref"], ["risk_static_score_ref", "risk_calculated_score_norm_ref"], ["risk_calculated_score_ref", "risk_static_score_norm_ref"], ["risk_calculated_score_ref", "risk_calculated_score_norm_ref"], ["risk_static_score_norm_ref", "risk_calculated_score_norm_ref"], ["related_manager_ref", "directory_manager_ref"], ["related_manager_ref", "directory_manager_relation_ref"]],
    "dependent_values" = [{
      "field" = "binding",
      "equals" = "native_user",
      "any_of" = [["user_ref"]],
    }, {
      "field" = "binding",
      "equals" = "process_effective_user",
      "any_of" = [["user_ref"]],
    }, {
      "field" = "binding",
      "equals" = "process_real_user",
      "any_of" = [["user_ref"]],
    }, {
      "field" = "binding",
      "equals" = "process_saved_user",
      "any_of" = [["user_ref"]],
    }],
  },
  "references" = fun cfg => {
  "%{cfg.prefix}_user_native_user_owner" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "user_ref",
}],
    },
    "target" = ecspect_shared_23,
  },
  "%{cfg.prefix}_user_native_user_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "uid_ref",
}],
    },
    "target" = ecspect_shared_1,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  },
  "%{cfg.prefix}_user_native_user_alternate_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "alternate_uid_ref",
}],
    },
    "target" = ecspect_shared_1,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  },
  "%{cfg.prefix}_user_native_user_numeric_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "numeric_uid_ref",
}],
    },
    "target" = {
      "root" = "user.id",
      "value_type" = "string",
      "predicates" = {
        "lexical" = "long_decimal",
      },
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "descend" = [{
          "field" = "id",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
        "descend" = [{
          "field" = "id",
        }],
      }],
    },
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  },
  "%{cfg.prefix}_user_native_user_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "name_ref",
}],
    },
    "target" = {
      "root" = "user.name",
      "value_type" = "string",
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "descend" = [{
          "field" = "name",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = [{
          "field" = "name",
        }],
      }],
    },
    "within" = if cfg.parent then ecspect_shared_17 else ecspect_shared_16,
  },
  "%{cfg.prefix}_user_native_user_type_kind_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "type_kind_ref",
}],
    },
    "target" = {
      "root" = "user.entity.sub_type",
      "value_type" = "string",
      "predicates" = ecspect_shared_34,
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "predicates" = ecspect_shared_34,
        "descend" = [{
          "field" = "entity.sub_type",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "predicates" = ecspect_shared_34,
        "descend" = [{
          "field" = "entity.sub_type",
        }],
      }],
    },
    "within" = if cfg.parent then ecspect_shared_40 else ecspect_shared_39,
  },
  "%{cfg.prefix}_user_native_user_type_label_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "type_label_ref",
}],
    },
    "target" = {
      "root" = "user.entity.sub_type",
      "value_type" = "string",
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "descend" = [{
          "field" = "entity.sub_type",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = [{
          "field" = "entity.sub_type",
        }],
      }],
    },
    "within" = if cfg.parent then ecspect_shared_40 else ecspect_shared_39,
  },
  "%{cfg.prefix}_user_native_user_risk_level_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "risk_level_ref",
}],
    },
    "target" = {
      "root" = "user.risk.static_level",
      "value_type" = "string",
      "predicates" = ecspect_shared_31,
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "predicates" = ecspect_shared_31,
        "descend" = [{
          "field" = "risk.static_level",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "predicates" = ecspect_shared_31,
        "descend" = [{
          "field" = "risk.static_level",
        }],
      }],
    },
    "within" = if cfg.parent then ecspect_shared_38 else ecspect_shared_37,
  },
  "%{cfg.prefix}_user_native_user_risk_label_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "risk_label_ref",
}],
    },
    "target" = {
      "root" = "user.risk.static_level",
      "value_type" = "string",
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "descend" = [{
          "field" = "risk.static_level",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = [{
          "field" = "risk.static_level",
        }],
      }],
    },
    "within" = if cfg.parent then ecspect_shared_38 else ecspect_shared_37,
  },
  "%{cfg.prefix}_user_native_user_permissions" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "groups",
}, {
  "field" = "privilege_refs",
}],
    },
    "target" = {
      "root" = "user.entity.attributes.permissions",
      "value_type" = "string",
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "descend" = ecspect_shared_50,
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = ecspect_shared_50,
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "entity.attributes.permissions",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "entity.attributes.permissions",
},
  },
  "%{cfg.prefix}_user_process_effective_user_owner" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_effective_user",
    }, {
      "field" = "user_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = [{
      "field" = "user",
    }],
    "alternatives" = [ecspect_shared_32],
  },
  "within" = {
    "kind" = "source_ancestor_reference",
    "depth" = 0,
    "field" = "native.native_ref",
    "target_field" = "user",
  },
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_effective_user",
}, {
  "field" = "user_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_32 else {
  "root" = "process",
  "descend" = [{
    "field" = "user",
  }],
},
    "within" = if cfg.parent then {
  "kind" = "source_ancestor",
  "depth" = 1,
} else {
  "kind" = "source_root",
},
  }),
  "%{cfg.prefix}_user_process_effective_user_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_effective_user",
    }, {
      "field" = "uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_45,
    "value_type" = "string",
    "alternatives" = [ecspect_shared_11],
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_effective_user",
}, {
  "field" = "uid_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_11 else ecspect_shared_33,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_effective_user_alternate_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_effective_user",
    }, {
      "field" = "alternate_uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_45,
    "value_type" = "string",
    "alternatives" = [ecspect_shared_11],
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_effective_user",
}, {
  "field" = "alternate_uid_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_11 else ecspect_shared_33,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_effective_user_numeric_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_effective_user",
    }, {
      "field" = "numeric_uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_45,
    "value_type" = "string",
    "alternatives" = [{
      "root" = "process",
      "descend" = ecspect_shared_14,
      "value_type" = "string",
      "predicates" = {
        "lexical" = "long_decimal",
      },
    }],
    "predicates" = {
      "lexical" = "long_decimal",
    },
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_effective_user",
}, {
  "field" = "numeric_uid_ref",
}],
    },
    "target" = if cfg.parent then {
  "root" = "process",
  "descend" = ecspect_shared_14,
  "value_type" = "string",
  "predicates" = {
    "lexical" = "long_decimal",
  },
} else {
  "root" = "process",
  "descend" = [{
    "field" = "user",
  }, {
    "field" = "id",
  }],
  "value_type" = "string",
  "predicates" = {
    "lexical" = "long_decimal",
  },
},
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_effective_user_name_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_effective_user",
    }, {
      "field" = "name_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = [{
      "field" = "user",
    }, {
      "field" = "name",
    }],
    "value_type" = "string",
    "alternatives" = [ecspect_shared_20],
  },
  "within" = ecspect_shared_21,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_effective_user",
}, {
  "field" = "name_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_20 else {
  "root" = "process",
  "descend" = [{
    "field" = "user",
  }, {
    "field" = "name",
  }],
  "value_type" = "string",
},
    "within" = if cfg.parent then ecspect_shared_17 else ecspect_shared_16,
  }),
  "%{cfg.prefix}_user_process_effective_user_groups" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_effective_user",
}, {
  "field" = "groups",
}, {
  "field" = "group_ref",
}],
    },
    "target" = ecspect_shared_26,
  },
  "%{cfg.prefix}_user_observed_identifiers_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "uid_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_alternate_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "alternate_uid_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_numeric_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "numeric_uid_ref",
}],
    },
    "target" = {
      "root" = "related",
      "descend" = [{
        "field" = "user",
      }],
      "value_type" = "string",
      "predicates" = {
        "lexical" = "long_decimal",
      },
    },
  },
  "%{cfg.prefix}_user_observed_identifiers_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "name_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_full_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "full_name_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_display_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "display_name_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_email_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "email_ref",
}],
    },
    "target" = ecspect_shared_22,
  },
  "%{cfg.prefix}_user_observed_identifiers_directory_employee_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "directory_employee_uid_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_directory_distinguished_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "directory_distinguished_name_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_directory_display_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "directory_display_name_ref",
}],
    },
    "target" = ecspect_shared_6,
  },
  "%{cfg.prefix}_user_observed_identifiers_directory_email_refs" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "directory_email_refs",
}],
    },
    "target" = ecspect_shared_22,
  },

  "%{cfg.prefix}_user_observed_identifiers_groups" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "observed_identifiers",
}, {
  "field" = "groups",
}, {
  "field" = "group_ref",
}],
    },
    "target" = ecspect_shared_26,
  },
  "%{cfg.prefix}_user_organization" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "organization_ref",
}],
    },
    "target" = {
      "root" = "organization",
      "variant" = "associated_organization",
    },
  },
  "%{cfg.prefix}_user_credential_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "credential_uid_ref",
}],
    },
    "target" = ecspect_shared_49,
  },
  "%{cfg.prefix}_user_programmatic_credential_refs" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "programmatic_credential_refs",
}],
    },
    "target" = ecspect_shared_49,
  },
  "%{cfg.prefix}_user_account_organization" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "account",
  "variant" = "associated_organization",
}, {
  "field" = "organization_ref",
}],
    },
    "target" = {
      "root" = "organization",
      "variant" = "associated_account",
    },
  },
  "%{cfg.prefix}_user_account_cloud_account" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "account",
  "variant" = "associated_cloud_account",
}, {
  "field" = "cloud_account_ref",
}],
    },
    "target" = ecspect_shared_24,
    "requires" = ["ecspect.account.identity_layout"],
  },
  "%{cfg.prefix}_user_account_cloud_project" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "account",
  "variant" = "associated_cloud_project",
}, {
  "field" = "cloud_project_ref",
}],
    },
    "target" = ecspect_shared_24,
    "requires" = ["ecspect.project_account.identity_layout"],
  },
  "%{cfg.prefix}_user_native_user_domain_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "domain_ref",
}],
    },
    "target" = {
      "root" = "user.domain",
      "value_type" = "string",
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "descend" = [{
          "field" = "domain",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = [{
          "field" = "domain",
        }],
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "domain",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "domain",
},
  },
  "%{cfg.prefix}_user_native_user_email_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "email_ref",
}],
    },
    "target" = ecspect_shared_4,
    "within" = if cfg.parent then ecspect_shared_44 else ecspect_shared_43,
  },
  "%{cfg.prefix}_user_native_user_full_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "full_name_ref",
}],
    },
    "target" = {
      "root" = "user.full_name",
      "value_type" = "string",
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "string",
        "descend" = [{
          "field" = "full_name",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "string",
        "descend" = [{
          "field" = "full_name",
        }],
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "full_name",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "full_name",
},
  },
  "%{cfg.prefix}_user_native_user_display_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "display_name_ref",
}],
    },
    "target" = ecspect_shared_8,
    "within" = if cfg.parent then ecspect_shared_36 else ecspect_shared_35,
  },
  "%{cfg.prefix}_user_native_user_groups" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "groups",
}, {
  "field" = "group_ref",
}],
    },
    "target" = {
      "root" = "user.group",
      "alternatives" = [{
        "root" = "user.target",
        "descend" = [{
          "field" = "group",
        }],
      }, {
        "root" = "user.effective",
        "descend" = [{
          "field" = "group",
        }],
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "group",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "group",
},
  },
  "%{cfg.prefix}_user_process_real_user_owner" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_real_user",
    }, {
      "field" = "user_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = [{
      "field" = "real_user",
    }],
    "alternatives" = [ecspect_shared_29],
  },
  "within" = {
    "kind" = "source_ancestor_reference",
    "depth" = 0,
    "field" = "native.native_ref",
    "target_field" = "real_user",
  },
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_real_user",
}, {
  "field" = "user_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_29 else {
  "root" = "process",
  "descend" = [{
    "field" = "real_user",
  }],
},
    "within" = if cfg.parent then {
  "kind" = "source_ancestor",
  "depth" = 1,
} else {
  "kind" = "source_root",
},
  }),
  "%{cfg.prefix}_user_process_saved_user_owner" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_saved_user",
    }, {
      "field" = "user_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = [{
      "field" = "saved_user",
    }],
    "alternatives" = [ecspect_shared_27],
  },
  "within" = {
    "kind" = "source_ancestor_reference",
    "depth" = 0,
    "field" = "native.native_ref",
    "target_field" = "saved_user",
  },
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_saved_user",
}, {
  "field" = "user_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_27 else {
  "root" = "process",
  "descend" = [{
    "field" = "saved_user",
  }],
},
    "within" = if cfg.parent then {
  "kind" = "source_ancestor",
  "depth" = 1,
} else {
  "kind" = "source_root",
},
  }),
  "%{cfg.prefix}_user_process_real_user_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_real_user",
    }, {
      "field" = "uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_42,
    "value_type" = "string",
    "alternatives" = [ecspect_shared_10],
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_real_user",
}, {
  "field" = "uid_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_10 else ecspect_shared_30,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_saved_user_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_saved_user",
    }, {
      "field" = "uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_41,
    "value_type" = "string",
    "alternatives" = [ecspect_shared_9],
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_saved_user",
}, {
  "field" = "uid_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_9 else ecspect_shared_28,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_real_user_alternate_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_real_user",
    }, {
      "field" = "alternate_uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_42,
    "value_type" = "string",
    "alternatives" = [ecspect_shared_10],
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_real_user",
}, {
  "field" = "alternate_uid_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_10 else ecspect_shared_30,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_saved_user_alternate_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_saved_user",
    }, {
      "field" = "alternate_uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_41,
    "value_type" = "string",
    "alternatives" = [ecspect_shared_9],
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_saved_user",
}, {
  "field" = "alternate_uid_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_9 else ecspect_shared_28,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_real_user_numeric_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_real_user",
    }, {
      "field" = "numeric_uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_42,
    "value_type" = "string",
    "alternatives" = [{
      "root" = "process",
      "descend" = ecspect_shared_13,
      "value_type" = "string",
      "predicates" = {
        "lexical" = "long_decimal",
      },
    }],
    "predicates" = {
      "lexical" = "long_decimal",
    },
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_real_user",
}, {
  "field" = "numeric_uid_ref",
}],
    },
    "target" = if cfg.parent then {
  "root" = "process",
  "descend" = ecspect_shared_13,
  "value_type" = "string",
  "predicates" = {
    "lexical" = "long_decimal",
  },
} else {
  "root" = "process",
  "descend" = [{
    "field" = "real_user",
  }, {
    "field" = "id",
  }],
  "value_type" = "string",
  "predicates" = {
    "lexical" = "long_decimal",
  },
},
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_saved_user_numeric_uid_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_saved_user",
    }, {
      "field" = "numeric_uid_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_41,
    "value_type" = "string",
    "alternatives" = [{
      "root" = "process",
      "descend" = ecspect_shared_12,
      "value_type" = "string",
      "predicates" = {
        "lexical" = "long_decimal",
      },
    }],
    "predicates" = {
      "lexical" = "long_decimal",
    },
  },
  "within" = ecspect_shared_5,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_saved_user",
}, {
  "field" = "numeric_uid_ref",
}],
    },
    "target" = if cfg.parent then {
  "root" = "process",
  "descend" = ecspect_shared_12,
  "value_type" = "string",
  "predicates" = {
    "lexical" = "long_decimal",
  },
} else {
  "root" = "process",
  "descend" = [{
    "field" = "saved_user",
  }, {
    "field" = "id",
  }],
  "value_type" = "string",
  "predicates" = {
    "lexical" = "long_decimal",
  },
},
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  }),
  "%{cfg.prefix}_user_process_real_user_name_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_real_user",
    }, {
      "field" = "name_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = [{
      "field" = "real_user",
    }, {
      "field" = "name",
    }],
    "value_type" = "string",
    "alternatives" = [ecspect_shared_19],
  },
  "within" = ecspect_shared_21,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_real_user",
}, {
  "field" = "name_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_19 else {
  "root" = "process",
  "descend" = [{
    "field" = "real_user",
  }, {
    "field" = "name",
  }],
  "value_type" = "string",
},
    "within" = if cfg.parent then ecspect_shared_17 else ecspect_shared_16,
  }),
  "%{cfg.prefix}_user_process_saved_user_name_ref" = (if is_source cfg then {
  "source" = {
    "root" = cfg.root,
    "descend" = [{
      "field" = cfg.body_field,
      "variant" = "process_saved_user",
    }, {
      "field" = "name_ref",
    }],
  },
  "target" = {
    "root" = "process",
    "descend" = ecspect_shared_48,
    "value_type" = "string",
    "alternatives" = [ecspect_shared_18],
  },
  "within" = ecspect_shared_21,
} else {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_saved_user",
}, {
  "field" = "name_ref",
}],
    },
    "target" = if cfg.parent then ecspect_shared_18 else {
  "root" = "process",
  "descend" = ecspect_shared_48,
  "value_type" = "string",
},
    "within" = if cfg.parent then ecspect_shared_17 else ecspect_shared_16,
  }),
  "%{cfg.prefix}_user_process_real_user_groups" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_real_user",
}, {
  "field" = "groups",
}, {
  "field" = "group_ref",
}],
    },
    "target" = ecspect_shared_26,
  },
  "%{cfg.prefix}_user_process_saved_user_groups" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "process_saved_user",
}, {
  "field" = "groups",
}, {
  "field" = "group_ref",
}],
    },
    "target" = ecspect_shared_26,
  },
  "%{cfg.prefix}_user_directory_employee_uid_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "directory_employee_uid_ref",
}],
    },
    "target" = ecspect_shared_1,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  },
  "%{cfg.prefix}_user_directory_distinguished_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "directory_distinguished_name_ref",
}],
    },
    "target" = ecspect_shared_1,
    "within" = if cfg.parent then ecspect_shared_3 else ecspect_shared_2,
  },
  "%{cfg.prefix}_user_directory_display_name_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "directory_display_name_ref",
}],
    },
    "target" = ecspect_shared_8,
    "within" = if cfg.parent then ecspect_shared_36 else ecspect_shared_35,
  },
  "%{cfg.prefix}_user_directory_email_refs" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "directory_email_refs",
}],
    },
    "target" = ecspect_shared_4,
    "within" = if cfg.parent then ecspect_shared_44 else ecspect_shared_43,
  },
  "%{cfg.prefix}_directory_manager" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "directory_manager_ref",
}],
    },
    "target" = {
      "root" = "event.ecspect.user_source_observation",
      "variant" = "directory_manager",
    },
    "within" = if cfg.parent then ecspect_shared_47 else ecspect_shared_46,
    "mirror" = {
      "source_reference" = "user_ref",
      "target_reference" = "user.user_ref",
      "source" = {
        "root" = "user",
        "alternatives" = [{
          "root" = "user.target",
        }, {
          "root" = "user.effective",
        }, {
          "root" = "source",
          "descend" = [{
            "field" = "user",
          }],
        }, {
          "root" = "destination",
          "descend" = [{
            "field" = "user",
          }],
        }, {
          "root" = "client.user",
        }, {
          "root" = "server.user",
        }],
      },
      "target" = ecspect_shared_23,
      "field" = "entity.relationships.supervises.user",
      "fields" = ["id", "name", "domain", "email"],
      "projection_reference" = "user.directory_supervision_ref",
    },
  },
  "%{cfg.prefix}_user_native_user_risk_static_score_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "risk_static_score_ref",
}],
    },
    "target" = {
      "root" = "user.risk.static_score",
      "value_type" = "number",
      "predicates" = {
        "numeric" = "exact_float32_integer",
      },
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.static_score",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.static_score",
        }],
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "risk.static_score",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "risk.static_score",
},
  },
  "%{cfg.prefix}_user_native_user_risk_calculated_score_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "risk_calculated_score_ref",
}],
    },
    "target" = {
      "root" = "user.risk.calculated_score",
      "value_type" = "number",
      "predicates" = {
        "numeric" = "exact_float32_integer",
      },
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.calculated_score",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.calculated_score",
        }],
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "risk.calculated_score",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "risk.calculated_score",
},
  },
  "%{cfg.prefix}_user_native_user_risk_static_score_norm_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "risk_static_score_norm_ref",
}],
    },
    "target" = {
      "root" = "user.risk.static_score_norm",
      "value_type" = "number",
      "predicates" = {
        "numeric" = "exact_float32_integer",
      },
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.static_score_norm",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.static_score_norm",
        }],
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "risk.static_score_norm",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "risk.static_score_norm",
},
  },
  "%{cfg.prefix}_user_native_user_risk_calculated_score_norm_ref" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
  "variant" = "native_user",
}, {
  "field" = "risk_calculated_score_norm_ref",
}],
    },
    "target" = {
      "root" = "user.risk.calculated_score_norm",
      "value_type" = "number",
      "predicates" = {
        "numeric" = "exact_float32_integer",
      },
      "alternatives" = [{
        "root" = "user.target",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.calculated_score_norm",
        }],
      }, {
        "root" = "user.effective",
        "value_type" = "number",
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
        "descend" = [{
          "field" = "risk.calculated_score_norm",
        }],
      }],
    },
    "within" = if cfg.parent then {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 2,
  "target_field" = "risk.calculated_score_norm",
} else {
  "kind" = "source_ancestor_reference",
  "field" = "user_ref",
  "depth" = 1,
  "target_field" = "risk.calculated_score_norm",
},
  },
  "%{cfg.prefix}_related_manager" = {
    "source" = {
      "root" = cfg.root,
      "descend" = cfg.path @ [{
  "field" = cfg.body_field,
}, {
  "field" = "related_manager_ref",
}],
    },
    "target" = {
      "root" = "event.ecspect.user_source_observation",
      "variant" = "related_manager",
    },
    "within" = if cfg.parent then ecspect_shared_47 else ecspect_shared_46,
  },
},
  source_case = fun binding =>
    let native = std.array.any (fun role => role.binding == binding) native_roles in
    let selected = if native then body.variant.cases.native_user else std.record.get binding body.variant.cases in
    (std.record.remove "fields" selected) & {fields =
      (std.record.remove "groups" selected.fields) & {groups =
        (if native then source_groups.membership_body else source_groups.body)
          & {cardinality | force = "array", fields.group_ref.required = true}
      }
    },
  source_body = (std.record.remove "dependent_values" (std.record.remove "fields" (std.record.remove "variant" body))) & {
    fields = (std.record.remove "directory" body.fields) & {
      directory =
      (std.record.remove "fields" body.fields.directory) & {fields =
        (std.record.remove "location" body.fields.directory.fields) & {location = actual_location.body}
      }
    },
    variant = (std.record.remove "cases" body.variant) & {cases =
      std.record.from_array (std.array.map (fun binding => {field = binding, value = source_case binding})
        ((std.record.fields body.variant.cases) @ ["native_user_target", "native_user_effective"]))
    },
    dependent_values = body.dependent_values @ [
      {field = "binding", equals = "native_user_target", any_of = [["user_ref"]]},
      {field = "binding", equals = "native_user_effective", any_of = [["user_ref"]]},
    ],
  },
  native_identity_selection = fun role route => {
    source = {root = "event.ecspect.process_source_observation", descend = [{field = "user", variant = role.binding}, {field = route.source_leaf}]},
    target = if role.binding == "native_user" then {root = "user.%{route.native_leaf}", value_type = "string"}
      else {root = role.root, descend = [{field = route.native_leaf}], value_type = "string"},
    within = {kind = "source_ancestor_selection", field = "user_ref", depth = 1, cases = std.record.get route.table source_slots},
  },
  source_references =
    let all = references {root = "event.ecspect.process_source_observation", path = [], parent = false, source = true, body_field = "user", prefix = "finding_process_occurrence"} in
    let native_names = std.array.filter (fun name => native_source (std.record.get name all)) (std.record.fields all) in
    let common_names = std.array.filter (fun name => !(native_source (std.record.get name all))) (std.record.fields all) in
    let slots = [
      {source_leaf = "uid_ref", native_leaf = "id", table = "user_uid"},
      {source_leaf = "alternate_uid_ref", native_leaf = "id", table = "user_alternate_uid"},
      {source_leaf = "numeric_uid_ref", native_leaf = "id", table = "user_numeric_uid"},
      {source_leaf = "name_ref", native_leaf = "name", table = "user_name"},
      {source_leaf = "email_ref", native_leaf = "email", table = "user_primary_email"},
      {source_leaf = "display_name_ref", native_leaf = "entity.display_name", table = "user_display_name"},
      {source_leaf = "directory_employee_uid_ref", native_leaf = "id", table = "directory_employee_uid"},
      {source_leaf = "directory_distinguished_name_ref", native_leaf = "id", table = "directory_distinguished_name"},
      {source_leaf = "directory_display_name_ref", native_leaf = "entity.display_name", table = "directory_display_name"},
      {source_leaf = "type_kind_ref", native_leaf = "entity.sub_type", table = "type_kind"},
      {source_leaf = "type_label_ref", native_leaf = "entity.sub_type", table = "type_label"},
      {source_leaf = "risk_level_ref", native_leaf = "risk.static_level", table = "risk_level"},
      {source_leaf = "risk_label_ref", native_leaf = "risk.static_level", table = "risk_label"},
    ] in
    c.fields {
      location = std.record.map (fun _ rule => rule & {target | force = finding_geo_target rule.target})
        (requested_location.references {
          reference_prefix = "finding_process_occurrence_actual_directory_location",
          source_root = "event.ecspect.process_source_observation",
          source_prefix = [{field = "user"}, {field = "directory"}, {field = "location"}],
          source_variant = {cases = ["process", "primary_process"]},
        }),
      own = std.record.from_array (std.array.map (fun name => {field = name, value = std.record.get name all}) common_names),
      native = c.fields (std.record.from_array (std.array.map (fun role => {
        field = role.binding,
        value = std.record.from_array (std.array.map (fun name => {
          field = "%{name}_%{role.binding}", value = source_native_reference role (std.record.get name all),
        }) native_names),
      }) native_roles)),
      identities = c.fields (std.record.from_array (std.array.map (fun role => {
        field = role.binding,
        value = std.record.from_array (std.array.map (fun route => {
          field = "finding_process_occurrence_user_%{role.binding}_%{route.source_leaf}_selection",
          value = native_identity_selection role route,
        }) (if role.binding == "native_user" then
          std.array.filter (fun route => std.array.any (fun leaf => leaf == route.source_leaf)
            ["type_kind_ref", "type_label_ref", "risk_level_ref", "risk_label_ref"]) slots
          else slots)),
      }) native_roles)),
      groups = c.fields (std.record.from_array (std.array.map (fun binding => {
        field = binding,
        value = source_groups.value_references {
          root = "event.ecspect.process_source_observation", path = [{field = "user", variant = binding}, {field = "groups"}],
          depth = 2, prefix = "finding_process_occurrence_user_%{binding}_group",
          native_target = fun leaf => if binding == "native_user" then {
            root = "user.group", descend = [{field = leaf}], value_type = "string",
          } else if binding == "native_user_target" || binding == "native_user_effective" then {
            root = if binding == "native_user_target" then "user.target" else "user.effective",
            descend = [{field = "group"}, {field = leaf}], value_type = "string",
          } else {root = "group", variant = "process_user_group", descend = [{field = leaf}], value_type = "string"},
        },
      }) ["native_user", "native_user_target", "native_user_effective", "process_effective_user", "process_real_user", "process_saved_user", "observed_identifiers"])),
    },
  source_tree_roots = std.array.map (fun leaf => {
    source = {root = "event.ecspect.process_source_observation", variant = {cases = ["process", "primary_process"]}, descend = [
      {field = "user"}, {field = leaf},
    ]},
  }) ["directory_manager_ref", "related_manager_ref"],

}
