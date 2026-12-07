let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.startup_item_query.reported_control_decisions" (import "startup_item_query_whois_startup_inventory.ncl")
