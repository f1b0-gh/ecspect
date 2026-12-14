let message = import "../events/messaging/email/email.ncl" in
let owner = "ecspect.target.email_source" in
let requirement = {field = "direction_unmapped_code", equals = 99, any_of = [["direction_label"]]} in
let with_owner = fun declaration source =>
  let original = declaration.schema in
  let retained = if std.record.has_field owner original.fields then std.record.remove owner original.fields else original.fields in
  let expanded = retained & {"%{owner}" = source} in
  std.record.remove "schema" declaration & {schema = std.record.remove "fields" original & {fields = expanded}} in
{
  event = fun declaration =>
    let original = std.record.get owner declaration.schema.fields in
    with_owner declaration (original & {dependent_values = [requirement]}),
  record = fun declaration =>
    let donor = (std.record.get owner message.fields).fields in
    let fields = (std.record.remove "source_class" donor) in
    let selected = {
      source_class = donor.source_class & {allowed_values = ["message"]},
      scanning_host_direction_code = fields.scanning_host_direction_code,
      direction_unmapped_code = fields.direction_unmapped_code,
      direction_label = fields.direction_label,
    } in
    with_owner declaration {
      cardinality = "scalar",
      fields = selected,
      not_together = [["scanning_host_direction_code", "direction_unmapped_code"]],
      dependent_values = [requirement],
    },
}
