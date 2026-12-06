let ecspect_shared_0 = {"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"fields"={"digest_algorithm"={},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={},"trusted"={},"valid"={}},"forbidden"=["ecspect.details","ecspect.digest"]},"cases"={"digital_signature"={"fields"={"digest_algorithm"={"cardinality"="scalar","allowed_values"=["md5","sha1","sha256","sha512","ssdeep","tlsh","quickxorhash","sha224","sha384","sha512_224","sha512_256","sha3_224","sha3_256","sha3_384","sha3_512","xxh3_64","xxh3_128","imphash","npf","hassh"]},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={"date_pair"=true},"trusted"={},"valid"={},"ecspect.details"={"cardinality"="scalar","required"=true,"fields"={"algorithm"={"cardinality"="scalar"},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"serialization"={"cardinality"="scalar"},"serialization_label"={"cardinality"="scalar"},"unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"assessment"={"cardinality"="scalar"},"assessment_label"={"cardinality"="scalar"},"unmapped_assessment_code"={"cardinality"="scalar","allowed_values"=[0,99]},"developer_user_ref"={"cardinality"="scalar"},"developer_team_ref"={"cardinality"="scalar"},"certificate_ref"={"cardinality"="scalar"},"developer_ref"={"cardinality"="scalar"}},"one_of"=[["algorithm"],["unmapped_algorithm_code"]],"not_together"=[["serialization","unmapped_serialization_code"],["assessment","unmapped_assessment_code"],["developer_user_ref","developer_team_ref"],["developer_ref","developer_user_ref"],["developer_ref","developer_team_ref"]]},"ecspect.digest"={"cardinality"="scalar","fields"={"value_ref"={"cardinality"="scalar","required"=true},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"encoding"={"cardinality"="scalar"},"encoding_label"={"cardinality"="scalar"},"unmapped_encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"serialization"={"cardinality"="scalar"},"serialization_label"={"cardinality"="scalar"},"unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"algorithm_ref"={"cardinality"="scalar"},"context"={"required"=true,"cardinality"="scalar","allowed_values"=["message_digest"]}},"not_together"=[["algorithm_ref","unmapped_algorithm_code"],["encoding","unmapped_encoding_code"],["serialization","unmapped_serialization_code"]],"one_of"=[["algorithm_ref"],["unmapped_algorithm_code"]]}}}}}} in
let ecspect_shared_1 = {"cardinality"="scalar_or_array","fields"={"entity_id"={"cardinality"="native"},"pid"={"cardinality"="scalar"},"start"={"date_pair"=true},"vpid"={"cardinality"="scalar"},"name"={"cardinality"="scalar"},"command_line"={"cardinality"="scalar"},"executable"={"cardinality"="scalar"},"working_directory"={"cardinality"="scalar"},"parent"={"cardinality"="scalar_or_array","fields"={"entity_id"={"cardinality"="native"},"pid"={"cardinality"="scalar"},"start"={"date_pair"=true},"vpid"={"cardinality"="scalar"},"session_leader"={"cardinality"="scalar_or_array","fields"={"entity_id"={"cardinality"="native"},"pid"={"cardinality"="scalar"},"start"={"date_pair"=true},"vpid"={"cardinality"="scalar"}}}}},"user"={"cardinality"="scalar_or_array","fields"={"id"={"cardinality"="native"}}},"group"={"cardinality"="scalar_or_array","fields"={"id"={"cardinality"="native"}}}}} in
let ecspect_shared_2 = {"root"="file","variant"={"cases"=["infected_file","source_file","related_file"],"untagged"=true},"descend"=[{"field"="x509","variant"="digital_certificate"}],"alternatives"=[{"root"="tls","descend"=[{"field"="client.x509","variant"="digital_certificate"}]},{"root"="tls","descend"=[{"field"="server.x509","variant"="digital_certificate"}]},{"root"="threat.indicator","descend"=[{"field"="x509","variant"="digital_certificate"}]},{"root"="threat.enrichments","descend"=[{"field"="indicator"},{"field"="x509","variant"="digital_certificate"}]},{"root"="threat.enrichments","descend"=[{"field"="indicator"},{"field"="file"},{"field"="x509","variant"="digital_certificate"}]}]} in
let ecspect_shared_3 = {"field"="ecspect.identity.layout","required"=false,"untagged"={"fields"={"entity_id"={}}},"cases"={"producer"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string"]}}},"common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["uuid"]}}},"producer_common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid"]}}},"producer_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal"]}}},"producer_common_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid","long_decimal"]}}}}} in
let ecspect_shared_4 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_5 = [{"field"="ecspect.identity.thread_layout","required"=false,"untagged"={"fields"={"thread.id"={"cardinality"="scalar"}}},"cases"={"legacy"={"fields"={"thread.id"={"required"=true,"cardinality"="scalar"}}},"current"={"fields"={"thread.id"={"required"=true,"cardinality"="scalar"}}},"legacy_current"={"fields"={"thread.id"={"required"=true,"cardinality"="array","min_items"=2,"max_items"=2}}}}}] in
let ecspect_shared_6 = {"field"="code_signature","variant"="digital_signature"} in
let ecspect_shared_7 = {"cardinality"="scalar_or_array","fields"={"id"={},"name"={}}} in
let ecspect_shared_8 = {"cardinality"="scalar_or_array","fields"={"id"={"cardinality"="native"}}} in
let ecspect_shared_9 = {"root"="entity.target","variant"="signature_developer","alternatives"=[{"root"="organization","variant"="signature_developer"}]} in
let ecspect_shared_10 = {"cardinality"="array","fields"={"process_ref"={"required"=true,"cardinality"="scalar"},"module_refs"={"required"=true,"cardinality"="array"}}} in
let ecspect_shared_11 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string","predicates"={"lexical"="integer_decimal"}} in
let ecspect_shared_12 = {"root"="related","descend"=[{"field"="hash"}],"value_type"="string"} in
let ecspect_shared_13 = {"root"="related","descend"=[{"field"="user"}],"value_type"="string"} in
let ecspect_shared_14 = {"kind"="source_ancestor","depth"=1} in
let ecspect_shared_15 = {"cardinality"="array","lexical"="environment_binding"} in
let ecspect_shared_16 = {"root"="file","variant"={"cases"=["related_file","source_file"]}} in
let ecspect_shared_17 = {"cardinality"="array","minimum"=0} in
let ecspect_shared_18 = {"root"="ecspect.target.ai_agent_observation"} in
let ecspect_shared_19 = {"cardinality"="scalar","lexical"="json_object_prefix"} in
let ecspect_shared_20 = {"root"="group","variant"="process_group"} in
let ecspect_shared_21 = {"root"="dll","variant"="loaded_module"} in
let ecspect_shared_22 = {"field"="ecspect.details.extended_attributes_json"} in
let ecspect_shared_23 = {"kind"="source_ancestor","depth"=2} in
let ecspect_shared_24 = {"field"="ecspect.details.hosted_ai_agent_refs"} in
let ecspect_shared_25 = {"field"="ecspect.identity.effective_group_ref"} in
let ecspect_shared_26 = {"field"="ecspect.details.hosted_service_refs"} in
let ecspect_shared_27 = {"field"="ecspect.identity.effective_user_ref"} in
let ecspect_shared_28 = {"field"="ecspect.identity.audit_user_ref"} in
let ecspect_shared_29 = {"field"="ecspect.details.container_ref"} in
let ecspect_shared_30 = {"root"="ecspect.target.container_observation"} in
let ecspect_shared_31 = {"root"="ecspect.target.service_observation"} in
let ecspect_shared_32 = [["ecspect.details.integrity_level","ecspect.details.integrity_unmapped_code"]] in
let ecspect_shared_33 = [["ecspect.environment.reported_bindings","ecspect.environment.capture"]] in
# Process native bodies; complete source metadata is shared by semantic owner.
let c = import "../../composition.ncl" in
let source_session = import "../../process-source/session.ncl" in
let source_user = import "../../process-source/user.ncl" in
{
  "fields" = {
    "process" = {
      "cardinality" = "scalar",
      "fields" = {
        "parent" = {
          "cardinality" = "scalar",
          "fields" = {
            "code_signature" = ecspect_shared_0,
            "user" = ecspect_shared_7,
            "group" = ecspect_shared_7,
            "ecspect.identity.effective_user_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.identity.effective_group_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.identity.audit_user_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.details.file_ref" = {
              "cardinality" = "scalar",
            },
            "start" = {
              "date_pair" = true,
            },
            "end" = {
              "date_pair" = true,
            },
            "ecspect.session" = source_session.body,
            "ecspect.details.extended_attributes_json" = ecspect_shared_19,
            "ecspect.details.container_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.identity.group_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.user" = source_user.body,
            "real_user" = ecspect_shared_7,
            "saved_user" = ecspect_shared_7,
            "ecspect.details.hosted_service_refs" = {
              "cardinality" = "array",
            },
            "entity_id" = {
            },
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
            "ecspect.details.ai_agent_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.details.hosted_ai_agent_refs" = {
              "cardinality" = "array",
            },
            "working_directory" = {
              "cardinality" = "scalar",
            },
            "vpid" = {
              "cardinality" = "scalar",
            },
            "thread.id" = {
            },
            "ecspect.identity.layout" = {
              "cardinality" = "scalar",
            },
            "ecspect.identity.thread_layout" = {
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
            "ecspect.details.integrity_unmapped_code" = ecspect_shared_4,
            "ecspect.environment.reported_bindings" = ecspect_shared_15,
            "ecspect.environment.capture" = {
              "cardinality" = "scalar",
            },
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_17,
            "group_leader" = {
              "cardinality" = "scalar_or_array",
              "fields" = {
                "entity_id" = {
                  "cardinality" = "native",
                },
                "pid" = {
                  "cardinality" = "scalar",
                },
                "start" = {
                  "date_pair" = true,
                },
                "vpid" = {
                  "cardinality" = "scalar",
                },
              },
            },
          },
          "variant" = ecspect_shared_3,
          "value_variants" = ecspect_shared_5,
          "not_together" = ecspect_shared_32,
          "dependent_any_of" = {
            "ecspect.environment.reported_bindings" = [["ecspect.environment.capture"]],
            "ecspect.environment.capture" = [["ecspect.environment.reported_bindings"]],
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_33,
          },
        },
        "code_signature" = ecspect_shared_0,
        "user" = ecspect_shared_7,
        "group" = ecspect_shared_7,
        "ecspect.identity.effective_user_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.effective_group_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.audit_user_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.details.file_ref" = {
          "cardinality" = "scalar",
        },
        "start" = {
          "date_pair" = true,
        },
        "end" = {
          "date_pair" = true,
        },
        "ecspect.session" = source_session.body,
        "ecspect.details.extended_attributes_json" = ecspect_shared_19,
        "ecspect.details.container_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.group_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.user" = source_user.body,
        "real_user" = ecspect_shared_7,
        "saved_user" = ecspect_shared_7,
        "ecspect.details.hosted_service_refs" = {
          "cardinality" = "array",
        },
        "entity_id" = {
        },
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
        "ecspect.details.ai_agent_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.details.hosted_ai_agent_refs" = {
          "cardinality" = "array",
        },
        "working_directory" = {
          "cardinality" = "scalar",
        },
        "vpid" = {
          "cardinality" = "scalar",
        },
        "thread.id" = {
        },
        "ecspect.identity.layout" = {
          "cardinality" = "scalar",
        },
        "ecspect.identity.thread_layout" = {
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
        "ecspect.details.integrity_unmapped_code" = ecspect_shared_4,
        "env_vars" = ecspect_shared_15,
        "ecspect.environment.native_name_equals_count" = ecspect_shared_17,
        "ecspect.environment.reported_bindings" = ecspect_shared_15,
        "ecspect.environment.capture" = {
          "cardinality" = "scalar",
        },
        "ecspect.environment.reported_name_equals_count" = ecspect_shared_17,
        "entry_leader" = ecspect_shared_1,
        "session_leader" = ecspect_shared_1,
        "group_leader" = {
          "cardinality" = "scalar_or_array",
          "fields" = {
            "entity_id" = {
              "cardinality" = "native",
            },
            "pid" = {
              "cardinality" = "scalar",
            },
            "start" = {
              "date_pair" = true,
            },
            "vpid" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "command_line" = {
              "cardinality" = "scalar",
            },
            "executable" = {
              "cardinality" = "scalar",
            },
            "working_directory" = {
              "cardinality" = "scalar",
            },
            "user" = ecspect_shared_8,
            "group" = ecspect_shared_8,
          },
        },
      },
      "variant" = ecspect_shared_3,
      "value_variants" = ecspect_shared_5,
      "not_together" = ecspect_shared_32,
      "dependent_any_of" = {
        "ecspect.environment.native_name_equals_count" = [["env_vars"]],
        "ecspect.environment.reported_bindings" = [["ecspect.environment.capture"]],
        "ecspect.environment.capture" = [["ecspect.environment.reported_bindings"]],
        "ecspect.environment.reported_name_equals_count" = ecspect_shared_33,
      },
    },
    "dll" = {
      "cardinality" = "scalar_or_array",
      "fields" = {
        "code_signature" = ecspect_shared_0,
        "ecspect.context.role" = {
          "cardinality" = "scalar",
        },
        "name" = {
        },
        "path" = {
        },
      },
      "variant" = {
        "field" = "ecspect.context.role",
        "required" = false,
        "untagged" = {
        },
        "cases" = {
          "loaded_module" = {
            "fields" = {
              "name" = {
                "cardinality" = "scalar",
                "required" = true,
              },
            },
          },
        },
      },
    },
    "ecspect.target.process_loaded_modules_link" = ecspect_shared_10,
    "ecspect.target.parent_process_loaded_modules_link" = ecspect_shared_10,
    "event.ecspect.process_relationships.primary_ref" = {
      "cardinality" = "scalar",
    },
  },
  "record_links" = {
    "ecspect.target.process_loaded_modules_link" = {
      "process_ref" = {
        "root" = "process",
        "unique" = true,
      },
      "module_refs" = ecspect_shared_21,
    },
    "ecspect.target.parent_process_loaded_modules_link" = {
      "process_ref" = {
        "root" = "process",
        "unique" = true,
        "descend" = [{
          "field" = "parent",
        }],
      },
      "module_refs" = ecspect_shared_21,
    },
  },
  "record_json_text" = {
    "process_attributes" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_22],
      },
    },
    "parent_process_attributes" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_22],
      },
    },
  },
  "record_environment_bindings" = {
    "process_execution" = {
      "owner" = {
        "root" = "process",
      },
      "values" = "env_vars",
      "counts" = "ecspect.environment.native_name_equals_count",
    },
    "process_reported" = {
      "owner" = {
        "root" = "process",
      },
      "values" = "ecspect.environment.reported_bindings",
      "counts" = "ecspect.environment.reported_name_equals_count",
    },
    "parent_process_reported" = {
      "owner" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }],
      },
      "values" = "ecspect.environment.reported_bindings",
      "counts" = "ecspect.environment.reported_name_equals_count",
    },
  },
  "record_references" = c.fields {
  "retained" = {
    "process_binary_signature_user" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_user_ref",
        }],
      },
      "target" = ecspect_shared_13,
    },
    "process_binary_signature_developer" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_ref",
        }],
      },
      "target" = ecspect_shared_9,
    },
    "process_binary_signature_certificate" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "certificate_ref",
        }],
      },
      "target" = ecspect_shared_2,
    },
    "process_binary_signature_team" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_team_ref",
        }],
      },
      "target" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "team_id",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_14,
    },
    "process_binary_signature_algorithm" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.digest",
        }, {
          "field" = "algorithm_ref",
        }],
      },
      "target" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "digest_algorithm",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_14,
    },
    "process_binary_signature_digest" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.digest",
        }, {
          "field" = "value_ref",
        }],
      },
      "target" = ecspect_shared_12,
    },
    "parent_process_binary_signature_user" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_user_ref",
        }],
      },
      "target" = ecspect_shared_13,
    },
    "parent_process_binary_signature_developer" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_ref",
        }],
      },
      "target" = ecspect_shared_9,
    },
    "parent_process_binary_signature_certificate" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "certificate_ref",
        }],
      },
      "target" = ecspect_shared_2,
    },
    "parent_process_binary_signature_team" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_team_ref",
        }],
      },
      "target" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "team_id",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_23,
    },
    "parent_process_binary_signature_algorithm" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "ecspect.digest",
        }, {
          "field" = "algorithm_ref",
        }],
      },
      "target" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "digest_algorithm",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_23,
    },
    "parent_process_binary_signature_digest" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_6, {
          "field" = "ecspect.digest",
        }, {
          "field" = "value_ref",
        }],
      },
      "target" = ecspect_shared_12,
    },
    "dll_binary_signature_user" = {
      "source" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_user_ref",
        }],
      },
      "target" = ecspect_shared_13,
    },
    "dll_binary_signature_developer" = {
      "source" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_ref",
        }],
      },
      "target" = ecspect_shared_9,
    },
    "dll_binary_signature_certificate" = {
      "source" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "certificate_ref",
        }],
      },
      "target" = ecspect_shared_2,
    },
    "dll_binary_signature_team" = {
      "source" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.details",
        }, {
          "field" = "developer_team_ref",
        }],
      },
      "target" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "team_id",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_14,
    },
    "dll_binary_signature_algorithm" = {
      "source" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.digest",
        }, {
          "field" = "algorithm_ref",
        }],
      },
      "target" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "digest_algorithm",
        }],
        "value_type" = "string",
      },
      "within" = ecspect_shared_14,
    },
    "dll_binary_signature_digest" = {
      "source" = {
        "root" = "dll",
        "descend" = [ecspect_shared_6, {
          "field" = "ecspect.digest",
        }, {
          "field" = "value_ref",
        }],
      },
      "target" = ecspect_shared_12,
    },
    "process_effective_user_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_27],
      },
      "target" = {
        "root" = "process",
        "descend" = [{
          "field" = "user",
        }, {
          "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "integer_decimal",
        },
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "process_effective_group_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_25],
      },
      "target" = {
        "root" = "process",
        "descend" = [{
          "field" = "group",
        }, {
          "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "integer_decimal",
        },
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "process_audit_user_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_28],
      },
      "target" = ecspect_shared_11,
    },
    "parent_process_effective_user_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_27],
      },
      "target" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, {
          "field" = "user",
        }, {
          "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "integer_decimal",
        },
      },
      "within" = ecspect_shared_14,
    },
    "parent_process_effective_group_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_25],
      },
      "target" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, {
          "field" = "group",
        }, {
          "field" = "id",
        }],
        "value_type" = "string",
        "predicates" = {
          "lexical" = "integer_decimal",
        },
      },
      "within" = ecspect_shared_14,
    },
    "parent_process_audit_user_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_28],
      },
      "target" = ecspect_shared_11,
    },
    "process_file" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "ecspect.details.file_ref",
        }],
      },
      "target" = ecspect_shared_16,
    },
    "parent_process_file" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, {
          "field" = "ecspect.details.file_ref",
        }],
      },
      "target" = ecspect_shared_16,
    },
    "process_container" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_29],
      },
      "target" = ecspect_shared_30,
    },
    "parent_process_container" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_29],
      },
      "target" = ecspect_shared_30,
    },
    "process_group" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "ecspect.identity.group_ref",
        }],
      },
      "target" = ecspect_shared_20,
    },
    "parent_process_group" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, {
          "field" = "ecspect.identity.group_ref",
        }],
      },
      "target" = ecspect_shared_20,
    },
    "process_hosted_services" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_26],
      },
      "target" = ecspect_shared_31,
    },
    "parent_process_hosted_services" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_26],
      },
      "target" = ecspect_shared_31,
    },
    "process_ai_agent_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "ecspect.details.ai_agent_ref",
        }],
      },
      "target" = ecspect_shared_18,
    },
    "process_hosted_ai_agent_refs" = {
      "source" = {
        "root" = "process",
        "descend" = [ecspect_shared_24],
      },
      "target" = ecspect_shared_18,
    },
    "parent_process_ai_agent_ref" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, {
          "field" = "ecspect.details.ai_agent_ref",
        }],
      },
      "target" = ecspect_shared_18,
    },
    "parent_process_hosted_ai_agent_refs" = {
      "source" = {
        "root" = "process",
        "descend" = [{
          "field" = "parent",
        }, ecspect_shared_24],
      },
      "target" = ecspect_shared_18,
    },
    "relationship_primary_process" = {
      "source" = "event.ecspect.process_relationships.primary_ref",
      "target" = {
        "root" = "event.ecspect.process_source_observation",
        "variant" = "primary_process",
      },
    },
  },
  "__process_session" = source_session.references {
  "root" = "process",
  "path" = [],
  "parent" = false,
  "body_field" = "ecspect.session",
  "prefix" = "process",
},
  "__parent_process_session" = source_session.references {
  "root" = "process",
  "path" = [{
    "field" = "parent",
  }],
  "parent" = true,
  "body_field" = "ecspect.session",
  "prefix" = "parent_process",
},
  "__process_user" = source_user.references {
  "root" = "process",
  "path" = [],
  "parent" = false,
  "body_field" = "ecspect.user",
  "prefix" = "process",
},
  "__parent_process_user" = source_user.references {
  "root" = "process",
  "path" = [{
    "field" = "parent",
  }],
  "parent" = true,
  "body_field" = "ecspect.user",
  "prefix" = "parent_process",
},
},
}
