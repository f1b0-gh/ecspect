let owner = "event.ecspect.actor_observation" in
let idp = "reported_idp" in
let text = [
  ["uid","uid"], ["name","name"], ["domain","domain"], ["issuer","issuer"],
  ["protocol_name","protocol_name"], ["tenant_uid","tenant_uid"],
  ["state","state_label"], ["url_string","configuration_url"],
] in
let numbers = [["uid_numeric","numeric_uid"], ["state_id","state_code"]] in
let flags = [["has_mfa","mfa_enforced"]] in
let code_values = [0,1,2,3,4,99] in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = val}
in
let fact = fun pair => {
  source = "idp.%{std.array.at 0 pair}", target = "%{idp}.%{std.array.at 1 pair}",
} in
let scalar = {cardinality = "scalar"} in
let provider = {
  cardinality = "scalar",
  fields = std.record.from_array (std.array.map (fun member =>
    let leaf = std.array.at 1 member in
    {
      field = leaf,
      value = if leaf == "state_code" then scalar & {allowed_values = code_values} else scalar,
    }
  ) (text @ numbers @ flags)),
  any_of = [["uid"],["name"]],
  dependent_any_of.numeric_uid = [["uid"]],
} in
let prepare_native = fun previous =>
  let base = previous.schema in
  let current = base.fields."%{owner}" in
  let updated = current
    |> set "fields" (current.fields & {"%{idp}" = provider})
    |> set "not_together" (current.not_together @ [["idp", idp]])
  in
  set "schema" (set "fields" (set owner updated base.fields) base) previous
in
let prepare_projection = fun prior authorization =>
  let group = prior.fresh_records in
  let previous = group.records in
  let policy = std.array.first authorization.records.linked_records in
  let policies = policy
    |> set "binding" "actor_authorization_policy"
    |> set "inline_reference" {
      source = "%{owner}.authorizations.policy_ref",
      select_alternative = true,
    }
  in
  let updated = previous
    |> set "fields" (previous.fields @ std.array.map fact text)
    |> set "integers" (previous.integers @ std.array.map fact numbers)
    |> set "booleans" (previous.booleans @ std.array.map fact flags)
    |> set "inline_children" [{
      source_collection = "authorizations",
      source_record = "authorization",
      target_collection = "authorizations",
      fields = authorization.records.fields,
      linked_records = [policies],
    }]
  in
  set "fresh_records" (set "records" updated group) prior
in
let extend_fields = fun kind facts =>
  std.array.map (fun pair => {
    path = "%{owner}.%{idp}.%{std.array.at 1 pair}", type = kind,
  }) facts
in
{
  extend_native = prepare_native,
  extend_projection = prepare_projection,
  extend_object = fun previous => set "fields" (
    previous.fields @ extend_fields "keyword" text @ extend_fields "long" numbers @ extend_fields "boolean" flags
  ) previous,
}
