# Retain each reported legacy CIS control on the original Security Finding.
fun donor =>
let destination = "event.ecspect.finding_context.control_refs" in
{
  format_version = donor.format_version,
  id = "ocsf.security_finding.reported_cis_csc",
  source = donor.source,
  routes = std.array.map (fun route =>
    let selection = if route.target.kind == "record" then
      {kind = "record", definition = "records/unclassified_finding"}
    else route.target in
    {
      source_activities = route.source_activities,
      target = selection,
      context = [{path = "entity.sub_type", predicate = "text_equals", value = "security_finding"}],
    }
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_cis_csc",
    meaning = "Preserve the legacy reported CIS security control names and their optional versions in source order. Attach each occurrence to the selected Security Finding through its named control list. Preserve duplicates and leave existing benchmark and remediation controls attached to their original owners.",
    records = {
      source_path = ["cis_csc"],
      source_object = "cis_csc",
      target_collection = "entity.target",
      scope = ["ecspect.context.role", "cis_control"],
      root_reference_list = {
        binding = "finding_reported_controls",
        field = destination,
      },
      fields = [
        {source = "control", target = "name"},
        {source = "version", target = "ecspect.cis_control.version"},
      ],
      linked_records = [],
    },
  },
}
