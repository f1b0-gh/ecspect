let root = fun protocol => "event.ecspect.%{protocol}" in
let key = fun member => "%{member}_label" in
let old_label = fun member => "unmapped.%{member}_label" in
let code = fun member => "unmapped.%{member}_code" in
let selected = fun body protocol => std.record.get (root protocol) body.fields in
let label = {cardinality = "scalar"} in
let replace_owner = fun declaration protocol owner =>
  let original = declaration.schema in
  let name = root protocol in
  let before = original.fields in
  let remaining = if std.record.has_field name before then std.record.remove name before else before in
  std.record.remove "schema" declaration & {
    schema = std.record.remove "fields" original & {fields = remaining & {"%{name}" = owner}},
  } in
{
  add_label = fun protocol member declaration =>
    let original = selected declaration.schema protocol in
    let extended = original.fields & {"%{key member}" = label} in
    let constraints = original.not_together @ [[key member, old_label member]] in
    let owner = std.record.remove "fields" original |> std.record.remove "not_together" in
    replace_owner declaration protocol (owner & {fields = extended, not_together = constraints}),
  fallback = fun protocol member component declaration =>
    let donor = selected component protocol in
    let carriers = {
      "%{member}" = std.record.get member donor.fields,
      "%{key member}" = label,
      "%{code member}" = std.record.get (code member) donor.fields,
    } in
    replace_owner declaration protocol {
      cardinality = "scalar",
      fields = carriers,
      not_together = [[member, code member]],
      dependent_values = [{field = code member, equals = 99, any_of = [[key member]]}],
    },
}
