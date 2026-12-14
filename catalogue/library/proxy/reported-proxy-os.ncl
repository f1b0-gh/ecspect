# The OS reported on a Proxy belongs to that relay occurrence.
let reuse = import "../ecs-reuse.ncl" in
let donor = import "../../objects/extensions/host_os_observation/main.ncl" in
let path = "ecspect.proxy_os" in
let root = "related.%{path}" in
let native = ["name", "kernel", "version"] in
let type_codes = [0,100,101,200,201,300,301,302,400,401,402,99] in
let text_members = {
  name = "name", version = "version", kernel_release = "kernel",
  build = "build", country = "country", cpe_name = "cpe_name", edition = "edition",
  lang = "language", sp_name = "service_pack", type = "type_label",
} in
let numeric_members = {cpu_bits = "address_bits", sp_ver = "service_pack_version"} in
let scalar = {cardinality = "scalar"} in
let text_fields = std.array.fold_left (fun fields name => fields & {"%{name}" = scalar})
  {} (std.array.filter (fun name => name != "name") (std.record.values text_members)) in
let numeric_fields = std.array.fold_left (fun fields name => fields & {
  "%{name}" = scalar, "%{name}_decimal" = scalar & {lexical = "integer_decimal"},
}) {} (std.record.values numeric_members) in
let body = scalar & {
  fields = text_fields & numeric_fields & {
    name = scalar & {required = true},
    type_code = scalar & {required = true, allowed_values = type_codes},
  },
  not_together = std.array.map (fun name => [name, "%{name}_decimal"]) (std.record.values numeric_members),
} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let forbid = fun branch =>
  let paths = if std.record.has_field "forbidden" branch then branch.forbidden else [] in
  replace "forbidden" (paths @ [path]) branch in
let rebase = fun field => replace "path"
  (std.string.replace "ecspect.target.host_observation.os" root field.path) field in
let inherited_paths = std.array.map (fun field => "ecspect.target.host_observation.os.%{field}")
  ((std.array.filter (fun field => !(std.array.elem field native)) (std.record.values text_members))
    @ (std.array.flat_map (fun name => [name, "%{name}_decimal"]) (std.record.values numeric_members))) in
{
  projection = {text = text_members, integers = numeric_members, codes = type_codes},
  placements = std.array.fold_left (fun rows member => rows & {
    "%{root}.%{member}" = {source = "host.os.%{member}", entity = "proxy_os", role = "target"},
  }) {} native,
  authority = {
    name = "proxy_os_observation",
    instantiated_as = "proxy_os",
    roles = ["target"],
    state_graph = false,
    fields = std.array.map (fun member => reuse "%{root}.%{member}" "host.os.%{member}") native
      @ std.array.map rebase (std.array.filter (fun field => std.array.elem field.path inherited_paths) donor.fields)
      @ [{path = "%{root}.type_code", type = "long",
          description = "Operating system type code reported for this Proxy relay."}],
  },
  schema = fun original =>
    let related = original.fields.related in
    let variant = related.variant in
    let cases = std.record.map (fun role branch =>
      if role == "proxy_address" then branch else forbid branch) variant.cases in
    let tagged = replace "cases" cases variant in
    let scoped = if std.record.has_field "untagged" tagged
      then replace "untagged" (forbid tagged.untagged) tagged else tagged in
    let fields = related.fields & {"%{path}" = body} in
    let relay = replace "variant" scoped (replace "fields" fields related) in
    replace "fields" (replace "related" relay original.fields) original,
}
