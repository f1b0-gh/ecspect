# A reported server name is separate from the independent address witness.
let name_path = "ecspect.proxy.reported_name" in
let scalar = {cardinality = "scalar"} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let get = fun key record fallback =>
  if std.record.has_field key record then std.record.get key record else fallback in
let deny = fun branch =>
  replace "forbidden" (get "forbidden" branch [] @ [name_path]) branch in
{
  authority = fun original => replace "fields" (original.fields @ [{
    path = "related.%{name_path}", type = "keyword",
    description = "Server name reported by the Proxy whose address is witnessed by a native endpoint.",
  }]) original,
  schema = fun original =>
    let blocks = original.fields.related in
    let field = {"%{name_path}" = scalar} in
    let outer = blocks.variant in
    let address = outer.cases.proxy_address in
    let refined = std.array.map (fun entry =>
      if entry.field == "ecspect.proxy.layout" then
        replace "cases" (std.record.map (fun name branch =>
          if name == "native_endpoint" then branch else deny branch) entry.cases) entry
      else entry) blocks.value_variants in
    let inner = address.variant in
    let allowed = replace "native_endpoint"
      (replace "fields" (get "fields" inner.cases.native_endpoint {} & field) inner.cases.native_endpoint)
      inner.cases in
    let address = replace "variant" (replace "cases" allowed inner) address in
    let cases = std.record.map (fun role branch =>
      if role == "proxy_address" then address else deny branch) outer.cases in
    let tagged = replace "cases" cases outer in
    let tagged = if std.record.has_field "untagged" tagged
      then replace "untagged" (deny tagged.untagged) tagged else tagged in
    let blocks = replace "variant" tagged
      (replace "value_variants" refined (replace "fields" (blocks.fields & field) blocks)) in
    replace "fields" (replace "related" blocks original.fields) original,
}
