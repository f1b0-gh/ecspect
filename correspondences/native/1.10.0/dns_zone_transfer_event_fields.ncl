let build = import "dns-zone-route.ncl" in
build "event_fields" [
  "profiles/network/event_time", "profiles/network/aggregate_window",
  "profiles/network/event_aggregation", "profiles/network/original_event_size",
] (
  (import "dns_activity_event_time.ncl").rules
  @ (import "dns_activity_aggregate_window.ncl").rules
  @ (import "dns_activity_count.ncl").rules
  @ (import "dns_activity_original_size.ncl").rules
  @ (import "dns_activity_raw_fingerprint.ncl").rules
  @ (import "dns_activity_unmapped.ncl").rules
)
