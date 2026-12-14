# Explicit semantic owners; named ordered constraints retain source order.
let c = import "../../../composition.ncl" in
let action_targets_component = import "action-targets.ncl" in
let actors_component = import "actors.ncl" in
let ai_component = import "ai.ncl" in
let api_component = import "api.ncl" in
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
let groups_component = import "groups.ncl" in
let hosts_device_identities_component = import "hosts/device-identities.ncl" in
let hosts_observations_component = import "hosts/observations.ncl" in
let hosts_vm_images_component = import "hosts/vm-images.ncl" in
let http_component = import "http.ncl" in
let identity_configuration_component = import "identity-configuration.ncl" in
let indicators_component = import "indicators.ncl" in
let kernel_component = import "kernel.ncl" in
let shared_attacks_component = import "../../attacks.ncl" in
let shared_attestations_component = import "../../attestations.ncl" in
let shared_cloud_targets_component = import "../../cloud-targets.ncl" in
let shared_collection_pipeline_component = import "../../collection-pipeline.ncl" in
let shared_container_observations_component = import "../../container-observations.ncl" in
let shared_email_component = import "../../email.ncl" in
let shared_endpoint_observations_component = import "../../endpoint-observations.ncl" in
let shared_enrichments_component = import "../../enrichments.ncl" in
let shared_files_component = import "../../files.ncl" in
let shared_host_observations_component = import "../../host-observations.ncl" in
let shared_indicator_signatures_component = import "../../indicator-signatures.ncl" in
let shared_indicators_component = import "../../indicators.ncl" in
let shared_inventory_observables_component = import "../../inventory-observables.ncl" in
let shared_process_source_observations_component = import "../../process-source-observations.ncl" in
let shared_related_contexts_component = import "../../related-contexts.ncl" in
let shared_rules_and_policies_component = import "../../rules-and-policies.ncl" in
let shared_service_process_observations_component = import "../../service-process-observations.ncl" in
let shared_tls_component = import "../../tls.ncl" in
let malware_vulnerabilities_component = import "malware-vulnerabilities.ncl" in
let network_endpoints_component = import "network/endpoints.ncl" in
let network_proxies_component = import "network/proxies.ncl" in
let observables_component = import "observables.ncl" in
let organizations_component = import "organizations.ncl" in
let primary_entity_component = import "primary-entity.ncl" in
let processes_component = import "processes.ncl" in
let queries_component = import "queries.ncl" in
let relationships_kernel_kind_evidence_component = import "relationships/kernel-kind-evidence.ncl" in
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
    groups_component,
    hosts_device_identities_component,
    hosts_observations_component,
    hosts_vm_images_component,
    http_component,
    identity_configuration_component,
    indicators_component,
    kernel_component,
    shared_attacks_component,
    shared_attestations_component,
    shared_cloud_targets_component,
    shared_collection_pipeline_component,
    shared_container_observations_component,
    shared_email_component,
    shared_endpoint_observations_component,
    shared_enrichments_component,
    shared_files_component,
    shared_host_observations_component,
    shared_indicator_signatures_component,
    shared_indicators_component,
    shared_inventory_observables_component,
    shared_process_source_observations_component,
    shared_related_contexts_component,
    shared_rules_and_policies_component,
    shared_service_process_observations_component,
    shared_tls_component,
    malware_vulnerabilities_component,
    network_endpoints_component,
    network_proxies_component,
    observables_component,
    organizations_component,
    primary_entity_component,
    processes_component,
    queries_component,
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
    primary_entity_component,
  ],
  not_together = [
    event_integrity_component.not_together."ecspect-target-event-hash-algorithm-with-event-ecspect-hash-unmapped-algorithm-code",
    event_integrity_component.not_together."ecspect-target-event-hash-encoding-with-event-ecspect-hash-unmapped-encoding-code",
    event_integrity_component.not_together."ecspect-target-event-hash-serialization-with-event-ecspect-hash-unmapped-serialization-code",
    kernel_component.not_together."kernel-kind-representation",
  ],
  record_links = c.selected_fields "record_links" [
    action_targets_component,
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
    network_proxies_component,
    users_source_observations_component,
  ],
  record_trees = c.selected_fields "record_trees" [
    action_targets_component,
    collection_component,
    shared_email_component,
    shared_process_source_observations_component,
    shared_related_contexts_component,
    shared_rules_and_policies_component,
    roles_component,
    users_identity_component,
    users_source_observations_component,
  ],
  record_references = c.selected_fields "record_references" [
    action_targets_component,
    actors_component,
    ai_component,
    api_component,
    attacks_component,
    authentication_component,
    classification_rules_component,
    collection_component,
    dns_component,
    enrichment_component,
    event_metadata_component,
    groups_component,
    hosts_device_identities_component,
    hosts_observations_component,
    hosts_vm_images_component,
    identity_configuration_component,
    indicators_component,
    kernel_component,
    shared_attacks_component,
    shared_attestations_component,
    shared_cloud_targets_component,
    shared_collection_pipeline_component,
    shared_container_observations_component,
    shared_email_component,
    shared_endpoint_observations_component,
    shared_enrichments_component,
    shared_files_component,
    shared_host_observations_component,
    shared_indicator_signatures_component,
    shared_indicators_component,
    shared_inventory_observables_component,
    shared_process_source_observations_component,
    shared_related_contexts_component,
    shared_rules_and_policies_component,
    shared_service_process_observations_component,
    shared_tls_component,
    malware_vulnerabilities_component,
    network_endpoints_component,
    observables_component,
    processes_component,
    queries_component,
    roles_component,
    security_control_component,
    services_component,
    source_analytics_component,
    tls_component,
    tokens_component,
    users_identity_component,
    users_source_observations_component,
  ],
  record_json_text = c.selected_fields "record_json_text" [
    action_targets_component,
    api_component,
    enrichment_component,
    identity_configuration_component,
    shared_cloud_targets_component,
    shared_enrichments_component,
    shared_files_component,
    shared_indicators_component,
    shared_rules_and_policies_component,
    shared_tls_component,
    processes_component,
    queries_component,
  ],
  record_environment_bindings = c.selected_fields "record_environment_bindings" [
    processes_component,
  ],
  one_of = std.array.flatten [
    queries_component.one_of."query-result-representation",
  ],
  dependent_values = [
    queries_component.dependent_values."ecspect-target-query-unmapped-result-code-equals-99",
    kernel_component.dependent_values."ecspect-target-kernel-unmapped-type-code-equals-99",
  ],
  any_of = std.array.flatten [
    relationships_kernel_kind_evidence_component.any_of."kernel-kind-evidence",
  ],
  record_graphs = c.selected_fields "record_graphs" [
    action_targets_component,
    shared_cloud_targets_component,
  ],
}
