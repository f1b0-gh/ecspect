let ecspect_shared_0 = {"cardinality"="array","fields"={"data_category"={"cardinality"="scalar"},"confidentiality"={"cardinality"="scalar"},"job_status"={"cardinality"="scalar"},"status_details"={"cardinality"="array"},"classified_size"={"cardinality"="scalar"},"entity_count"={"cardinality"="scalar"},"job_uid"={"cardinality"="scalar"},"classifier_name"={"cardinality"="scalar"},"classifier_type"={"cardinality"="scalar"},"classifier_uid"={"cardinality"="scalar"},"discoveries"={"cardinality"="array","fields"={"information_type"={"cardinality"="scalar"},"value"={"cardinality"="scalar"},"count"={"cardinality"="scalar"},"occurrences"={"cardinality"="array","fields"={"cell_name"={"cardinality"="scalar"},"column_name"={"cardinality"="scalar"},"column_number"={"cardinality"="scalar"},"end_line"={"cardinality"="scalar"},"json_path"={"cardinality"="scalar"},"page_number"={"cardinality"="scalar"},"record_index"={"cardinality"="scalar"},"row_number"={"cardinality"="scalar"},"start_line"={"cardinality"="scalar"},"column_number_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"end_line_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"page_number_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"record_index_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"row_number_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"start_line_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"any_of"=[["cell_name"],["column_name"],["column_number"],["end_line"],["json_path"],["page_number"],["record_index"],["row_number"],["start_line"],["column_number_decimal"],["end_line_decimal"],["page_number_decimal"],["record_index_decimal"],["row_number_decimal"],["start_line_decimal"]],"not_together"=[["column_number","column_number_decimal"],["end_line","end_line_decimal"],["page_number","page_number_decimal"],["record_index","record_index_decimal"],["row_number","row_number_decimal"],["start_line","start_line_decimal"]]},"count_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"occurrence_ref"={"cardinality"="scalar"},"occurrence_refs"={"cardinality"="array"}},"not_together"=[["count","count_decimal"]]},"data_category_label"={"cardinality"="scalar"},"unmapped.data_category_code"={"cardinality"="scalar","allowed_values"=[0,99]},"confidentiality_label"={"cardinality"="scalar"},"unmapped.confidentiality_code"={"cardinality"="scalar","allowed_values"=[0,99]},"job_status_label"={"cardinality"="scalar"},"unmapped.job_status_code"={"cardinality"="scalar","allowed_values"=[0,99]},"entity_count_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"job_url_ref"={"cardinality"="scalar"}},"any_of"=[["data_category"],["confidentiality"],["unmapped.data_category_code"],["unmapped.confidentiality_code"]],"dependent_any_of"={"classifier_name"=[["classifier_type"]],"classifier_uid"=[["classifier_type"]]},"not_together"=[["data_category","unmapped.data_category_code"],["confidentiality","unmapped.confidentiality_code"],["job_status","unmapped.job_status_code"],["entity_count","entity_count_decimal"]],"variant"={"field"="data_category","required"=false,"untagged"={"forbidden"=["job_url"]},"cases"={"personal"={"forbidden"=["job_url"]},"governmental"={"forbidden"=["job_url"]},"financial"={"forbidden"=["job_url"]},"business"={"forbidden"=["job_url"]},"military_law_enforcement"={"forbidden"=["job_url"]},"security"={"forbidden"=["job_url"]}}}} in
let ecspect_shared_1 = {"cardinality"="scalar","fields"={"identifier"={"cardinality"="scalar"},"numeric_identifier"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"description"={"cardinality"="scalar"},"graph_type"={"cardinality"="scalar"},"directed"={"cardinality"="scalar"},"query_language"={"cardinality"="scalar"},"query_language_label"={"cardinality"="scalar"},"unmapped_query_language_code"={"cardinality"="scalar","allowed_values"=[0,99]},"nodes"={"cardinality"="array","required"=true,"fields"={"key"={"cardinality"="scalar","required"=true},"label"={"cardinality"="scalar"},"label_ref"={"cardinality"="scalar"},"description"={"cardinality"="scalar"},"node_class"={"cardinality"="scalar"},"data_json"={"cardinality"="scalar"},"native_ref"={"cardinality"="scalar"},"native_uid_ref"={"cardinality"="scalar"}},"not_together"=[["label","label_ref"]],"dependent_any_of"={"native_ref"=[["native_uid_ref"]],"native_uid_ref"=[["native_ref"]],"label_ref"=[["native_ref","native_uid_ref"]]}},"edges"={"cardinality"="array","fields"={"identifier"={"cardinality"="scalar"},"numeric_identifier"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"source_ref"={"cardinality"="scalar","required"=true},"target_ref"={"cardinality"="scalar","required"=true},"relation_label"={"cardinality"="scalar"},"directed"={"cardinality"="scalar"},"data_json"={"cardinality"="scalar"},"native_relation"={"cardinality"="scalar"},"native_relation_ref"={"cardinality"="scalar"}},"any_of"=[["identifier"],["label"]],"dependent_any_of"={"numeric_identifier"=[["identifier"]],"native_relation"=[["native_relation_ref"]],"native_relation_ref"=[["native_relation"]]}}},"any_of"=[["identifier"],["label"]],"dependent_any_of"={"numeric_identifier"=[["identifier"]]},"not_together"=[["query_language","unmapped_query_language_code"]]} in
let ecspect_shared_2 = {"cardinality"="scalar"} in
let ecspect_shared_3 = {"cardinality"="scalar","lexical"="integer_decimal"} in
let ecspect_shared_4 = ["type","sub_type","ecspect.policy","ecspect.classification","ecspect.resource","ecspect.check","ecspect.assessment","ecspect.kb_article","ecspect.patch_timespan","ecspect.account.identity_layout","ecspect.account.organization_ref","ecspect.account.cloud_account_ref","ecspect.account.cloud_project_ref","ecspect.credential.programmatic_refs","ecspect.ai_model","ecspect.classification_sources","ecspect.network_interface","ecspect.user_sources","ecspect.application","ecspect.script","ecspect.resource.resource_relationship","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_5 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_6 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_7 = ["ecspect.account","ecspect.ai_model","ecspect.assessment","ecspect.bucket","ecspect.check","ecspect.cis_control","ecspect.classification","ecspect.classification_sources","ecspect.credential","ecspect.database","ecspect.domain_contact","ecspect.encryption","ecspect.job","ecspect.kb_article","ecspect.location","ecspect.network_interface","ecspect.patch_timespan","ecspect.policy","ecspect.resource","ecspect.threat_actor","ecspect.user_sources","ecspect.whois","ecspect.application","ecspect.script","ecspect.resource.resource_relationship","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_8 = {"cardinality"="scalar","fields"={"single_ref"={"cardinality"="scalar"},"list_refs"={"cardinality"="array"}},"any_of"=[["single_ref"],["list_refs"]]} in
let ecspect_shared_9 = ["ecspect.account.cloud_account_ref","ecspect.account.cloud_project_ref","ecspect.account.identity_layout","ecspect.account.organization_ref","ecspect.assessment","ecspect.check","ecspect.classification","ecspect.kb_article","ecspect.patch_timespan","ecspect.policy","ecspect.resource","ecspect.credential.programmatic_refs","ecspect.ai_model","ecspect.classification_sources","ecspect.network_interface","ecspect.user_sources","ecspect.application","ecspect.script","ecspect.resource.resource_relationship","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_10 = {"cardinality"="scalar","fields"={"entity"={"cardinality"="scalar","fields"={"id"={"cardinality"="array"}}}}} in
let ecspect_shared_11 = {"raw.uid_numeric"=[["id"]]} in
let ecspect_shared_12 = {"cardinality"="scalar","raw_type"="long"} in
let ecspect_shared_13 = {"root"="entity.target","variant"={"cases"=["resource","databucket","database"]},"descend"=[{"field"="ecspect.classification"},{"field"="discoveries"},{"field"="occurrences"}]} in
let ecspect_shared_14 = {"owners"=[{"root"="entity.target"},{"root"="entity"}],"node_reference"="native_ref","identity_reference"="native_uid_ref","edge_kind"="native_relation","edge_reference"="native_relation_ref","label_reference"="label_ref"} in
let ecspect_shared_15 = {"kind"="target_reference","field"="parent_ref"} in
let ecspect_shared_16 = {"cases"=["resource","databucket","database"]} in
let ecspect_shared_17 = {"root"="cloud.target","descend"=[{"field"="region"}],"value_type"="string"} in
let ecspect_shared_18 = [["algorithm","unmapped_algorithm_code"],["key_length","key_length_decimal"]] in
let ecspect_shared_19 = [{"field"="sub_type"}] in
let ecspect_shared_20 = {"root"="related","variant"={"untagged"=true},"descend"=[{"field"="hosts"}],"value_type"="string"} in
let ecspect_shared_21 = {"root"="related","variant"={"untagged"=true},"descend"=[{"field"="ip"}],"value_type"="string"} in
let ecspect_shared_22 = [{"field"="ecspect.resource"},{"field"="type_label_ref"}] in
let ecspect_shared_23 = {"raw_type"="keyword","cardinality"="scalar"} in
let ecspect_shared_24 = {"root"="entity.target","variant"="resource","alternatives"=[{"root"="cloud.target","variant"="resource_details"}]} in
let ecspect_shared_25 = {"root"="cloud","alternatives"=[{"root"="cloud.origin"},{"root"="cloud.target"}]} in
let ecspect_shared_26 = {"id"={"cardinality"="scalar"},"name"={"cardinality"="scalar"}} in
let ecspect_shared_27 = {"root"="cloud.target","descend"=[{"field"="availability_zone"}],"value_type"="string"} in
let ecspect_shared_28 = {"raw_type"="long","cardinality"="scalar"} in
let ecspect_shared_29 = {"root"="related","descend"=[{"field"="hosts"}],"value_type"="string"} in
let ecspect_shared_30 = {"cardinality"="array","required"=true,"keyword_tuple"=["string"]} in
let ecspect_shared_31 = [{"field"="ecspect.resource"},{"field"="type_kind_ref"}] in
let ecspect_shared_32 = [{"field"="ecspect.resource"},{"field"="hostname_ref"}] in
let ecspect_shared_33 = [{"field"="ecspect.resource"},{"field"="address_ref"}] in
let ecspect_shared_34 = [{"field"="ecspect.resource"},{"field"="agent_refs"}] in
let ecspect_shared_35 = [{"field"="ecspect.resource"},{"field"="region_ref"}] in
let ecspect_shared_36 = [{"field"="ecspect.resource"},{"field"="cloud_ref"}] in
let ecspect_shared_37 = [{"field"="ecspect.resource"},{"field"="data_json"}] in
let ecspect_shared_38 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_39 = [{"field"="ecspect.resource"},{"field"="zone_ref"}] in
let ecspect_shared_40 = [{"field"="ecspect.resource"},{"field"="ip_ref"}] in
let ecspect_shared_41 = {"kind"="source_ancestor_reference","depth"=1,"field"="cloud_ref","target_field"="availability_zone"} in
let ecspect_shared_42 = {"cardinality"="scalar","raw_type"="keyword"} in
let ecspect_shared_43 = {"kind"="source_ancestor_reference","depth"=1,"field"="address_ref","target_field"="hosts"} in
let ecspect_shared_44 = {"kind"="source_ancestor_reference","depth"=1,"field"="cloud_ref","target_field"="region"} in
let ecspect_shared_45 = {"kind"="source_ancestor_reference","depth"=1,"field"="address_ref","target_field"="ip"} in
let ecspect_shared_46 = [{"field"="ecspect.classification"}] in
let ecspect_shared_47 = {"required"=true,"cardinality"="scalar"} in
let ecspect_shared_48 = {"root"="file","variant"={"cases"=["source_file","related_file"]}} in
let ecspect_shared_49 = {"cardinality"="array","required"=true} in
let ecspect_shared_50 = {"cardinality"="scalar","lexical"="json_number"} in
let ecspect_shared_51 = [["ecspect.resource.type_kind_ref"],["ecspect.resource.unmapped_type_code"]] in
let ecspect_shared_52 = {"root"="related","variant"={"untagged"=true}} in
let ecspect_shared_53 = [{"field"="ecspect.user_sources.resource_owner_ref"}] in
let ecspect_shared_54 = [["value"],["values"]] in
let ecspect_shared_55 = [["raw.uid_alt","ecspect.resource.source_kind"]] in
let ecspect_shared_56 = {"field"="ecspect.classification_sources"} in
let ecspect_shared_57 = {"kind"="source_ancestor","depth"=2} in
# action targets; class-local source facts and source-owned constraints.
# Shared exact logical target body; entitlement subject and counts remain local.
let c = import "../../../library/composition.ncl" in
let logical = import "../../../library/logical-group-target.ncl" in
let local_fields = {
  "entity.target" = {
    "cardinality" = "scalar_or_array",
    "fields" = {
      "ecspect.context.role" = {
        "cardinality" = "scalar",
      },
      "ecspect.account.identity_layout" = {
        "cardinality" = "scalar",
      },
      "ecspect.account.organization_ref" = {
        "cardinality" = "scalar",
      },
      "ecspect.account.cloud_account_ref" = {
        "cardinality" = "scalar",
      },
      "ecspect.account.cloud_project_ref" = {
        "cardinality" = "scalar",
      },
      "ecspect.credential.programmatic_refs" = {
        "cardinality" = "array",
      },
      "ecspect.location" = {
        "cardinality" = "scalar",
        "fields" = {
          "provider" = {
            "cardinality" = "scalar",
          },
          "is_on_premises" = {
            "cardinality" = "scalar",
          },
          "isp_name" = {
            "cardinality" = "scalar",
          },
          "geodetic_altitude" = {
            "cardinality" = "scalar",
          },
          "pressure_altitude" = {
            "cardinality" = "scalar",
          },
          "geodetic_vertical_accuracy" = {
            "cardinality" = "scalar",
          },
          "horizontal_accuracy" = {
            "cardinality" = "scalar",
          },
          "partial_coordinates" = {
            "cardinality" = "scalar",
            "fields" = {
              "latitude" = ecspect_shared_50,
              "longitude" = ecspect_shared_50,
            },
            "one_of" = [
              ["latitude"],
              ["longitude"],
            ],
          },
        },
      },
      "ecspect.resource" = {
        "fields" = {
          "created_time_dt_text" = ecspect_shared_38,
          "modified_time_dt_text" = ecspect_shared_38,
          "created_at" = {
            "cardinality" = "scalar",
          },
          "created_time_dt" = {
            "cardinality" = "scalar",
          },
          "modified_at" = {
            "cardinality" = "scalar",
          },
          "modified_time_dt" = {
            "cardinality" = "scalar",
          },
          "version" = {
            "cardinality" = "scalar",
          },
          "namespace" = {
            "cardinality" = "scalar",
          },
          "labels" = {
            "cardinality" = "array",
          },
          "criticality" = {
            "cardinality" = "scalar",
          },
          "criticality_label" = {
            "cardinality" = "scalar",
          },
          "is_backed_up" = {
            "cardinality" = "scalar",
          },
          "event_role" = {
            "cardinality" = "scalar",
          },
          "event_role_label" = {
            "cardinality" = "scalar",
          },
          "tags" = {
            "cardinality" = "array",
            "fields" = {
              "key" = ecspect_shared_6,
              "value" = {
                "cardinality" = "scalar",
              },
              "values" = {
                "cardinality" = "array",
              },
            },
            "any_of" = ecspect_shared_54,
          },
          "unmapped.criticality_code" = ecspect_shared_5,
          "unmapped.event_role_code" = ecspect_shared_5,
          "type_kind_ref" = {
            "cardinality" = "scalar",
          },
          "type_label_ref" = {
            "cardinality" = "scalar",
          },
          "unmapped_type_code" = ecspect_shared_5,
          "data_json" = {
            "cardinality" = "scalar",
          },
          "cloud_partition" = {
            "cardinality" = "scalar",
          },
          "cloud_ref" = {
            "cardinality" = "scalar",
          },
          "provider_ref" = {
            "cardinality" = "scalar",
          },
          "region_ref" = {
            "cardinality" = "scalar",
          },
          "zone_ref" = {
            "cardinality" = "scalar",
          },
          "device_ref" = {
            "cardinality" = "scalar",
          },
          "address_ref" = {
            "cardinality" = "scalar",
          },
          "hostname_ref" = {
            "cardinality" = "scalar",
          },
          "ip_ref" = {
            "cardinality" = "scalar",
          },
          "file_ref" = {
            "cardinality" = "scalar",
          },
          "description" = {
            "cardinality" = "scalar",
          },
          "size" = {
            "cardinality" = "scalar",
          },
          "resource_relationship" = ecspect_shared_1,
          "agent_refs" = {
            "cardinality" = "array",
          },
        },
        "not_together" = [
          ["criticality", "unmapped.criticality_code"],
          ["event_role", "unmapped.event_role_code"],
          ["type_kind_ref", "unmapped_type_code"],
          ["created_time_dt", "created_time_dt_text"],
          ["modified_time_dt", "modified_time_dt_text"],
        ],
        "dependent_values" = [
          {
            "field" = "unmapped_type_code",
            "equals" = 99,
            "any_of" = [
              ["type_label_ref"],
            ],
          },
        ],
        "dependent_any_of" = {
          "provider_ref" = [
            ["cloud_ref"],
          ],
          "region_ref" = [
            ["cloud_ref"],
          ],
          "zone_ref" = [
            ["cloud_ref"],
          ],
          "hostname_ref" = [
            ["address_ref"],
          ],
          "ip_ref" = [
            ["address_ref"],
          ],
        },
      },
      "ecspect.script" = {
        "cardinality" = "scalar",
        "fields" = {
          "context" = ecspect_shared_6,
          "parent_ref" = ecspect_shared_6,
          "content" = ecspect_shared_6,
          "content_is_truncated" = {
            "cardinality" = "scalar",
          },
          "content_untruncated_size" = {
            "cardinality" = "scalar",
            "minimum" = 0,
          },
          "content_untruncated_size_decimal" = ecspect_shared_3,
          "parent_execution_id" = {
            "cardinality" = "scalar",
          },
          "type_ref" = {
            "cardinality" = "scalar",
          },
          "unmapped_type_code" = ecspect_shared_5,
          "type_label" = {
            "cardinality" = "scalar",
          },
          "file_ref" = {
            "cardinality" = "scalar",
          },
          "fingerprint" = {
            "cardinality" = "array",
            "fields" = {
              "value_ref" = ecspect_shared_6,
              "algorithm" = {
                "cardinality" = "scalar",
              },
              "algorithm_label" = {
                "cardinality" = "scalar",
              },
              "unmapped_algorithm_code" = ecspect_shared_5,
              "encoding" = {
                "cardinality" = "scalar",
              },
              "encoding_label" = {
                "cardinality" = "scalar",
              },
              "unmapped_encoding_code" = ecspect_shared_5,
              "serialization" = {
                "cardinality" = "scalar",
              },
              "serialization_label" = {
                "cardinality" = "scalar",
              },
              "unmapped_serialization_code" = ecspect_shared_5,
            },
            "not_together" = [
              ["algorithm", "unmapped_algorithm_code"],
              ["encoding", "unmapped_encoding_code"],
              ["serialization", "unmapped_serialization_code"],
            ],
            "one_of" = [
              ["algorithm"],
              ["unmapped_algorithm_code"],
            ],
            "dependent_values" = [
              {
                "field" = "unmapped_algorithm_code",
                "equals" = 99,
                "any_of" = [
                  ["algorithm_label"],
                ],
              },
              {
                "field" = "unmapped_encoding_code",
                "equals" = 99,
                "any_of" = [
                  ["encoding_label"],
                ],
              },
              {
                "field" = "unmapped_serialization_code",
                "equals" = 99,
                "any_of" = [
                  ["serialization_label"],
                ],
              },
            ],
          },
        },
        "not_together" = [
          ["content_untruncated_size", "content_untruncated_size_decimal"],
        ],
        "one_of" = [
          ["type_ref"],
          ["unmapped_type_code"],
        ],
        "dependent_values" = [
          {
            "field" = "unmapped_type_code",
            "equals" = 99,
            "any_of" = [
              ["type_label"],
            ],
          },
        ],
        "variant" = {
          "field" = "context",
          "required" = true,
          "cases" = {
            "osint" = {},
            "matched_osint" = {},
          },
        },
      },
      "id" = {
        "cardinality" = "native",
      },
      "name" = {
        "cardinality" = "native",
      },
      "relationships.owns.entity.id" = {
        "cardinality" = "array",
      },
      "relationships.administers.entity.id" = {
        "cardinality" = "array",
      },
      "relationships.depends_on.entity.id" = {
        "cardinality" = "array",
      },
      "relationships.supervises.entity.id" = {
        "cardinality" = "array",
      },
    },
    "variant" = {
      "field" = "ecspect.context.role",
      "required" = false,
      "untagged" = {
        "fields" = {
          "id" = {
            "cardinality" = "scalar",
          },
          "name" = {
            "cardinality" = "scalar",
          },
          "type" = {},
          "sub_type" = {
            "cardinality" = "scalar",
          },
          "attributes.permissions" = {
            "cardinality" = "array",
          },
          "raw.uid_alt" = ecspect_shared_42,
          "raw.uid_numeric" = ecspect_shared_12,
        },
        "any_of" = [
          ["id"],
          ["name"],
        ],
        "forbidden" = [
          "ecspect.policy",
          "ecspect.ai_model",
          "ecspect.network_interface.source",
          "ecspect.network_interface.open_ports",
          "ecspect.network_interface.subnet_prefix_decimal",
          "ecspect.resource",
          "ecspect.application",
          "ecspect.script",
          "ecspect.resource.resource_relationship",
          "ecspect.network_interface.hostname",
          "ecspect.network_interface.ip",
        ],
        "dependent_any_of" = ecspect_shared_11,
      },
      "cases" = {
        "sensor" = {
          "fields" = {
            "id" = {
              "cardinality" = "native",
              "min_items" = 1,
              "max_items" = 1,
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "raw.uid_numeric" = ecspect_shared_12,
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "dependent_any_of" = ecspect_shared_11,
          "forbidden" = [
            "ecspect.resource",
            "ecspect.network_interface",
            "ecspect.policy.data_json",
            "ecspect.ai_model",
            "ecspect.user_sources",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "classification_policy" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "sub_type" = {
              "cardinality" = "scalar",
            },
            "raw" = {
              "cardinality" = "scalar",
            },
            "ecspect.policy" = {
              "cardinality" = "scalar",
              "fields" = {
                "description" = {
                  "cardinality" = "scalar",
                },
                "version" = {
                  "cardinality" = "scalar",
                },
                "is_applied" = {
                  "cardinality" = "scalar",
                },
              },
            },
            "ecspect.policy.data_json" = {
              "cardinality" = "scalar",
            },
            "raw.uid_numeric" = ecspect_shared_12,
          },
          "any_of" = [
            ["id"],
            ["name"],
            ["sub_type"],
          ],
          "forbidden" = [
            "ecspect.classification",
            "ecspect.resource",
            "ecspect.check",
            "ecspect.assessment",
            "ecspect.kb_article",
            "ecspect.patch_timespan",
            "ecspect.account.identity_layout",
            "ecspect.account.organization_ref",
            "ecspect.account.cloud_account_ref",
            "ecspect.account.cloud_project_ref",
            "ecspect.credential.programmatic_refs",
            "ecspect.ai_model",
            "ecspect.classification_sources",
            "ecspect.network_interface",
            "ecspect.user_sources",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
          "dependent_any_of" = ecspect_shared_11,
        },
        "file_entity" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "raw.uid_numeric" = ecspect_shared_12,
            "raw.xattributes" = {
              "cardinality" = "scalar",
              "raw_type" = "object",
            },
          },
          "any_of" = [
            ["id"],
            ["raw.xattributes"],
          ],
          "dependent_any_of" = ecspect_shared_11,
          "forbidden" = ecspect_shared_4,
        },
        "signature_developer" = {
          "fields" = {
            "id" = ecspect_shared_6,
          },
          "forbidden" = ecspect_shared_4,
        },
        "certificate_identity" = {
          "fields" = {
            "id" = ecspect_shared_6,
          },
          "forbidden" = ecspect_shared_4,
        },
        "group_permissions" = {
          "fields" = {
            "attributes.permissions" = ecspect_shared_49,
          },
          "forbidden" = [
            "id",
            "name",
            "type",
            "sub_type",
            "raw",
            "ecspect.policy",
            "ecspect.classification",
            "ecspect.resource",
            "ecspect.check",
            "ecspect.assessment",
            "ecspect.kb_article",
            "ecspect.patch_timespan",
            "ecspect.account.identity_layout",
            "ecspect.account.organization_ref",
            "ecspect.account.cloud_account_ref",
            "ecspect.account.cloud_project_ref",
            "ecspect.credential.programmatic_refs",
            "ecspect.ai_model",
            "ecspect.classification_sources",
            "ecspect.network_interface",
            "ecspect.user_sources",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "credential" = {
          "fields" = {
            "id" = ecspect_shared_6,
            "sub_type" = {
              "cardinality" = "scalar",
            },
            "lifecycle.last_activity" = {
              "date_pair" = true,
            },
          },
          "forbidden" = ecspect_shared_9,
        },
        "ai_model" = {
          "fields" = {
            "name" = ecspect_shared_6,
            "id" = {
              "cardinality" = "array",
            },
            "ecspect.ai_model.identity_layout" = {
              "cardinality" = "scalar",
            },
            "ecspect.ai_model.version" = {
              "cardinality" = "scalar",
            },
            "ecspect.ai_model.gen_ai_provider_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.ai_model.organization_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.ai_model.service_provider_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.ai_model.provider_evidence_ref" = {
              "cardinality" = "scalar",
            },
            "raw.uid_numeric" = ecspect_shared_12,
          },
          "one_of" = [
            ["ecspect.ai_model.gen_ai_provider_ref"],
            ["ecspect.ai_model.organization_ref"],
            ["ecspect.ai_model.service_provider_ref"],
            ["ecspect.ai_model.provider_evidence_ref"],
          ],
          "variant" = {
            "field" = "ecspect.ai_model.identity_layout",
            "required" = false,
            "untagged" = {
              "forbidden" = ["id"],
            },
            "cases" = {
              "uid" = {
                "fields" = {
                  "id" = ecspect_shared_30,
                  "raw.uid_numeric" = ecspect_shared_12,
                },
                "not_together" = [
                  ["id", "raw.uid_numeric"],
                ],
              },
              "uid_numeric" = {
                "fields" = {
                  "id" = ecspect_shared_30,
                  "raw.uid_numeric" = {
                    "cardinality" = "scalar",
                    "raw_type" = "long",
                    "required" = true,
                  },
                },
              },
            },
          },
          "forbidden" = [
            "ecspect.policy.data_json",
            "ecspect.network_interface",
            "ecspect.user_sources",
            "ecspect.resource",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
          "dependent_any_of" = ecspect_shared_11,
        },
        "session" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "type" = {
              "cardinality" = "array",
              "required" = true,
              "min_items" = 1,
              "allowed_values" = ["session"],
            },
            "reference" = {
              "cardinality" = "scalar",
            },
            "relationships.owns" = ecspect_shared_10,
            "relationships.administers" = ecspect_shared_10,
            "relationships.depends_on" = ecspect_shared_10,
          },
          "forbidden" = ecspect_shared_9,
        },
        "ai_agent" = {
          "fields" = ecspect_shared_26,
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "forbidden" = [
            "ecspect.ai_model",
            "ecspect.policy",
            "ecspect.network_interface",
            "ecspect.user_sources",
            "ecspect.resource",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "network_interface" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {},
            "sub_type" = {},
            "raw.uid_numeric" = ecspect_shared_12,
            "ecspect.network_interface.mac" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.namespace" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.subnet_prefix" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.subnet_prefix_decimal" = ecspect_shared_3,
            "ecspect.network_interface.source" = ecspect_shared_6,
            "ecspect.network_interface.open_ports" = {
              "cardinality" = "array",
              "fields" = {
                "port" = {
                  "cardinality" = "scalar",
                  "required" = true,
                  "minimum" = 0,
                  "maximum" = 65535,
                },
                "protocol_name" = {
                  "cardinality" = "scalar",
                },
                "protocol_num" = {
                  "cardinality" = "scalar",
                },
                "protocol_num_decimal" = ecspect_shared_3,
              },
              "not_together" = [
                ["protocol_num", "protocol_num_decimal"],
              ],
            },
            "ecspect.network_interface.source.uid_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.source.name_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.source.type_kind_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.source.type_label_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.source.type_unmapped_code" = ecspect_shared_5,
            "ecspect.network_interface.source.hostname_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.network_interface.source.ip_ref" = {
              "cardinality" = "scalar",
            },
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
            ["ecspect.network_interface.subnet_prefix", "ecspect.network_interface.subnet_prefix_decimal"],
            [
              "ecspect.network_interface.source.type_kind_ref",
              "ecspect.network_interface.source.type_unmapped_code",
            ],
          ],
          "forbidden" = [
            "ecspect.policy",
            "ecspect.ai_model",
            "ecspect.user_sources",
            "ecspect.resource",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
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
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = ecspect_shared_6,
            "raw.uid_numeric" = ecspect_shared_12,
          },
          "dependent_any_of" = ecspect_shared_11,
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
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "resource" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "ecspect.classification" = ecspect_shared_0,
            "sub_type" = {
              "min_items" = 1,
            },
            "ecspect.classification_sources" = ecspect_shared_8,
            "raw.uid_numeric" = ecspect_shared_28,
            "ecspect.resource.source_kind" = {
              "cardinality" = "scalar",
              "allowed_values" = ["resource_details"],
            },
            "raw.uid_alt" = ecspect_shared_23,
            "ecspect.bucket.is_public" = {
              "cardinality" = "scalar",
            },
            "ecspect.bucket.is_encrypted" = {
              "cardinality" = "scalar",
            },
            "ecspect.database.embedding_model" = {
              "cardinality" = "scalar",
            },
            "ecspect.encryption" = {
              "cardinality" = "scalar",
              "fields" = {
                "algorithm" = {
                  "cardinality" = "scalar",
                },
                "algorithm_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_algorithm_code" = ecspect_shared_5,
                "key_length" = {
                  "cardinality" = "scalar",
                },
                "key_uid" = {
                  "cardinality" = "scalar",
                },
                "encryption_type" = {
                  "cardinality" = "scalar",
                },
                "key_length_decimal" = ecspect_shared_3,
              },
              "not_together" = ecspect_shared_18,
            },
            "ecspect.user_sources.resource_owner_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.user_sources.resource_user_ref" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "forbidden" = [
            "ecspect.policy.description",
            "ecspect.policy.version",
            "ecspect.policy.is_applied",
            "ecspect.check.description",
            "ecspect.check.severity",
            "ecspect.check.severity_label",
            "ecspect.check.standards",
            "ecspect.check.status",
            "ecspect.check.version",
            "ecspect.assessment.meets_criteria",
            "ecspect.assessment.description",
            "ecspect.assessment.category",
            "ecspect.check.status_label",
            "ecspect.check.unmapped.status_code",
            "ecspect.check.unmapped.severity_code",
            "ecspect.job",
            "ecspect.policy.data_json",
            "ecspect.ai_model",
            "ecspect.network_interface",
            "ecspect.bucket.is_public",
            "ecspect.bucket.is_encrypted",
            "ecspect.encryption",
            "ecspect.resource.file_ref",
            "ecspect.database.embedding_model",
            "ecspect.resource.type_kind_ref",
            "ecspect.resource.unmapped_type_code",
            "ecspect.resource.description",
            "ecspect.resource.size",
            "ecspect.application",
            "ecspect.script",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
          "dependent_any_of" = ecspect_shared_11,
        },
        "databucket" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "ecspect.classification" = ecspect_shared_0,
            "sub_type" = {
              "min_items" = 1,
            },
            "ecspect.classification_sources" = ecspect_shared_8,
            "raw.uid_numeric" = ecspect_shared_28,
            "ecspect.resource.source_kind" = {
              "cardinality" = "scalar",
              "allowed_values" = ["databucket"],
              "required" = true,
            },
            "raw.uid_alt" = ecspect_shared_23,
            "ecspect.bucket.is_public" = {
              "cardinality" = "scalar",
            },
            "ecspect.bucket.is_encrypted" = {
              "cardinality" = "scalar",
            },
            "ecspect.database.embedding_model" = {
              "cardinality" = "scalar",
            },
            "ecspect.encryption" = {
              "cardinality" = "scalar",
              "fields" = {
                "algorithm" = {
                  "cardinality" = "scalar",
                },
                "algorithm_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_algorithm_code" = ecspect_shared_5,
                "key_length" = {
                  "cardinality" = "scalar",
                },
                "key_uid" = {
                  "cardinality" = "scalar",
                },
                "encryption_type" = {
                  "cardinality" = "scalar",
                },
                "key_length_decimal" = ecspect_shared_3,
              },
              "not_together" = ecspect_shared_18,
            },
            "ecspect.resource.type_kind_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.resource.unmapped_type_code" = ecspect_shared_5,
            "ecspect.user_sources.resource_owner_ref" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "forbidden" = [
            "ecspect.policy.description",
            "ecspect.policy.version",
            "ecspect.policy.is_applied",
            "ecspect.check.description",
            "ecspect.check.severity",
            "ecspect.check.severity_label",
            "ecspect.check.standards",
            "ecspect.check.status",
            "ecspect.check.version",
            "ecspect.assessment.meets_criteria",
            "ecspect.assessment.description",
            "ecspect.assessment.category",
            "ecspect.check.status_label",
            "ecspect.check.unmapped.status_code",
            "ecspect.check.unmapped.severity_code",
            "ecspect.job",
            "ecspect.policy.data_json",
            "ecspect.ai_model",
            "ecspect.network_interface",
            "ecspect.database.embedding_model",
            "ecspect.user_sources.resource_user_ref",
            "ecspect.resource.criticality",
            "ecspect.resource.unmapped.criticality_code",
            "ecspect.resource.device_ref",
            "ecspect.resource.provider_ref",
            "ecspect.resource.event_role",
            "ecspect.resource.event_role_label",
            "ecspect.resource.unmapped.event_role_code",
            "ecspect.application",
            "ecspect.script",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
          "dependent_any_of" = ecspect_shared_11,
          "one_of" = ecspect_shared_51,
        },
        "database" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "ecspect.classification" = ecspect_shared_0,
            "sub_type" = {
              "min_items" = 1,
            },
            "ecspect.classification_sources" = ecspect_shared_8,
            "raw.uid_numeric" = ecspect_shared_28,
            "ecspect.resource.source_kind" = {
              "cardinality" = "scalar",
              "allowed_values" = ["database"],
              "required" = true,
            },
            "ecspect.bucket.is_public" = {
              "cardinality" = "scalar",
            },
            "ecspect.bucket.is_encrypted" = {
              "cardinality" = "scalar",
            },
            "ecspect.database.embedding_model" = {
              "cardinality" = "scalar",
            },
            "ecspect.encryption" = {
              "cardinality" = "scalar",
              "fields" = {
                "algorithm" = {
                  "cardinality" = "scalar",
                },
                "algorithm_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_algorithm_code" = ecspect_shared_5,
                "key_length" = {
                  "cardinality" = "scalar",
                },
                "key_uid" = {
                  "cardinality" = "scalar",
                },
                "encryption_type" = {
                  "cardinality" = "scalar",
                },
                "key_length_decimal" = ecspect_shared_3,
              },
              "not_together" = ecspect_shared_18,
            },
            "raw.uid_alt" = ecspect_shared_23,
            "ecspect.resource.type_kind_ref" = {
              "cardinality" = "scalar",
            },
            "ecspect.resource.unmapped_type_code" = ecspect_shared_5,
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "forbidden" = [
            "ecspect.policy.description",
            "ecspect.policy.version",
            "ecspect.policy.is_applied",
            "ecspect.check.description",
            "ecspect.check.severity",
            "ecspect.check.severity_label",
            "ecspect.check.standards",
            "ecspect.check.status",
            "ecspect.check.version",
            "ecspect.assessment.meets_criteria",
            "ecspect.assessment.description",
            "ecspect.assessment.category",
            "ecspect.check.status_label",
            "ecspect.check.unmapped.status_code",
            "ecspect.check.unmapped.severity_code",
            "ecspect.job",
            "ecspect.policy.data_json",
            "ecspect.ai_model",
            "ecspect.network_interface",
            "ecspect.bucket.is_public",
            "ecspect.bucket.is_encrypted",
            "ecspect.encryption",
            "ecspect.resource.file_ref",
            "ecspect.resource.cloud_ref",
            "ecspect.resource.provider_ref",
            "ecspect.resource.region_ref",
            "ecspect.resource.zone_ref",
            "ecspect.resource.data_json",
            "ecspect.resource.cloud_partition",
            "ecspect.resource.device_ref",
            "ecspect.resource.address_ref",
            "ecspect.resource.hostname_ref",
            "ecspect.resource.ip_ref",
            "ecspect.resource.version",
            "ecspect.resource.namespace",
            "ecspect.resource.labels",
            "ecspect.resource.tags",
            "ecspect.resource.is_backed_up",
            "ecspect.resource.criticality",
            "ecspect.resource.criticality_label",
            "ecspect.resource.unmapped.criticality_code",
            "ecspect.resource.event_role",
            "ecspect.resource.event_role_label",
            "ecspect.resource.unmapped.event_role_code",
            "ecspect.user_sources.resource_owner_ref",
            "ecspect.user_sources.resource_user_ref",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.resource.agent_refs",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
          "dependent_any_of" = ecspect_shared_11,
          "not_together" = ecspect_shared_55,
          "one_of" = ecspect_shared_51,
        },
        "data_table" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "ecspect.classification" = ecspect_shared_0,
            "sub_type" = {
              "min_items" = 1,
            },
            "ecspect.classification_sources" = ecspect_shared_8,
            "raw.uid_numeric" = ecspect_shared_28,
            "ecspect.resource.source_kind" = {
              "cardinality" = "scalar",
              "allowed_values" = ["table"],
              "required" = true,
            },
            "ecspect.bucket.is_public" = {
              "cardinality" = "scalar",
            },
            "ecspect.bucket.is_encrypted" = {
              "cardinality" = "scalar",
            },
            "ecspect.database.embedding_model" = {
              "cardinality" = "scalar",
            },
            "ecspect.encryption" = {
              "cardinality" = "scalar",
              "fields" = {
                "algorithm" = {
                  "cardinality" = "scalar",
                },
                "algorithm_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_algorithm_code" = ecspect_shared_5,
                "key_length" = {
                  "cardinality" = "scalar",
                },
                "key_uid" = {
                  "cardinality" = "scalar",
                },
                "encryption_type" = {
                  "cardinality" = "scalar",
                },
                "key_length_decimal" = ecspect_shared_3,
              },
              "not_together" = ecspect_shared_18,
            },
            "raw.uid_alt" = ecspect_shared_23,
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "forbidden" = [
            "ecspect.policy.description",
            "ecspect.policy.version",
            "ecspect.policy.is_applied",
            "ecspect.check.description",
            "ecspect.check.severity",
            "ecspect.check.severity_label",
            "ecspect.check.standards",
            "ecspect.check.status",
            "ecspect.check.version",
            "ecspect.assessment.meets_criteria",
            "ecspect.assessment.description",
            "ecspect.assessment.category",
            "ecspect.check.status_label",
            "ecspect.check.unmapped.status_code",
            "ecspect.check.unmapped.severity_code",
            "ecspect.job",
            "ecspect.policy.data_json",
            "ecspect.ai_model",
            "ecspect.network_interface",
            "ecspect.bucket.is_public",
            "ecspect.bucket.is_encrypted",
            "ecspect.encryption",
            "ecspect.resource.file_ref",
            "ecspect.database.embedding_model",
            "ecspect.resource.type_kind_ref",
            "ecspect.resource.unmapped_type_code",
            "ecspect.resource.type_label_ref",
            "ecspect.classification",
            "ecspect.classification_sources",
            "ecspect.resource.cloud_ref",
            "ecspect.resource.provider_ref",
            "ecspect.resource.region_ref",
            "ecspect.resource.zone_ref",
            "ecspect.resource.data_json",
            "ecspect.resource.cloud_partition",
            "ecspect.resource.device_ref",
            "ecspect.resource.address_ref",
            "ecspect.resource.hostname_ref",
            "ecspect.resource.ip_ref",
            "ecspect.resource.version",
            "ecspect.resource.namespace",
            "ecspect.resource.labels",
            "ecspect.resource.tags",
            "ecspect.resource.is_backed_up",
            "ecspect.resource.criticality",
            "ecspect.resource.criticality_label",
            "ecspect.resource.unmapped.criticality_code",
            "ecspect.resource.event_role",
            "ecspect.resource.event_role_label",
            "ecspect.resource.unmapped.event_role_code",
            "ecspect.user_sources.resource_owner_ref",
            "ecspect.user_sources.resource_user_ref",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.resource.agent_refs",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
          "dependent_any_of" = ecspect_shared_11,
          "not_together" = ecspect_shared_55,
        },
        "iam_role" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "raw.uid_alt" = ecspect_shared_42,
            "raw.uid_numeric" = ecspect_shared_12,
            "attributes.permissions" = {
              "cardinality" = "array",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "dependent_any_of" = ecspect_shared_11,
          "forbidden" = [
            "ecspect.policy",
            "ecspect.ai_model",
            "ecspect.network_interface",
            "ecspect.user_sources",
            "ecspect.account.cloud_account_ref",
            "ecspect.account.cloud_project_ref",
            "ecspect.account.identity_layout",
            "ecspect.account.organization_ref",
            "ecspect.credential.programmatic_refs",
            "ecspect.location",
            "ecspect.resource",
            "ecspect.account",
            "ecspect.assessment",
            "ecspect.bucket",
            "ecspect.check",
            "ecspect.cis_control",
            "ecspect.classification",
            "ecspect.classification_sources",
            "ecspect.credential",
            "ecspect.database",
            "ecspect.domain_contact",
            "ecspect.encryption",
            "ecspect.job",
            "ecspect.kb_article",
            "ecspect.patch_timespan",
            "ecspect.threat_actor",
            "ecspect.whois",
            "ecspect.application",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "scim_resource" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "reference" = {
              "cardinality" = "scalar",
            },
            "raw.uid_alt" = ecspect_shared_23,
          },
          "forbidden" = ecspect_shared_7,
        },
        "sso_resource" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "attributes.permissions" = {
              "cardinality" = "array",
            },
          },
          "forbidden" = ecspect_shared_7,
        },
        "security_control_scan" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "raw.uid_numeric" = ecspect_shared_12,
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "dependent_any_of" = ecspect_shared_11,
          "forbidden" = [
            "ecspect.policy",
            "ecspect.location",
            "ecspect.resource",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "application" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
            "type" = {},
            "sub_type" = {
              "cardinality" = "scalar",
            },
            "raw.uid_alt" = ecspect_shared_42,
            "raw.data" = {
              "cardinality" = "scalar",
              "raw_type" = "json",
            },
            "ecspect.application" = {
              "cardinality" = "scalar",
              "fields" = {
                "criticality" = {
                  "cardinality" = "scalar",
                },
                "risk_level" = {
                  "cardinality" = "scalar",
                },
                "risk_label" = {
                  "cardinality" = "scalar",
                },
                "unmapped_risk_code" = {
                  "cardinality" = "scalar",
                  "allowed_values" = [99],
                },
                "risk_score" = {
                  "cardinality" = "scalar",
                },
                "risk_score_decimal" = ecspect_shared_3,
                "url_ref" = {
                  "cardinality" = "scalar",
                },
                "group_ref" = {
                  "cardinality" = "scalar",
                },
                "region_ref" = {
                  "cardinality" = "scalar",
                },
                "product_ref" = {
                  "cardinality" = "scalar",
                },
                "sbom" = {
                  "cardinality" = "scalar",
                  "fields" = {
                    "uid_ref" = ecspect_shared_2,
                    "format_ref" = ecspect_shared_2,
                    "unmapped_format_code" = ecspect_shared_5,
                    "format_label" = ecspect_shared_2,
                    "created_millis" = ecspect_shared_2,
                    "created_datetime" = ecspect_shared_38,
                    "spec_version" = ecspect_shared_2,
                    "package_ref" = ecspect_shared_6,
                    "component_refs" = ecspect_shared_49,
                    "product_ref" = ecspect_shared_2,
                    "product_context_ref" = ecspect_shared_2,
                  },
                  "not_together" = [
                    ["format_ref", "unmapped_format_code"],
                    ["product_ref", "product_context_ref"],
                  ],
                },
                "resource_relationship" = ecspect_shared_1,
                "hostname_ref" = {
                  "cardinality" = "scalar",
                },
                "product_definition_ref" = {
                  "cardinality" = "scalar",
                },
              },
              "not_together" = [
                ["risk_level", "unmapped_risk_code"],
                ["risk_score", "risk_score_decimal"],
                ["product_ref", "product_definition_ref"],
              ],
            },
            "ecspect.resource" = {
              "cardinality" = "scalar",
              "fields" = {
                "description" = {
                  "cardinality" = "scalar",
                },
                "version" = {
                  "cardinality" = "scalar",
                },
                "labels" = {
                  "cardinality" = "array",
                },
                "tags" = {
                  "cardinality" = "array",
                  "fields" = {
                    "key" = ecspect_shared_6,
                    "value" = ecspect_shared_2,
                    "values" = {
                      "cardinality" = "array",
                    },
                  },
                  "any_of" = ecspect_shared_54,
                },
              },
            },
            "ecspect.user_sources.application_owner_ref" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "forbidden" = [
            "ecspect.policy.description",
            "ecspect.policy.version",
            "ecspect.policy.is_applied",
            "ecspect.check.description",
            "ecspect.check.severity",
            "ecspect.check.severity_label",
            "ecspect.check.standards",
            "ecspect.check.status",
            "ecspect.check.version",
            "ecspect.assessment.meets_criteria",
            "ecspect.assessment.description",
            "ecspect.assessment.category",
            "attributes.permissions",
            "ecspect.script",
            "ecspect.resource.resource_relationship",
            "ecspect.resource.agent_refs",
            "ecspect.application.hostname",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "script" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = {
              "cardinality" = "scalar",
            },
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
            "ecspect.account.identity_layout",
            "ecspect.account.organization_ref",
            "ecspect.account.cloud_account_ref",
            "ecspect.account.cloud_project_ref",
            "ecspect.credential.programmatic_refs",
            "ecspect.location",
            "ecspect.resource",
            "ecspect.resource.resource_relationship",
            "ecspect.network_interface.hostname",
            "ecspect.network_interface.hostname_ref",
            "ecspect.network_interface.ip",
            "ecspect.network_interface.ip_ref",
          ],
        },
        "observable_advisory" = {
          "fields" = {
            "id" = ecspect_shared_6,
          },
        },
        "observable_endpoint" = {
          "fields" = {
            "id" = ecspect_shared_6,
          },
        },
        "token" = {
          "fields" = ecspect_shared_26,
          "any_of" = [
            ["id"],
            ["name"],
          ],
          "forbidden" = [
            "ecspect.account.cloud_account_ref",
            "ecspect.account.cloud_project_ref",
            "ecspect.account.identity_layout",
            "ecspect.account.organization_ref",
            "ecspect.credential.programmatic_refs",
            "ecspect.location",
            "ecspect.resource",
            "ecspect.script",
          ],
        },
      },
    },
    "presence" = {
      "untagged" = true,
      "max_occurrences" = 1,
    },
    "variant_counts" = {
      "group_permissions" = {
        "max" = 1,
      },
      "logical_group_snapshot" = {
        "max" = 1,
      },
    },
    "value_variants" = [
      {
        "field" = "ecspect.account.identity_layout",
        "required" = false,
        "untagged" = {
          "forbidden" = [
            "ecspect.account.organization_ref",
            "ecspect.account.cloud_account_ref",
            "ecspect.account.cloud_project_ref",
          ],
        },
        "cases" = {
          "associated_organization" = {
            "fields" = {
              "ecspect.account.organization_ref" = ecspect_shared_6,
            },
            "forbidden" = ["ecspect.account.cloud_account_ref", "ecspect.account.cloud_project_ref"],
          },
          "associated_cloud_account" = {
            "fields" = {
              "ecspect.account.cloud_account_ref" = ecspect_shared_6,
            },
            "forbidden" = ["ecspect.account.organization_ref", "ecspect.account.cloud_project_ref"],
          },
          "associated_cloud_project" = {
            "fields" = {
              "ecspect.account.cloud_project_ref" = ecspect_shared_6,
            },
            "forbidden" = ["ecspect.account.organization_ref", "ecspect.account.cloud_account_ref"],
          },
        },
      },
    ],
    "dependent_any_of" = {
      "ecspect.script" = [
        ["ecspect.context.role"],
      ],
    },
    "dependent_values" = [
      {
        "field" = "ecspect.context.role",
        "equals" = "script",
        "any_of" = [
          ["ecspect.script"],
        ],
      },
    ],
  },
  "ecspect.target.resource_context" = {
    "cardinality" = "scalar",
    "fields" = {
      "resource_ref" = {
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
      "table_ref" = {
        "cardinality" = "scalar",
      },
    },
  },
  "ecspect.target.resource_classification_policy_link" = {
    "cardinality" = "array",
    "fields" = {
      "classification_ref" = ecspect_shared_47,
      "policy_ref" = ecspect_shared_47,
    },
  },
  "ecspect.target.resource_discovery_rule_link" = {
    "cardinality" = "array",
    "fields" = {
      "discovery_ref" = ecspect_shared_47,
      "rule_ref" = ecspect_shared_47,
    },
  },
} in
let owned_fields = local_fields & {"entity.target" = {variant = {cases = logical.cases (c.fields {
  local = local_fields."entity.target".variant.cases,
  observed = {"logical_group_snapshot" = logical.target_case},
})}}} in
{
  "record_links" = {
    "ecspect.target.resource_classification_policy_link" = {
      "classification_ref" = {
        "root" = "entity.target",
        "unique" = true,
        "variant" = ecspect_shared_16,
        "descend" = ecspect_shared_46,
      },
      "policy_ref" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "alternatives" = [
          {
            "root" = "rule",
            "variant" = "generating_policy",
          },
        ],
      },
    },
    "ecspect.target.resource_discovery_rule_link" = {
      "discovery_ref" = {
        "root" = "entity.target",
        "unique" = true,
        "variant" = ecspect_shared_16,
        "descend" = [
          {
            "field" = "ecspect.classification",
          },
          {
            "field" = "discoveries",
          },
        ],
      },
      "rule_ref" = {
        "root" = "rule",
        "variant" = {
          "cases" = ["generating_rule"],
          "untagged" = true,
        },
      },
    },
  },
  "record_json_text" = {
    "policy_data" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "classification_policy",
        "descend" = [
          {
            "field" = "ecspect.policy.data_json",
          },
        ],
      },
    },
    "resource_source_entity_resource_data" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_37,
      },
    },
    "resource_source_entity_databucket_data" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_37,
      },
    },
    "application_graph_nodes_data" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "resource_relationship",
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
    "application_graph_edges_data" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "resource_relationship",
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
    "entity_resource_graph_nodes_data" = {
      "source" = {
        "root" = "entity.target",
        "variant" = {
          "cases" = ["resource", "databucket"],
        },
        "descend" = [
          {
            "field" = "ecspect.resource",
          },
          {
            "field" = "resource_relationship",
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
    "entity_resource_graph_edges_data" = {
      "source" = {
        "root" = "entity.target",
        "variant" = {
          "cases" = ["resource", "databucket"],
        },
        "descend" = [
          {
            "field" = "ecspect.resource",
          },
          {
            "field" = "resource_relationship",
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
  "record_graphs" = {
    "application_resource_graph" = {
      "owner" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "resource_relationship",
          },
        ],
      },
      "nodes" = "nodes",
      "key" = "key",
      "edges" = "edges",
      "source" = "source_ref",
      "target" = "target_ref",
      "native" = ecspect_shared_14,
    },
    "entity_resource_graph" = {
      "owner" = {
        "root" = "entity.target",
        "variant" = {
          "cases" = ["resource", "databucket"],
        },
        "descend" = [
          {
            "field" = "ecspect.resource",
          },
          {
            "field" = "resource_relationship",
          },
        ],
      },
      "nodes" = "nodes",
      "key" = "key",
      "edges" = "edges",
      "source" = "source_ref",
      "target" = "target_ref",
      "native" = ecspect_shared_14,
    },
  },
  "record_references" = {
    "role_associated_organization" = {
      "source" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [
          {
            "field" = "ecspect.account.organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "associated_account",
      },
    },
    "role_associated_cloud_account" = {
      "source" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [
          {
            "field" = "ecspect.account.cloud_account_ref",
          },
        ],
      },
      "target" = ecspect_shared_25,
      "requires" = ["ecspect.account.identity_layout"],
    },
    "role_associated_cloud_project" = {
      "source" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [
          {
            "field" = "ecspect.account.cloud_project_ref",
          },
        ],
      },
      "target" = ecspect_shared_25,
      "requires" = ["ecspect.project_account.identity_layout"],
    },
    "role_programmatic_credentials" = {
      "source" = {
        "root" = "entity.target",
        "variant" = {
          "untagged" = true,
        },
        "descend" = [
          {
            "field" = "ecspect.credential.programmatic_refs",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "credential",
      },
    },
    "ai_model_gen_ai_provider_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "ai_model",
        "descend" = [
          {
            "field" = "ecspect.ai_model.gen_ai_provider_ref",
          },
        ],
      },
      "target" = {
        "root" = "gen_ai.provider",
      },
      "requires" = ["name"],
    },
    "ai_model_organization_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "ai_model",
        "descend" = [
          {
            "field" = "ecspect.ai_model.organization_ref",
          },
        ],
      },
      "target" = {
        "root" = "organization",
        "variant" = "ai_model_provider",
      },
    },
    "ai_model_service_provider_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "ai_model",
        "descend" = [
          {
            "field" = "ecspect.ai_model.service_provider_ref",
          },
        ],
      },
      "target" = {
        "root" = "service.target",
      },
      "requires" = ["name"],
    },
    "ai_model_provider_evidence_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "ai_model",
        "descend" = [
          {
            "field" = "ecspect.ai_model.provider_evidence_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.normalization.unmapped",
        "variant" = "ambiguous",
      },
      "requires" = ["source_field", "source_value"],
    },
    "network_interface_uid_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "ecspect.network_interface.source.uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "id",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "network_interface_name_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "ecspect.network_interface.source.name_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "name",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "network_interface_type_kind_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "ecspect.network_interface.source.type_kind_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["wired", "wireless", "mobile", "tunnel"],
        },
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "network_interface_type_label_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "ecspect.network_interface.source.type_label_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "entity_classification_source_single_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_16,
        "descend" = [
          ecspect_shared_56,
          {
            "field" = "single_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_16,
        "descend" = ecspect_shared_46,
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "entity_classification_source_list_refs" = {
      "source" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_16,
        "descend" = [
          ecspect_shared_56,
          {
            "field" = "list_refs",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_16,
        "descend" = ecspect_shared_46,
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "entity_classification_source_occurrence_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_16,
        "descend" = [
          {
            "field" = "ecspect.classification",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrence_ref",
          },
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_57,
    },
    "entity_classification_source_occurrence_refs" = {
      "source" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_16,
        "descend" = [
          {
            "field" = "ecspect.classification",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrence_refs",
          },
        ],
      },
      "target" = ecspect_shared_13,
      "within" = ecspect_shared_57,
    },
    "resource_source_entity_resource_type_label_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_22,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "resource_source_entity_resource_device" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = [
          {
            "field" = "ecspect.resource",
          },
          {
            "field" = "device_ref",
          },
        ],
      },
      "target" = {
        "root" = "ecspect.target.host_observation",
      },
    },
    "resource_source_entity_resource_address" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_33,
      },
      "target" = ecspect_shared_52,
    },
    "resource_source_entity_resource_hostname_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_32,
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_43,
    },
    "resource_source_entity_resource_ip_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_40,
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_45,
    },
    "resource_source_entity_resource_cloud" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_36,
      },
      "target" = {
        "root" = "cloud.target",
      },
    },
    "resource_source_entity_resource_provider_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = [
          {
            "field" = "ecspect.resource",
          },
          {
            "field" = "provider_ref",
          },
        ],
      },
      "target" = {
        "root" = "cloud.target",
        "descend" = [
          {
            "field" = "provider",
          },
        ],
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_ancestor_reference",
        "depth" = 1,
        "field" = "cloud_ref",
        "target_field" = "provider",
      },
    },
    "resource_source_entity_resource_region_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_35,
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_44,
    },
    "resource_source_entity_resource_zone_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_39,
      },
      "target" = ecspect_shared_27,
      "within" = ecspect_shared_41,
    },
    "resource_source_entity_databucket_type_kind_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_31,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["S3", "Azure Blob", "GCP Bucket"],
        },
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "resource_source_entity_databucket_type_label_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_22,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "resource_source_entity_databucket_address" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_33,
      },
      "target" = ecspect_shared_52,
    },
    "resource_source_entity_databucket_hostname_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_32,
      },
      "target" = ecspect_shared_20,
      "within" = ecspect_shared_43,
    },
    "resource_source_entity_databucket_ip_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_40,
      },
      "target" = ecspect_shared_21,
      "within" = ecspect_shared_45,
    },
    "resource_source_entity_databucket_cloud" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_36,
      },
      "target" = {
        "root" = "cloud.target",
      },
    },
    "resource_source_entity_databucket_region_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_35,
      },
      "target" = ecspect_shared_17,
      "within" = ecspect_shared_44,
    },
    "resource_source_entity_databucket_zone_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_39,
      },
      "target" = ecspect_shared_27,
      "within" = ecspect_shared_41,
    },
    "resource_source_entity_databucket_file" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = [
          {
            "field" = "ecspect.resource",
          },
          {
            "field" = "file_ref",
          },
        ],
      },
      "target" = ecspect_shared_48,
    },
    "resource_source_entity_database_type_kind_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "database",
        "descend" = ecspect_shared_31,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "database",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = [
            "Relational",
            "Network",
            "Object Oriented",
            "Centralized",
            "Operational",
            "NoSQL",
            "Vector",
            "Knowledge Graph",
          ],
        },
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "resource_source_entity_database_type_label_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "database",
        "descend" = ecspect_shared_22,
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "database",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "event_resource_resource_ref" = {
      "source" = {
        "root" = "ecspect.target.resource_context",
        "descend" = [
          {
            "field" = "resource_ref",
          },
        ],
      },
      "target" = ecspect_shared_24,
    },
    "event_resource_resource_refs" = {
      "source" = {
        "root" = "ecspect.target.resource_context",
        "descend" = [
          {
            "field" = "resource_refs",
          },
        ],
      },
      "target" = ecspect_shared_24,
    },
    "event_resource_databucket_ref" = {
      "source" = {
        "root" = "ecspect.target.resource_context",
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
    "event_resource_database_ref" = {
      "source" = {
        "root" = "ecspect.target.resource_context",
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
    "event_resource_table_ref" = {
      "source" = {
        "root" = "ecspect.target.resource_context",
        "descend" = [
          {
            "field" = "table_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "data_table",
        "alternatives" = [
          {
            "root" = "cloud.target",
            "variant" = "table",
          },
        ],
      },
    },
    "source_user_parent_resource_resource_owner_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_53,
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "resource_owner",
      },
      "within" = ecspect_shared_15,
    },
    "source_user_parent_resource_resource_user_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = [
          {
            "field" = "ecspect.user_sources.resource_user_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "resource_user",
      },
      "within" = ecspect_shared_15,
    },
    "source_user_parent_databucket_resource_owner_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_53,
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "bucket_owner",
      },
      "within" = ecspect_shared_15,
    },
    "message_application_owner" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.user_sources.application_owner_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.user_source_observation",
        "variant" = "application_owner",
      },
      "within" = ecspect_shared_15,
    },
    "message_application_url" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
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
    "message_application_group" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "group_ref",
          },
        ],
      },
      "target" = {
        "root" = "group",
        "variant" = {
          "cases" = ["resource_group", "subject_group", "policy_group"],
        },
      },
    },
    "message_application_region" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "region_ref",
          },
        ],
      },
      "target" = ecspect_shared_17,
    },
    "message_application_product" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "product_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.ecspect.product_source",
        "variant" = "application_product",
      },
      "within" = ecspect_shared_15,
    },
    "message_sbom_uid_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "sbom",
          },
          {
            "field" = "uid_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.id",
        "value_type" = "string",
      },
    },
    "message_sbom_format_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "sbom",
          },
          {
            "field" = "format_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.sub_type",
        "value_type" = "string",
        "predicates" = {
          "allowed_values" = ["spdx", "cyclonedx", "swid"],
        },
      },
    },
    "message_sbom_package_ref" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "sbom",
          },
          {
            "field" = "package_ref",
          },
        ],
      },
      "target" = {
        "root" = "package",
        "variant" = {
          "cases" = ["subject", "inventory"],
        },
      },
    },
    "message_sbom_component_refs" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "sbom",
          },
          {
            "field" = "component_refs",
          },
        ],
      },
      "target" = {
        "root" = "package",
        "variant" = {
          "cases" = ["component"],
        },
      },
    },
    "message_sbom_product" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "sbom",
          },
          {
            "field" = "product_ref",
          },
        ],
      },
      "target" = {
        "root" = "observer.ecspect.product_source",
        "variant" = "sbom_generator",
      },
      "within" = ecspect_shared_15,
    },
    "embedded_script_owner_osint" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "script",
        "descend" = [
          {
            "field" = "ecspect.script",
            "variant" = "osint",
          },
          {
            "field" = "parent_ref",
          },
        ],
      },
      "target" = {
        "root" = "threat.indicator",
      },
    },
    "embedded_script_owner_matched_osint" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "script",
        "descend" = [
          {
            "field" = "ecspect.script",
            "variant" = "matched_osint",
          },
          {
            "field" = "parent_ref",
          },
        ],
      },
      "target" = {
        "root" = "threat.enrichments",
        "descend" = [
          {
            "field" = "indicator",
          },
        ],
      },
    },
    "embedded_script_type" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "script",
        "descend" = [
          {
            "field" = "ecspect.script",
          },
          {
            "field" = "type_ref",
          },
        ],
      },
      "target" = {
        "root" = "entity.target",
        "variant" = "script",
        "descend" = ecspect_shared_19,
        "value_type" = "string",
      },
      "within" = {
        "kind" = "source_root",
      },
    },
    "embedded_script_file" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "script",
        "descend" = [
          {
            "field" = "ecspect.script",
          },
          {
            "field" = "file_ref",
          },
        ],
      },
      "target" = ecspect_shared_48,
    },
    "embedded_script_fingerprint" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "script",
        "descend" = [
          {
            "field" = "ecspect.script",
          },
          {
            "field" = "fingerprint",
          },
          {
            "field" = "value_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = [
          {
            "field" = "hash",
          },
        ],
        "value_type" = "string",
      },
    },
    "source_agent_list_entity_target_resource" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "resource",
        "descend" = ecspect_shared_34,
      },
      "target" = {
        "root" = "ecspect.target.agent_observation",
      },
      "within" = ecspect_shared_15,
    },
    "source_agent_list_entity_target_databucket" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "databucket",
        "descend" = ecspect_shared_34,
      },
      "target" = {
        "root" = "ecspect.target.agent_observation",
      },
      "within" = ecspect_shared_15,
    },
    "source_application_hostname" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "hostname_ref",
          },
        ],
      },
      "target" = ecspect_shared_29,
    },
    "source_network_interface_hostname" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "ecspect.network_interface.source.hostname_ref",
          },
        ],
      },
      "target" = ecspect_shared_29,
    },
    "source_network_interface_ip" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "network_interface",
        "descend" = [
          {
            "field" = "ecspect.network_interface.source.ip_ref",
          },
        ],
      },
      "target" = {
        "root" = "related",
        "descend" = [
          {
            "field" = "ip",
          },
        ],
        "value_type" = "string",
      },
    },
    "entity_classification_job_url" = {
      "source" = {
        "root" = "entity.target",
        "variant" = ecspect_shared_16,
        "descend" = [
          {
            "field" = "ecspect.classification",
          },
          {
            "field" = "job_url_ref",
          },
        ],
      },
      "target" = {
        "root" = "url",
        "variant" = {
          "untagged" = true,
          "cases" = ["observed_original_url"],
        },
        "descend" = [
          {
            "field" = "original",
          },
        ],
        "value_type" = "string",
      },
    },
    "message_application_product_definition" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "product_definition_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.collection_product",
        "variant" = "application_product_definition",
      },
      "within" = ecspect_shared_15,
    },
    "source_application_sbom_product" = {
      "source" = {
        "root" = "entity.target",
        "variant" = "application",
        "descend" = [
          {
            "field" = "ecspect.application",
          },
          {
            "field" = "sbom",
          },
          {
            "field" = "product_context_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.collection_product",
        "variant" = {
          "cases" = [
            "application_sbom_observer_product",
            "application_sbom_collector_agent",
            "application_sbom_installed_package",
            "application_sbom_product_definition",
          ],
        },
      },
      "within" = ecspect_shared_15,
    },
  },
} & {fields = owned_fields}
