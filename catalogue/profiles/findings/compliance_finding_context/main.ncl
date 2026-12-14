let ecspect_shared_0 = {"fields"={"entity"={"fields"={"id"={"cardinality"="scalar","min_length"=0}}}}} in
let ecspect_shared_1 = {"fields"={"entity"={"fields"={"id"={"cardinality"="scalar","min_length"=1}}}}} in
let ecspect_shared_2 = {"cardinality"="scalar","required"=true} in
let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# Explicit source selection; validate the containing event schema and links.
# Pinned compliance_finding requires finding_info and compliance; optional status remains optional.
{
  "name" = "compliance_finding_context",
  "classes" = ["finding"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
  "schema" = {
    "format_version" = 1,
    "fields" = {
      "event.ecspect.finding_context.source_family" = {
        "cardinality" = "scalar",
      },
      "entity" = {
        "required" = true,
        "fields" = {
          "id" = ecspect_shared_2,
          "display_name" = {
            "cardinality" = "scalar",
          },
          "reference" = {
            "cardinality" = "scalar",
          },
          "name" = {
            "cardinality" = "scalar",
          },
        },
      },
      "event.ecspect.compliance" = {
        "cardinality" = "scalar",
        "fields" = {
          "control_category" = {
            "cardinality" = "scalar",
          },
          "control" = {
            "cardinality" = "scalar",
          },
          "description" = {
            "cardinality" = "scalar",
          },
          "requirements" = {
            "cardinality" = "array",
          },
          "standards" = {
            "cardinality" = "array",
          },
          "status" = {
            "cardinality" = "scalar",
          },
          "status_code" = {
            "cardinality" = "scalar",
          },
          "status_detail" = {
            "cardinality" = "scalar",
          },
          "status_details" = {
            "cardinality" = "array",
          },
          "parameters" = {
            "cardinality" = "array",
            "fields" = {
              "name" = ecspect_shared_2,
              "value" = {
                "cardinality" = "scalar",
              },
              "values" = {
                "cardinality" = "array",
              },
            },
            "any_of" = [
              ["value"],
              ["values"],
            ],
          },
          "status_label" = {
            "cardinality" = "scalar",
          },
          "unmapped.status_code" = {
            "cardinality" = "scalar",
            "allowed_values" = [0, 99],
          },
        },
        "not_together" = [
          ["status", "unmapped.status_code"],
        ],
        "required" = true,
        "dependent_values" = selection.compliance_other_label,
      },
    },
    "variant" = {
      "field" = "event.ecspect.finding_context.source_family",
      "required" = false,
      "untagged" = ecspect_shared_1,
      "cases" = {
        "incident" = ecspect_shared_1,
        "primary" = ecspect_shared_0,
        "legacy" = ecspect_shared_0,
      },
    },
  },
}
