let ecspect_shared_0 = {"data_category"={"cardinality"="scalar"},"confidentiality"={"cardinality"="scalar"},"job_status"={"cardinality"="scalar"},"status_details"={"cardinality"="array"},"classified_size"={"cardinality"="scalar"},"entity_count"={"cardinality"="scalar"},"job_uid"={"cardinality"="scalar"},"classifier_name"={"cardinality"="scalar"},"classifier_type"={"cardinality"="scalar"},"classifier_uid"={"cardinality"="scalar"},"discoveries"={"cardinality"="array","fields"={"information_type"={"cardinality"="scalar"},"value"={"cardinality"="scalar"},"count"={"cardinality"="scalar"},"occurrences"={"cardinality"="array","fields"={"cell_name"={"cardinality"="scalar"},"column_name"={"cardinality"="scalar"},"column_number"={"cardinality"="scalar"},"end_line"={"cardinality"="scalar"},"json_path"={"cardinality"="scalar"},"page_number"={"cardinality"="scalar"},"record_index"={"cardinality"="scalar"},"row_number"={"cardinality"="scalar"},"start_line"={"cardinality"="scalar"},"column_number_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"end_line_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"page_number_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"record_index_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"row_number_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"start_line_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"any_of"=[["cell_name"],["column_name"],["column_number"],["end_line"],["json_path"],["page_number"],["record_index"],["row_number"],["start_line"],["column_number_decimal"],["end_line_decimal"],["page_number_decimal"],["record_index_decimal"],["row_number_decimal"],["start_line_decimal"]],"not_together"=[["column_number","column_number_decimal"],["end_line","end_line_decimal"],["page_number","page_number_decimal"],["record_index","record_index_decimal"],["row_number","row_number_decimal"],["start_line","start_line_decimal"]]},"count_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"occurrence_ref"={"cardinality"="scalar"},"occurrence_refs"={"cardinality"="array"},"rule_ref"={"cardinality"="scalar"}},"not_together"=[["count","count_decimal"]]},"data_category_label"={"cardinality"="scalar"},"unmapped.data_category_code"={"cardinality"="scalar","allowed_values"=[0,99]},"confidentiality_label"={"cardinality"="scalar"},"unmapped.confidentiality_code"={"cardinality"="scalar","allowed_values"=[0,99]},"job_status_label"={"cardinality"="scalar"},"unmapped.job_status_code"={"cardinality"="scalar","allowed_values"=[0,99]},"entity_count_decimal"={"cardinality"="scalar","lexical"="integer_decimal"},"policy_ref"={"cardinality"="scalar"},"job_url_ref"={"cardinality"="scalar"}} in
let ecspect_shared_1 = {"field"="data_category","required"=false,"untagged"={"forbidden"=["job_url"]},"cases"={"personal"={"forbidden"=["job_url"]},"governmental"={"forbidden"=["job_url"]},"financial"={"forbidden"=["job_url"]},"business"={"forbidden"=["job_url"]},"military_law_enforcement"={"forbidden"=["job_url"]},"security"={"forbidden"=["job_url"]}}} in
let ecspect_shared_2 = {"field"="updated","variant"="intended_update"} in
let ecspect_shared_3 = {"root"="url","descend"=[{"field"="original"}],"variant"={"untagged"=true,"cases"=["observed_original_url"]},"value_type"="string"} in
let ecspect_shared_4 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_5 = [["data_category","unmapped.data_category_code"],["confidentiality","unmapped.confidentiality_code"],["job_status","unmapped.job_status_code"],["entity_count","entity_count_decimal"]] in
let ecspect_shared_6 = {"classifier_name"=[["classifier_type"]],"classifier_uid"=[["classifier_type"]]} in
let ecspect_shared_7 = {"root"="entity.target","variant"="classification_policy","alternatives"=[{"root"="rule","variant"="generating_policy"}]} in
let ecspect_shared_8 = {"root"="entity.target","variant"={"cases"=["resource"],"untagged"=true}} in
let ecspect_shared_9 = [["data_category"],["confidentiality"],["unmapped.data_category_code"],["unmapped.confidentiality_code"]] in
let ecspect_shared_10 = {"root"="rule","variant"={"cases"=["generating_rule"],"untagged"=true}} in
let ecspect_shared_11 = {"kind"="source_ancestor","depth"=3} in
let ecspect_shared_12 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_13 = {"cardinality"="array","min_length"=0} in
let ecspect_shared_14 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
# Complete requested body shared by the two explicit source layouts.
let selection = import "relationships/web-resource-selection.ncl" in
let updated_body = fun reported => {
          "cardinality" = "array",
          "fields" = {
            "state_mode" = ecspect_shared_12,
            "resource_ref" = {
              "cardinality" = "scalar",
            },
            "desired_uid" = ecspect_shared_4,
            "desired_uid_alt" = ecspect_shared_4,
            "desired_uid_numeric" = {
              "cardinality" = "scalar",
              "minimum" = -9223372036854775808,
              "maximum" = 9223372036854775807,
            },
            "desired_name" = ecspect_shared_4,
            "desired_type" = ecspect_shared_4,
            "desired_description" = ecspect_shared_4,
            "desired_labels" = ecspect_shared_13,
            "desired_created_time" = ({"cardinality" = "scalar"} & (if reported then {date_encoding = "epoch_millis"} else {})),
            "desired_created_time_dt" = ecspect_shared_14,
            "desired_modified_time" = ({"cardinality" = "scalar"} & (if reported then {date_encoding = "epoch_millis"} else {})),
            "desired_modified_time_dt" = ecspect_shared_14,
            "desired_data_json" = {
              "cardinality" = "scalar",
            },
            "desired_url_ref" = {
              "cardinality" = "scalar",
            },
            "desired_tags" = {
              "cardinality" = "array",
              "fields" = {
                "key" = {
                  "cardinality" = "scalar",
                  "required" = true,
                  "min_length" = 0,
                },
                "value" = ecspect_shared_4,
                "values" = ecspect_shared_13,
              },
              "any_of" = [
                ["value"],
                ["values"],
              ],
            },
            "desired_classification" = {
              "cardinality" = "scalar",
              "fields" = ecspect_shared_0,
              "any_of" = ecspect_shared_9,
              "dependent_any_of" = ecspect_shared_6,
              "not_together" = ecspect_shared_5,
              "variant" = ecspect_shared_1,
            },
            "desired_classifications" = {
              "cardinality" = "array",
              "fields" = ecspect_shared_0,
              "any_of" = ecspect_shared_9,
              "dependent_any_of" = ecspect_shared_6,
              "not_together" = ecspect_shared_5,
              "variant" = ecspect_shared_1,
            },
          },
          "dependent_any_of" = {
            "desired_uid_numeric" = [
              ["desired_uid"],
            ],
          },
          "variant" = {
            "field" = "state_mode",
            "required" = true,
            "cases" = {
              "intended_update" = {
                "fields" = {
                  "desired_uid" = ecspect_shared_4,
                  "desired_name" = ecspect_shared_4,
                },
                "any_of" = [
                  ["desired_uid"],
                  ["desired_name"],
                ],
              },
              "observed_post_state" = {
                "fields" = {
                  "resource_ref" = ecspect_shared_12,
                },
                "forbidden" = [
                  "desired_uid",
                  "desired_uid_alt",
                  "desired_uid_numeric",
                  "desired_name",
                  "desired_type",
                  "desired_description",
                  "desired_labels",
                  "desired_created_time",
                  "desired_created_time_dt",
                  "desired_modified_time",
                  "desired_modified_time_dt",
                  "desired_data_json",
                  "desired_url_ref",
                  "desired_tags",
                  "desired_classification",
                  "desired_classifications",
                ],
              },
            },
          },
        } in
# web resources: complete local source facts and their owned rules.
{
  "fields" = {
    "event.ecspect.web_resources" = selection.context updated_body,
  },
  "record_references" = {
    "web_resources_result" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"untagged" = true},
        "descend" = [
          {
            "field" = "result_refs",
          },
        ],
      },
      "target" = ecspect_shared_8,
    },
    "web_resources_original" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"untagged" = true},
        "descend" = [
          {
            "field" = "original_refs",
          },
        ],
      },
      "target" = ecspect_shared_8,
    },
    "web_resources_updated_resource" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"untagged" = true},
        "descend" = [
          {
            "field" = "updated",
          },
          {
            "field" = "resource_ref",
          },
        ],
      },
      "target" = ecspect_shared_8,
    },
    "web_resources_updated_url" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_3,
    },
    "web_update_classification_occurrence_ref" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classification",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrence_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classification",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrences",
          },
        ],
      },
      "within" = ecspect_shared_11,
    },
    "web_update_classification_occurrence_refs" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classification",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrence_refs",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classification",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrences",
          },
        ],
      },
      "within" = ecspect_shared_11,
    },
    "web_update_classification_policy" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classification",
          },
          {
            "field" = "policy_ref",
          },
        ],
      },
      "target" = ecspect_shared_7,
    },
    "web_update_classification_discovery_rule" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classification",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "rule_ref",
          },
        ],
      },
      "target" = ecspect_shared_10,
    },
    "web_update_classifications_occurrence_ref" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classifications",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrence_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classifications",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrences",
          },
        ],
      },
      "within" = ecspect_shared_11,
    },
    "web_update_classifications_occurrence_refs" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classifications",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrence_refs",
          },
        ],
      },
      "target" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classifications",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "occurrences",
          },
        ],
      },
      "within" = ecspect_shared_11,
    },
    "web_update_classifications_policy" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classifications",
          },
          {
            "field" = "policy_ref",
          },
        ],
      },
      "target" = ecspect_shared_7,
    },
    "web_update_classifications_discovery_rule" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classifications",
          },
          {
            "field" = "discoveries",
          },
          {
            "field" = "rule_ref",
          },
        ],
      },
      "target" = ecspect_shared_10,
    },
    "web_update_classification_job_url" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classification",
          },
          {
            "field" = "job_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_3,
    },
    "web_update_classifications_job_url" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_classifications",
          },
          {
            "field" = "job_url_ref",
          },
        ],
      },
      "target" = ecspect_shared_3,
    },
  },
  "record_json_text" = {
    "web_resource_requested_data" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = {"cases" = ["reported"], "untagged" = true},
        "descend" = [
          ecspect_shared_2,
          {
            "field" = "desired_data_json",
          },
        ],
      },
    },
  },
}
