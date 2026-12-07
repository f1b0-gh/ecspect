# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let finding_subject_selection_component = import "finding-subject-selection.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let application_findings_component = import "application-findings.ncl" in
let identity_metrics_component = import "identity-metrics.ncl" in
let access_analysis_component = import "access-analysis.ncl" in
let permission_analysis_component = import "permission-analysis.ncl" in
let users_component = import "users.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
let urls_component = import "urls.ncl" in
let iam_analysis_evidence_selection_component = import "iam-analysis-evidence-selection.ncl" in
{
  "name" = "iam_analysis_finding_context",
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
    identity_metrics = identity_metrics_component.fields,
    access_analysis = access_analysis_component.fields,
    permission_analysis = permission_analysis_component.fields,
    users = users_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
    urls = urls_component.fields,
  },
  any_of = iam_analysis_evidence_selection_component.any_of,
  record_references = c.fields {
    target_contexts = target_contexts_component.record_references,
    application_findings = application_findings_component.record_references,
    identity_metrics = identity_metrics_component.record_references,
    permission_analysis = permission_analysis_component.record_references,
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
