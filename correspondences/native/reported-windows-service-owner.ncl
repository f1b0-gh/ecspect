# Windows service names belong to the observations selected by the native links.
let donor = import "win_windows_service_activity_count.ncl" in
let schema = import "../../catalogue/events/endpoint/service/services.ncl" in
let context_path = "event.ecspect.windows_service" in
let collection_path = "ecspect.target.service_observation" in
let role = fun source_field reference binding => {
  source = {field = source_field},
  anchor_field = reference,
  native_binding = binding,
  native_reference = std.record.get binding schema.record_references,
} in
{
  source = donor.source,
  routes = donor.routes,
  context = context_path,
  collection = collection_path,
  current = (role "win_service" "current_ref" "windows_service_current") & {
    name_reference = "name_ref",
    designation = "explicit_current_reference",
  },
  previous = (role "prev_win_service" "previous_ref" "windows_service_previous") & {
    name_reference = "name_ref",
    designation = "explicit_previous_reference",
  },
  intended = (role "win_service" "intended_ref" "windows_service_intended") & {
    reported_name = "desired_name",
    name_reference = "name_ref",
    designation = "explicit_intended_reference",
    source_activities = [2],
    source_status_ids = [0, 2],
    native_context = schema.if_present."%{context_path}.intended_ref",
    reciprocal = schema.record_references.windows_service_intent_event,
  },
  required_distinct_observations = [
    ["current_ref", "previous_ref"],
    ["intended_ref", "previous_ref"],
  ],
  reserved = {
    required_class_witness = {
      path = "event.ecspect.source_schema.classification.schema_class",
      value = donor.source.class,
    },
    owner_schema_requires_port = true,
  },
  guard_policy = {
    service_name = "verify_original_context",
    infer_intention_from_status = false,
    unprojected_members = "report_original_source_paths",
  },
}
