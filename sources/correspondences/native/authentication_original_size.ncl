{
  format_version = 1,
  id = "ocsf.authentication.original_size",
  source = {
    version = "1.9.0",
    nickel_sha256 = "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee",
    class = "authentication",
    class_uid = 3002,
  },
  routes = [
    { source_activities = [1], target = { kind = "event", definition = "events/identity/authentication", activity = "logon", profiles = ["profiles/identity/original_event_size"] } },
    { source_activities = [2], target = { kind = "event", definition = "events/identity/session", activity = "end", profiles = ["profiles/identity/original_event_size"] } },
    { source_activities = [3,4], target = { kind = "event", definition = "events/identity/authentication", activity = "ticket_request", profiles = ["profiles/identity/original_event_size"] } },
    { source_activities = [5], target = { kind = "event", definition = "events/identity/authentication", activity = "ticket_renewal", profiles = ["profiles/identity/original_event_size"] } },
    { source_activities = [6], target = { kind = "event", definition = "events/identity/authentication", activity = "preauth", profiles = ["profiles/identity/original_event_size"] } },
    { source_activities = [7], target = { kind = "event", definition = "events/identity/authentication", activity = "account_switch", profiles = ["profiles/identity/original_event_size"] } },
    { source_activities = [0,99], target = { kind = "record", definition = "records/unclassified" } },
  ],
  rules = [
    { operation = "identity_byte_count", source_field = "raw_data_size",
      target_path = "event.ecspect.original.size", target_object = "objects/extensions/original_event",
      meaning = "Original event size in bytes reported by the source, before normalization. Preserve absent versus zero and exact integer values in the signed 64-bit nonnegative domain. Do not compute normalized JSON length, infer source encoding, require raw_data, or infer authentication outcome or session identity." },
  ],
}
