let donor = import "startup_item_query_count_startup_inventory.ncl" in
let startup = "ecspect.target.startup" in
let variants = {
  start_type_id = [
    {code = 1, caption = "Auto", value = "auto"},
    {code = 2, caption = "Boot", value = "boot"},
    {code = 3, caption = "On Demand", value = "on_demand"},
    {code = 4, caption = "Disabled", value = "disabled"},
    {code = 5, caption = "All Logins", value = "all_logins"},
    {code = 6, caption = "Specific User Login", value = "specific_user_login"},
    {code = 7, caption = "Scheduled", value = "scheduled"},
    {code = 8, caption = "System Changed", value = "system_changed"},
  ],
  run_state_id = [
    {code = 1, caption = "Stopped", value = "stopped"},
    {code = 2, caption = "Start Pending", value = "start_pending"},
    {code = 3, caption = "Stop Pending", value = "stop_pending"},
    {code = 4, caption = "Running", value = "running"},
    {code = 5, caption = "Continue Pending", value = "continue_pending"},
    {code = 6, caption = "Pause Pending", value = "pause_pending"},
    {code = 7, caption = "Paused", value = "paused"},
    {code = 8, caption = "Restart Pending", value = "restart_pending"},
  ],
  type_id = [
    {code = 1, caption = "Kernel Mode Driver", value = "kernel_mode_driver"},
    {code = 2, caption = "User Mode Driver", value = "user_mode_driver"},
    {code = 3, caption = "Service", value = "service"},
    {code = 4, caption = "User Mode Application", value = "user_mode_application"},
    {code = 5, caption = "Autoload", value = "autoload"},
    {code = 6, caption = "System Extension", value = "system_extension"},
    {code = 7, caption = "Kernel Extension", value = "kernel_extension"},
    {code = 8, caption = "Scheduled Job, Task", value = "scheduled_job"},
  ],
  run_mode_ids = [
    {code = 1, caption = "Interactive", value = "interactive"},
    {code = 2, caption = "Own Process", value = "own_process"},
    {code = 3, caption = "Shared Process", value = "shared_process"},
  ],
} in
let member = fun source_member native_field source_encoding => {
  field = "startup_item.%{source_member}",
  target = native_field,
  predicate = { encoding = source_encoding, native_layout = "reported" },
} in
let code = fun source_member known unmapped =>
  let encoded = member source_member known "known_enum" in
  let retained = member source_member unmapped "reserved_enum" in
  [encoded & {predicate = {codes = variants."%{source_member}"}},
   retained & {predicate = {codes = [0,99], requires_other_label = true}}]
in
let rows = [
  {field = "startup_item", target = "entity", predicate = {
    encoding = "reported_startup_subject", native_layout = "reported",
    root = "primary_startup_item", partial_object = true,
    required = ["name","start_type_id"],
    preserve_children_as_residual = ["driver","job","process","win_service"],
  }},
  member "name" "entity.name" "exact_text",
  member "start_type" "%{startup}.source_start_type_label" "exact_reported_label",
  member "run_state" "%{startup}.source_run_state_label" "exact_reported_label",
  member "type" "entity.sub_type" "exact_reported_label_tuple",
  member "run_modes" "%{startup}.run_mode_labels" "ordered_exact_reported_labels",
  member "run_mode_ids" "%{startup}.run_mode_observations" "ordered_enum_occurrences",
]
  @ code "start_type_id" "%{startup}.source_start_type" "%{startup}.source_start_type_unmapped_code"
  @ code "run_state_id" "%{startup}.source_run_state" "%{startup}.source_run_state_unmapped_code"
  @ code "type_id" "entity.sub_type" "%{startup}.source_type_unmapped_code"
in
{
  format_version = donor.format_version,
  id = "ocsf.startup_item_query.reported_startup_item",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/startup_item_query_reported",
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_startup_item",
    meaning = "Preserve the required primary startup name and start type with their reported vocabulary, optional state, kind and ordered modes. Report unsupported child objects by source occurrence.",
    records.reported_startup_item = {enum_tables = variants, crosswalk = rows},
  },
}
