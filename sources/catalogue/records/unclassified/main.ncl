(import "../../library/original-syslog-facility.ncl") (
(import "../../library/process-container-privilege.ncl") (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let prior = import "before-reported-vulnerabilities.ncl" in
(std.record.remove "schema" prior) & {
  schema = (import "../../library/reported-vulnerability-schema.ncl") prior.schema,
}
) in
let schema_json = import "../../library/scim-exact-schema-json.ncl" in
(std.record.remove "schema" previous) & {schema = previous.schema & schema_json}
) in
let helper = import "../../library/network-file-actor-reported-fields.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-authorizations.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-fingerprint.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-configurations.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-sso-certificate.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factors.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device-times.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device-objects.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device-hardware-owner.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device-collections.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device-components.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device-ports.ncl" in
helper.extend_native previous
) in
let helper = import "../../library/network-file-actor-idp-factor-device-agent-policies.ncl" in
helper.extend_native previous

) in
let new = import "../../library/network-file-reported-context.ncl" in
new.extend_schema previous

) in
let extend = import "../../library/network-file-reported-tls.ncl" in
extend previous

) in
let extend = import "../../library/network-file-reported-load-balancer.ncl" in
extend previous

) in
let extend = import "../../library/network-file-reported-message-context.ncl" in
extend previous

) in
let extend = import "../../library/reported-windows-service-state.ncl" in
extend previous

) in
let extend = import "../../library/reported-osint-inventory-details.ncl" in
extend previous

) in
let extend = import "../../library/reported-databucket-relationships.ncl" in
extend previous

) in
let extend = import "../../library/reported-metadata-reporter.ncl" in
extend previous

) in
let extend = import "../../library/reported-security-finding-context.ncl" in
extend previous

) in
let extend = import "../../library/reported-actor-device.ncl" in
extend true true previous

) in
let extend = import "../../library/reported-identity-roles.ncl" in
extend ["group","groups","iam_role","iam_roles","policies","policy","updated_role","user","users"] previous

) in
let extend = import "../../library/reported-source-details.ncl" in
extend ["app","countermeasures","database","product","remediation","vendor_attributes"] previous

) in
let extend = import "../../library/reported-source-records.ncl" in
extend ["application","applications","certificate","compliance","finding","finding_info","logon_process","module","programmatic_credentials","resources","sbom","service","session","source_process","table","trace","url","vulnerabilities"] previous

) in
let extend = import "../../library/reported-scalar-fields.ncl" in
extend ["cloud_resources_inventory_info","datastore_activity","device_config_state_change","dns_activity","email_activity","entity_management","event_log_actvity","file_activity","file_hosting","http_activity","network_connection_query","process_activity","rdp_activity","scan_activity","security_finding","tunnel_activity","win_registry_key_activity"] previous

) in
let extend = import "../../library/reported-observations.ncl" in
extend ["auth_factors","container","data_security","http_cookies","identity_activity_metrics","idp","keyboard_info","prev_reg_key","prev_reg_value","prev_security_states","query","remote_display","request","response","security_states","updated_web_resources","web_resources_result"] previous

) in
let extend = import "../../library/reported-class-codes.ncl" in
extend ["datastore_activity","device_config_state_change","dns_activity","file_hosting","process_activity","security_finding"] previous

) in
let extend = import "../../library/reported-owned-objects.ncl" in
extend ["cloud","databucket","email","entity","file","malware","metadata"] previous

) in
let extend = import "../../library/reported-source-associations.ncl" in
extend ["access_analysis_result","clipboard","iam_roles","job","notes","permission_analysis_results","query_info","resources","script","vulnerabilities"] previous

) in
let extend = import "../../library/reported-evidence-context.ncl" in
let prior_definition = extend previous in
let prior_schema = prior_definition.schema in
let prior_fields = prior_schema.fields in
let prior_entity = prior_fields.entity in
(std.record.remove "schema" prior_definition) & {
  schema = (std.record.remove "fields" prior_schema) & {
    fields = (std.record.remove "entity" (std.record.remove "entity.raw.uid_numeric" prior_fields)) & {
      entity = (std.record.remove "fields" prior_entity) & {
        fields = prior_entity.fields & {"raw.uid_numeric" = prior_fields."entity.raw.uid_numeric"},
      },
    },
  },
}
) in
let model = import "../../library/security-control-source-decisions.ncl" in
let risk = import "../../library/reported-finding-risk-score.ncl" in
std.record.remove "schema" previous & {schema = risk.extend (model.extend previous.schema)}

) in
let network = import "../../library/catalogue/discovery-bodies/connection_state/network/endpoints.ncl" in
let original = previous.schema in
let existing = fun key =>
  if std.record.has_field key original then std.record.get key original else [] in
let expanded = original.fields & {
  "ecspect.target.network.socket_state" = network.fields."ecspect.target.network.socket_state",
  "ecspect.target.network.socket_state_label" = network.fields."ecspect.target.network.socket_state_label",
  "ecspect.target.network.socket_state_unmapped_code" = network.fields."ecspect.target.network.socket_state_unmapped_code",
} in
let exclusions = existing "not_together" @ [
  ["ecspect.target.network.socket_state", "ecspect.target.network.socket_state_unmapped_code"],
] in
let requirements = existing "dependent_values" @ [
  network.dependent_values."ecspect-target-network-socket-state-unmapped-code-equals-99",
] in
let remaining = original |> std.record.remove "fields" |> std.record.remove "not_together"
  |> std.record.remove "dependent_values" in
std.record.remove "schema" previous & {
  schema = remaining & {fields = expanded, not_together = exclusions, dependent_values = requirements},
}

) in
let extension = import "../../library/email-source-direction-code.ncl" in
extension.record previous

) in
let device = import "../../library/catalogue/discovery-bodies/device_security_state_change/security-states.ncl" in
let owner = "ecspect.target.security_state" in
let donor = std.record.get owner device.fields in
let selected = std.array.fold_left (fun fields name => fields & {"%{name}" = std.record.get name donor.fields}) {} ["current_level","current_level_label","unmapped_current_level_code","previous_level","previous_level_label","unmapped_previous_level_code"] in
let original = previous.schema in
let expanded = original.fields & {"%{owner}" = {
  cardinality = "scalar",
  fields = selected,
  not_together = [["current_level","unmapped_current_level_code"],["previous_level","unmapped_previous_level_code"]],
  dependent_values = [{"field"="unmapped_current_level_code","equals"=99,"any_of"=[["current_level_label"]]},{"field"="unmapped_previous_level_code","equals"=99,"any_of"=[["previous_level_label"]]}],
}} in
std.record.remove "schema" previous & {schema = std.record.remove "fields" original & {fields = expanded}}

) in
let protocol = import "../../events/network/network/network/protocols.ncl" in
let owner = "event.ecspect.tunnel" in
let donor = std.record.get owner protocol.fields in
let selected = {
  routing_scope = donor.fields.routing_scope,
  routing_scope_label = donor.fields.routing_scope_label,
  "unmapped.routing_scope_code" = donor.fields."unmapped.routing_scope_code",
} in
let original = previous.schema in
let expanded = original.fields & {"%{owner}" = {
  cardinality = "scalar",
  fields = selected,
  not_together = [["routing_scope", "unmapped.routing_scope_code"]],
  dependent_values = [{field = "unmapped.routing_scope_code", equals = 99, any_of = [["routing_scope_label"]]}],
}} in
std.record.remove "schema" previous & {schema = std.record.remove "fields" original & {fields = expanded}}

) in
let routes = import "../../library/reported-protocol-enum-labels.ncl" in
let ntp = import "../../events/network/network/network/protocols.ncl" in
let smb = import "../../events/endpoint/file/network/protocols.ncl" in
previous
  |> routes.fallback "ntp" "stratum" ntp
  |> routes.fallback "smb" "share_type" smb

) in
let routes = import "../../library/reported-protocol-enum-labels.ncl" in
let ssh = import "../../events/network/network/network/protocols.ncl" in
previous
  |> routes.fallback "ssh" "authentication_type" ssh

) in
(import "../../library/dns-reported-response-label.ncl") previous
) in
let body = import "../../events/data/content/network/protocols.ncl" in
let owner = "event.ecspect.ftp" in
let donor = std.record.get owner body.fields in
let original = previous.schema in
let expanded = original.fields & {"%{owner}" = {
  cardinality = "scalar",
  fields = {data_port = donor.fields.data_port},
}} in
std.record.remove "schema" previous & {schema = std.record.remove "fields" original & {fields = expanded}}
)
)
