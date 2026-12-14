let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# vulnerabilities; complete fields and source-owned constraints.
{
  "fields" = {
    "vulnerability" = {
      "cardinality" = "array",
      "fields" = {
        "ecspect.context.role" = {
          "cardinality" = "scalar",
        },
      },
      "variant" = {
        "field" = "ecspect.context.role",
        "required" = false,
        "untagged" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
              "required" = true,
            },
          },
        },
        "cases" = {
          "cve" = {},
          "cwe" = {},
          "scalar_cwe" = {},
        },
      },
      "presence" = selection.vulnerabilities_presence,
    },
    "ecspect.target.finding.vulnerabilities_presence" = selection.vulnerabilities_marker,
  },
}
