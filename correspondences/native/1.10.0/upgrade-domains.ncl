# Two existing reported integer domains gain values in OCSF 1.10.
# Require the reviewed 1.9 domain before extending an exact source owner.
let map_field = fun field f value =>
  if std.record.has_field field value then
    std.record.remove field value & { "%{field}" = f (std.record.get field value) }
  else value
in
let extend_codes = fun old current rule =>
  let original | std.contract.from_predicate (fun binding => binding.enum_codes == old) = rule in
  std.record.remove "enum_codes" original & { enum_codes = current }
in
let injection = fun rule =>
  if rule.operation == "identity_nonnegative_integer" && rule.source_field == "injection_type_id" then
    extend_codes [0, 1, 2, 3, 99] [0, 1, 2, 3, 4, 99] rule
  else rule
in
let algorithm = fun rule =>
  if rule.source == "algorithm_id" then
    extend_codes [0, 1, 2, 3, 4, 5, 6, 99] [0, 1, 2, 3, 4, 5, 6, 7, 99] rule
  else rule
in
let rec owned = fun record =>
  let nested = map_field "children" (std.array.map owned) record in
  if std.record.has_field "source_object" nested && nested.source_object == "encryption_details" then
    map_field "integers" (std.array.map algorithm) nested
  else nested
in
# The native resource-encryption keyword uses the reviewed canonical spelling.
# Its source label remains an independently reported field.
let bucket_algorithm = fun rule =>
  if rule.source == "encryption_details.algorithm_id"
     && rule.source_label == "encryption_details.algorithm"
     && rule.target == "ecspect.encryption.algorithm" then
    let original | std.contract.from_predicate (fun r =>
      std.array.map (fun v => v.source_id) r.known_values == [1, 2, 3, 4, 5, 6] &&
      r.target_unmapped == "ecspect.encryption.unmapped_algorithm_code" &&
      r.target_label == "ecspect.encryption.algorithm_label" &&
      r.label_policy == "preserve_reported" &&
      !(std.record.has_field "preserved_codes" r)
    ) = rule in
    std.record.remove "known_values" original & {
      known_values = original.known_values @ [{source_id = 7, target_value = "rc4"}],
    }
  else rule
in
let bucket = fun record =>
  if std.record.has_field "source_object" record && record.source_object == "databucket" then map_field "enumerations" (std.array.map bucket_algorithm) record
  else record
in
fun declaration =>
  let rules = if declaration.source.class == "process_activity" then
    map_field "rules" (std.array.map injection) declaration else declaration in
  let groups = map_field "source_owned_groups"
    (std.array.map (map_field "records" owned)) rules in
  map_field "fresh_records" (map_field "records" bucket) groups
