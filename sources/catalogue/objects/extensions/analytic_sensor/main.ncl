let sensor = import "main.before-reported.ncl" in
let binding = "ecspect.target.analytic_sensor.native_binding" in
let updated = std.array.map (fun field =>
  if field.path == binding then
    (std.record.remove "allowed_values" field) & {allowed_values = field.allowed_values @ ["reported"]}
  else field
) sensor.fields in
(std.record.remove "fields" sensor) & {
  fields = updated @ [
    {path = "ecspect.target.analytic_sensor.reported_name", type = "keyword"},
    {path = "ecspect.target.analytic_sensor.reported_uid", type = "keyword"},
    {path = "ecspect.target.analytic_sensor.reported_uid_numeric", type = "long"},
  ],
}
