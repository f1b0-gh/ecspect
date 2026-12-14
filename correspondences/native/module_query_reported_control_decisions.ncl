let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.module_query.reported_control_decisions" (import "module_query_whois_module_inventory.ncl")
