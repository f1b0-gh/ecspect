let ecspect_shared_0 = {"fields"={"name"={"cardinality"="scalar","required"=true,"min_length"=0},"type"={"cardinality"="scalar","allowed_values"=["file","dir","char_device","block_device","socket","fifo","symlink"]},"ecspect.kind.unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.kind.label"={"cardinality"="scalar"}},"one_of"=[["type"],["ecspect.kind.unmapped_code"]],"dependent_values"=[{"field"="ecspect.kind.unmapped_code","equals"=99,"any_of"=[["ecspect.kind.label"]]}]} in
let ecspect_shared_1 = {"cardinality"="array","required"=true,"min_items"=1} in
let ecspect_shared_2 = {"cardinality"="scalar","required"=true} in
# Explicit selected source roots; compose with unclassified, observer_source_envelope,
# source_classification_context and each selected cloud/OSINT source context.
{
  "record" = "network_file_source_context", deprecated = true,
  "schema" = {
    "format_version" = 1,
    "fields" = {
      "event.ecspect.ja4_fingerprints" = import "../../library/ja4-fingerprints.ncl",
      "event.ecspect.source_schema.classification.schema_class" = {
        "cardinality" = "scalar",
        "required" = true,
        "allowed_values" = ["network_file_activity"],
      },
      "event.ecspect.actor_observation" = ecspect_shared_1,
      "ecspect.target.event.actor_observation_ref" = ecspect_shared_2,
      "ecspect.target.endpoint_observation" = ecspect_shared_1,
      "ecspect.target.event.src_endpoint_ref" = ecspect_shared_2,
      "file" = {
        "cardinality" = "scalar_or_array",
        "required" = true,
        "presence" = {
          "untagged" = true,
          "max_occurrences" = 1,
          "cases" = ["source_file"],
        },
        "fields" = {
          "ecspect.context.role" = {
            "cardinality" = "scalar",
          },
        },
        "variant" = {
          "field" = "ecspect.context.role",
          "untagged" = ecspect_shared_0,
          "cases" = {
            "malware_path" = {
              "fields" = {},
            },
            "infected_file" = {
              "fields" = {},
            },
            "file_fingerprint" = {
              "fields" = {},
            },
            "certificate_fingerprint" = {
              "fields" = {},
            },
            "source_file" = ecspect_shared_0,
            "related_file" = {
              "fields" = {},
            },
            "observable_file" = {
              "fields" = {},
            },
          },
          "required" = false,
        },
      },
    },
  },
}
