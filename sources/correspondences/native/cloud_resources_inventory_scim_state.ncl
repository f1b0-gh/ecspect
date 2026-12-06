let donor = import "cloud_resources_inventory_scim_text.ncl" in
let field_donor = std.array.first donor.rules in
let owner = "event.ecspect.identity_configuration" in
let route = fun leaf =>
  (std.record.remove "owner_field" field_donor.reference_route) & {owner_field = leaf}
in
let source = {
  source_field = "idp", source_descend = ["scim"], source_object = "scim",
  target_object = field_donor.target_object,
} in
let temporal = fun name => source & {
  operation = "object_preserved_timestamp_pair",
  association_id = name,
  source_value_field = name,
  source_datetime_field = "%{name}_dt",
  target_path = "%{owner}.%{name}_millis",
  target_datetime_path = "%{owner}.%{name}_dt",
  reference_route = route "%{name}_millis",
  meaning = "Preserve each supplied SCIM %{name} representation on the configuration explicitly referenced by the independently witnessed IdP. If both representations exist, require agreement on the exact instant.",
} in
let enum_rule = fun concept native_leaf labels => source & {
  operation = "object_paired_enumeration",
  association_id = concept,
  source_id_field = "%{concept}_id",
  source_label_field = concept,
  target_path = "%{owner}.%{native_leaf}",
  target_label_path = "%{owner}.%{native_leaf}_label",
  target_unmapped_path = "%{owner}.unmapped_%{native_leaf}_code",
  reference_route = route native_leaf,
  target_validation = "supplied_context",
  label_policy = "preserve_reported",
  allow_label_without_id = true,
  witnesses = [],
  require_other_label = true,
  known_values = std.array.generate (fun index =>
    {source_id = index + 1, target_value = std.array.at index labels}) (std.array.length labels),
  meaning = "Preserve the SCIM %{concept} on its exact configuration. Map known source IDs, retain Unknown and Other separately, and keep supplied label text.",
} in
let json_rule = fun name leaf => source & {
  operation = "object_text",
  association_id = name,
  source_value_field = name,
  source_encoding = {kind = "json_value", max_bytes = 65536},
  target_path = "%{owner}.%{leaf}",
  target_kind = "keyword",
  target_encoding = "scalar",
  target_validation = "supplied_context",
  reference_route = route leaf,
  witnesses = [],
  meaning = "Preserve the exact reported SCIM %{name} JSON value on the configuration independently selected through scim_ref. Retain numeric precision and array order.",
} in
{
  format_version = donor.format_version,
  id = "ocsf.cloud_resources_inventory_info.scim_state",
  source = donor.source,
  routes = donor.routes,
  rules = (std.array.map temporal ["created_time", "modified_time", "last_run_time"]) @ [
    enum_rule "auth_protocol" "auth_protocol"
      ["ntlm", "kerberos", "digest", "openid", "saml", "oauth2", "pap", "chap", "eap", "radius", "basic", "ldap"],
    enum_rule "state" "state" ["pending", "active", "failed", "deleted"],
    json_rule "scim_group_schema" "group_schema_json",
    json_rule "scim_user_schema" "user_schema_json",
  ],
}
