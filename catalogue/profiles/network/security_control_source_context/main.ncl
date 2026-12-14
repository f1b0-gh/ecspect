# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let security_control_component = import "security-control.ncl" in
let source_action_component = import "source-action.ncl" in
let malware_scans_component = import "malware-scans.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let scan_times_component = import "scan-times.ncl" in
let source_analytics_component = import "source-analytics.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let malware_component = import "malware.ncl" in
let attacks_component = import "attacks.ncl" in
let attack_values_component = import "attack-values.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
let urls_component = import "urls.ncl" in
{
  "name" = "security_control_source_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "network",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    security_control = security_control_component.fields,
    source_action = source_action_component.fields,
    malware_scans = malware_scans_component.fields,
    primary_subject = primary_subject_component.fields,
    scan_times = scan_times_component.fields,
    source_analytics = source_analytics_component.fields,
    target_contexts = target_contexts_component.fields,
    malware = malware_component.fields,
    attacks = attacks_component.fields,
    attack_values = attack_values_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
    urls = urls_component.fields,
  },
  record_references = c.fields {
    security_control = security_control_component.record_references,
    malware_scans = malware_scans_component.record_references,
    target_contexts = target_contexts_component.record_references,
    malware = malware_component.record_references,
    attacks = attacks_component.record_references,
    applications = applications_component.record_references,
  },
  dependent_any_of = primary_subject_component.dependent_any_of,
  record_graphs = c.fields {
    target_contexts = target_contexts_component.record_graphs,
    applications = applications_component.record_graphs,
  },
  record_json_text = c.fields {
    target_contexts = target_contexts_component.record_json_text,
    applications = applications_component.record_json_text,
  },
}}
