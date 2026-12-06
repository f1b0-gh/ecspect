# Keep ordered structured tags on the application selected by the original actor.
let legacy = import "api_activity_actor_application_name.ncl" in
let route = (std.array.at 0 legacy.rules).reference_route in
let uid = std.array.at 0 route.identity in
{
  format_version = legacy.format_version,
  id = "ocsf.api_activity.actor_structured_application_tags",
  source = legacy.source,
  routes = legacy.routes,
  rules = [],
  anchored_record_groups = [{
    id = "actor_application_tags",
    source_path = "actor.application",
    source_object = "application",
    source_identity = "uid",
    source_collection = "tags",
    source_record = "key_value_object",
    anchor = "event.ecspect.application_observation",
    identity_link = std.array.at 1 uid.links,
    original_context = {
      source_owner = route.anchor,
      source_reference = route.anchor_reference,
      owner_link = (std.array.at 0 route.links) & {scope = ["native_scope", "origin"]},
      owner_field = "native_scope",
    },
    target_collection = "tags",
    fields = [
      {source = "name", target = "key"},
      {source = "value", target = "value"},
      {source = "values", target = "values", source_encoding = {kind = "text_array"}},
    ],
    meaning = "Preserve the ordered tags of the actor's application, including repeated keys and the supplied scalar and array values. Select the original actor's application observation and require its independently referenced service UID to match the source application UID.",
  }],
}
