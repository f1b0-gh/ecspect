let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.win/registry_value_query.reported_control_decisions" (import "win_registry_value_query_whois_registry_value_inventory.ncl")
