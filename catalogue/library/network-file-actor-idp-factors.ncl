let actor = "event.ecspect.actor_observation" in
let target_path = "reported_idp.auth_factors" in
let reported_text = ["email_addr", "factor_type", "phone_number", "provider"] in
let flags = ["is_hotp", "is_totp"] in
let vocabulary = std.array.generate (fun i => i) 12 @ [99] in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let member = fun leaf => {source = leaf, target = leaf} in
let text_fields = std.array.map member reported_text @ [
  (member "security_questions") & {source_encoding = {kind = "text_array"}},
] in
let entry = fun leaf => {field = leaf, value = {cardinality = "scalar"}} in
let schema = {
  cardinality = "array",
  fields = std.record.from_array (std.array.map entry (reported_text @ flags))
    & {
      factor_type_id = {cardinality = "scalar", required = true, allowed_values = vocabulary},
      security_questions = {cardinality = "array"},
    },
} in
let metadata = fun kind names => std.array.map (fun leaf => {
  path = "%{actor}.%{target_path}.%{leaf}", type = kind,
}) names in
{
  extend_native = fun previous =>
    let base = previous.schema in
    let observation = base.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let shape = set "fields" (provider.fields & {auth_factors = schema}) provider in
    let next = set "fields" (set "reported_idp" shape observation.fields) observation in
    set "schema" (set "fields" (set actor next base.fields) base) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let old = group.records in
    let addition = {
      source_collection = "idp.auth_factors",
      source_record = "auth_factor",
      target_collection = target_path,
      fields = text_fields,
      booleans = std.array.map member flags,
      integers = [(member "factor_type_id") & {enum_codes = vocabulary}],
    } in
    let projection = set "inline_children" (old.inline_children @ [addition]) old in
    set "fresh_records" (set "records" projection group) previous,
  extend_object = fun previous => set "fields" (
    previous.fields @ metadata "keyword" (reported_text @ ["security_questions"])
    @ metadata "boolean" flags @ metadata "long" ["factor_type_id"]
  ) previous,
}
