# Explicit reserved Discovery inventory callers over complete maintained bodies.
# Source class presence does not make any native role true.
let c = import "../../composition.ncl" in
let device = import "../system-source-device.ncl" in
let patch_device = import "patch-state-device.ncl" in
let classes = {
  inventory_info = true, config_state = true,
  device_config_state_change = true, software_info = true,
  user_inventory = false, osint_inventory_info = false,
  evidence_info = true, patch_state = true, cloud_resources_inventory_info = false, startup_item_query = false,
} in
{
  select = fun class_key body =>
    let source = body.fields."event.ecspect.source_schema" in
    let hosts = body.fields."ecspect.target.host_observation" in
    let is_device = classes."%{class_key}" in
    let retained_fields = std.record.remove "event.action"
      (std.record.remove "event.ecspect.source_schema"
        (std.record.remove "ecspect.target.host_observation"
          (std.record.remove "ecspect.target.event.host_observation_ref" body.fields))) in
    let source_device_fields = if class_key == "patch_state" then
      let host = device.fields."ecspect.target.host_observation" in
      let selector = std.array.at 0 host.value_variants in
      let selected_device = selector.cases.device in
      (std.record.remove "ecspect.target.host_observation" device.fields) & {
        "ecspect.target.host_observation" = (std.record.remove "variant" (std.record.remove "fields" (std.record.remove "value_variants" host))) & {
          fields = host.fields & {os = hosts.fields.os},
          value_variants = [host.variant],
          variant = (std.record.remove "cases" selector) & {cases = {
            device = (std.record.remove "fields" selected_device) & {
              fields = selected_device.fields & {os = patch_device.os_evidence hosts.fields.os},
            },
          }},
        },
      } else device.fields in
    let selected = (std.record.remove "fields" (std.record.remove "if_present"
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
        "ecspect.target.event.host_observation_ref" = {cardinality = "scalar"} &
          (if is_device then {required = true} else {}),
      },
      if_present = c.fields {
        retained = body.if_present,
        source_device = {"ecspect.target.event.host_observation_ref" = {fields = source_device_fields}},
      },
      record_references = c.fields {retained = body.record_references, source_device = device.record_references},
    } in
    selected,
}
