let original = (let existing = (
let original = (let before_whois = (
let before_state = (
let original = ((let original = (let original = (let original = (let original = (let confidence = import "../../library/finding-confidence.ncl" in
let prior = (
# Explicit semantic owners; named ordered constraints retain source order.
let c = import "../../library/composition.ncl" in
let remediation_result_component = import "../../library/remediation-result-fields.ncl" in
let finding_lifecycle_component = import "../../library/finding-lifecycle-fields.ncl" in
let finding_impact_score_component = import "../../profiles/findings/finding_impact_score/main.ncl" in
let finding_impact_component = import "../../library/catalogue/finding-body/findings/subjects.ncl" in
let finding_assessment_component = (import "../../library/finding-assessment-fields.ncl") (import "../../profiles/findings/findings_incident_profile_context/main.ncl") in
let clipboard_component = import "clipboard.ncl" in
let modules_component = import "modules.ncl" in
let scripts_component = import "scripts.ncl" in
let action_targets_component = import "action-targets.ncl" in
let actors_component = import "actors.ncl" in
let ai_component = import "ai.ncl" in
let api_component = import "api.ncl" in
let applications_component = import "applications.ncl" in
let attacks_component = import "attacks.ncl" in
let attestations_component = import "attestations.ncl" in
let authentication_component = import "authentication.ncl" in
let classification_rules_component = import "classification-rules.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
let collection_component = import "collection.ncl" in
let containers_component = import "containers.ncl" in
let dns_component = import "dns.ncl" in
let email_component = import "email.ncl" in
let enrichment_component = import "enrichment.ncl" in
let event_core_component = import "event-core.ncl" in
let event_integrity_component = import "event-integrity.ncl" in
let event_metadata_component = import "event-metadata.ncl" in
let files_component = import "files.ncl" in
let groups_component = import "groups.ncl" in
let hosts_device_identities_component = import "hosts/device-identities.ncl" in
let hosts_observations_component = import "hosts/observations.ncl" in
let hosts_vm_images_component = import "hosts/vm-images.ncl" in
let http_component = import "http.ncl" in
let idp_sso_source_component = import "idp-sso-source.ncl" in
let identity_configuration_component = import "identity-configuration.ncl" in
let indicators_component = import "indicators.ncl" in
let jobs_component = import "jobs.ncl" in
let shared_attacks_component = import "../../library/catalogue/attacks.ncl" in
let shared_collection_pipeline_component = import "../../library/catalogue/collection-pipeline.ncl" in
let shared_email_component = import "../../library/catalogue/email.ncl" in
let shared_endpoint_observations_component = import "../../library/catalogue/endpoint-observations.ncl" in
let shared_host_observations_component = import "../../library/catalogue/host-observations.ncl" in
let shared_indicators_component = import "../../library/catalogue/indicators.ncl" in
let shared_process_source_observations_component = import "../../library/catalogue/process-source-observations.ncl" in
let shared_related_contexts_component = import "../../library/catalogue/related-contexts.ncl" in
let shared_rules_and_policies_component = import "../../library/catalogue/rules-and-policies.ncl" in
let shared_service_process_observations_component = import "../../library/catalogue/service-process-observations.ncl" in
let shared_tls_component = import "../../library/catalogue/tls.ncl" in
let malware_vulnerabilities_component = import "malware-vulnerabilities.ncl" in
let network_endpoints_component = import "network/endpoints.ncl" in
let network_proxies_component = import "network/proxies.ncl" in
let observables_component = import "observables.ncl" in
let organizations_component = import "organizations.ncl" in
let primary_entity_component = import "primary-entity.ncl" in
let processes_component = import "processes.ncl" in
let roles_component = import "roles.ncl" in
let security_control_component = import "security-control.ncl" in
let services_component = import "services.ncl" in
let software_packages_component = import "software-packages.ncl" in
let source_analytics_component = import "source-analytics.ncl" in
let storage_registry_component = import "storage/registry.ncl" in
let storage_volumes_component = import "storage/volumes.ncl" in
let tls_component = import "tls.ncl" in
let tokens_component = import "tokens.ncl" in
let tracing_component = import "tracing.ncl" in
let users_identity_component = import "users/identity.ncl" in
let users_source_observations_component = import "users/source-observations.ncl" in
(import "metadata.ncl") & {schema = {
  format_version = event_core_component.format_version,
  fields = c.fields {
    "finding-assignee-group" = {
      "event.ecspect.finding_context.assignee_group_ref" = finding_impact_component.fields."event.ecspect.finding_context.assignee_group_ref",
    },
    "finding-comment" = (import "../../library/finding-comment.ncl").fields,
    "query-result" = {
      "ecspect.target.query.result" = {cardinality = "scalar"},
      "ecspect.target.query.unmapped_result_code" = {cardinality = "scalar", allowed_values = [0, 99]},
      "ecspect.target.query.result_label" = {cardinality = "scalar"},
    },
    "compliance-code-context" = {"event.ecspect.compliance" = (import "../../library/catalogue/finding-body/findings/compliance.ncl").fields."event.ecspect.compliance"},
    "finding-creation" = {"ecspect.target.finding.created_at" = {cardinality = "scalar"}},
    "remediation-result" = remediation_result_component.fields,
    "finding-lifecycle" = finding_lifecycle_component.fields,
    "finding-contributing-times" = {
      "ecspect.target.finding.first_seen" = finding_impact_component.fields."ecspect.target.finding.first_seen",
      "ecspect.target.finding.last_seen" = finding_impact_component.fields."ecspect.target.finding.last_seen",
    },
    "finding-impact-score" = finding_impact_score_component.schema.fields & {
      "event.ecspect.finding_context.impact_score_decimal" = finding_impact_component.fields."event.ecspect.finding_context.impact_score_decimal",
    },
    "finding-assessment" = finding_assessment_component.fields,
    "finding-impact" = {
      "event.ecspect.finding_context.impact_level" = finding_impact_component.fields."event.ecspect.finding_context.impact_level",
      "event.ecspect.finding_context.impact_label" = finding_impact_component.fields."event.ecspect.finding_context.impact_label",
      "event.ecspect.finding_context.unmapped_impact_code" = finding_impact_component.fields."event.ecspect.finding_context.unmapped_impact_code",
    },
    "scripts" = scripts_component.fields,
    "modules" = modules_component.fields,
    "clipboard" = clipboard_component.fields,
    "action-targets" = action_targets_component.fields,
    "actors" = actors_component.fields,
    "ai" = ai_component.fields,
    "api" = api_component.fields,
    "applications" = applications_component.fields,
    "attacks" = attacks_component.fields,
    "attestations" = attestations_component.fields,
    "authentication" = authentication_component.fields,
    "classification-rules" = classification_rules_component.fields,
    "cloud-contexts" = cloud_contexts_component.fields,
    "collection" = collection_component.fields,
    "containers" = containers_component.fields,
    "dns" = dns_component.fields,
    "email" = email_component.fields,
    "enrichment" = enrichment_component.fields,
    "event-core" = event_core_component.fields,
    "event-integrity" = event_integrity_component.fields,
    "event-metadata" = event_metadata_component.fields,
    "files" = files_component.fields,
    "finding-note-text" = (import "finding-note-text.ncl").fields,
    "groups" = groups_component.fields,
    "hosts/device-identities" = hosts_device_identities_component.fields,
    "hosts/observations" = hosts_observations_component.fields,
    "hosts/vm-images" = hosts_vm_images_component.fields,
    "http" = http_component.fields,
    "identity-configuration" = identity_configuration_component.fields,
    "idp-sso-source" = idp_sso_source_component.fields,
    "indicators" = indicators_component.fields,
    "jobs" = jobs_component.fields,
    "library/catalogue/attacks" = shared_attacks_component.fields,
    "library/catalogue/collection-pipeline" = shared_collection_pipeline_component.fields,
    "library/catalogue/email" = shared_email_component.fields,
    "library/catalogue/endpoint-observations" = shared_endpoint_observations_component.fields,
    "library/catalogue/host-observations" = shared_host_observations_component.fields,
    "library/catalogue/indicators" = shared_indicators_component.fields,
    "library/catalogue/process-source-observations" = shared_process_source_observations_component.fields,
    "library/catalogue/related-contexts" = shared_related_contexts_component.fields,
    "library/catalogue/rules-and-policies" = shared_rules_and_policies_component.fields,
    "library/catalogue/service-process-observations" = shared_service_process_observations_component.fields,
    "library/catalogue/tls" = shared_tls_component.fields,
    "malware-vulnerabilities" = malware_vulnerabilities_component.fields,
    "network/endpoints" = network_endpoints_component.fields,
    "network/proxies" = network_proxies_component.fields,
    "observables" = observables_component.fields,
    "organizations" = organizations_component.fields,
    "primary-entity" = primary_entity_component.fields,
    "processes" = processes_component.fields,
    "roles" = roles_component.fields,
    "security-control" = security_control_component.fields,
    "services" = services_component.fields,
    "software-packages" = software_packages_component.fields,
    "source-analytics" = source_analytics_component.fields,
    "storage/registry" = storage_registry_component.fields,
    "storage/volumes" = storage_volumes_component.fields,
    "tls" = tls_component.fields,
    "tokens" = tokens_component.fields,
    "tracing" = tracing_component.fields,
    "users/identity" = users_identity_component.fields,
    "users/source-observations" = users_source_observations_component.fields,
  },
  dependent_any_of = c.selected_fields "dependent_any_of" [
    authentication_component,
    classification_rules_component,
    collection_component,
    dns_component,
    event_integrity_component,
    hosts_observations_component,
    primary_entity_component,
  ],
  not_together = [
    ["ecspect.target.query.result", "ecspect.target.query.unmapped_result_code"],
    jobs_component.not_together."event-ecspect-job-updated-job-ref-with-event-ecspect-job-intended-job-ref",
    event_integrity_component.not_together."ecspect-target-event-hash-algorithm-with-event-ecspect-hash-unmapped-algorithm-code",
    event_integrity_component.not_together."ecspect-target-event-hash-encoding-with-event-ecspect-hash-unmapped-encoding-code",
    event_integrity_component.not_together."ecspect-target-event-hash-serialization-with-event-ecspect-hash-unmapped-serialization-code",
    ai_component.not_together."ecspect-target-event-ai-model-ref-with-ecspect-target-event-ai-model-observation-ref",
    scripts_component.not_together."script-kind-representation",
    authentication_component.not_together.protocol,
    authentication_component.not_together.logon_type,
    authentication_component.not_together.account_switch_type,
    finding_lifecycle_component.not_together.status,
    finding_impact_component.not_together."event-ecspect-finding-context-impact-level-with-event-ecspect-finding-context-unmapped-impact-code",
    finding_impact_component.not_together."event-ecspect-finding-context-impact-score-with-event-ecspect-finding-context-impact-score-decimal",
    remediation_result_component.not_together.detail,
  ] @ finding_assessment_component.not_together,
  record_links = c.selected_fields "record_links" [
    action_targets_component,
    authentication_component,
    classification_rules_component,
    cloud_contexts_component,
    dns_component,
    email_component,
    files_component,
    indicators_component,
    malware_vulnerabilities_component,
    network_proxies_component,
    organizations_component,
    processes_component,
    users_identity_component,
  ],
  if_present = c.selected_fields "if_present" [
    collection_component,
    jobs_component,
    network_proxies_component,
    users_source_observations_component,
  ],
  record_trees = c.selected_fields "record_trees" [
    action_targets_component,
    collection_component,
    http_component,
    shared_email_component,
    shared_process_source_observations_component,
    shared_related_contexts_component,
    shared_rules_and_policies_component,
    roles_component,
    users_source_observations_component,
  ],
  record_references = c.selected_fields "record_references" [
    {record_references = {finding_assignee_group = finding_impact_component.record_references.finding_assignee_group}},
    (import "finding-note-text.ncl"),
    action_targets_component,
    actors_component,
    ai_component,
    api_component,
    applications_component,
    attacks_component,
    attestations_component,
    authentication_component,
    classification_rules_component,
    cloud_contexts_component,
    collection_component,
    containers_component,
    dns_component,
    enrichment_component,
    event_metadata_component,
    files_component,
    groups_component,
    hosts_device_identities_component,
    hosts_observations_component,
    hosts_vm_images_component,
    http_component,
    identity_configuration_component,
    idp_sso_source_component,
    indicators_component,
    jobs_component,
    shared_attacks_component,
    shared_collection_pipeline_component,
    shared_email_component,
    shared_endpoint_observations_component,
    shared_host_observations_component,
    shared_indicators_component,
    shared_process_source_observations_component,
    shared_related_contexts_component,
    shared_rules_and_policies_component,
    shared_service_process_observations_component,
    shared_tls_component,
    malware_vulnerabilities_component,
    modules_component,
    network_endpoints_component,
    network_proxies_component,
    observables_component,
    processes_component,
    roles_component,
    scripts_component,
    security_control_component,
    services_component,
    software_packages_component,
    source_analytics_component,
    tls_component,
    tokens_component,
    tracing_component,
    users_source_observations_component,
  ],
  variant = jobs_component.variant,
  record_json_text = c.selected_fields "record_json_text" [
    action_targets_component,
    api_component,
    applications_component,
    cloud_contexts_component,
    enrichment_component,
    event_core_component,
    files_component,
    identity_configuration_component,
    indicators_component,
    shared_indicators_component,
    shared_rules_and_policies_component,
    shared_tls_component,
    processes_component,
  ],
  record_environment_bindings = c.selected_fields "record_environment_bindings" [
    processes_component,
  ],
  record_graphs = c.selected_fields "record_graphs" [
    action_targets_component,
    applications_component,
    cloud_contexts_component,
  ],
  dependent_values = [{field = "event.ecspect.finding_context.unmapped_impact_code", equals = 99, any_of = [["event.ecspect.finding_context.impact_label"]]}, {field = "ecspect.target.query.unmapped_result_code", equals = 99, any_of = [["ecspect.target.query.result_label"]]}, {field = "ecspect.target.network.direction_unmapped_code", equals = 99,
    any_of = [["ecspect.target.network.direction_label"]]}] @ finding_assessment_component.dependent_values,
}}

) in
(std.record.remove "schema" prior) & {schema = confidence.extend_schema prior.schema}
) in original & {schema={fields=import "../../library/network-observation-fields.ncl", not_together | force = original.schema.not_together @ (import "../../library/network-observation-exclusions.ncl")}}
) in original & {schema={fields=import "../../library/incident-reference-fields.ncl"}}
) in original & {schema={fields=import "../../library/network-application-fields.ncl"}}
) in original & {schema={fields=import "../../library/network-protocol-fields.ncl"}}
) & {schema={fields=import "../../library/network-endpoint-assignment-fields.ncl"}}
) in
let added = import "../../library/network-endpoint-assignment-schema.ncl" in
let without = fun key record => if std.record.has_field key record then std.record.remove key record else record in
(std.record.remove "schema" original) & {schema=
(without "value_variants" (without "not_together" original.schema)) & {fields=added.fields,
not_together = (if std.record.has_field "not_together" original.schema then original.schema.not_together else []) @ added.not_together,
value_variants = (if std.record.has_field "value_variants" original.schema then original.schema.value_variants else []) @ added.value_variants}}

) in
let state = (import "../../profiles/findings/reported_finding_state/main.ncl").schema in
let extra = std.record.remove "ecspect.target.finding.status" state.fields in
(std.record.remove "schema" before_state) & {schema =
  (std.record.remove "not_together" (std.record.remove "dependent_values" before_state.schema)) & {
    fields = extra,
    not_together = before_state.schema.not_together @ state.not_together,
    dependent_values = before_state.schema.dependent_values @ state.dependent_values,
  }
}
) in before_whois & {schema = (import "../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}
) in
let endpoint = import "../../library/network-observation-endpoint.ncl" in
let presence = if std.record.has_field "if_present" original.schema then original.schema.if_present else {} in
original & {schema = {fields = endpoint.fields, if_present | force = presence & endpoint.presence}}
) in
let matched = import "../../library/matched-indicator-malware.ncl" in
existing & {schema = matched}
) in
(std.record.remove "schema" original) & {schema = original.schema & {"fields"={"event.ecspect.file_result.ref"={"cardinality"="scalar"}},"record_references"={"reported_file_result"={"source"={"root"="event.ecspect.file_result.ref"},"target"={"root"="file","variant"="related_file"}}}}}
