let client_name = import "./api_activity_actor_application_name.ncl" in
let original = (std.array.at 0 client_name.rules).reference_route in
let application_link = std.array.at 0 original.links in
{
  format_version = 1,
  id = "ocsf.api_activity.actor_application_uid",
  source = client_name.source,
  routes = client_name.routes,
  rules = [{
    operation = "object_text",
    source_field = "actor",
    source_descend = [],
    source_object = "actor",
    source_value_field = "app_uid",
    target_path = "service.origin.id",
    target_object = "objects/native/origin_service",
    target_kind = "keyword",
    target_encoding = "scalar",
    target_validation = "supplied_context",
    association_id = "actor_application",
    witnesses = [],
    reference_route = {
      source_identity = original.source_identity,
      anchor = original.anchor,
      anchor_reference = original.anchor_reference,
      links = original.links,
      owner_field = "id",
      identity = [{
        source_field = "app_name",
        links = [application_link, {
          binding = "application_name_ref",
          reference = "name_ref",
          owner = "service.origin",
          field = "name",
          select_alternative = true,
        }],
      }],
      source_text_agreements = original.source_text_agreements,
    },
    meaning = "Preserve the exact reported actor.app_uid as the client application or service identifier on the origin service selected by the original event's actor and application references. Require an independent nonblank actor.app_name matching the referenced name on that same client occurrence and require supplied canonical companions to agree. Preserve the observed API service, other client occurrences and explicit action. This projection covers only the reported legacy client UID under the established origin role.",
  }],
}
