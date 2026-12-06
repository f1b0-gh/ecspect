let ecspect_shared_0 = {"root"="host","descend"=[{"field"="id"}],"value_type"="string","alternatives"=[{"root"="host.target","descend"=[{"field"="id"}],"value_type"="string"}]} in
let ecspect_shared_1 = [{"field"="id"}] in
let ecspect_shared_2 = {"root"="related","descend"=[{"field"="hosts"}],"value_type"="string"} in
let ecspect_shared_3 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=1,"target_field"="id"} in
let ecspect_shared_4 = [{"root"="user.target"},{"root"="group","variant"={"untagged"=true,"cases"=["subject_group"]}},{"root"="organization","variant"={"untagged"=true}},{"root"="host.target"}] in
let ecspect_shared_5 = {"allowed_values"=["server","desktop","laptop","tablet","mobile","virtual","iot","browser","firewall","switch","hub","router","ids","ips","load_balancer"]} in
let ecspect_shared_6 = [{"field"="name"}] in
let ecspect_shared_7 = {"kind"="source_ancestor_reference","depth"=1,"field"="current_native_ref","target_field"="os.type"} in
let ecspect_shared_8 = [{"field"="os.type"}] in
let ecspect_shared_9 = {"root"="group","variant"="requested_device_group","alternatives"=[{"root"="entity.target","variant"="logical_group"}]} in
let ecspect_shared_10 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_11 = {"untagged"=true,"cases"=["subject_group"]} in
let ecspect_shared_12 = {"untagged"=true,"cases"=["classification_policy"]} in
let ecspect_shared_13 = [{"field"="entity.last_seen_timestamp"}] in
let ecspect_shared_14 = [{"field"="risk.calculated_level"}] in
let ecspect_shared_15 = {"root"="device","descend"=[{"field"="serial_number"}],"value_type"="string"} in
let ecspect_shared_16 = [{"field"="risk.static_level"}] in
let ecspect_shared_17 = [{"field"="ip"}] in
let ecspect_shared_18 = {"allowed_values"=["Info","Low","Medium","High","Critical"]} in
let ecspect_shared_19 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=1,"target_field"="entity.last_seen_timestamp"} in
let ecspect_shared_20 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=1,"target_field"="risk.calculated_level"} in
let ecspect_shared_21 = [{"field"="type"}] in
let ecspect_shared_22 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=1,"target_field"="risk.static_level"} in
let ecspect_shared_23 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=1,"target_field"="type"} in
let ecspect_shared_24 = {"kind"="source_ancestor_reference","field"="current_native_ref","depth"=1,"target_field"="ip"} in
let ecspect_shared_25 = {"kind"="source_ancestor_reference","field"="native_ref","depth"=0,"target_field"="id"} in
let ecspect_shared_26 = {"cases"=["observable_file","related_file","source_file","infected_file"],"untagged"=true} in
let ecspect_shared_27 = {"numeric"="exact_float32_integer"} in
let ecspect_shared_28 = [{"field"="risk.calculated_score_norm"}] in
let ecspect_shared_29 = [{"field"="entity.attributes.managed"}] in
let ecspect_shared_30 = [{"field"="risk.static_score_norm"}] in
let ecspect_shared_31 = [{"field"="risk.calculated_score"}] in
let ecspect_shared_32 = [{"field"="risk.static_score"}] in
let ecspect_shared_33 = [{"field"="instance.id"}] in
let ecspect_shared_34 = {"cardinality"="scalar","allowed_values"=["failure","unknown"]} in
let ecspect_shared_35 = [{"field"="os.version"}] in
let ecspect_shared_36 = [{"field"="os.kernel"}] in
let ecspect_shared_37 = [{"field"="hostname"}] in
let ecspect_shared_38 = [{"field"="boot.id"}] in
let ecspect_shared_39 = [{"field"="os.name"}] in
let ecspect_shared_40 = [{"field"="domain"}] in
let ecspect_shared_41 = [{"field"="region"}] in
let ecspect_shared_42 = [{"field"="mac"}] in
let ecspect_shared_43 = [{"field"="raw.uid_numeric"}] in
let ecspect_shared_44 = {"allowed_values"=["windows","linux","android","macos","ios"]} in
let ecspect_shared_45 = [{"field"="native_ref"}] in
let ecspect_shared_46 = {"root"="organization","variant"="associated_organization"} in
let ecspect_shared_47 = {"kind"="target_reference","field"="parent_ref"} in
let location_component = import "../../../library/requested-location.ncl" in
let c = import "../../../library/composition.ncl" in
# requested state; class-local source facts and source-owned constraints.
# Prospective state, distinct from actual host/device facts.
let requested = import "../../../library/requested-device.ncl" in
let local_component = {
  "dependent_any_of" = {
    "event.ecspect.managed_entity.updated" = [
      ["event.ecspect.managed_entity.original"],
    ],
  },
  "fields" = {
    "event.ecspect.managed_entity.updated" = {
      "cardinality" = "scalar",
      "fields" = {
        "device_ref" = {
          "cardinality" = "scalar",
        },
        "user_ref" = {
          "cardinality" = "scalar",
        },
        "native_ref" = {
          "cardinality" = "scalar",
        },
        "email_ref" = {
          "cardinality" = "scalar",
        },
        "state_mode" = {
          "cardinality" = "scalar",
        },
        "desired_uid" = ecspect_shared_10,
        "desired_name" = ecspect_shared_10,
        "desired_uid_numeric" = {
          "cardinality" = "scalar",
          "minimum" = -9223372036854775808,
          "maximum" = 9223372036854775807,
        },
        "desired_type" = {
          "cardinality" = "scalar",
        },
        "desired_type_label" = ecspect_shared_10,
        "unmapped_desired_type_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
        "desired_version" = ecspect_shared_10,
        "desired_data_json" = {
          "cardinality" = "scalar",
        },
        "uid_ref" = {
          "cardinality" = "scalar",
        },
        "name_ref" = {
          "cardinality" = "scalar",
        },
        "uid_numeric_ref" = {
          "cardinality" = "scalar",
        },
        "uid_numeric_decimal_ref" = {
          "cardinality" = "scalar",
        },
      },
      "any_of" = [
        ["user_ref"],
        ["native_ref"],
      ],
      "dependent_any_of" = {
        "desired_uid_numeric" = [
          ["desired_uid"],
          ["uid_ref"],
        ],
        "uid_numeric_ref" = [
          ["uid_ref"],
          ["desired_uid"],
        ],
        "uid_numeric_decimal_ref" = [
          ["uid_ref"],
          ["desired_uid"],
        ],
        "state_mode" = [
          ["desired_uid"],
          ["desired_name"],
          ["user_ref"],
          ["uid_ref"],
          ["name_ref"],
          ["desired_device"],
          ["device_ref"],
        ],
      },
      "not_together" = [
        ["desired_type", "unmapped_desired_type_code"],
        ["desired_uid", "uid_ref"],
        ["desired_name", "name_ref"],
        ["desired_uid_numeric", "uid_numeric_ref"],
        ["desired_uid_numeric", "uid_numeric_decimal_ref"],
        ["uid_numeric_ref", "uid_numeric_decimal_ref"],
        ["desired_device", "device_ref"],
      ],
      "variant" = {
        "field" = "state_mode",
        "required" = false,
        "untagged" = {
          "forbidden" = [
            "desired_uid",
            "desired_name",
            "desired_uid_numeric",
            "desired_type",
            "desired_type_label",
            "unmapped_desired_type_code",
            "desired_version",
            "desired_data_json",
            "uid_ref",
            "name_ref",
            "uid_numeric_ref",
            "uid_numeric_decimal_ref",
            "desired_device",
          ],
        },
        "cases" = {
          "intended_update" = {
            "fields" = {
              "native_ref" = {
                "cardinality" = "scalar",
                "required" = true,
              },
              "desired_uid" = ecspect_shared_10,
              "desired_name" = ecspect_shared_10,
              "user_ref" = {
                "cardinality" = "scalar",
              },
              "uid_ref" = {
                "cardinality" = "scalar",
              },
              "name_ref" = {
                "cardinality" = "scalar",
              },
            },
          },
        },
      },
    },
  },
  "if_present" = {
    "event.ecspect.managed_entity.updated.state_mode" = {
      "fields" = {
        "event.outcome" = ecspect_shared_34,
      },
    },
    "event.ecspect.managed_entity.updated.desired_device" = {
      "fields" = {
        "event.ecspect.managed_entity.updated" = {
          "cardinality" = "scalar",
          "fields" = {
            "state_mode" = {
              "cardinality" = "scalar",
              "required" = true,
              "allowed_values" = ["intended_update"],
            },
          },
        },
        "event.outcome" = ecspect_shared_34,
      },
    },
  },
  "record_json_text" = {
    "managed_intended_data" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "variant" = "intended_update",
        "descend" = [
          {
            "field" = "desired_data_json",
          },
        ],
      },
    },
  },
  "record_references" = {
    "requested_device_owner_user" = {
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
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = {"cases" = ["requested_device_owner", "requested_device_owner_profile"]},
      },
      "within" = {
        "kind" = "target_ancestor_reference",
        "depth" = 1,
        "field" = "parent_ref",
      },
    },
    "requested_device_group_refs" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "group_refs",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
    "requested_device_pool_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "pool_ref",
          },
        ],
      },
      "target" = ecspect_shared_9,
    },
    "managed_intended_source_user_parent" = {
      source = {
        root = "event.ecspect.user_source_observation",
        variant = "intended_updated_user",
        descend = [{field = "parent_ref"}],
      },
      target = {
        root = "event.ecspect.managed_entity.updated",
        variant = "intended_update",
      },
      within = {kind = "target_reference", field = "user_ref"},
    },
    "managed_updated_source_user" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = {"cases" = ["managed_entity_user", "intended_updated_user"]},
      },
      "within" = ecspect_shared_47,
    },
    "managed_updated_native_parent" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = ecspect_shared_45,
        "variant" = {
          "untagged" = true,
        },
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "alternatives" = ecspect_shared_4,
      },
    },
    "embedded_email_parent_managed_updated" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "email_ref",
          },
        ],
      },
      "target" = {
        "root" = "email",
        "variant" = "source_email",
        "descend" = [
          {
            "field" = "ecspect.source",
            "variant" = "managed_updated",
          },
        ],
      },
      "within" = ecspect_shared_47,
    },
    "managed_intended_current_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "variant" = "intended_update",
        "descend" = ecspect_shared_45,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_12,
        "alternatives" = ecspect_shared_4,
      },
    },
    "managed_intended_actual_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "variant" = "intended_update",
        "descend" = [
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_12,
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
          },
          {
            "root" = "group",
            "variant" = ecspect_shared_11,
            "descend" = ecspect_shared_1,
            "value_type" = "string",
          },
          {
            "root" = "organization",
            "variant" = {
              "untagged" = true,
            },
            "descend" = ecspect_shared_1,
            "value_type" = "string",
          },
          {
            "root" = "host.target",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
          },
        ],
        "descend" = ecspect_shared_1,
        "value_type" = "string",
      },
      "within" = ecspect_shared_25,
    },
    "managed_intended_actual_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "variant" = "intended_update",
        "descend" = [
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_12,
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_6,
            "value_type" = "string",
          },
          {
            "root" = "group",
            "variant" = ecspect_shared_11,
            "descend" = ecspect_shared_6,
            "value_type" = "string",
          },
          {
            "root" = "organization",
            "variant" = {
              "untagged" = true,
            },
            "descend" = ecspect_shared_6,
            "value_type" = "string",
          },
          {
            "root" = "host.target",
            "descend" = ecspect_shared_6,
            "value_type" = "string",
          },
        ],
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "native_ref",
        "depth" = 0,
        "target_field" = "name",
      },
    },
    "managed_intended_actual_uid_numeric_decimal_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "variant" = "intended_update",
        "descend" = [
          {
            "field" = "uid_numeric_decimal_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_12,
        "alternatives" = [
          {
            "root" = "user.target",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "group",
            "variant" = ecspect_shared_11,
            "descend" = ecspect_shared_1,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "organization",
            "variant" = {
              "untagged" = true,
            },
            "descend" = ecspect_shared_1,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
          {
            "root" = "host.target",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
        "descend" = ecspect_shared_1,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_25,
    },
    "managed_intended_actual_uid_numeric_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "variant" = "intended_update",
        "descend" = [
          {
            "field" = "uid_numeric_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_12,
        "descend" = ecspect_shared_43,
        "value_type" = "number",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "native_ref",
        "depth" = 0,
        "target_field" = "raw.uid_numeric",
      },
    },
    "managed_updated_source_device" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "device_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.host_observation",
      },
      "requires" = ["source_context"],
    },
    "requested_device_current_primary" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
            "variant" = "primary",
          },
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
      },
    },
    "requested_device_current_target" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
            "variant" = "target",
          },
          {
            "field" = "current_native_ref",
          },
        ],
      },
      "target" = {
        "root" = "host.target",
      },
    },
    "requested_device_device_native_boot_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "boot_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_38,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "boot.id",
      },
    },
    "requested_device_device_native_namespace_pid" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "namespace_pid_ref",
          },
        ],
      },
      "target" = {
        "root" = "process",
        "descend" = [
          {
            "field" = "vpid",
          },
        ],
        "value_type" = "number",
        "alternatives" = [
          {
            "root" = "process",
            "descend" = [
              {
                "field" = "parent",
              },
              {
                "field" = "vpid",
              },
            ],
            "value_type" = "number",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "namespace_process_ref",
        "depth" = 1,
        "target_field" = "vpid",
      },
    },
    "requested_device_host_observation_managed_value" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "managed_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_29,
        "value_type" = "boolean",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_29,
            "value_type" = "boolean",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "entity.attributes.managed",
      },
    },
    "requested_device_host_observation_last_seen_time_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "last_seen_time_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_13,
        "value_type" = "number",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_13,
            "value_type" = "number",
          },
        ],
      },
      "within" = ecspect_shared_19,
    },
    "requested_device_host_observation_last_seen_time_dt_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "last_seen_time_dt_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_13,
        "value_type" = "date_text",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_13,
            "value_type" = "date_text",
          },
        ],
      },
      "within" = ecspect_shared_19,
    },
    "requested_device_device_native_risk_static_level_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_static_level_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_16,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_16,
            "value_type" = "string",
            "predicates" = ecspect_shared_18,
          },
        ],
        "predicates" = ecspect_shared_18,
      },
      "within" = ecspect_shared_22,
    },
    "requested_device_device_native_risk_calculated_level_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_calculated_level_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_14,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_14,
            "value_type" = "string",
            "predicates" = ecspect_shared_18,
          },
        ],
        "predicates" = ecspect_shared_18,
      },
      "within" = ecspect_shared_20,
    },
    "requested_device_device_native_risk_static_label_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_static_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_16,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_16,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_22,
    },
    "requested_device_device_native_risk_calculated_label_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_calculated_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_14,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_14,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_20,
    },
    "requested_device_device_native_risk_static_score_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_static_score_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_32,
        "value_type" = "number",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_32,
            "value_type" = "number",
            "predicates" = ecspect_shared_27,
          },
        ],
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "risk.static_score",
      },
    },
    "requested_device_device_native_risk_calculated_score_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_calculated_score_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_31,
        "value_type" = "number",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_31,
            "value_type" = "number",
            "predicates" = ecspect_shared_27,
          },
        ],
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "risk.calculated_score",
      },
    },
    "requested_device_device_native_risk_static_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_static_score_norm_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_30,
        "value_type" = "number",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_30,
            "value_type" = "number",
            "predicates" = ecspect_shared_27,
          },
        ],
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "risk.static_score_norm",
      },
    },
    "requested_device_device_native_risk_calculated_score_norm_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "risk_calculated_score_norm_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_28,
        "value_type" = "number",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_28,
            "value_type" = "number",
            "predicates" = ecspect_shared_27,
          },
        ],
        "predicates" = {
          "numeric" = "exact_float32_integer",
        },
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "risk.calculated_score_norm",
      },
    },
    "requested_device_device_identity_device_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "device_ref",
          },
        ],
      },
      "target" = {
        "root" = "device",
      },
    },
    "requested_device_device_identity_eid_device_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "eid_device_ref",
          },
        ],
      },
      "target" = {
        "root" = "device",
      },
    },
    "requested_device_device_identity_iccid_device_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "iccid_device_ref",
          },
        ],
      },
      "target" = {
        "root" = "device",
      },
    },
    "requested_device_device_identity_vendor_organization_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "vendor_organization_ref",
          },
        ],
      },
      "target" = ecspect_shared_46,
    },
    "requested_device_device_identity_model_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "model_ref",
          },
        ],
      },
      "target" = {
        "root" = "device",
        "descend" = [
          {
            "field" = "model.name",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "device_ref",
        "depth" = 1,
        "target_field" = "model.name",
      },
    },
    "requested_device_device_identity_model_identifier_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "model_identifier_ref",
          },
        ],
      },
      "target" = {
        "root" = "device",
        "descend" = [
          {
            "field" = "model.identifier",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "device_ref",
        "depth" = 1,
        "target_field" = "model.identifier",
      },
    },
    "requested_device_device_identity_vendor_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "vendor_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "device",
        "descend" = [
          {
            "field" = "vendor.name",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "device_ref",
        "depth" = 1,
        "target_field" = "vendor.name",
      },
    },
    "requested_device_device_identity_vendor_organization_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "vendor_organization_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_organization",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "vendor_organization_ref",
        "depth" = 1,
        "target_field" = "name",
      },
    },
    "requested_device_device_identity_eid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "eid_ref",
          },
        ],
      },
      "target" = ecspect_shared_15,
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "eid_device_ref",
        "depth" = 1,
        "target_field" = "serial_number",
      },
    },
    "requested_device_device_identity_iccid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "iccid_ref",
          },
        ],
      },
      "target" = ecspect_shared_15,
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "iccid_device_ref",
        "depth" = 1,
        "target_field" = "serial_number",
      },
    },
    "requested_device_host_observation_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_alternate_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "alternate_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "long_decimal",
            },
          },
        ],
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_os_machine_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os_machine_uuid_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "uuid",
            },
          },
        ],
        "predicates" = {
          "lexical" = "uuid",
        },
      },
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_hostname_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "hostname_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_37,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "hostname",
      },
    },
    "requested_device_host_observation_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_6,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "name",
      },
    },
    "requested_device_host_observation_domain_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "domain_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_40,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_40,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "domain",
      },
    },
    "requested_device_host_observation_imei_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "imei_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_imei_refs" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "imei_refs",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_meid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "meid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_udid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "udid_ref",
          },
        ],
      },
      "target" = ecspect_shared_0,
      "within" = ecspect_shared_3,
    },
    "requested_device_host_observation_type_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "type_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_21,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_21,
            "value_type" = "string",
            "predicates" = ecspect_shared_5,
          },
        ],
        "predicates" = ecspect_shared_5,
      },
      "within" = ecspect_shared_23,
    },
    "requested_device_host_observation_type_label_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_21,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_21,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_23,
    },
    "requested_device_host_observation_ip_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "ip_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_17,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_17,
            "value_type" = "string",
          },
        ],
      },
      "within" = ecspect_shared_24,
    },
    "requested_device_host_observation_mac_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "mac_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_42,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_42,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "canonical_mac48",
            },
          },
        ],
        "predicates" = {
          "lexical" = "canonical_mac48",
        },
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "current_native_ref",
        "depth" = 1,
        "target_field" = "mac",
      },
    },
    "requested_device_host_observation_scoped_ip_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "scoped_ip_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_17,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_17,
            "value_type" = "string",
            "predicates" = {
              "lexical" = "ipv6_address",
            },
          },
        ],
        "predicates" = {
          "lexical" = "ipv6_address",
        },
      },
      "within" = ecspect_shared_24,
    },
    "requested_device_host_context_nic_organization" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "nic_organization_ref",
          },
        ],
      },
      "target" = ecspect_shared_46,
    },
    "requested_device_host_context_nic_vendor" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "nic_vendor_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_organization",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "nic_organization_ref",
        "depth" = 1,
        "target_field" = "name",
      },
    },
    "requested_device_host_context_vlan" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "vlan_ref",
          },
        ],
      },
      "target" = {
        "root" = "network.vlan.id",
        "value_type" = "string",
      },
    },
    "requested_device_host_context_region" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "region_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_41,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_41,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "cloud_ref",
        "depth" = 1,
        "target_field" = "region",
      },
    },
    "requested_device_cloud_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "cloud_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "alternatives" = [
          {
            "root" = "cloud.target",
          },
        ],
      },
    },
    "requested_device_interface_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "interface_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
      },
    },
    "requested_device_instance_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "instance_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_33,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_33,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "cloud_ref",
        "depth" = 1,
        "target_field" = "instance.id",
      },
    },
    "requested_device_interface_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "interface_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "interface_ref",
        "depth" = 1,
        "target_field" = "id",
      },
    },
    "requested_device_interface_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "interface_name_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "interface_ref",
        "depth" = 1,
        "target_field" = "name",
      },
    },
    "requested_device_related_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_uid_alt_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_uid_alt_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_name_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_hostname_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_hostname_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_instance_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_instance_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_imei_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_imei_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_imei_refs" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_imei_refs",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_meid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_meid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_udid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_udid_ref",
          },
        ],
      },
      "target" = ecspect_shared_2,
    },
    "requested_device_related_os_machine_uuid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_os_machine_uuid_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = [
          {
            "field" = "hosts",
          },
        ],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "uuid",
        },
      },
    },
    "requested_device_related_ip_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "related_ip_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = ecspect_shared_17,
        "value_type" = "string",
      },
    },
    "requested_device_os_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os",
          },
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_39,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_39,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "current_native_ref",
        "target_field" = "os.name",
      },
    },
    "requested_device_os_version_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os",
          },
          {
            "field" = "version_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_35,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_35,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "current_native_ref",
        "target_field" = "os.version",
      },
    },
    "requested_device_os_kernel_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os",
          },
          {
            "field" = "kernel_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_36,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_36,
            "value_type" = "string",
          },
        ],
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "current_native_ref",
        "target_field" = "os.kernel",
      },
    },
    "requested_device_os_family_base" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os",
            "variant" = {
              "untagged" = true,
            },
          },
          {
            "field" = "family_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
        "predicates" = ecspect_shared_44,
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
            "predicates" = ecspect_shared_44,
          },
        ],
      },
      "within" = ecspect_shared_7,
    },
    "requested_device_os_family_windows_mobile" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os",
            "variant" = "windows_mobile",
          },
          {
            "field" = "family_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["windows"],
        },
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
            "predicates" = {
              "allowed_values" = ["windows"],
            },
          },
        ],
      },
      "within" = ecspect_shared_7,
    },
    "requested_device_os_family_ipados" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os",
            "variant" = "ipados",
          },
          {
            "field" = "family_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["ios"],
        },
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
            "predicates" = {
              "allowed_values" = ["ios"],
            },
          },
        ],
      },
      "within" = ecspect_shared_7,
    },
    "requested_device_os_family_unix" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "os",
            "variant" = {
              "cases" = ["solaris", "aix", "hp_ux"],
            },
          },
          {
            "field" = "family_ref",
          },
        ],
      },
      "target" = {
        "root" = "host",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["unix"],
        },
        "alternatives" = [
          {
            "root" = "host.target",
            "descend" = ecspect_shared_8,
            "value_type" = "string",
            "predicates" = {
              "allowed_values" = ["unix"],
            },
          },
        ],
      },
      "within" = ecspect_shared_7,
    },
    "requested_device_image_file" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "image",
          },
          {
            "field" = "file_ref",
          },
        ],
      },
      "target" = {
        "root" = "file",
        "variant" = ecspect_shared_26,
      },
    },
    "requested_device_image_path" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "image",
          },
          {
            "field" = "path_ref",
          },
        ],
      },
      "target" = {
        "root" = "file",
        "descend" = [
          {
            "field" = "path",
          },
        ],
        "variant" = ecspect_shared_26,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "file_ref",
        "target_field" = "path",
      },
    },
    "requested_device_image_native_owner" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "image",
          },
          {
            "field" = "native_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
      },
    },
    "requested_device_image_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "image",
          },
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "descend" = ecspect_shared_1,
        "variant" = {
          "untagged" = true,
        },
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "native_ref",
        "target_field" = "id",
      },
    },
    "requested_device_image_name_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "image",
          },
          {
            "field" = "name_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "descend" = ecspect_shared_6,
        "variant" = {
          "untagged" = true,
        },
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "native_ref",
        "target_field" = "name",
      },
    },
    "requested_device_image_numeric_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.updated",
        "descend" = [
          {
            "field" = "desired_device",
          },
          {
            "field" = "image",
          },
          {
            "field" = "numeric_uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "descend" = ecspect_shared_43,
        "variant" = {
          "untagged" = true,
        },
        "value_type" = "number",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 2,
        "field" = "native_ref",
        "target_field" = "raw.uid_numeric",
      },
    },
  },
} in
let existing = local_component & {record_json_text | force = c.fields {existing = local_component.record_json_text, children = requested.record_json_text}, record_references | force = c.fields {existing = local_component.record_references, children = requested.record_references, location = location_component.references {
  "reference_prefix" = "requested_device_location",
  "source_root" = "event.ecspect.managed_entity.updated",
  "source_prefix" = [{
    "field" = "desired_device",
  }, {
    "field" = "location",
  }],
}}, fields = std.record.map (fun name value =>
  if name == "event.ecspect.managed_entity.updated"
  then value & {fields | force = value.fields & {desired_device = requested.body}}
  else value) local_component.fields} in

# Direct children share the complete requested bodies. Actual states explicitly
# forbid prospective leaves; a child selection never confers a native role.
let groups = import "../../../library/requested-device/groups.ncl" in
let organizations = import "../../../library/requested-device/organization.ncl" in
let policies = import "../../../library/requested-device/agent-policies.ncl" in
let policy_groups = import "../../../library/requested-device/agent-policy-groups.ncl" in
let actual_location = import "../../../library/actual-directory-location.ncl" in
let prospective_leaves = fun body => std.array.filter (fun key => std.string.is_match "^desired_" key) (std.record.fields body.fields) in
let actual = fun body => body & {forbidden = prospective_leaves body} in
let policy_body = policies.body & {
  cardinality | force = "scalar",
  fields.group | force = groups.pool_body,
  dependent_any_of.desired_numeric_identifier | force = [["desired_identifier"], ["uid_ref"]],
} in
let actual_policy = actual policy_body & {fields.group | force = actual groups.pool_body} in
let actual_place = actual_location.body & {
  fields.native_owner_kind.allowed_values | force = ["target_host"],
  variant.cases | force = {target_host = actual_location.body.variant.cases.target_host},
} in
let child_fields = {group = groups.pool_body, organization = organizations.body, policy = policy_body} in
let observed_fields = {group = actual groups.pool_body, organization = actual organizations.body, policy = actual_policy, location = actual_place} in
# Keep each native target and same-owner guard; only source ancestry changes.
let rebase = fun state slot drop rules => std.record.map (fun name rule =>
  let path = std.array.slice drop (std.array.length rule.source.descend) rule.source.descend in
  let first = std.array.at 0 path in
  (std.record.remove "source" (if std.record.has_field "within" rule then std.record.remove "within" rule else rule)) & {
    source = (std.record.remove "descend" (std.record.remove "root" rule.source)) & {root = "event.ecspect.managed_entity.%{state}", descend = [(std.record.remove "field" first) & {field = slot}] @ std.array.slice 1 (std.array.length path) path},
  } & (if std.record.has_field "within" rule && std.record.has_field "depth" rule.within
    then {within | force = (std.record.remove "depth" rule.within) & {depth = rule.within.depth - drop}}
    else {})
) rules in
let group_rules = fun state slot => std.record.map (fun name rule =>
  if rule.target.root == "group" then (std.record.remove "target" rule) & {target = (std.record.remove "variant" rule.target) & {variant = "managed_entity_group"}}
  else if rule.target.root == "entity.target" then (std.record.remove "target" rule) & {target = (std.record.remove "variant" rule.target) & {variant = {untagged = true, cases = ["logical_group", "logical_group_snapshot"]}}}
  else rule
) (rebase state slot 1 (std.record.filter (fun name _ => std.string.is_match "^desired_pool_" name) groups.record_references)) in
let direct_location = fun state slot => location_component.references {
  reference_prefix = "direct_%{state}_%{slot}", source_root = "event.ecspect.managed_entity.%{state}", source_prefix = [{field = slot}],
} in
let actual_location_refs = fun state => std.record.filter (fun name rule =>
  !std.record.has_field "variant" (std.array.at 0 rule.source.descend) || (std.array.at 0 rule.source.descend).variant == "target_host"
) (direct_location state "location") in
let policy_group_roles = fun state => std.record.map (fun name rule =>
  (std.record.remove "source" (std.record.remove "target" (std.record.remove "within" rule))) & {
    source = (std.record.remove "descend" rule.source) & {descend = [{field = "policy"}] @ rule.source.descend},
    target = (std.record.remove "variant" rule.target) & {variant = "policy_group"},
    within = (std.record.remove "depth" rule.within) & {depth = 2},
  }
) (std.record.filter (fun name _ => std.string.is_match "_source_role$" name) (group_rules state "group")) in
let policy_uid_roles = fun state => c.fields (std.record.map (fun name rule =>
  if std.array.elem name ["requested_policy_generating_policy_uid_ref", "requested_policy_generating_policy_numeric_uid_ref"] then {
    "%{name}_source_role" = (std.record.remove "within" (std.record.remove "target" rule)) & {
      target = if std.record.has_field "predicates" rule.target then std.record.remove "predicates" rule.target else rule.target,
      within = {kind = "source_ancestor_selection", field = "native_ref", depth = 1, cases = [
        {selectors = {"ecspect.definition.identity_layout" = {absent = true}}, target_field = "id"},
        {selectors = {"ecspect.definition.identity_layout" = ["producer_numeric"]}, target_field = "id", index = if name == "requested_policy_generating_policy_uid_ref" then 0 else 1},
      ]},
    },
  } else {}
) (rebase state "policy" 2 policies.record_references)) in
let refs = fun state => c.fields {
  group = std.record.map (fun name rule => rule) (group_rules state "group"),
  organization = rebase state "organization" 1 organizations.record_references,
  policy = rebase state "policy" 2 policies.record_references,
  policy_group = rebase state "policy" 2 policy_groups.record_references,
  policy_group_positions = c.fields (std.record.map (fun name rule => {"policy_group_%{name}" = rule}) (policy_group_roles state)),
  policy_positions = policy_uid_roles state,
  location = actual_location_refs state,
  location_parent = {
    exact_managed_host_location = {
      source = {root = "event.ecspect.managed_entity.%{state}", descend = [{field = "location", variant = "target_host"}, {field = "native_geo_ref"}]},
      target = {root = "host.target", descend = [{field = "geo"}]},
      within = {kind = "source_ancestor_reference", depth = 0, field = "native_ref", target_field = "geo"},
    },
  },
} in
let rename = fun state rules => c.fields (std.record.map (fun name rule => {"managed_%{state}_%{name}" = rule}) rules) in
let json_rules = fun state => rename state (rebase state "policy" 2 policies.record_json_text) in
let augmented = existing.fields."event.ecspect.managed_entity.updated" in
let intended_minimum = [["desired_uid"], ["desired_name"], ["uid_ref"], ["name_ref"], ["user_ref"], ["device_ref"], ["desired_device"], ["group"], ["organization"], ["policy"]] in
existing & {
  children = {
    actual_fields = observed_fields,
    record_references = fun state => rename state (refs state),
    record_json_text = json_rules,
  },
  fields."event.ecspect.managed_entity.updated" | force = (std.record.remove "any_of" augmented) & {
    fields | force = augmented.fields & child_fields & {location = actual_place, desired_location = location_component.body},
    dependent_any_of.state_mode | force = intended_minimum,
    dependent_any_of.location = [["native_ref"]],
    not_together | force = augmented.not_together @ [["location", "desired_location"]],
    # Intended source identity needs no fabricated current native parent.
    # The observed branch retains its previous minimum plus the explicit children.
    variant.cases.intended_update.fields.native_ref.required | force = false,
    variant.cases.intended_update.fields = {
      device_ref = {cardinality = "scalar"},
      desired_device = {cardinality = "scalar"},
      group = {cardinality = "scalar"},
      organization = {cardinality = "scalar"},
      policy = {cardinality = "scalar"},
    },
    variant.cases.intended_update.any_of = intended_minimum,
    variant.untagged.fields = observed_fields & {native_ref = {cardinality = "scalar"}, user_ref = {cardinality = "scalar"}},
    variant.untagged.any_of = augmented.any_of @ [["group"], ["organization"], ["policy"]],
    variant.untagged.forbidden | force = augmented.variant.untagged.forbidden @ ["desired_location"],
  },
  record_references | force = c.fields {old = existing.record_references, children = rename "updated" (refs "updated"), requested_location = direct_location "updated" "desired_location"},
  record_json_text | force = c.fields {old = existing.record_json_text, children = json_rules "updated"},
}
