# Construct reported original owners through the existing fresh record and list binding.
let content_donor = import "web_resources_activity_count.ncl" in
let access_donor = import "web_resource_access_activity_count.ncl" in
let context = "event.ecspect.web_resources" in
let original_binding = "web_resources_reported_original" in
let reserved = fun class => "records/%{class}_source_roots" in
let layout = {path = "%{context}.layout", predicate = "text_equals", value = "reported"} in
let map_routes = fun donor => std.array.map (fun route =>
  if route.target.kind == "record" then route & {
    context = [layout],
    target.definition | force = reserved donor.source.class,
  } else route & {context = [layout]}
) donor.routes in
let group = fun donor => {
  format_version = 1,
  id = "ocsf.%{donor.source.class}.reported_web_resource_original",
  source = donor.source,
  routes = map_routes donor,
  rules = [],
  fresh_records = {
    id = "reported_web_resource_original",
    meaning = "Preserve ordered original web resource occurrences and their reported owner facts. Other source members remain visible in the conversion report.",
    records = {
      source_path = ["web_resources"],
      source_object = "web_resource",
      target_collection = "entity.target",
      scope = ["ecspect.context.role", "web_resource"],
      fields = [
        {source = "name", target = "name"},
        {source = "type", target = "sub_type"},
        {source = "desc", target = "ecspect.resource.description"},
        {source = "labels", target = "ecspect.resource.labels", source_encoding = {kind = "text_array"}},
        {source = "uid_alt", target = "raw.uid_alt"},
        {source = "data", target = "ecspect.resource.data_json",
         source_encoding = {kind = "json_value", max_bytes = 65536}},
      ],
      identity = {kind = "separate", target = "raw.uid", numeric_target = "raw.uid_numeric"},
      linked_records = [],
      root_reference_list = {binding = original_binding, field = "%{context}.original_refs"},
    },
  },
} in
{content = group content_donor, access = group access_donor}
