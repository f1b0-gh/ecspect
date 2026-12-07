# Independent observed control decisions alongside existing reference fields.
let vocabularies = {"action"=[{"source_id"=1,"target_value"="allowed"},{"source_id"=2,"target_value"="denied"},{"source_id"=3,"target_value"="observed"},{"source_id"=4,"target_value"="modified"}],"disposition"=[{"source_id"=1,"target_value"="allowed"},{"source_id"=2,"target_value"="blocked"},{"source_id"=3,"target_value"="quarantined"},{"source_id"=4,"target_value"="isolated"},{"source_id"=5,"target_value"="deleted"},{"source_id"=6,"target_value"="dropped"},{"source_id"=7,"target_value"="custom_action"},{"source_id"=8,"target_value"="approved"},{"source_id"=9,"target_value"="restored"},{"source_id"=10,"target_value"="exonerated"},{"source_id"=11,"target_value"="corrected"},{"source_id"=12,"target_value"="partially_corrected"},{"source_id"=13,"target_value"="uncorrected"},{"source_id"=14,"target_value"="delayed"},{"source_id"=15,"target_value"="detected"},{"source_id"=16,"target_value"="no_action"},{"source_id"=17,"target_value"="logged"},{"source_id"=18,"target_value"="tagged"},{"source_id"=19,"target_value"="alert"},{"source_id"=20,"target_value"="count"},{"source_id"=21,"target_value"="reset"},{"source_id"=22,"target_value"="captcha"},{"source_id"=23,"target_value"="challenge"},{"source_id"=24,"target_value"="access_revoked"},{"source_id"=25,"target_value"="rejected"},{"source_id"=26,"target_value"="unauthorized"},{"source_id"=27,"target_value"="error"}]} in
let root = "event.ecspect.security_control" in
let lookup = fun key fallback record =>
  if std.record.has_field key record then std.record.get key record else fallback in
let set = fun key value record =>
  std.record.remove key record & {"%{key}" = value} in
let allowed = fun key => std.array.map (fun entry => entry.target_value) (std.record.get key vocabularies) in
let fields = {
  reported_decision = {cardinality = "scalar", allowed_values = allowed "action"},
  action_label = {cardinality = "scalar"},
  disposition = {cardinality = "scalar", allowed_values = allowed "disposition"},
  disposition_label = {cardinality = "scalar"},
} in
let extension = fun key spec => {
  path = "%{root}.%{key}",
  type = "keyword",
} & (if std.record.has_field "allowed_values" spec then {allowed_values = spec.allowed_values} else {}) in
let extend_schema = fun schema =>
  let existing = lookup root {cardinality = "scalar", fields = {}} schema.fields in
  let inherited_constraints = lookup "dependent_values" [] existing in
  let untouched = std.array.filter (fun rule =>
    rule.field != "action_unmapped_code" && rule.field != "disposition_unmapped_code") inherited_constraints in
  let inherited_exclusions = lookup "not_together" [] existing in
  let expanded = existing
    |> set "fields" (existing.fields & fields & {
      action_unmapped_code = {cardinality = "scalar", allowed_values = [0, 99]},
      disposition_unmapped_code = {cardinality = "scalar", allowed_values = [0, 99]},
    })
    |> set "not_together" (inherited_exclusions @ [
      ["reported_decision", "action_ref"], ["reported_decision", "action_type_ref"], ["reported_decision", "action_unmapped_code"],
      ["disposition", "disposition_ref"], ["disposition", "disposition_unmapped_code"],
    ])
    |> set "dependent_values" (untouched @ [
      {field = "action_unmapped_code", equals = 99, any_of = [["action_label"], ["action_label_ref"]]},
      {field = "disposition_unmapped_code", equals = 99, any_of = [["disposition_label"], ["disposition_label_ref"]]},
    ]) in
  set "fields" (set root expanded schema.fields) schema in
{
  source_values = vocabularies,
  object_fields = [
    extension "reported_decision" fields.reported_decision, extension "action_label" fields.action_label,
    extension "disposition" fields.disposition, extension "disposition_label" fields.disposition_label,
  ],
  extend = extend_schema,
}
