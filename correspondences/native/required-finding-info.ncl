# Construct a primary Finding only in a context without an existing entity.
# The retained class binding supplies the Finding subtype, including on fallback routes.
fun donor =>
let class = donor.source.class in
{
  format_version = donor.format_version,
  id = "ocsf.%{class}.reported_finding_info",
  source = donor.source,
  routes = std.array.map (fun route =>
    if std.record.has_field "context" route
    then let retained = std.array.filter (fun condition =>
      !(condition.path == "entity.sub_type" && condition.predicate == "text_equals" && condition.value == class)
    ) route.context in
    let rest = std.record.remove "context" route in
    if std.array.length retained == 0 then rest else rest & {context = retained}
    else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_primary_finding_info",
    meaning = "Project the required Finding Info UID to the primary native Finding selected by the pinned source class. Refuse an already occupied entity and report unconverted source members.",
    records = {
      source_path = ["finding_info"],
      source_object = "finding_info",
      require_source = true,
      target_collection = "entity",
      target_shape = "scalar",
      scope = ["sub_type", class],
      fields = [{source = "uid", target = "id"}],
      linked_records = [],
    },
  },
}
