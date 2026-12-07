# A reported location is scoped to the Proxy relay that supplied it.
let reuse = import "../ecs-reuse.ncl" in
let path = "ecspect.proxy_location" in
let root = "related.%{path}" in
let scalar = {cardinality = "scalar"} in
let text_members = {
  city = "city_name", continent = "continent_name", country = "country_iso_code",
  postal_code = "postal_code", region = "region_iso_code",
  desc = "description", geohash = "geohash", isp = "isp_name", provider = "provider",
} in
let derived = ["city_name", "continent_name", "country_iso_code", "postal_code", "region_iso_code", "location"] in
let own = ["description", "geohash", "isp_name", "provider", "latitude_decimal", "longitude_decimal"] in
let source_anchors = ["city","country","postal_code","region"] in
let to_target = fun name => std.record.get name text_members in
let body = scalar & {
  fields = std.array.fold_left (fun fields name => fields & {"%{name}" = scalar})
    {
      is_on_premises = scalar,
      location = scalar,
      latitude_decimal = scalar & {lexical = "json_number"},
      longitude_decimal = scalar & {lexical = "json_number"},
    }
    (std.record.values text_members),
  any_of = std.array.map (fun member => [to_target member]) source_anchors,
  not_together = [
    ["location", "latitude_decimal"], ["location", "longitude_decimal"], ["latitude_decimal", "longitude_decimal"],
  ],
} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let forbid = fun branch =>
  let paths = if std.record.has_field "forbidden" branch then branch.forbidden else [] in
  replace "forbidden" (paths @ [path]) branch in
{
  projection = {text = text_members, anchors = source_anchors},
  placements = std.array.fold_left (fun rows member => rows & {
    "%{root}.%{member}" = {
      source = "threat.indicator.geo.%{member}", entity = "proxy_location", role = "target",
    },
  }) {} derived,
  authority = {
    name = "proxy_location_report",
    instantiated_as = "proxy_location",
    roles = ["target"],
    state_graph = false,
    fields = std.array.map (fun member => reuse "%{root}.%{member}" "threat.indicator.geo.%{member}") derived
      @ std.array.map (fun member => {path = "%{root}.%{member}", type = "keyword"}) own
      @ [{path = "%{root}.is_on_premises", type = "boolean"}],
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
