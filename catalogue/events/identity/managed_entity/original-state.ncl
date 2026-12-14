let ecspect_shared_0 = {"cardinality"="scalar","allowed_values"=[true]} in
let ecspect_shared_1 = {"kind"="target_reference","field"="parent_ref"} in
let direct = (import "requested-state.ncl").children in
let c = import "../../../library/composition.ncl" in
let existing = # original state; class-local source facts and source-owned constraints.
{
  "fields" = {
    "event.ecspect.managed_entity.original" = {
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
        "policy_subject" = ecspect_shared_0,
        "email_ref" = {
          "cardinality" = "scalar",
        },
        "logical_group_subject" = ecspect_shared_0,
      },
      "any_of" = [
        ["user_ref"],
        ["native_ref"],
        ["policy_subject"],
        ["logical_group_subject"],
      ],
      "not_together" = [
        ["policy_subject", "native_ref"],
        ["logical_group_subject", "native_ref"],
        ["logical_group_subject", "policy_subject"],
        ["logical_group_subject", "user_ref"],
      ],
      "forbidden" = [
        "state_mode",
        "desired_uid",
        "desired_name",
        "desired_uid_numeric",
        "desired_type",
        "desired_type_label",
        "unmapped_desired_type_code",
        "desired_version",
        "desired_data_json",
        "desired_device",
      ],
    },
  },
  "if_present" = {
    "event.ecspect.managed_entity.original.logical_group_subject" = {
      "fields" = {
        "event.ecspect.managed_entity.subject" = {
          "cardinality" = "scalar",
          "required" = true,
          "allowed_values" = ["logical_group"],
        },
        "event.ecspect.managed_entity.logical_group_ref" = {
          "cardinality" = "scalar",
          "required" = true,
        },
      },
    },
  },
  "record_references" = {
    "managed_original_source_user" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.original",
        "descend" = [
          {
            "field" = "user_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "managed_entity_user",
      },
      "within" = ecspect_shared_1,
    },
    "managed_original_native_parent" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.original",
        "descend" = [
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
        "alternatives" = [
          {
            "root" = "user.target",
          },
          {
            "root" = "group",
            "variant" = {
              "untagged" = true,
              "cases" = ["subject_group"],
            },
          },
          {
            "root" = "organization",
            "variant" = {
              "untagged" = true,
            },
          },
          {
            "root" = "host.target",
          },
        ],
      },
    },
    "embedded_email_parent_managed_original" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.original",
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
            "variant" = "managed_original",
          },
        ],
      },
      "within" = ecspect_shared_1,
    },
    "managed_original_source_device" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.original",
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
  },
}
 in
existing & {
  fields."event.ecspect.managed_entity.original" | force = existing.fields."event.ecspect.managed_entity.original" & {
    fields | force = existing.fields."event.ecspect.managed_entity.original".fields & direct.actual_fields,
    any_of | force = existing.fields."event.ecspect.managed_entity.original".any_of @ [["group"], ["organization"], ["policy"]],
    dependent_any_of.location = [["native_ref"]],
  },
  record_references | force = c.fields {old = existing.record_references, children_rules = direct.record_references "original"},
  record_json_text = direct.record_json_text "original",
}
