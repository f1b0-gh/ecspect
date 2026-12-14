fun donor =>
let owner = "event.ecspect.sbom_source_context" in
let selected_routes = std.array.map (fun route =>
  let selection = if route.target.kind == "record" then
    {kind = "record", definition = "records/software_sbom_source_roots"}
  else route.target in
  std.record.remove "target" route & {
    target = selection,
    context = [{predicate = "nonempty_text", path = "%{owner}.package_ref"}],
  }
) donor.routes in
{
  format_version = donor.format_version,
  id = "ocsf.software_info.reported_sbom_component_names",
  source = donor.source,
  routes = selected_routes,
  rules = [],
  fresh_records = {
    id = "reported_sbom_component_names",
    meaning = "Preserve the reported name and version of each SBOM component in source order. Attach each new occurrence to the independently identified primary SBOM. The source name and version do not establish identity across component occurrences or supply other package metadata.",
    records = {
      source_path = ["sbom", "software_components"],
      source_object = "software_component",
      target_collection = "package",
      scope = ["ecspect.component.role", "component"],
      fields = [
        {source = "name", target = "name"},
        {source = "version", target = "version"},
      ],
      root_reference_list = {
        binding = "primary_sbom_source_components",
        field = "%{owner}.component_refs",
      },
      linked_records = [],
    },
  },
}
