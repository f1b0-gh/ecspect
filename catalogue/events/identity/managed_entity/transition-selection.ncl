let ecspect_shared_19 = {"field"="ecspect.target.entitlement.subject","required"=false,"untagged"={"fields"={"user.ecspect.identity.layout"={"cardinality"="scalar"}},"forbidden"=["ecspect.target.credential_collection.refs"]},"cases"={"role"={"fields"={"user.ecspect.identity.layout"={"cardinality"="scalar"},"entity.target"={"required"=true,"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"cases"={"classification_policy"={"forbidden"=["ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"file_entity"={"forbidden"=["ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"signature_developer"={"forbidden"=["ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"certificate_identity"={"forbidden"=["ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"credential"={"forbidden"=["ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"network_interface"={"fields"={"id"={"cardinality"="scalar"},"name"={},"sub_type"={},"raw.uid_numeric"={"cardinality"="scalar","raw_type"="long"},"ecspect.network_interface.mac"={"cardinality"="scalar"},"ecspect.network_interface.namespace"={"cardinality"="scalar"},"ecspect.network_interface.subnet_prefix"={"cardinality"="scalar"},"ecspect.network_interface.subnet_prefix_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"ecspect.network_interface.source"={"cardinality"="scalar","required"=true},"ecspect.network_interface.open_ports"={"cardinality"="array","fields"={"port"={"cardinality"="scalar","required"=true,"minimum"=0,"maximum"=65535},"protocol_name"={"cardinality"="scalar"},"protocol_num"={"cardinality"="scalar"},"protocol_num_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=[["protocol_num","protocol_num_decimal"]]},"ecspect.network_interface.source.uid_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.name_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.type_kind_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.type_label_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.type_unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.network_interface.source.hostname_ref"={"cardinality"="scalar"},"ecspect.network_interface.source.ip_ref"={"cardinality"="scalar"}},"any_of"=[["ecspect.network_interface.source.uid_ref"],["ecspect.network_interface.source.name_ref"],["ecspect.network_interface.source.ip_ref"],["ecspect.network_interface.mac"],["ecspect.network_interface.source.hostname_ref"]],"dependent_any_of"={"raw.uid_numeric"=[["id","ecspect.network_interface.source.uid_ref"]]},"not_together"=[["ecspect.network_interface.subnet_prefix","ecspect.network_interface.subnet_prefix_decimal"],["ecspect.network_interface.source.type_kind_ref","ecspect.network_interface.source.type_unmapped_code"]],"forbidden"=["ecspect.policy","ecspect.ai_model","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"],"dependent_values"=[{"field"="ecspect.network_interface.source.type_unmapped_code","equals"=99,"any_of"=[["ecspect.network_interface.source.type_label_ref"]]}]},"peripheral"={"fields"={"id"={"cardinality"="scalar"},"name"={"cardinality"="scalar","required"=true},"raw.uid_numeric"={"cardinality"="scalar","raw_type"="long"}},"dependent_any_of"={"raw.uid_numeric"=[["id"]]},"forbidden"=["ecspect.policy","ecspect.classification","ecspect.resource","ecspect.check","ecspect.assessment","ecspect.kb_article","ecspect.patch_timespan","ecspect.ai_model","ecspect.classification_sources","ecspect.network_interface","ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"iam_role"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"resource"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"session"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"sensor"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"ai_model"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"ai_agent"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"databucket"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"database"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"data_table"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"scim_resource"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"sso_resource"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"security_control_scan"={"forbidden"=["ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"application"={"forbidden"=["ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]},"script"={"fields"={"id"={"cardinality"="scalar"},"name"={"cardinality"="scalar"},"sub_type"={"cardinality"="scalar","allowed_values"=["windows_command_prompt","powershell","python","javascript","vbscript","unix_shell","vba"]}},"forbidden"=["ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]}},"untagged"={"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.ip"]}},"presence"={"untagged"=true,"max_occurrences"=1}},"ecspect.target.credential_collection.refs"={"cardinality"="array"}}}}} in
let ecspect_shared_20 = {"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]} in
let ecspect_shared_21 = ["ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_22 = {"id"={"cardinality"="scalar"},"name"={"cardinality"="scalar"},"sub_type"={"cardinality"="scalar","allowed_values"=["windows_command_prompt","powershell","python","javascript","vbscript","unix_shell","vba"]}} in
let ecspect_shared_23 = {"forbidden"=["ecspect.application","ecspect.network_interface.hostname","ecspect.network_interface.ip"]} in
let ecspect_shared_24 = {"field"="ecspect.context.role","required"=false,"cases"={"file_publisher"={},"signature_developer"={},"proxy_provider"={},"associated_organization"={},"organizational_unit"={},"associated_account"={},"ai_model_provider"={}}} in
let ecspect_shared_25 = {"policy"={"fields"={"event.ecspect.managed_entity.policy_ref"={"cardinality"="scalar","required"=true}},"forbidden"=["ecspect.target.entitlement.subject","ecspect.target.credential_collection.refs"]}} in
let ecspect_shared_26 = [["entity.target"],["user.target"],["group"],["organization"],["host.target"]] in
let ecspect_shared_0 = {"field"="event.ecspect.managed_entity.subject","required"=false,"untagged"={"fields"={"entity.target"={"cardinality"="scalar_or_array","presence"={"untagged"=true,"max_occurrences"=1},"fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"cases"={"admin_group"={},"sensor"=ecspect_shared_20,"classification_policy"=ecspect_shared_20,"file_entity"=ecspect_shared_20,"signature_developer"=ecspect_shared_20,"certificate_identity"=ecspect_shared_20,"credential"=ecspect_shared_20,"ai_model"=ecspect_shared_20,"session"=ecspect_shared_20,"ai_agent"=ecspect_shared_20,"network_interface"=ecspect_shared_20,"peripheral"=ecspect_shared_20,"iam_role"=ecspect_shared_20,"resource"=ecspect_shared_20,"databucket"=ecspect_shared_20,"database"=ecspect_shared_20,"data_table"=ecspect_shared_20,"scim_resource"=ecspect_shared_20,"sso_resource"=ecspect_shared_20,"security_control_scan"={"forbidden"=ecspect_shared_21},"application"={"forbidden"=ecspect_shared_21},"script"={"fields"=ecspect_shared_22,"forbidden"=ecspect_shared_21}},"untagged"=ecspect_shared_23}},"user.target"={"cardinality"="scalar_or_array"},"group"={"cardinality"="scalar_or_array","presence"={"untagged"=true,"cases"=["subject_group"],"max_occurrences"=1},"fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"cases"={"api_group"={},"subject_group"={},"policy_group"={},"process_group"={},"requested_device_group"={},"requested_user_group"={},"process_user_group"={}}}},"organization"={"cardinality"="scalar_or_array","presence"={"untagged"=true,"max_occurrences"=1},"fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"=ecspect_shared_24},"host.target"={"cardinality"="native"},"ecspect.target.entitlement.subject"={"cardinality"="scalar"}},"any_of"=ecspect_shared_26,"variant"=ecspect_shared_19,"forbidden"=["event.ecspect.managed_entity.original.policy_subject"]},"cases"=ecspect_shared_25} in
let ecspect_shared_1 = ecspect_shared_19 in
let ecspect_shared_2 = ecspect_shared_20 in
let ecspect_shared_3 = {"fields"=ecspect_shared_22,"forbidden"=ecspect_shared_21} in
let ecspect_shared_4 = ecspect_shared_21 in
let ecspect_shared_5 = {"cardinality"="scalar"} in
let ecspect_shared_6 = ecspect_shared_23 in
let ecspect_shared_7 = ecspect_shared_24 in
let ecspect_shared_8 = ecspect_shared_25 in
let ecspect_shared_9 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_10 = {"untagged"=true,"max_occurrences"=1} in
let ecspect_shared_11 = ecspect_shared_26 in
let ecspect_shared_12 = {"untagged"=true,"cases"=["subject_group"],"max_occurrences"=1} in
let ecspect_shared_13 = {"user.target"={"cardinality"="native"},"event.ecspect.managed_entity.subject"={"cardinality"="scalar"}} in
let ecspect_shared_14 = {"field"="ecspect.context.role","required"=false,"cases"={"api_group"={},"subject_group"={},"policy_group"={},"process_group"={},"process_user_group"={}}} in
let ecspect_shared_15 = {"cardinality"="scalar_or_array"} in
let ecspect_shared_16 = {"cardinality"="scalar_or_array","required"=true} in
let ecspect_shared_17 = {"cardinality"="native"} in
let ecspect_shared_18 = {"event.ecspect.user_snapshot.mode"={"cardinality"="scalar"}} in
let local_children = # transition selection; class-local source facts and source-owned constraints.
# Class-local extraction of exactly eight equal logical subject cases.
let c = import "../../../library/composition.ncl" in
let logical_subject = import "logical-subject.ncl" in
let with_logical = fun branch =>
  (std.record.remove "cases" branch) & {cases = c.fields {
    local = branch.cases,
    logical = {"logical_group" = logical_subject},
  }}
in
# An independently qualified logical action target may accompany another
# original subject. Complete native constraints remain in action-targets.ncl.
let with_secondary_logical = fun branch => branch & {
  untagged.fields."entity.target".variant.cases."logical_group" = {},
} in
let local = {
  "fields" = ecspect_shared_18,
  "variant" = {
    "field" = "event.outcome",
    "required" = false,
    "untagged" = {
      "variant" = {
        "field" = "event.ecspect.user_snapshot.mode",
        "required" = false,
        "untagged" = {
          "fields" = ecspect_shared_13,
          "variant" = ecspect_shared_0,
        },
        "cases" = {
          "observed_target_snapshots" = {
            "fields" = {
              "user.target" = ecspect_shared_16,
              "event.ecspect.managed_entity.subject" = {
                "cardinality" = "scalar",
              },
              "event.ecspect.managed_entity.original" = ecspect_shared_9,
            },
            "variant" = ecspect_shared_0,
          },
        },
      },
      "fields" = ecspect_shared_18,
    },
    "cases" = {
      "success" = {
        "variant" = {
          "field" = "event.ecspect.user_snapshot.mode",
          "required" = false,
          "untagged" = {
            "fields" = ecspect_shared_13,
            "variant" = {
              "field" = "event.ecspect.managed_entity.subject",
              "required" = false,
              "untagged" = {
                "fields" = {
                  "entity.target" = {
                    "cardinality" = "scalar_or_array",
                    "presence" = ecspect_shared_10,
                    "fields" = {
                      "ecspect.context.role" = ecspect_shared_5,
                    },
                    "variant" = {
                      "field" = "ecspect.context.role",
                      "required" = false,
                      "cases" = {
                        "admin_group" = {},
                        "sensor" = ecspect_shared_2,
                        "classification_policy" = ecspect_shared_2,
                        "file_entity" = ecspect_shared_2,
                        "signature_developer" = ecspect_shared_2,
                        "certificate_identity" = ecspect_shared_2,
                        "credential" = ecspect_shared_2,
                        "ai_model" = ecspect_shared_2,
                        "session" = ecspect_shared_2,
                        "ai_agent" = ecspect_shared_2,
                        "network_interface" = ecspect_shared_2,
                        "peripheral" = ecspect_shared_2,
                        "iam_role" = ecspect_shared_2,
                        "resource" = ecspect_shared_2,
                        "databucket" = ecspect_shared_2,
                        "database" = ecspect_shared_2,
                        "data_table" = ecspect_shared_2,
                        "scim_resource" = ecspect_shared_2,
                        "sso_resource" = ecspect_shared_2,
                        "security_control_scan" = {
                          "forbidden" = ecspect_shared_4,
                        },
                        "application" = {
                          "forbidden" = ecspect_shared_4,
                        },
                        "script" = ecspect_shared_3,
                      },
                      "untagged" = ecspect_shared_6,
                    },
                  },
                  "user.target" = ecspect_shared_15,
                  "group" = {
                    "cardinality" = "scalar_or_array",
                    "presence" = ecspect_shared_12,
                    "fields" = {
                      "ecspect.context.role" = ecspect_shared_5,
                    },
                    "variant" = ecspect_shared_14,
                  },
                  "organization" = {
                    "cardinality" = "scalar_or_array",
                    "presence" = ecspect_shared_10,
                    "fields" = {
                      "ecspect.context.role" = ecspect_shared_5,
                    },
                    "variant" = ecspect_shared_7,
                  },
                  "host.target" = ecspect_shared_17,
                  "ecspect.target.entitlement.subject" = ecspect_shared_5,
                },
                "any_of" = ecspect_shared_11,
                "variant" = ecspect_shared_1,
                "forbidden" = ["event.ecspect.managed_entity.original.policy_subject"],
              },
              "cases" = ecspect_shared_8,
            },
          },
          "cases" = {
            "observed_target_snapshots" = {
              "fields" = {
                "user.target" = ecspect_shared_16,
                "event.ecspect.managed_entity.subject" = {
                  "cardinality" = "scalar",
                },
                "event.ecspect.managed_entity.original" = ecspect_shared_9,
              },
              "variant" = {
                "field" = "event.ecspect.managed_entity.subject",
                "required" = false,
                "untagged" = {
                  "fields" = {
                    "entity.target" = {
                      "cardinality" = "scalar_or_array",
                      "presence" = ecspect_shared_10,
                      "fields" = {
                        "ecspect.context.role" = ecspect_shared_5,
                      },
                      "variant" = {
                        "field" = "ecspect.context.role",
                        "required" = false,
                        "cases" = {
                          "admin_group" = {},
                          "sensor" = ecspect_shared_2,
                          "classification_policy" = ecspect_shared_2,
                          "file_entity" = ecspect_shared_2,
                          "signature_developer" = ecspect_shared_2,
                          "certificate_identity" = ecspect_shared_2,
                          "credential" = ecspect_shared_2,
                          "ai_model" = ecspect_shared_2,
                          "session" = ecspect_shared_2,
                          "ai_agent" = ecspect_shared_2,
                          "network_interface" = ecspect_shared_2,
                          "peripheral" = ecspect_shared_2,
                          "iam_role" = ecspect_shared_2,
                          "resource" = ecspect_shared_2,
                          "databucket" = ecspect_shared_2,
                          "database" = ecspect_shared_2,
                          "data_table" = ecspect_shared_2,
                          "scim_resource" = ecspect_shared_2,
                          "sso_resource" = ecspect_shared_2,
                          "security_control_scan" = {
                            "forbidden" = ecspect_shared_4,
                          },
                          "application" = {
                            "forbidden" = ecspect_shared_4,
                          },
                          "script" = ecspect_shared_3,
                        },
                        "untagged" = ecspect_shared_6,
                      },
                    },
                    "user.target" = ecspect_shared_15,
                    "group" = {
                      "cardinality" = "scalar_or_array",
                      "presence" = ecspect_shared_12,
                      "fields" = {
                        "ecspect.context.role" = ecspect_shared_5,
                      },
                      "variant" = ecspect_shared_14,
                    },
                    "organization" = {
                      "cardinality" = "scalar_or_array",
                      "presence" = ecspect_shared_10,
                      "fields" = {
                        "ecspect.context.role" = ecspect_shared_5,
                      },
                      "variant" = ecspect_shared_7,
                    },
                    "host.target" = ecspect_shared_17,
                    "ecspect.target.entitlement.subject" = ecspect_shared_5,
                  },
                  "any_of" = ecspect_shared_11,
                  "variant" = ecspect_shared_1,
                  "forbidden" = ["event.ecspect.managed_entity.original.policy_subject"],
                },
                "cases" = ecspect_shared_8,
              },
            },
          },
        },
        "fields" = {
          "event.ecspect.iam_role_observation" = {
            "cardinality" = "array",
            "fields" = {
              "native" = {
                "cardinality" = "scalar",
                "forbidden" = ["state_mode"],
              },
            },
          },
          "event.ecspect.user_snapshot.mode" = {
            "cardinality" = "scalar",
          },
        },
      },
      "failure" = {
        "variant" = {
          "field" = "event.ecspect.user_snapshot.mode",
          "required" = false,
          "untagged" = {
            "fields" = ecspect_shared_13,
            "variant" = ecspect_shared_0,
          },
          "cases" = {
            "observed_target_snapshots" = {
              "fields" = {
                "user.target" = ecspect_shared_16,
                "event.ecspect.managed_entity.subject" = {
                  "cardinality" = "scalar",
                },
                "event.ecspect.managed_entity.original" = ecspect_shared_9,
              },
              "variant" = ecspect_shared_0,
            },
          },
        },
        "fields" = ecspect_shared_18,
      },
      "unknown" = {
        "variant" = {
          "field" = "event.ecspect.user_snapshot.mode",
          "required" = false,
          "untagged" = {
            "fields" = ecspect_shared_13,
            "variant" = ecspect_shared_0,
          },
          "cases" = {
            "observed_target_snapshots" = {
              "fields" = {
                "user.target" = ecspect_shared_16,
                "event.ecspect.managed_entity.subject" = {
                  "cardinality" = "scalar",
                },
                "event.ecspect.managed_entity.original" = ecspect_shared_9,
              },
              "variant" = ecspect_shared_0,
            },
          },
        },
        "fields" = ecspect_shared_18,
      },
    },
  },
} in
local & {
  "variant" = {
    "untagged" = {
      "variant" = {
        "untagged" = {
          "variant" = with_logical (with_secondary_logical local.variant.untagged.variant.untagged.variant)
        },
        "cases" = {
          "observed_target_snapshots" = {
            "variant" = with_logical (with_secondary_logical local.variant.untagged.variant.cases.observed_target_snapshots.variant)
          }
        }
      }
    },
    "cases" = {
      "success" = {
        "variant" = {
          "untagged" = {
            "variant" = with_logical local.variant.cases.success.variant.untagged.variant
          },
          "cases" = {
            "observed_target_snapshots" = {
              "variant" = with_logical local.variant.cases.success.variant.cases.observed_target_snapshots.variant
            }
          }
        }
      },
      "failure" = {
        "variant" = {
          "untagged" = {
            "variant" = with_logical (with_secondary_logical local.variant.cases.failure.variant.untagged.variant)
          },
          "cases" = {
            "observed_target_snapshots" = {
              "variant" = with_logical (with_secondary_logical local.variant.cases.failure.variant.cases.observed_target_snapshots.variant)
            }
          }
        }
      },
      "unknown" = {
        "variant" = {
          "untagged" = {
            "variant" = with_logical (with_secondary_logical local.variant.cases.unknown.variant.untagged.variant)
          },
          "cases" = {
            "observed_target_snapshots" = {
              "variant" = with_logical (with_secondary_logical local.variant.cases.unknown.variant.cases.observed_target_snapshots.variant)
            }
          }
        }
      }
    }
  }
}
 in
let rec admit = fun value =>
  if std.is_record value then
    let mapped_base = std.record.map (fun _ item => admit item) value in
    let mapped = if std.record.has_field "fields" value && std.is_record value.fields && std.record.has_field "group" value.fields && std.record.has_field "variant" value.fields.group && value.fields.group.variant.field == "ecspect.context.role"
      then mapped_base & {fields.group.variant.cases.managed_entity_group = {}} else mapped_base in
    if std.record.has_field "fields" value && std.record.has_field "entity.target" value.fields && std.record.has_field "variant" value.fields."entity.target" && value.fields."entity.target".variant.field == "ecspect.context.role"
    then mapped & {fields."entity.target".variant.cases.logical_group_snapshot = {}} else mapped
  else if std.is_array value then std.array.map admit value else value
in admit local_children
