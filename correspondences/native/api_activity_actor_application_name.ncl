# Keep the pinned API source and activity partition shared with the maintained routes.
let api = import "./api_activity_count.ncl" in
let application_link = {
  binding = "actor_application_ref",
  reference = "application_ref",
  owner = "event.ecspect.application_observation",
  select_alternative = true,
} in
{
  format_version = 1,
  id = "ocsf.api_activity.actor_application_name",
  source = api.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then
      (std.record.remove "target" route) & {
        target = (std.record.remove "profiles" route.target) & {
          profiles = std.array.concat route.target.profiles ["profiles/cloud/api_source_context"],
        },
      }
    else route
  ) api.routes,
  rules = [{
    operation = "object_text",
    source_field = "actor",
    source_descend = [],
    source_object = "actor",
    source_value_field = "app_name",
    target_path = "service.origin.name",
    target_object = "objects/native/origin_service",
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
      links = [application_link, {
        binding = "application_origin_owner",
        reference = "native_ref",
        owner = "service.origin",
      }],
      owner_field = "name",
      identity = [{
        source_field = "app_uid",
        links = [application_link, {
          binding = "application_uid_ref",
          reference = "uid_ref",
          owner = "service.origin",
          field = "id",
          select_alternative = true,
        }],
      }],
      source_text_agreements = [
        {left = ["app_uid"], right = ["application", "uid"]},
        {left = ["app_name"], right = ["application", "name"]},
      ],
    },
    meaning = "Preserve the producer-reported legacy actor.app_name as the exact name of the client application or service initiating this API activity. The original event actor_observation_ref must select exactly the actor occurrence paired with the source. That independently supplied actor observation must explicitly reference an application observation in the origin-service role; its client UID must match a supplied nonblank actor.app_uid. Matching a name or using array position never establishes ownership. Preserve the observed API service and all unrelated clients. Supplied canonical application.uid/name companions must agree with their legacy counterparts and have the declared scalar text shape; an absent companion remains absent. Do not infer process identity, an invoked service, authentication, outcome or a primary service role. Missing legacy name stays absent, including when only a canonical name is supplied; null, wrong shape, contradictory context and invalid references refuse atomically. Unknown/Other activities retain their explicit action and normalization gap. This conditional name projection does not convert app_uid, invoked_by, canonical-only names or the complete source actor.",
  }],
}
