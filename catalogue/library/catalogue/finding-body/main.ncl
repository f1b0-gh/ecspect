let confidence = import "../../finding-confidence.ncl" in
confidence.extend_schema (
# Explicit semantic owners; named ordered constraints retain source order.
let c = import "../../composition.ncl" in
let action_targets_component = import "action-targets.ncl" in
let actors_component = import "actors.ncl" in
let ai_component = import "ai.ncl" in
let api_component = import "api.ncl" in
let applications_component = import "applications.ncl" in
let attacks_component = import "attacks.ncl" in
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
let findings_anomaly_analysis_component = import "findings/anomaly-analysis.ncl" in
let findings_benchmarks_component = import "findings/benchmarks.ncl" in
let findings_compliance_component = import "findings/compliance.ncl" in
let findings_data_security_component = import "findings/data-security.ncl" in
let findings_evidence_component = import "findings/evidence.ncl" in
let findings_graph_component = import "findings/graph.ncl" in
let findings_kill_chain_component = import "findings/kill-chain.ncl" in
let findings_notes_component = import "findings/notes.ncl" in
let finding_comment_component = import "../../finding-comment.ncl" in
let findings_observations_component = import "findings/observations.ncl" in
let findings_permissions_component = import "findings/permissions.ncl" in
let findings_products_component = import "findings/products.ncl" in
let findings_related_events_component = import "findings/related-events.ncl" in
let findings_remediation_component = import "findings/remediation.ncl" in
let findings_subjects_component = import "findings/subjects.ncl" in
let findings_tags_and_traits_component = import "findings/tags-and-traits.ncl" in
let findings_tickets_component = import "findings/tickets.ncl" in
let groups_component = import "groups.ncl" in
let hosts_device_identities_component = import "hosts/device-identities.ncl" in
let endpoint_source_location = import "../../endpoint-source-location.ncl" in
let hosts_observations_component = endpoint_source_location.complete_host (import "hosts/observations.ncl") in
let hosts_vm_images_component = import "hosts/vm-images.ncl" in
let http_component = import "http.ncl" in
let identity_configuration_component = import "identity-configuration.ncl" in
let indicators_component = import "indicators.ncl" in
let jobs_component = import "jobs.ncl" in
let shared_attacks_component = import "../attacks.ncl" in
let shared_attestations_component = import "../attestations.ncl" in
let shared_collection_pipeline_component = import "../collection-pipeline.ncl" in
let shared_container_observations_component = import "../container-observations.ncl" in
let shared_endpoint_observations_component = endpoint_source_location.complete_endpoint in
let shared_indicator_signatures_component = import "../indicator-signatures.ncl" in
let shared_process_source_observations_component = import "../../process-source-complete.ncl" in
let complete_source_users_component = import "../../process-source/user.ncl" in
let shared_service_process_observations_component = import "../service-process-observations.ncl" in
let malware_vulnerabilities_component = import "malware-vulnerabilities.ncl" in
let network_connections_component = import "../source-connections.ncl" in
let network_endpoints_component = import "network/endpoints.ncl" in
let network_proxies_component = import "network/proxies.ncl" in
let observables_component = import "observables.ncl" in
let organizations_component = import "organizations.ncl" in
let primary_entity_component = import "primary-entity.ncl" in
let processes_component = import "processes.ncl" in
let related_contexts_component = import "related-contexts.ncl" in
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
{
  format_version = event_core_component.format_version,
  fields = c.selected_fields "fields" [
    action_targets_component,
    actors_component,
    ai_component,
    api_component,
    applications_component,
    attacks_component,
    authentication_component,
    classification_rules_component,
    cloud_contexts_component,
    collection_component,
    containers_component,
    dns_component,
    email_component,
    enrichment_component,
    event_core_component,
    event_integrity_component,
    event_metadata_component,
    files_component,
    findings_anomaly_analysis_component,
    findings_benchmarks_component,
    findings_compliance_component,
    findings_data_security_component,
    findings_evidence_component,
    findings_graph_component,
    findings_kill_chain_component,
    findings_notes_component,
    finding_comment_component,
    findings_observations_component,
    findings_permissions_component,
    findings_products_component,
    findings_related_events_component,
    findings_remediation_component,
    findings_subjects_component,
    findings_tags_and_traits_component,
    findings_tickets_component,
    groups_component,
    hosts_device_identities_component,
    hosts_observations_component,
    hosts_vm_images_component,
    http_component,
    identity_configuration_component,
    indicators_component,
    jobs_component,
    shared_attacks_component,
    shared_attestations_component,
    shared_collection_pipeline_component,
    shared_container_observations_component,
    shared_endpoint_observations_component,
    shared_indicator_signatures_component,
    shared_process_source_observations_component,
    shared_service_process_observations_component,
    malware_vulnerabilities_component,
    network_connections_component,
    network_endpoints_component,
    network_proxies_component,
    observables_component,
    organizations_component,
    primary_entity_component,
    processes_component,
    related_contexts_component,
    roles_component,
    security_control_component,
    services_component,
    software_packages_component,
    source_analytics_component,
    storage_registry_component,
    storage_volumes_component,
    tls_component,
    tokens_component,
    tracing_component,
    users_identity_component,
    users_source_observations_component,
  ],
  dependent_any_of = c.selected_fields "dependent_any_of" [
    classification_rules_component,
    collection_component,
    event_integrity_component,
    hosts_observations_component,
  ],
  if_present = c.selected_fields "if_present" [
    collection_component,
    findings_data_security_component,
    malware_vulnerabilities_component,
    network_proxies_component,
    users_source_observations_component,
  ],
  not_together = [
    findings_subjects_component.not_together."event-ecspect-finding-context-impact-level-with-event-ecspect-finding-context-unmapped-impact-code",
    findings_subjects_component.not_together."event-ecspect-finding-context-impact-score-with-event-ecspect-finding-context-impact-score-decimal",
    findings_subjects_component.not_together."ecspect-target-finding-status-with-ecspect-target-finding-unmapped-status-code",
    findings_subjects_component.not_together."ecspect-target-finding-status-with-ecspect-target-finding-unmapped-state-code",
    findings_subjects_component.not_together."ecspect-target-finding-unmapped-status-code-with-ecspect-target-finding-unmapped-state-code",
    event_integrity_component.not_together."ecspect-target-event-hash-algorithm-with-event-ecspect-hash-unmapped-algorithm-code",
    event_integrity_component.not_together."ecspect-target-event-hash-encoding-with-event-ecspect-hash-unmapped-encoding-code",
    event_integrity_component.not_together."ecspect-target-event-hash-serialization-with-event-ecspect-hash-unmapped-serialization-code",
    findings_subjects_component.not_together."ecspect-target-finding-related-event-count-with-ecspect-target-finding-related-event-count-decimal",
  ],
  record_links = c.selected_fields "record_links" [
    action_targets_component,
    classification_rules_component,
    cloud_contexts_component,
    dns_component,
    email_component,
    files_component,
    findings_compliance_component,
    findings_data_security_component,
    findings_permissions_component,
    findings_remediation_component,
    indicators_component,
    malware_vulnerabilities_component,
    network_proxies_component,
    organizations_component,
    processes_component,
    users_identity_component,
  ],
  record_trees = c.fields {
    "action-targets" = action_targets_component.record_trees,
    "classification-rules" = classification_rules_component.record_trees,
    "collection" = collection_component.record_trees,
    "email" = email_component.record_trees,
    "http" = http_component.record_trees,
    "library/catalogue/process-source-observations" = shared_process_source_observations_component.record_trees,
    "related-contexts" = related_contexts_component.record_trees,
    "roles" = roles_component.record_trees,
    "users/source-observations" = std.record.map (fun name tree =>
      if name == "source_user_occurrences" then
        (std.record.remove "roots" tree) & {roots = tree.roots @ complete_source_users_component.source_tree_roots}
      else tree
    ) users_source_observations_component.record_trees,
  },
  value_variants = [
    users_identity_component.value_variants."user-ecspect-identity-type-layout",
    users_identity_component.value_variants."user-ecspect-identity-risk-layout",
  ],
  record_references = c.selected_fields "record_references" [
    action_targets_component,
    actors_component,
    ai_component,
    api_component,
    applications_component,
    attacks_component,
    authentication_component,
    classification_rules_component,
    cloud_contexts_component,
    collection_component,
    dns_component,
    email_component,
    enrichment_component,
    event_metadata_component,
    files_component,
    findings_anomaly_analysis_component,
    findings_benchmarks_component,
    findings_data_security_component,
    findings_evidence_component,
    findings_graph_component,
    findings_kill_chain_component,
    findings_notes_component,
    findings_observations_component,
    findings_permissions_component,
    findings_products_component,
    findings_related_events_component,
    findings_subjects_component,
    findings_tags_and_traits_component,
    findings_tickets_component,
    groups_component,
    hosts_device_identities_component,
    hosts_observations_component,
    hosts_vm_images_component,
    http_component,
    identity_configuration_component,
    indicators_component,
    jobs_component,
    shared_attacks_component,
    shared_attestations_component,
    shared_collection_pipeline_component,
    shared_container_observations_component,
    shared_endpoint_observations_component,
    shared_indicator_signatures_component,
    shared_process_source_observations_component,
    shared_service_process_observations_component,
    malware_vulnerabilities_component,
    network_connections_component,
    network_endpoints_component,
    observables_component,
    processes_component,
    related_contexts_component,
    roles_component,
    security_control_component,
    services_component,
    software_packages_component,
    source_analytics_component,
    storage_registry_component,
    tls_component,
    tokens_component,
    users_identity_component,
    users_source_observations_component,
  ],
  record_json_text = c.selected_fields "record_json_text" [
    action_targets_component,
    api_component,
    applications_component,
    classification_rules_component,
    cloud_contexts_component,
    shared_process_source_observations_component,
    enrichment_component,
    files_component,
    findings_evidence_component,
    findings_graph_component,
    findings_observations_component,
    identity_configuration_component,
    indicators_component,
    processes_component,
    storage_registry_component,
    tls_component,
  ],
  record_environment_bindings = c.selected_fields "record_environment_bindings" [
    shared_process_source_observations_component,
    processes_component,
  ],
  variant = findings_subjects_component.variant,
  record_graphs = c.selected_fields "record_graphs" [
    action_targets_component,
    applications_component,
    cloud_contexts_component,
    findings_graph_component,
    findings_observations_component,
  ],
}

)
