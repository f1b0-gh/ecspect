# Root device uses the existing source_context tag; other host observations stay sparse.
let c = import "../../library/composition.ncl" in
let source_device = import "../../library/catalogue/system-source-device.ncl" in
{record = "system_source_roots_context", schema = {
  format_version = 1,
  fields = c.fields {
    "kernel-and-actor" = {
      "event.ecspect.source_schema.classification.schema_class" = {
        "cardinality" = "scalar",
        "required" = true,
        "allowed_values" = ["kernel_extension_activity"],
      },
      "event.ecspect.actor_observation" = {
        "cardinality" = "array",
        "required" = true,
        "min_items" = 1,
      },
      "ecspect.target.event.actor_observation_ref" = {
        "cardinality" = "scalar",
        "required" = true,
      },
    },
    "source-device" = source_device.fields,
  },
  record_references = source_device.record_references,
}}
