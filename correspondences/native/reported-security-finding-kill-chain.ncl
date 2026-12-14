# Append only to an independently identified Finding. The legacy event-level
# phases and the separate Finding Info phases retain their own occurrences.
fun donor =>
let owner = "event.ecspect.finding_kill_chain" in
let witness = {predicate = "nonempty_text", path = "%{owner}.finding_ref"} in
let kinds = [
  "reconnaissance", "weaponization", "delivery", "exploitation",
  "installation", "command_and_control", "actions_on_objectives",
] in
{
  format_version = 1,
  id = "ocsf.security_finding.reported_kill_chain",
  source = donor.source,
  routes = std.array.map (fun route =>
    let subtype = {predicate = "text_equals", path = "entity.sub_type", value = "security_finding"} in
    let native = if route.target.kind == "record" then
      {kind = "record", definition = "records/unclassified_finding"}
    else route.target in
    {
      source_activities = route.source_activities,
      target = native,
      context = [subtype, witness],
    }
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_security_finding_kill_chain",
    meaning = "Keep each event-level Kill Chain phase in source order under the independently referenced legacy Security Finding. Preserve original labels and reserved Unknown and Other codes.",
    records = {
      source_path = ["kill_chain"],
      source_object = "kill_chain_phase",
      target_collection = "%{owner}.security_event",
      fields = [],
      enumerations = [{
        source = "phase_id",
        source_label = "phase",
        target = "phase",
        target_label = "phase_label",
        target_unmapped = "unmapped_phase_code",
        require_other_label = false,
        label_policy = "preserve_reported",
        known_values = std.array.map_with_index (fun index value =>
          {source_id = index + 1, target_value = value}) kinds,
      }],
      linked_records = [],
    },
  },
}
