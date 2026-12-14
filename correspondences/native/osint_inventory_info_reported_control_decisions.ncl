let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.osint_inventory_info.reported_control_decisions" (import "osint_inventory_info_whois_osint_inventory.ncl")
