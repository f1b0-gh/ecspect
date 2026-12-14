let ecspect_shared_0 = {"forbidden"=["ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]} in
let ecspect_shared_1 = {"field"="ecspect.identity.layout","required"=false,"untagged"={"fields"={"entity_id"={"cardinality"="scalar"}}},"cases"={"producer"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string"]}}},"common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["uuid"]}}},"producer_common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid"]}}},"producer_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal"]}}},"producer_common_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid","long_decimal"]}}}}} in
let ecspect_shared_2 = [{"field"="ecspect.identity.thread_layout","required"=false,"untagged"={"fields"={"thread.id"={"cardinality"="scalar"}}},"cases"={"legacy"={"fields"={"thread.id"={"required"=true,"cardinality"="scalar"}}},"current"={"fields"={"thread.id"={"required"=true,"cardinality"="scalar"}}},"legacy_current"={"fields"={"thread.id"={"required"=true,"cardinality"="array","min_items"=2,"max_items"=2}}}}}] in
let ecspect_shared_3 = {"forbidden"=["ecspect.network_interface","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"]} in
let ecspect_shared_4 = {"forbidden"=["pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports"]} in
let ecspect_shared_5 = {"fields"={"embedded_name"={"required"=true,"cardinality"="scalar","min_length"=0}},"forbidden"=["internal_name_ref"]} in
let ecspect_shared_6 = {"fields"={"imported_symbol_refs"={"cardinality"="array","required"=true}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_7 = {"fields"={"imported_symbol_refs"={"required"=true,"cardinality"="array"}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_8 = {"cardinality"="array","fields"={"name"={"flattened_value"="string","required"=true,"cardinality"="scalar","min_length"=0}}} in
let ecspect_shared_9 = {"cardinality"="scalar"} in
let ecspect_shared_10 = {"required"=true,"cardinality"="scalar","min_length"=0} in
let ecspect_shared_11 = {"fields"={"name"={"flattened_value"="string","cardinality"="scalar","required"=true,"min_length"=0}}} in
let ecspect_shared_12 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_13 = {"required"=true,"cardinality"="array","min_length"=0} in
let ecspect_shared_14 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_15 = {"cardinality"="array","lexical"="environment_binding"} in
let ecspect_shared_16 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_17 = {"cardinality"="scalar","lexical"="integer_decimal"} in
let ecspect_shared_18 = {"cardinality"="array","minimum"=0} in
let ecspect_shared_19 = {"cardinality"="scalar","raw_type"="long"} in
let ecspect_shared_20 = [["ecspect.environment.reported_bindings","ecspect.environment.capture"]] in
let ecspect_shared_21 = [["ecspect.details.integrity_level","ecspect.details.integrity_unmapped_code"]] in
let ecspect_shared_22 = [["ecspect.environment.reported_bindings"]] in
let c = import "../../../composition.ncl" in
let reported = import "../../../startup-reported-enums.ncl" in
# startup items: complete local source facts and their owned rules.
{
  "fields" = {
    "ecspect.target.startup.start_type" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.startup.run_state" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.startup.run_modes" = {
      "cardinality" = "array",
    },
    "ecspect.target.startup.resource_kind" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.startup.job_ref" = {
      "cardinality" = "scalar",
    },
  },
  "variant" = {
    "field" = "ecspect.target.startup.resource_kind",
    "required" = false,
    "untagged" = {
      "variant" = reported.variant,
      "one_of" = [
        ["entity.target"],
        ["file"],
        ["process"],
        ["service"],
      ],
      "forbidden" = [
        "ecspect.target.startup.job_ref",
        "ecspect.target.job.run_state_label",
        "ecspect.target.job.unmapped_run_state_code",
        "ecspect.target.job.created_at_text",
        "ecspect.target.job.last_run_at_text",
        "ecspect.target.job.next_run_at_text",
        "ecspect.target.job.type_layout",
        "ecspect.target.job.unmapped_type_code",
        "ecspect.target.job.action_refs",
        "ecspect.target.job.trigger_refs",
        "ecspect.target.job.file_ref",
        "ecspect.target.job.creator_user_ref",
      ],
      "fields" = c.fields {
        selectors = reported.selector_fields,
        local = {
        "entity.target" = {
          "cardinality" = "scalar_or_array",
          "fields" = {
            "ecspect.context.role" = {
              "cardinality" = "scalar",
            },
          },
          "variant" = {
            "field" = "ecspect.context.role",
            "required" = false,
            "cases" = {
              "classification_policy" = ecspect_shared_3,
              "file_entity" = ecspect_shared_3,
              "signature_developer" = ecspect_shared_3,
              "certificate_identity" = ecspect_shared_3,
              "credential" = ecspect_shared_3,
              "scheduled_job" = ecspect_shared_3,
              "network_interface" = {
                "fields" = {
                  "id" = ecspect_shared_9,
                  "name" = {},
                  "sub_type" = {},
                  "raw.uid_numeric" = ecspect_shared_19,
                  "ecspect.network_interface.mac" = ecspect_shared_9,
                  "ecspect.network_interface.namespace" = ecspect_shared_9,
                  "ecspect.network_interface.subnet_prefix" = ecspect_shared_9,
                  "ecspect.network_interface.subnet_prefix_decimal" = ecspect_shared_17,
                  "ecspect.network_interface.source" = ecspect_shared_16,
                  "ecspect.network_interface.open_ports" = {
                    "cardinality" = "array",
                    "fields" = {
                      "port" = {
                        "cardinality" = "scalar",
                        "required" = true,
                        "minimum" = 0,
                        "maximum" = 65535,
                      },
                      "protocol_name" = ecspect_shared_9,
                      "protocol_num" = ecspect_shared_9,
                      "protocol_num_decimal" = ecspect_shared_17,
                    },
                    "not_together" = [
                      ["protocol_num", "protocol_num_decimal"],
                    ],
                  },
                  "ecspect.network_interface.source.uid_ref" = ecspect_shared_9,
                  "ecspect.network_interface.source.name_ref" = ecspect_shared_9,
                  "ecspect.network_interface.source.type_kind_ref" = ecspect_shared_9,
                  "ecspect.network_interface.source.type_label_ref" = ecspect_shared_9,
                  "ecspect.network_interface.source.type_unmapped_code" = ecspect_shared_14,
                  "ecspect.network_interface.source.hostname_ref" = ecspect_shared_9,
                  "ecspect.network_interface.source.ip_ref" = ecspect_shared_9,
                },
                "any_of" = [
                  ["ecspect.network_interface.source.uid_ref"],
                  ["ecspect.network_interface.source.name_ref"],
                  ["ecspect.network_interface.source.ip_ref"],
                  ["ecspect.network_interface.mac"],
                  ["ecspect.network_interface.source.hostname_ref"],
                ],
                "dependent_any_of" = {
                  "raw.uid_numeric" = [
                    ["id", "ecspect.network_interface.source.uid_ref"],
                  ],
                },
                "not_together" = [
                  [
                    "ecspect.network_interface.subnet_prefix",
                    "ecspect.network_interface.subnet_prefix_decimal",
                  ],
                  [
                    "ecspect.network_interface.source.type_kind_ref",
                    "ecspect.network_interface.source.type_unmapped_code",
                  ],
                ],
                "forbidden" = [
                  "ecspect.policy",
                  "ecspect.ai_model",
                  "ecspect.network_interface.hostname",
                  "ecspect.network_interface.hostname_ref",
                  "ecspect.network_interface.ip",
                  "ecspect.network_interface.ip_ref",
                ],
                "dependent_values" = [
                  {
                    "field" = "ecspect.network_interface.source.type_unmapped_code",
                    "equals" = 99,
                    "any_of" = [
                      ["ecspect.network_interface.source.type_label_ref"],
                    ],
                  },
                ],
              },
              "peripheral" = {
                "fields" = {
                  "id" = ecspect_shared_9,
                  "name" = ecspect_shared_16,
                  "raw.uid_numeric" = ecspect_shared_19,
                },
                "dependent_any_of" = {
                  "raw.uid_numeric" = [
                    ["id"],
                  ],
                },
                "forbidden" = [
                  "ecspect.policy",
                  "ecspect.classification",
                  "ecspect.resource",
                  "ecspect.check",
                  "ecspect.assessment",
                  "ecspect.kb_article",
                  "ecspect.patch_timespan",
                  "ecspect.ai_model",
                  "ecspect.classification_sources",
                  "ecspect.network_interface",
                  "ecspect.network_interface.hostname",
                  "ecspect.network_interface.hostname_ref",
                  "ecspect.network_interface.ip",
                  "ecspect.network_interface.ip_ref",
                ],
              },
              "iam_role" = ecspect_shared_0,
              "resource" = ecspect_shared_0,
              "session" = ecspect_shared_0,
              "query_info" = ecspect_shared_0,
              "sensor" = ecspect_shared_0,
              "ai_model" = ecspect_shared_0,
              "ai_agent" = ecspect_shared_0,
              "databucket" = ecspect_shared_0,
              "database" = ecspect_shared_0,
              "data_table" = ecspect_shared_0,
              "scim_resource" = ecspect_shared_0,
              "sso_resource" = ecspect_shared_0,
              "security_control_scan" = ecspect_shared_0,
              "script" = {
                "fields" = {
                  "id" = ecspect_shared_9,
                  "name" = ecspect_shared_9,
                  "sub_type" = {
                    "cardinality" = "scalar",
                    "allowed_values" = [
                      "windows_command_prompt",
                      "powershell",
                      "python",
                      "javascript",
                      "vbscript",
                      "unix_shell",
                      "vba",
                    ],
                  },
                },
                "forbidden" = [
                  "ecspect.network_interface.hostname",
                  "ecspect.network_interface.hostname_ref",
                  "ecspect.network_interface.ip",
                  "ecspect.network_interface.ip_ref",
                ],
              },
            },
          },
          "presence" = {
            "untagged" = true,
            "max_occurrences" = 1,
          },
        },
        "file" = {
          "cardinality" = "scalar_or_array",
          "fields" = {
            "ecspect.context.role" = {
              "cardinality" = "scalar",
            },
            "pe.imports" = ecspect_shared_11,
            "elf.imports" = ecspect_shared_11,
            "macho.imports" = ecspect_shared_11,
            "pe.original_file_name" = ecspect_shared_12,
            "pe.file_version" = ecspect_shared_12,
            "ecspect.binary_observation" = {
              "cardinality" = "scalar",
              "fields" = {
                "import_format" = {
                  "cardinality" = "scalar",
                },
                "imported_symbol_refs" = {
                  "cardinality" = "array",
                },
                "internal_name_ref" = {
                  "cardinality" = "scalar",
                },
                "version_ref" = {
                  "cardinality" = "scalar",
                },
                "embedded_name" = ecspect_shared_12,
                "reported_version" = ecspect_shared_12,
                "embedded_name_kind" = {
                  "cardinality" = "scalar",
                },
                "version_kind" = {
                  "cardinality" = "scalar",
                },
                "other_import_kind" = {
                  "cardinality" = "scalar",
                },
                "other_imports" = {
                  "cardinality" = "array",
                  "min_length" = 0,
                },
              },
              "variant" = {
                "field" = "import_format",
                "required" = false,
                "cases" = {
                  "pe" = ecspect_shared_6,
                  "elf" = ecspect_shared_6,
                  "macho" = ecspect_shared_6,
                  "pe_go" = ecspect_shared_7,
                  "elf_go" = ecspect_shared_7,
                  "macho_go" = ecspect_shared_7,
                  "other" = {
                    "fields" = {
                      "other_imports" = ecspect_shared_13,
                      "other_import_kind" = {
                        "required" = true,
                        "cardinality" = "scalar",
                        "allowed_values" = ["non_native"],
                      },
                    },
                    "forbidden" = ["imported_symbol_refs"],
                  },
                  "unresolved" = {
                    "fields" = {
                      "other_imports" = ecspect_shared_13,
                      "other_import_kind" = {
                        "required" = true,
                        "cardinality" = "scalar",
                        "allowed_values" = ["unresolved"],
                      },
                    },
                    "forbidden" = ["imported_symbol_refs"],
                  },
                  "mixed" = {
                    "fields" = {
                      "imported_symbol_refs" = {
                        "required" = true,
                        "cardinality" = "array",
                      },
                    },
                  },
                },
                "untagged" = {
                  "forbidden" = ["imported_symbol_refs", "other_imports", "other_import_kind"],
                },
              },
              "value_variants" = [
                {
                  "field" = "embedded_name_kind",
                  "required" = false,
                  "cases" = {
                    "windows_internal_name" = ecspect_shared_5,
                    "non_pe" = ecspect_shared_5,
                    "unresolved" = ecspect_shared_5,
                  },
                  "untagged" = {
                    "forbidden" = ["embedded_name"],
                  },
                },
                {
                  "field" = "version_kind",
                  "required" = false,
                  "cases" = {
                    "non_pe" = {
                      "fields" = {
                        "reported_version" = ecspect_shared_10,
                      },
                      "forbidden" = ["version_ref"],
                    },
                    "unresolved" = {
                      "fields" = {
                        "reported_version" = ecspect_shared_10,
                      },
                      "forbidden" = ["version_ref"],
                    },
                  },
                  "untagged" = {
                    "forbidden" = ["reported_version"],
                  },
                },
              ],
              "dependent_any_of" = {
                "other_imports" = [
                  ["other_import_kind"],
                ],
                "other_import_kind" = [
                  ["other_imports"],
                ],
              },
            },
            "pe.go_imports" = ecspect_shared_8,
            "elf.go_imports" = ecspect_shared_8,
            "macho.go_imports" = ecspect_shared_8,
          },
          "variant" = {
            "field" = "ecspect.context.role",
            "required" = false,
            "cases" = {
              "malware_path" = ecspect_shared_4,
              "infected_file" = {},
              "file_fingerprint" = ecspect_shared_4,
              "certificate_fingerprint" = ecspect_shared_4,
              "source_file" = {},
              "related_file" = {},
            },
            "untagged" = ecspect_shared_4,
          },
          "presence" = {
            "untagged" = true,
            "max_occurrences" = 1,
            "cases" = ["source_file"],
          },
        },
        "process" = {
          "fields" = {
            "entity_id" = {},
            "name" = {
              "cardinality" = "scalar",
            },
            "command_line" = {
              "cardinality" = "scalar",
            },
            "executable" = {
              "cardinality" = "scalar",
            },
            "pid" = {
              "cardinality" = "scalar",
            },
            "start" = {
              "date_pair" = true,
            },
            "end" = {
              "date_pair" = true,
            },
            "working_directory" = {
              "cardinality" = "scalar",
            },
            "vpid" = {
              "cardinality" = "scalar",
            },
            "thread.id" = {},
            "hash.md5" = {
              "cardinality" = "scalar",
            },
            "hash.sha1" = {
              "cardinality" = "scalar",
            },
            "hash.sha256" = {
              "cardinality" = "scalar",
            },
            "parent" = {
              "fields" = {
                "entity_id" = {},
                "name" = {
                  "cardinality" = "scalar",
                },
                "command_line" = {
                  "cardinality" = "scalar",
                },
                "executable" = {
                  "cardinality" = "scalar",
                },
                "pid" = {
                  "cardinality" = "scalar",
                },
                "start" = {
                  "date_pair" = true,
                },
                "end" = {
                  "date_pair" = true,
                },
                "working_directory" = {
                  "cardinality" = "scalar",
                },
                "vpid" = {
                  "cardinality" = "scalar",
                },
                "thread.id" = {},
                "hash.md5" = {
                  "cardinality" = "scalar",
                },
                "hash.sha1" = {
                  "cardinality" = "scalar",
                },
                "hash.sha256" = {
                  "cardinality" = "scalar",
                },
                "ecspect.identity.layout" = {
                  "cardinality" = "scalar",
                },
                "ecspect.details.sandbox" = {
                  "cardinality" = "scalar",
                },
                "ecspect.details.integrity_level" = {
                  "cardinality" = "scalar",
                },
                "ecspect.details.integrity_label" = {
                  "cardinality" = "scalar",
                },
                "ecspect.details.integrity_unmapped_code" = ecspect_shared_14,
                "ecspect.environment.reported_bindings" = ecspect_shared_15,
                "ecspect.environment.capture" = {
                  "cardinality" = "scalar",
                },
                "ecspect.environment.reported_name_equals_count" = ecspect_shared_18,
                "ecspect.identity.thread_layout" = {
                  "cardinality" = "scalar",
                },
              },
              "any_of" = [
                ["entity_id"],
                ["pid"],
              ],
              "variant" = ecspect_shared_1,
              "not_together" = ecspect_shared_21,
              "dependent_any_of" = {
                "ecspect.environment.reported_bindings" = [
                  ["ecspect.environment.capture"],
                ],
                "ecspect.environment.capture" = ecspect_shared_22,
                "ecspect.environment.reported_name_equals_count" = ecspect_shared_20,
              },
              "value_variants" = ecspect_shared_2,
            },
            "ecspect.identity.layout" = {
              "cardinality" = "scalar",
            },
            "ecspect.details.sandbox" = {
              "cardinality" = "scalar",
            },
            "ecspect.details.integrity_level" = {
              "cardinality" = "scalar",
            },
            "ecspect.details.integrity_label" = {
              "cardinality" = "scalar",
            },
            "ecspect.details.integrity_unmapped_code" = ecspect_shared_14,
            "env_vars" = ecspect_shared_15,
            "ecspect.environment.native_name_equals_count" = ecspect_shared_18,
            "ecspect.environment.reported_bindings" = ecspect_shared_15,
            "ecspect.environment.capture" = {
              "cardinality" = "scalar",
            },
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_18,
            "ecspect.identity.thread_layout" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["entity_id"],
            ["pid"],
          ],
          "variant" = ecspect_shared_1,
          "not_together" = ecspect_shared_21,
          "dependent_any_of" = {
            "ecspect.environment.native_name_equals_count" = [
              ["env_vars"],
            ],
            "ecspect.environment.reported_bindings" = [
              ["ecspect.environment.capture"],
            ],
            "ecspect.environment.capture" = ecspect_shared_22,
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_20,
          },
          "value_variants" = ecspect_shared_2,
        },
        "service" = {},
      },
      },
    },
    "cases" = {
      "job" = {
        "variant" = reported.variant,
        "fields" = c.fields {
          selectors = reported.selector_fields,
          local = {
          "ecspect.target.startup.job_ref" = ecspect_shared_16,
        },
        },
        "forbidden" = ["ecspect.target.job"],
      },
    },
  },
  "record_references" = {
    "startup_job" = {
      "source" = "ecspect.target.startup.job_ref",
      "target" = {
        "root" = "entity.target",
        "variant" = "scheduled_job",
      },
    },
  },
}
