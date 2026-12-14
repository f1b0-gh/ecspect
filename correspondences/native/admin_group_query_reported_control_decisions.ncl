let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.admin_group_query.reported_control_decisions" (import "admin_group_query_whois_admin_group_inventory.ncl")
