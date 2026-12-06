# Reuse reviewed source/activity identities; command identifiers have their own profile.
fun {seed, conversion_id} => {
  format_version = seed.format_version,
  id = conversion_id,
  source = seed.source,
  routes = std.array.map (fun route =>
    (std.record.remove "target" route) & {
      target = if route.target.kind == "event" then
        (std.record.remove "profiles" route.target) & {
          profiles = ["profiles/response/remediation_command_context"],
        }
      else {kind = "record", definition = "records/remediation_command_unclassified"},
    }
  ) seed.routes,
  rules = import "remediation-command-rules.ncl",
}
