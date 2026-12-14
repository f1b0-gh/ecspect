let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.win/registry_key_query.reported_control_decisions" (import "win_registry_key_query_whois_registry_key_inventory.ncl")
