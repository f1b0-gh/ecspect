# Exercise the canonical child on the same explicitly bound origin service.
let legacy = import "api_activity_actor_application_name.ncl" in
let prototype = std.array.at 0 legacy.rules in
let uid = std.array.at 0 prototype.reference_route.identity in
legacy & {
  id | force = "ocsf.api_activity.actor_structured_application_name",
  rules | force = [prototype & {
    source_descend | force = ["application"],
    source_object | force = "application",
    source_value_field | force = "name",
    reference_route = {
      source_identity | force = "selected_child_object",
      identity | force = [uid & {source_field | force = "uid"}],
    },
    meaning | force = "Preserve the canonical actor application name on the original actor's originating service with an independent UID from the same application object.",
  }],
}
