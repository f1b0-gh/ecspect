let prefix = "event.ecspect.managed_entity" in
let original_subject = "%{prefix}.original" in
let actual_result = "%{prefix}.result" in
let update_subject = "%{prefix}.reported_updated" in
let original_record = "%{original_subject}.reported" in
let result_record = "%{actual_result}.reported" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = val}
in
let codes = [0,1,2,3,4,5,6,7,99] in
let text = {cardinality = "scalar", min_length = 0} in
let body = {
  cardinality = "scalar",
  fields = {
    name = text,
    uid = text,
    numeric_uid = {cardinality = "scalar"},
    type_code = {cardinality = "scalar", allowed_values = codes},
    type_label = text,
    version = text,
    data_json = {cardinality = "scalar"},
  },
  dependent_any_of.numeric_uid = [["uid"]],
} in
let with_reported = fun owner =>
  owner
  |> set "fields" (owner.fields & {reported = body})
  |> set "any_of" (owner.any_of @ [["reported"]])
in
let native_base = {
  "%{original_subject}" = {cardinality = "scalar", fields = {reported = body}},
  "%{actual_result}" = {cardinality = "scalar", fields = {reported = body}},
  "%{update_subject}" = body,
} in
let dependencies = {
  "%{actual_result}" = [[original_subject]],
  "%{update_subject}" = [[original_subject]],
} in
let json_rule = fun owner path_steps => {
  mode = "object_exact",
  source = {root = owner, descend = path_steps},
} in
let json_rules = {
  managed_original_reported_data = json_rule original_subject [{field = "reported"}, {field = "data_json"}],
  managed_result_reported_data = json_rule actual_result [{field = "reported"}, {field = "data_json"}],
  managed_updated_reported_data = json_rule update_subject [{field = "data_json"}],
} in
let add_rules = fun schema fields pairs =>
  let prior_json = if std.record.has_field "record_json_text" schema then schema.record_json_text else {} in
  schema
  |> set "fields" fields
  |> set "dependent_any_of" pairs
  |> set "record_json_text" (prior_json & json_rules)
in
let extend_event = fun previous =>
  let schema = previous.schema in
  let fields = schema.fields
    |> set original_subject (with_reported schema.fields."%{original_subject}")
    |> set actual_result (with_reported schema.fields."%{actual_result}")
    |> set update_subject body
  in
  set "schema" (add_rules schema fields (schema.dependent_any_of & dependencies)) previous
in
let extend_record = fun previous =>
  let base = previous.schema in
  let prior_pairs = if std.record.has_field "dependent_any_of" base then base.dependent_any_of else {} in
  let fields = base.fields & native_base & {
    "event.ecspect.source_schema.classification.schema_class" = {
      cardinality = "scalar",
      required = true,
      allowed_values = ["entity_management"],
    },
  } in
  {record = "managed_entity_reported", schema = add_rules base fields (prior_pairs & dependencies)}
in
let extension_fields = fun owner => [
  {path = "%{owner}.uid", type = "keyword"},
  {path = "%{owner}.numeric_uid", type = "long"},
  {path = "%{owner}.name", type = "keyword"},
  {path = "%{owner}.type_code", type = "long"},
  {path = "%{owner}.type_label", type = "keyword"},
  {path = "%{owner}.version", type = "keyword"},
  {path = "%{owner}.data_json", type = "wildcard"},
] in
{
  type_codes = codes,
  original = original_record,
  result = result_record,
  update = update_subject,
  event = extend_event,
  reserved = extend_record,
  object = {
    name = "managed_entity_reported_fields",
    instantiated_as = "managed_entity_reported",
    roles = ["target"],
    state_graph = false,
    fields = extension_fields original_record @ extension_fields result_record @ extension_fields update_subject,
  },
}
