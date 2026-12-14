let ecspect_shared_0 = {"kind"="source_ancestor_reference","depth"=0,"field"="native_ref","target_field"="id"} in
let ecspect_shared_1 = [{"field"="id"}] in
let ecspect_shared_2 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_3 = [{"field"="native_ref"}] in
let ecspect_shared_4 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_5 = [{"field"="name_ref"}] in
let ecspect_shared_6 = {"kind"="source_ancestor_reference","depth"=0,"field"="native_ref","target_field"="name"} in
let ecspect_shared_7 = [{"field"="account.id"}] in
let ecspect_shared_8 = [{"field"="uid_ref"}] in
let ecspect_shared_9 = [{"field"="node.name"}] in
let ecspect_shared_10 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_11 = [{"field"="uid_numeric_ref"}] in
let ecspect_shared_12 = {"required"=true,"cardinality"="scalar"} in
let ecspect_shared_13 = {"kind"="source_entry_reference","field"="key_ref","depth"=1} in
let ecspect_shared_14 = {"root"="labels","dictionary"="values","value_type"="string"} in
let ecspect_shared_15 = [{"field"="name"}] in
let ecspect_shared_16 = {"cardinality"="scalar","min_length"=1} in
let ecspect_shared_17 = {"root"="event.provider","value_type"="string"} in
let ecspect_shared_18 = {"root"="event.sequence","value_type"="number"} in
let ecspect_shared_19 = {"root"="event.dataset","value_type"="string"} in
let ecspect_shared_20 = {"root"="event.action","value_type"="string"} in
let ecspect_shared_21 = {"root"="event.module","value_type"="string"} in
let ecspect_shared_22 = {"root"="event.id","value_type"="string"} in
(# Query envelope: complete existing component values, retaining named ownership.
{
  "event-core" = (
# event core: complete local source facts and their owned rules.
{
  "format_version" = 1,
  "fields" = {
    "event.type" = {},
    "ecspect.normalization.unmapped" = {
      "cardinality" = "array",
      "fields" = {
        "field" = ecspect_shared_16,
        "reason" = ecspect_shared_2,
        "source_field" = ecspect_shared_16,
        "source_value" = {
          "cardinality" = "scalar",
        },
        "source_label" = {
          "cardinality" = "scalar",
        },
      },
      "any_of" = [
        ["field"],
        ["source_field"],
      ],
      "dependent_any_of" = {
        "source_value" = [
          ["source_field"],
        ],
        "source_label" = [
          ["source_field"],
        ],
      },
      "variant" = {
        "field" = "reason",
        "cases" = {
          "missing" = {
            "forbidden" = ["source_value", "source_label"],
          },
          "unknown_value" = {},
          "invalid_type" = {},
          "unsupported" = {},
          "ambiguous" = {},
        },
      },
    },
    "event.original" = {},
    "@timestamp" = ecspect_shared_2,
    "event.dataset" = {
      "cardinality" = "scalar",
      "required" = true,
      "min_length" = 1,
    },
    "event.action" = {
      "cardinality" = "native",
      "required" = true,
      "contains_any" = ["query"],
    },
    "event.id" = {},
    "event.outcome" = {
      "cardinality" = "scalar",
    },
    "event.start" = {},
    "event.end" = {},
    "event.category" = {},
  },
}

  ),
  "event-integrity" = (
# event integrity: complete local source facts and their owned rules.
{
  "fields" = {
    "event.hash" = {},
    "ecspect.target.event.hash_algorithm" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.event.hash_encoding" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.event.hash_serialization" = {
      "cardinality" = "scalar",
    },
    "event.ecspect.hash_unmapped.algorithm_code" = ecspect_shared_10,
    "event.ecspect.hash_unmapped.algorithm_label" = {
      "cardinality" = "scalar",
    },
    "event.ecspect.hash_unmapped.encoding_code" = ecspect_shared_10,
    "event.ecspect.hash_unmapped.encoding_label" = {
      "cardinality" = "scalar",
    },
    "event.ecspect.hash_unmapped.serialization_code" = ecspect_shared_10,
    "event.ecspect.hash_unmapped.serialization_label" = {
      "cardinality" = "scalar",
    },
  },
  "dependent_any_of" = {
    "ecspect.target.event.hash_algorithm" = [
      ["event.hash"],
    ],
    "ecspect.target.event.hash_encoding" = [
      ["event.hash"],
    ],
    "ecspect.target.event.hash_serialization" = [
      ["event.hash"],
    ],
    "event.ecspect.hash_unmapped.algorithm_code" = [
      ["event.hash"],
    ],
    "event.ecspect.hash_unmapped.algorithm_label" = [
      ["event.ecspect.hash_unmapped.algorithm_code"],
      ["ecspect.target.event.hash_algorithm"],
    ],
    "event.ecspect.hash_unmapped.encoding_code" = [
      ["event.hash"],
    ],
    "event.ecspect.hash_unmapped.encoding_label" = [
      ["event.hash"],
    ],
    "event.ecspect.hash_unmapped.serialization_code" = [
      ["event.hash"],
    ],
    "event.ecspect.hash_unmapped.serialization_label" = [
      ["event.hash"],
    ],
  },
  "not_together" = {
    "ecspect-target-event-hash-algorithm-with-event-ecspect-hash-unmapped-algorithm-code" = ["ecspect.target.event.hash_algorithm", "event.ecspect.hash_unmapped.algorithm_code"],
    "ecspect-target-event-hash-encoding-with-event-ecspect-hash-unmapped-encoding-code" = ["ecspect.target.event.hash_encoding", "event.ecspect.hash_unmapped.encoding_code"],
    "ecspect-target-event-hash-serialization-with-event-ecspect-hash-unmapped-serialization-code" = ["ecspect.target.event.hash_serialization", "event.ecspect.hash_unmapped.serialization_code"],
  },
}

  ),
  "event-metadata" = (
# event metadata: complete local source facts and their owned rules.
{
  "fields" = {
    "labels" = {
      "dictionary_values" = "string",
    },
    "error.code" = {},
    "error.message" = {
      "cardinality" = "native",
      "min_length" = 0,
    },
    "event.ecspect.metadata_observation" = {
      "cardinality" = "scalar",
      "fields" = {
        "label_refs" = {
          "cardinality" = "array",
        },
        "debug_refs" = {
          "cardinality" = "array",
        },
        "uid_ref" = {
          "cardinality" = "scalar",
        },
        "original_uid_ref" = {
          "cardinality" = "scalar",
        },
        "original_message_type_ref" = {
          "cardinality" = "scalar",
        },
        "original_sequence_decimal_ref" = {
          "cardinality" = "scalar",
        },
        "correlation_group_uid" = ecspect_shared_4,
        "correlation_trace_ref" = {
          "cardinality" = "scalar",
        },
        "correlation_transaction_ref" = {
          "cardinality" = "scalar",
        },
        "tags" = {
          "cardinality" = "array",
          "fields" = {
            "key_ref" = ecspect_shared_2,
            "value_ref" = {
              "cardinality" = "scalar",
            },
            "values_refs" = {
              "cardinality" = "array",
            },
          },
          "any_of" = [
            ["value_ref"],
            ["values_refs"],
          ],
        },
        "sequence_ref" = {
          "cardinality" = "scalar",
        },
        "source_provider_ref" = {
          "cardinality" = "scalar",
        },
        "source_dataset_ref" = {
          "cardinality" = "scalar",
        },
        "source_module_ref" = {
          "cardinality" = "scalar",
        },
        "source_reporting_label" = ecspect_shared_4,
        "type_provider_ref" = {
          "cardinality" = "scalar",
        },
        "type_dataset_ref" = {
          "cardinality" = "scalar",
        },
        "type_module_ref" = {
          "cardinality" = "scalar",
        },
        "type_event_type_ref" = {
          "cardinality" = "scalar",
        },
        "type_event_category_ref" = {
          "cardinality" = "scalar",
        },
        "type_event_kind_ref" = {
          "cardinality" = "scalar",
        },
        "type_kind_binding" = {
          "cardinality" = "scalar",
          "allowed_values" = ["native_event_kind"],
        },
        "type_reporting_label" = ecspect_shared_4,
        "tenant_cloud_account_ref" = {
          "cardinality" = "scalar",
        },
        "tenant_organization_ref" = {
          "cardinality" = "scalar",
        },
        "tenant_service_ref" = {
          "cardinality" = "scalar",
        },
        "tenant_service_node_ref" = {
          "cardinality" = "scalar",
        },
        "tenant_namespace_ref" = {
          "cardinality" = "scalar",
        },
        "tenant_partition_uid" = ecspect_shared_4,
      },
      "not_together" = [
        ["original_uid_ref", "original_message_type_ref"],
        ["original_uid_ref", "original_sequence_decimal_ref"],
        ["original_message_type_ref", "original_sequence_decimal_ref"],
        ["correlation_group_uid", "correlation_trace_ref"],
        ["correlation_group_uid", "correlation_transaction_ref"],
        ["correlation_trace_ref", "correlation_transaction_ref"],
        ["source_provider_ref", "source_dataset_ref"],
        ["source_provider_ref", "source_module_ref"],
        ["source_provider_ref", "source_reporting_label"],
        ["source_dataset_ref", "source_module_ref"],
        ["source_dataset_ref", "source_reporting_label"],
        ["source_module_ref", "source_reporting_label"],
        ["type_provider_ref", "type_dataset_ref"],
        ["type_provider_ref", "type_module_ref"],
        ["type_provider_ref", "type_event_type_ref"],
        ["type_provider_ref", "type_event_category_ref"],
        ["type_provider_ref", "type_event_kind_ref"],
        ["type_provider_ref", "type_kind_binding"],
        ["type_provider_ref", "type_reporting_label"],
        ["type_dataset_ref", "type_module_ref"],
        ["type_dataset_ref", "type_event_type_ref"],
        ["type_dataset_ref", "type_event_category_ref"],
        ["type_dataset_ref", "type_event_kind_ref"],
        ["type_dataset_ref", "type_kind_binding"],
        ["type_dataset_ref", "type_reporting_label"],
        ["type_module_ref", "type_event_type_ref"],
        ["type_module_ref", "type_event_category_ref"],
        ["type_module_ref", "type_event_kind_ref"],
        ["type_module_ref", "type_kind_binding"],
        ["type_module_ref", "type_reporting_label"],
        ["type_event_type_ref", "type_event_category_ref"],
        ["type_event_type_ref", "type_event_kind_ref"],
        ["type_event_type_ref", "type_kind_binding"],
        ["type_event_type_ref", "type_reporting_label"],
        ["type_event_category_ref", "type_event_kind_ref"],
        ["type_event_category_ref", "type_kind_binding"],
        ["type_event_category_ref", "type_reporting_label"],
        ["type_event_kind_ref", "type_kind_binding"],
        ["type_event_kind_ref", "type_reporting_label"],
        ["type_kind_binding", "type_reporting_label"],
        ["tenant_cloud_account_ref", "tenant_organization_ref"],
        ["tenant_cloud_account_ref", "tenant_service_ref"],
        ["tenant_cloud_account_ref", "tenant_service_node_ref"],
        ["tenant_cloud_account_ref", "tenant_namespace_ref"],
        ["tenant_cloud_account_ref", "tenant_partition_uid"],
        ["tenant_organization_ref", "tenant_service_ref"],
        ["tenant_organization_ref", "tenant_service_node_ref"],
        ["tenant_organization_ref", "tenant_namespace_ref"],
        ["tenant_organization_ref", "tenant_partition_uid"],
        ["tenant_service_ref", "tenant_service_node_ref"],
        ["tenant_service_ref", "tenant_namespace_ref"],
        ["tenant_service_ref", "tenant_partition_uid"],
        ["tenant_service_node_ref", "tenant_namespace_ref"],
        ["tenant_service_node_ref", "tenant_partition_uid"],
        ["tenant_namespace_ref", "tenant_partition_uid"],
      ],
      "variant" = {
        "field" = "type_kind_binding",
        "required" = false,
        "untagged" = {
          "forbidden" = ["type_event_kind_ref"],
        },
        "cases" = {
          "native_event_kind" = {
            "forbidden" = ["type_event_kind_ref"],
          },
        },
      },
    },
    "tags" = {
      "cardinality" = "native",
      "min_length" = 0,
    },
    "log.syslog.msgid" = {},
    "event.sequence" = {},
    "message" = {
      "cardinality" = "native",
      "min_length" = 0,
    },
    "event.module" = {
      "cardinality" = "scalar",
    },
    "data_stream.namespace" = {
      "cardinality" = "scalar",
      "lexical" = "data_stream_namespace",
      "max_length" = 100,
    },
    "event.code" = {},
  },
  "record_references" = {
    "metadata_label" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "label_refs",
          },
        ],
      },
      "target" = {
        "root" = "tags",
        "value_type" = "string",
      },
    },
    "metadata_debug" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "debug_refs",
          },
        ],
      },
      "target" = {
        "root" = "error.message",
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "message",
            "value_type" = "string",
          },
        ],
      },
    },
    "metadata_uid" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = ecspect_shared_8,
      },
      "target" = ecspect_shared_22,
    },
    "metadata_original_uid" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "original_uid_ref",
          },
        ],
      },
      "target" = ecspect_shared_22,
    },
    "metadata_original_message_type" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "original_message_type_ref",
          },
        ],
      },
      "target" = {
        "root" = "log.syslog.msgid",
        "value_type" = "string",
      },
    },
    "metadata_original_sequence_decimal" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "original_sequence_decimal_ref",
          },
        ],
      },
      "target" = ecspect_shared_18,
    },
    "metadata_correlation_trace" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "correlation_trace_ref",
          },
        ],
      },
      "target" = {
        "root" = "trace.id",
        "value_type" = "string",
      },
    },
    "metadata_correlation_transaction" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "correlation_transaction_ref",
          },
        ],
      },
      "target" = {
        "root" = "transaction",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
      },
    },
    "metadata_tag_key" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tags",
          },
          {
            "field" = "key_ref",
          },
        ],
      },
      "target" = {
        "root" = "labels",
        "dictionary" = "keys",
        "value_type" = "string",
      },
    },
    "metadata_tag_value_ref" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tags",
          },
          {
            "field" = "value_ref",
          },
        ],
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_13,
    },
    "metadata_tag_values_refs" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tags",
          },
          {
            "field" = "values_refs",
          },
        ],
      },
      "target" = ecspect_shared_14,
      "within" = ecspect_shared_13,
    },
    "metadata_sequence" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "sequence_ref",
          },
        ],
      },
      "target" = ecspect_shared_18,
    },
    "metadata_source_provider" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "source_provider_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
    },
    "metadata_source_dataset" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "source_dataset_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
    },
    "metadata_source_module" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "source_module_ref",
          },
        ],
      },
      "target" = ecspect_shared_21,
    },
    "metadata_type_provider" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "type_provider_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
    },
    "metadata_type_dataset" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "type_dataset_ref",
          },
        ],
      },
      "target" = ecspect_shared_19,
    },
    "metadata_type_module" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "type_module_ref",
          },
        ],
      },
      "target" = ecspect_shared_21,
    },
    "metadata_type_event_type" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "type_event_type_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.type",
        "value_type" = "string",
      },
    },
    "metadata_type_event_category" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "type_event_category_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.category",
        "value_type" = "string",
      },
    },
    "metadata_tenant_cloud_account" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tenant_cloud_account_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "cloud.origin",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
          },
          {
            "root" = "cloud.target",
            "descend" = ecspect_shared_7,
            "value_type" = "string",
            "variant" = {
              "untagged" = true,
              "cases" = ["resource_details", "databucket", "database", "table"],
            },
          },
        ],
      },
    },
    "metadata_tenant_organization" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tenant_organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
        "variant" = {
          "untagged" = true,
          "cases" = [
            "file_publisher",
            "signature_developer",
            "proxy_provider",
            "associated_organization",
            "organizational_unit",
            "associated_account",
            "ai_model_provider",
            "authentication_factor_provider",
            "identity_configuration_provider",
          ],
        },
      },
    },
    "metadata_tenant_service" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tenant_service_ref",
          },
        ],
      },
      "target" = {
        "root" = "service",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "service.origin",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
          },
          {
            "root" = "service.target",
            "descend" = ecspect_shared_1,
            "value_type" = "string",
          },
        ],
      },
    },
    "metadata_tenant_service_node" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tenant_service_node_ref",
          },
        ],
      },
      "target" = {
        "root" = "service",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
        "alternatives" = [
          {
            "root" = "service.origin",
            "descend" = ecspect_shared_9,
            "value_type" = "string",
          },
          {
            "root" = "service.target",
            "descend" = ecspect_shared_9,
            "value_type" = "string",
          },
        ],
      },
    },
    "metadata_tenant_namespace" = {
      "source" = {
        "root" = "event.ecspect.metadata_observation",
        "descend" = [
          {
            "field" = "tenant_namespace_ref",
          },
        ],
      },
      "target" = {
        "root" = "data_stream.namespace",
        "value_type" = "string",
      },
    },
  },
}

  ),
  "entity-subject-selection" = (
# entity subject selection: complete local source facts and their owned rules.
{
  "fields" = {
    "ecspect.target.context.entity_subject_presence" = {
      "cardinality" = "scalar",
      "allowed_values" = ["empty"],
    },
  },
  "if_present" = {
    "ecspect.target.context.entity_subject_presence" = {
      "fields" = {
        "ecspect.target.query.evidence_type" = {
          "cardinality" = "scalar",
          "allowed_values" = ["network_interfaces"],
        },
      },
    },
  },
}

  ),
  "queries" = (
# queries: complete local source facts and their owned rules.
{
  "fields" = {
    "ecspect.target.query.service_ref" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.query.result" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.query.unmapped_result_code" = ecspect_shared_10,
    "ecspect.target.query.result_label" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.query.evidence_type" = ecspect_shared_2,
    "ecspect.target.query_info_observation" = {
      "cardinality" = "scalar",
      "fields" = {
        "binding" = {
          "cardinality" = "scalar",
        },
        "native_ref" = ecspect_shared_2,
        "uid_ref" = {
          "cardinality" = "scalar",
        },
        "uid_numeric_ref" = {
          "cardinality" = "scalar",
        },
        "name_ref" = {
          "cardinality" = "scalar",
        },
        "query_time_dt" = {
          "cardinality" = "scalar",
          "lexical" = "ocsf_datetime",
        },
        "data_json" = {
          "cardinality" = "scalar",
        },
        "statement" = ecspect_shared_2,
        "executed_at" = {
          "cardinality" = "scalar",
        },
        "result_bytes" = {
          "cardinality" = "scalar",
        },
      },
      "variant" = {
        "field" = "binding",
        "required" = true,
        "cases" = {
          "target_query" = {},
          "generating_rule" = {},
          "query_span" = {
            "fields" = {
              "uid_ref" = ecspect_shared_12,
            },
          },
          "query_action" = {
            "fields" = {
              "name_ref" = ecspect_shared_12,
            },
            "forbidden" = ["uid_ref", "uid_numeric_ref"],
          },
        },
      },
      "any_of" = [
        ["uid_ref"],
        ["name_ref"],
      ],
      "dependent_any_of" = {
        "uid_numeric_ref" = [
          ["uid_ref"],
        ],
      },
    },
  },
  "record_references" = {
    "direct_service_source_parent" = {
      "source" = {
        "root" = "ecspect.target.query.service_ref",
      },
      "target" = {
        "root" = "ecspect.target.tracing_service",
      },
    },
    "query_info_target_query_native" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "target_query",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "query_info",
      },
    },
    "query_info_target_query_uid_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "target_query",
        "descend" = ecspect_shared_8,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "query_info",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
      },
      "within" = ecspect_shared_0,
    },
    "query_info_target_query_name_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "target_query",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "query_info",
        "descend" = ecspect_shared_15,
        "value_type" = "string",
      },
      "within" = ecspect_shared_6,
    },
    "query_info_target_query_uid_numeric_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "target_query",
        "descend" = ecspect_shared_11,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "query_info",
        "descend" = [
          {
            "field" = "raw.uid_numeric",
          },
        ],
        "value_type" = "number",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 0,
        "field" = "native_ref",
        "target_field" = "raw.uid_numeric",
      },
    },
    "query_info_generating_rule_native" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "generating_rule",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_rule",
      },
    },
    "query_info_generating_rule_uid_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "generating_rule",
        "descend" = ecspect_shared_8,
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_rule",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
      },
      "within" = ecspect_shared_0,
    },
    "query_info_generating_rule_name_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "generating_rule",
        "descend" = ecspect_shared_5,
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_rule",
        "descend" = ecspect_shared_15,
        "value_type" = "string",
      },
      "within" = ecspect_shared_6,
    },
    "query_info_generating_rule_uid_numeric_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "generating_rule",
        "descend" = ecspect_shared_11,
      },
      "target" = {
        "root" = "rule",
        "variant" = "generating_rule",
        "descend" = ecspect_shared_1,
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_0,
    },
    "query_info_query_span_native" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "query_span",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "span",
      },
    },
    "query_info_query_span_uid_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "query_span",
        "descend" = ecspect_shared_8,
      },
      "target" = {
        "root" = "span.id",
        "value_type" = "string",
      },
      "within" = ecspect_shared_0,
    },
    "query_info_query_span_uid_numeric_ref" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "query_span",
        "descend" = ecspect_shared_11,
      },
      "target" = {
        "root" = "span.id",
        "value_type" = "string",
        "predicates" = {
          "lexical" = "long_decimal",
        },
      },
      "within" = ecspect_shared_0,
    },
    "query_info_query_span_name" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "query_span",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_20,
    },
    "query_info_query_action_native" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "query_action",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "event",
      },
    },
    "query_info_query_action_name" = {
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "variant" = "query_action",
        "descend" = ecspect_shared_5,
      },
      "target" = ecspect_shared_20,
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 0,
        "field" = "native_ref",
        "target_field" = "action",
      },
    },
  },
  "record_json_text" = {
    "query_info_data" = {
      "mode" = "value_exact",
      "source" = {
        "root" = "ecspect.target.query_info_observation",
        "descend" = [
          {
            "field" = "data_json",
          },
        ],
      },
    },
  },
  "one_of" = {
    "query-result-representation" = [
      ["ecspect.target.query.result"],
      ["ecspect.target.query.unmapped_result_code"],
    ],
  },
  "dependent_values" = {
    "ecspect-target-query-unmapped-result-code-equals-99" = {
      "field" = "ecspect.target.query.unmapped_result_code",
      "equals" = 99,
      "any_of" = [
        ["ecspect.target.query.result_label"],
      ],
    },
  },
}

  ),
}) & {"event-integrity"=(import "../../../event-hash-cardinality.ncl")}
