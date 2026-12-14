# Share the qualified activity routes and independent IdP identity witnesses.
let seed = import "../native/cloud_resources_inventory_sso_endpoints.ncl" in
let selected = std.array.filter (fun rule => rule.association_id == "login") seed.rules in
fun role => {
  format_version = seed.format_version,
  id = "ocsf.cloud_resources_inventory_info.%{role}_provider",
  source = seed.source,
  routes = seed.routes,
  rules = std.array.map (fun rule => {
    operation = rule.operation,
    association_id = "provider",
    source_field = rule.source_field,
    source_descend = [role],
    source_object = role,
    source_value_field = "vendor_name",
    target_path = "organization.name",
    target_object = "objects/native/organization",
    target_kind = "keyword",
    target_encoding = "scalar",
    target_validation = "supplied_context",
    witnesses = [],
    reference_route = {
      anchor = rule.reference_route.anchor,
      identity = rule.reference_route.identity,
      links = [
        {binding = "inventory_idp_%{role}_ref", reference = "%{role}_ref",
         owner = "event.ecspect.identity_configuration", scope = ["context", role]},
        {binding = "identity_configuration_provider", reference = "provider_name_ref",
         owner = "organization", field = "name"},
      ],
    },
    meaning = "Preserve the reported vendor/service-provider name implementing the %{role} configuration in the explicitly referenced organization, in its identity_configuration_provider role. Follow the IdP configuration reference and provider_name_ref; never infer ownership from name equality or array order. Require at least one IdP UID/name and exact agreement of every supplied identity when the source configuration exists. Preserve whitespace, empty text and original input. Reject null, non-text, conflicts, wrong roles and invalid references atomically. Missing optional configuration with no destination is a no-op, not validation of the entire IdP. Do not infer IdP identity, reporting product or event success. Conditional partial projection only.",
  }) selected,
}
