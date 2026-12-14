# Partial projection: the caller supplies the IdP identity and SSO role references.
# URL occurrences can be in any order; their positions are never inferred.
let endpoint = fun role => {
  operation = "object_text",
  association_id = role,
  source_field = "idp",
  source_descend = ["sso"],
  source_object = "sso",
  source_value_field = "%{role}_endpoint",
  target_path = "url.full",
  target_object = "objects/native/url",
  target_kind = "wildcard",
  target_encoding = "scalar",
  target_validation = "supplied_context",
  witnesses = [],
  reference_route = {
    anchor = "ecspect.target.idp_source",
    links = [
      {
        binding = "inventory_idp_sso_ref",
        reference = "sso_ref",
        owner = "event.ecspect.identity_configuration",
        scope = ["context", "sso"],
      },
      {
        binding = "identity_configuration_%{role}_endpoint_ref",
        reference = "%{role}_endpoint_ref",
        owner = "url",
        field = "full",
      },
    ],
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
  meaning = "Preserve the producer-reported %{role} endpoint of the explicitly associated IdP SSO configuration. Require at least one IdP UID/name and equality of all supplied identity facts; follow the exact native role references. Never infer URL ownership from position, URL text, vendor or an SSO resource name. Unrelated URL occurrences remain untouched. Unknown/Other remain unclassified with an explicit normalization gap. This is a conditional partial projection, not conformity of the whole source.",
} in
{
  format_version = 1,
  id = "ocsf.cloud_resources_inventory_info.sso_endpoints",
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
  rules = [endpoint "login", endpoint "logout", endpoint "metadata"],
}
