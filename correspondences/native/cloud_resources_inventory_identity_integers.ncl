# Exact reported SSO durations and SCIM request limit, with independent owner identity.
let field = fun role => fun source => fun target => fun semantics => {
  operation = "object_signed_integer_or_decimal",
  association_id = "%{role}_%{source}",
  source_field = "idp",
  source_descend = [role],
  source_object = role,
  source_value_field = source,
  target_path = "event.ecspect.identity_configuration.%{target}",
  target_object = "objects/extensions/identity_configuration",
  target_decimal_path = "event.ecspect.identity_configuration.%{target}_decimal",
  max_decimal_bytes = 32766,
  reference_route = {
    anchor = "ecspect.target.idp_source",
    owner_field = target,
    links = [{
      binding = "inventory_idp_%{role}_ref",
      reference = "%{role}_ref",
      owner = "event.ecspect.identity_configuration",
      scope = ["context", role],
    }],
    identity = [
      {
        source_field = "uid",
        links = [{
          binding = "inventory_idp_target_service_uid_ref",
          reference = "uid_ref", owner = "service.target", field = "id",
        }],
      },
      {
        source_field = "name",
        links = [{
          binding = "inventory_idp_target_service_name_ref",
          reference = "name_ref", owner = "service.target", field = "name",
        }],
      },
    ],
  },
  meaning = "%{semantics} Preserve the reported exact signed integer in the explicitly referenced %{role} configuration. Use the native long when it fits signed 64-bit, otherwise bounded exact decimal text, never both. Preserve optional absence and original input; do not coerce strings, fractions, null or booleans. Require at least one IdP UID/name and exact agreement of every supplied identity. Reject conflicting or source-less destinations, wrong roles and invalid references atomically. Conditional partial projection only; no execution or success inferred.",
} in
{
  format_version = 1,
  id = "ocsf.cloud_resources_inventory_info.identity_configuration_integers",
  source = {
    class = "cloud_resources_inventory_info",
    class_uid = 5023,
    version = "1.9.0",
    nickel_sha256 = "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee",
  },
  routes = [
    {source_activities = [1], context_action = "log",
      target = {kind = "state", definition = "states/cloud_resource_inventory"}},
    {source_activities = [2], context_action = "collect",
      target = {kind = "state", definition = "states/cloud_resource_inventory"}},
    {source_activities = [0, 99],
      target = {kind = "record", definition = "records/unclassified"}},
  ],
  rules = [
    field "sso" "duration_mins" "duration_minutes" "Reported session duration in minutes before reauthentication; no scaling.",
    field "sso" "idle_timeout" "idle_timeout_minutes" "Reported allowed inactivity in minutes before SSO expiration; no scaling.",
    field "scim" "rate_limit" "rate_limit" "Reported maximum requests within the producer's unspecified time frame; no per-second rate inferred.",
  ],
}
