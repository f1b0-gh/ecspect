let ecspect_shared_0 = {"kind"="target_reference","field"="parent_ref"} in
let direct = (import "requested-state.ncl").children in
let c = import "../../../library/composition.ncl" in
let existing = # observed result; class-local source facts and source-owned constraints.
{
  "dependent_any_of" = {
    "event.ecspect.managed_entity.result" = [
      ["event.ecspect.managed_entity.original"],
    ],
  },
  "fields" = {
    "event.ecspect.managed_entity.result" = {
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
      },
      "any_of" = [
        ["user_ref"],
        ["native_ref"],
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
  "record_references" = {
    "managed_result_source_user" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.result",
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
      "within" = ecspect_shared_0,
    },
    "managed_result_native_parent" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.result",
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
    "embedded_email_parent_managed_result" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.result",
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
            "variant" = "managed_result",
          },
        ],
      },
      "within" = ecspect_shared_0,
    },
    "managed_result_source_device" = {
      "source" = {
        "root" = "event.ecspect.managed_entity.result",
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
  fields."event.ecspect.managed_entity.result" | force = existing.fields."event.ecspect.managed_entity.result" & {
    fields | force = existing.fields."event.ecspect.managed_entity.result".fields & direct.actual_fields,
    any_of | force = existing.fields."event.ecspect.managed_entity.result".any_of @ [["group"], ["organization"], ["policy"]],
    dependent_any_of.location = [["native_ref"]],
  },
  record_references | force = c.fields {old = existing.record_references, children_rules = direct.record_references "result"},
  record_json_text = direct.record_json_text "result",
}
