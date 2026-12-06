
let roles = {"event.ecspect.reported.datastore_activity"={"fields"={"type_id"={"cardinality"="scalar","allowed_values"=[0,1,2,3,99]}},"cardinality"="scalar"},"event.ecspect.reported.device_config_state_change"={"fields"={"state_id"={"cardinality"="scalar","allowed_values"=[0,1,2,99]}},"cardinality"="scalar"},"event.ecspect.reported.dns_activity"={"fields"={"flag_ids"={"cardinality"="array","allowed_values"=[0,1,2,3,4,5,6,99]},"opcode_id"={"cardinality"="scalar","allowed_values"=[0,1,2,3,4,5,6,99]}},"cardinality"="scalar"},"event.ecspect.reported.file_hosting"={"fields"={"share_type_id"={"cardinality"="scalar","allowed_values"=[0,1,2,3,99]}},"cardinality"="scalar"},"event.ecspect.reported.process_activity"={"fields"={"injection_type_id"={"cardinality"="scalar","allowed_values"=[0,1,2,3,4,99]},"launch_type_id"={"cardinality"="scalar","allowed_values"=[0,1,2,3,99]}},"cardinality"="scalar"},"event.ecspect.reported.security_finding"={"fields"={"evidence_json"={"cardinality"="scalar","max_length"=65536}},"cardinality"="scalar"}} in
let json_bindings = {"security_finding"={"reported_finding_evidence"={"mode"="value_exact","source"={"root"="event.ecspect.reported.security_finding","descend"=[{"field"="evidence_json"}]}}}} in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
fun selection previous =>
  let merged_fields = std.array.fold_left (fun current owner =>
    let key = "event.ecspect.reported.%{owner}" in
    let addition = std.record.get key roles in
    let combined = if std.record.has_field key current then
      let existing = std.record.get key current in
      set "fields" (existing.fields & addition.fields) existing
    else addition in
    set key combined current
  ) previous.schema.fields selection in
  let merged_json = std.array.fold_left (fun current owner =>
    if std.record.has_field owner json_bindings then current & std.record.get owner json_bindings else current
  ) previous.schema.record_json_text selection in
  set "schema" (previous.schema |> set "fields" merged_fields |> set "record_json_text" merged_json) previous
