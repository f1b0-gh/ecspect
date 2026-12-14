# Native owners remain sparse; complete source minima apply only to selected observations.
let c = import "../../../composition.ncl" in
let r = import "../../../registry-source.ncl" in
let key_cfg = {root = "ecspect.target.registry_key_observation", path = [], prefix = "finding_registry_key", depth = 0} in
let value_cfg = {root = "ecspect.target.registry_value_observation", path = [], prefix = "finding_registry_value", depth = 0} in
{
  fields = {
    registry = {cardinality = "scalar_or_array", fields = {
      hive = {}, key = {}, path = {}, value = {},
      data = {cardinality = "scalar", fields = {bytes = {}, type = {}, strings = {cardinality = "array"}}},
    }},
    "ecspect.target.registry_key_observation" = r.key_body {cardinality = "array"},
    "ecspect.target.registry_value_observation" = r.value_body {cardinality = "array"},
  },
  record_references = c.fields {key = r.path_references key_cfg, value = r.path_references value_cfg, slots = r.value_references value_cfg},
  record_json_text = r.json_text value_cfg,
}
