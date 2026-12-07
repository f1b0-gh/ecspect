let build = import "dns-zone-route.ncl" in
build "evidence_fields" ["profiles/network/event_aggregation"] (
  (import "dns_activity_enriched_confidence.ncl").rules
  @ (import "dns_activity_extensions_uid_pair.ncl").rules
  @ (import "dns_activity_reporting_product_uid_pair.ncl").rules
)
