let ecspect_shared_0 = {"kind"="target_reference","field"="parent_ref"} in
let ecspect_shared_1 = {"cardinality"="scalar","min_length"=0} in
# findings / evidence: complete local source facts and their owned rules.
{
  "fields" = {
    # The ordered evidence list refers to these independent typed observations.
    # Neither a fingerprint nor its label grants an ECS entity role.
    "event.ecspect.ja4_fingerprints" = import "../../../ja4-fingerprints.ncl",
    "ecspect.target.finding_evidence" = {
      "cardinality" = "array",
      "fields" = {
        "ja4_refs" = {cardinality = "array"},
        "device_ref" = {
          "cardinality" = "scalar",
        },
        "container_ref" = {
          "cardinality" = "scalar",
        },
        "file_ref" = {
          "cardinality" = "scalar",
        },
        "win_service_ref" = {
          "cardinality" = "scalar",
        },
        "actor_observation_ref" = {
          "cardinality" = "scalar",
        },
        "job_ref" = {
          "cardinality" = "scalar",
        },
        "query_ref" = {
          "cardinality" = "scalar",
        },
        "tls_context_ref" = {
          "cardinality" = "scalar",
        },
        "ai_agent_ref" = {
          "cardinality" = "scalar",
          "min_length" = 1,
        },
        "src_endpoint_ref" = {
          "cardinality" = "scalar",
        },
        "dst_endpoint_ref" = {
          "cardinality" = "scalar",
        },
        "user_source_ref" = {
          "cardinality" = "scalar",
        },
        "url_ref" = {
          "cardinality" = "scalar",
        },
        "resource_refs" = {
          "cardinality" = "array",
        },
        "databucket_ref" = {
          "cardinality" = "scalar",
        },
        "database_ref" = {
          "cardinality" = "scalar",
        },
        "email_ref" = {
          "cardinality" = "scalar",
        },
        "script_ref" = {
          "cardinality" = "scalar",
        },
        "http_request_ref" = {
          "cardinality" = "scalar",
        },
        "api_ref" = {
          "cardinality" = "scalar",
        },
        "http_response_ref" = {
          "cardinality" = "scalar",
        },
        "data_json" = {
          "cardinality" = "scalar",
        },
        "identifier" = ecspect_shared_1,
        "name" = ecspect_shared_1,
        "verdict_label" = ecspect_shared_1,
        "numeric_identifier" = {
          "cardinality" = "scalar",
        },
        "verdict" = {
          "cardinality" = "scalar",
        },
        "unmapped_verdict_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
      
        "connection_info_ref" = {cardinality = "scalar"},
        "process_ref" = {cardinality = "scalar"},
        "reg_key_ref" = {cardinality = "scalar"},
        "reg_value_ref" = {cardinality = "scalar"},
      },
      "dependent_any_of" = {
        "numeric_identifier" = [
          ["identifier"],
        ],
      },
      "not_together" = [
        ["verdict", "unmapped_verdict_code"],
      ],
      "dependent_values" = [{
        field = "unmapped_verdict_code", equals = 99,
        any_of = [["verdict_label"]],
      }],
    },
  },
  "record_references" = {
    finding_evidence_ja4 = {
      source = {root = "ecspect.target.finding_evidence", descend = [{field = "ja4_refs"}]},
      target = {root = "event.ecspect.ja4_fingerprints"},
    },
    finding_evidence_process = {
      source = {root = "ecspect.target.finding_evidence", descend = [{field = "process_ref"}]},
      target = {root = "event.ecspect.process_source_observation", variant = "process"},
    },
    "finding_evidence_device" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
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
    "finding_evidence_container" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "container_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.container_observation",
      },
    },
    "finding_evidence_file" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "file_ref",
          },
        ],
      },
      "target" = {
        "root" = "file",
        "variant" = {
          "cases" = ["infected_file", "source_file", "related_file"],
        },
      },
    },
    "finding_evidence_win_service" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "win_service_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.service_observation",
        "variant" = {
          "cases" = ["primary", "origin", "target"],
        },
      },
    },
    "finding_evidence_ai_agent" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "ai_agent_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.ai_agent_observation",
      },
    },
    "finding_evidence_job" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "job_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "scheduled_job",
      },
    },
    "finding_query_evidence" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "query_ref",
          },
        ],
      },
      "target" = "ecspect.target.dns_query_link",
    },
    "finding_tls_context" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "tls_context_ref",
          },
        ],
      },
      "target" = {
        "root" = "tls",
        "variant" = "finding_evidence",
        "descend" = [
          {
            "field" = "ecspect.evidence",
          },
        ],
      },
      "within" = {
        "kind" = "target_reference",
        "field" = "owner_ref",
      },
    },
    "evidence_actor_observation" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "actor_observation_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.actor_observation",
      },
    },
    "finding_evidence_src_endpoint" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "src_endpoint_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.endpoint_observation",
        "variant" = "source",
      },
    },
    "finding_evidence_dst_endpoint" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "dst_endpoint_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.endpoint_observation",
        "variant" = "destination",
      },
    },
    "source_user_parent_evidence_user" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "user_source_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "evidence_user",
      },
      "within" = ecspect_shared_0,
    },
    "finding_evidence_url" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "url_ref",
          },
        ],
      },
      "target" = {
        "root" = "url",
        "variant" = "source_url",
      },
    },
    "finding_evidence_resource_refs" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "resource_refs",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "resource",
        "alternatives" = [
          {
            "root" = "cloud.target",
            "variant" = "resource_details",
          },
        ],
      },
    },
    "finding_evidence_databucket_ref" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "databucket_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "alternatives" = [
          {
            "root" = "cloud.target",
            "variant" = "databucket",
          },
        ],
      },
    },
    "finding_evidence_database_ref" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "database_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "database",
        "alternatives" = [
          {
            "root" = "cloud.target",
            "variant" = "database",
          },
        ],
      },
    },
    "embedded_email_parent_evidence" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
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
            "variant" = "evidence",
          },
        ],
      },
      "within" = ecspect_shared_0,
    },
    "embedded_script_parent_evidence" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "script_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "script",
        "descend" = [
          {
            "field" = "ecspect.script",
            "variant" = "evidence",
          },
        ],
      },
      "within" = ecspect_shared_0,
    },
    "finding_evidence_http_request" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "http_request_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.http_request_observation",
        "variant" = "evidence",
      },
      "within" = ecspect_shared_0,
    },
    "finding_evidence_api" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "api_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.api",
        "variant" = "evidence",
      },
      "within" = ecspect_shared_0,
    },
    "source_http_response_evidence_source" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "http_response_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.http_response_observation",
        "variant" = "evidence",
      },
      "within" = ecspect_shared_0,
    },
  
    "finding_evidence_reg_key" = {"source" = {"root" = "ecspect.target.finding_evidence", "descend" = [{"field" = "reg_key_ref"}]}, "target" = {"root" = "ecspect.target.registry_key_observation"}},
    "finding_evidence_reg_value" = {"source" = {"root" = "ecspect.target.finding_evidence", "descend" = [{"field" = "reg_value_ref"}]}, "target" = {"root" = "ecspect.target.registry_value_observation"}},
    "finding_evidence_connection_info" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [{
          "field" = "connection_info_ref",
        }],
      },
      "target" = {
        "root" = "ecspect.target.connection_observation",
      },
    },
  },
  "record_json_text" = {
    "finding_evidence_data" = {
      "source" = {
        "root" = "ecspect.target.finding_evidence",
        "descend" = [
          {
            "field" = "data_json",
          },
        ],
      },
    },
  },
}
