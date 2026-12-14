# Explicit source channels over the established actual-location contract.
let c = import "composition.ncl" in
let actual = import "actual-directory-location.ncl" in
let requested = import "requested-location.ncl" in
let endpoint = import "catalogue/endpoint-observations.ncl" in
# Finding declares this native GEO root explicitly. All other routes stay exact.
let finding_geo_endpoint = fun target =>
  if target.root == "host" && std.record.has_field "descend" target
     && std.array.length target.descend > 0
     && std.array.at 0 target.descend == {field = "geo"}
  then (std.record.remove "descend" (std.record.remove "root" target)) & {
    root = "host.geo",
    descend = std.array.generate (fun index => std.array.at (index + 1) target.descend)
      (std.array.length target.descend - 1),
  } else target
in
let finding_geo_target = fun target => finding_geo_endpoint target &
  (if std.record.has_field "alternatives" target then {
    alternatives | force = std.array.map finding_geo_endpoint target.alternatives,
  } else {})
in
let references = fun table guard_target => c.fields {
  inner = std.record.map (fun _ rule => rule & {target | force = finding_geo_target rule.target})
    (requested.references {
      reference_prefix = "%{table}_selected_location",
      source_root = "ecspect.target.%{table}",
      source_prefix = [{field = "location_observation"}],
    }),
  outer = {"%{table}_selected_location_outer_owner" = {
    source = {root = "ecspect.target.%{table}", descend = [
      {field = "location_observation"}, {field = "native_geo_ref"},
    ]},
    target = guard_target,
    within = {kind = "source_ancestor_reference", depth = 0,
      field = "native_ref", target_field = "geo"},
  }},
} in
let complete = fun component table guard_target exclusions =>
  let root = "ecspect.target.%{table}" in
  let original_body = std.record.get root component.fields in
  (std.record.remove "record_references" (std.record.remove "fields" component)) & {
    fields = c.fields {
      old = std.record.remove root component.fields,
      selected = {"%{root}" = (std.record.remove "fields" (std.record.remove "not_together" original_body)) & {
        fields = c.fields {old = original_body.fields, selected = {location_observation = actual.body}},
        not_together = original_body.not_together @ [["location_ref", "location_observation"]] @ exclusions,
      }},
    },
    record_references = c.fields {old = component.record_references,
      selected = references table guard_target},
  }
in
# This finite inventory is shared by both plain definitions; the selected body
# remains authoritative. Its sole boolean is source is_on_premises.
let definition = fun table => {
  name = "%{table}_location_observation",
  instantiated_as = "location_observation",
  within = ["%{table}_observation"],
  roles = ["target"],
  state_graph = false,
  fields = std.array.map (fun leaf => {
    path = "ecspect.target.%{table}_observation.location_observation.%{leaf}",
    type = if leaf == "is_on_premises" then "boolean" else "keyword",
  }) (std.record.fields actual.body.fields),
} in
{
  rebase_finding_geo_target = finding_geo_target,
  complete_endpoint = complete endpoint "endpoint_observation"
    {root = "source", descend = [{field = "geo"}],
     alternatives = [{root = "destination", descend = [{field = "geo"}]}]}
    [["host_observation_ref", "location_observation"]],
  complete_host = fun component => complete component "host_observation"
    {root = "host.geo", descend = [],
     alternatives = [{root = "host.target", descend = [{field = "geo"}]}]} [],
  endpoint_definition = definition "endpoint",
  host_definition = definition "host",
}
