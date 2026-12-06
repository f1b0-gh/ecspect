let ecspect_shared_0 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_1 = ["kernel_mode_driver","user_mode_driver","service","user_mode_application","autoload","system_extension","kernel_extension","scheduled_job"] in
let ecspect_shared_2 = {"cardinality"="scalar","min_length"=0} in
# Fixed selected startup layouts; source/native truth is qualified separately.
let legacy_body = {"fields"={"entity.sub_type"={"cardinality"="scalar","allowed_values"=ecspect_shared_1,},"ecspect.target.startup.start_type"={"cardinality"="scalar","required"=true,},},"forbidden"=["ecspect.target.startup.source_type_layout","ecspect.target.startup.source_type_unmapped_code","ecspect.target.startup.source_start_type","ecspect.target.startup.source_start_type_unmapped_code","ecspect.target.startup.source_start_type_label","ecspect.target.startup.source_run_state","ecspect.target.startup.source_run_state_unmapped_code","ecspect.target.startup.source_run_state_label","ecspect.target.startup.run_mode_observations","ecspect.target.startup.run_mode_labels"],} in
{
  "selector_fields" = {
    "ecspect.target.startup.source_layout" = {
      "cardinality" = "scalar",
    },
  },
  "variant" = {
    "field" = "ecspect.target.startup.source_layout",
    "required" = false,
    "untagged" = legacy_body,
    "cases" = {
      "legacy" = legacy_body,
      "reported" = {
        "fields" = {
          "entity.sub_type" = {},
          "ecspect.target.startup.source_type_layout" = {
            "cardinality" = "scalar",
          },
          "ecspect.target.startup.source_type_unmapped_code" = ecspect_shared_0,
          "ecspect.target.startup.source_start_type" = {
            "cardinality" = "scalar",
            "allowed_values" = ["auto", "boot", "on_demand", "disabled", "all_logins", "specific_user_login", "scheduled", "system_changed"],
          },
          "ecspect.target.startup.source_start_type_unmapped_code" = ecspect_shared_0,
          "ecspect.target.startup.source_start_type_label" = ecspect_shared_2,
          "ecspect.target.startup.source_run_state" = {
            "cardinality" = "scalar",
            "allowed_values" = ["stopped", "start_pending", "stop_pending", "running", "continue_pending", "pause_pending", "paused", "restart_pending"],
          },
          "ecspect.target.startup.source_run_state_unmapped_code" = ecspect_shared_0,
          "ecspect.target.startup.source_run_state_label" = ecspect_shared_2,
          "ecspect.target.startup.run_mode_observations" = {
            "cardinality" = "array",
            "fields" = {
              "kind" = {
                "cardinality" = "scalar",
                "allowed_values" = ["interactive", "own_process", "shared_process"],
              },
              "unmapped_code" = ecspect_shared_0,
            },
            "one_of" = [["kind"], ["unmapped_code"]],
          },
          "ecspect.target.startup.run_mode_labels" = {
            "cardinality" = "array",
            "min_length" = 0,
          },
        },
        "one_of" = [["ecspect.target.startup.source_start_type"], ["ecspect.target.startup.source_start_type_unmapped_code"]],
        "not_together" = [["ecspect.target.startup.source_run_state", "ecspect.target.startup.source_run_state_unmapped_code"]],
        "forbidden" = ["ecspect.target.startup.start_type", "ecspect.target.startup.run_state", "ecspect.target.startup.run_modes"],
        "dependent_values" = [{
          "field" = "ecspect.target.startup.source_start_type_unmapped_code",
          "equals" = 99,
          "any_of" = [["ecspect.target.startup.source_start_type_label"]],
        }, {
          "field" = "ecspect.target.startup.source_run_state_unmapped_code",
          "equals" = 99,
          "any_of" = [["ecspect.target.startup.source_run_state_label"]],
        }, {
          "field" = "ecspect.target.startup.source_type_unmapped_code",
          "equals" = 99,
          "any_of" = [["ecspect.target.startup.source_type_layout", "entity.sub_type"]],
        }, {
          "field" = "ecspect.target.startup.run_mode_observations",
          "contains" = {
            "field" = "unmapped_code",
            "equals" = 99,
          },
          "any_of" = [["ecspect.target.startup.run_mode_labels"]],
        }],
        "variant" = {
          "field" = "ecspect.target.startup.source_type_layout",
          "required" = false,
          "untagged" = {
            "forbidden" = ["entity.sub_type"],
          },
          "cases" = {
            "kind" = {
              "fields" = {
                "entity.sub_type" = {
                  "cardinality" = "array",
                  "required" = true,
                  "keyword_tuple" = [{
                    "allowed_values" = ecspect_shared_1,
                  }],
                },
              },
              "forbidden" = ["ecspect.target.startup.source_type_unmapped_code"],
            },
            "label" = {
              "fields" = {
                "entity.sub_type" = {
                  "cardinality" = "array",
                  "required" = true,
                  "keyword_tuple" = ["string"],
                },
              },
            },
            "kind_label" = {
              "fields" = {
                "entity.sub_type" = {
                  "cardinality" = "array",
                  "required" = true,
                  "keyword_tuple" = [{
                    "allowed_values" = ecspect_shared_1,
                  }, "string"],
                },
              },
              "forbidden" = ["ecspect.target.startup.source_type_unmapped_code"],
            },
          },
        },
      },
    },
  },
}
