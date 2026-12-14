# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let network_selection_component = import "network-selection.ncl" in
let tunnels_component = import "tunnels.ncl" in
let network_direction_component = import "network-direction.ncl" in
let endpoints_component = import "endpoints.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let nat_component = import "nat.ncl" in
let observer_network_component = import "observer-network.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
{
  "name" = "tunnel_source_context",
  "classes" = ["network"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "network",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    network_selection = network_selection_component.fields,
    tunnels = tunnels_component.fields,
    network_direction = network_direction_component.fields,
    endpoints = endpoints_component.fields,
    target_contexts = target_contexts_component.fields,
    primary_subject = primary_subject_component.fields,
    nat = nat_component.fields,
    observer_network = observer_network_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
  },
  variant = network_selection_component.variant,
  record_references = c.fields {
    tunnels = tunnels_component.record_references,
    endpoints = endpoints_component.record_references,
    target_contexts = target_contexts_component.record_references,
    applications = applications_component.record_references,
  },
  dependent_values = network_direction_component.dependent_values,
  if_present = nat_component.if_present,
  record_graphs = c.fields {
    target_contexts = target_contexts_component.record_graphs,
    applications = applications_component.record_graphs,
  },
  record_json_text = c.fields {
    target_contexts = target_contexts_component.record_json_text,
    applications = applications_component.record_json_text,
  },
}}
