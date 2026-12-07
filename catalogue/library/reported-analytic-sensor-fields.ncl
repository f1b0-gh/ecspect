# Keep the existing native sensor cases and admit the producer-reported occurrence.
let path = "ecspect.target.analytic_sensor" in
let put = fun field value record =>
  (std.record.remove field record) & {"%{field}" = value}
in
let reported_names = ["reported_name", "reported_uid", "reported_uid_numeric"] in
let reported_case = fun common => {
  fields = {
    layer = common.layer,
    unmapped_layer_code = common.unmapped_layer_code,
    reported_name = {cardinality = "scalar"},
    reported_uid = {cardinality = "scalar"},
    reported_uid_numeric = {cardinality = "scalar"},
  },
  any_of = [["layer"], ["unmapped_layer_code"]],
  not_together = [["layer", "unmapped_layer_code"]],
  dependent_any_of = {reported_uid_numeric = [["reported_uid"]]},
  forbidden = ["native_ref", "name_ref", "uid_ref", "uid_numeric_ref"],
} in
fun schema =>
  let base = schema.fields."%{path}" in
  let identities = {uid_ref = base.fields.uid_ref, name_ref = base.fields.name_ref} in
  let cases = std.record.map (fun _ case =>
    let restricted = if std.record.has_field "forbidden" case then case.forbidden else [] in
    let prior = if std.record.has_field "forbidden" case then std.record.remove "forbidden" case else case in
    let prior_fields = if std.record.has_field "fields" prior then prior.fields else {} in
    let other = if std.record.has_field "fields" prior then std.record.remove "fields" prior else prior in
    other & {
      fields = prior_fields & identities,
      any_of = base.any_of,
      forbidden = restricted @ reported_names,
    }
  ) base.variant.cases in
  let variant = put "cases" (cases & {reported = reported_case base.fields}) base.variant in
  let sensor = put "variant" variant (std.record.remove "any_of" base) in
  put "fields" (put path sensor schema.fields) schema
