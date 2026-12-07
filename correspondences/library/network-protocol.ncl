# Reuse the exact source identities and guarded activity routes. This function
# adds scalar ECS coverage; it does not infer a protocol or relax classification.
let target_profiles = {
  "events/network/network" = "profiles/network/network_protocol",
  "events/network/dns" = "profiles/network/network_protocol",
  "events/network/http" = "profiles/network/network_protocol",
  "events/data/content" = "profiles/data/network_protocol",
  "events/endpoint/file" = "profiles/endpoint/network_protocol",
} in
fun seed => {
  format_version = seed.format_version,
  id = "ocsf.%{seed.source.class}.network_protocol",
  source = seed.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then
      (std.record.remove "target" route) & {
        target = (std.record.remove "profiles" route.target) & {
          profiles = route.target.profiles @ [std.record.get route.target.definition target_profiles],
        },
      }
    else route
  ) seed.routes,
  rules = [{
    operation = "lowercase_string",
    source_field = "app_protocol_name",
    target_path = "network.protocol",
    verify_guarded_target = true,
    meaning = "The source reports an application-layer protocol name. Apply Unicode default lowercase as required by ECS network.protocol. Do not trim, alias HTTPS to HTTP, infer from ports or application names, or change any activity/context guard. Existing protocol context must agree exactly with the normalized source. Optional absence cannot justify an existing owned target. Null and non-string values are refused. Original spelling remains in the retained source. IANA membership and producer packet inspection are not verified by this partial projection.",
  }],
}
