# Release 1.10 historical review amendments, independently bound to fresh native rules.
[
  {
    "id" = 11855,
    "source" = "database",
    "target" = "entity.target.type",
    "group" = "reference/ecs/ocsf-object-bindings-0.13.0.yml#/bindings/8",
    "disposition" = "accepted_historical_only",
    "reason" = "The reported database has a qualified Cloud Resources Inventory owner. Its source-owned object preserves the database. The native audit does not emit entity.target.type for this object.",
    "alternative" = "Read the source-owned reported_detail_database. Introduce a database classification only on an explicitly selected resource when its target contract admits that value.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/24",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/61671",
      "correspondences/native/1.10.0/cloud_resources_inventory_info_reported_source_details_cloud_resource_inventory.ncl",
      "catalogue/objects/native/resource/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11856,
    "source" = "databucket",
    "target" = "entity.target.type",
    "group" = "reference/ecs/ocsf-object-bindings-0.13.0.yml#/bindings/8",
    "disposition" = "accepted_historical_only",
    "reason" = "The cloud inventory constructor creates a distinct entity.target and emits its databucket context role. That marker has a different field and vocabulary from entity.target.type.",
    "alternative" = "Use the emitted databucket role on that same resource. Keep any high-level native bucket classification separately qualified.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/25",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/39870",
      "correspondences/native/1.10.0/cloud_resources_inventory_info_reported_databucket.ncl",
      "correspondences/native/reported-databucket-root.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11863,
    "source" = "timespan at_least_one(duration, duration_days, duration_hours, duration_mins, duration_months, duration_secs, duration_weeks, duration_years, end_time, start_time)",
    "target" = "entity.target[].ecspect.patch_timespan",
    "group" = "reference/ecs/ocsf-object-bindings-0.19.0.yml#/constraints/2",
    "disposition" = "mapped",
    "reason" = "The registered Compliance Finding remediation article preserves milliseconds, seven separate calendar or elapsed duration components and both interval endpoints. Its linked ancestry keeps each article separate. Patch State exposes kb_article_list in the pinned source but has no corresponding native article timespan branch.",
    "alternative" = "Use the individually typed remediation article members, including exact decimal alternatives. For a Patch State input retain the original article and report the missing owner-specific binding.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/32",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35873",
      "correspondences/native/1.10.0/scoped-compliance_finding-remediation.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35874",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35875",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35876",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35877",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35878",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35879",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35880",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35881",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35882",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35883",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35884",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35885",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35886",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35887",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35894",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35896",
      "catalogue/objects/extensions/patch_timespan_metadata/main.ncl",
    ],
    "replacements" = [
      {
        "canonical" = "objects.timespan.attributes.duration",
        "target" = "entity.target.ecspect.patch_timespan.duration_ms",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_days",
        "target" = "entity.target.ecspect.patch_timespan.duration_days",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_days",
        "target" = "entity.target.ecspect.patch_timespan.duration_days_decimal",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer_decimal",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "encode_out_of_range_integer_as_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "decimal_text",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_hours",
        "target" = "entity.target.ecspect.patch_timespan.duration_hours",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_hours",
        "target" = "entity.target.ecspect.patch_timespan.duration_hours_decimal",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer_decimal",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "encode_out_of_range_integer_as_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "decimal_text",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_mins",
        "target" = "entity.target.ecspect.patch_timespan.duration_mins",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_mins",
        "target" = "entity.target.ecspect.patch_timespan.duration_mins_decimal",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer_decimal",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "encode_out_of_range_integer_as_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "decimal_text",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_months",
        "target" = "entity.target.ecspect.patch_timespan.duration_months",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_months",
        "target" = "entity.target.ecspect.patch_timespan.duration_months_decimal",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer_decimal",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "encode_out_of_range_integer_as_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "decimal_text",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_secs",
        "target" = "entity.target.ecspect.patch_timespan.duration_secs",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_secs",
        "target" = "entity.target.ecspect.patch_timespan.duration_secs_decimal",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer_decimal",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "encode_out_of_range_integer_as_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "decimal_text",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_weeks",
        "target" = "entity.target.ecspect.patch_timespan.duration_weeks",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_weeks",
        "target" = "entity.target.ecspect.patch_timespan.duration_weeks_decimal",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer_decimal",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "encode_out_of_range_integer_as_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "decimal_text",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_years",
        "target" = "entity.target.ecspect.patch_timespan.duration_years",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "exact_integer_to_signed_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "signed_i64",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.duration_years",
        "target" = "entity.target.ecspect.patch_timespan.duration_years_decimal",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_integer_decimal",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "transformation" = "encode_out_of_range_integer_as_decimal",
              "source_encoding" = "exact_integer",
              "target_encoding" = "decimal_text",
              "fraction" = "refused",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.start_time",
        "target" = "entity.target.ecspect.patch_timespan.start_at",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_timestamp",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "source_encoding" = {
                "datetime_field" = "remediation.kb_article_list.avg_timespan.start_time_dt",
                "epoch_field" = "remediation.kb_article_list.avg_timespan.start_time",
                "kind" = "paired_timestamp_millis",
              },
              "target_encoding" = "signed_i64",
              "epoch_unit" = "milliseconds",
              "agreement" = "same_exact_instant_when_both_present",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
      {
        "canonical" = "objects.timespan.attributes.end_time",
        "target" = "entity.target.ecspect.patch_timespan.end_at",
        "declaration" = "ocsf.compliance_finding.remediation_recommendation",
        "proof" = {
          "target_context_json" = {
            "operation" = "fresh_records",
            "role" = "record_linked_timestamp",
            "predicate" = {
              "linked_ancestry" = [
                {
                  "binding" = {
                    "owner_endpoint" = {
                      "field" = "remediation_ref",
                      "pool" = "ecspect.target.remediation",
                    },
                    "table" = "ecspect.target.remediation_kb_link",
                    "target_endpoint" = {
                      "cardinality" = "array",
                      "field" = "article_refs",
                      "pool" = "entity.target",
                    },
                  },
                  "scope" = {
                    "field" = "entity.target.ecspect.context.role",
                    "origin" = "conversion_constant",
                    "value" = "kb_article",
                  },
                  "source_form" = "array",
                  "source_parent" = "remediation",
                  "source_parent_object" = "remediation",
                  "source_path" = "remediation.kb_article_list",
                  "source_record" = "kb_article",
                  "target_collection" = "entity.target",
                  "target_owner" = "ecspect.target.remediation",
                },
              ],
              "source_encoding" = {
                "datetime_field" = "remediation.kb_article_list.avg_timespan.end_time_dt",
                "epoch_field" = "remediation.kb_article_list.avg_timespan.end_time",
                "kind" = "paired_timestamp_millis",
              },
              "target_encoding" = "signed_i64",
              "epoch_unit" = "milliseconds",
              "agreement" = "same_exact_instant_when_both_present",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.compliance_finding.remediation_recommendation",
              "rule_sha256" = "c5d77e360f9879f48f5a5f866910a3fb3c5f91c621b3a2baac4ed0efbe505ccb",
              "source" = {
                "class" = "compliance_finding",
                "class_uid" = 2003,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
    ],
  },
  {
    "id" = 11864,
    "source" = "database",
    "target" = "cloud.target.entity.type",
    "group" = "reference/ecs/ocsf-object-bindings-0.20.0.yml#/bindings/8",
    "disposition" = "accepted_historical_only",
    "reason" = "The registered cloud inventory database occurrence preserves its source-owned database tree. Its presence does not supply a particular cloud.target entity.type together with a provider/account/region binding.",
    "alternative" = "Read the scoped database tree. Emit a normalized cloud classification only if the same cloud item and role are explicitly established.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/33",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/61671",
      "correspondences/native/1.10.0/cloud_resources_inventory_info_reported_source_details_cloud_resource_inventory.ncl",
      "catalogue/objects/native/cloud_resource/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11865,
    "source" = "databucket",
    "target" = "cloud.target.entity.type",
    "group" = "reference/ecs/ocsf-object-bindings-0.20.0.yml#/bindings/8",
    "disposition" = "accepted_historical_only",
    "reason" = "A Cloud Resources Inventory databucket produces a role-tagged native entity.target. The converter does not emit cloud.target.entity.type or assert a provider/account/region linkage for that same entity.",
    "alternative" = "Use entity.target and its databucket role. Preserve qualified provider context separately until a same-item link is emitted.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/34",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/39870",
      "correspondences/native/1.10.0/cloud_resources_inventory_info_reported_databucket.ncl",
      "catalogue/objects/native/cloud_resource/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11866,
    "source" = "resource_details.type",
    "target" = "cloud.target.entity.sub_type",
    "group" = "reference/ecs/ocsf-object-bindings-0.20.0.yml#/bindings/9",
    "disposition" = "accepted_historical_only",
    "reason" = "The cloud inventory conversion creates separate resource occurrences, preserving the resource role. It does not carry the free-text resource_details.type to cloud.target.entity.sub_type in this inventory class.",
    "alternative" = "Retain the provider text with its own discovered resource. The separately verified API Activity resource-text conversion cannot certify cloud inventory ownership.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/35",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/36704",
      "correspondences/native/1.10.0/scoped-cloud_resources_inventory_info-reported-resources.ncl",
      "catalogue/objects/native/cloud_resource/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11869,
    "source" = "table",
    "target" = "cloud.target.entity.sub_type",
    "group" = "reference/ecs/ocsf-object-bindings-0.20.0.yml#/bindings/9",
    "disposition" = "mapped",
    "reason" = "The cloud inventory table has a dedicated source-owned object, including its own original name and UID when supplied. OCSF table declares no type attribute. A literal cloud subtype would be an inferred classification.",
    "alternative" = "Read the registered reported_record_table on this inventory. Keep table identity separate from database or high-level resource type.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/38",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/64936",
      "correspondences/native/1.10.0/cloud_resources_inventory_info_reported_source_records_cloud_resource_inventory.ncl",
      "catalogue/objects/extensions/reported_record_table_ocsf_fields/main.ncl",
    ],
    "replacements" = [
      {
        "canonical" = "classes.cloud_resources_inventory_info.attributes.table",
        "target" = "ecspect.target.reported_record_table",
        "declaration" = "ocsf.cloud_resources_inventory_info.reported_source_records.cloud_resource_inventory",
        "proof" = {
          "target_context_json" = {
            "operation" = "source_owned_record_tree",
            "role" = "source_owned_object",
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.cloud_resources_inventory_info.reported_source_records.cloud_resource_inventory",
              "rule_sha256" = "1c35f47614be631dc40a189f4417a09ba589494fcb43b64374a6ada5569ba32e",
              "source" = {
                "class" = "cloud_resources_inventory_info",
                "class_uid" = 5023,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
    ],
  },
  {
    "id" = 11882,
    "source" = "check",
    "target" = "entity.target",
    "group" = "reference/ecs/ocsf-object-bindings-0.42.0.yml#/native_reuse/0",
    "disposition" = "accepted_historical_only",
    "reason" = "The original Compliance check entity participates in the ordered compliance.checks membership link. The pinned array and target link exist, but the registered Compliance Finding conversion does not construct its check subjects.",
    "alternative" = "Keep the check objects and their original membership in the source. A check can lack an ID, and duplicate or empty lists carry meaning.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/51",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "catalogue/objects/extensions/compliance_check_link/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11883,
    "source" = "assessment",
    "target" = "entity.target",
    "group" = "reference/ecs/ocsf-object-bindings-0.42.0.yml#/native_reuse/0",
    "disposition" = "accepted_historical_only",
    "reason" = "The historical subjects are the members of compliance.assessments. The pinned assessment array and typed target links exist. The registered Compliance Finding inventory has no constructor for this membership.",
    "alternative" = "Preserve ordered assessment membership and keep assurance results separate from the optional policy relation.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/52",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "catalogue/objects/extensions/compliance_assessment_link/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11884,
    "source" = "resource_details",
    "target" = "entity.target",
    "group" = "reference/ecs/ocsf-object-bindings-0.42.0.yml#/native_reuse/0",
    "disposition" = "accepted_historical_only",
    "reason" = "Compliance Finding projects its top-level resource and resources into separately scoped native resource entities. The original 0.42 relationship specifically links each check to its resource. No checked native row carries that check-owned member.",
    "alternative" = "Use the verified top-level finding resources only for their own scope. Keep original check.resource attached to that check until a constructor emits its typed link.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/53",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/36709",
      "correspondences/native/1.10.0/scoped-compliance_finding-reported-resources.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/36715",
      "catalogue/objects/extensions/check_resource_link/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11885,
    "source" = "policy",
    "target" = "entity.target",
    "group" = "reference/ecs/ocsf-object-bindings-0.42.0.yml#/native_reuse/0",
    "disposition" = "accepted_historical_only",
    "reason" = "The original Compliance assessment optionally owns its policy. The 1.10 source defines assessment.policy and the target defines assessment_policy_link. No fresh native converter reconstructs that relationship.",
    "alternative" = "Retain the assessment-scoped policy. A policy from a separate authorization or data-classification occurrence cannot substitute.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/54",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "catalogue/objects/extensions/assessment_policy_link/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11886,
    "source" = "kb_article",
    "target" = "entity.target",
    "group" = "reference/ecs/ocsf-object-bindings-0.42.0.yml#/native_reuse/0",
    "disposition" = "accepted_historical_only",
    "reason" = "The registered Compliance Finding remediation constructor appends each reported KB article to entity.target and records the article reference under the owning remediation. The historical Compliance references and standards belong to distinct source lists.",
    "alternative" = "Use the registered remediation_kb_link for remediation only. Preserve compliance.compliance_references and compliance.compliance_standards with their list owners and order.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/55",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/35854",
      "correspondences/native/1.10.0/scoped-compliance_finding-remediation.ncl",
      "catalogue/objects/extensions/compliance_reference_link/main.ncl",
      "catalogue/objects/extensions/compliance_standard_link/main.ncl",
      "catalogue/objects/extensions/remediation_kb_link/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11887,
    "source" = "objects.malware",
    "target" = "threat.software.type",
    "group" = "reference/ecs/ocsf-object-bindings-0.57.0.yml#/bindings/2",
    "disposition" = "mapped",
    "reason" = "The Account Change root malware constructor appends one software occurrence per reported malware and sets type to Malware and the software context role to malware on that same occurrence. Its source requires classification_ids and a name or UID.",
    "alternative" = "Use threat.software.type only on a software occurrence produced by this constructor. Keep the reported classification codes and captions as separate malware facts.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/56",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/32574",
      "correspondences/native/1.10.0/account_change_malware_occurrences.ncl",
      "crates/ecspect-core/src/conversion/anchored_records/malware.rs",
      "crates/ecspect-core/tests/malware_cohort.rs",
    ],
    "replacements" = [
      {
        "canonical" = "classes.account_change.attributes.malware",
        "target" = "threat.software",
        "declaration" = "ocsf.account_change.malware",
        "proof" = {
          "target_context_json" = {
            "operation" = "malware_observations",
            "role" = "record_malware_owner",
            "predicate" = {
              "emitted_markers" = {
                "ecspect.context.role" = "malware",
                "type" = "Malware",
              },
              "required_source_members" = [
                "classification_ids",
              ],
              "source_any_of" = [
                [
                  "name",
                ],
                [
                  "uid",
                ],
              ],
              "source_encoding" = "object_array",
              "target_encoding" = "native_object_array",
              "transformation" = "append_one_software_occurrence_per_reported_malware",
            },
          },
          "provenance_json" = {
            "identity" = {
              "id" = "ocsf.account_change.malware",
              "rule_sha256" = "34343319783d19442844d230a0a05ce956e205c09e7f65e95bfab0a75679bd00",
              "source" = {
                "class" = "account_change",
                "class_uid" = 3001,
                "nickel_sha256" = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
                "version" = "1.10.0",
              },
            },
          },
        },
      },
    ],
  },
  {
    "id" = 11890,
    "source" = "osint.file.xattributes",
    "target" = "entity.target context file_entity; native id and preserved raw facts, not file.uid(owner UID)",
    "group" = "reference/ecs/ocsf-object-bindings-0.68.0.yml#/indicator_file_links/2",
    "disposition" = "accepted_historical_only",
    "reason" = "OCSF file.xattributes is an unordered map of arbitrary name/value pairs such as ACL or alternate stream facts. The indexed OSINT file projection does not retain those entries on an owned file-entity link; its separate UID and UID-numeric rows do not prove this property.",
    "alternative" = "Preserve the complete original OSINT file map. Qualify an opaque same-file representation separately without borrowing file.uid or the account owner.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/59",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "catalogue/objects/extensions/indicator_file_entity_link/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11892,
    "source" = "user_query.user and user.ldap_person.manager",
    "target" = "native user occurrences tagged inventory_subject or directory_manager",
    "group" = "reference/ecs/ocsf-object-bindings-0.75.0.yml#/qualified_relationships/0",
    "disposition" = "accepted_historical_only",
    "reason" = "The User Query constructor creates one distinct user and emits inventory_subject on that user. The historical decision also includes each nested LDAP manager. No registered User Query rule emits the directory_manager occurrence.",
    "alternative" = "Read the verified subject marker; keep manager identity and ownership separately in the original directory tree until its constructor exists.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/61",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/39214",
      "correspondences/native/1.10.0/user_query_required_inventory_user.ncl",
      "catalogue/states/directory_hierarchy_inventory/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11893,
    "source" = "user.ldap_person.manager relation",
    "target" = "manager occurrence user.entity.relationships.supervises.user and owner ecspect.directory.manager_ref",
    "group" = "reference/ecs/ocsf-object-bindings-0.75.0.yml#/qualified_relationships/1",
    "disposition" = "accepted_historical_only",
    "reason" = "The historical forest explicitly defines a subordinate-to-manager source edge and inverse manager-to-subordinate native supervision links. A registered User Query constructor does not project the reciprocal link or owner manager_ref.",
    "alternative" = "Keep the original subordinate and manager attached. Require a same-occurrence inverse relationship, including exact ID/name/domain/email arrays, before emitting the reciprocal relation.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/62",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "catalogue/objects/native/inventory_user/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11894,
    "source" = "user.phone_number and user.forward_addr",
    "target" = "local user.ecspect.inventory.phone_number and forward_address",
    "group" = "reference/ecs/ocsf-object-bindings-0.75.0.yml#/qualified_relationships/2",
    "disposition" = "accepted_historical_only",
    "reason" = "OCSF user defines distinct optional phone_number and forward_addr. Both target inventory leaves exist. The User Query identity constructor does not emit either local contact field.",
    "alternative" = "Preserve the two source values on the same inventory user. A forwarding address and the user’s own email address have distinct meanings.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/63",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "catalogue/objects/extensions/user_inventory_metadata/main.ncl",
    ],
    "replacements" = [],
  },
  {
    "id" = 11895,
    "source" = "previously selected user and ldap_person fields",
    "target" = "existing native fields and user.ecspect.directory metadata",
    "group" = "reference/ecs/ocsf-object-bindings-0.75.0.yml#/qualified_relationships/3",
    "disposition" = "accepted_historical_only",
    "reason" = "The original catch-all has no enumerated per-row paths. The selected User Query identity converter proves user.uid and user.name. The selected directory cost_center has a source descriptor and an explicit inventory target, but no User Query conversion.",
    "alternative" = "Use the verified source-owned UID and name. Qualify directory metadata per named attribute and retain its absence, empty lists and occurrence ownership.",
    "evidence" = [
      "migration/ocsf-1.10.0/historical-review/1.10.0.json#/64",
      "reference/ocsf/1.10.0.ncl",
      "correspondences/audits.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/39217",
      "correspondences/native/1.10.0/user_query_required_inventory_user.ncl",
      "migration/ocsf-1.10.0/historical-review/amended-native-rows.json#/rows/39219",
      "catalogue/objects/extensions/user_directory_metadata/main.ncl",
    ],
    "replacements" = [],
  },
]
