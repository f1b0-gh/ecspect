# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let finding_subject_selection_component = import "finding-subject-selection.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let application_findings_component = import "application-findings.ncl" in
let compliance_component = import "compliance.ncl" in
let remediation_component = import "remediation.ncl" in
let vulnerabilities_component = import "vulnerabilities.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
let application_finding_evidence_selection_component = import "application-finding-evidence-selection.ncl" in
{
  "name" = "application_security_posture_context",
  "classes" = ["finding"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    finding_subject_selection = finding_subject_selection_component.fields,
    primary_subject = primary_subject_component.fields,
    target_contexts = target_contexts_component.fields,
    application_findings = application_findings_component.fields,
    compliance = compliance_component.fields,
    remediation = remediation_component.fields,
    vulnerabilities = vulnerabilities_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
  },
  any_of = application_finding_evidence_selection_component.any_of,
  record_references = c.fields {
    target_contexts = target_contexts_component.record_references,
    application_findings = application_findings_component.record_references,
    applications = applications_component.record_references,
  },
  record_graphs = c.fields {
    target_contexts = target_contexts_component.record_graphs,
    applications = applications_component.record_graphs,
  },
  record_json_text = c.fields {
    target_contexts = target_contexts_component.record_json_text,
    applications = applications_component.record_json_text,
  },
  variant = finding_subject_selection_component.variant,
}}
