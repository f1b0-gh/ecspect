let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.process_query.reported_control_decisions" (import "process_query_whois_process_inventory.ncl")
