let ecspect_shared_0 = {"root"="entity.target","variant"="web_resource"} in
# Explicit original-list source selection; ordinary subjects keep their own predicates.
{
  subjects = [["event.ecspect.web_resources"]],
  context = fun updated_body => {
  "fields" = {
    "layout" = {
      "cardinality" = "scalar",
    },
    "result_refs" = {
      "cardinality" = "array",
    },
    "original_refs" = {
      "cardinality" = "array",
    },
  },
  "cardinality" = "scalar",
  "presence" = {
    "cases" = ["reported"],
  },
  variant = {
    field = "layout", required = false,
    untagged = {fields.updated = updated_body false},
    cases.reported = {fields = {
      original_refs = {cardinality = "array", required = true},
      updated = updated_body true,
    }},
  },
},
  record_references = {
    "web_resources_reported_original" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = "reported",
        "descend" = [{
          "field" = "original_refs",
        }],
      },
      "target" = ecspect_shared_0,
    },
    "web_resources_reported_result" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = "reported",
        "descend" = [{
          "field" = "result_refs",
        }],
      },
      "target" = ecspect_shared_0,
    },
    "web_resources_reported_updated" = {
      "source" = {
        "root" = "event.ecspect.web_resources",
        "variant" = "reported",
        "descend" = [{
          "field" = "updated",
        }, {
          "field" = "resource_ref",
        }],
      },
      "target" = ecspect_shared_0,
    },
  },
}
