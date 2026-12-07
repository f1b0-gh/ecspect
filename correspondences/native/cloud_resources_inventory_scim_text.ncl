# Conditional partial SCIM projection; IdP identity and configuration ownership are explicit.
let field = fun source => fun target => {
  operation = "object_text",
  association_id = source,
  source_field = "idp",
  source_descend = ["scim"],
  source_object = "scim",
  source_value_field = source,
  target_path = "event.ecspect.identity_configuration.%{target}",
  target_object = "objects/extensions/identity_configuration",
  target_kind = "keyword",
  target_encoding = "scalar",
  target_validation = "supplied_context",
  witnesses = [],
  reference_route = {
    anchor = "ecspect.target.idp_source",
    owner_field = target,
    links = [{
      binding = "inventory_idp_scim_ref",
      reference = "scim_ref",
      owner = "event.ecspect.identity_configuration",
      scope = ["context", "scim"],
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
  meaning = "Preserve the producer-reported SCIM %{source} verbatim in the explicitly referenced SCIM configuration. Require at least one IdP UID/name and exact agreement of all supplied identities. Keep occurrences separate; do not infer ownership from position, vendor or matching text. Protocol/version text is not inferred to be an authentication protocol or parsed as a number. An error message is source text, not proof of failure of the enclosing event. Missing values stay absent; null, conflicting context and invalid references refuse publication. Conditional partial projection only.",
} in
{
  format_version = 1,
  id = "ocsf.cloud_resources_inventory_info.scim_text",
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
  rules = [field "protocol_name" "protocol_name", field "error_message" "error_message", field "version" "protocol_version"],
}
