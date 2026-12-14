# Compose independent additions without merging two forced Nickel arrays.
let owner_path = "ecspect.target.host_observation" in
let replace = fun key value record =>
  (std.record.remove key record) & {"%{key}" = value} in
fun label imei => {
  extend_schema = fun schema =>
    let owner = schema.fields."%{owner_path}" in
    let typed_owner = (label.extend_schema schema).fields."%{owner_path}" in
    let imei_owner = (imei.extend_schema schema).fields."%{owner_path}" in
    let additions = {
      reported_type_label = typed_owner.fields.reported_type_label,
      imei = imei_owner.fields.imei,
    } in
    let exclusions = typed_owner.not_together @ [std.array.last imei_owner.not_together] in
    let updated = replace "not_together" exclusions
      (replace "fields" (owner.fields & additions) owner) in
    replace "fields" (replace owner_path updated schema.fields) schema,
  extend_definition = fun object =>
    let additions_only = {fields = []} in
    let type_field = std.array.last (label.extend_definition additions_only).fields in
    let imei_field = std.array.last (imei.extend_definition additions_only).fields in
    replace "fields" (object.fields @ [type_field, imei_field]) object,
}
