# Use the sibling canonical name as the independent witness for the UID.
let legacy = import "actor_application_uid.ncl" in
let prototype = std.array.at 0 legacy.rules in
let name_witness = std.array.at 0 prototype.reference_route.identity in
legacy & {
  id | force = "ocsf.api_activity.actor_structured_application_uid",
  rules | force = [prototype & {
    source_descend | force = ["application"],
    source_object | force = "application",
    source_value_field | force = "uid",
    reference_route = {
      source_identity | force = "selected_child_object",
      identity | force = [name_witness & {source_field | force = "name"}],
    },
    meaning | force = "Preserve the canonical actor application UID on the original actor's originating service with an independent name from the same application object.",
  }],
}
