let client_name = import "./api_activity_actor_application_name.ncl" in
let original = (std.array.at 0 client_name.rules).reference_route in
{
  format_version = 1,
  id = "ocsf.api_activity.actor_invoking_service",
  source = client_name.source,
  routes = client_name.routes,
  rules = [{
    operation = "object_text",
    source_field = "actor",
    source_descend = [],
    source_object = "actor",
    source_value_field = "invoked_by",
    target_path = "service.origin.name",
    target_object = "objects/native/origin_service",
    target_kind = "keyword",
    target_encoding = "scalar",
    target_validation = "supplied_context",
    association_id = "actor_invoker",
    witnesses = [],
    reference_route = {
      source_identity = original.source_identity,
      anchor = original.anchor,
      anchor_reference = original.anchor_reference,
      links = [{
        binding = "actor_invoked_by",
        reference = "invoked_by_ref",
        owner = "service.origin",
        field = "name",
      }],
      identity = original.identity,
      source_text_agreements = original.source_text_agreements,
    },
    meaning = "Preserve the reported actor.invoked_by name on the origin service selected by the original event's actor and invocation reference. Require the independently matching nonblank client application UID for that actor and agreement of any supplied canonical application companions. Preserve the API service, client application and every other origin service. The target pointer is the authority for the invoking occurrence even when another origin service has the same name. A missing or conflicting witness or a conflicting target name refuses the atomic conversion. This projection covers the invoking service name under the established origin role.",
  }],
}
