let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# compliance; complete fields and source-owned constraints.
{
  "fields" = {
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
            "name" = {
              "cardinality" = "scalar",
              "required" = true,
            },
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
      "dependent_values" = selection.compliance_other_label,
    },
  },
}
