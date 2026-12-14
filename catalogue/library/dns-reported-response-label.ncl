let replace = fun name value record => std.record.remove name record & {"%{name}" = value} in
let event_layout = fun name => name == "event" || name == "event_flags" in
let protect = fun name body =>
  if event_layout name then body else
  let present = std.record.has_field "forbidden" body in
  let existing = if present then body.forbidden else [] in
  let remaining = if present then std.record.remove "forbidden" body else body in
  remaining & {forbidden = existing @ ["response_code_label"]} in
fun declaration =>
  let original = declaration.schema in
  let dns = original.fields.dns in
  let hdr = dns.fields."ecspect.header" in
  let cases = std.record.map protect hdr.variant.cases in
  let variant = replace "cases" cases hdr.variant in
  let updated = hdr |> replace "fields" (hdr.fields & {response_code_label = {cardinality = "scalar"}})
    |> replace "variant" variant in
  let dns_fields = replace "ecspect.header" updated dns.fields in
  let schema_fields = replace "dns" (replace "fields" dns_fields dns) original.fields in
  replace "schema" (replace "fields" schema_fields original) declaration
