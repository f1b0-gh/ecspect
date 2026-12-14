let build = import "dns-zone-route.ncl" in
build "response_code" ["profiles/network/event_aggregation"] (import "dns_activity_reported_response_code.ncl").rules
