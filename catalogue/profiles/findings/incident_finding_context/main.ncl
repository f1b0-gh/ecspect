# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let finding_lifecycle_component = import "finding-lifecycle.ncl" in
let assignee_groups_component = import "assignee-groups.ncl" in
let finding_observations_component = import "finding-observations.ncl" in
let finding_subject_selection_component = import "finding-subject-selection.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let user_observations_component = import "user-observations.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
let urls_component = import "urls.ncl" in
{
  "name" = "incident_finding_context",
  "classes" = ["finding"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    finding_lifecycle = finding_lifecycle_component.fields,
    assignee_groups = assignee_groups_component.fields,
    finding_observations = finding_observations_component.fields,
    finding_subject_selection = finding_subject_selection_component.fields,
    primary_subject = primary_subject_component.fields,
    target_contexts = target_contexts_component.fields,
    user_observations = user_observations_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
    urls = urls_component.fields,
  },
  not_together = finding_lifecycle_component.not_together,
  one_of = finding_lifecycle_component.one_of,
  dependent_values = finding_lifecycle_component.dependent_values,
  record_references = c.fields {
    assignee_groups = assignee_groups_component.record_references,
    finding_observations = finding_observations_component.record_references,
    target_contexts = target_contexts_component.record_references,
    user_observations = user_observations_component.record_references,
    applications = applications_component.record_references,
  },
  variant = finding_subject_selection_component.variant,
  record_graphs = c.fields {
    finding_observations = finding_observations_component.record_graphs,
    target_contexts = target_contexts_component.record_graphs,
    applications = applications_component.record_graphs,
  },
  record_json_text = c.fields {
    finding_observations = finding_observations_component.record_json_text,
    target_contexts = target_contexts_component.record_json_text,
    applications = applications_component.record_json_text,
  },
}}
