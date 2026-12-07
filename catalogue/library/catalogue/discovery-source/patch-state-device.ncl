# Validate OS evidence on the tagged source Device occurrence.
let source = import "../system-source-device.ncl" in
let device = source.fields."ecspect.target.host_observation" in
let source_selector = std.array.at 0 device.value_variants in
let require_os_evidence = fun os => os & {
  required = true,
  any_of = [["version_ref"], ["service_pack"], ["service_pack_version"], ["service_pack_version_decimal"]],
} in
{
  os_evidence = require_os_evidence,
  select = fun body =>
    let host = body.fields."ecspect.target.host_observation" in
    let source_context = {
      field = source_selector.field,
      required = false,
      untagged = {},
      cases.device.fields.os = require_os_evidence host.fields.os,
    } in
    body & {fields."ecspect.target.host_observation" = {
      fields.source_context = device.fields.source_context,
      variant.cases | force = std.record.map (fun _ case =>
        case & {
          fields.source_context = device.fields.source_context,
          variant = source_context,
        }
      ) host.variant.cases,
    }},
}
