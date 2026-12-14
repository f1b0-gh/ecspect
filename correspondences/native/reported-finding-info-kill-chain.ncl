# Keep the nested Finding Info phases under the independently identified Finding.
fun donor legacy =>
let class = donor.source.class in
let owner = "event.ecspect.finding_kill_chain" in
let shared = legacy.fresh_records.records in
let identity = {
  source_path = ["finding_info"],
  source_object = "finding_info",
  target_owner = "entity",
  when_present = ["finding_info.kill_chain"],
  witnesses = [{source_field = "uid", target_field = "id", comparison = "text", anchor = true}],
  meaning = "Require the original Finding Info UID to equal the original native primary Finding ID before appending phases.",
} in
{
  format_version = donor.format_version,
  id = "ocsf.%{class}.reported_finding_info_kill_chain",
  source = donor.source,
  routes = std.array.map (fun route =>
    let selection = if route.target.kind == "record" then
      {kind = "record", definition = "records/unclassified_finding"}
    else route.target in
    let has_context = std.record.has_field "context" route in
    let prior = if has_context then route.context else [] in
    let attrs = if has_context then std.record.remove "context" route else route in
    let with_subtype = if std.array.any (fun guard => guard.path == "entity.sub_type") prior then prior
      else prior @ [{path = "entity.sub_type", predicate = "text_equals", value = class}] in
    (std.record.remove "target" attrs) & {
      target = selection,
      context = with_subtype @ [{path = "%{owner}.finding_ref", predicate = "nonempty_text"}],
      source_identities = [identity],
    }
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_finding_info_kill_chain",
    meaning = "Append phases in source order to the Finding Info branch. Preserve reported labels and reserved phase codes, and retain any event-level phases independently.",
    records = (std.record.remove "source_path" (std.record.remove "target_collection" shared)) & {
      source_path = ["finding_info", "kill_chain"],
      target_collection = "%{owner}.finding_info",
    },
  },
}
