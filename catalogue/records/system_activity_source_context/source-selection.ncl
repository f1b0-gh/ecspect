let ecspect_shared_0 = {"fields"={"name"={"cardinality"="scalar","required"=true,"min_length"=0},"type"={"cardinality"="scalar","allowed_values"=["file","dir","char_device","block_device","socket","fifo","symlink"]},"ecspect.kind.unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.kind.label"={"cardinality"="scalar"}},"one_of"=[["type"],["ecspect.kind.unmapped_code"]],"dependent_values"=[{"field"="ecspect.kind.unmapped_code","equals"=99,"any_of"=[["ecspect.kind.label"]]}]} in
let ecspect_shared_1 = {"native_scope"={"cardinality"="scalar"},"type_unresolved"={"cardinality"="scalar"},"type_ref"={"cardinality"="scalar"},"category_unresolved"={"cardinality"="scalar"},"category_label"={"cardinality"="scalar"},"error_control_unresolved"={"cardinality"="scalar"},"error_control_label"={"cardinality"="scalar"},"start_type_unresolved"={"cardinality"="scalar"},"start_type_label"={"cardinality"="scalar"}} in
let ecspect_shared_2 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_3 = {"cardinality"="scalar","required"=true} in
# Exact twelve-class structural dispatch; source minima stay separate from optional containing bodies.
let c = import "../../library/composition.ncl" in
let module_body = (import "../../library/catalogue/module-body.ncl") true in
let script_body = (import "../../library/catalogue/script-body.ncl") true in
let actor_requirements = {
  "event.ecspect.actor_observation" = {
    "cardinality" = "array",
    "required" = true,
    "min_items" = 1,
  },
  "ecspect.target.event.actor_observation_ref" = {
    "cardinality" = "scalar",
    "required" = true,
  },
} in
{
  "format_version" = 1,
  "fields" = {
    "event.ecspect.source_schema.classification.schema_class" = {
      "cardinality" = "scalar",
      "required" = true,
      "allowed_values" = ["clipboard_activity", "device_power_state_activity", "file_activity", "memory_activity", "module_activity", "peripheral_activity", "process_activity", "scheduled_job_activity", "script_activity", "win/registry_key_activity", "win/registry_value_activity", "win/windows_service_activity"],
    },
  },
  "variant" = {
    "field" = "event.ecspect.source_schema.classification.schema_class",
    "required" = true,
    "cases" = {
      "clipboard_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "event.ecspect.clipboard.source_present" = {
              "cardinality" = "scalar",
              "required" = true,
              "allowed_values" = [true],
            },
          } },
      },
      "device_power_state_activity" = {
        "fields" = {},
      },
      "file_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "file" = {
              "cardinality" = "scalar_or_array",
              "required" = true,
              "presence" = {
                "untagged" = true,
                "max_occurrences" = 1,
                "cases" = ["source_file"],
              },
              "fields" = {
                "ecspect.context.role" = {
                  "cardinality" = "scalar",
                },
              },
              "variant" = {
                "field" = "ecspect.context.role",
                "untagged" = ecspect_shared_0,
                "cases" = {
                  "malware_path" = {
                    "fields" = {},
                  },
                  "infected_file" = {
                    "fields" = {},
                  },
                  "file_fingerprint" = {
                    "fields" = {},
                  },
                  "certificate_fingerprint" = {
                    "fields" = {},
                  },
                  "source_file" = ecspect_shared_0,
                  "related_file" = {
                    "fields" = {},
                  },
                  "observable_file" = {
                    "fields" = {},
                  },
                },
                "required" = false,
              },
            },
          } },
      },
      "memory_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "event.ecspect.process_relationships.primary_ref" = ecspect_shared_3,
          } },
      },
      "module_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "ecspect.target.module" = module_body.fields."ecspect.target.module" & { cardinality = "scalar", dependent_values = [{
  "field" = "unmapped_load_type_code",
  "equals" = 99,
  "any_of" = [["load_type_label"]],
}] },
          } },
      },
      "peripheral_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "ecspect.target.event.peripheral_ref" = ecspect_shared_3,
          } },
      },
      "process_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "event.ecspect.process_relationships.primary_ref" = ecspect_shared_3,
          } },
      },
      "scheduled_job_activity" = {
        "fields" = {
          "event.ecspect.job.primary_role" = {
            "cardinality" = "scalar",
            "required" = true,
            "allowed_values" = ["job"],
          },
          "entity.sub_type" = {},
          "ecspect.target.job.type_layout" = {
            "cardinality" = "scalar",
          },
          "ecspect.target.job.unmapped_type_code" = {
            "cardinality" = "scalar",
            "allowed_values" = [0, 99],
          },
        },
        "dependent_values" = [{
          "field" = "ecspect.target.job.unmapped_type_code",
          "equals" = 99,
          "any_of" = [["entity.sub_type", "ecspect.target.job.type_layout"]],
        }],
      },
      "script_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "ecspect.target.script" = {
              "cardinality" = "scalar",
              "required" = true,
              "fields" = {
                "content" = script_body.fields."ecspect.target.script".fields.content & {min_length = 0},
              },
            },
            "entity.sub_type" = {
              "cardinality" = "scalar",
              "allowed_values" = ["windows_command_prompt", "powershell", "python", "javascript", "vbscript", "unix_shell", "vba"],
            },
            "ecspect.target.script.unmapped_type_code" = script_body.fields."ecspect.target.script.unmapped_type_code",
            "ecspect.target.script.type_label" = script_body.fields."ecspect.target.script.type_label" & {min_length = 0},
          } },
        "one_of" = [["entity.sub_type"], ["ecspect.target.script.unmapped_type_code"]],
        "dependent_values" = [{
          "field" = "ecspect.target.script.unmapped_type_code",
          "equals" = 99,
          "any_of" = [["ecspect.target.script.type_label"]],
        }],
      },
      "win/registry_key_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "registry" = {
              "cardinality" = "scalar",
              "required" = true,
              "fields" = {
                "path" = ecspect_shared_2,
                "hive" = ecspect_shared_2,
                "key" = ecspect_shared_2,
              },
              "any_of" = [["path"], ["hive", "key"]],
            },
          } },
      },
      "win/registry_value_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "registry" = {
              "cardinality" = "scalar",
              "required" = true,
              "fields" = {
                "path" = ecspect_shared_2,
                "hive" = ecspect_shared_2,
                "key" = ecspect_shared_2,
                "value" = {
                  "cardinality" = "scalar",
                  "required" = true,
                  "min_length" = 0,
                },
              },
              "any_of" = [["key"], ["path"]],
            },
          } },
      },
      "win/windows_service_activity" = {
        "fields" = c.fields { actor = actor_requirements, source = {
            "ecspect.target.service.primary_observation_ref" = ecspect_shared_3,
            "ecspect.target.service_observation" = {
              "cardinality" = "array",
              "fields" = ecspect_shared_1,
              "variant" = {
                "field" = "native_scope",
                "required" = true,
                "cases" = {
                  "primary" = {
                    "fields" = ecspect_shared_1,
                    "dependent_values" = [{
                      "field" = "type_unresolved",
                      "equals" = "other",
                      "any_of" = [["type_ref"]],
                    }, {
                      "field" = "category_unresolved",
                      "equals" = "other",
                      "any_of" = [["category_label"]],
                    }, {
                      "field" = "error_control_unresolved",
                      "equals" = "other",
                      "any_of" = [["error_control_label"]],
                    }, {
                      "field" = "start_type_unresolved",
                      "equals" = "other",
                      "any_of" = [["start_type_label"]],
                    }],
                  },
                  "origin" = {},
                  "target" = {},
                },
              },
            },
          } },
      },
    },
  },
}
