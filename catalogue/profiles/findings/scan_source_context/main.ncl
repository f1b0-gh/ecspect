let ecspect_shared_0 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_1 = {"cardinality"="scalar","min_length"=1} in
let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# Explicit source selection; validate the containing event schema and links.
# Pinned scan_activity requires its named/identified scan and scan.type_id.
{
  "name" = "scan_source_context",
  "classes" = ["scan"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
  "schema" = {
    "format_version" = 1,
    "variant" = {
      "field" = "ecspect.target.scan.identity_layout",
      "required" = false,
      "untagged" = {
        "fields" = {
          "entity" = {
            "fields" = {
              "id" = ecspect_shared_1,
              "name" = ecspect_shared_1,
            },
          },
        },
      },
      "cases" = {
        "reported" = {
          "fields" = {
            "entity" = {
              "fields" = {
                "id" = ecspect_shared_0,
                "name" = ecspect_shared_0,
              },
            },
          },
        },
      },
    },
    "fields" = {
      "ecspect.target.scan.identity_layout" = {
        "cardinality" = "scalar",
      },
      "entity" = {
        "required" = true,
        "fields" = {
          "id" = {
            "cardinality" = "scalar",
          },
          "name" = {
            "cardinality" = "scalar",
          },
        },
        "any_of" = [
          ["id"],
          ["name"],
        ],
      },
      "ecspect.target.scan.trigger_type" = {
        "cardinality" = "scalar",
      },
      "ecspect.target.scan.trigger_type_unmapped_code" = {
        "cardinality" = "scalar",
        "allowed_values" = [0, 99],
      },
      "ecspect.target.scan.trigger_type_label" = {
        "cardinality" = "scalar",
      },
    },
    "one_of" = selection.scan_one_of,
    "dependent_values" = selection.scan_other_label,
  },
}
