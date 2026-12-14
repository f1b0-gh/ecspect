# Complete-body source selection; an optional query device selects its own contract.
let c = import "../../composition.ncl" in
let device = import "../system-source-device.ncl" in
let classes = {
  evidence_info = true, startup_item_query = true,
  process_query = true, file_query = true, folder_query = true,
  "win/registry_key_query" = true, "win/registry_value_query" = true,
  admin_group_query = true, job_query = true, kernel_object_query = true,
  module_query = true, network_connection_query = true, networks_query = true,
  peripheral_device_query = true, service_query = true, session_query = true,
  user_query = true, "win/prefetch_query" = true,
} in
{
  select = fun class_key body =>
    let source = body.fields."event.ecspect.source_schema" in
    let hosts = body.fields."ecspect.target.host_observation" in
    let retained_fields = std.record.remove "event.action"
      (std.record.remove "event.ecspect.source_schema"
        (std.record.remove "ecspect.target.host_observation" body.fields)) in
    if classes."%{class_key}" then
    (std.record.remove "fields" (std.record.remove "if_present"
      (std.record.remove "record_references" body))) & {
      fields = retained_fields & {
        "event.action" = std.record.remove "required"
          (std.record.remove "contains_any" body.fields."event.action"),
        "event.ecspect.source_schema" = (std.record.remove "fields" source) & {
          required = true,
          fields = source.fields & {
            classification = {cardinality = "scalar", required = true, fields = {
              schema_class = {cardinality = "scalar", required = true, allowed_values = [class_key]},
            }},
          },
        },
        "ecspect.target.host_observation" = (std.record.remove "fields" hosts) & {
          fields = hosts.fields & {source_context = {cardinality = "scalar"}},
        },
      },
      if_present = c.fields {
        retained = body.if_present,
        source_device = {"ecspect.target.event.host_observation_ref" = {fields = device.fields}},
      },
      record_references = c.fields {retained = body.record_references, source_device = device.record_references},
    } else {},
}
