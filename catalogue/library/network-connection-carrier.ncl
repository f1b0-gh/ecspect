# Give connection references a declared network owner without weakening old leaves.
let native = (import "../events/network/network/network/endpoints.ncl").fields.network in
fun body =>
let original = body.fields in
let is_child = fun name => std.string.is_match "^network[.]" name in
let names = std.array.filter is_child (std.record.fields original) in
let children = std.record.from_array (std.array.map (fun name => {
  field = std.string.substring 8 (std.string.length name) name,
  value = std.record.get name original,
}) names) in
let carrier = if std.record.has_field "network" original then original.network else native in
let inherited = std.record.filter (fun name _ => !(std.record.has_field name children)) carrier.fields in
let requires_parent = std.array.any (fun name =>
  let child = std.record.get name original in
  std.record.has_field "required" child && child.required
) names in
let selected_carrier = (std.record.remove "fields" carrier) & {fields = inherited & children} in
let selected = if requires_parent then
  (if std.record.has_field "required" selected_carrier then std.record.remove "required" selected_carrier else selected_carrier) & {required=true}
  else selected_carrier in
let remaining = std.record.filter (fun name _ => !(is_child name)) original in
(std.record.remove "fields" body) & {
  fields = (if std.record.has_field "network" remaining then std.record.remove "network" remaining else remaining) & {network=selected},
}
