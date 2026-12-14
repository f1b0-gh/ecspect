let inventory = import "./osint_inventory_info_indicator_confidence.ncl" in
let paired = fun source target target_owner depth description => {
  operation = "object_paired_timestamp_millis",
  association_id = source,
  source_field = "osint",
  source_descend = [],
  source_object = "osint",
  source_value_field = source,
  source_datetime_field = source ++ "_dt",
  target_path = target,
  target_object = target_owner,
  target_wrapper_per_source = depth == 1,
  witnesses = [{source_depth = 0, source_field = "value", target_depth = depth, target_field = "name"}],
  meaning = description,
} in
let metadata = fun source target meaning =>
  paired source ("threat.indicator.ecspect.indicator." ++ target)
    "objects/extensions/indicator_metadata" 1 meaning
in {
  format_version = 1,
  id = "ocsf.osint_inventory_info.indicator_times",
  source = inventory.source,
  routes = inventory.routes,
  rules = [
    metadata "created_time" "created_at"
      "Preserve when the indicator was initially created or identified, bound to the exact original indicator occurrence.",
    metadata "expiration_time" "expires_at"
      "Preserve the reported indicator expiration instant, bound to the exact original indicator occurrence.",
    paired "modified_time" "threat.indicator.modified_at" "objects/native/indicator" 0
      "Preserve when the indicator was last modified, bound to the exact original indicator occurrence.",
    metadata "uploaded_time" "uploaded_at"
      "Preserve when the indicator or intelligence was added to its system or repository, bound to the exact original indicator occurrence.",
  ],
}
