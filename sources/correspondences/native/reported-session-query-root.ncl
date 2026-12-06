let donor = import "session_query_count_session_inventory.ncl" in
{
  format_version = 1,
  id = "ocsf.session_query.reported_session",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/session_query_source_roots",
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_session",
    meaning = "Construct the reported Session Query subject. Preserve its supplied identifiers and time representations without assigning them to an actor, an existing entity or a credential reference.",
    records = {
      source_path = ["session"],
      source_object = "session",
      target_collection = "ecspect.target.session",
      target_shape = "scalar",
      require_source = true,
      fields = [
        {source = "uid", target = "reported_uid"},
        {source = "uid_alt", target = "reported_uid_alt"},
        {source = "uuid", target = "reported_uuid"},
        {source = "credential_uid", target = "reported_credential_uid"},
        {source = "issuer", target = "issuer"},
        {source = "terminal", target = "terminal"},
        {source = "expiration_reason", target = "expiration_reason"},
      ],
      booleans = [
        {source = "is_mfa", target = "mfa_used"},
        {source = "is_remote", target = "is_remote"},
        {source = "is_vpn", target = "is_vpn"},
      ],
      integers = [{
        source = "count",
        target = "identical_count",
        decimal = {target = "identical_count_decimal", max_bytes = 32766},
        nonnegative = true,
      }],
      timestamps = [
        {source_field = "created_time", source_datetime_field = "created_time_dt",
         target_millis = "created_time_millis", target_datetime = "created_time_dt_text"},
        {source_field = "expiration_time", source_datetime_field = "expiration_time_dt",
         target_millis = "expiration_time_millis", target_datetime = "expiration_time_dt_text"},
      ],
      linked_records = [],
    },
  },
}
