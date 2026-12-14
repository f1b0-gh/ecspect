let ecspect_shared_0 = {"fields"={"incident_ref"={"cardinality"="scalar","required"=true}},"forbidden"=["native_ref","title_ref","src_url_ref","description","data_sources","types","related_event_count","related_event_count_decimal","created_time_millis","created_time_dt","modified_time_millis","modified_time_dt","first_seen_time_millis","first_seen_time_dt","last_seen_time_millis","last_seen_time_dt"]} in
let ecspect_shared_1 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_2 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_3 = [{"field"="uid_ref"}] in
let ecspect_shared_4 = [{"field"="incident_ref"}] in
let ecspect_shared_5 = [["identifier"],["label"]] in
let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# finding-observations; complete fields and source-owned constraints.
{
  "fields" = {
    "event.ecspect.finding_observation" = {
      "cardinality" = "array",
      "fields" = {
        "native_ref" = {
          "cardinality" = "scalar",
        },
        "incident_ref" = {
          "cardinality" = "scalar",
        },
        "title_ref" = {
          "cardinality" = "scalar",
        },
        "src_url_ref" = {
          "cardinality" = "scalar",
        },
        "uid_ref" = ecspect_shared_1,
        "binding" = ecspect_shared_1,
        "description" = {
          "cardinality" = "scalar",
        },
        "data_sources" = {
          "cardinality" = "array",
        },
        "types" = {
          "cardinality" = "array",
        },
        "related_event_count" = {
          "cardinality" = "scalar",
          "minimum" = 0,
        },
        "related_event_count_decimal" = {
          "cardinality" = "scalar",
          "lexical" = "integer_decimal",
        },
        "created_time_millis" = {
          "cardinality" = "scalar",
        },
        "created_time_dt" = ecspect_shared_2,
        "modified_time_millis" = {
          "cardinality" = "scalar",
        },
        "modified_time_dt" = ecspect_shared_2,
        "first_seen_time_millis" = {
          "cardinality" = "scalar",
        },
        "first_seen_time_dt" = ecspect_shared_2,
        "last_seen_time_millis" = {
          "cardinality" = "scalar",
        },
        "last_seen_time_dt" = ecspect_shared_2,
        "attack_graph" = {
          "cardinality" = "scalar",
          "fields" = {
            "identifier" = {
              "cardinality" = "scalar",
            },
            "numeric_identifier" = {
              "cardinality" = "scalar",
            },
            "label" = {
              "cardinality" = "scalar",
            },
            "description" = {
              "cardinality" = "scalar",
            },
            "graph_type" = {
              "cardinality" = "scalar",
            },
            "directed" = {
              "cardinality" = "scalar",
            },
            "query_language" = {
              "cardinality" = "scalar",
            },
            "query_language_label" = {
              "cardinality" = "scalar",
            },
            "unmapped_query_language_code" = {
              "cardinality" = "scalar",
              "allowed_values" = [0, 99],
            },
            "nodes" = {
              "cardinality" = "array",
              "required" = true,
              "fields" = {
                "key" = ecspect_shared_1,
                "label" = {
                  "cardinality" = "scalar",
                },
                "label_ref" = {
                  "cardinality" = "scalar",
                },
                "description" = {
                  "cardinality" = "scalar",
                },
                "node_class" = {
                  "cardinality" = "scalar",
                },
                "data_json" = {
                  "cardinality" = "scalar",
                },
                "native_ref" = {
                  "cardinality" = "scalar",
                },
                "native_uid_ref" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = [
                ["label", "label_ref"],
              ],
              "dependent_any_of" = {
                "native_ref" = [
                  ["native_uid_ref"],
                ],
                "native_uid_ref" = [
                  ["native_ref"],
                ],
                "label_ref" = [
                  ["native_ref", "native_uid_ref"],
                ],
              },
            },
            "edges" = {
              "cardinality" = "array",
              "fields" = {
                "identifier" = {
                  "cardinality" = "scalar",
                },
                "numeric_identifier" = {
                  "cardinality" = "scalar",
                },
                "label" = {
                  "cardinality" = "scalar",
                },
                "source_ref" = ecspect_shared_1,
                "target_ref" = ecspect_shared_1,
                "relation_label" = {
                  "cardinality" = "scalar",
                },
                "directed" = {
                  "cardinality" = "scalar",
                },
                "data_json" = {
                  "cardinality" = "scalar",
                },
                "native_relation" = {
                  "cardinality" = "scalar",
                },
                "native_relation_ref" = {
                  "cardinality" = "scalar",
                },
              },
              "any_of" = ecspect_shared_5,
              "dependent_any_of" = {
                "numeric_identifier" = [
                  ["identifier"],
                ],
                "native_relation" = [
                  ["native_relation_ref"],
                ],
                "native_relation_ref" = [
                  ["native_relation"],
                ],
              },
            },
          },
          "any_of" = ecspect_shared_5,
          "dependent_any_of" = {
            "numeric_identifier" = [
              ["identifier"],
            ],
          },
          "not_together" = [
            ["query_language", "unmapped_query_language_code"],
          ],
        },
        "tags" = {
          "cardinality" = "array",
          "fields" = {
            "key" = {
              "cardinality" = "scalar",
              "required" = true,
              "min_length" = 0,
            },
            "value" = {
              "cardinality" = "scalar",
              "min_length" = 0,
            },
            "values" = {
              "cardinality" = "array",
              "min_length" = 0,
            },
          },
          "any_of" = [
            ["value"],
            ["values"],
          ],
        },
      },
      "variant" = {
        "field" = "binding",
        "required" = true,
        "cases" = {
          "action_target" = {
            "fields" = {
              "native_ref" = ecspect_shared_1,
            },
            "forbidden" = ["incident_ref"],
          },
          "incident_owns" = ecspect_shared_0,
          "incident_administers" = ecspect_shared_0,
          "incident_depends_on" = ecspect_shared_0,
          "incident_supervises" = ecspect_shared_0,
        },
      },
      "not_together" = [
        ["related_event_count", "related_event_count_decimal"],
      ],
    },
    "event.ecspect.finding_context.finding_info_refs" = {
      "cardinality" = "array",
      "required" = selection.finding_info_required,
    },
  },
  "record_references" = {
    "incident_finding_info_list" = {
      "source" = "event.ecspect.finding_context.finding_info_refs",
      "target" = {
        "root" = "event.ecspect.finding_observation",
      },
    },
    "finding_observation_target" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "action_target",
        "descend" = [
          {
            "field" = "native_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "related_finding",
      },
    },
    "finding_observation_uid_ref" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "action_target",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "related_finding",
        "descend" = [
          {
            "field" = "id",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "native_ref",
        "depth" = 0,
        "target_field" = "id",
      },
    },
    "finding_observation_title_ref" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "action_target",
        "descend" = [
          {
            "field" = "title_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "related_finding",
        "descend" = [
          {
            "field" = "display_name",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "native_ref",
        "depth" = 0,
        "target_field" = "display_name",
      },
    },
    "finding_observation_src_url_ref" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "action_target",
        "descend" = [
          {
            "field" = "src_url_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "related_finding",
        "descend" = [
          {
            "field" = "reference",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "native_ref",
        "depth" = 0,
        "target_field" = "reference",
      },
    },
    "finding_observation_owns_owner" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_owns",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "entity",
      },
    },
    "finding_observation_owns_uid" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_owns",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "entity",
        "descend" = [
          {
            "field" = "relationships.owns.entity.id",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "incident_ref",
        "depth" = 0,
        "target_field" = "relationships.owns.entity.id",
      },
    },
    "finding_observation_administers_owner" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_administers",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "entity",
      },
    },
    "finding_observation_administers_uid" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_administers",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "entity",
        "descend" = [
          {
            "field" = "relationships.administers.entity.id",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "incident_ref",
        "depth" = 0,
        "target_field" = "relationships.administers.entity.id",
      },
    },
    "finding_observation_depends_on_owner" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_depends_on",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "entity",
      },
    },
    "finding_observation_depends_on_uid" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_depends_on",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "entity",
        "descend" = [
          {
            "field" = "relationships.depends_on.entity.id",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "incident_ref",
        "depth" = 0,
        "target_field" = "relationships.depends_on.entity.id",
      },
    },
    "finding_observation_supervises_owner" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_supervises",
        "descend" = ecspect_shared_4,
      },
      "target" = {
        "root" = "entity",
      },
    },
    "finding_observation_supervises_uid" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "variant" = "incident_supervises",
        "descend" = ecspect_shared_3,
      },
      "target" = {
        "root" = "entity",
        "descend" = [
          {
            "field" = "relationships.supervises.entity.id",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "field" = "incident_ref",
        "depth" = 0,
        "target_field" = "relationships.supervises.entity.id",
      },
    },
  },
  "record_graphs" = {
    "finding_observation_graph" = {
      "owner" = {
        "root" = "event.ecspect.finding_observation",
        "descend" = [
          {
            "field" = "attack_graph",
          },
        ],
      },
      "nodes" = "nodes",
      "key" = "key",
      "edges" = "edges",
      "source" = "source_ref",
      "target" = "target_ref",
      "native" = {
        "owners" = [
          {
            "root" = "entity.target",
          },
          {
            "root" = "entity",
          },
        ],
        "node_reference" = "native_ref",
        "identity_reference" = "native_uid_ref",
        "edge_kind" = "native_relation",
        "edge_reference" = "native_relation_ref",
        "label_reference" = "label_ref",
      },
    },
  },
  "record_json_text" = {
    "finding_observation_graph_nodes_data" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "descend" = [
          {
            "field" = "attack_graph",
          },
          {
            "field" = "nodes",
          },
          {
            "field" = "data_json",
          },
        ],
      },
    },
    "finding_observation_graph_edges_data" = {
      "source" = {
        "root" = "event.ecspect.finding_observation",
        "descend" = [
          {
            "field" = "attack_graph",
          },
          {
            "field" = "edges",
          },
          {
            "field" = "data_json",
          },
        ],
      },
    },
  },
}
