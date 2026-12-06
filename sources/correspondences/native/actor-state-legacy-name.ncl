let query = import "network_connection_query_count_connection_state.ncl" in
let application = {
  binding = "actor_legacy_application_ref",
  reference = "legacy_application_ref",
  owner = "entity.target",
} in
{
  format_version = 1,
  id = "ocsf.network_connection_query.actor_application_name",
  source = query.source,
  routes = query.routes,
  rules = [{
    operation = "object_text",
    source_field = "actor",
    source_descend = [],
    source_object = "actor",
    source_value_field = "app_name",
    target_path = "entity.target.name",
    target_object = "objects/native/resource",
    target_kind = "keyword",
    target_encoding = "scalar",
    target_validation = "supplied_context",
    association_id = "actor_application",
    witnesses = [],
    reference_route = {
      source_identity = "selected_object",
      anchor = "event.ecspect.actor_observation",
      anchor_reference = {
        binding = "event_actor_observation",
        source = "ecspect.target.event.actor_observation_ref",
      },
      links = [application],
      owner_field = "name",
      identity = [{
        source_field = "app_uid",
        links = [application & {
          binding | force = "actor_app_uid_ref",
          reference | force = "app_uid_ref",
          field = "id",
        }],
      }],
      source_text_agreements = [
        {left = ["app_uid"], right = ["application", "uid"]},
        {left = ["app_name"], right = ["application", "name"]},
      ],
    },
    meaning = "Preserve the reported client application name on the legacy application selected by the original actor, with independent exact application UID evidence.",
  }],
}
