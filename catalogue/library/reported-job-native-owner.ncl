# Keep the reference paths and target roles, and expose their singleton Job owner.
let job = "ecspect.target.job" in
let replace = fun key value record =>
  std.record.remove key record & {"%{key}" = value} in
let earlier_rule = fun fields leaf =>
  let full = "%{job}.%{leaf}" in
  if std.record.has_field full fields then fields."%{full}" else {cardinality = "array"} in
let remove_leaf = fun fields leaf =>
  let full = "%{job}.%{leaf}" in
  if std.record.has_field full fields then std.record.remove full fields else fields in
let with_owner = fun binding leaf =>
  replace "source" {root = job, descend = [{field = leaf}]} binding in
fun definition =>
let prior = definition.schema.record_references in
let links = replace "primary_job_trigger_refs"
  (with_owner prior.primary_job_trigger_refs "trigger_refs")
  (replace "primary_job_action_refs" (with_owner prior.primary_job_action_refs "action_refs") prior) in
let prior_fields = definition.schema.fields in
let owner = prior_fields."%{job}" & {
  cardinality = "scalar",
  fields = {
    action_refs = earlier_rule prior_fields "action_refs",
    trigger_refs = earlier_rule prior_fields "trigger_refs",
  },
} in
let retained = remove_leaf (remove_leaf prior_fields "action_refs") "trigger_refs" in
let schema = replace "fields" (replace job owner retained) definition.schema in
replace "schema" (replace "record_references" links schema) definition
