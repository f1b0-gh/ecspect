let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.user_query.reported_control_decisions" (import "user_query_whois_user_query_inventory.ncl")
