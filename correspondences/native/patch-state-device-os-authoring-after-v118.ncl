# Keep the two State selections explicit and share the Device OS correspondence.
let event = import "patch_state_count_patch_installation_event.ncl" in
let state = import "patch_state_count_patch_installation_state.ncl" in
let type_routes = {
  "0" = {unmapped_type_code = 0},
  "99" = {unmapped_type_code = 99},
  "100" = {family = "windows"},
  "101" = {family = "windows", specialization = "windows_mobile"},
  "200" = {family = "linux"},
  "201" = {family = "android"},
  "300" = {family = "macos"},
  "301" = {family = "ios"},
  "302" = {family = "ios", specialization = "ipados"},
  "400" = {family = "unix", specialization = "solaris"},
  "401" = {family = "unix", specialization = "aix"},
  "402" = {family = "unix", specialization = "hp_ux"},
} in
let binding = fun state_name donor => {
  format_version = 1,
  id = "ocsf.patch_state.observed_device_os.%{state_name}",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/patch_state_source_roots",
    } else route & {
      target.definition | force = "states/%{state_name}_source_device",
    }
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "observed_device_os",
    meaning = "Preserve the reported OS name, type and Patch State operands on the independently associated observed Device.",
    records.reported_patch_state_device_os = {
      os_types = type_routes,
    },
  },
} in
{
  installation_event = binding "patch_installation_event" event,
  installation_state = binding "patch_installation_state" state,
}
