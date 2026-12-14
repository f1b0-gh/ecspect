let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.service_query.reported_control_decisions" (import "service_query_whois_service_inventory.ncl")
