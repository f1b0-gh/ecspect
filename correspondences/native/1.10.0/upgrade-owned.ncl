# These optional 1.10 members have no target in the existing record contracts.
# The record plan emits an unconverted_source_member advisory with each source
# pointer and retains the original event. Its compiler checks optionality and
# forbids omitting a presence alternative. Geographic records bind physical_site
# separately because it can satisfy location's at_least_one constraint.
let additions = {
  ai_agent = ["uuid"],
  application = ["created_time", "created_time_dt", "criticality_id", "first_seen_time", "first_seen_time_dt", "last_seen_time", "last_seen_time_dt", "modified_time", "modified_time_dt", "src_url"],
  container = ["is_privileged"],
  delegation = ["audience", "expiration_time", "expiration_time_dt", "scopes"],
  digital_signature = ["value"],
  edge = ["labels"],
  file = ["is_hidden", "shannon_entropy"],
  finding_info = ["query_info", "resolved_time", "resolved_time_dt"],
  job = ["bytes_processed", "bytes_written", "progress_current", "progress_total", "progress_unit", "progress_unit_id", "queue_name", "throughput"],
  logger = ["log_facility", "log_facility_id", "received_time", "received_time_dt"],
  metadata = ["log_facility", "log_facility_id", "received_time", "received_time_dt"],
  network_connection_info = ["icmp_code", "icmp_type", "icmp_uid"],
  network_endpoint = ["wifi"],
  network_interface = ["wifi"],
  network_traffic = ["data_bytes", "data_bytes_in", "data_bytes_out"],
  node = ["labels"],
  process = ["call_stack", "token_elevation_type", "token_elevation_type_id"],
  related_event = ["finding_info", "raw_data", "risk_details", "risk_level", "risk_level_id", "risk_score", "type_id"],
  session = ["is_elevated"],
  trait = ["desc"],
} in
let rec update = fun body =>
  let fields = if std.record.has_field body.source_object additions then
    std.record.get body.source_object additions else [] in
  let base = if fields == [] then body else
    if std.record.has_field "source_omissions" body then
      std.record.remove "source_omissions" body & {source_omissions = body.source_omissions @ fields}
    else body & {source_omissions = fields}
  in
  if std.record.has_field "children" body then
    std.record.remove "children" base & {children = std.array.map update body.children}
  else base
in
fun decl =>
  if !(std.record.has_field "source_owned_groups" decl) then decl else
    std.record.remove "source_owned_groups" decl & {
      source_owned_groups = std.array.map (fun group =>
        std.record.remove "records" group & {records = update group.records}
      ) decl.source_owned_groups,
    }
