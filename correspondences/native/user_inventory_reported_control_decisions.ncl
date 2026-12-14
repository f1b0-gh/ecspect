let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.user_inventory.reported_control_decisions" (import "user_inventory_whois_user_inventory.ncl")
